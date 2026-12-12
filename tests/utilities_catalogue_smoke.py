#!/usr/bin/env python3
"""Exercise all 1308 shared positive cases / 291 Utilities IDs in one Mac candidate.

No build, screenshots, clipboard, file picker or external network action. This
checks packaged host dispatch and results, not visual or all-option acceptance.
Only the explicitly supplied candidate is launched, using private disposable data.
Generated secrets and control tokens are never written to the report.
"""
from __future__ import annotations

import argparse
import base64
from collections import Counter
import hashlib
import io
import zipfile
import json
import math
import os
from pathlib import Path
import re
import signal
import socket
import stat
import struct
import subprocess
import sys
import tempfile
import time
from urllib.parse import unquote_to_bytes
import xml.etree.ElementTree as ET
import zlib
from svg_assertions import check_svg_output
from icon_output_checks import check_icon_api_output, validate_icon_spec

ROOT = Path(__file__).resolve().parent.parent
CATALOGUES = (
    "text-security", "data", "numbers", "developer", "network-random",
    "statistics", "business", "mock-data", "text-extra", "xml",
    "network-extra", "everyday-numbers", "design-generators", "text-codecs", "business-metrics",
    "financial-math", "request-tools", "everyday-helpers", "markup-tools", "social-tools", "developer-references", "code-generators", "qr-scanner", "developer-workflows", "developer-ids-time", "markup-formatters", "structured-formatters", "time-tools", "file-tools", "request-workspaces", "asset-workspaces", "svg-tools", "icon-tools",
)
EXPECTED_CASES = 1308
EXPECTED_TOOLS = 291
MAX_RESPONSE = 8 * 1024 * 1024


class CheckFailure(Exception):
    """Messages contain assertion names, never result text or generated secrets."""


def require(condition, message):
    if not condition:
        raise CheckFailure(message)


def digest(path):
    value = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            value.update(chunk)
    return value.hexdigest()


def strict_json(text):
    def invalid(_):
        raise CheckFailure("Nonfinite JSON number")
    return json.loads(text, parse_constant=invalid)


def same_json(actual, expected, approximate=False):
    if isinstance(expected, bool) or expected is None or isinstance(expected, str):
        return type(actual) is type(expected) and actual == expected
    if isinstance(expected, (int, float)):
        if type(actual) not in (int, float) or not math.isfinite(actual):
            return False
        if approximate:
            return actual == 0 if expected == 0 else abs(actual - expected) <= abs(expected) * 1e-12
        return actual == expected
    if isinstance(expected, list):
        return (isinstance(actual, list) and len(actual) == len(expected)
                and all(same_json(a, b, approximate) for a, b in zip(actual, expected)))
    if isinstance(expected, dict):
        return (isinstance(actual, dict) and actual.keys() == expected.keys()
                and all(same_json(actual[k], v, approximate) for k, v in expected.items()))
    raise CheckFailure("Unsupported JSON expectation")


def same_json_subset(actual, expected):
    """Objects require the specified keys; arrays retain exact length/order."""
    if isinstance(expected, dict):
        return isinstance(actual, dict) and all(k in actual and same_json_subset(actual[k], v) for k, v in expected.items())
    if isinstance(expected, list):
        return isinstance(actual, list) and len(actual) == len(expected) and all(same_json_subset(a, b) for a, b in zip(actual, expected))
    return same_json(actual, expected)


def check_zip_archive(actual, expected):
    require(isinstance(actual, dict) and same_json_subset(actual, expected["fields"]), "ZIP metadata mismatch")
    members = expected["members"]
    require(isinstance(members, list) and 0 < len(members) <= 32, "ZIP fixture member limit")
    encoded = actual.get("archiveBase64")
    require(isinstance(encoded, str) and len(encoded) <= 1024 * 1024, "ZIP encoded output bound")
    raw = canonical_base64(encoded)
    require(len(raw) <= 768 * 1024, "ZIP decoded output bound")
    try:
        with zipfile.ZipFile(io.BytesIO(raw)) as archive:
            infos = archive.infolist()
            require(len(infos) == len(members), "ZIP member count mismatch")
            require(sum(info.file_size for info in infos) <= 768 * 1024, "ZIP expanded output bound")
            for info, member in zip(infos, members):
                require(set(member) == {"path", "base64", "method"}, "Unsupported ZIP fixture")
                payload = canonical_base64(member["base64"])
                require(info.filename == member["path"] and info.compress_type == member["method"], "ZIP member name/order/method mismatch")
                require(not info.flag_bits & 1 and info.file_size == len(payload), "ZIP member encryption/size mismatch")
                # Reading to EOF verifies the CRC independently; no filesystem extraction.
                with archive.open(info) as stream:
                    data = stream.read(len(payload) + 1)
                    require(data == payload and stream.read(1) == b"", "ZIP decoded member mismatch")
    except (zipfile.BadZipFile, NotImplementedError, RuntimeError, OSError, ValueError):
        raise CheckFailure("ZIP independent reopen failed") from None


