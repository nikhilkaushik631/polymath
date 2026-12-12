"""Synthetic SVG checker tests. PNGs are authored with stdlib zlib, not a renderer."""
import base64
import copy
import hashlib
import struct
import unittest
import zlib
from unittest.mock import patch

from svg_assertions import canonical_base64, check_svg_output


def chunk(kind, data):
    return struct.pack("!I", len(data)) + kind + data + struct.pack("!I", zlib.crc32(kind + data) & 0xffffffff)


def png(width, height, pixels):
    rows = b"".join(b"\0" + pixels[y * width * 4:(y + 1) * width * 4] for y in range(height))
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack("!IIBBBBB", width, height, 8, 6, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress(rows)) + chunk(b"IEND", b""))


def payload(raw, width=2, height=2):
    return {"width": width, "height": height, "base64": base64.b64encode(raw).decode(),
            "sha256": hashlib.sha256(raw).hexdigest()}


def example(with_png=False):
    source = '<svg xmlns="http://www.w3.org/2000/svg" width="2" height="2"><!-- keep --><title>é</title><rect width="2" height="2" fill="red"/></svg>'
    pixels = bytes([255, 0, 0, 255]) * 4
    encoded = base64.b64encode(pixels).decode()
    actual = {
        "optimizedSvg": source,
        "dimensions": {"intrinsicWidth": 2, "intrinsicHeight": 2, "pngWidth": 2, "pngHeight": 2},
        "inspection": {"sourceBytes": len(source.encode()), "optimizedBytes": len(source.encode()),
                       "originalElements": 3, "optimizedElements": 3, "elementCounts": {"svg": 1, "title": 1, "rect": 1},
                       "pathOperations": 0, "embeddedImageBytes": 0},
        "diagnostics": [], "preview": {"width": 2, "height": 2, "rgbaBase64": encoded}}
    case = {"id": "svg-to-png" if with_png else "svg-tools", "input": source,
            "expected": {"type": "json_fields", "fields": {"/preview/width": 2, "/preview/rgbaBase64": encoded}},
            "svgAssertions": {"rootAttributes": {"width": "2", "height": "2"},
                              "elementCounts": {"svg": 1, "title": 1, "rect": 1},
                              "comments": [" keep "], "elementTexts": {"title": ["é"]},
                              "attributesByTag": {"rect": [{"fill": "red"}]}}}
    if with_png:
        actual["png"] = payload(png(2, 2, pixels))
        case["pngAssertions"] = {"width": 2, "height": 2, "uniformRgba": [255, 0, 0, 255]}
    return actual, case


class SvgAssertionsTests(unittest.TestCase):
    def test_preview_and_xml_success(self):
        actual, case = example()
        check_svg_output(actual, case)

    def test_complete_png_success(self):
        actual, case = example(True)
        check_svg_output(actual, case)

    def test_transparent_png_and_exact_pixel_buffer(self):
        actual, case = example(True)
        pixels = bytes([0, 0, 0, 0]) * 4
        actual["png"] = payload(png(2, 2, pixels))
        case["pngAssertions"] = {"width": 2, "height": 2, "rgbaBase64": base64.b64encode(pixels).decode()}
        check_svg_output(actual, case)

    def test_svg_tampering_is_detected_beyond_byte_counts(self):
        for before, after in [(" keep ", " drop "), ("é", "e"), ('fill="red"', 'fill="tan"'),
                              ('width="2"', 'width="3"'), ("http://www.w3.org/2000/svg", "https://invalid.example/svg")]:
            with self.subTest(before=before):
                actual, case = example()
                actual["optimizedSvg"] = actual["optimizedSvg"].replace(before, after)
                actual["inspection"]["optimizedBytes"] = len(actual["optimizedSvg"].encode())
                with self.assertRaises(ValueError):
                    check_svg_output(actual, case)

    def test_invalid_xml_and_doctype_reject(self):
        for source in ['<svg>', '<!DOCTYPE svg [<!ENTITY x "hello">]><svg xmlns="http://www.w3.org/2000/svg"/>']:
            actual, case = example()
            actual["optimizedSvg"] = source
            actual["inspection"]["optimizedBytes"] = len(source.encode())
            with self.assertRaises(ValueError):
                check_svg_output(actual, case)

    def test_every_png_pixel_checked_even_with_updated_digest(self):
        actual, case = example(True)
        pixels = bytes([255, 0, 0, 255]) * 3 + bytes([0, 0, 255, 255])
        actual["png"] = payload(png(2, 2, pixels))
        with self.assertRaisesRegex(ValueError, "decoded pixels"):
            check_svg_output(actual, case)

    def test_hash_mismatch_rejects(self):
        actual, case = example(True)
        actual["png"]["sha256"] = "0" * 64
        with self.assertRaisesRegex(ValueError, "SHA-256"):
            check_svg_output(actual, case)

    def test_truncated_and_trailing_png_reject_even_with_updated_digest(self):
        actual, case = example(True)
        raw = base64.b64decode(actual["png"]["base64"])
        for corrupted in (raw[:-1], raw[:-12], raw + b"trailing"):
            with self.subTest(length=len(corrupted)):
                altered = copy.deepcopy(actual)
                altered["png"] = payload(corrupted)
                with self.assertRaises(ValueError):
                    check_svg_output(altered, case)

    def test_png_crc_is_checked_independently(self):
        actual, case = example(True)
        raw = bytearray(base64.b64decode(actual["png"]["base64"]))
        raw[-1] ^= 1
        actual["png"] = payload(bytes(raw))
        with self.assertRaisesRegex(ValueError, "CRC"):
            check_svg_output(actual, case)

    def test_invalid_deflate_rejects_despite_valid_chunks(self):
        actual, case = example(True)
        raw = (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack("!IIBBBBB", 2, 2, 8, 6, 0, 0, 0))
               + chunk(b"IDAT", b"not a deflate stream") + chunk(b"IEND", b""))
        actual["png"] = payload(raw)
        with self.assertRaises(ValueError):
            check_svg_output(actual, case)

    def test_png_header_dimensions_must_match_metadata(self):
        actual, case = example(True)
        actual["png"] = payload(png(1, 4, bytes([255, 0, 0, 255]) * 4))
        with self.assertRaisesRegex(ValueError, "IHDR dimensions"):
            check_svg_output(actual, case)

    def test_preview_lengths_dimensions_and_base64(self):
        for change in ({"width": True}, {"width": 641}, {"height": 0}, {"rgbaBase64": "AAAA"}, {"rgbaBase64": "AA==\n"}):
            actual, case = example()
            actual["preview"].update(change)
            with self.assertRaises(ValueError):
                check_svg_output(actual, case)
        with self.assertRaises(ValueError):
            canonical_base64("Zh==", 1, "nonzero pad bits")

    def test_serialized_and_png_budgets(self):
        actual, case = example(True)
        with patch("svg_assertions.MAX_RESULT", 128):
            with self.assertRaisesRegex(ValueError, "serialized result"):
                check_svg_output(actual, case)
        with patch("svg_assertions.MAX_PNG", 16):
            with self.assertRaisesRegex(ValueError, "encoded budget"):
                check_svg_output(actual, case)

    def test_missing_png_or_optimized_byte_mismatch(self):
        actual, case = example(True)
        del actual["png"]
        with self.assertRaises(ValueError):
            check_svg_output(actual, case)
        actual, case = example()
        actual["inspection"]["optimizedBytes"] -= 1
        with self.assertRaisesRegex(ValueError, "UTF-8 byte count"):
            check_svg_output(actual, case)


if __name__ == "__main__":
    unittest.main()
