"""Resolve the shared Cargo cache without invoking Cargo or creating directories."""
import os
from pathlib import Path
import tomllib

root = Path(__file__).resolve().parent.parent
config = tomllib.loads((root / '.cargo/config.toml').read_text())
target = os.environ.get('CARGO_TARGET_DIR') or config.get('build', {}).get('target-dir', 'target')
path = Path(target).expanduser()
print((path if path.is_absolute() else root / path).resolve())
