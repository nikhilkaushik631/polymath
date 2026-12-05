#!/usr/bin/env python3
"""Explicitly provision or verify Polymath's offline Windows Whisper model."""

import argparse
import hashlib
import os
from pathlib import Path
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
DEFAULT = ROOT / ".toolchains/windows-speech"
MODEL = "ggml-small-q5_1.bin"
MODEL_URL = f"https://huggingface.co/ggerganov/whisper.cpp/resolve/main/{MODEL}"
MODEL_BYTES = 190_085_487
MODEL_SHA256 = "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb"
DOWNLOAD_TIMEOUT = 240

ATTRIBUTION = f"""Polymath uses the multilingual Whisper small-q5_1 model unchanged.

Original model: OpenAI Whisper (https://github.com/openai/whisper).
GGML conversion: ggerganov/whisper.cpp (https://huggingface.co/ggerganov/whisper.cpp).
Publisher file: {MODEL_URL}
SHA-256: {MODEL_SHA256}
License: MIT (full text in Whisper-MIT.txt).
""".encode()


def matches_model(path: Path) -> bool:
    if path.is_symlink() or not path.is_file() or path.stat().st_size != MODEL_BYTES:
        return False
    with path.open("rb") as file:
        return hashlib.file_digest(file, "sha256").hexdigest() == MODEL_SHA256


def download(path: Path) -> None:
    curl = "curl.exe" if os.name == "nt" else "curl"
    subprocess.run([
        curl, "--disable", "--fail", "--silent", "--show-error", "--location",
        "--proto", "=https", "--proto-redir", "=https", "--connect-timeout", "15",
        "--max-time", str(DOWNLOAD_TIMEOUT), "--max-filesize", str(MODEL_BYTES),
        "--output", str(path), "--", MODEL_URL,
    ], check=True, timeout=DOWNLOAD_TIMEOUT + 5)


def maintain_notice(path: Path, content: bytes, verify_only: bool) -> None:
    if (not path.is_symlink() and path.is_file() and path.stat().st_size == len(content)
            and path.read_bytes() == content):
        return
    if verify_only:
        raise ValueError(f"Missing or invalid Whisper notice: {path}")
    path.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix=".notice-stage-", dir=path.parent) as work:
        temporary = Path(work) / path.name
        temporary.write_bytes(content)
        os.replace(temporary, path)


def provision(destination: Path, *, verify_only: bool) -> None:
    model = destination / "models" / MODEL
    if not matches_model(model):
        if verify_only:
            raise ValueError(f"Missing or invalid Whisper model: {model}")
        model.parent.mkdir(parents=True, exist_ok=True)
        print(f"Fetching {MODEL}", flush=True)
        with tempfile.TemporaryDirectory(prefix=".model-stage-", dir=model.parent) as work:
            temporary = Path(work) / MODEL
            download(temporary)
            if not matches_model(temporary):
                raise ValueError(f"Whisper model size or SHA-256 mismatch; expected {MODEL_SHA256}")
            os.replace(temporary, model)
    notices = destination / "licenses"
    maintain_notice(notices / "Whisper-MIT.txt",
                    (ROOT / "assets/licenses/Whisper-MIT.txt").read_bytes(), verify_only)
    maintain_notice(notices / "ATTRIBUTION.txt", ATTRIBUTION, verify_only)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--destination", type=Path, default=DEFAULT,
                        help="runtime root containing the models and licenses directories")
    parser.add_argument("--verify-only", action="store_true", help="validate the assets without network access")
    args = parser.parse_args()
    try:
        provision(args.destination, verify_only=args.verify_only)
    except (OSError, ValueError, subprocess.SubprocessError) as error:
        raise SystemExit(f"Whisper asset preparation failed: {error}") from error
    print(f"Verified {args.destination / 'models' / MODEL}: {MODEL_BYTES:,} bytes, SHA-256 {MODEL_SHA256}")
    print(f"Verified license and attribution in {args.destination / 'licenses'}")


if __name__ == "__main__":
    main()
