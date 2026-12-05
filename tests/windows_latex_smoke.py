#!/usr/bin/env python3
"""Exercise the Windows app's offline LaTeX compile, preview, and cancel flow.

Set POLYMATH_QA_BINARY to the packaged Windows executable being validated.
Pillow is used for the synthetic graphic and optional preview-pixel check.
This harness uses the app's control API and leaves the native Save PDF dialog
for interactive verification.
"""

from datetime import datetime, timezone
from functools import partial
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import subprocess
import tempfile
import time

from PIL import Image, ImageDraw


ROOT = Path(__file__).resolve().parents[1]
SPEC = importlib.util.spec_from_file_location('bridge', ROOT / 'packaging/agent_bridge.py')
assert SPEC and SPEC.loader
bridge = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(bridge)

GRAPHIC_COLOR = (226, 41, 139)
DOCUMENT = r'''\documentclass{article}
\usepackage[margin=25mm]{geometry}
\usepackage{amsmath,graphicx}
\begin{document}
Windows LaTeX smoke fixture. First build sentinel.
\input{chapters/section.tex}
\[E=mc^2\qquad\int_0^1 x^2\,dx=\frac{1}{3}\]
\begin{tabular}{lr}Item & Value\\Alpha & 42\\Beta & 17\end{tabular}
\par\includegraphics[width=55mm]{graphics/shapes.png}
\end{document}
'''


def sha256(path: Path) -> str:
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def snapshot(project: Path) -> dict[str, str | None]:
    return {
        path.relative_to(project).as_posix(): sha256(path) if path.is_file() else None
        for path in sorted(project.rglob('*'))
    }


def make_project(project: Path) -> tuple[Path, Path, Path]:
    (project / 'chapters').mkdir(parents=True)
    (project / 'graphics').mkdir()
    (project / 'chapters/section.tex').write_text('Relative include sentinel.\n', encoding='utf-8')
    art = Image.new('RGB', (240, 90), 'white')
    draw = ImageDraw.Draw(art)
    draw.rectangle((12, 12, 106, 78), fill=GRAPHIC_COLOR)
    draw.ellipse((126, 10, 213, 80), fill=(37, 147, 140))
    art.save(project / 'graphics/shapes.png')
    source = project / 'source with spaces.tex'
    source.write_text(DOCUMENT, encoding='utf-8', newline='\n')
    invalid = project / 'invalid command.latex'
    invalid.write_text(
        r'\documentclass{article}\begin{document}\notarealpolymathcommand\end{document}',
        encoding='utf-8',
    )
    endless = project / 'cancel build.ltx'
    endless.write_text(
        r'\documentclass{article}\begin{document}\loop\iftrue\repeat\end{document}',
        encoding='utf-8',
    )
    return source, invalid, endless


def wait_for(app, probe, description: str, timeout: float):
    deadline = time.monotonic() + timeout
    while True:
        if app.poll() is not None:
            raise RuntimeError(f'Polymath exited with {app.returncode} while waiting for {description}')
        result = probe()
        if result:
            return result
        if time.monotonic() >= deadline:
            raise TimeoutError(f'Timed out waiting for {description}')
        time.sleep(.1)


def connected(call):
    try:
        return call('app.inspect')
    except (OSError, json.JSONDecodeError):
        return None


def completed(app, call, source: Path, timeout: float = 140) -> dict:
    def finished():
        state = call('app.latex.inspect')['compiler']
        return state if not state['running'] else None

    status = wait_for(app, finished, f'compiler completion for {source.name}', timeout)
    assert Path(status['source']) == source, status
    assert len(status['log']) <= 65 * 1024, 'The compiler diagnostics exceeded the bounded reply size'
    return status


