#!/usr/bin/env python3
"""Refresh the public sibling-source snapshot without changing sibling Git state.

Run only after integration sources are frozen. No models, builds, cache directories,
private client settings, credentials or audio/documents are exported.
"""
from __future__ import annotations

import argparse
from datetime import datetime, timezone
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

ENGINES = ['reader', 'writer', 'sheets', 'slides', 'lightcraft', 'motion', 'voicebox', 'speech-engine']
FRAMEWORKS = ['framework/craft-libs', 'framework/craft-libs-legacy', 'framework/egui', 'framework/craft-i18n', 'framework/winit']
WINIT_PIN = 'a517b3846ee8457d84ee4975110bfda6797c44dc'
EXCLUDED_PARTS = {'.git', 'target', 'dist', 'build', 'out', 'artifacts', '.toolchains', 'node_modules', '.cache', '.gradle', 'venv', '.venv', '__pycache__', '.codex', '.claude', '.idea'}
EXCLUDED_NAMES = {'.mcp.json', 'local.properties', '.cargo-ok', '.DS_Store', 'credentials.json', 'credentials', 'token.json', 'tokens.json'}
PRIVATE_SUFFIXES = {'.key', '.pem', '.p12', '.pfx', '.jks', '.keystore', '.safetensors', '.onnx', '.gguf', '.ggml', '.pt', '.pth', '.bin', '.wav', '.mp3', '.m4a', '.mp4', '.mov', '.pdf', '.epub', '.docx', '.pptx', '.xlsx'}
SOURCE_SUFFIXES = {'.rs', '.py', '.toml', '.lock', '.json', '.json5', '.yaml', '.yml', '.md', '.txt', '.tsv', '.csv', '.ts', '.tsx', '.js', '.jsx', '.mjs', '.cjs', '.css', '.scss', '.html', '.xml', '.sh', '.bash', '.zsh', '.command', '.ps1', '.bat', '.cmd', '.c', '.h', '.cc', '.cpp', '.hpp', '.m', '.mm', '.swift', '.java', '.kt', '.kts', '.gradle', '.properties', '.cmake', '.in', '.plist', '.desktop', '.rc', '.svg', '.png', '.ico', '.icns', '.ttf', '.otf', '.woff', '.woff2', '.patch', '.sql', '.wgsl', '.glsl', '.frag', '.vert', '.metal', '.proto', '.ftl', '.ron'}
SECRET = re.compile(rb'-----BEGIN (?:RSA |EC |OPENSSH )?PRIVATE KEY-----|gh[pousr]_[A-Za-z0-9]{30,}|github_pat_[A-Za-z0-9_]{40,}|hf_[A-Za-z0-9]{30,}|AKIA[0-9A-Z]{16}')


