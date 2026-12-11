#!/usr/bin/env python3
"""Collect project, font and patched dependency notices into a platform package."""
from pathlib import Path
import argparse
import hashlib
import json
import os
import shutil
import subprocess
import tomllib

root = Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("destination", type=Path)
parser.add_argument("--target", choices=("windows", "android"))
args = parser.parse_args()
destination = args.destination.resolve()
if args.target == "android":
    # Versioned notices for the Java device-codec implementation. These remain
    # source controlled; generated APK assets can be rebuilt from this directory.
    android_notices = root / "android/licenses"
    for path in android_notices.rglob("*"):
        if path.is_file():
            target = destination / "android-media" / path.relative_to(android_notices)
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(path, target)
projects = {"polymath": root}
projects["polymath-pocket-voice"] = root / "crates/pocket-voice"
projects.update({name: root.parent / name for name in ("reader", "writer", "sheets", "slides", "lightcraft")})
projects["winit"] = root.parent / "framework/winit"
projects["craft-libs"] = root.parent / "framework/craft-libs"
projects["craft-libs-legacy"] = root.parent / "framework/craft-libs-legacy"
projects["egui"] = root.parent / "framework/egui"
projects.update({name: root / "vendor" / name for name in ("rfd", "arboard", "egui-shadcn", "egui_dock", "twitter_text_config", "quircs")})
# These embedded assets have their own notices; framework root licenses alone
# do not cover the bundled fonts or Adobe CMap compatibility data.
required_assets = {
    "polymath": [
        "assets/html-presentations/reveal-6.0.2/LICENSE",
        "crates/local-tools/data/developer-references/LICENSE-mime-db",
        "docs/testing/developer-reference-sources.json",
    ],
    "twitter_text_config": ["LICENSE", "UPSTREAM.json"],
    "quircs": ["LICENSE", "UPSTREAM.json", "PATCHES.md", ".cargo_vcs_info.json"],
    "egui": [
        "crates/epaint_default_fonts/fonts/UFL.txt",
        "crates/epaint_default_fonts/fonts/OFL.txt",
        "crates/epaint_default_fonts/fonts/Hack-Regular.txt",
        "crates/epaint_default_fonts/fonts/emoji-icon-font-mit-license.txt",
    ],
    "craft-libs": [
        "vendor/hayro-cmap/LICENSE-MIT",
        "vendor/hayro-cmap/LICENSE-APACHE",
        "vendor/hayro-cmap/assets/LICENSE.txt",
    ],
}
for name, source in projects.items():
    files = [*source.glob("LICENSE*"), *source.glob("ATTRIBUTION*"), *source.glob("NOTICE*")]
    for relative in required_assets.get(name, []):
        path = source / relative
        if not path.is_file():
            raise SystemExit(f"Missing required bundled asset license: {path}")
        files.append(path)
    for folder in (source / "assets/fonts", source / "assets/icons"):
        if folder.is_dir():
            files.extend(p for p in folder.rglob("*") if p.is_file() and any(word in p.name.upper() for word in ("LICENSE", "OFL", "COPYING")))
    for path in files:
        if path.is_file():
            target = destination / name / path.relative_to(source)
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(path, target)

# The original animation tools use the current craft-gif writer. Its framework
# licenses are copied above; retain the locked GIF encoder's registry notices too.
locked = tomllib.loads((root / "Cargo.lock").read_text())
def gif_package(reference):
    fields = reference.split()
    matches = [p for p in locked['package'] if p['name'] == fields[0]
               and (len(fields) == 1 or p['version'] == fields[1])]
    if len(matches) != 1:
        raise SystemExit(f'Ambiguous GIF notice dependency: {reference}')
    return matches[0]

gif_root = gif_package('craft-gif 0.1.0')
pending = [gif_package(d) for d in gif_root.get('dependencies', []) if d.split()[0] == 'gif']
registry = Path(os.environ.get('CARGO_HOME', Path.home() / '.cargo')) / 'registry/src'
seen = set()
gif_notices = []
gif_license_bytes = 0
while pending:
    package = pending.pop()
    key = (package['name'], package['version'])
    if key in seen:
        continue
    seen.add(key)
    if len(seen) > 32 or package.get('source') != 'registry+https://github.com/rust-lang/crates.io-index':
        raise SystemExit('Review the GIF notice dependency graph before packaging.')
    cached = sorted(registry.glob(f'*/{key[0]}-{key[1]}'))
    if not cached:
        raise SystemExit(f'Missing cached GIF license source: {key[0]}-{key[1]}')
    licenses = [p for p in cached[0].glob('LICENSE*') if p.is_file()]
    if not licenses:
        raise SystemExit(f'Missing GIF dependency license: {key[0]}-{key[1]}')
    records = []
    for path in licenses:
        data = path.read_bytes()
        gif_license_bytes += len(data)
        if gif_license_bytes > 2 * 1024**2:
            raise SystemExit('GIF dependency notices exceed their 2 MiB bound.')
        target = destination / 'gif-dependencies' / f'{key[0]}-{key[1]}' / path.name
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(data)
        records.append({'file': str(target.relative_to(destination)), 'sha256': hashlib.sha256(data).hexdigest()})
    gif_notices.append({'name': key[0], 'version': key[1], 'source': package['source'],
                        'packageChecksum': package.get('checksum'), 'licenses': records})
    pending.extend(gif_package(d) for d in package.get('dependencies', []))
