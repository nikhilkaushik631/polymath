#!/usr/bin/env python3
"""Exercise the packaged request child against owned loopback fixtures, without GUI input.

This verifies the signed worker entrypoint and byte protocol, not native Send,
the parent cancellation supervisor, trusted TLS success, or file dialogs.
Import and --help have no launch or network side effects.
"""
from __future__ import annotations

import argparse
import gzip
import hashlib
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
from pathlib import Path
import shutil
import ssl
import struct
import subprocess
import threading
import time

ROOT = Path(__file__).resolve().parents[1]
RAW = b"\x00signed-worker\xff\x80\r\nend"
JSON_BODY = b'{ "integer": 9007199254740993, "label": "caf\xc3\xa9" }\r\n'


def sha256(path):
    result = hashlib.sha256()
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            result.update(block)
    return result.hexdigest()


def run(app, output):
    if output.exists():
        raise ValueError("Choose a fresh evidence directory")
    binary = app / "Contents/MacOS/Polymath"
    if not binary.is_file() or binary.is_symlink():
        raise ValueError("Expected a real packaged Polymath executable")
    if shutil.disk_usage(app).free < 3.5 * 1024**3:
        raise RuntimeError("Below 3.5 GiB start reserve")
    subprocess.run(["/usr/bin/codesign", "--verify", "--deep", "--strict", str(app)],
                   check=True, capture_output=True, timeout=60)
    output.mkdir(parents=True)
    received = []
    report = {"status": "running", "binarySha256": sha256(binary), "cases": [],
              "scope": "Signed child only; owned loopback HTTP and untrusted TLS. No GUI input or parent-supervisor acceptance.",
              "externalRequests": 0, "nativeInput": False}
    receipt = output / "report.json"

    def save():
        receipt.write_text(json.dumps(report, indent=2) + "\n")

    class Handler(BaseHTTPRequestHandler):
        protocol_version = "HTTP/1.1"

        def log_message(self, *_args):
            pass

        def do_GET(self):
            received.append(self.path)
            self.close_connection = True
            if len(received) > 10 or self.path not in ("/raw", "/json", "/gzip", "/redirect", "/status"):
                self.send_error(400)
                return
            body = JSON_BODY if self.path == "/json" else RAW
            status = 418 if self.path == "/status" else 200
            if self.path == "/redirect":
                body, status = b"", 302
            elif self.path == "/gzip":
                body = gzip.compress(RAW, mtime=0)
            self.send_response(status)
            self.send_header("Content-Length", str(len(body)))
            self.send_header("Connection", "close")
            if self.path == "/redirect":
                self.send_header("Location", "/raw")
            if self.path == "/gzip":
                self.send_header("Content-Encoding", "gzip")
            self.end_headers()
            self.wfile.write(body)

    servers = []
    threads = []
    try:
        server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
        server.daemon_threads = True
        tls_server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
        tls_server.daemon_threads = True
        context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
        fixtures = ROOT / "crates/request-host/tests/fixtures"
        context.load_cert_chain(fixtures / "loopback-cert.pem", fixtures / "loopback-key.pem")
        tls_server.socket = context.wrap_socket(tls_server.socket, server_side=True)
        for owned in (server, tls_server):
            servers.append(owned)
            thread = threading.Thread(target=owned.serve_forever, kwargs={"poll_interval": 0.1}, daemon=True)
            threads.append(thread)
            thread.start()
        for index, route in enumerate(("raw", "json", "gzip", "redirect", "status", "untrusted-tls")):
            if shutil.disk_usage(app).free < 3 * 1024**3:
                raise RuntimeError("Below 3 GiB runtime reserve")
            tls = route == "untrusted-tls"
            port = tls_server.server_port if tls else server.server_port
            request = {"method": "GET", "url": f"{'https' if tls else 'http'}://127.0.0.1:{port}/{'raw' if tls else route}",
                       "headers": [], "suppressedHeaders": [], "body": {"mode": "none", "base64": ""},
                       "redirects": {"follow": True, "max": 2}, "timeoutMs": 3000,
                       "connectTimeoutMs": 1000, "compressed": True, "notes": []}
            ticket = {"instance": 41, "revision": index, "generation": index + 1}
            payload = json.dumps({"request": request, "receiveBudget": 1024**2, "ticket": ticket}).encode()
            frame = b"PMREQ001" + struct.pack(">Q", len(payload)) + payload
            started = time.monotonic()
            child = subprocess.run([str(binary), "--polymath-request-worker"], input=frame,
                                   capture_output=True, timeout=10, env={}, cwd="/")
            wire = child.stdout
            if child.returncode or len(wire) < 16 or wire[:8] != b"PMRES001" or len(wire) > 2 * 1024**2:
                raise AssertionError(f"{route}: invalid worker completion")
            length = struct.unpack(">Q", wire[8:16])[0]
            if length > 256 * 1024 or len(wire) < 16 + length:
                raise AssertionError(f"{route}: invalid metadata frame")
            metadata = json.loads(wire[16:16 + length])
            body = wire[16 + length:]
            row = {"route": route, "elapsedSeconds": round(time.monotonic() - started, 3),
                   "workerExit": child.returncode, "stderrBytes": len(child.stderr)}
            if tls:
                if metadata.get("kind") != "failed" or metadata["error"]["class"] != "connection" or body:
                    raise AssertionError("Untrusted TLS certificate must fail without body bytes")
                row["failureClass"] = metadata["error"]["class"]
            else:
                expected = JSON_BODY if route == "json" else RAW
                details = metadata.get("metadata", {})
                if metadata.get("kind") != "success" or body != expected or details.get("ticket") != ticket:
                    raise AssertionError(f"{route}: result bytes or ticket differ")
                if details["status"] != (418 if route == "status" else 200) or details["decodedBytes"] != len(expected):
                    raise AssertionError(f"{route}: status or decoded count differs")
                if details["redirectsFollowed"] != (1 if route == "redirect" else 0):
                    raise AssertionError(f"{route}: redirect count differs")
                row.update(status=details["status"], bodySha256=hashlib.sha256(body).hexdigest(),
                           bodyBytes=len(body), redirects=details["redirectsFollowed"])
            row["passed"] = True
            report["cases"].append(row)
            save()
        if received != ["/raw", "/json", "/gzip", "/redirect", "/raw", "/status"]:
            raise AssertionError("Unexpected loopback request sequence")
        report.update(status="passed", loopbackRequests=received)
    except Exception as error:
        report.update(status="failed", error=str(error))
        raise
    finally:
        for server in servers:
            server.shutdown()
            server.server_close()
        for thread in threads:
            thread.join(timeout=2)
        save()
    return report


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--app", required=True, type=Path)
    parser.add_argument("--output", required=True, type=Path)
    args = parser.parse_args()
    print(json.dumps(run(args.app.resolve(), args.output.resolve()), indent=2))
