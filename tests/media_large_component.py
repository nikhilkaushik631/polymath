#!/usr/bin/env python3
"""Root-only bounded tests of fresh file-backed media sources, without the GUI host.

Compiles actual craft-audio and deckcraft-media against pinned cached dependencies.
No Cargo, installers, audio device, network access or whole sparse-file hashes.
"""
from __future__ import annotations
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import signal
import struct
import subprocess
import sys
import tempfile
import time
import tomllib

sys.dont_write_bytecode = True
from image_tools_component import TARGET, latest, matching_dependency, fingerprint, sha

ROOT = Path(__file__).resolve().parents[1]
MEDIA = (ROOT / '../slides/crates/media').resolve()
AUDIO = (ROOT / '../framework/craft-libs/crates/audio').resolve()
RESERVE = 3 * 1024**3
MAX_PHYSICAL = 512 * 1024**2
MAX_RSS = 256 * 1024**2


def physical_size(path):
    return sum(p.stat().st_blocks * 512 for p in path.rglob('*') if p.is_file())


def current_xml():
    source = str((ROOT / '../framework/craft-libs/crates/xml/src/lib.rs').resolve())
    matches = []
    for lib in (TARGET / 'deps').glob('libcraft_xml-*.rlib'):
        depfile = lib.with_name(lib.name.removeprefix('lib')).with_suffix('.d')
        if depfile.is_file() and source in depfile.read_text():
            matches.append(lib)
    if not matches:
        raise RuntimeError('No current-source craft_xml cached library')
    return max(matches, key=lambda p: p.stat().st_mtime)


def fixtures(directory, ffmpeg, run):
    directory.mkdir()
    wav = directory / 'large.wav'
    junk = 513 * 1024**2
    pcm = struct.pack('<hh', 4096, -8192) * 16000 + struct.pack('<hh', 12288, -16384) * 16000
    with wav.open('xb') as f:
        f.write(b'RIFF' + struct.pack('<I', 44 + junk + len(pcm)) + b'WAVEfmt ')
        f.write(struct.pack('<IHHIIHH', 16, 1, 2, 8000, 32000, 4, 16))
        f.write(b'JUNK' + struct.pack('<I', junk))
        f.seek(junk, 1)
        f.write(b'data' + struct.pack('<I', len(pcm)) + pcm)
    small = directory / 'base.mp4'
    run([ffmpeg, '-nostdin', '-v', 'error', '-f', 'lavfi', '-i', 'testsrc2=size=64x48:rate=8:duration=1',
         '-an', '-c:v', 'libx264', '-threads', '1', '-pix_fmt', 'yuv420p', '-bf', '0', '-g', '1',
         '-movflags', '+faststart', str(small)], 'fixture-video')
    video = directory / 'large.mp4'
    shutil.copyfile(small, video)
    with video.open('r+b') as f:
        f.seek(0, 2)
        f.write(struct.pack('>I', junk) + b'free')
        f.seek(junk - 9, 1)
        f.write(b'\0')
    (directory / 'empty.mp4').touch()
    (directory / 'directory.mp4').mkdir()
    assert all(p.stat().st_size > 512 * 1024**2 for p in (wav, video))
    assert physical_size(directory) < 2 * 1024**2, 'Sparse fixtures unexpectedly allocated storage'
    compressed = directory / 'compressed'
    compressed.mkdir()
    signal = 'aevalsrc=0.16*sin(2*PI*220*t)+0.11*sin(2*PI*731*t):s=48000:d=6'
    for filename, codec, container in [('tone.aac','aac','adts'),('tone.ogg','libvorbis','ogg'),('tone.opus','libopus','opus')]:
        run([ffmpeg,'-nostdin','-v','error','-f','lavfi','-i',signal,'-ac','1','-ar','48000','-c:a',codec,'-b:a','128k','-threads','1','-f',container,str(compressed/filename)], f'fixture-{codec}')
    assert physical_size(compressed) < 1024**2, 'Compressed seek fixtures exceed1MiB'
    return wav, video


