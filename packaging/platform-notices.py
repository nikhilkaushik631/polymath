#!/usr/bin/env python3
"""Collect project, font and patched dependency notices into a platform package."""
from pathlib import Path
import argparse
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
projects.update({name: root / "vendor" / name for name in ("rfd", "arboard", "egui-shadcn", "egui_dock", "twitter_text_config")})
# These embedded assets have their own notices; framework root licenses alone
# do not cover the bundled fonts or Adobe CMap compatibility data.
required_assets = {
    "polymath": ["assets/html-presentations/reveal-6.0.2/LICENSE"],
    "twitter_text_config": ["LICENSE", "UPSTREAM.json"],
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