def pointer(value, path):
    if not path:
        return value
    require(path.startswith("/"), "Invalid JSON pointer fixture")
    for token in path[1:].split("/"):
        token = token.replace("~1", "/").replace("~0", "~")
        if isinstance(value, list):
            require(token.isascii() and token.isdigit(), "Invalid array pointer")
            index = int(token)
            require(index < len(value), "Missing JSON array entry")
            value = value[index]
        else:
            require(isinstance(value, dict) and token in value, "Missing JSON field")
            value = value[token]
    return value


def expectation(case, catalogue):
    """Normalize the existing Rust fixture formats; reject unknown assertions."""
    known = {"expected", "expectedEquals", "expectedJson", "expectedFields",
             "expectedContains", "expectedNumericLines", "expectedMultiset",
             "expectedDice", "expectedExtension", "expectedUtf8Bytes", "expectedJsonSubset"}
    require(not {k for k in case if k.lower().startswith("expect")} - known,
            "Unsupported fixture expectation key")
    extension = case.get("extension", case.get("expectedExtension"))
    checks = []
    if "expected" in case:
        value = case["expected"]
        if catalogue == "statistics":
            require(isinstance(value, dict), "Statistics expectation must be JSON")
            checks.append(("json_approx", value))
        elif isinstance(value, str):
            extension = extension or "txt"
            checks.append(("exact", value))
        else:
            require(isinstance(value, dict), "Unsupported expected fixture")
            kind = value.get("type", value.get("kind"))
            shapes = {
                "exact": {"text", "extension"}, "json": {"value"},
                "json_fields": {"fields"}, "json_subset": {"value"}, "zip_archive": {"fields", "members"}, "random_lines": {"count", "length", "alphabet"},
                "identifier_batch": {"fields"},
                "encoded_lines": {"count", "bytes", "encoding"}, "uuid": {"count"},
                "aes_envelope": {"plaintext", "decoded_bytes"}, "one_of": {"values"},
            }
            require(kind in shapes, "Unsupported expectation type")
            require(not set(value) - shapes[kind] - {"type", "kind"}, "Unsupported nested expectation")
            required = shapes[kind] - ({"extension"} if kind == "exact" else set())
            require(required <= set(value), "Missing nested assertion")
            extension = extension or value.get("extension") or ("json" if kind in ("json", "json_fields", "json_subset", "zip_archive", "identifier_batch") else "txt")
            checks.append((kind, value))
    for key, kind in (("expectedEquals", "exact"), ("expectedJson", "json_value"),
                      ("expectedFields", "fields"), ("expectedContains", "contains"),
                      ("expectedNumericLines", "numeric_lines"), ("expectedMultiset", "multiset"),
                      ("expectedDice", "dice")):
        if key in case:
            checks.append((kind, case[key]))
    if "expectedJsonSubset" in case:
        checks.append(("json_subset", {"value": case["expectedJsonSubset"]}))
    if "expectedUtf8Bytes" in case:
        bounds = case["expectedUtf8Bytes"]
        require(set(bounds) == {"input", "output"} and all(type(v) is int and v >= 0 for v in bounds.values()), "Invalid UTF8 byte expectation")
        require(len(case["input"].encode("utf-8")) == bounds["input"], "Input UTF8 byte fixture mismatch")
        checks.append(("utf8_bytes", bounds["output"]))
    if catalogue == "asset-workspaces":
        validate_asset_spec(case)
        checks.append(("asset_preview", case))
    if catalogue == "svg-tools":
        checks.append(("svg_workspace", case))
    if catalogue == "icon-tools":
        try:
            validate_icon_spec(case)
        except ValueError as error:
            raise CheckFailure(str(error)) from None
        checks.append(("icon_workspace", case))
    require(isinstance(extension, str) and checks, "Fixture lacks extension or assertions")
    require(isinstance(case.get("id"), str) and isinstance(case.get("input"), str), "Invalid fixture ID/input")
    parameters = case.get("parameters", case.get("options"))
    require(isinstance(parameters, dict) and all(isinstance(k, str) and isinstance(v, str) for k, v in parameters.items()),
            "Fixture options must be strings")
    return extension, checks, parameters


