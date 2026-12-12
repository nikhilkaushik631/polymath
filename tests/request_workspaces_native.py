#!/usr/bin/env python3
"""Guarded native request checks; an existing signed Mac candidate only.

Import/--help has no socket, app, clipboard or GUI side effects. Run only during
explicitly scheduled Mac availability. API selects the initial route and inspects
bounded state; Import, Send, Copy, Save, Cancel and later navigation are native.
The only endpoint is an owned ephemeral IPv4 loopback synthetic HTTP server.
"""
from __future__ import annotations

import argparse
import base64
import hashlib
from http.server import BaseHTTPRequestHandler, HTTPServer
import json
from pathlib import Path
import secrets
import select
import shutil
import signal
import socket
import stat
import subprocess
import sys
import threading
import time

from developer_ids_time_native import Run as GuardedRun
from native_clipboard_guard import ClipboardGuard
from native_owned_viewport import OwnedViewportMixin
from utilities_native import ROOT, HELPERS, digest

# Independent literal bytes: never parse/re-serialize the JSON number for an
# expectation, and never obtain expected response/code content from the app.
JSON_BODY = b'{ "integer": 9007199254740993, "name": "Native caf\xc3\xa9", "ok": true }\r\n'
RAW_BODY = b'\x00Native\r\n\xff\x80\x00end'
SCOPES = ("http", "converter", "cancel")
TOOL_NAMES = {"http-client": "HTTP Client", "curl-converter": "cURL Converter"}


class SyntheticServer:
    """One owned thread, no logging, no redirects, no filesystem or proxy routes."""
    def __init__(self):
        self.stop = threading.Event()
        self.slow_started = threading.Event()
        self.slow_disconnected = threading.Event()
        self.lock = threading.Lock()
        self.requests = []
        self.failures = []
        self.token = secrets.token_hex(12)
        owner = self

        class Handler(BaseHTTPRequestHandler):
            protocol_version = "HTTP/1.1"
            server_version = "Synthetic"
            sys_version = ""

            def setup(self):
                super().setup()
                self.connection.settimeout(2)

            def log_message(self, *_args):
                pass

            def do_GET(self):
                route = self.path.removeprefix("/" + owner.token + "/")
                valid = (self.client_address[0] == "127.0.0.1"
                         and self.path == "/" + owner.token + "/" + route
                         and route in ("json", "raw", "slow")
                         and self.headers.get_all("X-Native") == ["request-harness"]
                         and self.headers.get("Transfer-Encoding") is None
                         and self.headers.get("Content-Length", "0") == "0")
                with owner.lock:
                    if len(owner.requests) >= 16:
                        valid = False
                    if not valid and len(owner.failures) < 16:
                        owner.failures.append("Unexpected method/path/header/body or request budget")
                    elif valid and len(owner.requests) < 16:
                        owner.requests.append(route)
                self.close_connection = True
                if not valid:
                    self.send_error(400, "Synthetic route rejected")
                    return
                if route == "slow":
                    owner.slow_started.set()
                    # Hold before response headers. Detect the owned client EOF;
                    # no arbitrary sleep and no complete response can race Cancel.
                    deadline = time.monotonic() + 30
                    while not owner.stop.is_set() and time.monotonic() < deadline:
                        readable, _, _ = select.select([self.connection], [], [], .1)
                        if readable:
                            try:
                                closed = not self.connection.recv(1, socket.MSG_PEEK)
                            except ConnectionResetError:
                                closed = True
                            if closed:
                                owner.slow_disconnected.set()
                                return
                    if not owner.stop.is_set():
                        with owner.lock:
                            if len(owner.failures) < 16:
                                owner.failures.append("Slow request was not cancelled within 30 seconds")
                    return
                body = JSON_BODY if route == "json" else RAW_BODY
                self.send_response(200)
                self.send_header("Content-Type", "application/json; charset=utf-8" if route == "json" else "application/octet-stream")
                self.send_header("Content-Length", str(len(body)))
                self.send_header("Connection", "close")
                self.end_headers()
                try:
                    self.wfile.write(body)
                    self.wfile.flush()
                except (BrokenPipeError, ConnectionResetError):
                    with owner.lock:
                        if len(owner.failures) < 16:
                            owner.failures.append("Unexpected client disconnect on complete fixture")

            def reject(self):
                with owner.lock:
                    if len(owner.failures) < 16:
                        owner.failures.append("Unexpected HTTP method")
                self.close_connection = True
                self.send_error(405, "Synthetic route rejected")

            do_POST = do_PUT = do_PATCH = do_DELETE = do_HEAD = do_OPTIONS = do_CONNECT = reject

        self.server = HTTPServer(("127.0.0.1", 0), Handler)
        self.server.timeout = .1
        self.port = self.server.server_address[1]
        self.thread = threading.Thread(target=self.server.serve_forever,
                                       kwargs={"poll_interval": .1}, name="owned-request-fixture")
        self.thread.start()

    def url(self, route):
        if route not in ("json", "raw", "slow"):
            raise AssertionError("Unknown synthetic route")
        return f"http://127.0.0.1:{self.port}/{self.token}/{route}"

    def snapshot(self):
        with self.lock:
            return list(self.requests), list(self.failures)

    def close(self):
        self.stop.set()
        self.server.shutdown()
        self.thread.join(timeout=3)
        self.server.server_close()
        if self.thread.is_alive():
            raise AssertionError("Owned synthetic server did not stop")


