"""Pure validation for End Show input; no OS access or event posting.

The authenticated app reports egui viewport rectangles in global egui points
and its real button in viewport-local egui points. Convert both with
pixels_per_point/native_pixels_per_point to native screen points. Captured PNG
pixels are deliberately unused: fullscreen captures can contain padding.
"""
from __future__ import annotations

import math


def require(ok, message):
    if not ok:
        raise ValueError(message)


def number(value):
    require(type(value) in (int, float) and math.isfinite(value), "Geometry must be finite numeric values")
    require(abs(value) <= 131072, "Geometry exceeds screen-coordinate bounds")
    return float(value)


def rect(value):
    require(isinstance(value, dict), "Required rectangle unavailable")
    try:
        result = tuple(number(value[edge][axis]) for edge, axis in
                       (("min", "x"), ("min", "y"), ("max", "x"), ("max", "y")))
    except (KeyError, TypeError) as error:
        raise ValueError("Invalid rectangle schema") from error
    require(result[2] > result[0] and result[3] > result[1], "Rectangle must have positive dimensions")
    return result


def contains(outer, inner, tolerance=0.0):
    return (outer[0] - tolerance <= inner[0] <= inner[2] <= outer[2] + tolerance
            and outer[1] - tolerance <= inner[1] <= inner[3] <= outer[3] + tolerance)


def snapshot(state):
    require(isinstance(state, dict) and state.get("presenting") is True
            and state.get("preview") is True and state.get("error") is None,
            "Current HTML state is not an error-free presentation")
    require(isinstance(state.get("path"), str) and state["path"], "Presentation path unavailable")
    require(type(state.get("fullscreen")) is bool, "Fullscreen state unavailable")
    geometry = state.get("geometry")
    require(isinstance(geometry, dict), "Current app geometry unavailable")
    require(geometry.get("minimized") is False, "Owned viewport is minimized or state unavailable")
    # Occlusion is diagnostic only: WKWebView/fullscreen can report occluded
    # while the owned CG window is on screen. The input helper checks hit PID.
    ppp, native = number(geometry.get("pixels_per_point")), number(geometry.get("native_pixels_per_point"))
    require(.25 <= ppp <= 8 and .25 <= native <= 8, "Invalid display density")
    scale = ppp / native
    require(.25 <= scale <= 4, "Unexpected UI zoom ratio")
    ui_pass = geometry.get("ui_pass")
    require(type(ui_pass) is int and 0 < ui_pass < 2**63, "Invalid UI pass")
    return {"path": state["path"], "fullscreen": state["fullscreen"],
            "slide": state.get("slide"), "ui_pass": ui_pass, "scale": scale,
            "ppp": ppp, "native": native, "inner": rect(geometry.get("inner_rect")),
            "outer": rect(geometry.get("outer_rect")), "button": rect(geometry.get("end_show_rect"))}


def end_show_geometry(before, after, window, elapsed_seconds):
    """Validate fresh stable observations bracketing one owned-window capture.

    The caller supplies capture metadata obtained with its test PID and exact
    Reader title, then retains its existing foreground/PID pointer guards.
    """
    require(0 <= number(elapsed_seconds) <= 8, "Geometry capture is stale")
    first, last = snapshot(before), snapshot(after)
    require(last["ui_pass"] > first["ui_pass"], "No fresh UI pass across capture")
    require(last["ui_pass"] - first["ui_pass"] <= 10000, "UI pass jump is inconsistent")
    for key in ("path", "fullscreen", "slide", "scale", "ppp", "native", "inner", "outer", "button"):
        require(first[key] == last[key], "Presentation geometry changed across capture: " + key)
    require(isinstance(window, dict) and window.get("title") == "Polymath — Reader"
            and window.get("onScreen") is True and type(window.get("id")) is int
            and window["id"] > 0, "Capture is not the visible owned Reader window")
    try:
        b = window["bounds"]
        x, y, width, height = (number(b[key]) for key in ("X", "Y", "Width", "Height"))
    except (KeyError, TypeError) as error:
        raise ValueError("Owned capture bounds unavailable") from error
    require(600 <= width <= 32768 and 500 <= height <= 32768, "Owned window dimensions invalid")
    owned = (x, y, x + width, y + height)
    scale, inner, outer, button = (last[key] for key in ("scale", "inner", "outer", "button"))
    native_outer = tuple(value * scale for value in outer)
    require(all(abs(a - b) <= 1 for a, b in zip(native_outer, owned)),
            "Viewport outer geometry disagrees with owned capture bounds")
    require(contains(outer, inner, .5), "Viewport inner rectangle exceeds outer rectangle")
    local = (0, 0, inner[2] - inner[0], inner[3] - inner[1])
    require(contains(local, button), "End Show rectangle is outside current viewport")
    screen = ((inner[0] + button[0]) * scale, (inner[1] + button[1]) * scale,
              (inner[0] + button[2]) * scale, (inner[1] + button[3]) * scale)
    require(contains(owned, screen), "End Show rectangle is outside owned window")
    point = ((screen[0] + screen[2]) / 2, (screen[1] + screen[3]) / 2)
    require(contains(screen, (*point, *point)), "End Show center outside button")
    return {"point": {"x": point[0], "y": point[1]}, "screenRect": screen,
            "ownedBounds": owned, "scale": scale, "uiPassBefore": first["ui_pass"],
            "uiPassAfter": last["ui_pass"], "captureSeconds": elapsed_seconds,
            "coordinateSource": "current egui End Show rect; screenshot pixels unused"}