def load_catalogues():
    cases, receipts, owners = [], [], {}
    for name in CATALOGUES:
        path = ROOT / ("docs/testing/file-tools-runtime-fixtures.json" if name == "file-tools" else f"docs/testing/utilities-{name}.json")
        document = strict_json(path.read_text())
        require(document.get("schemaVersion", document.get("schema_version")) == 1,
                f"Unsupported catalogue version: {name}")
        source_cases = document.get("cases")
        require(isinstance(source_cases, list) and source_cases, "Empty catalogue")
        for index, case in enumerate(source_cases):
            extension, checks, parameters = expectation(case, name)
            require(owners.setdefault(case["id"], name) == name, "Tool appears in multiple catalogues")
            cases.append({"catalogue": name, "index": index + 1, "case": case,
                          "extension": extension, "checks": checks, "parameters": parameters})
        receipts.append({"path": str(path.relative_to(ROOT)), "sha256": digest(path), "cases": len(source_cases)})
    require(len(cases) == EXPECTED_CASES and len(owners) == EXPECTED_TOOLS, "Unexpected catalogue coverage")
    return cases, receipts, set(owners)


def lines(text, count):
    result = text.splitlines()
    require(len(result) == count and "\n".join(result) == text, "Line count/separator mismatch")
    return result


def canonical_base64(text, url=False):
    try:
        padded = text + "=" * ((4 - len(text) % 4) % 4) if url else text
        decoded = base64.b64decode(padded, altchars=b"-_" if url else None, validate=True)
    except (ValueError, TypeError):
        raise CheckFailure("Invalid Base64 result") from None
    encoded = base64.urlsafe_b64encode(decoded).decode().rstrip("=") if url else base64.b64encode(decoded).decode()
    require(encoded == text, "Noncanonical Base64 result")
    return decoded


def validate_asset_spec(case):
    require(case["id"] in {"css-noise-generator", "noise-texture-generator", "placeholder-image"}, "Unexpected asset route")
    fields = case.get("expected", {}).get("fields", {})
    width, height = fields.get("/preview/width"), fields.get("/preview/height")
    require(all(type(n) is int and 1 <= n <= 1024 for n in (width, height)), "Asset fixture preview dimensions")
    request = strict_json(case["input"])
    require(set(request) == {"options", "previewEdge"} and isinstance(request["options"], dict), "Asset fixture request schema")
    require(type(request["previewEdge"]) is int and 1 <= request["previewEdge"] <= 1024, "Asset fixture preview edge")
    for key in ("cssExpected", "svgExpected", "requiresNonuniformPixels"):
        require(key not in case or type(case[key]) is bool, "Asset fixture boolean")
    if "uniformRgba" in case:
        require(isinstance(case["uniformRgba"], list) and len(case["uniformRgba"]) == 4
                and all(type(v) is int and 0 <= v <= 255 for v in case["uniformRgba"]), "Asset uniform pixel fixture")
    if "pixelSamples" in case:
        samples, tolerance = case["pixelSamples"], case.get("pixelTolerance")
        require(isinstance(samples, list) and 0 < len(samples) <= 4096 and type(tolerance) is int and 0 <= tolerance <= 4, "Asset pixel fixture bounds")
        for sample in samples:
            require(set(sample) == {"xy", "rgba"} and len(sample["xy"]) == 2 and len(sample["rgba"]) == 4, "Asset pixel fixture shape")
            require(all(type(v) is int for v in sample["xy"] + sample["rgba"])
                    and 0 <= sample["xy"][0] < width and 0 <= sample["xy"][1] < height
                    and all(0 <= v <= 255 for v in sample["rgba"]), "Asset pixel fixture values")
    if "cssNoise" in case:
        noise = case["cssNoise"]
        require(set(noise) == {"baseFrequency", "octaves", "strength"}
                and isinstance(noise["baseFrequency"], str) and isinstance(noise["octaves"], str)
                and type(noise["strength"]) is int and 5 <= noise["strength"] <= 100, "Asset noise fixture schema")


