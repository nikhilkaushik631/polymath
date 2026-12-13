#!/usr/bin/env python3
"""Scope harness regressions; no app launch, network or persistent artifacts."""
import contextlib
import copy
import io
import json
import time
import unittest
from unittest.mock import patch

import utilities_catalogue_smoke as smoke


class Connection:
    def __init__(self, reply):
        self.reply = json.dumps(reply).encode() + b"\n"

    def __enter__(self):
        return self

    def __exit__(self, *args):
        return False

    def settimeout(self, timeout):
        pass

    def sendall(self, payload):
        pass

    def recv(self, count):
        reply, self.reply = self.reply[:count], self.reply[count:]
        return reply


class DraftCandidate:
    def __init__(self, corrupt=False):
        self.operation_calls = 0
        self.deadline = time.monotonic() + 900
        self.corrupt = corrupt
        self.rejections = []
        self.state = {
            "selected": "json-formatter", "output": '{\n    "a": 1,\n    "b": 2\n}',
            "extension": "json", "error": None, "unsaved": True, "running": False,
            "tool_count": 67, "browse": {},
        }

    def run(self, *args):
        self.operation_calls += 1
        return copy.deepcopy(self.state)

    def rerun_draft(self, *args):
        result = self.run()
        if self.corrupt:
            result["output"] = '{"replacement": false}'
        return result

    def call(self, method, params=None, deadline=None, expected_error=None):
        if expected_error is not None:
            entries = smoke.load_consolidation()
            message = (smoke.consolidation_message(entries[params["id"]])
                       if params["id"] in entries else smoke.RETIRED_TOOL_MESSAGE)
            if expected_error != message:
                raise AssertionError("Unexpected rejection contract")
            self.rejections.append((method, params["id"]))
            return None
        if method == "app.utilities.inspect":
            return copy.deepcopy(self.state)
        if method == "app.utilities.reset":
            return {"running": False}
        raise AssertionError("Unexpected probe method")


class ScopeHarnessTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.all_cases, cls.receipts, cls.all_ids = smoke.load_catalogues()
        cls.cases, cls.ids, cls.retired, cls.scope = smoke.apply_manual_scope(cls.all_cases, cls.all_ids)

    def test_full_schema_and_exact_scoped_coverage(self):
        self.assertEqual((len(self.all_cases), len(self.all_ids)), (1308, 291))
        self.assertEqual((len(self.cases), len(self.ids), len(self.retired)), (273, 67, 220))
        surfaces = smoke.load_image_media_scope()["workspaces"]
        self.assertEqual((len(surfaces["image"]["enabled"]), len(surfaces["media"]["enabled"])), (27, 21))
        self.assertFalse(self.ids & self.retired)
        self.assertEqual(self.ids | self.retired | set(smoke.load_consolidation()), self.all_ids)

    def test_consolidated_cases_keep_original_assertions_and_exact_parameters(self):
        remapped = {r["originalId"]: r for r in self.cases if "originalId" in r}
        entries = smoke.load_consolidation()
        self.assertEqual(set(remapped), set(entries))
        expected = {
            "camel-case": {"case": "camelCase"},
            "csv-formatter": {"output_delimiter": "Comma"},
            "csv-to-tsv": {"delimiter": "Comma", "output_delimiter": "Tab"},
            "tsv-to-csv": {"delimiter": "Tab", "output_delimiter": "Comma"},
        }
        for tool_id, record in remapped.items():
            original = next(r for r in self.all_cases if r["case"]["id"] == tool_id)
            self.assertEqual(record["case"]["id"], entries[tool_id]["canonicalId"])
            self.assertEqual(record["parameters"], expected[tool_id])
            self.assertEqual(record["checks"], original["checks"])
            self.assertEqual(record["extension"], original["extension"])
            self.assertEqual(record["case"]["input"], original["case"]["input"])
        formatter = next(r for r in self.all_cases if r["case"]["id"] == "csv-formatter")
        for delimiter in ("Comma", "Tab", "Semicolon", "Pipe"):
            alternate = {**formatter, "parameters": {"delimiter": delimiter}}
            self.assertEqual(smoke.remap_consolidated_fixture(alternate, entries)["parameters"],
                             {"delimiter": delimiter, "output_delimiter": delimiter})
        self.assertNotIn("originalId", formatter)

    def test_changed_consolidation_hash_is_rejected(self):
        original_digest = smoke.digest
        with patch.object(smoke, "digest", side_effect=lambda path:
                          "different" if path == smoke.CONSOLIDATION_PATH else original_digest(path)):
            with self.assertRaisesRegex(smoke.CheckFailure, "Consolidation source SHA mismatch"):
                smoke.apply_manual_scope(self.all_cases, self.all_ids)

    def test_every_consolidated_route_preserves_draft(self):
        entries = smoke.load_consolidation()
        candidate = DraftCandidate()
        report = {"consolidationChecks": [], "resetCalls": 0}
        smoke.check_retired_routes(candidate, set(entries), self.cases, {}, report, 30, entries)
        self.assertEqual(set(candidate.rejections), {(method, tool_id) for tool_id in entries
                         for method in ("app.utilities.open", "app.utilities.run")})
        self.assertEqual(len(candidate.rejections), 8)
        self.assertEqual(report["scopeProbeRuns"], 9)
        self.assertTrue(all(check["status"] == "passed" for check in report["consolidationChecks"]))
        with self.assertRaises(smoke.CheckFailure):
            smoke.check_retired_routes(DraftCandidate(corrupt=True), set(entries), self.cases, {},
                                       {"consolidationChecks": [], "resetCalls": 0}, 30, entries)

    def test_changed_review_hash_is_rejected(self):
        with patch.object(smoke, "digest", return_value="different"):
            with self.assertRaisesRegex(smoke.CheckFailure, "SHA mismatch"):
                smoke.apply_manual_scope(self.all_cases, self.all_ids)

    def test_missing_enabled_fixture_is_rejected(self):
        without_kept = [case for case in self.all_cases if case["case"]["id"] != "json-formatter"]
        with self.assertRaisesRegex(smoke.CheckFailure, "Enabled fixture coverage mismatch"):
            smoke.apply_manual_scope(without_kept, self.all_ids)

    def test_every_retired_route_preserves_draft_and_replays_options(self):
        candidate = DraftCandidate()
        report = {"retirementChecks": [], "resetCalls": 0}
        with contextlib.redirect_stdout(io.StringIO()):
            smoke.check_retired_routes(candidate, self.retired, self.cases, {}, report, 30)
        self.assertEqual(len(candidate.rejections), 440)
        self.assertEqual(set(candidate.rejections), {(method, tool_id) for tool_id in self.retired
                         for method in ("app.utilities.open", "app.utilities.run")})
        self.assertEqual(report["scopeProbeRuns"], 441)
        self.assertEqual(report["resetCalls"], 1)
        self.assertTrue(all(check["status"] == "passed" for check in report["retirementChecks"]))

    def test_corrupted_retained_input_fails_replay(self):
        with self.assertRaises(smoke.CheckFailure):
            smoke.check_retired_routes(DraftCandidate(corrupt=True), self.retired, self.cases,
                                       {}, {"retirementChecks": [], "resetCalls": 0}, 30)

    def test_rejection_requires_exact_application_error(self):
        candidate = smoke.Candidate(None, None, time.monotonic() + 60)
        record = {"host": "127.0.0.1", "port": 1, "token": "synthetic"}
        with patch.object(candidate, "record", return_value=record):
            for reply, accepted in [
                ({"ok": False, "error": smoke.RETIRED_TOOL_MESSAGE}, True),
                ({"ok": False, "error": "unrelated failure"}, False),
                ({"ok": True, "result": {}}, False),
            ]:
                with patch.object(smoke.socket, "create_connection", return_value=Connection(reply)):
                    if accepted:
                        candidate.call("app.utilities.open", expected_error=smoke.RETIRED_TOOL_MESSAGE)
                    else:
                        with self.assertRaises(smoke.CheckFailure):
                            candidate.call("app.utilities.open", expected_error=smoke.RETIRED_TOOL_MESSAGE)
            with patch.object(smoke.socket, "create_connection", side_effect=OSError("disconnected")):
                with self.assertRaises(OSError):
                    candidate.call("app.utilities.open", expected_error=smoke.RETIRED_TOOL_MESSAGE)


if __name__ == "__main__":
    unittest.main()
