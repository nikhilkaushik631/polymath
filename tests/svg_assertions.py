"""Independent, bounded assertions for the isolated desktop SVG catalogue.

No application imports, renderer, filesystem IO or network access. Pillow is
loaded only when checking PNG output; missing Pillow is an explicit failure.
"""
import base64
import binascii
import hashlib
import io
import json
import math
import struct
import xml.etree.ElementTree as ET
import zlib

SVG_NS = "http://www.w3.org/2000/svg"
MAX_RESULT = 4 * 1024 * 1024
MAX_PNG = 2 * 1024 * 1024
MAX_PREVIEW_EDGE = 640
MAX_PNG_EDGE = 16384
MAX_PNG_PIXELS = 16_000_000


def require(condition, message):
    if not condition:
        raise ValueError("SVG assertion: " + message)


def integer(value, minimum, maximum, label):
    require(type(value) is int and minimum <= value <= maximum, label)
    return value


def canonical_base64(value, limit, label):
    require(isinstance(value, str) and len(value) <= 4 * ((limit + 2) // 3), label + " encoded budget")
    try:
        raw = base64.b64decode(value, validate=True)
    except (ValueError, binascii.Error) as error:
        raise ValueError("SVG assertion: " + label + " invalid Base64") from error
    require(len(raw) <= limit and base64.b64encode(raw).decode("ascii") == value,
            label + " must be canonical bounded Base64")
    return raw


def _json_budget(actual):
    try:
        size = 0
        # Pretty-printing is the public Output::json representation. Accumulate
        # encoded chunks rather than retaining a second full serialized result.
        for chunk in json.JSONEncoder(ensure_ascii=False, allow_nan=False, indent=2).iterencode(actual):
            size += len(chunk.encode("utf-8"))
            require(size <= MAX_RESULT, "serialized result exceeds 4 MiB")
    except (TypeError, OverflowError, RecursionError, UnicodeError) as error:
        raise ValueError("SVG assertion: result is not bounded JSON") from error


def _pointer(value, pointer):
    require(isinstance(pointer, str) and pointer.startswith("/"), "fixture JSON pointer")
    try:
        for key in pointer[1:].split("/"):
            key = key.replace("~1", "/").replace("~0", "~")
            value = value[int(key)] if isinstance(value, list) else value[key]
        return value
    except (KeyError, IndexError, TypeError, ValueError) as error:
        raise ValueError("SVG assertion: missing field " + pointer) from error


def _equal(actual, expected):
    if isinstance(expected, bool) or actual is None or expected is None:
        return type(actual) is type(expected) and actual == expected
    if isinstance(expected, (int, float)):
        return type(actual) in (int, float) and actual == expected
    if isinstance(expected, dict):
        return isinstance(actual, dict) and actual.keys() == expected.keys() and all(
            _equal(actual[key], value) for key, value in expected.items())
    if isinstance(expected, list):
        return isinstance(actual, list) and len(actual) == len(expected) and all(
            _equal(a, b) for a, b in zip(actual, expected))
    return type(actual) is type(expected) and actual == expected


def _xml_assertions(source, assertions):
    require(isinstance(source, str), "optimizedSvg must be text")
    require("<!DOCTYPE" not in source and "<!ENTITY" not in source, "optimized SVG contains a declaration")
    try:
        parser = ET.XMLParser(target=ET.TreeBuilder(insert_comments=True))
        root = ET.fromstring(source, parser=parser)
    except (ET.ParseError, ValueError, RecursionError) as error:
        raise ValueError("SVG assertion: optimizedSvg is malformed XML") from error
    require(root.tag == "{" + SVG_NS + "}svg", "optimized SVG namespace/root")
    nodes = [node for node in root.iter() if isinstance(node.tag, str)]
    local = lambda node: node.tag.rsplit("}", 1)[-1]
    counts = {}
    for node in nodes:
        counts[local(node)] = counts.get(local(node), 0) + 1
    for key, value in assertions.get("rootAttributes", {}).items():
        require(root.get(key) == value, "root attribute " + key)
    if "elementCounts" in assertions:
        require(counts == assertions["elementCounts"], "optimized element counts")
    if "comments" in assertions:
        require([node.text or "" for node in root.iter() if node.tag is ET.Comment]
                == assertions["comments"], "comment contents/order")
    for tag, values in assertions.get("elementTexts", {}).items():
        require(["".join(node.itertext()) for node in nodes if local(node) == tag] == values,
                "element text/whitespace for " + tag)
    for tag, attributes in assertions.get("attributesByTag", {}).items():
        selected = [node for node in nodes if local(node) == tag]
        require(len(selected) == len(attributes), "attribute element count for " + tag)
        for node, expected in zip(selected, attributes):
            require(all(node.get(key) == value for key, value in expected.items()), "attributes for " + tag)
    return counts


def _png_structure(raw, width, height):
    require(raw.startswith(b"\x89PNG\r\n\x1a\n"), "PNG signature")
    offset, chunks, idat, ended = 8, 0, False, False
    while offset < len(raw):
        require(not ended and offset + 12 <= len(raw), "PNG trailing/truncated framing")
        length = struct.unpack_from("!I", raw, offset)[0]
        kind = raw[offset + 4:offset + 8]
        end = offset + length + 12
        require(end <= len(raw), "PNG truncated chunk")
        data = raw[offset + 8:end - 4]
        crc = struct.unpack_from("!I", raw, end - 4)[0]
        require((zlib.crc32(kind + data) & 0xffffffff) == crc, "PNG chunk CRC")
        chunks += 1
        require(chunks <= 4096, "PNG chunk budget")
        if chunks == 1:
            require(kind == b"IHDR" and length == 13, "PNG first IHDR")
            require(struct.unpack_from("!II", data) == (width, height), "PNG IHDR dimensions")
        else:
            require(kind != b"IHDR", "PNG duplicate IHDR")
        require(kind not in (b"acTL", b"fcTL", b"fdAT"), "unexpected animated PNG")
        if kind == b"IDAT":
            idat = True
        if kind == b"IEND":
            require(length == 0 and idat, "PNG empty/missing image stream")
            ended = True
        offset = end
    require(ended and offset == len(raw), "PNG missing complete IEND")


def _png_assertions(png, assertions):
    require(isinstance(png, dict), "missing PNG output")
    width = integer(png.get("width"), 1, MAX_PNG_EDGE, "PNG width")
    height = integer(png.get("height"), 1, MAX_PNG_EDGE, "PNG height")
    require(width * height <= MAX_PNG_PIXELS, "PNG pixel budget")
    require(width == assertions["width"] and height == assertions["height"], "PNG expected dimensions")
    raw = canonical_base64(png.get("base64"), MAX_PNG, "PNG")
    require(png.get("sha256") == hashlib.sha256(raw).hexdigest(), "PNG SHA-256")
    _png_structure(raw, width, height)
    try:
        from PIL import Image
        with Image.open(io.BytesIO(raw)) as picture:
            require(picture.format == "PNG" and picture.size == (width, height), "decoded PNG format/dimensions")
            require(getattr(picture, "n_frames", 1) == 1, "PNG frame count")
            picture.load()  # Demand full independent decoding, not just IHDR.
            rgba = picture.convert("RGBA")
            try:
                if "uniformRgba" in assertions:
                    pixel = bytes(assertions["uniformRgba"])
                    require(len(pixel) == 4, "uniform pixel fixture")
                    row = pixel * width
                    for y in range(height):
                        with rgba.crop((0, y, width, y + 1)) as line:
                            require(line.tobytes() == row, "PNG decoded pixels")
                if "rgbaBase64" in assertions:
                    expected = canonical_base64(assertions["rgbaBase64"], width * height * 4, "PNG pixel fixture")
                    require(len(expected) == width * height * 4 and rgba.tobytes() == expected, "PNG decoded pixel bytes")
            finally:
                rgba.close()
    except ImportError as error:
        raise ValueError("SVG assertion: Pillow is required for full PNG verification") from error
    except (OSError, SyntaxError, struct.error) as error:
        raise ValueError("SVG assertion: complete PNG decoding failed") from error


def check_svg_output(actual: dict, case: dict):
    """Validate the frozen host-only catalogue result; raise ValueError on failure."""
    require(isinstance(actual, dict) and isinstance(case, dict), "result/case object")
    _json_budget(actual)
    expected = case.get("expected", {})
    require(expected.get("type") == "json_fields", "unsupported fixture expectation")
    for pointer, literal in expected.get("fields", {}).items():
        require(_equal(_pointer(actual, pointer), literal), "field mismatch " + pointer)
    dimensions = actual.get("dimensions")
    require(isinstance(dimensions, dict), "missing dimensions")
    for key in ("intrinsicWidth", "intrinsicHeight"):
        value = dimensions.get(key)
        require(type(value) in (int, float) and math.isfinite(value) and value > 0, "intrinsic dimension " + key)
    pw = integer(dimensions.get("pngWidth"), 1, MAX_PNG_EDGE, "intended PNG width")
    ph = integer(dimensions.get("pngHeight"), 1, MAX_PNG_EDGE, "intended PNG height")
    require(pw * ph <= MAX_PNG_PIXELS, "intended PNG pixel budget")
    preview = actual.get("preview")
    require(isinstance(preview, dict), "missing preview")
    width = integer(preview.get("width"), 1, MAX_PREVIEW_EDGE, "preview width")
    height = integer(preview.get("height"), 1, MAX_PREVIEW_EDGE, "preview height")
    try:
        edge = int(case.get("parameters", {}).get("preview_edge", "128"))
    except (TypeError, ValueError) as error:
        raise ValueError("SVG assertion: invalid fixture preview edge") from error
    integer(edge, 1, MAX_PREVIEW_EDGE, "fixture preview edge")
    ratio = min(1.0, edge / max(dimensions["intrinsicWidth"], dimensions["intrinsicHeight"]))
    expected_width = max(1, math.floor(dimensions["intrinsicWidth"] * ratio + 0.5))
    expected_height = max(1, math.floor(dimensions["intrinsicHeight"] * ratio + 0.5))
    require((width, height) == (expected_width, expected_height), "preview aspect ratio/no-upscale dimensions")
    raw = canonical_base64(preview.get("rgbaBase64"), MAX_PREVIEW_EDGE ** 2 * 4, "preview RGBA")
    require(len(raw) == width * height * 4, "preview RGBA byte length")
    inspection = actual.get("inspection")
    source = actual.get("optimizedSvg")
    require(isinstance(source, str) and isinstance(inspection, dict), "missing source/inspection")
    require(inspection.get("optimizedBytes") == len(source.encode("utf-8")), "optimized UTF-8 byte count")
    require(inspection.get("sourceBytes") == len(case["input"].encode("utf-8")), "source UTF-8 byte count")
    require(isinstance(actual.get("diagnostics"), list) and all(isinstance(item, str) for item in actual["diagnostics"]), "diagnostics string array")
    counts = _xml_assertions(source, case.get("svgAssertions", {}))
    for key in ("sourceBytes", "optimizedBytes", "originalElements", "optimizedElements", "pathOperations", "embeddedImageBytes"):
        integer(inspection.get(key), 0, MAX_RESULT, "inspection integer " + key)
    require(_equal(inspection.get("elementCounts"), counts), "inspection histogram differs from optimized XML")
    require(inspection["optimizedElements"] == sum(counts.values()), "inspection optimized element total")
    if case.get("id") == "svg-to-png":
        require("pngAssertions" in case, "PNG route lacks independent pixel expectations")
    if "pngAssertions" in case:
        _png_assertions(actual.get("png"), case["pngAssertions"])
