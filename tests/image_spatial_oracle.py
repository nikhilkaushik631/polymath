#!/usr/bin/env python3
"""Independent, deterministic RGBA oracle for Polymath image effects.

These contributor-original rules operate on encoded 8-bit sRGB, not linear
light. Every neighborhood clamps coordinates to the nearest image edge.
Gaussian blur uses radius r=1..40, sigma=max(r/3,0.5), and normalized weights
exp(-d*d/(2*sigma*sigma)) for d=-r..r. This oracle sums the full 2D product
kernel; production uses separable ring-buffer passes. Accumulate C*A and A,
round alpha half up, then round unassociated C*A/A half up. Rounded zero alpha
becomes [0,0,0,0]. No intermediate Gaussian quantization is permitted.

Pixelation uses top-left-anchored blocks of size 2..80, averaging each actual
partial edge block: A=floor((sumA+floor(n/2))/n), and each channel is
floor((sumCA+floor(sumA/2))/sumA). Rounded zero alpha becomes zero RGBA.

Sobel, emboss and sharpen retain the center alpha, returning an alpha-zero
center pixel unchanged. Neighbor channel C is composited over the center:
(neighborC*neighborA + centerC*(255-neighborA))/255. Sobel and emboss use the
unrounded encoded brightness (2126R+7152G+722B)/10000. Sobel kernels are
Gx=[[-1,0,1],[-2,0,2],[-1,0,1]], Gy=[[-1,-2,-1],[0,0,0],[1,2,1]]; output gray
is round-half-up(clamp(hypot(Gx,Gy)/4,0,255)). Emboss gray uses
[[-2,-1,0],[-1,0,1],[0,1,2]] plus128. Sharpen applies
[[0,-1,0],[-1,5,-1],[0,-1,0]] independently to RGB. Clamp before rounding.

Strength s=0 returns exact original RGBA; s=100 returns exact full effect.
Otherwise wa=(100-s)*originalA, wb=s*effectA, den=wa+wb;
A=floor((den+50)/100), C=floor((originalC*wa+effectC*wb+floor(den/2))/den).
Rounded zero alpha becomes zero RGBA. Existing point effects use their declared
integer rules, with the same strength mixer. Expected pixels never come from
the Rust implementation, a production export, or a reference-site execution.

--check regenerates in memory and requires exact fixture-file bytes. No images,
network requests, third-party packages, build processes or temporary files.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import math
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUTPUT = ROOT / "docs/testing/image-spatial-fixtures.json"

SOURCES = {
    "asymmetric": {
        "width": 5, "height": 3,
        "pixels": [
            [250, 10, 20, 255], [20, 240, 30, 128], [30, 40, 230, 0],
            [17, 83, 201, 77], [255, 255, 255, 1],
            [200, 180, 10, 255], [10, 190, 180, 80], [170, 10, 190, 255],
            [0, 0, 0, 254], [255, 127, 1, 33],
            [11, 63, 214, 199], [44, 222, 89, 150], [1, 2, 3, 255],
            [81, 123, 245, 0], [249, 14, 176, 230],
        ],
    },
    "single-row": {
        "width": 5, "height": 1,
        "pixels": [[255, 0, 0, 255], [0, 0, 255, 0], [0, 220, 20, 96],
                   [225, 100, 7, 255], [19, 31, 87, 128]],
    },
    "single-column": {
        "width": 1, "height": 4,
        "pixels": [[0, 0, 0, 255], [255, 255, 255, 255],
                   [0, 254, 19, 1], [87, 26, 189, 128]],
    },
    "transparent": {
        "width": 3, "height": 2,
        "pixels": [[255, 0, 0, 0], [0, 255, 0, 0], [0, 0, 255, 0],
                   [123, 56, 207, 0], [255, 255, 255, 0], [0, 0, 0, 0]],
    },
    "opaque-edge": {
        "width": 3, "height": 3,
        "pixels": [[0, 0, 0, 255], [10, 10, 10, 255], [255, 255, 255, 255],
                   [0, 0, 0, 255], [77, 129, 201, 255], [255, 255, 255, 255],
                   [0, 0, 0, 255], [10, 10, 10, 255], [255, 255, 255, 255]],
    },
    "one-pixel": {"width": 1, "height": 1, "pixels": [[37, 181, 93, 144]]},
    "hidden-blue-edge": {
        "width": 2, "height": 1,
        "pixels": [[255, 0, 0, 255], [0, 0, 255, 0]],
    },
    "tall-ring-wrap": {
        "width": 3, "height": 13,
        "pixels": [[(i * 37 + 11) % 256, (i * 73 + 29) % 256,
                    (i * 19 + 181) % 256, (0, 17, 128, 255, 219)[i % 5]]
                   for i in range(39)],
    },
}

KX = ((-1, 0, 1), (-2, 0, 2), (-1, 0, 1))
KY = ((-1, -2, -1), (0, 0, 0), (1, 2, 1))
EMBOSS = ((-2, -1, 0), (-1, 0, 1), (0, 1, 2))
SHARPEN = ((0, -1, 0), (-1, 5, -1), (0, -1, 0))


def rounded(value):
    return int(math.floor(min(255.0, max(0.0, value)) + 0.5))


def at(source, x, y):
    x = min(source["width"] - 1, max(0, x))
    y = min(source["height"] - 1, max(0, y))
    return source["pixels"][y * source["width"] + x]


def gaussian(source, radius):
    sigma = max(radius / 3, 0.5)
    weights = [math.exp(-d * d / (2 * sigma * sigma)) for d in range(-radius, radius + 1)]
    total = sum(weights)
    weights = [w / total for w in weights]
    output = []
    for y in range(source["height"]):
        for x in range(source["width"]):
            # Deliberately direct 2D convolution, independent of the production
            # separable row-ring algorithm and its intermediate storage.
            terms = []
            for dy, wy in zip(range(-radius, radius + 1), weights):
                for dx, wx in zip(range(-radius, radius + 1), weights):
                    pixel = at(source, x + dx, y + dy)
                    terms.append((wx * wy, pixel))
            alpha = math.fsum(weight * pixel[3] for weight, pixel in terms)
            a = rounded(alpha)
            output.append([rounded(math.fsum(weight * p[c] * p[3] for weight, p in terms) / alpha)
                           for c in range(3)] + [a] if a else [0, 0, 0, 0])
    return output


def pixelate(source, size):
    output = [[0, 0, 0, 0] for _ in source["pixels"]]
    width, height = source["width"], source["height"]
    for top in range(0, height, size):
        for left in range(0, width, size):
            indexes = [y * width + x for y in range(top, min(top + size, height))
                       for x in range(left, min(left + size, width))]
            alpha = sum(source["pixels"][i][3] for i in indexes)
            n = len(indexes)
            a = (alpha + n // 2) // n
            color = [(sum(source["pixels"][i][c] * source["pixels"][i][3] for i in indexes)
                      + alpha // 2) // alpha for c in range(3)] + [a] if a else [0, 0, 0, 0]
            for i in indexes:
                output[i] = color[:]
    return output


def convolve(source, operation):
    output = []
    for y in range(source["height"]):
        for x in range(source["width"]):
            center = at(source, x, y)
            if center[3] == 0:
                output.append(center[:])
                continue
            neighbors = []
            for ky, dy in enumerate((-1, 0, 1)):
                for kx, dx in enumerate((-1, 0, 1)):
                    p = at(source, x + dx, y + dy)
                    rgb = [(p[c] * p[3] + center[c] * (255 - p[3])) / 255 for c in range(3)]
                    brightness = sum(v * w for v, w in zip(rgb, (2126, 7152, 722))) / 10000
                    neighbors.append((ky, kx, rgb, brightness))
            if operation == "edge-detection":
                gx = sum(luma * KX[ky][kx] for ky, kx, _, luma in neighbors)
                gy = sum(luma * KY[ky][kx] for ky, kx, _, luma in neighbors)
                color = [rounded(math.hypot(gx, gy) / 4)] * 3
            elif operation == "emboss-image":
                color = [rounded(128 + sum(luma * EMBOSS[ky][kx] for ky, kx, _, luma in neighbors))] * 3
            elif operation == "sharpen-image":
                color = [rounded(sum(rgb[c] * SHARPEN[ky][kx] for ky, kx, rgb, _ in neighbors)) for c in range(3)]
            else:
                raise ValueError(operation)
            output.append(color + [center[3]])
    return output


def point(source, operation):
    output = []
    for pixel in source["pixels"]:
        rgb = pixel[:3]
        if operation == "grayscale-image":
            rgb = [(2126 * rgb[0] + 7152 * rgb[1] + 722 * rgb[2] + 5000) // 10000] * 3
        elif operation == "invert-image":
            rgb = [255 - v for v in rgb]
        elif operation == "threshold-image":
            luma = (2126 * rgb[0] + 7152 * rgb[1] + 722 * rgb[2] + 5000) // 10000
            rgb = [255 if luma >= 128 else 0] * 3
        elif operation == "posterize-image":
            rgb = [(((v * 3 + 127) // 255) * 255 + 1) // 3 for v in rgb]
        elif operation == "solarize-image":
            rgb = [255 - v if v >= 128 else v for v in rgb]
        else:
            raise ValueError(operation)
        output.append(rgb + [pixel[3]])
    return output


def mix(original, effect, strength):
    if strength == 0:
        return [p[:] for p in original]
    if strength == 100:
        return effect
    result = []
    for a, b in zip(original, effect):
        wa, wb = (100 - strength) * a[3], strength * b[3]
        denominator = wa + wb
        alpha = (denominator + 50) // 100
        result.append([(a[c] * wa + b[c] * wb + denominator // 2) // denominator
                       for c in range(3)] + [alpha] if alpha else [0, 0, 0, 0])
    return result


def make_case(name, operation, source_name, strength=100, **parameters):
    source = SOURCES[source_name]
    if operation == "blur-image":
        effect = gaussian(source, parameters.get("radius", 6))
    elif operation == "pixel-art-maker":
        effect = pixelate(source, parameters.get("block_size", 12))
    elif operation in ("edge-detection", "emboss-image", "sharpen-image"):
        effect = convolve(source, operation)
    else:
        effect = point(source, operation)
    return {"case": name, "operation": operation, "source": source_name, "strength": strength,
            "parameters": parameters, "tolerance": 1 if operation == "blur-image" and strength else 0,
            "expected": mix(source["pixels"], effect, strength)}


def payload():
    operations = ["blur-image", "edge-detection", "emboss-image", "pixel-art-maker", "sharpen-image"]
    cases = []
    for operation in operations:
        parameters = {"radius": 2} if operation == "blur-image" else {"block_size": 2} if operation == "pixel-art-maker" else {}
        for strength in (0, 37, 100):
            cases.append(make_case(f"{operation}-asymmetric-strength-{strength}", operation, "asymmetric", strength, **parameters))
        for source in ("single-row", "single-column", "transparent", "opaque-edge"):
            cases.append(make_case(f"{operation}-{source}", operation, source, **parameters))
    cases.extend([
        make_case("blur-maximum-radius-one-pixel", "blur-image", "one-pixel", radius=40),
        make_case("blur-hidden-blue-no-bleed", "blur-image", "hidden-blue-edge", radius=1),
        make_case("blur-half-strength-hidden-blue", "blur-image", "hidden-blue-edge", 50, radius=1),
        make_case("blur-ring-wrap-full-strength", "blur-image", "tall-ring-wrap", radius=2),
        make_case("blur-ring-wrap-half-strength", "blur-image", "tall-ring-wrap", 50, radius=2),
        make_case("pixel-block-larger-than-image", "pixel-art-maker", "asymmetric", block_size=80),
        make_case("pixel-partial-edge-block-three", "pixel-art-maker", "asymmetric", block_size=3),
    ])
    for operation in ("grayscale-image", "invert-image", "threshold-image", "posterize-image", "solarize-image"):
        for strength in (0, 50):
            cases.append(make_case(f"{operation}-strength-{strength}", operation, "asymmetric", strength))
    assert len(cases) == 52
    assert len({case["case"] for case in cases}) == len(cases)
    for case in cases:
        source = SOURCES[case["source"]]
        assert len(case["expected"]) == source["width"] * source["height"]
        assert all(len(pixel) == 4 and all(0 <= channel <= 255 for channel in pixel) for pixel in case["expected"])
    return {
        "schemaVersion": 1,
        "provenance": "Contributor-original synthetic sources and independent standard-library Python arithmetic. No Rust-produced goldens or reference-site pixel output.",
        "contract": __doc__.split("\n\n--check", 1)[0].strip(),
        "gaussianTolerance": "At most one channel value for differing floating-point summation order between full-2D oracle and separable production; alpha and visible channels checked. All other raw vectors exact.",
        "sources": SOURCES,
        "cases": cases,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    encoded = (json.dumps(payload(), indent=2, ensure_ascii=False) + "\n").encode()
    if args.check:
        if not OUTPUT.is_file() or OUTPUT.read_bytes() != encoded:
            raise SystemExit("Independent spatial fixtures differ; regenerate and review the contract before running Rust tests.")
    else:
        OUTPUT.write_bytes(encoded)
    print(json.dumps({"status": "checked" if args.check else "written", "cases": 52,
                      "path": str(OUTPUT.relative_to(ROOT)), "bytes": len(encoded),
                      "sha256": hashlib.sha256(encoded).hexdigest()}))


if __name__ == "__main__":
    main()
