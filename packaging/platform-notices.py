#!/usr/bin/env python3
"""Collect project, font and patched dependency notices into a platform package."""
from pathlib import Path
import shutil
import sys

root = Path(__file__).resolve().parents[1]
destination = Path(sys.argv[1]).resolve()
projects = {"polymath": root}
projects.update({name: root.parent / name for name in ("reader", "writer", "sheets", "slides", "lightcraft")})
projects["winit"] = root.parent / "reader/vendor/winit"
projects.update({name: root / "vendor" / name for name in ("rfd", "arboard", "egui-shadcn")})
for name, source in projects.items():
    files = [*source.glob("LICENSE*"), *source.glob("ATTRIBUTION*"), *source.glob("NOTICE*")]
    for folder in (source / "assets/fonts", source / "assets/icons"):
        if folder.is_dir():
            files.extend(p for p in folder.rglob("*") if p.is_file() and any(word in p.name.upper() for word in ("LICENSE", "OFL", "COPYING")))
    for path in files:
        if path.is_file():
            target = destination / name / path.relative_to(source)
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(path, target)
