#!/usr/bin/env python3
"""Stage the owner's existing Raphael voice for a private, offline Android APK.

No network, model download, voice conversion, or source recording is involved.
Generated assets are ignored by Git; this is not a public voice distribution.
"""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
HUB = Path(os.environ.get("HF_HUB_CACHE", Path.home() / ".cache/huggingface/hub"))
MODEL_REV = "db04f0e653473e5c7333c69686ac92b7460b0c1d"
TOKEN_REV = "08ffc58775e62aad9409511b9591c9af626270f3"
ASSETS = (
    ("model.safetensors", "POLYMATH_RAPHAEL_MODEL", HUB / f"models--kyutai--pocket-tts/snapshots/{MODEL_REV}/languages/english_18m_2026-10/model.safetensors", 111728528, "0232b521bda3a94068855bc0d8d8b5c93f9058fbdfb2778678f08dda1009ce76"),
    ("tokenizer.model", "POLYMATH_RAPHAEL_TOKENIZER", HUB / f"models--kyutai--pocket-tts-without-voice-cloning/snapshots/{TOKEN_REV}/languages/english_18m_2026-10/tokenizer.model", 59339, "d461765ae179566678c93091c5fa6f2984c31bbe990bf1aa62d92c64d91bc3f6"),
    ("voice.safetensors", "POLYMATH_RAPHAEL_VOICE", Path.home() / "Library/Application Support/Polymath/PocketTTS/samantha.safetensors", 5211792, "5d1351a8f3ec316ce821605757eec225afbf890c6bc6600234517de45e72a8a5"),
)


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def main():
    # Verify every input before changing the previously staged voice pack.
    sources = []
    for name, variable, default, size, checksum in ASSETS:
        source = Path(os.environ.get(variable, default)).resolve(strict=True)
        if source.stat().st_size != size or digest(source) != checksum:
            raise SystemExit(f"Raphael asset differs from the approved local voice: {name}")
        sources.append((name, source, size, checksum))
    destination = ROOT / "android/app/src/main/assets/raphael"
    destination.mkdir(parents=True, exist_ok=True)
    for name, source, size, checksum in sources:
        target = destination / name
        if target.is_file() and target.stat().st_size == size and digest(target) == checksum:
            continue
        fd, temporary = tempfile.mkstemp(prefix=".voice-", dir=destination)
        os.close(fd)
        temporary = Path(temporary)
        try:
            # APFS copy-on-write avoids another full physical model copy.
            cloned = False
            if os.uname().sysname == "Darwin":
                temporary.unlink()
                cloned = subprocess.run(["/bin/cp", "-c", str(source), str(temporary)],
                                        stderr=subprocess.DEVNULL).returncode == 0
            if not cloned:
                shutil.copyfile(source, temporary)
            temporary.chmod(0o600)
            if digest(temporary) != checksum:
                raise RuntimeError(f"Staged Raphael checksum mismatch: {name}")
            temporary.replace(target)
        finally:
            temporary.unlink(missing_ok=True)
    manifest = {"name": "Raphael (Pocket Fast)", "sampleRate": 24000,
                "playbackRate": 0.85, "pitch": 1.0,
                "files": [{"name": name, "size": size, "sha256": checksum}
                          for name, _, size, checksum in sources]}
    stage = destination / ".manifest.tmp"
    stage.write_text(json.dumps(manifest, indent=2) + "\n")
    stage.replace(destination / "manifest.json")
    notices = ROOT / "android/app/src/main/assets/licenses/raphael"
    notices.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(ROOT / "assets/licenses/Pocket-Raphael-NOTICE.txt", notices / "NOTICE.txt")
    print(f"Verified and staged Raphael: {sum(s[2] for s in sources):,} bytes; no downloads.")


if __name__ == "__main__":
    main()