def decode_preview_png(raw):
    """Independent bounded PNG8 RGBA decoder for the documented preview encoder.

    No Pillow dependency, filesystem writes or native image framework. Rejects
    oversized dimensions before DEFLATE and caps expansion at one RGBA raster.
    """
    require(len(raw) <= 3 * 1024 * 1024 and raw.startswith(b"\x89PNG\r\n\x1a\n"), "Asset PNG envelope")
    offset, header, ended, compressed, chunks = 8, None, False, bytearray(), 0
    while offset < len(raw):
        require(not ended and offset + 12 <= len(raw), "Asset PNG chunk framing")
        length = struct.unpack_from("!I", raw, offset)[0]
        kind = raw[offset + 4:offset + 8]
        end = offset + 12 + length
        require(end <= len(raw), "Asset PNG truncated chunk")
        data = raw[offset + 8:offset + 8 + length]
        crc = struct.unpack_from("!I", raw, offset + 8 + length)[0]
        require(zlib.crc32(kind + data) & 0xffffffff == crc, "Asset PNG checksum")
        chunks += 1
        require(chunks <= 4096, "Asset PNG chunk budget")
        if kind == b"IHDR":
            require(header is None and offset == 8 and length == 13, "Asset PNG header")
            width, height, depth, color, compression, filtering, interlace = struct.unpack("!IIBBBBB", data)
            require(1 <= width <= 1024 and 1 <= height <= 1024, "Asset PNG dimension budget")
            require((depth, color, compression, filtering, interlace) == (8, 6, 0, 0, 0), "Asset PNG must be noninterlaced RGBA8")
            header = (width, height)
        elif kind == b"IDAT":
            require(header is not None, "Asset PNG missing header")
            compressed.extend(data)
        elif kind == b"IEND":
            require(length == 0 and header is not None, "Asset PNG end marker")
            ended = True
        else:
            require(kind[0] & 0x20, "Unsupported critical PNG chunk")
        offset = end
    require(ended and header is not None and compressed, "Asset PNG incomplete")
    width, height = header
    stride = width * 4
    expected = (stride + 1) * height
    inflater = zlib.decompressobj()
    try:
        scanlines = inflater.decompress(compressed, expected + 1)
    except zlib.error:
        raise CheckFailure("Asset PNG DEFLATE failure") from None
    require(len(scanlines) == expected and inflater.eof and not inflater.unused_data
            and not inflater.unconsumed_tail, "Asset PNG expansion bound or stream mismatch")
    rgba = bytearray(stride * height)
    for y in range(height):
        source = y * (stride + 1)
        filter_type = scanlines[source]
        require(filter_type <= 4, "Asset PNG row filter")
        for x in range(stride):
            index = y * stride + x
            left = rgba[index - 4] if x >= 4 else 0
            above = rgba[index - stride] if y else 0
            diagonal = rgba[index - stride - 4] if y and x >= 4 else 0
            if filter_type == 0:
                predictor = 0
            elif filter_type == 1:
                predictor = left
            elif filter_type == 2:
                predictor = above
            elif filter_type == 3:
                predictor = (left + above) // 2
            else:
                p = left + above - diagonal
                distances = (abs(p - left), abs(p - above), abs(p - diagonal))
                predictor = (left, above, diagonal)[distances.index(min(distances))]
            rgba[index] = (scanlines[source + x + 1] + predictor) & 255
    return width, height, bytes(rgba)


def asset_svg(uri):
    prefix = "data:image/svg+xml;charset=utf-8,"
    require(isinstance(uri, str) and uri.startswith(prefix) and len(uri) <= 4 * 1024 * 1024, "Asset SVG URI envelope")
    encoded = uri[len(prefix):]
    require(re.search(r"%(?![0-9a-fA-F]{2})", encoded) is None, "Asset SVG URI escaping")
    try:
        text = unquote_to_bytes(encoded).decode("utf-8")
    except UnicodeError:
        raise CheckFailure("Asset SVG UTF8") from None
    require("<!DOCTYPE" not in text.upper() and "<!ENTITY" not in text.upper(), "Asset SVG must not declare entities")
    parser = ET.XMLPullParser(events=("start",))
    root, count = None, 0
    try:
        for offset in range(0, len(text), 16384):
            parser.feed(text[offset:offset + 16384])
            for _, element in parser.read_events():
                count += 1
                require(count <= 20000, "Asset SVG element budget")
                if root is None:
                    root = element
        parser.close()
    except ET.ParseError:
        raise CheckFailure("Asset SVG XML parse") from None
    require(root is not None and root.tag == "{http://www.w3.org/2000/svg}svg", "Asset SVG root")
    return text, root


