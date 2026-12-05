#!/usr/bin/env python3
"""Check installed Windows startup isolation and clean window close.

Set POLYMATH_QA_BINARY to the installed executable. The test uses synthetic
profiles, native process/TCP inspection, and an explicitly enabled control
endpoint for the close check. It sends no desktop input.
"""

from datetime import datetime, timezone
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time


ROOT = Path(__file__).resolve().parents[1]
SPEC = importlib.util.spec_from_file_location('bridge', ROOT / 'packaging/agent_bridge.py')
assert SPEC and SPEC.loader
bridge = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(bridge)

ACTIONS = 'polymathwindowsactions.exe'
WINDOWS = Path(os.environ.get('WINDIR', 'C:/Windows'))
NETSTAT = WINDOWS / 'System32/netstat.exe'
POWERSHELL = WINDOWS / 'System32/WindowsPowerShell/v1.0/powershell.exe'
INSPECT = r'''
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)
$subject = [int]$env:POLYMATH_QA_PROCESS_ID
$nodes = @(Get-CimInstance Win32_Process -Property Name,ProcessId,ParentProcessId,CreationDate)
$tree = @{}
$tree[$subject] = $true
do {
    $count = $tree.Count
    foreach ($node in $nodes) {
        if ($tree.ContainsKey([int]$node.ParentProcessId)) { $tree[[int]$node.ProcessId] = $true }
    }
} while ($tree.Count -ne $count)
$owned = @(foreach ($node in $nodes) {
    if ($node.ProcessId -ne $subject -and $tree.ContainsKey([int]$node.ProcessId)) {
        $child = Get-Process -Id $node.ProcessId -ErrorAction SilentlyContinue
        [ordered]@{ pid = $node.ProcessId; parent = $node.ParentProcessId; name = $node.Name
                    created = $node.CreationDate.ToUniversalTime().Ticks
                    window = [bool]($child -and $child.MainWindowHandle -ne 0) }
    }
})
$process = Get-Process -Id $subject -ErrorAction SilentlyContinue
[ordered]@{ children = $owned; title = $process.MainWindowTitle; responding = $process.Responding;
            window = [bool]($process -and $process.MainWindowHandle -ne 0) } | ConvertTo-Json -Compress -Depth 4
'''


def run_inspection(arguments, **kwargs):
    return subprocess.run(arguments, capture_output=True, check=True, timeout=10,
                          creationflags=subprocess.CREATE_NO_WINDOW, **kwargs).stdout


def inspect_process(pid: int) -> dict:
    output = run_inspection([POWERSHELL, '-NoLogo', '-NoProfile', '-NonInteractive', '-Command', INSPECT],
                            env={**os.environ, 'POLYMATH_QA_PROCESS_ID': str(pid)})
    return json.loads(output.decode('utf-8-sig'))


def tcp_listeners(pids: set[int]) -> list[str]:
    output = run_inspection([NETSTAT, '-ano']).decode('ascii', errors='replace')
    addresses = []
    for line in output.splitlines():
        fields = line.split()
        # A TCP listener has an unspecified peer with port zero, regardless of
        # the language Windows uses for the listening state's display label.
        if (len(fields) == 5 and fields[0] == 'TCP' and fields[-1].isdigit()
                and int(fields[-1]) in pids and fields[2] in ('0.0.0.0:0', '[::]:0')):
            addresses.append(fields[1])
    return addresses


def wait_for(probe, description: str, app=None, timeout: float = 30):
    deadline = time.monotonic() + timeout
    while True:
        if app is not None and app.poll() is not None:
            raise RuntimeError(f'Polymath exited with code {app.returncode} before {description}')
        result = probe()
        if result:
            return result
        if time.monotonic() >= deadline:
            raise TimeoutError(f'Timed out waiting for {description}')
        time.sleep(.15)


def private_env(profile: Path) -> dict:
    env = {key: value for key, value in os.environ.items() if not key.upper().startswith('POLYMATH_')}
    local, roaming, temp = (profile / name for name in ('Local', 'Roaming', 'Temp'))
    for path in (local, roaming, temp):
        path.mkdir(parents=True)
    env.update(LOCALAPPDATA=str(local), APPDATA=str(roaming), TEMP=str(temp), TMP=str(temp),
               POLYMATH_DATA_DIR=str(profile / 'app-data'), POLYMATH_PREFS_PATH=str(profile / 'preferences.json'))
    return env


def sha256(path: Path) -> str:
    with path.open('rb') as handle:
        return hashlib.file_digest(handle, 'sha256').hexdigest()


def ready(pid: int):
    state = inspect_process(pid)
    if state['window'] and state['responding'] and state['title'].endswith('Reader'):
        if any(child['name'].casefold() == ACTIONS for child in state['children']):
            return state
    return None


def check_children(app_pid: int, children: list[dict]) -> dict:
    actions = [child for child in children if child['name'].casefold() == ACTIONS]
    assert len(actions) == 1 and actions[0]['parent'] == app_pid and not actions[0]['window'], children
    action = actions[0]
    # Windows can create a system console host even when the Actions helper
    # has no visible console. An unexpected helper or any visible child fails.
    assert all(child == action or (child['name'].casefold() == 'conhost.exe'
                                   and child['parent'] == action['pid'] and not child['window'])
               for child in children), children
    return action


def wait_children_reaped(app: subprocess.Popen, children: list[dict]) -> None:
    owned = {(child['pid'], child['created']) for child in children}

    def children_stopped():
        current = inspect_process(app.pid)['children']
        return not any((child['pid'], child['created']) in owned for child in current)

    wait_for(children_stopped, 'Actions helper and its descendants to stop', timeout=8)


