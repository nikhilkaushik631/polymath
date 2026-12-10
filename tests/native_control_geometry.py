#!/usr/bin/env python3
"""Read-only macOS button geometry for one exact test-owned PID/window.

No activation, AX actions, event posting, screenshots, compilation or permission
requests. Coordinates are Accessibility screen points (top-left origin), not
screenshot pixels. Importing this module does not inspect an application.
"""
from __future__ import annotations

import argparse
from collections import deque
import ctypes as ct
import json
import math
import time

from utilities_files_native import Accessibility


class Pair(ct.Structure):
    _fields_ = [("a", ct.c_double), ("b", ct.c_double)]


class GeometryAccessibility(Accessibility):
    def __init__(self, pid: int):
        super().__init__(pid)
        for name, arguments, result in [
            ("AXValueGetTypeID", [], ct.c_ulong),
            ("AXValueGetType", [ct.c_void_p], ct.c_uint32),
            ("AXValueGetValue", [ct.c_void_p, ct.c_uint32, ct.c_void_p], ct.c_bool),
            ("AXUIElementSetMessagingTimeout", [ct.c_void_p, ct.c_float], ct.c_int),
        ]:
            function = getattr(self.ax, name)
            function.argtypes, function.restype = arguments, result
        # This changes this client's IPC timeout, never an app attribute or setting.
        self.ax.AXUIElementSetMessagingTimeout(self.app, 0.1)
        self.read_failures = 0

    def attribute_status(self, element, name):
        value, status = super().attribute_status(element, name)
        # Unsupported/missing optional attributes are normal. IPC failure is not
        # evidence that an undiscovered second button does not exist.
        if status not in (0, -25205, -25212):
            self.read_failures += 1
        return value, status

    def owned(self, element):
        owner = ct.c_int()
        status = self.ax.AXUIElementGetPid(element, ct.byref(owner))
        if status != 0:
            self.read_failures += 1
        return status == 0 and owner.value == self.pid

    def flag(self, element, name):
        value = self.attribute(element, name)
        if not value or self.cf.CFGetTypeID(value) != self.cf.CFBooleanGetTypeID():
            return None
        return bool(self.cf.CFBooleanGetValue(value))

    def pair(self, element, name, kind):
        value = self.attribute(element, name)
        if (not value or self.cf.CFGetTypeID(value) != self.ax.AXValueGetTypeID()
                or self.ax.AXValueGetType(value) != kind):
            return None
        pair = Pair()
        if not self.ax.AXValueGetValue(value, kind, ct.byref(pair)):
            return None
        return (pair.a, pair.b) if all(math.isfinite(number) for number in (pair.a, pair.b)) else None

    def rect(self, element):
        position = self.pair(element, "AXPosition", 1)  # kAXValueCGPointType
        size = self.pair(element, "AXSize", 2)  # kAXValueCGSizeType
        if position is None or size is None or not all(0 < dimension <= 32768 for dimension in size):
            return None
        return {"x": position[0], "y": position[1], "width": size[0], "height": size[1]}


def inspect_button(pid: int, title: str, label: str, *, max_nodes=6000, max_depth=24, timeout=4.0):
    """Return an exact unique match, or explicit no-match/ambiguity/limit evidence.

    A matched disabled button is returned with enabled=false for diagnostics; the
    caller must still use its normal foreground/hit-window guards before input.
    A bounded/partial walk never reports a unique match as authoritative.
    """
    if not 0 < pid <= 2_147_483_647 or not title.startswith("Polymath") or len(title) > 200:
        raise ValueError("Supply the test-owned PID and exact Polymath window title")
    if not label or len(label) > 200 or not 1 <= max_nodes <= 6000 or not 1 <= max_depth <= 32 or not 0.1 <= timeout <= 10:
        raise ValueError("Invalid label or bounded traversal limits")
    started = time.monotonic()
    ax = GeometryAccessibility(pid)
    result = {"status": "no_match", "pid": pid, "windowTitle": title, "label": label,
              "coordinateSpace": "AX screen points, top-left origin", "matches": [], "visited": 0}
    try:
        windows = []
        window_array = ax.attribute(ax.app, "AXWindows")
        if (not window_array or ax.cf.CFGetTypeID(window_array) != ax.cf.CFArrayGetTypeID()
                or ax.cf.CFArrayGetCount(window_array) > 256):
            result["status"] = "limited"
            return result
        for index in range(ax.cf.CFArrayGetCount(window_array)):
            window = ax.cf.CFArrayGetValueAtIndex(window_array, index)
            if time.monotonic() - started >= timeout:
                result["status"] = "limited"
                return result
            if ax.owned(window) and ax.text(window, "AXTitle") == title:
                windows.append(window)
        if len(windows) != 1:
            result.update(status="no_window" if not windows else "ambiguous_window", windowMatches=len(windows))
            return result
        window = windows[0]
        result["windowRect"] = ax.rect(window)
        queue, seen = deque([(window, 0)]), set()
        limited = False
        while queue:
            if len(seen) >= max_nodes or time.monotonic() - started >= timeout:
                limited = True
                break
            element, depth = queue.popleft()
            if not element or element in seen:
                continue
            seen.add(element)
            if not ax.owned(element):
                continue
            role = ax.text(element, "AXRole")
            if role == "AXButton":
                names = {key: ax.text(element, key) for key in ("AXTitle", "AXDescription")}
                if label in names.values():
                    rect = ax.rect(element)
                    point = ({"x": rect["x"] + rect["width"] / 2, "y": rect["y"] + rect["height"] / 2}
                             if rect else None)
                    result["matches"].append({"role": role, **names, "enabled": ax.flag(element, "AXEnabled"),
                                              "rect": rect, "point": point})
            # Parent AX arrays remain retained by Accessibility until close().
            for name in ("AXChildren", "AXSheets"):
                value = ax.attribute(element, name)
                if not value or ax.cf.CFGetTypeID(value) != ax.cf.CFArrayGetTypeID():
                    continue
                count = ax.cf.CFArrayGetCount(value)
                if depth >= max_depth and count:
                    limited = True
                    continue
                remaining = max_nodes - len(seen) - len(queue)
                take = max(0, min(count, remaining))
                if take != count:
                    limited = True
                queue.extend((ax.cf.CFArrayGetValueAtIndex(value, index), depth + 1) for index in range(take))
        result["visited"] = len(seen)
        matches = result["matches"]
        result["readFailures"] = ax.read_failures
        if limited or ax.read_failures or time.monotonic() - started >= timeout:
            result["status"] = "limited"
        elif len(matches) > 1:
            result["status"] = "ambiguous"
        elif len(matches) == 1:
            result["status"] = "matched" if matches[0]["rect"] else "missing_geometry"
        return result
    finally:
        result["elapsedSeconds"] = round(time.monotonic() - started, 3)
        ax.close()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("pid", type=int)
    parser.add_argument("title")
    parser.add_argument("label")
    parser.add_argument("--timeout", type=float, default=4.0)
    args = parser.parse_args()
    try:
        result = inspect_button(args.pid, args.title, args.label, timeout=args.timeout)
    except (ValueError, RuntimeError, OSError) as error:
        result = {"status": "refused", "reason": str(error)}
    print(json.dumps(result, ensure_ascii=False, allow_nan=False))
    return 0 if result["status"] == "matched" else 3


if __name__ == "__main__":
    raise SystemExit(main())
