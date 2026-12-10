#!/usr/bin/env python3
"""Synthetic AX geometry regressions; no macOS libraries, app or native input.

Run: PYTHONDONTWRITEBYTECODE=1 python3 tests/native_control_geometry_tests.py -v
"""
import ctypes
from types import SimpleNamespace
import unittest
from unittest.mock import patch

import native_control_geometry as probe

PID = 123
TITLE = "Polymath — Reader"
LABEL = "End Show"
RECT = {"x": 20.0, "y": 30.0, "width": 80.0, "height": 40.0}


class Array:
    def __init__(self, values):
        self.values = tuple(values)


class FakeAccessibility(probe.GeometryAccessibility):
    """Keep production owned(), replacing only external AX/CF calls and data."""
    def __init__(self):
        self.pid, self.app, self.read_failures = PID, 0, 0
        self.closed = False
        self.window_reads = 0
        self.array_element_reads = 0
        self.attributes = {(0, "AXWindows"): Array([1]), (1, "AXChildren"): Array([2])}
        self.names = {(1, "AXTitle"): TITLE, (1, "AXRole"): "AXWindow",
                      (2, "AXTitle"): LABEL, (2, "AXRole"): "AXButton"}
        self.rects = {1: RECT, 2: RECT}
        self.enabled = True
        self.owner_errors, self.owners = {}, {}
        self.ax = SimpleNamespace(AXUIElementGetPid=self.get_pid)
        self.cf = SimpleNamespace(CFGetTypeID=lambda value: 1 if isinstance(value, Array) else 0,
                                  CFArrayGetTypeID=lambda: 1,
                                  CFArrayGetCount=lambda value: len(value.values),
                                  CFArrayGetValueAtIndex=self.array_item)

    def get_pid(self, element, owner):
        ctypes.cast(owner, ctypes.POINTER(ctypes.c_int)).contents.value = self.owners.get(element, PID)
        return self.owner_errors.get(element, 0)

    def array_item(self, array, index):
        self.array_element_reads += 1
        return array.values[index]

    def attribute(self, element, name):
        self.window_reads += (element, name) == (0, "AXWindows")
        return self.attributes.get((element, name))

    def text(self, element, name):
        return self.names.get((element, name), "")

    def rect(self, element):
        return self.rects.get(element)

    def flag(self, element, name):
        return self.enabled

    def close(self):
        self.closed = True

    def extra_button(self):
        self.attributes[(1, "AXChildren")] = Array([2, 3])
        self.names.update({(3, "AXTitle"): LABEL, (3, "AXRole"): "AXButton"})
        self.rects[3] = RECT


class GeometryTests(unittest.TestCase):
    def inspect(self, fake=None, **limits):
        fake = fake or FakeAccessibility()
        with patch.object(probe, "GeometryAccessibility", return_value=fake), \
                patch.object(probe.ct, "CDLL", side_effect=AssertionError("OS AX access forbidden")):
            result = probe.inspect_button(PID, TITLE, LABEL, **limits)
        self.assertTrue(fake.closed, "all retained mock references must be released")
        return result

    def test_unique_exact_button_uses_screen_point_center(self):
        fake = FakeAccessibility()
        result = self.inspect(fake)
        self.assertEqual(result["status"], "matched")
        self.assertEqual(result["matches"][0]["point"], {"x": 60.0, "y": 50.0})
        self.assertEqual(fake.window_reads, 1, "enumerate the same retained window array once")

    def test_nonexact_button_label_does_not_match(self):
        fake = FakeAccessibility()
        fake.names[(2, "AXTitle")] = "End Show instructions"
        self.assertEqual(self.inspect(fake)["status"], "no_match")

    def test_duplicate_buttons_are_ambiguous(self):
        fake = FakeAccessibility()
        fake.extra_button()
        self.assertEqual(self.inspect(fake)["status"], "ambiguous")

    def test_duplicate_window_titles_are_ambiguous(self):
        fake = FakeAccessibility()
        fake.attributes[(0, "AXWindows")] = Array([1, 4])
        fake.names[(4, "AXTitle")] = TITLE
        self.assertEqual(self.inspect(fake)["status"], "ambiguous_window")

    def test_pid_read_failure_cannot_hide_another_matching_button(self):
        fake = FakeAccessibility()
        fake.extra_button()
        fake.owner_errors[3] = -25204  # kAXErrorCannotComplete
        result = self.inspect(fake)
        self.assertEqual(len(result["matches"]), 1)
        self.assertEqual(result["readFailures"], 1)
        self.assertEqual(result["status"], "limited", "one observed match is not proof of uniqueness")

    def test_over_256_windows_refuses_before_truncated_enumeration(self):
        fake = FakeAccessibility()
        fake.attributes[(0, "AXWindows")] = Array([1] + list(range(4, 260)))
        fake.names[(259, "AXTitle")] = TITLE  # A duplicate beyond the former cutoff.
        result = self.inspect(fake)
        self.assertEqual(result["status"], "limited")
        self.assertEqual(result["matches"], [])
        self.assertEqual(fake.array_element_reads, 0)
        self.assertEqual(fake.window_reads, 1)

    def test_exactly_256_windows_are_not_silently_truncated(self):
        fake = FakeAccessibility()
        fake.attributes[(0, "AXWindows")] = Array([1] + list(range(4, 259)))
        self.assertEqual(self.inspect(fake)["status"], "matched")
        self.assertEqual(fake.window_reads, 1)

    def test_foreign_pid_is_not_a_matching_button(self):
        fake = FakeAccessibility()
        fake.extra_button()
        fake.owners[3] = PID + 1
        result = self.inspect(fake)
        self.assertEqual(result["status"], "matched")
        self.assertEqual(result["readFailures"], 0)

    def test_disabled_button_is_diagnostic_not_enabled(self):
        fake = FakeAccessibility()
        fake.enabled = False
        result = self.inspect(fake)
        self.assertEqual(result["status"], "matched")
        self.assertIs(result["matches"][0]["enabled"], False)

    def test_missing_geometry_never_returns_a_click_point(self):
        fake = FakeAccessibility()
        fake.rects.pop(2)
        result = self.inspect(fake)
        self.assertEqual(result["status"], "missing_geometry")
        self.assertIsNone(result["matches"][0]["point"])

    def test_partial_node_walk_cannot_claim_unique_match(self):
        fake = FakeAccessibility()
        fake.extra_button()
        self.assertEqual(self.inspect(fake, max_nodes=2)["status"], "limited")

    def test_invalid_arguments_refuse_before_constructing_accessibility(self):
        with patch.object(probe, "GeometryAccessibility", side_effect=AssertionError("Must validate first")):
            for args in [(0, TITLE, LABEL), (PID, "Other app", LABEL), (PID, TITLE, "")]:
                with self.assertRaises(ValueError):
                    probe.inspect_button(*args)


if __name__ == "__main__":
    unittest.main()
