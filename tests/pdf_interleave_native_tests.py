#!/usr/bin/env python3
"""Pure harness regression checks: no macOS AX, app, input, captures or PDFKit."""
from copy import deepcopy
from pathlib import Path
import tempfile
import unittest

from pdf_interleave_native import (
    SCENARIOS, exact_control_boxes, fixture, verify_blocked_state, verify_extracted_pages,
)


class InterleaveNativeTests(unittest.TestCase):
    def test_fixture_is_bounded_cross_referenced_and_never_replaces_source(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "synthetic.pdf"
            fixture(path, ["A - front 1", "C - front 2"])
            original = path.read_bytes()
            self.assertLess(len(original), 4096)
            self.assertIn(b"/Count 2", original)
            xref = int(original.split(b"startxref\n")[1].splitlines()[0])
            self.assertTrue(original[xref:].startswith(b"xref\n"))
            offsets = original[xref:].splitlines()[3:10]
            for index, line in enumerate(offsets, 1):
                self.assertTrue(original[int(line[:10]):].startswith(f"{index} 0 obj".encode()))
            with self.assertRaises(FileExistsError):
                fixture(path, ["replacement"])
            self.assertEqual(path.read_bytes(), original)

    def test_oracles_cover_both_remainder_roles_and_reversed_physical_positions(self):
        self.assertEqual(set(SCENARIOS), {"forward", "reverse", "unequal-reject", "append-front", "append-back"})
        for name, case in SCENARIOS.items():
            with self.subTest(name=name):
                expected = case["expected"]
                if expected is None:
                    self.assertNotEqual(len(case["fronts"]), len(case["backs"]))
                    self.assertFalse(case["append"])
                else:
                    self.assertEqual(sorted(expected), sorted(case["fronts"] + case["backs"]))
                    self.assertEqual(len(set(expected)), len(expected))
        self.assertEqual(SCENARIOS["reverse"]["expected"][1], SCENARIOS["reverse"]["backs"][2])
        self.assertEqual(SCENARIOS["append-front"]["expected"][-1], "E - unmatched front")
        self.assertEqual(SCENARIOS["append-back"]["expected"][-1], "E - unmatched back")
        self.assertEqual(SCENARIOS["append-back"]["backs"][0], "E - unmatched back")

    def test_pdfkit_oracle_rejects_wrong_order_duplicates_and_schema(self):
        expected = ["front one", "back one", "front two"]
        valid = {"pageCount": 3, "pages": ["front one\n", "back one", "\nfront two\n"]}
        self.assertEqual(verify_extracted_pages(valid, expected), expected)
        for bad in [
            {"pageCount": 3, "pages": ["back one", "front one", "front two"]},
            {"pageCount": 3, "pages": ["front one", "front one", "front two"]},
            {"pageCount": 3, "pages": expected[:2]},
            {"pageCount": 2, "pages": expected},
            {"pageCount": 3, "pages": ["front one", None, "front two"]},
            {"pageCount": 3, "pages": ["front one", "x" * 4097, "front two"]},
        ]:
            with self.assertRaises(AssertionError):
                verify_extracted_pages(bad, expected)

    def test_negative_check_requires_blocker_idle_no_documents_and_safe_policy(self):
        snapshot = {"documents": [], "active": None, "combine": {
            "files": ["fronts.pdf", "backs.pdf"], "running": False,
            "append_remainder": False, "order_preview": None,
            "error": "Fronts have 3 pages and backs have 2; choose matching ranges or enable Append remaining pages"}}
        verify_blocked_state(snapshot, snapshot["combine"]["files"])
        for key, value in [("running", True), ("append_remainder", True),
                           ("order_preview", "Front 1"), ("error", "another error"),
                           ("files", ["other.pdf"])]:
            changed = deepcopy(snapshot)
            changed["combine"][key] = value
            with self.subTest(key=key), self.assertRaises(AssertionError):
                verify_blocked_state(changed, snapshot["combine"]["files"])
        for key, value in [("documents", [{"doc": 1}]), ("active", {"doc": 1})]:
            changed = deepcopy(snapshot)
            changed[key] = value
            with self.subTest(key=key), self.assertRaises(AssertionError):
                verify_blocked_state(changed, snapshot["combine"]["files"])

    def test_exact_controls_do_not_silently_pick_partial_or_duplicate_labels(self):
        rows = [{"text": "Interleave"}, {"text": "Interleave front/back scans"}, {"text": "Interleaved.pdf"}]
        self.assertEqual(exact_control_boxes(rows, "Interleave"), rows[:1])
        self.assertEqual(len(exact_control_boxes(rows + rows[:1], "Interleave")), 2)
        self.assertEqual(exact_control_boxes([{"text": "Reverse back pages"}], "Reverse back pages"),
                         [{"text": "Reverse back pages"}])


if __name__ == "__main__":
    unittest.main()
