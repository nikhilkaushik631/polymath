#!/usr/bin/env python3
"""Check startup-owner loss and termination without touching unrelated processes."""
import os
from pathlib import Path
import shutil
import signal
import socket
import subprocess
import tempfile
import time

supervisor = Path(os.environ.get("POLYMATH_VOICE_SUPERVISOR", "/tmp/polymath-voice-supervisor"))
with tempfile.TemporaryDirectory(prefix="polymath-voice-owner-qa-") as temporary:
    root = Path(temporary)
    binary = root / "PolymathVoicebox"
    shutil.copy2(supervisor, binary)
    runtime = root / "PolymathVoiceboxRuntime"
    runtime.write_text('#!/bin/sh\nif [ -n "$POLYMATH_VOICE_QA_SERVER" ]; then exec /usr/bin/python3 "$POLYMATH_VOICE_QA_SERVER" "$@"; fi\nsleep 60 &\nprintf "%s %s\\n" "$$" "$!" > "$POLYMATH_VOICE_QA_PIDS"\nwait\n')
    runtime.chmod(0o755)
    unrelated = subprocess.Popen(["/bin/sleep", "60"])
    try:
        for cause in ["owner-exit", "supervisor-signal", "listener-close"]:
            owner = subprocess.Popen(["/bin/sleep", "60"])
            record = root / (cause + ".txt")
            env = os.environ.copy()
            env["POLYMATH_VOICE_QA_PIDS"] = str(record)
            args = [str(binary), "--parent-pid", str(owner.pid)]
            if cause == "listener-close":
                reservation = socket.socket()
                reservation.bind(("127.0.0.1", 0))
                port = reservation.getsockname()[1]
                reservation.close()
                server = root / "slow-shutdown.py"
                server.write_text("import os,socket,subprocess,sys,time\nfrom pathlib import Path\ns=socket.socket();s.bind(('127.0.0.1',int(sys.argv[sys.argv.index('--port')+1])));s.listen()\nchild=subprocess.Popen(['/bin/sleep','60'])\nPath(os.environ['POLYMATH_VOICE_QA_PIDS']).write_text(str(os.getpid())+' '+str(child.pid))\ntime.sleep(1.2);s.close();time.sleep(60)\n")
                env["POLYMATH_VOICE_QA_SERVER"] = str(server)
                args += ["--port", str(port)]
            process = subprocess.Popen(args, env=env)
            try:
                deadline = time.monotonic() + 5
                while not record.exists():
                    assert process.poll() is None and time.monotonic() < deadline
                    time.sleep(0.05)
                leader, grandchild = map(int, record.read_text().split())
                assert os.getpgid(leader) == leader
                if cause == "owner-exit":
                    owner.terminate()
                    owner.wait(timeout=3)
                elif cause == "supervisor-signal":
                    process.send_signal(signal.SIGTERM)
                assert process.wait(timeout=8) == 0
                try:
                    os.killpg(leader, 0)
                except ProcessLookupError:
                    pass
                else:
                    raise AssertionError("Runtime process group remained after " + cause)
                assert unrelated.poll() is None
                if cause != "owner-exit":
                    assert owner.poll() is None
            finally:
                if owner.poll() is None:
                    owner.terminate()
                    owner.wait(timeout=3)
                if process.poll() is None:
                    process.kill()
                    process.wait(timeout=3)
        print("PASS: owner exit, supervisor termination and slow listener shutdown remove the runtime and child; unrelated processes remain.")
    finally:
        unrelated.terminate()
        unrelated.wait(timeout=3)
