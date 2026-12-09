"""Print Reader test overrides using the host's patches and existing shared cache.

This reads configuration only: it does not run Cargo, write files or change locks.
"""
import json
import os
from pathlib import Path
import subprocess
import sys
import tomllib


root = Path(__file__).resolve().parent.parent
manifest = tomllib.loads((root / "Cargo.toml").read_text())
target = subprocess.check_output(
    [sys.executable, str(root / "packaging/build-path.py")], text=True
).strip()


def quote(value):
    return json.dumps(value, ensure_ascii=False)


lines = [
    "[build]",
    "jobs = 1",
    f"target-dir = {quote(target)}",
    "",
    "[profile.dev]",
    "opt-level = 0",
    "debug = 0",
    "incremental = false",
    "",
    '[profile.dev.package."*"]',
    "opt-level = 0",
    "debug = 0",
    "",
    "[profile.test]",
    "opt-level = 0",
    "debug = 0",
    "incremental = false",
    "",
    "[patch.crates-io]",
]
for name, patch in manifest["patch"]["crates-io"].items():
    if not isinstance(patch, dict) or set(patch) != {"path"}:
        raise SystemExit(f"Unsupported host patch {name!r}: expected a path-only override.")
    path = os.path.abspath(root / patch["path"])
    lines.append(f"{quote(name)} = {{ path = {quote(path)} }}")
print("\n".join(lines))