def discovery_files(profile: Path) -> list[Path]:
    found = []
    for path in profile.rglob('*.json'):
        if path.stat().st_size > 16384:
            continue
        try:
            item = json.loads(path.read_text(encoding='utf-8-sig'))
        except (OSError, ValueError):
            continue
        if isinstance(item, dict) and {'host', 'port', 'token'} <= item.keys():
            found.append(path)
    return found


def exercise(binary: Path, source: Path, profile: Path, output: Path, control: bool) -> dict:
    endpoint = profile / 'private-control.json'
    arguments = [binary, '--control', endpoint, source] if control else [binary, source]
    label = 'controlled' if control else 'normal'
    children = []
    with (output / f'{label}.log').open('wb') as log:
        app = subprocess.Popen(arguments, env=private_env(profile), cwd=profile, stdout=log, stderr=log)
        try:
            state = wait_for(lambda: ready(app.pid), 'responsive Reader and Actions helper', app)
            children.extend(state['children'])
            child = check_children(app.pid, state['children'])
            result = {'windowTitle': state['title'], 'responding': state['responding'], 'actionsPID': child['pid']}
            if control:
                wait_for(endpoint.is_file, 'private control endpoint', app)
                connection = json.loads(endpoint.read_text(encoding='utf-8'))
                assert connection['pid'] == app.pid and connection['host'] == '127.0.0.1'
                observed = tcp_listeners({app.pid, *(process['pid'] for process in children)})
                assert observed == [f'127.0.0.1:{connection["port"]}'], observed
                state = bridge.request(endpoint, 'app.inspect')
                assert state['workspace'] == 'reader' and Path(state['source']['path']) == source, state
                assert state['dirtyWorkspaces'] == [], state
                assert bridge.request(endpoint, 'app.dictation.global')['enabled'] is False
                assert bridge.request(endpoint, 'app.window.close') == {'background': False}
                assert app.wait(timeout=20) == 0
                assert not endpoint.exists(), 'Controlled close left a discovery file'
                result.update(openedExactSource=True, globalDictationEnabled=False, loopbackListenerObserved=True,
                              closeBackground=False, closeExit=app.returncode, endpointRemoved=True)
            else:
                for sample in range(3):
                    if sample:
                        time.sleep(.4)
                        state = inspect_process(app.pid)
                        assert app.poll() is None and state['window'] and state['responding'], state
                        children.extend(process for process in state['children'] if process not in children)
                    active_child = check_children(app.pid, state['children'])
                    assert active_child == child, 'Actions helper unexpectedly restarted'
                    assert not tcp_listeners({app.pid, *(process['pid'] for process in state['children'])}), (
                        'Normal launch opened a TCP listener'
                    )
                    assert not discovery_files(profile), 'Normal launch created a control discovery file'
                app.terminate()
                app.wait(timeout=8)
                result.update(tcpListenerSamples=3, listenersObserved=0, discoveryFilesObserved=0,
                              recorderOrDictationChildrenObserved=0, terminatedByFixture=True)
        finally:
            if app.poll() is None:
                try:
                    children.extend(process for process in inspect_process(app.pid)['children'] if process not in children)
                finally:
                    app.terminate()
                    app.wait(timeout=8)
            if children:
                wait_children_reaped(app, children)
    result.update(actionsReaped=True, observedChildNames=sorted({process['name'] for process in children}))
    return result


def main() -> None:
    if sys.platform != 'win32':
        raise SystemExit('This smoke test runs on Windows.')
    supplied = os.environ.get('POLYMATH_QA_BINARY')
    if not supplied or not Path(supplied).is_file():
        raise SystemExit('Set POLYMATH_QA_BINARY to the installed Windows executable under test.')
    binary = Path(supplied).resolve()
    if not (binary.parent / 'PolymathWindowsActions.exe').is_file():
        raise SystemExit('The candidate must have its packaged Actions helper beside it.')
    executable_hash = sha256(binary)
    expected_hash = os.environ.get('POLYMATH_QA_BINARY_SHA256')
    if expected_hash and executable_hash != expected_hash.lower():
        raise SystemExit('Candidate executable SHA-256 differs from POLYMATH_QA_BINARY_SHA256.')
    artifacts = ROOT / 'artifacts/platform-build'
    artifacts.mkdir(parents=True, exist_ok=True)
    output = Path(tempfile.mkdtemp(prefix='windows-launch-smoke-', dir=artifacts)).resolve()
    print(f'Windows launch smoke artifacts: {output}', flush=True)
    qa = Path(os.environ['LOCALAPPDATA']) / 'Polymath' / 'qa'
    qa.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix='launch smoke ', dir=qa) as scratch:
        scratch = Path(scratch).resolve()
        source = scratch / 'launch argument with spaces.txt'
        source.write_text('Synthetic Windows launch smoke text.\nRead-only Reader fixture.\n', encoding='utf-8')
        source_hash = sha256(source)
        normal = exercise(binary, source, scratch / 'normal', output, control=False)
        controlled = exercise(binary, source, scratch / 'controlled', output, control=True)
        assert sha256(source) == source_hash, 'The source fixture changed'
    receipt = output / 'receipt.json'
    receipt.write_text(json.dumps({
        'checkedAt': datetime.now(timezone.utc).isoformat(), 'binary': str(binary), 'binarySHA256': executable_hash,
        'sourceSHA256': source_hash, 'sourceUnchanged': True, 'privateProfilesRemoved': not scratch.exists(),
        'normal': normal, 'controlled': controlled,
    }, indent=2) + '\n', encoding='utf-8')
    print(f'PASS: normal launch stayed local, default dictation stayed off, and controlled close exited. {receipt}')


if __name__ == '__main__':
    main()
