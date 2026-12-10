#!/usr/bin/env python3
"""Original, bounded image fixtures independent of Polymath's image implementation.

Generate: python3 tests/image_tools_fixtures.py generate /absolute/fresh/directory --with-pillow
Self-test: python3 tests/image_tools_fixtures.py self-test
PNG/BMP/EXIF generation uses only the standard library. --with-pillow uses an
already installed Pillow for JPEG, lossless WebP and AVIF; never installs code.
Fixture checks do not establish application, native UI, or release acceptance.
"""
import argparse
import hashlib
import io
import json
from pathlib import Path
import struct
import sys
import unittest
import zlib

LIMIT = 8 * 1024 * 1024
SIGNATURE = b"\x89PNG\r\n\x1a\n"
COLORS = {
    "A": (255, 0, 0, 255), "B": (0, 255, 0, 255),
    "C": (0, 0, 255, 255), "D": (255, 255, 0, 255),
    "E": (255, 0, 255, 255), "F": (0, 255, 255, 255),
}
# Hand-derived TIFF orientation results, not computed with the application.
ORIENTED = {
    1: ["ABC", "DEF"], 2: ["CBA", "FED"], 3: ["FED", "CBA"],
    4: ["DEF", "ABC"], 5: ["AD", "BE", "CF"], 6: ["DA", "EB", "FC"],
    7: ["FC", "EB", "DA"], 8: ["CF", "BE", "AD"],
}


def pixels(rows):
    return bytes(value for row in rows for cell in row for value in COLORS[cell])


def chunk(kind, data):
    return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))


def png(width, height, rgba, extra=()):
    if width < 1 or height < 1 or len(rgba) != width * height * 4:
        raise ValueError("invalid fixture raster")
    rows = b"".join(b"\0" + rgba[y * width * 4:(y + 1) * width * 4] for y in range(height))
    return (SIGNATURE + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0))
            + b"".join(chunk(kind, data) for kind, data in extra)
            + chunk(b"IDAT", zlib.compress(rows, 9)) + chunk(b"IEND", b""))


def exif(orientation, details=False):
    if orientation not in ORIENTED:
        raise ValueError("orientation must be 1..8")
    # One normal TIFF IFD; details add Make/Model/Artist and a synthetic GPS IFD.
    count = 5 if details else 1
    gps_at = 8 + 2 + count * 12 + 4
    data_at = gps_at + (2 + 5 * 12 + 4 if details else 0)
    result = bytearray(data_at)
    result[:8] = b"II*\0" + struct.pack("<I", 8)

    def entry(tag, typ, n, data):
        if len(data) <= 4:
            value = data.ljust(4, b"\0")
        else:
            value = struct.pack("<I", len(result))
            result.extend(data)
            if len(result) % 2:
                result.append(0)
        return struct.pack("<HHI", tag, typ, n) + value

    entries = [entry(0x112, 3, 1, struct.pack("<H", orientation))]
    if details:
        for tag, text in [(0x10F, "PolymathFixture"), (0x110, "Synthetic camera"),
                          (0x13B, "Contributor-original fixture")]:
            data = text.encode("ascii") + b"\0"
            entries.append(entry(tag, 2, len(data), data))
        entries.append(entry(0x8825, 4, 1, struct.pack("<I", gps_at)))
        rationals = struct.pack("<IIIIII", 0, 1, 0, 1, 0, 1)
        gps = [entry(0, 1, 4, b"\x02\x03\0\0"), entry(1, 2, 2, b"N\0"),
               entry(2, 5, 3, rationals), entry(3, 2, 2, b"E\0"), entry(4, 5, 3, rationals)]
        result[gps_at:gps_at + 66] = struct.pack("<H", 5) + b"".join(gps) + b"\0" * 4
    entries.sort(key=lambda value: struct.unpack_from("<H", value)[0])
    result[8:gps_at] = struct.pack("<H", count) + b"".join(entries) + b"\0" * 4
    return bytes(result)


