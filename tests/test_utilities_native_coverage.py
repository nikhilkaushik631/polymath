"""Coverage must not promote incomplete, mixed-binary or non-native evidence."""
from copy import deepcopy
from pathlib import Path
import unittest

from utilities_native_coverage import audit


class NativeCoverageTests(unittest.TestCase):
    def setUp(self):
        self.cases = [{"catalogue": "sample", "index": 1,
                       "case": {"id": "alpha"}, "extension": "txt"},
                      {"catalogue": "sample", "index": 2,
                       "case": {"id": "beta"}, "extension": "txt"}]
        self.report = {
            "status": "passed", "mode": "macOS desktop native Run buttons",
            "theme": "light", "viewport": {"width": 1280, "height": 932},
            "systemFontsEnabled": True,
            "binarySha256": "binary", "binarySha256After": "binary",
            "harnessSha256": "harness", "catalogues": [], "registeredTools": 2,
            "apiRunCalls": 0, "passedForms": 1, "expectedForms": 1,
            "failedForms": 0, "notRunForms": 0, "nativeRoundtripCalls": 0,
            "nativeRunCalls": 1, "nativeEventCounts": {"click": 1},
            "checks": [{"catalogue": "sample", "caseIndex": 1, "id": "alpha",
                        "status": "passed", "expectationMatched": True,
                        "nativeRunReachable": True, "resetVerified": True,
                        "extension": "txt", "runTargetRoute": "accessibility"}],
        }

    def run_audit(self, *reports):
        return audit([(Path(str(index)), report) for index, report in enumerate(reports)],
                     "binary", "harness", [], self.cases, {"alpha", "beta"})

    def test_partial_reports_and_overlaps_do_not_inflate_coverage(self):
        result = self.run_audit(self.report, deepcopy(self.report))
        self.assertEqual(result["coveredTools"], 1)
        self.assertEqual(result["missingTools"], ["beta"])
        self.assertEqual(result["status"], "partial_scoped_run_coverage")

    def test_complete_requires_each_distinct_fixture_id(self):
        second = deepcopy(self.report)
        second["checks"][0].update(id="beta", caseIndex=2)
        result = self.run_audit(self.report, second)
        self.assertEqual(result["coveredTools"], 2)
        self.assertEqual(result["missingTools"], [])
        self.assertEqual(result["status"], "complete_scoped_run_coverage")

    def test_rejects_incomplete_mixed_or_non_native_reports(self):
        changes = [("status", "failed"), ("binarySha256After", "changed"),
                   ("harnessSha256", "different"), ("apiRunCalls", 1),
                   ("passedForms", 2), ("nativeRunCalls", 0),
                   ("nativeEventCounts", {"click": 0}),
                   ("catalogues", [{"path": "changed", "sha256": "different"}])]
        for key, value in changes:
            with self.subTest(key=key):
                report = deepcopy(self.report)
                report[key] = value
                with self.assertRaises(ValueError):
                    self.run_audit(report)

    def test_rejects_unverified_outputs_and_wrong_fixtures(self):
        changes = [("expectationMatched", False), ("resetVerified", False),
                   ("nativeRunReachable", False), ("extension", "json"),
                   ("caseIndex", 2), ("runTargetRoute", "api"),
                   ("id", ["alpha"])]
        for key, value in changes:
            with self.subTest(key=key):
                report = deepcopy(self.report)
                report["checks"][0][key] = value
                with self.assertRaises(ValueError):
                    self.run_audit(report)

    def mixed_report(self):
        report = deepcopy(self.report)
        report.update(status="failed", expectedForms=2, failedForms=1)
        report["checks"].append({
            "catalogue": "sample", "caseIndex": 2, "id": "beta", "status": "failed",
            "resetVerified": True, "lastPhase": "find-run",
            "error": "Accessible Run geometry changed before input",
        })
        return report

    def beta_pass(self):
        report = deepcopy(self.report)
        report["checks"][0].update(id="beta", caseIndex=2)
        return report

    def test_mixed_terminal_run_retains_verified_passes_and_failure_history(self):
        result = self.run_audit(self.mixed_report())
        self.assertEqual(result["coveredTools"], 1)
        self.assertEqual(result["missingTools"], ["beta"])
        self.assertEqual(result["unresolvedFailures"], 1)
        self.assertEqual(result["failureHistory"][0]["id"], "beta")
        self.assertFalse(result["failureHistory"][0]["nativeRunRecorded"])
        self.assertEqual(result["runs"][0]["status"], "failed")
        self.assertEqual(result["runs"][0]["passedForms"], 1)
        self.assertEqual(result["runs"][0]["failedForms"], 1)

    def test_later_same_fixture_pass_adds_reference_without_erasing_failure(self):
        result = self.run_audit(self.mixed_report(), self.beta_pass())
        self.assertEqual(result["coveredTools"], 2)
        self.assertEqual(result["status"], "complete_scoped_run_coverage")
        self.assertEqual(result["unresolvedFailures"], 0)
        self.assertEqual(len(result["failureHistory"]), 1)
        self.assertEqual(result["failureHistory"][0]["report"], "0")
        self.assertEqual(result["failureHistory"][0]["laterSameFixturePasses"], ["1"])
        # An earlier passing run does not resolve a subsequent failure.
        result = self.run_audit(self.beta_pass(), self.mixed_report())
        self.assertEqual(result["coveredTools"], 2)
        self.assertEqual(result["unresolvedFailures"], 1)
        self.assertEqual(result["status"], "complete_scoped_run_coverage_with_unresolved_failures")

    def test_other_fixture_or_view_does_not_resolve_the_failed_attempt(self):
        self.cases.append({"catalogue": "sample", "index": 3,
                           "case": {"id": "beta"}, "extension": "txt"})
        different_fixture = self.beta_pass()
        different_fixture["checks"][0]["caseIndex"] = 3
        different_view = self.beta_pass()
        different_view["theme"] = "dark"
        for followup in [different_fixture, different_view]:
            with self.subTest(followup=followup):
                result = self.run_audit(self.mixed_report(), followup)
                self.assertEqual(result["coveredTools"], 2)
                self.assertEqual(result["unresolvedFailures"], 1)
                self.assertEqual(result["failureHistory"][0]["laterSameFixturePasses"], [])

    def test_incomplete_ownership_stops_and_counter_contradictions_are_rejected(self):
        changes = [("error", "Native input refused; no event posted"),
                   ("binarySha256After", None), ("notRunForms", 1),
                   ("expectedForms", 3), ("passedForms", 2), ("failedForms", 0),
                   ("nativeRunCalls", 2), ("nativeRunCalls", True),
                   ("nativeRoundtripCalls", 1), ("apiRunCalls", False),
                   ("nativeEventCounts", {"click": 2}),
                   ("nativeEventCounts", {"click": True}),
                   ("nativeEventCounts", []), ("status", "running"),
                   ("theme", None), ("systemFontsEnabled", None),
                   ("viewport", {}), ("viewport", {"width": float("nan"), "height": 932})]
        for key, value in changes:
            with self.subTest(key=key, value=value):
                report = self.mixed_report()
                report[key] = value
                with self.assertRaises(ValueError):
                    self.run_audit(report)

    def test_ambiguous_failed_execution_and_unverified_resets_are_rejected(self):
        changes = [("resetVerified", False), ("status", "running"),
                   ("lastPhase", "click-run"), ("lastPhase", "await-run-result"),
                   ("runPoint", [10, 20]), ("nativeRunReachable", True),
                   ("expectationMatched", True), ("error", ""),
                   ("nativeRoundtrip", []), ("runTargetRoute", "api")]
        for key, value in changes:
            with self.subTest(key=key, value=value):
                report = self.mixed_report()
                report["checks"][1][key] = value
                with self.assertRaises(ValueError):
                    self.run_audit(report)

    def test_post_click_failure_accounts_for_input_but_does_not_gain_coverage(self):
        report = self.mixed_report()
        report["checks"][1].update(runTargetRoute="accessibility", lastPhase="await-run-result",
                                   error="Utility returned an error after native Run")
        report.update(nativeRunCalls=2, nativeEventCounts={"click": 2})
        result = self.run_audit(report)
        self.assertEqual(result["coveredTools"], 1)
        self.assertTrue(result["failureHistory"][0]["nativeRunRecorded"])

    def test_roundtrip_execution_needs_native_target_and_coherent_counters(self):
        report = deepcopy(self.report)
        report["checks"][0]["nativeRoundtrip"] = {"runTargetRoute": "stable-ocr"}
        report.update(nativeRunCalls=2, nativeRoundtripCalls=1, nativeEventCounts={"click": 2})
        self.assertEqual(self.run_audit(report)["coveredTools"], 1)
        for malformed in [None, [], {"runTargetRoute": "api"}]:
            broken = deepcopy(report)
            broken["checks"][0]["nativeRoundtrip"] = malformed
            with self.assertRaises(ValueError):
                self.run_audit(broken)


if __name__ == "__main__":
    unittest.main()