def show_preview(app, call, source: Path) -> dict:
    call('app.latex.preview', {'path': str(source)})
    previews = [item for item in call('app.latex.inspect')['previews'] if Path(item['source']) == source]
    assert len(previews) == 1, previews
    preview = previews[0]['id']
    call('app.reader.split', {'enabled': False})
    assert call('app.reader.select', {'id': preview})['active']

    def rendered():
        state = call('document.inspect', {'workspace': 'reader'})
        active = state.get('active')
        return state if active and not active.get('render_pending', True) else None

    state = wait_for(app, rendered, 'rendered compiled PDF', 30)
    doc = next(doc for doc in state['documents'] if doc['active'])
    assert doc['pages'] == 1 and not doc['dirty'], state
    assert not state['active']['page_errors'], state
    return {'id': preview, 'pages': doc['pages']}


def preview_pixels(call, output: Path) -> dict:
    if os.environ.get('POLYMATH_SKIP_SCREENSHOTS') == '1':
        return {'status': 'skipped by POLYMATH_SKIP_SCREENSHOTS'}
    path = output / 'compiled-preview.png'
    for attempt in range(3):
        try:
            call('ui.screenshot', {'path': str(path)})
        except RuntimeError as error:
            if 'Screenshot timed out' not in str(error):
                raise
            if attempt == 2:
                return {'status': 'unavailable', 'reason': str(error)}
            continue
        with Image.open(path) as image:
            colors = image.convert('RGB').getcolors(image.width * image.height) or []
        hits = sum(count for count, color in colors if all(
            abs(channel - expected) <= 12 for channel, expected in zip(color, GRAPHIC_COLOR)
        ))
        if hits >= 24:
            return {'status': 'passed', 'path': path.name, 'graphic_pixels': hits}
        time.sleep(.2)
    raise AssertionError('The known synthetic graphic did not appear in the compiled preview screenshot')


def check_work_clean(job_temp: Path) -> None:
    remaining = [path.name for path in job_temp.glob('polymath-latex-*')]
    assert not remaining, f'LaTeX left job directories after completion: {remaining}'


def exercise(app, call, project: Path, job_temp: Path, output: Path, receipt: dict, fixtures) -> None:
    source, invalid, endless = fixtures
    expected = snapshot(project)
    initial = wait_for(app, lambda: connected(call), 'authenticated control startup', 60)
    assert initial['workspace'] == 'home', initial
    initial_compiler = call('app.latex.inspect')['compiler']
    assert initial_compiler['available'] is True, f'Windows LaTeX runtime unavailable: {initial_compiler}'

    assert call('app.open', {'path': str(source)})['workspace'] == 'reader'
    detail = call('document.inspect', {'workspace': 'reader'})
    assert detail['kind'] == 'source' and detail['text'] == DOCUMENT, detail
    call('app.latex.compile')
    status = completed(app, call, source)
    assert status['state'] == 'ready', status
    first = show_preview(app, call, source)
    check_work_clean(job_temp)
    assert snapshot(project) == expected, 'The first build changed the project'
    receipt['checks']['compile_and_preview'] = first
    receipt['screenshots']['compiled_preview'] = preview_pixels(call, output)

    updated = DOCUMENT.replace('First build sentinel', 'Second build sentinel')
    source.write_text(updated, encoding='utf-8', newline='\n')
    expected[source.name] = sha256(source)
    call('app.latex.compile', {'path': str(source)})
    status = completed(app, call, source)
    assert status['state'] == 'ready', status
    second = show_preview(app, call, source)
    assert second['id'] != first['id'], second
    assert all(tab['id'] != first['id'] for tab in call('app.reader.tabs')['tabs'])
    check_work_clean(job_temp)
    receipt['checks']['recompile_replaces_clean_preview'] = second

    call('app.latex.compile', {'path': str(invalid)})
    status = completed(app, call, invalid)
    assert status['state'] == 'failed' and 'undefined' in status['log'].casefold(), status
    check_work_clean(job_temp)
    receipt['checks']['syntax_diagnostics'] = status['log'][:1500]

    call('app.latex.compile', {'path': str(endless)})
    observed = wait_for(app, lambda: list(job_temp.glob('polymath-latex-*')), 'the active LaTeX work directory', 20)
    assert len(observed) == 1, observed
    assert call('app.latex.inspect')['compiler']['running']
    started = time.monotonic()
    call('app.latex.cancel')
    status = completed(app, call, endless, timeout=15)
    assert status['state'] == 'failed' and 'cancelled' in status['log'].casefold(), status
    check_work_clean(job_temp)
    receipt['checks']['cancel_and_cleanup'] = {'elapsed_seconds': round(time.monotonic() - started, 3)}

    assert snapshot(project) == expected, 'Compilation changed the source files or project layout'
    receipt['checks']['source_integrity'] = expected


