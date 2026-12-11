#!/usr/bin/env python3
"""Independently inspect synthetic document PDFs with Poppler; no app control."""
import argparse
import copy
from collections import Counter
import hashlib
import json
import math
from pathlib import Path
import shutil
import subprocess
import tempfile
import xml.etree.ElementTree as ET

ROOT = Path(__file__).resolve().parents[1]
CASES = {
    "invoice-generator": ("invoice-planning-vector", "Invoice"),
    "receipt-generator": ("receipt-distinct-document", "Receipt"),
    "quote-generator": ("quote-distinct-document", "Quote"),
    "bill-generator": ("bill-distinct-document", "Bill"),
    "purchase-order": ("purchase_order-distinct-document", "Purchase order"),
    "proforma-invoice": ("proforma-distinct-document", "Proforma invoice"),
    "credit-note": ("credit-note-partial-item", "Credit note"),
    "invoice-hours": ("time-planning-vector", "Time invoice"),
    "expense-report": ("expenses-planning-vector", "Expense report"),
    "packing-slip": ("packing-slip-no-money", "Packing slip"),
    "invoice-200-rows": ("maximum-row-count", "Invoice"),
}


def require(condition, message):
    if not condition:
        raise ValueError(message)


def amount(cents):
    return f"{'-' if cents < 0 else ''}{abs(cents) // 100}.{abs(cents) % 100:02d}"


def check(directory, executable):
    fixture_path = ROOT / "tests/fixtures/business_documents.json"
    corpus = json.loads(fixture_path.read_text())
    fixtures = {case["id"]: case for case in corpus["cases"]}
    records = []
    for name, (case_id, title) in CASES.items():
        record = {"file": name + ".pdf", "case": case_id, "status": "failed"}
        records.append(record)
        try:
            pdf = directory / record["file"]
            require(pdf.is_file() and not pdf.is_symlink(), "Missing regular PDF")
            require(0 < pdf.stat().st_size <= 32 * 1024 * 1024, "PDF exceeds bound")
            record["sha256"] = hashlib.sha256(pdf.read_bytes()).hexdigest()
            with tempfile.TemporaryDirectory(prefix="polymath-pdf-check-") as tmp:
                output = Path(tmp) / "layout.html"
                subprocess.run([executable, "-bbox-layout", str(pdf), str(output)],
                               check=True, timeout=30, capture_output=True)
                require(output.stat().st_size <= 8 * 1024 * 1024, "Extracted text exceeds bound")
                root = ET.fromstring(output.read_bytes())
            pages = list(root.iter("{http://www.w3.org/1999/xhtml}page"))
            require(1 <= len(pages) <= 64, "Unexpected page count")
            text_pages = []
            for page in pages:
                width, height = float(page.attrib["width"]), float(page.attrib["height"])
                require(abs(width - 595.28) < 1 and abs(height - 841.89) < 1, "Not portrait A4")
                words = list(page.iter("{http://www.w3.org/1999/xhtml}word"))
                require(words, "Blank output page")
                for word in words:
                    x1, y1, x2, y2 = [float(word.attrib[key]) for key in ("xMin", "yMin", "xMax", "yMax")]
                    require(all(math.isfinite(v) for v in (x1, y1, x2, y2)), "Nonfinite text geometry")
                    require(0 <= x1 <= x2 <= width + 0.1 and 0 <= y1 <= y2 <= height + 0.1,
                            "Text extends outside page")
                text_pages.append(" ".join("".join(word.itertext()) for word in words))
            text = " ".join(text_pages)
            case = fixtures[case_id]
            if name == "invoice-200-rows":
                case = copy.deepcopy(fixtures["invoice-planning-vector"])
                case["draft"]["header"]["number"] = "MULTIPAGE-200"
                case["draft"]["body"]["data"]["items"] = [
                    {"description": f"Line {index:03d}: Synthetic document verification item, kept in source order."}
                    for index in range(1, 201)
                ]
                case["expected"] = {"line_cents": [100] * 200, "subtotal_cents": 20000, "total_cents": 20000}
                record["case"] = "200 synthetic ordered rows at 1.00 each"
            draft, expected = case["draft"], case["expected"]
            require(title in text and draft["header"]["number"] in text, "Missing title/reference")
            for party in ("from", "to"):
                require(draft["header"][party]["name"] in text, f"Missing {party} party")
            items = draft["body"]["data"]["items"]
            for description, count in Counter(item["description"] for item in items).items():
                require(text.count(description) >= count, "Missing item descriptions")
            for cents in expected.get("line_cents", []):
                require(amount(cents) in text, "Missing independently calculated line amount")
            for key in ("subtotal_cents", "total_cents", "balance_cents"):
                if key in expected:
                    require(amount(expected[key]) in text, f"Missing independent {key}")
            if name == "packing-slip":
                for forbidden in ("USD", "Unit price", "Subtotal", "Discount", "Tax rate", "Total"):
                    require(forbidden not in text, f"Packing slip contains {forbidden}")
            if name == "invoice-200-rows":
                require(len(pages) > 1, "200-row fixture did not paginate")
                offsets = [text.index(item["description"]) for item in items]
                require(offsets == sorted(offsets), "Item order changed during pagination")
                for page_text in text_pages:
                    if any(item["description"] in page_text for item in items):
                        require("Description" in page_text and "Quantity" in page_text,
                                "Item continuation page has no repeated table header")
            record.update(status="passed", pages=len(pages), bytes=pdf.stat().st_size)
        except (ValueError, OSError, subprocess.SubprocessError, ET.ParseError) as error:
            record["error"] = str(error)
    return {"status": "passed" if all(r["status"] == "passed" for r in records) else "failed",
            "scope": "Synthetic PDF content/A4 geometry/table-header checks; not visual or native save/reopen acceptance",
            "fixture_sha256": hashlib.sha256(fixture_path.read_bytes()).hexdigest(), "pdfs": records}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("--report", type=Path, required=True)
    args = parser.parse_args()
    executable = shutil.which("pdftotext")
    if not executable:
        raise SystemExit("Install Poppler or provide pdftotext on PATH.")
    result = check(args.directory.resolve(strict=True), executable)
    with args.report.open("x") as report:
        json.dump(result, report, indent=2)
        report.write("\n")
    print(json.dumps({"status": result["status"], "passed": sum(r["status"] == "passed" for r in result["pdfs"]), "total": len(result["pdfs"])}))
    raise SystemExit(0 if result["status"] == "passed" else 1)