def check_asset_preview(actual, case):
    require(isinstance(actual, dict) and isinstance(actual.get("preview"), dict), "Missing asset preview")
    preview = actual["preview"]
    encoded = preview.get("bytesBase64")
    require(isinstance(encoded, str) and len(encoded) <= 4 * 1024 * 1024, "Asset preview Base64 bound")
    width, height, rgba = decode_preview_png(canonical_base64(encoded))
    require(same_json(preview.get("width"), width) and same_json(preview.get("height"), height), "Asset decoded preview dimensions")
    require(preview.get("rgbaSha256") == hashlib.sha256(rgba).hexdigest(), "Asset decoded RGBA digest")
    for sample in case.get("pixelSamples", []):
        x, y = sample["xy"]
        pixel = rgba[(y * width + x) * 4:(y * width + x + 1) * 4]
        require(all(abs(a - b) <= case["pixelTolerance"] for a, b in zip(pixel, sample["rgba"])), "Asset independent pixel sample mismatch")
    if "uniformRgba" in case:
        require(rgba == bytes(case["uniformRgba"]) * width * height, "Asset uniform RGBA mismatch")
    if case.get("requiresNonuniformPixels"):
        require(rgba != rgba[:4] * width * height, "Asset artwork missing")
    if case.get("svgExpected"):
        text, root = asset_svg(actual.get("svgDataUri"))
        require(actual.get("svg") == text, "Asset SVG/dataURI byte parity")
        require(not any(e.tag == "{http://www.w3.org/2000/svg}text" for e in root.iter()), "Asset exported glyphs not outlined")
    if case.get("cssExpected") or "cssNoise" in case:
        css = actual.get("css")
        require(isinstance(css, str), "Missing supported asset CSS")
        match = re.search(r'url\("([^"\r\n]+)"\)', css)
        require(match is not None, "Asset CSS image URI")
        _, root = asset_svg(match[1])
        if "cssNoise" in case:
            noise = case["cssNoise"]
            turbulence = root.find(".//{http://www.w3.org/2000/svg}feTurbulence")
            filter_node = root.find(".//{http://www.w3.org/2000/svg}filter")
            require(turbulence is not None and filter_node is not None, "Missing grain filter")
            require(all(turbulence.get(k) == v for k, v in {
                "baseFrequency": noise["baseFrequency"], "numOctaves": noise["octaves"],
                "seed": "0", "stitchTiles": "stitch"}.items()), "Asset grain filter settings")
            require(all(filter_node.get(k) == v for k, v in {
                "filterUnits": "userSpaceOnUse", "width": "240", "height": "240"}.items()), "Asset grain tile geometry")
            alpha_max = (noise["strength"] * 255 + 99) // 100 + 1
            require(all(rgba[i:i + 3] == b"\0\0\0" and rgba[i + 3] <= alpha_max for i in range(0, len(rgba), 4)), "Asset grain alpha/color bounds")
            require(any(rgba[i] > 0 for i in range(3, len(rgba), 4)), "Asset grain not rendered")


