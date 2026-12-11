#!/usr/bin/env python3
"""Independent synthetic RGBA oracle for nine original Polymath effects.

All rules operate on encoded 8-bit sRGB. They preserve source alpha. At full
effect, a source pixel with alpha zero returns its original hidden RGB. Every
effect then uses the shared strength mixer: s=0 returns exact original RGBA,
s=100 returns exact effect RGBA; otherwise wa=(100-s)*originalA,
wb=s*effectA, den=wa+wb; A=(den+50)//100 and
C=(originalC*wa+effectC*wb+den//2)//den. Rounded-zero alpha becomes zero RGBA.
Unless a formula says otherwise, clamp to [0,255], then round positive ties up.

Integer brightness Y=(2126R+7152G+722B+5000)//10000. Sepia applies integer
matrix [[393,769,189],[349,686,168],[272,534,131]] with (sum+500)//1000, clamped.
Duotone C=(shadowC*(255-Y)+highlightC*Y+127)//255. Colorize C=(Y*tintC+127)//255.
Gamma hundredths g=20..300: round(255*(C/255)**(100/g)); g=100 is exact identity.
Hue shift degrees=-180..180 uses HSL: max/min, L=(max+min)/2,
S=delta/(1-abs(2L-1)); red wins maximum ties, followed by green then blue.
Add degrees modulo 360, reconstruct chroma by hue sector, and round 255*C.
Zero shift is exact identity. This independent oracle uses Python colorsys
HLS conversion; production uses explicit HSL sector reconstruction.

Vignette size=10..100: dx=(2*x+1-W)/W, dy=(2*y+1-H)/H,
rho=hypot(dx,dy)/sqrt(2), inner=size/100;
t=clamp((rho-inner)/(1-inner),0,1), factor=1-t*t, output round(C*factor).
Size100 is identity. Film grain amount=1..100 and u32 seed:
h=seed XOR wrapping_u32(x*0x9E3779B9) XOR wrapping_u32(y*0x85EBCA6B);
h XOR= h>>16; h*=0x7FEB352D wrapping; h XOR= h>>15;
h*=0x846CA68B wrapping; h XOR= h>>16. noise=h%201-100;
delta=truncate_toward_zero(noise*amount/100); add delta to RGB and clamp.

Pencil sketch line_strength=1..10: get the full Sobel edge byte E, then output
gray=255-min(255,round(E*line_strength/5)). Sobel clamps neighborhood coordinates;
effective neighbor C=(neighborC*neighborA+centerC*(255-neighborA))/255;
unrounded luma=(2126R+7152G+722B)/10000. Gx=[[-1,0,1],[-2,0,2],[-1,0,1]],
Gy=[[-1,-2,-1],[0,0,0],[1,2,1]], E=round(clamp(hypot(Gx,Gy)/4,0,255)).

Halftone dot_size=4..40: top-left-anchored blocks use actual partial-edge size.
averageY=(sum(Y*A)+sumA//2)//sumA; all-transparent block averageY=255.
q=(255-averageY)/255. Pixel-center distance to block-center squared
<=q*(actualW**2+actualH**2)/4 is black, otherwise white; q=0 is all white.
Evaluate this comparison with exact rational arithmetic so a dot-boundary
pixel remains inside even when its equivalent floating expression rounds down.
Source alpha and transparent-pixel hidden RGB remain as above.

Expected pixels originate only from these declared rules and synthetic inputs,
not Rust output, exported files, or reference-site output. Raw vectors are exact
except hue may differ by one RGB byte due to algebraic floating-point ordering.
Alpha is always exact. PNG round trips allow one additional RGB byte only.
This does not establish linear-light, perceptual, photographic, or reference
pixel parity. --check regenerates in memory; no dependencies, network or builds.
"""
from __future__ import annotations

import argparse
import colorsys
import hashlib
import json
import math
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUTPUT = ROOT / "docs/testing/image-tonal-fixtures.json"