def bmp(top_down=False):
    # 24-bit BGR: width 3 forces three bytes of row padding, independently
    # exercising both signed-height storage orders without ambiguous BMP alpha.
    rows = ["ABC", "DEF"]
    stored = rows if top_down else list(reversed(rows))
    payload = b"".join(bytes(v for cell in row for v in COLORS[cell][2::-1]) + b"\0" * 3
                       for row in stored)
    dib = struct.pack("<IiiHHIIiiII", 40, 3, -2 if top_down else 2, 1, 24, 0, len(payload), 0, 0, 0, 0)
    return b"BM" + struct.pack("<IHHI", 54 + len(payload), 0, 0, 54) + dib + payload


def parse_fixture_png(data):
    """Strict independent validation of our filter-zero RGBA fixture encoding."""
    if not data.startswith(SIGNATURE):
        raise ValueError("not PNG")
    position, chunks, compressed, dimensions = 8, [], bytearray(), None
    while position < len(data):
        if position + 12 > len(data):
            raise ValueError("truncated chunk")
        length = struct.unpack_from(">I", data, position)[0]
        end = position + 12 + length
        if end > len(data):
            raise ValueError("truncated payload")
        kind = data[position + 4:position + 8]
        payload = data[position + 8:end - 4]
        if zlib.crc32(kind + payload) != struct.unpack_from(">I", data, end - 4)[0]:
            raise ValueError("bad CRC")
        chunks.append((kind, payload))
        if kind == b"IHDR":
            width, height, depth, color, comp, filt, interlace = struct.unpack(">IIBBBBB", payload)
            if (depth, color, comp, filt, interlace) != (8, 6, 0, 0, 0):
                raise ValueError("fixture encoding changed")
            if width * height > 4096:
                raise ValueError("fixture parser canvas limit")
            dimensions = width, height
        elif kind == b"IDAT":
            compressed.extend(payload)
        elif kind == b"IEND":
            if end != len(data):
                raise ValueError("trailing bytes")
            break
        position = end
    if dimensions is None or not chunks or chunks[-1][0] != b"IEND":
        raise ValueError("incomplete PNG")
    width, height = dimensions
    inflater = zlib.decompressobj()
    expected = (width * 4 + 1) * height
    raw = inflater.decompress(bytes(compressed), expected + 1)
    if len(raw) != expected or not inflater.eof or inflater.unused_data:
        raise ValueError("unexpected raster length")
    if any(raw[y * (width * 4 + 1)] != 0 for y in range(height)):
        raise ValueError("unexpected PNG filter")
    rgba = b"".join(raw[y * (width * 4 + 1) + 1:(y + 1) * (width * 4 + 1)] for y in range(height))
    return dimensions, rgba, chunks


