#!/usr/bin/env python3
"""Provision or verify the pinned public OCR models for Windows packages."""

import argparse
from dataclasses import dataclass
import hashlib
import os
from pathlib import Path
import subprocess
import tempfile


ROOT = Path(__file__).resolve().parents[1]
DEFAULT = ROOT / ".toolchains/windows-ocr/models"
MODEL_BASE = "https://ocrs-models.s3-accelerate.amazonaws.com"
LICENSE_URL = "https://creativecommons.org/licenses/by-sa/4.0/legalcode.txt"
TIMEOUT = 60


@dataclass(frozen=True)
class Asset:
    name: str
    url: str
    sha256: str
    max_bytes: int


# Publisher URLs and SHA-256 pins from Reader's ATTRIBUTION.toml.
ASSETS = (
    Asset(
        "text-detection.onnx", f"{MODEL_BASE}/text-detection.onnx",
        "a917b23dbd9524b465df7e922641b3ff2981623df4ded5a0234004ef2fee7cfe", 16 * 1024**2,
    ),
    Asset(
        "text-recognition.onnx", f"{MODEL_BASE}/text-recognition.onnx",
        "86c145c2edb96c8caed5b1ebb8f44d706408922211451c309c625157dd6061c5", 16 * 1024**2,
    ),
    Asset(
        "CC-BY-SA-4.0.txt", LICENSE_URL,
        "28a9529c7d0bb4dc51f4bf5c116a3d16ef247a052f7591466768ddf563fd1cf5", 128 * 1024,
    ),
)
ATTRIBUTION = f"""Polymath's Scan & OCR uses these models unchanged.

text-detection.onnx: Ocrs text detection model
text-recognition.onnx: Ocrs text recognition model
Author: Robert Knight (ocrs-models; trained on HierText, CC BY-SA 4.0)
Publisher files: {MODEL_BASE}/text-detection.onnx
                 {MODEL_BASE}/text-recognition.onnx
Source: https://github.com/robertknight/ocrs/blob/0c826441362a701c55560fefc17bf356b6d1037e/ocrs/examples/download-models.sh
Model card: https://huggingface.co/robertknight/ocrs/blob/df0edd170279ab971b53e094c627255a87e1a503/README.md
License: CC BY-SA 4.0 ({LICENSE_URL}; full text in CC-BY-SA-4.0.txt)
""".encode()


def matches(path: Path, asset: Asset) -> bool:
    if path.is_symlink() or not path.is_file() or path.stat().st_size > asset.max_bytes:
        return False
    with path.open("rb") as file:
        return hashlib.file_digest(file, "sha256").hexdigest() == asset.sha256


def download(asset: Asset, destination: Path) -> None:
    # Reader's asset fetcher also uses curl. The license server rejects Python's default client.
    curl = "curl.exe" if os.name == "nt" else "curl"
    try:
        subprocess.run([
            curl, "--disable", "--fail", "--silent", "--show-error", "--location",
            "--proto", "=https", "--proto-redir", "=https", "--connect-timeout", "10",
            "--max-time", str(TIMEOUT), "--max-filesize", str(asset.max_bytes),
            "--output", str(destination), "--", asset.url,
        ], check=True, timeout=TIMEOUT + 5)
    except subprocess.CalledProcessError as error:
        raise ValueError(f"Could not download {asset.name} (curl exit {error.returncode})") from error
    except subprocess.TimeoutExpired as error:
        raise TimeoutError(f"Downloading {asset.name} exceeded {TIMEOUT} seconds") from error
    if destination.stat().st_size > asset.max_bytes:
        raise ValueError(f"Download exceeds the size limit: {asset.name}")


def provision(directory: Path, *, verify_only: bool) -> None:
    if not verify_only:
        directory.mkdir(parents=True, exist_ok=True)
    for asset in ASSETS:
        target = directory / asset.name
        if matches(target, asset):
            continue
        if verify_only:
            raise ValueError(f"Missing or invalid OCR asset: {target}")
        print(f"Fetching {asset.name}", flush=True)
        with tempfile.TemporaryDirectory(prefix=".ocr-stage-", dir=directory) as stage:
            staged = Path(stage) / asset.name
            download(asset, staged)
            if not matches(staged, asset):
                raise ValueError(f"SHA-256 mismatch for {asset.name}; expected {asset.sha256}")
            os.replace(staged, target)

    notice = directory / "ATTRIBUTION.txt"
    if (not notice.is_symlink() and notice.is_file() and
            notice.stat().st_size == len(ATTRIBUTION) and notice.read_bytes() == ATTRIBUTION):
        return
    if verify_only:
        raise ValueError(f"Missing or invalid OCR attribution: {notice}")
    with tempfile.TemporaryDirectory(prefix=".ocr-stage-", dir=directory) as stage:
        staged = Path(stage) / notice.name
        staged.write_bytes(ATTRIBUTION)
        os.replace(staged, notice)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--destination", type=Path, default=DEFAULT,
                        help="directory containing the model and notice files")
    parser.add_argument("--verify-only", action="store_true", help="verify the cache without network access")
    args = parser.parse_args()
    try:
        provision(args.destination, verify_only=args.verify_only)
        for asset in ASSETS:
            print(f"{asset.name}: {(args.destination / asset.name).stat().st_size} bytes, SHA-256 {asset.sha256}")
        print(f"Verified OCR models and notices in {args.destination}")
    except (OSError, ValueError) as error:
        raise SystemExit(str(error)) from error


if __name__ == "__main__":
    main()
