"""One-time owned native viewport setup; import performs no GUI or OS calls.

Call initialize_owned_viewport after the harness constructor, then
setup_initial_window after its first API route selection and before native input.
No subsequent activation, reposition or focus recovery is permitted.
"""
from __future__ import annotations
import ctypes as ct
import math
from pathlib import Path
import subprocess
from utilities_native import ROOT, HELPERS, digest, executable


def validate_setup_bounds(bounds, displays):
    """Pure geometry gate: a whole owned window must fit one actual display."""
    if len(bounds) != 4 or not all(math.isfinite(v) for v in bounds):
        raise AssertionError("Invalid initial owned window geometry")
    x, y, width, height = bounds
    if abs(x - 80) > 8 or abs(y - 80) > 8 or abs(width - 1100) > 8 or abs(height - 760) > 35:
        raise AssertionError("Requested initial owned viewport was not applied")
    if not any(len(d) == 4 and all(math.isfinite(v) for v in d)
               and d[2] > 0 and d[3] > 0 and d[0] <= x and d[1] <= y
               and x + width <= d[0] + d[2] and y + height <= d[1] + d[3]
               for d in displays):
        raise AssertionError("Initial owned viewport is not wholly inside an active display")


class OwnedViewportMixin:
    def initialize_owned_viewport(self):
        self.window_helper = executable(HELPERS / "mobile-window")
        self.window_setup_attempted = False
        self.report.update(windowHelperSha256=digest(self.window_helper),
                           windowHelperSourceSha256=digest(ROOT / "tests/native_window.swift"),
                           viewportGuardSha256=digest(Path(__file__).resolve()))

    def setup_initial_window(self):
        if self.window_setup_attempted:
            return
        if self.panel or self.report.get("events") or getattr(self.native, "activated", False):
            raise AssertionError("Window setup is permitted only before the first native action")
        self.window_setup_attempted = True
        self.owned()
        self.call("app.window.show")
        self.ax.ax.AXValueGetValue.argtypes = [ct.c_void_p, ct.c_int, ct.c_void_p]
        self.ax.ax.AXValueGetValue.restype = ct.c_bool
        self.ax.ax.AXValueGetType.argtypes = [ct.c_void_p]
        self.ax.ax.AXValueGetType.restype = ct.c_int

        def owned_window():
            self.ax.clear()
            windows = self.ax.children(self.ax.app, "AXWindows")
            if len(windows) != 1 or self.ax.text(windows[0], "AXTitle") != self.native.window_title:
                raise AssertionError("Initial resize requires one exact owned main window")
            window = windows[0]
            pid = ct.c_int()
            if self.ax.ax.AXUIElementGetPid(window, ct.byref(pid)) or pid.value != self.process.pid:
                raise AssertionError("Initial main-window ownership changed")
            if self.ax.children(window, "AXSheets"):
                raise AssertionError("Initial resize above a native panel is forbidden")
            return window

        owned_window()
        # This existing helper contains the one allowed initial activation. Mark
        # it consumed before invocation; all later OwnedNative raises are no-ops.
        self.native.activated = True
        if digest(self.window_helper) != self.report["windowHelperSha256"]:
            raise AssertionError("Initial resize helper changed after its recorded hash")
        result = subprocess.run([str(self.window_helper), str(self.process.pid), "1100", "760"],
                                capture_output=True, text=True, timeout=12)
        if result.returncode or result.stdout.strip() != "Position: 0, size: 0":
            raise AssertionError("Initial owned-window resize failed")
        self.owned()
        window = owned_window()
        focused = self.ax.attribute(self.ax.system, "AXFocusedApplication")
        pid = ct.c_int()
        if not focused or self.ax.ax.AXUIElementGetPid(focused, ct.byref(pid)) or pid.value != self.process.pid:
            raise AssertionError("Focus changed during initial window setup")
        geometry = []
        for name, kind in (("AXPosition", 1), ("AXSize", 2)):
            value = self.ax.attribute(window, name)
            pair = (ct.c_double * 2)()
            if not value or self.ax.ax.AXValueGetType(value) != kind or not self.ax.ax.AXValueGetValue(value, kind, ct.byref(pair)):
                raise AssertionError("Initial owned-window geometry unavailable")
            geometry.extend(pair)

        class Point(ct.Structure):
            _fields_ = [("x", ct.c_double), ("y", ct.c_double)]
        class Size(ct.Structure):
            _fields_ = [("width", ct.c_double), ("height", ct.c_double)]
        class Rect(ct.Structure):
            _fields_ = [("origin", Point), ("size", Size)]
        cg = ct.CDLL("/System/Library/Frameworks/CoreGraphics.framework/CoreGraphics")
        cg.CGGetActiveDisplayList.argtypes = [ct.c_uint32, ct.POINTER(ct.c_uint32), ct.POINTER(ct.c_uint32)]
        cg.CGGetActiveDisplayList.restype = ct.c_int
        cg.CGDisplayBounds.argtypes, cg.CGDisplayBounds.restype = [ct.c_uint32], Rect
        ids, count = (ct.c_uint32 * 32)(), ct.c_uint32()
        if cg.CGGetActiveDisplayList(32, ids, ct.byref(count)) or not 0 < count.value < 32:
            raise AssertionError("Cannot bound active display geometry")
        displays = []
        for identifier in ids[:count.value]:
            rect = cg.CGDisplayBounds(identifier)
            displays.append([rect.origin.x, rect.origin.y, rect.size.width, rect.size.height])
        validate_setup_bounds(geometry, displays)
        self.report["initialWindowSetup"] = {
            "status": "verified", "bounds": geometry, "activeDisplayBounds": displays,
            "foregroundPid": pid.value, "activationPolicy": "Once before all native events; no focus recovery",
        }