SOURCES = {
    "asymmetric": {
        "width": 5, "height": 3,
        "pixels": [[250, 10, 20, 255], [20, 240, 30, 128], [30, 40, 230, 0],
                   [17, 83, 201, 77], [255, 255, 255, 1],
                   [200, 180, 10, 255], [10, 190, 180, 80], [170, 10, 190, 255],
                   [0, 0, 0, 254], [255, 127, 1, 33],
                   [11, 63, 214, 199], [44, 222, 89, 150], [1, 2, 3, 255],
                   [81, 123, 245, 0], [249, 14, 176, 230]],
    },
    "endpoints": {
        "width": 4, "height": 2,
        "pixels": [[0, 0, 0, 255], [255, 255, 255, 255], [127, 127, 127, 128],
                   [128, 128, 128, 255], [1, 254, 128, 255], [254, 1, 127, 1],
                   [255, 0, 128, 0], [13, 245, 56, 0]],
    },
    "hue-sectors": {
        "width": 4, "height": 3,
        "pixels": [[255, 0, 0, 255], [255, 255, 0, 255], [0, 255, 0, 128],
                   [0, 255, 255, 255], [0, 0, 255, 255], [255, 0, 255, 255],
                   [123, 123, 123, 255], [255, 255, 255, 255], [0, 0, 0, 255],
                   [254, 1, 128, 77], [128, 254, 1, 1], [1, 128, 254, 0]],
    },
    "vignette-grid": {
        "width": 5, "height": 5,
        "pixels": [[200, 120, 40, (255, 128, 0, 1, 77)[i % 5]] for i in range(25)],
    },
    "single-row": {
        "width": 7, "height": 1,
        "pixels": [[200, 120, 40, a] for a in (255, 128, 0, 255, 1, 77, 255)],
    },
    "single-column": {
        "width": 1, "height": 7,
        "pixels": [[200, 120, 40, a] for a in (255, 128, 0, 255, 1, 77, 255)],
    },
    "sketch-edge": {
        "width": 3, "height": 3,
        "pixels": [[0, 0, 0, 255], [10, 10, 10, 255], [255, 255, 255, 255],
                   [255, 0, 0, 0], [77, 129, 201, 128], [255, 255, 255, 255],
                   [0, 0, 0, 255], [10, 10, 10, 255], [255, 255, 255, 255]],
    },
    "halftone-partial": {
        "width": 7, "height": 5,
        "pixels": [[(i * 31 + 7) % 256, (i * 73 + 19) % 256,
                    (i * 11 + 101) % 256, (255, 128, 17, 0)[i % 4]]
                   for i in range(35)],
    },
    "transparent": {
        "width": 3, "height": 2,
        "pixels": [[255, 0, 0, 0], [0, 255, 0, 0], [0, 0, 255, 0],
                   [44, 123, 201, 0], [255, 255, 255, 0], [0, 0, 0, 0]],
    },
    "one-white": {"width": 1, "height": 1, "pixels": [[255, 255, 255, 128]]},
    "one-black": {"width": 1, "height": 1, "pixels": [[0, 0, 0, 255]]},
    "halftone-exact-boundary": {
        "width": 8, "height": 15,
        "pixels": [[60, 60, 60, 255] for _ in range(120)],
    },
}

DEFAULTS = {
    "sepia-image": {},
    "duotone-image": {"shadows": [20, 35, 70], "highlights": [245, 210, 145]},
    "colorize-image": {"color": [120, 200, 245]},
    "gamma-correction": {"hundredths": 180},
    "hue-shift-image": {"degrees": 90},
    "vignette-image": {"size": 60},
    "film-grain-image": {"amount": 25, "seed": 1},
    "pencil-sketch-image": {"line_strength": 5},
    "halftone-image": {"dot_size": 4},
}


def byte(value):
    return int(math.floor(min(255, max(0, value)) + 0.5))


def y_byte(pixel):
    return (2126 * pixel[0] + 7152 * pixel[1] + 722 * pixel[2] + 5000) // 10000


def sobel(source, x, y, center):
    # Flatten the neighborhood into complex gradients instead of production's
    # separate horizontal/vertical accumulator representation.
    gx = (-1, 0, 1, -2, 0, 2, -1, 0, 1)
    gy = (-1, -2, -1, 0, 0, 0, 1, 2, 1)
    gradient = 0j
    for n, (dy, dx) in enumerate((dy, dx) for dy in (-1, 0, 1) for dx in (-1, 0, 1)):
        sx = min(source["width"] - 1, max(0, x + dx))
        sy = min(source["height"] - 1, max(0, y + dy))
        p = source["pixels"][sy * source["width"] + sx]
        color = [(p[c] * p[3] + center[c] * (255 - p[3])) / 255 for c in range(3)]
        brightness = sum(c * w for c, w in zip(color, (2126, 7152, 722))) / 10000
        gradient += brightness * complex(gx[n], gy[n])
    return byte(abs(gradient) / 4)


