#!/usr/bin/env python3
"""Synthetic camera framing and parent-exit checks; never starts a real camera."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import selectors
import struct
import subprocess
import time


def read_exact(stream, length, deadline):
    result = bytearray()
    with selectors.DefaultSelector() as selector:
        selector.register(stream, selectors.EVENT_READ)
        while len(result) < length:
            remaining = deadline - time.monotonic()
            if remaining <= 0 or not selector.select(remaining):
                raise AssertionError("Synthetic camera output timed out")
            chunk = os.read(stream.fileno(), length - len(result))
            if not chunk:
                raise AssertionError("Synthetic camera output ended early")
            result.extend(chunk)
    return bytes(result)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--helper", required=True, type=Path)
    parser.add_argument("--output", required=True, type=Path)
    args = parser.parse_args()
    helper = args.helper.resolve(strict=True)
    rejected = subprocess.run([str(helper)], capture_output=True, timeout=5)
    assert rejected.returncode == 2 and not rejected.stdout, "No-argument launch must not activate camera"
    child = subprocess.Popen([str(helper), "--self-test"], stdin=subprocess.PIPE,
                             stdout=subprocess.PIPE, stderr=subprocess.PIPE, bufsize=0)
    report = {"schemaVersion": 1, "helperSha256": hashlib.sha256(helper.read_bytes()).hexdigest(),
              "physicalCameraActivated": False, "checks": []}
    try:
        deadline = time.monotonic() + 10
        for expected_kind in (b"J", b"F"):
            kind = read_exact(child.stdout, 1, deadline)
            length, = struct.unpack(">I", read_exact(child.stdout, 4, deadline))
            assert kind == expected_kind and 0 < length <= (65536 if kind == b"J" else 4194304)
            data = read_exact(child.stdout, length, deadline)
            if kind == b"J":
                assert json.loads(data) == {"type": "status", "message": "Synthetic camera frame"}
            else:
                assert data[:2] == b"\xff\xd8" and data[-2:] == b"\xff\xd9", "Frame must be a complete JPEG"
            report["checks"].append({"packet": kind.decode(), "bytes": length, "status": "passed"})
        child.stdin.close()
        assert child.wait(timeout=5) == 0, "Parent EOF must terminate helper"
        report["checks"].append({"name": "parent-eof-stops-helper", "status": "passed"})
        report["checks"].append({"name": "no-argument-no-capture", "status": "passed"})
        report["status"] = "passed"
        args.output.parent.mkdir(parents=True, exist_ok=True)
        args.output.write_text(json.dumps(report, indent=2) + "\n")
        print(json.dumps(report))
    finally:
        if child.poll() is None:
            child.kill()
            child.wait(timeout=5)


if __name__ == "__main__":
    main()