def run(candidate: Path, output: Path, receipt: dict, project: Path, fixtures) -> None:
    private_parent = Path(os.environ['LOCALAPPDATA']) / 'Polymath' / 'qa'
    private_parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix='latex control ', dir=private_parent) as private:
        scratch = Path(private)
        endpoint = scratch / 'control.json'
        job_temp = scratch / 'job temp'
        job_temp.mkdir()
        env = dict(os.environ, POLYMATH_NO_PREFS='1', PDFCRAFT_SYSTEM_FONTS='0',
                   POLYMATH_PREFS_PATH=str(scratch / 'prefs.json'),
                   POLYMATH_DATA_DIR=str(scratch / 'app data'), TEMP=str(job_temp), TMP=str(job_temp))
        call = partial(bridge.request, endpoint)
        with (output / 'app.log').open('wb') as log:
            app = subprocess.Popen([str(candidate), '--control', str(endpoint)], env=env, stdout=log, stderr=log)
            try:
                exercise(app, call, project, job_temp, output, receipt, fixtures)
                call('app.quit')
                assert app.wait(timeout=15) == 0, app.returncode
                check_work_clean(job_temp)
                assert not endpoint.exists(), 'Polymath left its private control file after normal quit'
            finally:
                if app.poll() is None:
                    try:
                        if endpoint.exists():
                            call('app.latex.cancel')
                            call('app.quit')
                        app.wait(timeout=5)
                    except (OSError, RuntimeError, json.JSONDecodeError, subprocess.TimeoutExpired):
                        if app.poll() is None:
                            app.kill()
                            app.wait(timeout=5)
                receipt['exit_code'] = app.returncode


def main() -> None:
    requested = os.environ.get('POLYMATH_QA_BINARY')
    if os.name != 'nt' or not requested or not Path(requested).is_file():
        raise SystemExit('Set POLYMATH_QA_BINARY to the Windows executable under test')
    candidate = Path(requested).resolve(strict=True)
    root = ROOT / 'target/windows-latex-qa'
    root.mkdir(parents=True, exist_ok=True)
    output = Path(tempfile.mkdtemp(prefix='run with spaces ', dir=root)).resolve()
    project = output / 'synthetic TeX project'
    fixtures = make_project(project)
    receipt = {'status': 'running', 'binary': str(candidate), 'exeSHA256': sha256(candidate),
               'native_save_pdf': 'untested: the harness has no Windows native dialog driver',
               'checks': {}, 'screenshots': {}}
    print(f'Windows LaTeX smoke artifacts: {output}', flush=True)
    try:
        run(candidate, output, receipt, project, fixtures)
        receipt['status'] = 'passed'
    except Exception as error:
        receipt['status'] = 'failed'
        receipt['error'] = f'{type(error).__name__}: {error}'
        raise
    finally:
        receipt['recorded_utc'] = datetime.now(timezone.utc).isoformat()
        path = output / 'receipt.json'
        path.write_text(json.dumps(receipt, indent=2) + '\n', encoding='utf-8')
        print(f'Receipt: {path}', flush=True)


if __name__ == '__main__':
    main()
