#!/usr/bin/env python3
"""Audit native Run coverage for one unchanged candidate, without launching it.

Only terminal, fully attempted reports from the current harness and fixture corpus
count. Verified passing rows survive mixed results; failures remain in the audit.
Supply reports oldest first to identify later same-fixture, same-view follow-ups.
Overlapping passes are deduplicated. This proves scoped native Run coverage, not
field editing, visual review, file panels or release acceptance.
"""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path

from utilities_catalogue_smoke import CheckFailure, EXPECTED_TOOLS, load_catalogues, strict_json


def sha256(path):
    value = hashlib.sha256()
    with path.open("rb") as source:
        for chunk in iter(lambda: source.read(1024 * 1024), b""):
            value.update(chunk)
    return value.hexdigest()


def audit(reports, binary_hash, harness_hash, catalogues, cases, expected_ids):
    known = {(case["catalogue"], case["index"], case["case"]["id"]): case
             for case in cases}
    covered = {}
    runs = []
    failures = []
    routes = ("accessibility", "stable-ocr")
    before_input_phases = ("prepare-form", "find-run", "verify-run-ocr", "form-scroll")
    for path, report in reports:
        def require(condition, message):
            if not condition:
                raise ValueError(f"{path}: {message}")

        def count(name):
            value = report.get(name)
            require(type(value) is int and value >= 0, f"invalid {name} counter")
            return value

        require(report.get("status") in ("passed", "failed"), "run is not terminal")
        # The harness sets a top-level error on interrupted ownership, timeout,
        # reset or setup failures. A completed mixed run has row errors only.
        require("error" not in report, "run stopped outside a completed fixture")
        require(report.get("mode") == "macOS desktop native Run buttons", "wrong report kind")
        require(report.get("binarySha256") == binary_hash
                and report.get("binarySha256After") == binary_hash, "candidate identity differs")
        require(report.get("harnessSha256") == harness_hash, "harness identity differs")
        require(report.get("catalogues") == catalogues, "fixture corpus differs")
        require(count("registeredTools") == len(expected_ids), "registry count differs")
        require(count("apiRunCalls") == 0, "API execution cannot establish native Run")
        checks = report.get("checks")
        require(isinstance(checks, list) and checks, "no checks")
        require(count("expectedForms") == len(checks) and count("notRunForms") == 0,
                "run did not attempt every requested fixture")
        passed_count = failed_count = roundtrips = run_calls = 0
        ids = set()
        pending_passes = []
        pending_failures = []
        view = {key: report.get(key) for key in ("theme", "viewport", "systemFontsEnabled")}
        viewport = view["viewport"]
        require(view["theme"] in ("light", "dark")
                and type(view["systemFontsEnabled"]) is bool
                and isinstance(viewport, dict)
                and all(type(viewport.get(axis)) in (int, float)
                        and 0 < viewport[axis] <= 10000 for axis in ("width", "height")),
                "native view identity missing or invalid")
        for check in checks:
            require(isinstance(check, dict) and isinstance(check.get("catalogue"), str)
                    and isinstance(check.get("id"), str)
                    and type(check.get("caseIndex")) is int, "malformed fixture identity")
            key = (check["catalogue"], check["caseIndex"], check["id"])
            require(key in known, "unknown fixture")
            require(key[2] not in ids, "duplicate tool within one report")
            ids.add(key[2])
            require(check.get("resetVerified") is True, "synthetic fixture reset unverified")
            require(check.get("status") in ("passed", "failed"), "unfinished fixture")
            if "runTargetRoute" in check:
                require(check["runTargetRoute"] in routes, "native target provenance missing")
                run_calls += 1
            if "nativeRoundtrip" in check:
                roundtrip = check["nativeRoundtrip"]
                require(isinstance(roundtrip, dict) and roundtrip.get("runTargetRoute") in routes,
                        "roundtrip target missing")
                require("runTargetRoute" in check, "roundtrip without primary native execution")
                roundtrips += 1
                run_calls += 1
            if check["status"] == "passed":
                passed_count += 1
                require(check.get("expectationMatched") is True
                        and check.get("nativeRunReachable") is True
                        and check.get("runTargetRoute") in routes,
                        "incomplete native assertion")
                require(check.get("extension") == known[key]["extension"], "wrong result extension")
                pending_passes.append(key)
            else:
                failed_count += 1
                require(isinstance(check.get("error"), str) and check["error"],
                        "failed fixture has no diagnostic")
                require(isinstance(check.get("lastPhase"), str) and check["lastPhase"],
                        "failed fixture has no terminal phase")
                if "runTargetRoute" not in check:
                    require(check["lastPhase"] in before_input_phases
                            and "runPoint" not in check
                            and not check.get("nativeRunReachable")
                            and not check.get("expectationMatched"),
                            "failed fixture has ambiguous native execution")
                pending_failures.append({
                    "report": str(path), "catalogue": key[0], "caseIndex": key[1], "id": key[2],
                    "error": check["error"], "lastPhase": check["lastPhase"],
                    "nativeRunRecorded": "runTargetRoute" in check,
                    "view": view, "laterSameFixturePasses": [],
                })
        require(count("passedForms") == passed_count and count("failedForms") == failed_count
                and passed_count + failed_count == len(checks), "coverage counters disagree")
        require(report["status"] == ("failed" if failed_count else "passed"),
                "terminal status contradicts fixture results")
        require(count("nativeRoundtripCalls") == roundtrips
                and count("nativeRunCalls") == run_calls, "native execution counters disagree")
        events = report.get("nativeEventCounts", {})
        require(isinstance(events, dict), "invalid native event counts")
        clicks = events.get("click", 0)
        require(type(clicks) is int and clicks == run_calls, "native click evidence disagrees")
        # Add evidence only after the entire run passed the consistency checks.
        for key in pending_passes:
            covered.setdefault(key[2], []).append(str(path))
            for failure in failures:
                if (failure["catalogue"], failure["caseIndex"], failure["id"]) == key and failure["view"] == view:
                    failure["laterSameFixturePasses"].append(str(path))
        failures.extend(pending_failures)
        runs.append({"report": str(path), "status": report["status"], "forms": len(checks),
                     "passedForms": passed_count, "failedForms": failed_count, **view})
    missing = sorted(expected_ids - covered.keys())
    unresolved = sum(not failure["laterSameFixturePasses"] for failure in failures)
    status = "partial_scoped_run_coverage" if missing else "complete_scoped_run_coverage"
    if unresolved:
        status += "_with_unresolved_failures"
    return {"status": status, "binarySha256": binary_hash, "harnessSha256": harness_hash,
            "registeredTools": len(expected_ids), "coveredTools": len(covered),
            "missingTools": missing, "coverage": dict(sorted(covered.items())), "runs": runs,
            "failureHistory": failures, "unresolvedFailures": unresolved,
            "limits": ["One or more positive fixtures per covered tool, with API-populated inputs/options.",
                       "Reports are interpreted in supplied order, oldest first. Later passes must use the same fixture and view; they do not erase prior failures or establish their cause.",
                       "No claim of native field editing, all options, visual quality, clipboard, file panels, other platforms or packaged release acceptance."]}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--report", type=Path, action="append", required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--allow-partial", action="store_true")
    args = parser.parse_args()
    try:
        cases, catalogues, expected = load_catalogues()
        if len(expected) != EXPECTED_TOOLS or len(set(map(Path.resolve, args.report))) != len(args.report):
            raise ValueError("Duplicate reports or inconsistent registry")
        reports = []
        total_bytes = 0
        for path in args.report:
            size = path.stat().st_size
            total_bytes += size
            if size > 16 * 1024 * 1024 or total_bytes > 64 * 1024 * 1024:
                raise ValueError("Reports exceed the 16 MiB per-file or 64 MiB total limit")
            report = strict_json(path.read_text())
            if not isinstance(report, dict):
                raise ValueError(f"{path}: report must be an object")
            reports.append((path, report))
        result = audit(reports, sha256(args.binary),
                       sha256(Path(__file__).with_name("utilities_all_forms_native.py")),
                       catalogues, cases, expected)
        for run in result["runs"]:
            run["reportSha256"] = sha256(Path(run["report"]))
        with args.output.open("x") as output:
            json.dump(result, output, indent=2)
            output.write("\n")
        print(json.dumps({key: result[key] for key in ("status", "coveredTools", "registeredTools")}))
        return 0 if args.allow_partial or (not result["missingTools"] and not result["unresolvedFailures"]) else 1
    except (CheckFailure, ValueError, OSError) as error:
        parser.exit(2, f"{error}\n")


if __name__ == "__main__":
    raise SystemExit(main())
