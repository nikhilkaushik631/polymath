#!/usr/bin/env python3
"""Test the real bundled desktop regex worker through owned loopback automation.

No build, OS clicks, clipboard, documents or external network. All input is
synthetic. An isolated candidate process group owns its worker descendants.
Reports contain checks/hashes only: no control token, regex source or test text.
A 90-second hard deadline includes an 80-second work budget plus cleanup.
"""
from __future__ import annotations

import argparse
import json
import os
from pathlib import Path
import shutil
import signal
import stat
import subprocess
import sys
import tempfile
import time

from utilities_catalogue_smoke import Candidate, CheckFailure, ROOT, digest, require, strict_json

FLOOR = 3 * 1024**3
ARTIFACT_LIMIT = 32 * 1024**2
TOTAL_SECONDS = 90
WORK_SECONDS = 80


class RuntimeCheck:
    def __init__(self, binary, folder, process, endpoint, deadline):
        self.binary, self.folder, self.process = binary, folder, process
        self.deadline = deadline
        self.candidate = Candidate(process, endpoint, deadline)
        self.seen_workers = set()
        self.worker_identities = {}

    def budget(self):
        require(time.monotonic() < self.deadline, "Runtime-check work deadline exceeded")
        require(shutil.disk_usage(self.folder).free >= FLOOR, "Stopped at the 3 GiB free-space reserve")
        size = 0
        for directory, _, files in os.walk(self.folder, followlinks=False):
            for name in files:
                entry = (Path(directory) / name).lstat()
                if stat.S_ISREG(entry.st_mode):
                    size += entry.st_size
                require(size <= ARTIFACT_LIMIT, "Runtime-check artifact budget exceeded")
        require(self.process.poll() is None, "Owned candidate exited unexpectedly")

    def workers(self):
        """Inspect only members of this freshly created, owned process group.

        macOS does not permit an unrelated session to join this group. No global
        process listing or unrelated command line is read. pgrep is observational.
        """
        self.budget()
        require(os.getpgid(self.process.pid) == self.process.pid, "Candidate process-group ownership changed")
        timeout = min(2.0, max(.05, self.deadline - time.monotonic()))
        scan = subprocess.run(["/usr/bin/pgrep", "-g", str(self.process.pid)],
                              stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=timeout)
        require(scan.returncode in (0, 1), "Could not inspect owned process group")
        require(len(scan.stdout) <= 4096, "Owned process listing exceeded limit")
        pids = [int(line) for line in scan.stdout.splitlines() if line.isascii() and line.isdigit()]
        require(len(pids) <= 32, "Unexpectedly many owned descendant processes")
        workers = set()
        for pid in pids:
            if pid == self.process.pid:
                continue
            # Verify membership again immediately before reading this PID's command.
            try:
                if os.getpgid(pid) != self.process.pid:
                    continue
            except ProcessLookupError:
                continue
            info = subprocess.run(["/bin/ps", "-ww", "-p", str(pid), "-o", "ppid=,pgid=,lstart=,command="],
                                  stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=timeout)
            require(len(info.stdout) <= 8192, "Owned process metadata exceeded limit")
            if info.returncode != 0 or not info.stdout.strip():
                continue  # Child exited between enumeration and inspection.
            columns = info.stdout.strip().split(None, 7)
            require(len(columns) == 8 and columns[0].isdigit() and columns[1].isdigit(),
                    "Invalid owned process metadata")
            if int(columns[1]) != self.process.pid:
                continue
            if columns[7] == f"{self.binary} --utility-regex-worker":
                # Include zombies: after a completed operation the parent must reap.
                workers.add(pid)
                self.worker_identities[pid] = (int(columns[1]), tuple(columns[2:7]), columns[7])
        self.seen_workers.update(workers)
        return workers

    def completed(self, text, pattern):
        self.budget()
        require(not self.workers(), "An earlier regex worker remains before the next case")
        started = time.monotonic()
        case_deadline = min(self.deadline, started + 12)
        self.candidate.call("app.utilities.run", {
            "id": "regex-library", "input": text,
            "parameters": {"action": "Test", "pattern": pattern, "flags": "g", "replace": "No", "replacement": ""},
        }, deadline=case_deadline)
        observed = set()
        while True:
            self.budget()
            observed.update(self.workers())
            state = self.candidate.call("app.utilities.inspect", deadline=case_deadline)
            require(state.get("selected") == "regex-library", "Selected tool changed during runtime check")
            require(type(state.get("running")) is bool, "Missing utility running state")
            if not state["running"]:
                break
            require(time.monotonic() < case_deadline, "Regex case exceeded its bounded wait")
            time.sleep(.025)
        # Completion is emitted only after the parent's OwnedChild drop/wait.
        require(not self.workers(), "Regex child remains alive or unreaped after operation completion")
        time.sleep(.05)
        require(not self.workers(), "Regex child reappeared after operation completion")
        return state, {"durationSeconds": round(time.monotonic() - started, 3),
                       "observedWorkerCount": len(observed), "workerCleanup": "verified-no-owned-worker"}

    def recovery(self):
        state, receipt = self.completed("alpha beta", r"\b\w+\b")
        require(state.get("error") is None, "Simple pattern failed after an earlier operation")
        result = strict_json(state.get("output", ""))
        require(result.get("count") == 2 and result.get("truncated") is False,
                "Simple recovery match count differs")
        require([row.get("text") for row in result.get("matches", [])] == ["alpha", "beta"],
                "Simple recovery result differs")
        return {"name": "subsequent-simple-success", "status": "passed", **receipt}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", required=True, type=Path, help="Existing candidate executable outside Applications")
    parser.add_argument("--output", type=Path, default=ROOT / "artifacts/developer-ids-time-verification/regex-runtime")
    args = parser.parse_args()
    started = time.monotonic()
    if sys.platform != "darwin":
        parser.error("This acceptance check requires macOS")
    binary = args.binary.expanduser().resolve(strict=True)
    if not binary.is_file() or not os.access(binary, os.X_OK) or binary.is_relative_to(Path("/Applications")):
        parser.error("Use an existing executable candidate outside Applications")
    args.output.mkdir(parents=True, exist_ok=True)
    require(shutil.disk_usage(args.output).free >= FLOOR, "Stopped before launch at the 3 GiB free-space reserve")
    output = Path(tempfile.mkdtemp(prefix="run-", dir=args.output.resolve()))
    scratch = output / "private"
    scratch.mkdir(mode=0o700)
    temporary, data = scratch / "tmp", scratch / "app-data"
    temporary.mkdir(mode=0o700)
    data.mkdir(mode=0o700)
    endpoint = scratch / "control.json"
    environment = {"PATH": "/usr/bin:/bin:/usr/sbin:/sbin", "TMPDIR": str(temporary),
                   "LANG": "en_US.UTF-8", "POLYMATH_NO_PREFS": "1", "PDFCRAFT_SYSTEM_FONTS": "0",
                   "POLYMATH_DATA_DIR": str(data)}
    if "HOME" in os.environ:
        environment["HOME"] = os.environ["HOME"]
    report = {"schemaVersion": 1, "status": "running", "binarySha256": digest(binary),
              "harnessSha256": digest(Path(__file__)), "checks": [], "hardDeadlineSeconds": TOTAL_SECONDS,
              "scope": "Actual owned candidate; authenticated loopback; synthetic regex data; no OS input",
              "limitations": ["Worker deadline is not an OS memory quota or security sandbox.",
                              "Two bounded pathological inputs do not exhaust regex engine behavior.",
                              "No Android, Windows, clipboard, file-picker or general UI acceptance."]}
    process = None
    check = None
    old_handler = signal.getsignal(signal.SIGALRM)
    old_timer = signal.getitimer(signal.ITIMER_REAL)

    def deadline(_number, _frame):
        raise CheckFailure("Total 90-second runtime-check deadline exceeded")

    signal.signal(signal.SIGALRM, deadline)
    signal.setitimer(signal.ITIMER_REAL, max(.05, started + TOTAL_SECONDS - time.monotonic()))
    try:
        process = subprocess.Popen([str(binary), "--control", str(endpoint)], cwd=scratch, env=environment,
                                   stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                                   start_new_session=True)
        report["ownedPid"] = process.pid
        check = RuntimeCheck(binary, scratch, process, endpoint, started + WORK_SECONDS)
        startup = min(started + 40, check.deadline)
        while True:
            check.budget()
            try:
                check.candidate.record()
                break
            except (FileNotFoundError, json.JSONDecodeError):
                require(time.monotonic() < startup, "Owned candidate startup timed out")
                time.sleep(.1)
        state, receipt = check.completed("synthetic", "[")
        require(isinstance(state.get("error"), str) and "Regex error" in state["error"],
                "Malformed pattern did not return a regex validation error")
        report["checks"].append({"name": "malformed-pattern-error", "status": "passed", **receipt})
        timeout_seen = False
        for index, pattern in enumerate((r"(a+)+$", r"(a|aa)+$"), start=1):
            state, receipt = check.completed("a" * 60 + "!", pattern)
            error = state.get("error")
            row = {"name": f"bounded-pathological-pattern-{index}", **receipt}
            if isinstance(error, str) and "three-second execution limit" in error:
                require(receipt["observedWorkerCount"] >= 1, "Timeout occurred without observing an owned regex child")
                row.update(status="passed", outcome="parent-timeout-observed")
                timeout_seen = True
            elif error is None:
                result = strict_json(state.get("output", ""))
                require(result.get("count") == 0, "Nonmatching pathological case returned matches")
                row.update(status="completed", outcome="engine-completed-without-parent-timeout")
            else:
                row.update(status="inconclusive", outcome="engine-rejected-before-parent-timeout")
            report["checks"].append(row)
            report["checks"].append(check.recovery())
            if timeout_seen:
                break
        report["timeoutObserved"] = timeout_seen
        report["observedWorkerCount"] = len(check.seen_workers)
        report["binarySha256After"] = digest(binary)
        require(report["binarySha256After"] == report["binarySha256"], "Candidate binary changed during runtime check")
        report["status"] = "passed" if timeout_seen else "inconclusive"
        if not timeout_seen:
            report["outcome"] = "Both bounded attempts finished or were rejected; parent timeout was not established."
    except (Exception, KeyboardInterrupt) as error:
        report.update(status="failed", error=str(error) if isinstance(error, CheckFailure) else type(error).__name__)
    finally:
        # Only the process group created above is ever signalled. Its root remains
        # an owned Popen child until wait() reaps it; no unrelated app PID is used.
        try:
            if process is not None and process.poll() is None:
                require(os.getpgid(process.pid) == process.pid, "Cleanup process-group ownership changed")
                os.killpg(process.pid, signal.SIGTERM)
                try:
                    process.wait(timeout=min(3, max(.05, started + TOTAL_SECONDS - time.monotonic())))
                except subprocess.TimeoutExpired:
                    if process.poll() is None and os.getpgid(process.pid) == process.pid:
                        os.killpg(process.pid, signal.SIGKILL)
                    process.wait(timeout=min(2, max(.05, started + TOTAL_SECONDS - time.monotonic())))
            # If the app exited unexpectedly, only a previously observed worker
            # with the same group, start time and exact private-worker command may
            # be signalled. Never enumerate or kill an unrelated app as fallback.
            if check is not None:
                for pid, identity in check.worker_identities.items():
                    info = subprocess.run(["/bin/ps", "-ww", "-p", str(pid), "-o", "ppid=,pgid=,lstart=,command="],
                                          capture_output=True, text=True, timeout=1)
                    columns = info.stdout.strip().split(None, 7)
                    if info.returncode == 0 and len(columns) == 8 and columns[1].isdigit():
                        current = (int(columns[1]), tuple(columns[2:7]), columns[7])
                        if current == identity:
                            try:
                                os.kill(pid, signal.SIGKILL)
                            except ProcessLookupError:
                                pass
            report["candidateCleanup"] = "owned-process-group-stopped" if process is not None else "not-launched"
        except (OSError, subprocess.TimeoutExpired, CheckFailure) as error:
            report.update(status="failed", cleanupError=type(error).__name__)
        finally:
            # Disposable endpoint and isolated data are removed, never copied to reports.
            shutil.rmtree(scratch)
            signal.setitimer(signal.ITIMER_REAL, 0)
            signal.signal(signal.SIGALRM, old_handler)
            if old_timer[0] > 0:
                signal.setitimer(signal.ITIMER_REAL, *old_timer)
        report["durationSeconds"] = round(time.monotonic() - started, 3)
        if report["durationSeconds"] > TOTAL_SECONDS:
            report.update(status="failed", deadlineExceeded=True)
        report_path = output / "report.json"
        report_path.write_text(json.dumps(report, indent=2) + "\n")
        print(json.dumps({"status": report["status"], "report": str(report_path)}))
    return {"passed": 0, "failed": 1, "inconclusive": 2}.get(report["status"], 1)


if __name__ == "__main__":
    raise SystemExit(main())