def grain_delta(x, y, amount, seed):
    h = seed ^ ((x * 0x9E3779B9) & 0xffffffff) ^ ((y * 0x85EBCA6B) & 0xffffffff)
    h ^= h >> 16
    h = (h * 0x7FEB352D) & 0xffffffff
    h ^= h >> 15
    h = (h * 0x846CA68B) & 0xffffffff
    h ^= h >> 16
    noise = (h % 201 - 100) * amount
    return (abs(noise) // 100) * (-1 if noise < 0 else 1)


def halftone(source, size):
    width, height = source["width"], source["height"]
    output = []
    for y in range(height):
        for x in range(width):
            left, top = x // size * size, y // size * size
            w, h = min(size, width - left), min(size, height - top)
            # Recompute a block for each output pixel to keep this small-image
            # oracle independent of production block traversal/caching.
            pixels = [source["pixels"][sy * width + sx]
                      for sy in range(top, top + h) for sx in range(left, left + w)]
            alpha = sum(p[3] for p in pixels)
            average = (sum(y_byte(p) * p[3] for p in pixels) + alpha // 2) // alpha if alpha else 255
            q = Fraction(255 - average, 255)
            dx = Fraction(2 * (x - left) + 1 - w, 2)
            dy = Fraction(2 * (y - top) + 1 - h, 2)
            d2 = dx * dx + dy * dy
            gray = 0 if q > 0 and d2 <= q * Fraction(w * w + h * h, 4) else 255
            original = source["pixels"][y * width + x]
            output.append([gray, gray, gray, original[3]] if original[3] else original[:])
    return output


def effect(source, operation, params):
    if operation == "halftone-image":
        return halftone(source, params["dot_size"])
    result = []
    for index, p in enumerate(source["pixels"]):
        x, y = index % source["width"], index // source["width"]
        if p[3] == 0:
            result.append(p[:])
            continue
        rgb = p[:3]
        if operation == "sepia-image":
            rgb = [min(255, (sum(c * w for c, w in zip(rgb, row)) + 500) // 1000)
                   for row in ((393, 769, 189), (349, 686, 168), (272, 534, 131))]
        elif operation == "duotone-image":
            value = y_byte(p)
            rgb = [(a * (255 - value) + b * value + 127) // 255
                   for a, b in zip(params["shadows"], params["highlights"])]
        elif operation == "colorize-image":
            rgb = [(y_byte(p) * c + 127) // 255 for c in params["color"]]
        elif operation == "gamma-correction":
            if params["hundredths"] != 100:
                rgb = [byte(255 * (c / 255) ** (100 / params["hundredths"])) for c in rgb]
        elif operation == "hue-shift-image":
            if params["degrees"]:
                h, l, s = colorsys.rgb_to_hls(*(c / 255 for c in rgb))
                rgb = [byte(c * 255) for c in colorsys.hls_to_rgb((h + params["degrees"] / 360) % 1, l, s)]
        elif operation == "vignette-image":
            if params["size"] != 100:
                dx = (2 * x + 1 - source["width"]) / source["width"]
                dy = (2 * y + 1 - source["height"]) / source["height"]
                inner = params["size"] / 100
                t = min(1, max(0, (math.hypot(dx, dy) / math.sqrt(2) - inner) / (1 - inner)))
                rgb = [byte(c * (1 - t * t)) for c in rgb]
        elif operation == "film-grain-image":
            delta = grain_delta(x, y, params["amount"], params["seed"])
            rgb = [byte(c + delta) for c in rgb]
        elif operation == "pencil-sketch-image":
            rgb = [255 - byte(sobel(source, x, y, p) * params["line_strength"] / 5)] * 3
        else:
            raise ValueError(operation)
        result.append(rgb + [p[3]])
    return result


def mix(original, changed, strength):
    if strength == 0:
        return [p[:] for p in original]
    if strength == 100:
        return changed
    result = []
    for a, b in zip(original, changed):
        wa, wb = (100 - strength) * a[3], strength * b[3]
        denominator = wa + wb
        alpha = (denominator + 50) // 100
        result.append([(a[c] * wa + b[c] * wb + denominator // 2) // denominator
                       for c in range(3)] + [alpha] if alpha else [0, 0, 0, 0])
    return result


def case(name, operation, source="asymmetric", strength=100, **overrides):
    params = DEFAULTS[operation] | overrides
    src = SOURCES[source]
    return {"case": name, "operation": operation, "source": source, "strength": strength,
            "parameters": params,
            "tolerance": int(operation == "hue-shift-image" and params["degrees"] != 0 and strength != 0),
            "expected": mix(src["pixels"], effect(src, operation, params), strength)}


def payload():
    cases = [case(f"{op}-asymmetric-strength-{s}", op, strength=s)
             for op in DEFAULTS for s in (0, 37, 100)]
    cases += [case(f"gamma-boundary-{g}", "gamma-correction", "endpoints", hundredths=g)
              for g in (20, 100, 300)]
    cases += [case(f"hue-sector-shift-{d}", "hue-shift-image", "hue-sectors", degrees=d)
              for d in (-180, 0, 30, 60, 120, 180)]
    cases += [
        case("vignette-small-center-corners", "vignette-image", "vignette-grid", size=10),
        case("vignette-neutral", "vignette-image", "vignette-grid", size=100),
        case("vignette-single-row", "vignette-image", "single-row", size=10),
        case("vignette-single-column", "vignette-image", "single-column", size=10),
        case("grain-minimum-zero-seed", "film-grain-image", "endpoints", amount=1, seed=0),
        case("grain-maximum-seed", "film-grain-image", "endpoints", amount=100, seed=0xffffffff),
        case("grain-other-seed", "film-grain-image", "endpoints", amount=100, seed=0xfffffffe),
        case("sketch-minimum-lines", "pencil-sketch-image", "sketch-edge", line_strength=1),
        case("sketch-maximum-lines", "pencil-sketch-image", "sketch-edge", line_strength=10),
        case("halftone-partial-right-bottom", "halftone-image", "halftone-partial", dot_size=4),
        case("halftone-maximum-larger-than-image", "halftone-image", "endpoints", dot_size=40),
        case("halftone-all-transparent", "halftone-image", "transparent", dot_size=4),
        case("halftone-white-center-no-dot", "halftone-image", "one-white", dot_size=4),
        case("halftone-black-center-dot", "halftone-image", "one-black", dot_size=4),
        case("vignette-single-pixel-center", "vignette-image", "one-white", size=10),
        case("duotone-reversed-endpoints", "duotone-image", "endpoints", shadows=[255, 255, 255], highlights=[0, 0, 0]),
        case("colorize-black", "colorize-image", "endpoints", color=[0, 0, 0]),
        case("halftone-exact-rational-boundary", "halftone-image", "halftone-exact-boundary", dot_size=15),
    ]
    assert len(cases) == 54
    assert len({c["case"] for c in cases}) == len(cases)
    for c in cases:
        src = SOURCES[c["source"]]
        assert len(c["expected"]) == src["width"] * src["height"]
        assert all(p[3] == q[3] for p, q in zip(src["pixels"], c["expected"]))
        assert all(len(p) == 4 and all(0 <= v <= 255 for v in p) for p in c["expected"])
    return {"schemaVersion": 1,
            "provenance": "Contributor-original synthetic sources and independent Python arithmetic; no Rust-generated or reference-site expected pixels.",
            "contract": __doc__.strip(), "sources": SOURCES, "cases": cases}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    encoded = (json.dumps(payload(), indent=2, ensure_ascii=False) + "\n").encode()
    if args.check:
        if not OUTPUT.is_file() or OUTPUT.read_bytes() != encoded:
            raise SystemExit("Independent tonal fixtures differ; regenerate and review the contract.")
    else:
        OUTPUT.write_bytes(encoded)
    print(json.dumps({"status": "checked" if args.check else "written", "cases": 54,
                      "bytes": len(encoded), "sha256": hashlib.sha256(encoded).hexdigest()}))


if __name__ == "__main__":
    main()
