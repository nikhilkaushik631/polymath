"""Offline packaged helper smoke check; glyph identity has separate visual evidence."""
import hashlib
import json
import os
from pathlib import Path
import struct
import subprocess


def invoke(binary, request):
    process = subprocess.Popen([str(binary)], stdin=subprocess.PIPE,
                               stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                               cwd="/", env={})
    try:
        raw, stderr = process.communicate(json.dumps(request).encode(), timeout=10)
    except subprocess.TimeoutExpired:
        process.kill()
        process.communicate()
        raise AssertionError("Icon text helper exceeded its deadline") from None
    assert len(stderr) <= 65536
    assert 12 <= len(raw) <= 12 + 8192 + 4 * 1024 * 1024
    assert raw[:8] == b"PICON1\r\n"
    length, = struct.unpack("<I", raw[8:12])
    assert 0 < length <= 8192 and len(raw) >= 12 + length
    header = json.loads(raw[12:12 + length])
    return process.returncode, header, raw[12 + length:]


def main():
    binary = Path(os.environ["POLYMATH_ICON_TEXT_HELPER"]).resolve(strict=True)
    assert binary.is_file() and os.access(binary, os.X_OK)
    subprocess.run(["/usr/bin/codesign", "--verify", "--strict", str(binary)], check=True,
                   capture_output=True, timeout=10)
    results = []
    latin = []
    for text, weight in [("A", 400), ("A", 900), ("🇮🇳", 800), ("👨‍👩‍👧‍👦", 800)]:
        code, header, rgba = invoke(binary, {"text": text, "weight": weight, "color": "#111111"})
        assert code == 0 and header["status"] == "ok"
        width, height = header["width"], header["height"]
        assert type(width) is int and type(height) is int
        assert 0 < width <= 1024 and 0 < height <= 1024
        assert len(rgba) == width * height * 4 and any(rgba[3::4])
        digest = hashlib.sha256(rgba).hexdigest()
        if text == "A":
            latin.append(digest)
        results.append({"text": text, "weight": weight, "size": [width, height], "rgbaSha256": digest})
    assert latin[0] != latin[1], "Font weight must affect the rendered letter"
    code, header, pixels = invoke(binary, {"text": "", "weight": 800, "color": "#111111"})
    assert code == 1 and header["status"] == "error" and header["errorClass"] == "text" and not pixels
    print(json.dumps({"status": "passed", "helperSha256": hashlib.sha256(binary.read_bytes()).hexdigest(),
                      "scope": "Signed helper framing, four visible rasters, weight effect and empty-text rejection; no full glyph identity claim.",
                      "results": results}))


if __name__ == "__main__":
    main()