def edges(path):
    with path.open('rb') as f:
        first = f.read(65536)
        f.seek(max(0, path.stat().st_size - 262144))
        last = f.read()
    return {'logical_bytes': path.stat().st_size, 'physical_bytes': path.stat().st_blocks * 512,
            'first_64k_sha256': hashlib.sha256(first).hexdigest(),
            'last_256k_sha256': hashlib.sha256(last).hexdigest()}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output-parent', type=Path, default=ROOT / 'artifacts/media-large-component')
    parser.add_argument('--plan', action='store_true', help='Resolve dependencies only; no compile, jobs or artifacts')
    args = parser.parse_args()
    anchor = latest('deckcraft_media')
    deps = {n: matching_dependency(anchor, 'deckcraft_media', n) for n in ('craft_media', 'craft_video', 'thiserror', 'image', 'log', 'symphonia')}
    audio_anchor = matching_dependency(anchor, 'deckcraft_media', 'craft_audio')
    features = set(json.loads(fingerprint(audio_anchor, 'craft_audio')['features']))
    features.update(['decode-native', 'aac-decode', 'alac-decode', 'opus-decode', 'ac3-decode', 'mpa-decode', 'mp3-decode'])
    audio_deps = {n: matching_dependency(audio_anchor, 'craft_audio', n) for n in ('craft_media', 'thiserror')}
    audio_deps.update(log=deps['log'], craft_xml=current_xml())
    # The current anchor intentionally has only opus-decode. Reject unhandled future optional dependencies.
    if features & {'symphonia', 'decode', 'rayon', 'serde'}:
        raise RuntimeError('Resolve the changed craft-audio optional dependency set before using this runner')
    feature_scope = 'Normal explicit-native craft-audio feature set. Unified Symphonia0.6.1 was not executed because no matching rlib is cached; no dependency download attempted.'
    if args.plan:
        print(json.dumps({'scope': __doc__, 'feature_scope':feature_scope, 'features': sorted(features), 'dependencies': {k: str(v) for k,v in deps.items()}, 'audio_dependencies': {k:str(v) for k,v in audio_deps.items()}}, indent=2))
        return
    if shutil.disk_usage(ROOT).free < RESERVE + 512 * 1024**2:
        raise RuntimeError('Need 3 GiB reserve plus512MiB bounded link headroom')
    args.output_parent.mkdir(parents=True, exist_ok=True)
    output = Path(tempfile.mkdtemp(prefix='run-', dir=args.output_parent)).resolve()
    source_paths = [ROOT/'tests/media_large_component.rs', Path(__file__), ROOT/'src/media_queue.rs', ROOT/'src/media_view.rs', MEDIA/'Cargo.toml', AUDIO/'Cargo.toml']
    source_paths += list((MEDIA/'src').rglob('*.rs')) + list((AUDIO/'src').rglob('*.rs')) + list((MEDIA/'tests/it').rglob('*.rs'))
    report = {'scope': __doc__, 'feature_scope': feature_scope, 'unified_symphonia_executed':False, 'status': 'running', 'sources': {os.path.relpath(p,ROOT):sha(p) for p in source_paths},
              'dependencies': {str(p):sha(p) for p in set(deps.values()) | set(audio_deps.values())},
              'features': sorted(features), 'steps': [], 'free_before':shutil.disk_usage(ROOT).free,
              'reserve_bytes':RESERVE, 'max_physical_evidence':MAX_PHYSICAL, 'max_driver_rss':MAX_RSS}
    child = None
    deadline = time.monotonic() + 600
    binaries = [output/'libcraft_audio.rlib', output/'libdeckcraft_media.rlib', output/'media-unit-tests', output/'queue-tests', output/'media-large-driver', output/'media-integration-tests']

    def run(command, label, allow_failure=False):
        nonlocal child
        log = output / f'{label}.log'
        record = {'label':label, 'command':[str(x) for x in command], 'log':log.name}
        report['steps'].append(record)
        env = os.environ.copy()
        workspace = MEDIA.parent.parent/'Cargo.toml'
        package_version = str(tomllib.loads(workspace.read_text())['workspace']['package']['version'])
        env.update(CARGO_PKG_NAME='deckcraft-media', CARGO_PKG_VERSION=package_version, CARGO_MANIFEST_DIR=str(MEDIA))
        with log.open('xb') as stream:
            child = subprocess.Popen(command, cwd=ROOT, env=env, stdout=stream, stderr=subprocess.STDOUT, start_new_session=True)
            while child.poll() is None:
                if time.monotonic()>deadline or shutil.disk_usage(ROOT).free<RESERVE or physical_size(output)>MAX_PHYSICAL or log.stat().st_size>8*1024**2:
                    raise RuntimeError('Time, storage reserve or bounded evidence budget reached')
                time.sleep(.1)
            code = child.returncode
            child = None
        record.update(exit_code=code, log_sha256=sha(log))
        if code and not allow_failure: raise RuntimeError(f'{label} failed; inspect {log}')
        return log

    def rustc(source, name, destination, dependencies, flags=()):
        command = ['rustc','--edition=2024','--crate-name',name,str(source),'-C','debuginfo=0','-C','strip=debuginfo','-L',f'dependency={output}','-L',f'dependency={TARGET/"deps"}',*flags]
        for name,path in dependencies.items(): command += ['--extern',f'{name}={path}']
        return command+['-o',str(destination)]

    try:
        audio_flags = ['--crate-type','rlib']
        for feature in sorted(features): audio_flags += ['--cfg',f'feature="{feature}"']
        run(rustc(AUDIO/'src/lib.rs','craft_audio',binaries[0],audio_deps,audio_flags),'compile-audio')
        deps['craft_audio'] = binaries[0]
        run(rustc(MEDIA/'src/lib.rs','deckcraft_media',binaries[1],deps,['--crate-type','rlib']),'compile-media')
        run(rustc(MEDIA/'src/lib.rs','deckcraft_media',binaries[2],deps,['--test']),'compile-media-tests')
        run([str(binaries[2]),'--test-threads=1'],'media-tests',allow_failure=True)
        run(rustc(MEDIA/'tests/it/main.rs','media_integration',binaries[5],{'deckcraft_media':binaries[1],'craft_media':deps['craft_media']},['--test']),'compile-media-integration')
        run([str(binaries[5]),'--test-threads=1'],'media-integration',allow_failure=True)
        run(rustc(ROOT/'src/media_queue.rs','media_queue',binaries[3],{'symphonia':deps['symphonia']},['--test']),'compile-queue-tests')
        run([str(binaries[3]),'--test-threads=1'],'queue-tests',allow_failure=True)
        run(rustc(ROOT/'tests/media_large_component.rs','media_large_driver',binaries[4],{'deckcraft_media':binaries[1],'craft_audio':binaries[0],'symphonia':deps['symphonia']}),'compile-driver')
        ffmpeg = next((p for p in [shutil.which('ffmpeg'),'/opt/homebrew/bin/ffmpeg','/usr/local/bin/ffmpeg'] if p and Path(p).is_file()),None)
        if not ffmpeg: raise RuntimeError('Local FFmpeg is required only to create the tiny independent H264 fixture')
        wav,video = fixtures(output/'fixtures',ffmpeg,run)
        before = {p.name:edges(p) for p in (wav,video)}
        report['compressed_fixtures'] = {p.name:{'sha256':sha(p),'bytes':p.stat().st_size} for p in (output/'fixtures/compressed').iterdir()}
        log = run(['/usr/bin/time','-l',str(binaries[4]),str(wav),str(video),str(output/'fixtures/compressed')],'driver',allow_failure=True)
        match = re.search(r'(\d+)\s+maximum resident set size',log.read_text())
        if not match: raise RuntimeError('macOS process peakRSS receipt missing')
        report['driver_peak_rss'] = int(match[1])
        if report['driver_peak_rss']>MAX_RSS: raise RuntimeError('Driver memory exceeded256MiB; investigate whole-input/PCM allocation')
        assert before == {p.name:edges(p) for p in (wav,video)}, 'Input edge bytes or lengths changed'
        report['fixtures'] = before
        changed = [name for name, digest in report['sources'].items() if sha(ROOT/name) != digest]
        if changed: raise RuntimeError(f'Sources changed during verification: {changed}')
        failed_steps = [step['label'] for step in report['steps'] if step['exit_code']]
        if failed_steps: raise RuntimeError(f'Test steps failed: {failed_steps}')
        report['sources_unchanged'] = True
        report['status'] = 'passed_component_only'
    except Exception as error:
        report['status'] = 'failed'
        report['error'] = f'{type(error).__name__}: {error}'
    finally:
        if child is not None:
            try: os.killpg(child.pid,signal.SIGTERM); child.wait(timeout=3)
            except (ProcessLookupError,subprocess.TimeoutExpired):
                try: os.killpg(child.pid,signal.SIGKILL); child.wait(timeout=3)
                except ProcessLookupError: pass
        report['physical_before_cleanup'] = physical_size(output)
        report['binary_hashes_before_retirement'] = {binary.name:sha(binary) for binary in binaries if binary.exists()}
        for binary in binaries:
            if binary.exists(): binary.unlink()
        if (output/'fixtures').exists(): shutil.rmtree(output/'fixtures')
        report['binaries_and_fixtures_retired'] = True
        report['free_after'] = shutil.disk_usage(ROOT).free
        (output/'report.json').write_text(json.dumps(report,indent=2)+'\n')
        print(json.dumps({'status':report['status'],'report':str(output/'report.json'),'error':report.get('error')}))
    if report['status']!='passed_component_only': raise SystemExit(1)

if __name__=='__main__': main()