class RequestRun(OwnedViewportMixin, GuardedRun):
    def __init__(self, args):
        self.deadline = time.monotonic() + args.timeout - 60
        self.server = None
        self.initial_selection = False
        super().__init__(args)
        self.initialize_owned_viewport()
        self.report.update(harness="request-workspaces-native", harnessSha256=digest(Path(__file__)),
                           sharedGuardSha256=digest(ROOT / "tests/developer_ids_time_native.py"),
                           timeoutSeconds=args.timeout, cleanupReserveSeconds=60, artifactBudgetBytes=64 * 1024**2,
                           nativeActionsExecuted=False)
        self.report["limitations"] = [
            "Only synthetic IPv4 loopback HTTP; no external calls, production credentials, TLS, redirects, compression or DNS acceptance.",
            "Initial route selection and bounded metadata inspection use API; all draft editing, execution and file/clipboard actions use native controls.",
            "One initial activation/resize to1100×760 at80,80 with verified active-display containment; later foreground/process/window changes or ambiguous controls abort without reactivation.",
            "Clipboard restoration stays in RAM; unrelated clipboard changes are preserved; identical first updates cannot be attributed.",
            "Only cURL code-copy target is checked natively; eight-target source parity is a separate independent core gate.",
            "English AppKit panels and existing permissions required; unknown dialogs stop safely.",
        ]

    def budget(self):
        if time.monotonic() >= self.deadline:
            raise TimeoutError("Native request run exceeded its wall-time budget")
        if shutil.disk_usage(self.output).free < 3 * 1024**3:
            raise AssertionError("Stopped at 3 GiB free-space reserve")
        total = 0
        for path in self.output.rglob("*"):
            info = path.lstat()
            if stat.S_ISLNK(info.st_mode):
                raise AssertionError("Unexpected symlink in private run")
            if stat.S_ISREG(info.st_mode):
                total += info.st_size
        if total > 64 * 1024**2:
            raise AssertionError("Exceeded 64 MiB artifact budget")
        if self.server and self.server.snapshot()[1]:
            raise AssertionError("Synthetic server rejected a request; see bounded server receipt")

    def start(self):
        subprocess.run(["/usr/bin/codesign", "--verify", "--strict", str(self.binary)],
                       check=True, capture_output=True, timeout=20)
        self.report["signatureVerified"] = True
        self.server = SyntheticServer()
        self.report["server"] = {"host": "127.0.0.1", "port": self.server.port,
                                 "scope": "Owned ephemeral socket; only three tokenized synthetic routes"}
        super().start()

    def call(self, method, params=None):
        if method == "app.utilities.open":
            if self.initial_selection or params != {"id": self.tool}:
                raise AssertionError("Only initial empty route selection is API authorized")
        return super().call(method, params)

    def request_state(self, allow_error=False):
        state = self.call("app.utilities.inspect")
        if state.get("selected") != self.tool:
            raise AssertionError("Selected utility changed")
        result = state.get("requests")
        if not isinstance(result, dict) or result.get("route") != self.tool:
            raise AssertionError("Candidate lacks agreed bounded native request inspection")
        errors, jobs = result.get("error"), result.get("jobs")
        if (not isinstance(errors, dict) or not isinstance(jobs, dict)
                or not isinstance(result.get("busy"), bool)
                or any(not isinstance(errors.get(key), bool) for key in ("network", "import", "code", "export"))
                or any(not isinstance(jobs.get(key), bool) for key in ("offline", "queued", "network", "export"))):
            raise AssertionError("Candidate request inspection schema is incomplete")
        if any(errors[key] for key in ("network", "import", "code", "export")) and not allow_error:
            raise AssertionError("Native request operation failed; inspect owned UI")
        return result

    def ready(self, output=False):
        result = self.request_state(allow_error=True)
        if result["busy"]:
            return None
        if any(result["error"][key] for key in ("network", "import", "code", "export")):
            raise AssertionError("Native request operation failed; inspect owned UI")
        return result if not output or any((result.get(key) or {}).get("current") for key in ("response", "code")) else None

    def select_route(self, tool):
        if self.tool == tool:
            return
        if not self.initial_selection:
            self.tool = tool
            self.call("app.utilities.open", {"id": tool})
            self.initial_selection = True
        else:
            self.click("All utilities", exact=True)
            self.wait(lambda: self.call("app.utilities.inspect").get("selected") is None, "native catalogue navigation")
            self.edit_labelled("Search tools", TOOL_NAMES[tool])
            self.click(TOOL_NAMES[tool], exact=True)
            self.tool = tool
        self.report["attemptedTools"].append(tool)
        self.wait(lambda: self.request_state(allow_error=True), "native request workspace")
        self.setup_initial_window()

    def import_route(self, route):
        before = self.server.snapshot()[0]
        # Converter opens the importer on entry; HTTP exposes an explicit button.
        if self.tool == "http-client":
            self.click("Import cURL", exact=True)
        command = (f"curl --max-time 60 --connect-timeout 3 -H 'X-Native: request-harness' "
                   f"'{self.server.url(route)}'")
        self.edit_labelled("cURL command", command)
        self.wait(lambda: self.ax.focused_value_equals(command), "exact synthetic cURL editor")
        self.click("Apply import", exact=True)
        self.report["nativeActionsExecuted"] = True
        self.wait(self.ready, "native import completion")
        if self.server.snapshot()[0] != before:
            raise AssertionError("Import unexpectedly sent a request")
        self.mark("native-import-" + route, "Actual inline import; server observed no request")

    def send(self, route):
        # Explicitly set and AX-verify the synthetic URL before Send, so a failed
        # import cannot accidentally send the workspace's example endpoint.
        self.edit_labelled("Request URL", self.server.url(route))
        self.wait(lambda: self.ax.focused_value_equals(self.server.url(route)), "owned loopback URL before Send")
        before = self.server.snapshot()[0]
        self.click("Send request", exact=True)
        self.report["nativeActionsExecuted"] = True
        self.wait(lambda: len(self.server.snapshot()[0]) == len(before) + 1, "owned server receives native request")
        if self.server.snapshot()[0] != before + [route]:
            raise AssertionError("Native Send reached an unexpected synthetic route")

    def response(self, expected):
        def complete():
            state = self.ready()
            response = state.get("response") if state else None
            if not response or not response.get("current"):
                return None
            if response.get("status") != 200 or response.get("bytes") != len(expected):
                raise AssertionError("Response metadata differs from independent synthetic fixture")
            return state
        return self.wait(complete, "complete current response")

    def open_panel(self, label, action):
        self.click(label, exact=True)
        self.wait(lambda: self.ax.panel(action), "recognized owned " + action + " panel")
        self.panel = action

    def copy(self, label, expected, name):
        self.click(label, exact=True, locate_only=True)
        self.clipboard = ClipboardGuard(expected)
        self.clipboard.ready()
        self.click(label, exact=True)
        receipt = self.clipboard.finish()
        self.clipboard = None
        self.wait(self.ready, "native Copy completion")
        self.report.setdefault("clipboardChecks", []).append({"name": name, **receipt})
        self.mark(name)

    def save_body(self, expected, name, cancel_first=False):
        folder = self.output / name
        folder.mkdir(mode=0o700)
        destination = folder / "response.bin"
        before = self.response(expected)
        if cancel_first:
            self.open_panel("Save raw body", "Save")
            self.panel_event("keymod", 53, "")
            after = self.close_panel()
            if after.get("response") != before.get("response") or any(folder.iterdir()):
                raise AssertionError("Cancelled Save changed response or wrote a file")
            self.mark(name + "-save-cancel")
        self.open_panel("Save raw body", "Save")
        self.choose_path(folder, filename="response.bin")
        self.wait(destination.is_file, "synthetic new response export")
        if destination.is_symlink() or destination.read_bytes() != expected:
            raise AssertionError("Native Save did not preserve exact decoded entity bytes")
        self.report.setdefault("exports", []).append({"path": str(destination.relative_to(self.output)),
            "bytes": len(expected), "sha256": hashlib.sha256(expected).hexdigest()})
        self.mark(name + "-save-exact-bytes")

    def http(self):
        self.select_route("http-client")
        self.import_route("json")
        self.send("json")
        self.response(JSON_BODY)
        self.copy("Copy body", JSON_BODY.decode("utf-8"), "json-copy-preserves-large-integer-and-spacing")
        self.save_body(JSON_BODY, "json", cancel_first=True)
        self.import_route("raw")
        self.send("raw")
        self.response(RAW_BODY)
        self.copy("Copy Base64", base64.b64encode(RAW_BODY).decode("ascii"), "binary-copy-base64-exact")
        self.save_body(RAW_BODY, "raw")

    def converter(self):
        self.select_route("curl-converter")
        before = self.server.snapshot()[0]
        self.import_route("json")
        self.wait(lambda: ((self.ready() or {}).get("code") or {}).get("current"), "native generated code")
        state = self.request_state()
        if state["code"].get("target") != "curl":
            raise AssertionError("Expected initial cURL target; no inferred target selection")
        # Literal formatting contract, independently assembled from known options;
        # no production generator or API output is used to derive this golden.
        parts = ["curl", "--disable", "--globoff", "--proxy", "''", "--proto", "'=http,https'",
                 "--proto-redir", "'=http,https'", "--request", "'GET'", "--url",
                 "'" + self.server.url("json") + "'", "--max-time", "60", "--connect-timeout", "3",
                 "--header", "'X-Native: request-harness'"]
        expected = " \\\n  ".join(parts) + "\n"
        self.copy("Copy code", expected, "converter-copy-complete-curl-source")
        if self.server.snapshot()[0] != before:
            raise AssertionError("Offline converter unexpectedly sent a request")
        self.mark("converter-remains-offline")

    def cancel(self):
        self.select_route("http-client")
        self.import_route("slow")
        self.send("slow")
        self.wait(self.server.slow_started.is_set, "slow fixture held before headers")
        sent = self.server.snapshot()[0]
        self.select_route("curl-converter")
        if self.server.snapshot()[0] != sent:
            raise AssertionError("Route navigation unexpectedly sent another request")
        self.click("Cancel request", exact=True)
        def cancelled():
            state = self.request_state(allow_error=True)
            if state.get("busy") or state.get("cancelling"):
                return None
            if state.get("response") is not None:
                raise AssertionError("Cancelled request published a response")
            if not state["error"]["network"] or state["error"].get("class") != "cancelled":
                raise AssertionError("Cancellation lacks the explicit cancelled status")
            return state
        self.wait(cancelled, "native cancellation terminal state", seconds=10)
        self.wait(self.server.slow_disconnected.is_set, "owned request socket closed after cancellation", seconds=5)
        self.mark("native-cancel-slow-response-from-converter-without-publication")
        self.select_route("http-client")
        self.import_route("json")
        self.send("json")
        self.response(JSON_BODY)
        self.copy("Copy body", JSON_BODY.decode("utf-8"), "request-recovers-after-cancel")

    def finish(self):
        signal.alarm(0)
        if self.server:
            try:
                self.server.close()
                requests, failures = self.server.snapshot()
                self.report["server"].update(stopped=True, requests=requests, failures=failures,
                                             slowDisconnected=self.server.slow_disconnected.is_set())
                if failures:
                    self.report.update(status="failed", serverFailure=True)
            except Exception as error:
                self.report.update(status="failed", serverCleanupError=str(error))
        super().finish()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--helper", type=Path, default=HELPERS / "mobile-native-helper")
    parser.add_argument("--output", type=Path, default=ROOT / "artifacts/request-workspaces-verification/native")
    parser.add_argument("--only", choices=("all",) + SCOPES, default="all")
    parser.add_argument("--timeout", type=int, default=300)
    args = parser.parse_args()
    if sys.platform != "darwin" or not 90 <= args.timeout <= 300:
        parser.error("Requires macOS and timeout 90–300 seconds")
    run = RequestRun(args)
    def timeout(_signum, _frame):
        raise TimeoutError("Native request run exceeded deadline")
    signal.signal(signal.SIGALRM, timeout)
    signal.alarm(args.timeout - 60)
    try:
        run.start()
        for scope in SCOPES:
            if args.only in ("all", scope):
                run.report.setdefault("attemptedScopes", []).append(scope)
                getattr(run, scope)()
        run.report["status"] = "passed"
    except Exception as error:
        run.report.update(status="failed", error=str(error), nativePanel=run.panel)
        if run.ax is not None and run.panel:
            run.report["panelStructure"] = run.ax.structure_diagnostic()
    finally:
        run.finish()
    return 0 if run.report["status"] == "passed" else 1


if __name__ == "__main__":
    raise SystemExit(main())
