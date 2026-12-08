"""Resolve the shared Cargo cache without invoking Cargo or creating directories."""
import os
from pathlib import Path
import tomllib

root = Path(__file__).resolve().parent.parent
config = tomllib.loads((root / '.cargo/config.toml').read_text())
target = os.environ.get('CARGO_TARGET_DIR') or config.get('build', {}).get('target-dir', 'target')
path = Path(target).expanduser()
# Keep the configured path stable when the shared cache lives behind a symlink.
# Resolving it to the SSD mount changes build-script paths and can force rebuilds.
path = Path(os.path.abspath(path if path.is_absolute() else root / path))
if path.is_symlink() and not path.exists():
    raise SystemExit(f"Build cache is unavailable: {path}. Connect and mount its storage before building.")
print(path)