def check_output(record, state, roundtrip):
    require(state.get("extension") == record["extension"], "Output extension mismatch")
    text = state.get("output")
    require(isinstance(text, str), "Missing output text")
    for kind, expected in record["checks"]:
        if kind == "utf8_bytes":
            require(len(text.encode("utf-8")) == expected, "Output UTF8 byte count mismatch")
        elif kind == "exact":
            target = expected["text"] if isinstance(expected, dict) else expected
            require(text == target, "Exact text mismatch")
        elif kind in ("json", "json_value", "json_approx"):
            target = expected["value"] if kind == "json" else expected
            require(same_json(strict_json(text), target, kind == "json_approx"), "JSON result mismatch")
        elif kind == "json_subset":
            require(same_json_subset(strict_json(text), expected["value"]), "JSON subset mismatch")
        elif kind == "zip_archive":
            check_zip_archive(strict_json(text), expected)
        elif kind == "svg_workspace":
            try:
                check_svg_output(strict_json(text), expected)
            except ValueError as error:
                raise CheckFailure(str(error)) from None
        elif kind == "icon_workspace":
            require(len(text.encode("utf-8")) <= 4 * 1024 * 1024, "Icon result exceeds 4 MiB")
            try:
                check_icon_api_output(strict_json(text), expected)
            except ValueError as error:
                raise CheckFailure(str(error)) from None
        elif kind == "asset_preview":
            require(len(text.encode("utf-8")) <= 4 * 1024 * 1024, "Asset serialized output bound")
            check_asset_preview(strict_json(text), expected)
        elif kind in ("fields", "json_fields"):
            fields = expected["fields"] if kind == "json_fields" else expected
            actual = strict_json(text)
            require(isinstance(fields, dict) and fields, "Empty JSON field assertions")
            for key, target in fields.items():
                if kind == "json_fields":
                    value = pointer(actual, key)
                else:
                    require(isinstance(actual, dict) and key in actual, "Missing output field")
                    value = actual[key]
                require(same_json(value, target), "JSON field mismatch")
        elif kind == "contains":
            require(isinstance(expected, list) and expected and all(isinstance(v, str) and v and v in text for v in expected),
                    "Required text missing")
        elif kind == "numeric_lines":
            for check in expected:
                require(set(check) == {"prefix", "value", "absoluteTolerance"}, "Unsupported numeric line assertion")
                matches = [line[len(check["prefix"]):] for line in text.splitlines() if line.startswith(check["prefix"])]
                require(bool(matches), "Numeric line missing")
                try:
                    number = float(matches[0])
                except ValueError:
                    raise CheckFailure("Invalid numeric line") from None
                require(math.isfinite(number) and abs(number - check["value"]) <= check["absoluteTolerance"], "Numeric tolerance mismatch")
        elif kind == "multiset":
            actual = strict_json(text)
            require(isinstance(actual, list) and all(isinstance(v, str) for v in actual), "Expected string array")
            require(Counter(actual) == Counter(expected), "Multiset mismatch")
        elif kind == "dice":
            require(set(expected) == {"count", "sides", "total"} and expected["total"] == "sum of rolls", "Unsupported dice assertion")
            actual = strict_json(text)
            rolls = actual.get("rolls") if isinstance(actual, dict) else None
            require(isinstance(rolls, list) and len(rolls) == expected["count"], "Dice count mismatch")
            require(all(type(v) is int and 1 <= v <= expected["sides"] for v in rolls), "Dice outside bounds")
            require(type(actual.get("total")) is int and actual["total"] == sum(rolls), "Dice total mismatch")
        elif kind == "one_of":
            require(text in expected["values"], "Output not among documented alternatives")
        elif kind == "identifier_batch":
            actual = strict_json(text)
            spec = expected["fields"]
            ids = actual.get("ids")
            require(isinstance(ids, list) and len(ids) == spec["count"], "Identifier count mismatch")
            require(actual.get("mode") == spec["mode"], "Identifier mode mismatch")
            require(all(isinstance(item, str) for item in ids), "Identifier must be text")
            require(actual.get("text") == "\n".join(ids), "Identifier Copy text mismatch")
            for item in ids:
                if spec["mode"] == "Nano ID":
                    require(len(item) == spec["length"] and re.fullmatch(r"[A-Za-z0-9_-]+", item), "Nano ID shape mismatch")
                    continue
                braces = spec.get("braces", False)
                require(item.startswith("{") == braces and item.endswith("}") == braces, "UUID braces mismatch")
                raw = item[1:-1] if braces else item
                hyphens = spec.get("hyphens", True)
                pattern = r"[0-9A-Fa-f]{8}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{12}" if hyphens else r"[0-9A-Fa-f]{32}"
                require(re.fullmatch(pattern, raw), "UUID shape mismatch")
                require(raw == (raw.upper() if spec.get("uppercase", False) else raw.lower()), "UUID case mismatch")
                encoded = bytes.fromhex(raw.replace("-", ""))
                version = 7 if spec["mode"] == "UUID v7" else 4
                require(encoded[6] >> 4 == version and encoded[8] & 0xc0 == 0x80, "UUID version/variant mismatch")
                if version == 7:
                    require(str(int.from_bytes(encoded[:6], "big")) == spec["unixMilliseconds"], "UUID timestamp mismatch")
        elif kind == "random_lines":
            for line in lines(text, expected["count"]):
                require(len(line) == expected["length"] and all(c in expected["alphabet"] for c in line), "Random output structure mismatch")
        elif kind == "encoded_lines":
            for line in lines(text, expected["count"]):
                encoding = expected["encoding"]
                if encoding == "Hex":
                    require(len(line) == expected["bytes"] * 2 and re.fullmatch("[0-9a-f]+", line), "Hex output mismatch")
                else:
                    require(encoding in ("Base64", "Base64URL"), "Unsupported encoding fixture")
                    require(len(canonical_base64(line, encoding == "Base64URL")) == expected["bytes"], "Decoded byte count mismatch")
        elif kind == "uuid":
            for line in lines(text, expected["count"]):
                require(re.fullmatch(r"[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}", line), "UUID version/variant mismatch")
        elif kind == "aes_envelope":
            prefix = "polymath:v1:aes256gcm:"
            require(text.startswith(prefix), "AES envelope type mismatch")
            require(len(canonical_base64(text[len(prefix):])) == expected["decoded_bytes"], "AES envelope size mismatch")
            reopened = roundtrip(text, record["parameters"])
            require(reopened.get("extension") == "txt" and reopened.get("output") == expected["plaintext"], "AES authenticated roundtrip mismatch")
        else:
            raise CheckFailure("Unsupported assertion type")


