#!/usr/bin/env python3
"""Create small synthetic QR fixtures with the existing pinned ZXing-C++ writer.

No Polymath encoder, compilation, network, clipboard or camera is used. The
manifest's expected bytes are literal inputs, not values learned from a scanner.
ZXing decoding is only a writer/fixture sanity check, not Polymath acceptance.
Existing differing files are never overwritten. Total fixture budget: 1 MiB.
"""
from __future__ import annotations

import argparse
import base64
import hashlib
import importlib.metadata
import io
import json
from pathlib import Path
import shutil
import sys
import time

ROOT = Path(__file__).resolve().parents[1]
ASCII = b"Polymath independent QR"
UNICODE = "नमस्ते 世界 café 🌍"
BINARY = b"\x00\xff\x80A\n\x00"


def sha(data):
    return hashlib.sha256(data).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--encoder-dir", type=Path,
                        default=ROOT / "artifacts/code-generators-verification/decoder")
    parser.add_argument("--output", type=Path,
                        default=ROOT / "tests/fixtures/qr-scanner-independent")
    args = parser.parse_args()
    sys.path.insert(0, str(args.encoder_dir.resolve(strict=True)))
    import zxingcpp
    from PIL import Image, ImageOps

    if importlib.metadata.version("zxing-cpp") != "3.2.2":
        raise SystemExit("Requires existing pinned zxing-cpp 3.2.2; install nothing automatically")
    if shutil.disk_usage(ROOT).free < 3 * 1024**3:
        raise SystemExit("Stopped at the 3 GiB storage reserve")
    started = time.monotonic()
    files, cases = {}, []

    def check_bounds():
        if time.monotonic() - started > 30 or sum(map(len, files.values())) > 1024**2:
            raise RuntimeError("Fixture generation exceeded its 30-second/1-MiB budget")

    def qr(content, **options):
        barcode = zxingcpp.create_barcode(content, zxingcpp.BarcodeFormat.QRCode, **options)
        return Image.fromarray(zxingcpp.write_barcode_to_image(barcode, scale=4)).convert("L")

    def add(name, image, payloads, transform="none", fmt="PNG", requested_eci=None,
            texts=None, **save_options):
        check_bounds()
        if max(image.size) > 1024:
            raise RuntimeError("Fixture exceeds 1024-pixel edge")
        suffix = {"JPEG": "jpg", "TIFF": "tif"}.get(fmt, fmt.lower())
        filename = f"{name}.{suffix}"
        buffer = io.BytesIO()
        image.save(buffer, format=fmt, **save_options)
        data = buffer.getvalue()
        # Validate the serialized container, not just the pre-save pixels.
        decoded = zxingcpp.read_barcodes(Image.open(io.BytesIO(data)).convert("RGB"))
        if sorted(code.bytes for code in decoded) != sorted(payloads):
            raise RuntimeError(f"Independent fixture self-check failed: {filename}")
        files[filename] = data
        record = {"file": filename, "sha256": sha(data), "bytes": len(data),
                  "width": image.width, "height": image.height, "format": fmt,
                  "transform": transform, "expectedStatus": "decoded" if payloads else "no-code",
                  "expectedPayloadBase64": [base64.b64encode(p).decode("ascii") for p in payloads],
                  "expectedCount": len(payloads), "zxingFixtureSelfCheck": "passed"}
        if texts is not None:
            record["expectedText"] = texts
        if requested_eci is not None:
            record["writerRequestedEci"] = requested_eci
        cases.append(record)

    normal = qr(ASCII.decode("ascii"))
    unicode = qr(UNICODE, eci=26)
    binary = qr(BINARY, eci=26)
    add("ascii", normal, [ASCII], texts=[ASCII.decode("ascii")])
    for degrees, operation in ((90, Image.Transpose.ROTATE_90),
                               (180, Image.Transpose.ROTATE_180),
                               (270, Image.Transpose.ROTATE_270)):
        add(f"rotated-{degrees}", normal.transpose(operation), [ASCII],
            f"counterclockwise {degrees} degrees", texts=[ASCII.decode("ascii")])
    add("mirrored", ImageOps.mirror(normal), [ASCII], "horizontal mirror",
        texts=[ASCII.decode("ascii")])
    add("inverted", ImageOps.invert(normal), [ASCII], "invert luminance",
        texts=[ASCII.decode("ascii")])
    add("utf8-eci26", unicode, [UNICODE.encode("utf-8")], requested_eci=26, texts=[UNICODE])
    add("binary-invalid-utf8-eci26", binary, [BINARY], requested_eci=26, texts=[None])
    multiple = Image.new("L", (normal.width + unicode.width + 32,
                                max(normal.height, unicode.height) + 32), 255)
    multiple.paste(normal, (0, 16))
    multiple.paste(unicode, (normal.width + 32, 16))
    add("multiple", multiple, [ASCII, UNICODE.encode("utf-8")],
        "two distinct codes on white canvas; expected payload order is irrelevant",
        texts=[ASCII.decode("ascii"), UNICODE])
    add("blank", Image.new("L", (64, 64), 255), [])
    for fmt, options in (("JPEG", {"quality": 95}), ("WEBP", {"lossless": True}),
                         ("BMP", {}), ("GIF", {}), ("TIFF", {"compression": "tiff_lzw"}),
                         ("AVIF", {"quality": 95})):
        add(f"ascii-{fmt.lower()}", normal.convert("RGB"), [ASCII], fmt=fmt,
            texts=[ASCII.decode("ascii")], **options)
    # Recognizable PNG header with an incomplete IHDR must be a container error,
    # not a successfully decoded blank/no-code image.
    malformed = files["ascii.png"][:20]
    files["truncated.png"] = malformed
    cases.append({"file": "truncated.png", "sha256": sha(malformed), "bytes": len(malformed),
                  "expectedStatus": "error", "expectedPayloadBase64": [],
                  "transform": "first 20 bytes of independently encoded ascii.png"})

    binary_path = next(Path(zxingcpp.__file__).parent.glob("*.so"))
    manifest = {
        "schemaVersion": 1,
        "purpose": "Independent scanner fixtures; original synthetic payloads, no Polymath encoder",
        "encoder": {"name": "zxing-cpp", "version": "3.2.2", "license": "Apache-2.0",
                    "binarySha256": sha(binary_path.read_bytes()),
                    "api": "create_barcode + write_barcode_to_image(scale=4)",
                    "source": "https://pypi.org/project/zxing-cpp/3.2.2/"},
        "containerWriter": {"name": "Pillow", "version": importlib.metadata.version("Pillow")},
        "generator": {"path": "tests/qr_scanner_independent_fixtures.py",
                      "sha256": sha(Path(__file__).read_bytes())},
        "expectedPayloadPolicy": "Literal source inputs; never inferred from Polymath or decoder output",
        "eciPolicy": "writerRequestedEci records explicit independent writer options; raw bytes are authoritative",
        "orderPolicy": "Compare payload multisets, not detector order",
        "limits": {"maxEdge": 1024, "maxTotalBytes": 1048576},
        "limitations": ["ZXing self-check validates fixtures, not Polymath scanner acceptance.",
                        "Camera, native input, permissions, large images and adversarial fuzzing are not exercised.",
                        "Mirrored/inverted expected payloads remain fixed if an implementation cannot decode them."],
        "cases": cases,
    }
    files["manifest.json"] = (json.dumps(manifest, ensure_ascii=False, indent=2) + "\n").encode("utf-8")
    check_bounds()
    args.output.mkdir(parents=True, exist_ok=True)
    for name, data in files.items():
        target = args.output / name
        if target.is_symlink():
            raise RuntimeError(f"Refusing symlink fixture: {target}")
        if target.exists():
            if target.read_bytes() != data:
                raise RuntimeError(f"Existing fixture differs; not overwritten: {target}")
        else:
            with target.open("xb") as stream:
                stream.write(data)
    print(json.dumps({"status": "fixtures-ready", "cases": len(cases),
                      "totalBytes": sum(map(len, files.values())), "output": str(args.output)}))


if __name__ == "__main__":
    main()
