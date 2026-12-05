#!/usr/bin/env python3
"""Provision or verify the public LuxTTS CPU snapshots used by Windows Voicebox."""

import argparse
import hashlib
import os
from pathlib import Path
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
DEFAULT = ROOT / ".toolchains/windows-voicebox/models"
HUB = "https://huggingface.co"
TIMEOUT = 900

# The publisher's immutable tree supplies sizes and Git blob SHA-1 (40 digits)
# or LFS SHA-256 (64 digits). This includes only files the CPU inference path uses.
SNAPSHOTS = {
    "YatharthS/LuxTTS": (
        "527f245a276a0eb42ea103a7a512bcfd771eb9b6",
        (
            ("README.md", 1462, "00de9cac96ec29c09f718b1e0fb0bc4444144fb0"),
            ("config.json", 697, "013bd157061a155827570f829f850e8ca6832a00"),
            ("fm_decoder.onnx", 477534010, "4510d4f5f049f14ef80207fca695e13c820e2cea61635f402954950bc62b1e3c"),
            ("text_encoder.onnx", 17633735, "495eca2d5f8a911f5c361bcce5bd55cdd2508ccdd26ce3e9bf1d3c29eb974861"),
            ("tokens.txt", 2570, "3ef098352493407e31b57858f71a9e09a3a65198"),
            ("vocoder/config.yaml", 752, "b8ccfab8b62a9a1bc5f190e4623d75a119263dc5"),
            ("vocoder/vocos.bin", 63972079, "116b9875a0369d6a0156d752b4548121fe75fdc81d39943e81c46ac9bfa72d11"),
        ),
    ),
    "openai/whisper-tiny": (
        "169d4a4341b33bc18d8881c4b69c2e104e1cc0af",
        (
            ("README.md", 19787, "0ebbf1f524ea117e0fd826f593cde4be3897f70f"),
            ("added_tokens.json", 34604, "e3d256c988462aa153dcabe2aa38b8e9b436c06f"),
            ("config.json", 1983, "417aa9de49a132dd3eb6a56d3be2718b15f08917"),
            ("generation_config.json", 3747, "4b26dd66b8f7bca37d851d259fdc118315cacc62"),
            ("merges.txt", 493869, "6038932a2a1f09a66991b1c2adae0d14066fa29e"),
            ("model.safetensors", 151061672, "7ebd0e69e78190ffe1438491fa05cc1f5c1aa3a4c4db3bc1723adbb551ea2395"),
            ("normalizer.json", 52666, "dd6ae819ad738ac1a546e9f9282ef325c33b9ea0"),
            ("preprocessor_config.json", 184990, "c2048dfa9fd94a052e62e908d2c4dfb18534b4d2"),
            ("special_tokens_map.json", 2194, "bf69932dca4b3719b59fdd8f6cc1978109509f6c"),
            ("tokenizer.json", 2480466, "1e95340ff836fad1b5932e800fb7b8c5e6d78a74"),
            ("tokenizer_config.json", 282683, "d13b786c04765fb1a06492b53587752cd67665ea"),
            ("vocab.json", 835550, "d7016e21da8776c8a9d577d0f559600f09a240eb"),
        ),
    ),
}


def matches(path, size, checksum):
    if path.is_symlink() or not path.is_file() or path.stat().st_size != size:
        return False
    with path.open("rb") as file:
        if len(checksum) == 64:
            return hashlib.file_digest(file, "sha256").hexdigest() == checksum
        digest = hashlib.sha1(f"blob {size}\0".encode())
        digest.update(file.read())
        return digest.hexdigest() == checksum


def download(url, path, size):
    curl = "curl.exe" if os.name == "nt" else "curl"
    subprocess.run([
        curl, "--disable", "--fail", "--silent", "--show-error", "--location",
        "--proto", "=https", "--proto-redir", "=https", "--connect-timeout", "15",
        "--max-time", str(TIMEOUT), "--max-filesize", str(size), "--output", str(path),
        "--", url,
    ], check=True, timeout=TIMEOUT + 5)


def ensure_text(path, content, verify_only):
    if (not path.is_symlink() and path.is_file() and path.stat().st_size == len(content)
            and path.read_bytes() == content):
        return
    if verify_only:
        raise ValueError(f"Missing or invalid local Voicebox metadata: {path}")
    path.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix=".voicebox-stage-", dir=path.parent) as stage:
        staged = Path(stage) / path.name
        staged.write_bytes(content)
        os.replace(staged, path)


def provision(root, *, verify_only):
    credits = ["Polymath uses these unmodified Apache-2.0 model files for local LuxTTS CPU inference.\n"]
    for repo, (revision, files) in SNAPSHOTS.items():
        cache = root / ("models--" + repo.replace("/", "--"))
        snapshot = cache / "snapshots" / revision
        for name, size, checksum in files:
            path = snapshot / name
            if matches(path, size, checksum):
                continue
            if verify_only:
                raise ValueError(f"Missing or invalid model file: {path}")
            path.parent.mkdir(parents=True, exist_ok=True)
            url = f"{HUB}/{repo}/resolve/{revision}/{name}"
            print(f"Fetching {repo}/{name} ({size:,} bytes)", flush=True)
            with tempfile.TemporaryDirectory(prefix=".voicebox-stage-", dir=path.parent) as stage:
                staged = Path(stage) / path.name
                download(url, staged, size)
                if not matches(staged, size, checksum):
                    raise ValueError(f"Pinned model file does not match: {repo}/{name}")
                os.replace(staged, path)
        ensure_text(cache / "refs/main", revision.encode(), verify_only)
        credits.append(f"{repo}: {HUB}/{repo}/tree/{revision}\nModel card: models--{repo.replace('/', '--')}/snapshots/{revision}/README.md\n")
        print(f"Verified {repo} at {revision}, {sum(size for _, size, _ in files):,} bytes")
    notices = root / "licenses"
    ensure_text(notices / "Apache-2.0.txt", (ROOT / "LICENSE-APACHE").read_bytes(), verify_only)
    ensure_text(notices / "ATTRIBUTION.txt", "\n".join(credits).encode(), verify_only)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--destination", type=Path, default=DEFAULT, help="Hugging Face Hub cache directory")
    parser.add_argument("--verify-only", action="store_true", help="validate both snapshots without network access")
    args = parser.parse_args()
    try:
        provision(args.destination.resolve(), verify_only=args.verify_only)
    except (OSError, ValueError, subprocess.SubprocessError) as error:
        raise SystemExit(f"Voicebox model provisioning failed: {error}") from error


if __name__ == "__main__":
    main()