class Candidate:
    def __init__(self, process, endpoint, deadline):
        self.process, self.endpoint, self.deadline = process, endpoint, deadline
        self.operation_calls = 0

    def record(self):
        require(self.process.poll() is None, "Owned candidate exited")
        metadata = self.endpoint.lstat()
        require(stat.S_ISREG(metadata.st_mode) and stat.S_IMODE(metadata.st_mode) == 0o600
                and metadata.st_uid == os.getuid(), "Endpoint is not an owned private regular file")
        require(metadata.st_size <= 8192, "Endpoint record too large")
        record = strict_json(self.endpoint.read_text())
        require(record.get("pid") == self.process.pid and record.get("host") == "127.0.0.1", "Endpoint ownership/loopback mismatch")
        require(type(record.get("port")) is int and 1 <= record["port"] <= 65535
                and isinstance(record.get("token"), str) and bool(record["token"]), "Incomplete endpoint record")
        return record

    def call(self, method, params=None, deadline=None):
        deadline = min(self.deadline, deadline or self.deadline)
        remaining = deadline - time.monotonic()
        require(remaining > 0, "Candidate deadline exceeded")
        record = self.record()
        payload = {"id": 1, "token": record["token"], "method": method, "params": params or {}}
        with socket.create_connection(("127.0.0.1", record["port"]), timeout=min(5, remaining)) as connection:
            connection.settimeout(min(10, max(.001, deadline - time.monotonic())))
            connection.sendall((json.dumps(payload) + "\n").encode())
            raw = bytearray()
            while b"\n" not in raw:
                remaining = deadline - time.monotonic()
                require(remaining > 0, "Candidate request deadline exceeded")
                require(len(raw) <= MAX_RESPONSE, "Response above byte limit")
                connection.settimeout(min(10, remaining))
                chunk = connection.recv(min(65536, MAX_RESPONSE + 1 - len(raw)))
                if not chunk:
                    break
                raw.extend(chunk)
        raw = bytes(raw)
        require(len(raw) <= MAX_RESPONSE and raw.endswith(b"\n"), "Response missing or above byte limit")
        result = strict_json(raw)
        require(result.get("ok") is True, "Candidate rejected control request: " + method)
        return result.get("result")

    def run(self, tool_id, text, parameters, defaults, deadline):
        require(tool_id in defaults, "Unknown fixture tool")
        require(set(parameters) <= set(defaults[tool_id]), "Fixture has unknown parameter")
        merged = {**defaults[tool_id], **parameters}
        self.operation_calls += 1
        self.call("app.utilities.run", {"id": tool_id, "input": text, "parameters": merged}, deadline)
        state = self.call("app.utilities.inspect", deadline=deadline)
        while True:
            require(state.get("selected") == tool_id, "Selected tool differs from request")
            require(state.get("error") is None, "Utility returned an error")
            require(type(state.get("running")) is bool, "Missing operation state")
            if not state["running"]:
                require(isinstance(state.get("output"), str), "Operation ended without output")
                return state
            require(time.monotonic() < min(deadline, self.deadline), "Utility case timed out")
            time.sleep(.05)
            state = self.call("app.utilities.inspect", deadline=deadline)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, help="Existing candidate executable; required except with --validate-only")
    parser.add_argument("--output", type=Path, default=ROOT / "artifacts/utilities-catalogue-smoke")
    parser.add_argument("--case-timeout", type=float, default=30)
    parser.add_argument("--total-timeout", type=float, default=900)
    parser.add_argument("--validate-only", action="store_true", help="Validate all fixture schemas without launching an app")
    args = parser.parse_args()
    cases, catalogues, ids = load_catalogues()
    if args.validate_only:
        print(json.dumps({"status": "schemas-validated-only", "catalogues": len(catalogues), "cases": len(cases), "uniqueTools": len(ids)}))
        return 0
    if sys.platform != "darwin" or args.binary is None:
        parser.error("Execution requires macOS and an explicit --binary candidate")
    if not 1 <= args.case_timeout <= 120 or not 30 <= args.total_timeout <= 1800:
        parser.error("Use case timeout 1–120s and total timeout 30–1800s")
    binary = args.binary.expanduser().resolve(strict=True)
    if not binary.is_file() or not os.access(binary, os.X_OK) or binary.is_relative_to(Path("/Applications")):
        parser.error("Use an existing candidate executable outside Applications")
    args.output.mkdir(parents=True, exist_ok=True)
    output = Path(tempfile.mkdtemp(prefix="run-", dir=args.output.resolve()))
    endpoint = output / "control.json"
    temporary, data = output / "tmp", output / "app-data"
    for folder in (temporary, data):
        folder.mkdir(mode=0o700)
    env = {"PATH": "/usr/bin:/bin:/usr/sbin:/sbin", "TMPDIR": str(temporary),
           "LANG": "en_US.UTF-8", "POLYMATH_NO_PREFS": "1", "PDFCRAFT_SYSTEM_FONTS": "0", "POLYMATH_DATA_DIR": str(data)}
    if "HOME" in os.environ:
        env["HOME"] = os.environ["HOME"]  # Preserve the system home; app data is explicitly isolated.
    report = {"status": "running", "mode": "macOS candidate host control", "binary": str(binary),
              "binarySha256": digest(binary), "harnessSha256": digest(Path(__file__)),
              "expectedCases": EXPECTED_CASES, "expectedTools": EXPECTED_TOOLS, "catalogues": catalogues,
              "checks": [], "resetCalls": 0,
              "limitations": ["Positive host-dispatch cases only; no visual, keyboard, file-picker or all-option acceptance.",
                                                "No Android/Windows acceptance or security-audit clearance.",
                                                "Synthetic local fixture inputs; no clipboard or external-network tool actions."]}
    process = None
    started = time.monotonic()
    previous_handler = signal.getsignal(signal.SIGALRM)

    def timeout(_number, _frame):
        raise CheckFailure("Total smoke-test deadline exceeded")

    signal.signal(signal.SIGALRM, timeout)
    signal.setitimer(signal.ITIMER_REAL, args.total_timeout)
    try:
        process = subprocess.Popen([str(binary), "--control", str(endpoint)], env=env, cwd=output,
                                   stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        report["ownedPid"] = process.pid
        candidate = Candidate(process, endpoint, started + args.total_timeout)
        startup_deadline = min(started + 60, candidate.deadline)
        while True:
            try:
                candidate.record()
                break
            except (FileNotFoundError, json.JSONDecodeError):
                require(process.poll() is None, "Candidate exited during startup")
                require(time.monotonic() < startup_deadline, "Candidate startup timed out")
                time.sleep(.1)
        tools = candidate.call("app.utilities.list")["tools"]
        require(len(tools) == EXPECTED_TOOLS and len({t["id"] for t in tools}) == EXPECTED_TOOLS,
                "Registry count or duplicate ID mismatch")
        require({t["id"] for t in tools} == ids, "Candidate registry differs from fixture IDs")
        defaults = {tool["id"]: {field["key"]: field["default"] for field in tool["fields"]} for tool in tools}
        require(all(len(defaults[tool["id"]]) == len(tool["fields"]) for tool in tools), "Duplicate registry option key")
        require(all(isinstance(v, str) for values in defaults.values() for v in values.values()), "Invalid registry defaults")
        for record in cases:
            case = record["case"]
            case_start = time.monotonic()
            deadline = min(case_start + args.case_timeout, candidate.deadline)
            check = {"catalogue": record["catalogue"], "caseIndex": record["index"], "id": case["id"], "status": "running"}
            report["checks"].append(check)
            state = candidate.run(case["id"], case["input"], record["parameters"], defaults, deadline)
            used_ids = {case["id"]}

            def reopen_envelope(text, options):
                used_ids.add("decrypt-text")
                return candidate.run("decrypt-text", text, options, defaults, deadline)

            check_output(record, state, reopen_envelope)
            # Discard only this test's verified synthetic sessions. This explicit
            # reset keeps the app's eight-session unsaved-work guard effective.
            for tool_id in sorted(used_ids):
                cleared = candidate.call("app.utilities.reset", {"id": tool_id}, deadline)
                # Native file reset releases retained handles on its worker.
                # Wait for that explicit operation; never retry a rejected run.
                while cleared.get("running") is True:
                    require(time.monotonic() < deadline, "Reset cleanup timed out")
                    time.sleep(.01)
                    cleared = candidate.call("app.utilities.inspect", deadline=deadline)
                require(cleared.get("running") is False, "Missing reset completion state")
                report["resetCalls"] += 1
            check.update(status="passed", extension=state["extension"], outputBytes=len(state["output"].encode()),
                         resetIds=sorted(used_ids), durationSeconds=round(time.monotonic() - case_start, 3))
            if len(report["checks"]) % 25 == 0:
                print(json.dumps({"passedCases": len(report["checks"]), "totalCases": EXPECTED_CASES}), flush=True)
        report["binarySha256After"] = digest(binary)
        require(report["binarySha256After"] == report["binarySha256"], "Candidate binary changed during acceptance")
        report.update(status="passed", operationCalls=candidate.operation_calls,
                      extraRoundtripCalls=candidate.operation_calls - len(cases))
    except (Exception, KeyboardInterrupt) as error:
        # Unexpected parser/library exception strings can embed output. Keep only known safe
        # assertion messages; no generated keys, passwords or request payloads enter receipts.
        message = str(error) if isinstance(error, CheckFailure) else type(error).__name__
        report.update(status="failed", error=message)
        if report["checks"] and report["checks"][-1]["status"] == "running":
            report["checks"][-1].update(status="failed", error=message)
    finally:
        signal.setitimer(signal.ITIMER_REAL, 0)
        signal.signal(signal.SIGALRM, previous_handler)
        if process is not None and process.poll() is None:
            process.terminate()
            try:
                process.wait(timeout=10)
            except subprocess.TimeoutExpired:
                process.kill()
                process.wait(timeout=5)
        if process is not None and endpoint.exists():
            try:
                if endpoint.is_file() and not endpoint.is_symlink() and strict_json(endpoint.read_text()).get("pid") == process.pid:
                    endpoint.unlink()
                else:
                    report["endpointCleanup"] = "Ownership could not be verified"
            except (OSError, ValueError, CheckFailure):
                report["endpointCleanup"] = "Ownership could not be verified"
        report["passedCases"] = sum(check["status"] == "passed" for check in report["checks"])
        report["passedUniqueTools"] = len({check["id"] for check in report["checks"] if check["status"] == "passed"})
        report["durationSeconds"] = round(time.monotonic() - started, 3)
        (output / "report.json").write_text(json.dumps(report, indent=2) + "\n")
        print(json.dumps({"status": report["status"], "passedCases": report["passedCases"], "report": str(output / "report.json")}))
    return 0 if report["status"] == "passed" else 1


if __name__ == "__main__":
    raise SystemExit(main())