def safe_source(name: str, tracked: bool, deleted: bool = False) -> bool:
    p = Path(name)
    if any(x in EXCLUDED_PARTS for x in p.parts) or p.name in EXCLUDED_NAMES or p.name.startswith('.env'):
        return False
    if deleted:
        return True  # Preserve removal of upstream artwork without exporting its content.
    if p.suffix.lower() in PRIVATE_SUFFIXES:
        return False
    return tracked or p.suffix.lower() in SOURCE_SUFFIXES or p.name.startswith(('LICENSE', 'COPYING', 'NOTICE', 'AUTHORS')) or p.name in {'Makefile', 'Dockerfile', '.gitignore', '.gitattributes', '.editorconfig', 'rustfmt.toml'}


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--variant', choices=['migration', 'egui-gpui-baseline'], required=True)
    parser.add_argument('--root', type=Path, help='Parent containing the source siblings')
    parser.add_argument('--winit-objects', type=Path, help='Existing pinned Git checkout underlying non-Git framework/winit')
    args = parser.parse_args()
    host = Path(__file__).resolve().parents[1]
    root = (args.root or host.parent).resolve()
    bundle = host / 'upstream'
    spec = importlib.util.spec_from_file_location('bootstrap', host / 'packaging/bootstrap-upstreams.py')
    api = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(api)
    run = api.run
    repos = []
    selected = ENGINES + (FRAMEWORKS if args.variant == 'migration' else [])
    # Publish generated directories only after all source patches verify offline.
    with tempfile.TemporaryDirectory(prefix='polymath-upstream-snapshot-') as tmp:
        stage = Path(tmp) / 'bundle'
        stage.mkdir()
        for name in selected:
            source = root / name
            objects_source = args.winit_objects if name == 'framework/winit' else source
            if objects_source is None:
                raise ValueError('--winit-objects is required for the migration snapshot')
            revision = WINIT_PIN if name == 'framework/winit' else run('git', 'rev-parse', 'HEAD', cwd=objects_source).decode().strip()
            url = 'https://github.com/storytold/winit.git' if name == 'framework/winit' else run('git', 'remote', 'get-url', 'origin', cwd=objects_source).decode().strip()
            if not re.fullmatch(r'https://github\.com/[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(?:\.git)?', url):
                raise ValueError(f'Expected public HTTPS upstream origin for {name}')
            base = {}
            for item in run('git', 'ls-tree', '-rz', '--full-tree', revision, cwd=objects_source).split(b'\0'):
                if item:
                    meta, path = item.split(b'\t', 1)
                    mode, kind, oid = meta.decode().split()
                    base[path.decode()] = (mode, oid)
            if name == 'framework/winit':
                # Compare a non-Git source copy to its exact cached upstream commit.
                candidates = set(base)
                for parent, dirs, files in os.walk(source, followlinks=False):
                    dirs[:] = [d for d in dirs if d not in EXCLUDED_PARTS]
                    candidates.update(str((Path(parent) / f).relative_to(source)) for f in files)
            else:
                candidates = set(x.decode() for x in run('git', 'diff', '--name-only', '-z', '--no-renames', 'HEAD', cwd=source).split(b'\0') if x)
                candidates.update(x.decode() for x in run('git', 'ls-files', '--others', '--exclude-standard', '-z', cwd=source).split(b'\0') if x)
            records, overlays, excluded = [], [], 0
            work = Path(tmp) / ('index-' + name.replace('/', '-'))
            run('git', 'init', '--quiet', str(work))
            env = os.environ.copy()
            for key in ('GIT_INDEX_FILE', 'GIT_DIR', 'GIT_WORK_TREE', 'GIT_OBJECT_DIRECTORY'):
                env.pop(key, None)
            env['GIT_ALTERNATE_OBJECT_DIRECTORIES'] = run('git', 'rev-parse', '--path-format=absolute', '--git-path', 'objects', cwd=objects_source).decode().strip()
            run('git', 'read-tree', revision, cwd=work, env=env)
            for rel in sorted(candidates):
                path = source / rel
                tracked = rel in base
                deleted = not path.exists() and not path.is_symlink()
                if not safe_source(rel, tracked, deleted):
                    excluded += 1
                    continue
                if path.is_symlink():
                    raise ValueError(f'Changed symlink requires explicit review: {name}/{rel}')
                if deleted:
                    if tracked:
                        run('git', 'update-index', '--force-remove', '--', rel, cwd=work, env=env)
                        records.append({'path': rel, 'state': 'deleted'})
                    continue
                if not path.is_file():
                    raise ValueError(f'Unsupported source entry: {name}/{rel}')
                content = path.read_bytes()
                if SECRET.search(content):
                    raise ValueError(f'Credential-like source content requires review: {name}/{rel}')
                if len(content) > 12 * 1024 * 1024:
                    raise ValueError(f'Large source file requires review: {name}/{rel}')
                mode = '100755' if path.stat().st_mode & 0o111 else '100644'
                oid = run('git', 'hash-object', '-w', '--stdin', cwd=work, env=env, data=content).decode().strip()
                if tracked and base[rel] == (mode, oid):
                    continue
                record = {'path': rel, 'state': 'modified' if tracked else 'added', 'mode': mode, 'sha256': hashlib.sha256(content).hexdigest(), 'bytes': len(content)}
                records.append(record)
                if tracked:
                    run('git', 'update-index', '--add', '--cacheinfo', mode, oid, rel, cwd=work, env=env)
                else:
                    overlay = {'path': rel, 'source': 'overlays/' + name + '/' + rel, 'mode': mode, 'sha256': record['sha256'], 'bytes': len(content)}
                    out = stage / overlay['source']
                    out.parent.mkdir(parents=True, exist_ok=True)
                    out.write_bytes(content)
                    out.chmod(0o755 if mode == '100755' else 0o644)
                    overlays.append(overlay)
            # Deleted upstream binary artwork needs only its exact old object ID;
            # avoid republishing megabytes of removed screenshots in a binary patch.
            removed = [r['path'] for r in records if r['state'] == 'deleted']
            changed = [r['path'] for r in records if r['state'] == 'modified']
            diff_args = ('git', 'diff', '--cached', '--full-index', '--no-ext-diff', '--no-textconv', '--no-renames')
            patch = b''
            if changed:
                patch += run(*diff_args, '--binary', revision, '--', *changed, cwd=work, env=env)
            if removed:
                patch += run(*diff_args, revision, '--', *removed, cwd=work, env=env)
            patch_info = None
            if patch:
                patch_rel = 'patches/' + name.replace('/', '-') + '.patch'
                out = stage / patch_rel
                out.parent.mkdir(parents=True, exist_ok=True)
                out.write_bytes(patch)
                patch_info = {'path': patch_rel, 'sha256': hashlib.sha256(patch).hexdigest(), 'bytes': len(patch)}
            repo = {'path': name, 'url': url, 'revision': revision, 'patch': patch_info, 'overlay': overlays, 'changes': records, 'excluded_local_entries': excluded}
            api.stage_overlay(stage, repo, work, env)
            repo['result_tree'] = run('git', 'write-tree', cwd=work, env=env).decode().strip()
            api.validate_bundle(stage, repo)
            api.verify_patch(stage, repo, objects_source)
            api.verify_source(source, repo)
            repos.append(repo)
            print(f'{name}: {len(records)} changed source entries, {len(overlays)} overlays, {len(patch)} patch bytes; offline tree verified', flush=True)
        manifest = {'schema': 1, 'variant': args.variant, 'generated_utc': datetime.now(timezone.utc).isoformat(), 'layout': 'Checkouts are siblings of the Polymath host; framework checkouts are under sibling framework/.', 'scope': 'Public integration source and licensed build assets only. No models, private Raphael embedding, recordings, documents, runtime executables, build outputs or local client credentials.', 'verification': 'Every patch applied against its exact pinned local object tree in a disposable index/object store; overlay hashes and reconstructed Git tree verified without network or builds.', 'repositories': repos}
        for dirname in ('patches', 'overlays'):
            old = bundle / dirname
            if old.exists():
                shutil.rmtree(old)  # This script owns only generated bundle directories.
            new = stage / dirname
            if new.exists():
                shutil.copytree(new, old)
        (bundle / 'manifest.json').write_text(json.dumps(manifest, indent=2) + '\n')
        receipt = {'variant': args.variant, 'repositories': len(repos), 'changed_entries': sum(len(r['changes']) for r in repos), 'overlay_files': sum(len(r['overlay']) for r in repos), 'patch_bytes': sum((r['patch'] or {}).get('bytes', 0) for r in repos), 'overlay_bytes': sum(e['bytes'] for r in repos for e in r['overlay']), 'manifest_sha256': api.digest(bundle / 'manifest.json'), 'offline_patch_verification': 'passed', 'source_hash_verification': 'passed', 'credential_signature_scan': 'no matches in exported changed source; not a security audit'}
        (bundle / 'verification.json').write_text(json.dumps(receipt, indent=2) + '\n')
        print(json.dumps(receipt, indent=2))


if __name__ == '__main__':
    main()