gif_destination = destination / 'gif-dependencies'
gif_destination.mkdir(parents=True, exist_ok=True)
(gif_destination / 'manifest.json').write_text(json.dumps({'packages': gif_notices}, indent=2) + '\n')

# QR/barcode encoders are dependency-free with the selected feature sets.
# Copy notices from their exact locked versions, not the newest cached checkout.
code_notices = []
for name in ('qrcodegen', 'barcoders'):
    packages = [p for p in locked['package'] if p['name'] == name]
    if len(packages) != 1:
        raise SystemExit(f'Missing or ambiguous code encoder: {name}')
    package = packages[0]
    if package.get('dependencies') or package.get('source') != 'registry+https://github.com/rust-lang/crates.io-index':
        raise SystemExit(f'Review changed code encoder dependencies: {name}')
    sources = sorted(registry.glob(f"*/{name}-{package['version']}"))
    if not sources:
        raise SystemExit(f'Missing cached code encoder license: {name}')
    licenses = [(p.name, p.read_bytes()) for p in sources[0].glob('LICENSE*') if p.is_file()]
    if not licenses and name == 'qrcodegen':
        # This crate publishes its complete MIT notice in the source header.
        with (sources[0] / 'src/lib.rs').open('rb') as stream:
            header = stream.read(4096)
        end = header.find(b'*/')
        if not header.startswith(b'/*') or end < 0 or b'Permission is hereby granted' not in header[:end]:
            raise SystemExit('Review changed qrcodegen source-header license.')
        licenses = [('LICENSE-source-header.txt', header[:end + 2] + b'\n')]
    if not licenses:
        raise SystemExit(f'Missing code encoder license: {name}')
    records = []
    for filename, data in licenses:
        if len(data) > 128 * 1024:
            raise SystemExit(f'Code encoder license exceeds review bound: {name}')
        target = destination / 'code-encoders' / f"{name}-{package['version']}" / filename
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(data)
        records.append({'file': str(target.relative_to(destination)), 'sha256': hashlib.sha256(data).hexdigest()})
    code_notices.append({'name': name, 'version': package['version'],
                         'source': package['source'], 'packageChecksum': package['checksum'],
                         'licenses': records})
(destination / 'code-encoders' / 'manifest.json').write_text(json.dumps({'packages': code_notices}, indent=2) + '\n')

if args.target == "windows":
    # Print integrations use several pinned revisions. Copy the licenses from
    # exactly those checkouts rather than whichever revision was cached last.
    cargo_home = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo"))
    checkouts = cargo_home / "git/checkouts"
    locked = tomllib.loads((root / "Cargo.lock").read_text())
    for package in locked["package"]:
        name = package["name"]
        if name not in ("winprint", "craft-winprint-gdi"):
            continue
        source = package.get("source", "")
        if not source.startswith("git+https://github.com/storytold/winprint.rs?"):
            raise SystemExit(f"Unrecognized Windows print source: {source}")
        revision = source.rsplit("#", 1)[-1]
        checkout = None
        for candidate in sorted(checkouts.glob("winprint.rs-*/*")):
            if not candidate.is_dir() or not (candidate / ".git").exists():
                continue
            actual = subprocess.check_output(
                ["git", "-C", str(candidate), "rev-parse", "HEAD"], text=True
            ).strip()
            if actual == revision:
                checkout = candidate
                break
        if checkout is None:
            raise SystemExit(
                f"Missing locked {name} checkout {revision}; build the Windows target before packaging."
            )
        licenses = (
            ["crates/gdi/LICENSE-MIT", "crates/gdi/LICENSE-APACHE"]
            if name == "craft-winprint-gdi"
            else ["LICENSE.md"]
        )
        target = destination / f"{name}-{revision}"
        target.mkdir(parents=True, exist_ok=True)
        for relative in licenses:
            license_path = checkout / relative
            if not license_path.is_file():
                raise SystemExit(f"Missing Windows print license: {license_path}")
            shutil.copyfile(license_path, target / license_path.name)
        (target / "SOURCE.txt").write_text(f"{name}\n{source}\n")