def generate(out, with_pillow=False):
    if not out.is_absolute():
        raise ValueError("output must be an absolute fresh directory")
    out.mkdir(parents=True, exist_ok=False)
    records, total = [], 0

    def emit(name, data, expected):
        nonlocal total
        total += len(data)
        if total > LIMIT:
            raise ValueError("fixture budget exceeded")
        target = out / name
        target.parent.mkdir(parents=True, exist_ok=True)
        with target.open("xb") as stream:
            stream.write(data)
        records.append({"path": name, "bytes": len(data), "sha256": hashlib.sha256(data).hexdigest(),
                        "expected": expected})

    base = pixels(["ABC", "DEF"])
    baseline = png(3, 2, base)
    expected = {"stored_size": [3, 2], "display_rows": ORIENTED[1], "rgba": list(base)}
    emit("pattern.png", baseline, expected)
    for orientation, rows in ORIENTED.items():
        data = png(3, 2, base, [(b"eXIf", exif(orientation))])
        assert parse_fixture_png(data)[:2] == ((3, 2), base)
        emit(f"orientation-{orientation}.png", data, {
            "stored_size": [3, 2], "orientation": orientation,
            "display_size": [len(rows[0]), len(rows)], "display_rows": rows,
            "display_rgba": list(pixels(rows)),
        })
    alpha_row = bytes([255, 0, 0, 255] * 3 + [255, 0, 0, 128] + [0, 0, 255, 0] * 4)
    emit("alpha-edge.png", png(8, 4, alpha_row * 4), {
        "stored_size": [8, 4], "rgba": list(alpha_row * 4),
        "resample_rule": "Pixels with nonzero alpha stay red; fully transparent blue must not create a halo.",
    })
    xmp = (b'<x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">'
           b'<rdf:Description xmlns:dc="http://purl.org/dc/elements/1.1/" dc:description="Synthetic fixture only"/>'
           b'</rdf:RDF></x:xmpmeta>')
    emit("metadata.png", png(3, 2, base, [(b"eXIf", exif(6, True)),
         (b"tEXt", b"Comment\0Synthetic comment to remove"),
         (b"iTXt", b"XML:com.adobe.xmp\0\0\0\0\0" + xmp)]), {
        "orientation": 6, "make": "PolymathFixture", "model": "Synthetic camera",
        "artist": "Contributor-original fixture", "gps_latitude": 0, "gps_longitude": 0,
        "metadata_chunks": ["eXIf", "tEXt", "iTXt"], "display_rows": ORIENTED[6],
    })
    for top in (False, True):
        emit(f"bmp-{'top-down' if top else 'bottom-up'}.bmp", bmp(top), expected)
    emit("same-a/photo.png", baseline, expected)
    emit("same-b/photo.png", png(2, 3, pixels(["AD", "BE", "CF"])), {"stored_size": [2, 3]})
    emit("wrong-extension.jpg", baseline, {"sniffed_format": "PNG", "jpeg_preset": "reject"})
    emit("truncated.png", baseline[:45], {"decode": "reject"})
    huge = (SIGNATURE + chunk(b"IHDR", struct.pack(">IIBBBBB", 50000, 50000, 8, 6, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress(b"\0\0\0\0\xff")) + chunk(b"IEND", b""))
    emit("oversized-header.png", huge, {"decode": "reject before large allocation", "stored_size": [50000, 50000]})
    codecs = {"status": "not_requested", "missing_cases": ["JPEG", "WebP", "AVIF"]}
    if with_pillow:
        from PIL import Image, ImageOps
        Image.init()
        required = ["JPEG", "WEBP", "AVIF"]
        if any(fmt not in Image.SAVE for fmt in required):
            raise ValueError("installed Pillow must support all three requested encoders")
        # A larger cell atlas gives meaningful interior samples for lossy codecs.
        atlas = Image.frombytes("RGBA", (3, 2), base).resize((48, 32), Image.Resampling.NEAREST)
        for fmt, suffix, options in [("JPEG", "jpg", {"quality": 100, "subsampling": 0}),
                                      ("WEBP", "webp", {"lossless": True}),
                                      ("AVIF", "avif", {"quality": 100, "speed": 10, "max_threads": 1})]:
            buffer = io.BytesIO()
            image = atlas.convert("RGB") if fmt == "JPEG" else atlas
            image.save(buffer, format=fmt, **options)
            with Image.open(io.BytesIO(buffer.getvalue())) as decoded:
                if decoded.format != fmt or decoded.size != (48, 32):
                    raise AssertionError(f"unexpected {fmt} fixture encoding")
                rgb = decoded.convert("RGB")
                tolerance = 0 if fmt == "WEBP" else 12
                for y, row in enumerate(ORIENTED[1]):
                    for x, cell in enumerate(row):
                        sample = rgb.getpixel((x * 16 + 8, y * 16 + 8))
                        if any(abs(a - b) > tolerance for a, b in zip(sample, COLORS[cell][:3])):
                            raise AssertionError(f"{fmt} fixture changed cell {cell}: {sample}")
            emit(f"codec-atlas.{suffix}", buffer.getvalue(), {
                "stored_size": [48, 32], "cell_rows": ORIENTED[1], "cell_size": [16, 16],
                "interior_rgb_tolerance": 0 if fmt == "WEBP" else 12,
                "encoder": f"Pillow {Image.__version__}", "options": options,
            })
        # Independent decoder validates hand-built EXIF orientations and metadata.
        for n in ORIENTED:
            with Image.open(out / f"orientation-{n}.png") as im:
                upright = ImageOps.exif_transpose(im).convert("RGBA")
                if upright.tobytes() != pixels(ORIENTED[n]):
                    raise AssertionError(f"Pillow disagrees with hand-derived orientation {n}")
        with Image.open(out / "metadata.png") as im:
            tags = im.getexif()
            assert tags[0x10F] == "PolymathFixture" and tags[0x110] == "Synthetic camera"
            assert tags.get_ifd(0x8825)[2] == (0.0, 0.0, 0.0)
        codecs = {"status": "generated", "encoder": f"Pillow {Image.__version__}",
                  "orientation_and_metadata_cross_check": "passed", "codec_interior_pixels": "passed",
                  "missing_cases": []}
    manifest = {"status": "fixtures_generated_not_application_validated", "license": "MIT OR Apache-2.0",
                "provenance": "Contributor-original pixels and metadata; no downloaded assets",
                "generator_sha256": hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
                "total_fixture_bytes": total, "budget_bytes": LIMIT, "codecs": codecs, "files": records}
    with (out / "manifest.json").open("x") as stream:
        json.dump(manifest, stream, indent=2)
        stream.write("\n")
    if total + (out / "manifest.json").stat().st_size > LIMIT:
        raise ValueError("fixture and manifest budget exceeded")
    return manifest


class FixturesTest(unittest.TestCase):
    def test_png_crc_raster_and_truncation(self):
        original = pixels(["ABC", "DEF"])
        data = png(3, 2, original)
        self.assertEqual(parse_fixture_png(data)[:2], ((3, 2), original))
        with self.assertRaises(ValueError):
            parse_fixture_png(data[:-1])
        broken = bytearray(data)
        broken[30] ^= 1
        with self.assertRaises(ValueError):
            parse_fixture_png(bytes(broken))

    def test_exif_orientation_and_offsets(self):
        for n in range(1, 9):
            data = exif(n, True)
            count = struct.unpack_from("<H", data, 8)[0]
            entries = [struct.unpack_from("<HHII", data, 10 + i * 12) for i in range(count)]
            self.assertEqual(next(value for tag, _, _, value in entries if tag == 0x112), n)
            gps_at = next(value for tag, _, _, value in entries if tag == 0x8825)
            self.assertEqual(struct.unpack_from("<H", data, gps_at)[0], 5)
            for tag, typ, count, offset in entries:
                if typ == 2 and count > 4:
                    self.assertLessEqual(offset + count, len(data))
                    self.assertEqual(data[offset + count - 1], 0)

    def test_bmp_padding_and_visual_order(self):
        for top in (False, True):
            data = bmp(top)
            height = struct.unpack_from("<i", data, 22)[0]
            self.assertEqual(height, -2 if top else 2)
            rows = [data[54 + n * 12:63 + n * 12] for n in range(2)]
            if not top:
                rows.reverse()
            rgba = bytes(value for row in rows for i in range(0, 9, 3)
                         for value in (*row[i:i + 3][::-1], 255))
            self.assertEqual(rgba, pixels(["ABC", "DEF"]))

    def test_orientation_expectations_cover_pixels_and_sizes(self):
        for n, rows in ORIENTED.items():
            self.assertEqual(sorted("".join(rows)), list("ABCDEF"))
            self.assertEqual((len(rows[0]), len(rows)), (3, 2) if n < 5 else (2, 3))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="action", required=True)
    gen = sub.add_parser("generate")
    gen.add_argument("output", type=Path)
    gen.add_argument("--with-pillow", action="store_true")
    sub.add_parser("self-test")
    args = parser.parse_args()
    if args.action == "self-test":
        result = unittest.TextTestRunner(verbosity=2).run(unittest.defaultTestLoader.loadTestsFromTestCase(FixturesTest))
        return 0 if result.wasSuccessful() else 1
    result = generate(args.output, args.with_pillow)
    print(json.dumps({"output": str(args.output), "files": len(result["files"]),
                      "bytes": result["total_fixture_bytes"], "codecs": result["codecs"]}))
    return 0


if __name__ == "__main__":
    sys.exit(main())
