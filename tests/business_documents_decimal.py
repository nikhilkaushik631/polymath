#!/usr/bin/env python3
"""Independent, deterministic Business Documents arithmetic fixtures.

Uses Python Decimal and ROUND_HALF_UP, never Rust output or binary floats.
Synthetic amounts/rates describe Polymath's explicit calculation policy; they
are not jurisdiction-specific tax advice. Run --write to regenerate the small
golden file, or --check (the default) to detect drift without changing files.
This checks arithmetic fixtures, not native UI, PDF export, or release readiness.
"""
from __future__ import annotations

import argparse
from copy import deepcopy
from decimal import Decimal, ROUND_HALF_UP, localcontext
import hashlib
import json
from pathlib import Path

DESTINATION = Path(__file__).resolve().parent / "fixtures" / "business_documents.json"
MAX_FIXTURE_BYTES = 1024 * 1024
CENT = Decimal("0.01")


def money(value: Decimal) -> Decimal:
    return value.quantize(CENT, rounding=ROUND_HALF_UP)


def cents(value: Decimal) -> int:
    return int(money(value) * 100)


def header() -> dict:
    return {
        "number": "TEST-001", "issued": "2026-12-01",
        "from": {"name": "Example Studio", "address": "1 Example Lane"},
        "to": {"name": "Sample Customer", "address": "2 Sample Road"},
        "notes": "Synthetic verification document.",
    }


def adjustments(**overrides) -> dict:
    result = dict(discount_percent="0", tax_percent="0", shipping="0", shipping_taxable=False)
    result.update(overrides)
    return result


def item(identity: str, quantity: str, price: str) -> dict:
    return {"id": identity, "description": f"Item {identity}",
            "quantity": quantity, "unit_price": price}


def commercial(kind="invoice", rows=None, **overrides) -> dict:
    data = {
        "kind": kind, "currency": "USD",
        "items": rows if rows is not None else [item("a", "2.5", "19.99"),
                                                item("b", "3", "7.50")],
        "adjustments": adjustments(), "due": "2026-12-31",
        "valid_until": "2026-12-31", "delivery_date": "2026-12-15",
        "delivery_address": "3 Delivery Street", "payment_date": "2026-12-01",
        "payment_method": "Bank transfer", "payment_reference": "PAY-001",
        "paid": "72.48", "original_reference": "INV-001",
        "reason": "Return of the credited items",
    }
    data.update(overrides)
    return {"header": header(), "body": {"type": "commercial", "data": data}}


def hours(rows=None, **overrides) -> dict:
    data = {
        "currency": "USD", "due": "2026-12-31", "adjustments": adjustments(),
        "items": rows if rows is not None else [
            {"id": "a", "date": "2026-12-01", "description": "Design",
             "minutes": "90", "rate": "80.00"},
            {"id": "b", "date": "2026-12-01", "description": "Review",
             "minutes": "45", "rate": "125.00"}],
    }
    data.update(overrides)
    return {"header": header(), "body": {"type": "hours", "data": data}}


def expenses(amounts=("12.34", "9.99", "0.01"), advance="5.00") -> dict:
    return {"header": header(), "body": {"type": "expenses", "data": {
        "currency": "USD", "period_start": "2026-12-01",
        "period_end": "2026-12-31", "advance": advance,
        "items": [{"id": str(index), "date": "2026-12-01",
                   "description": f"Expense {index}", "category": "Travel",
                   "amount": amount} for index, amount in enumerate(amounts)],
    }}}


def packing() -> dict:
    return {"header": header(), "body": {"type": "packing_slip", "data": {
        "shipment_reference": "SHIP-001", "order_reference": "ORDER-001",
        "items": [{"id": "a", "sku": "SKU-001", "description": "Sample boxes",
                   "quantity": "3"}],
    }}}


def calculate(draft: dict) -> dict:
    """Apply the documented policy with decimal arithmetic, not scaled integers."""
    with localcontext() as context:
        context.prec = 60
        data = draft["body"]["data"]
        kind = draft["body"]["type"]
        if kind == "packing_slip":
            return {"line_count": len(data["items"]), "has_money": False}
        if kind == "commercial":
            lines = [money(Decimal(row["quantity"]) * Decimal(row["unit_price"]))
                     for row in data["items"]]
        elif kind == "hours":
            lines = [money(Decimal(row["minutes"]) / Decimal(60) * Decimal(row["rate"]))
                     for row in data["items"]]
        elif kind == "expenses":
            lines = [money(Decimal(row["amount"])) for row in data["items"]]
            subtotal = sum(lines, Decimal(0))
            advance = Decimal(data["advance"])
            return {"line_cents": [cents(line) for line in lines],
                    "subtotal_cents": cents(subtotal), "advance_cents": cents(advance),
                    "balance_cents": cents(subtotal - advance)}
        else:
            raise ValueError(f"Unsupported arithmetic fixture kind: {kind}")
        settings = data["adjustments"]
        subtotal = sum(lines, Decimal(0))
        discount = money(subtotal * Decimal(settings["discount_percent"]) / 100)
        shipping = Decimal(settings["shipping"])
        taxable = subtotal - discount + (shipping if settings["shipping_taxable"] else 0)
        tax = money(taxable * Decimal(settings["tax_percent"]) / 100)
        total = subtotal - discount + tax + shipping
        return {"line_cents": [cents(line) for line in lines],
                "subtotal_cents": cents(subtotal), "discount_cents": cents(discount),
                "taxable_cents": cents(taxable), "tax_cents": cents(tax),
                "shipping_cents": cents(shipping), "total_cents": cents(total)}


def fixtures() -> dict:
    cases = []

    def accept(identity, draft):
        cases.append({"id": identity, "draft": draft, "expected": calculate(draft)})

    def reject(identity, draft, reason):
        cases.append({"id": identity, "draft": draft,
                      "expected_error": True, "reason": reason})

    accept("invoice-planning-vector", commercial())
    accept("invoice-discount-tax-nontaxable-shipping", commercial(adjustments={
        "discount_percent": "10", "tax_percent": "18", "shipping": "5.00",
        "shipping_taxable": False}))
    accept("invoice-discount-tax-taxable-shipping", commercial(adjustments={
        "discount_percent": "10", "tax_percent": "18", "shipping": "5.00",
        "shipping_taxable": True}))
    accept("line-half-cent-rounds-up", commercial(rows=[item("a", "0.5", "0.01")]))
    accept("line-below-half-cent-rounds-down", commercial(rows=[item("a", "0.499", "0.01")]))
    accept("round-lines-before-sum", commercial(rows=[item(str(i), "0.5", "0.01") for i in range(3)]))
    accept("discount-and-tax-half-cent-ties", commercial(rows=[item("a", "1", "0.05")], adjustments={
        "discount_percent": "10", "tax_percent": "12.50", "shipping": "0",
        "shipping_taxable": False}))
    accept("full-discount-taxable-shipping", commercial(adjustments={
        "discount_percent": "100", "tax_percent": "18", "shipping": "10.00",
        "shipping_taxable": True}))
    accept("full-discount-no-shipping", commercial(adjustments={
        "discount_percent": "100", "tax_percent": "100", "shipping": "0",
        "shipping_taxable": False}))
    accept("zero-priced-item", commercial(rows=[item("a", "5", "0")]))
    for kind in ("receipt", "quote", "bill", "purchase_order", "proforma"):
        accept(f"{kind}-distinct-document", commercial(kind))
    accept("credit-note-partial-item", commercial("credit_note", [item("a", "0.5", "19.99")]))
    accept("time-planning-vector", hours())
    accept("time-half-cent-rounds-up", hours(rows=[{
        "id": "a", "date": "2026-12-01", "description": "One minute",
        "minutes": "1", "rate": "0.30"}]))
    accept("time-below-half-cent-rounds-down", hours(rows=[{
        "id": "a", "date": "2026-12-01", "description": "Two minutes",
        "minutes": "2", "rate": "0.10"}]))
    accept("expenses-planning-vector", expenses())
    accept("expenses-advance-to-return", expenses(("5.00",), "10.00"))
    accept("expenses-advance-equals-expenses", expenses(("5.00",), "5.00"))
    accept("packing-slip-no-money", packing())
    unicode_draft = commercial()
    unicode_draft["header"]["from"]["name"] = "Élodie & Co. <Studio>"
    unicode_draft["body"]["data"]["items"][0]["description"] = "Révision — café & \"quotes\""
    accept("unicode-and-markup-as-text", unicode_draft)
    accept("maximum-row-count", commercial(rows=[item(str(i), "1", "0.01") for i in range(200)]))
    accept("maximum-unit-price", commercial(rows=[item("a", "1", "10000000000.00")]))
    accept("maximum-quantity-and-line-result", commercial(rows=[item("a", "1000000", "10000.00")]))
    reject("one-over-row-limit", commercial(rows=[item(str(i), "1", "0.01") for i in range(201)]),
           "At most 200 rows.")
    reject("line-exceeds-money-bound", commercial(rows=[item("a", "1000000", "10000000000.00")]),
           "The line result exceeds the explicit 1e12-cent money limit.")
    reject("subtotal-exceeds-money-bound", commercial(rows=[item(str(i), "1", "10000000000.00") for i in range(2)]),
           "The subtotal exceeds the explicit 1e12-cent money limit.")
    reject("empty-items", commercial(rows=[]), "At least one item is required.")
    reject("duplicate-row-id", commercial(rows=[item("same", "1", "1"), item("same", "1", "2")]),
           "Row IDs must be unique.")
    for identity, field, value in (
        ("negative-money", "unit_price", "-0.01"),
        ("signed-money", "unit_price", "+1.00"),
        ("exponent-money", "unit_price", "1e2"),
        ("money-too-many-decimals", "unit_price", "1.001"),
        ("money-one-over-limit", "unit_price", "10000000000.01"),
        ("quantity-too-many-decimals", "quantity", "1.0001"),
        ("quantity-one-over-limit", "quantity", "1000000.001"),
    ):
        draft = commercial()
        draft["body"]["data"]["items"][0][field] = value
        reject(identity, draft, "Decimal syntax, precision or bound must be rejected.")
    draft = commercial()
    draft["body"]["data"]["adjustments"]["discount_percent"] = "100.01"
    reject("discount-above-subtotal", draft, "Discount percentage cannot exceed 100.")
    draft = commercial()
    draft["body"]["data"]["currency"] = "US"
    reject("invalid-currency-label", draft, "Currency label must have three uppercase ASCII letters.")
    draft = commercial()
    draft["header"]["issued"] = "2026-02-29"
    reject("invalid-gregorian-date", draft, "2026 is not a leap year.")
    draft = commercial("quote")
    draft["body"]["data"]["valid_until"] = "2026-11-30"
    reject("quote-validity-before-issue", draft, "Quote validity must not precede issue.")
    draft = commercial("credit_note")
    draft["body"]["data"]["original_reference"] = ""
    reject("credit-note-needs-original", draft, "Credit notes identify the original invoice.")
    draft = commercial("receipt")
    draft["body"]["data"]["payment_date"] = "2026-12-02"
    reject("receipt-payment-after-issue", draft, "A receipt cannot document a future payment.")
    draft = hours()
    draft["body"]["data"]["items"][0]["minutes"] = "1.5"
    reject("minutes-must-be-integer", draft, "Enter whole minutes.")
    draft = hours()
    draft["body"]["data"]["items"][1]["date"] = "2026-12-02"
    reject("time-entry-after-issue", draft, "A time invoice cannot include a future time entry.")
    draft = expenses()
    draft["body"]["data"]["items"][0]["date"] = "2027-01-01"
    reject("expense-outside-report-period", draft, "Expense date must be in the report period.")
    draft = packing()
    draft["body"]["data"]["currency"] = "USD"
    reject("packing-slip-rejects-hidden-money", draft, "The packing draft schema rejects money fields.")
    assert len({case["id"] for case in cases}) == len(cases)
    return {"version": 1, "oracle": "Python decimal.Decimal / ROUND_HALF_UP",
            "scope": "Core arithmetic and validation only; not UI/PDF or full tool acceptance.",
            "policy": {"money_decimals": 2, "quantity_decimals": 3,
                       "rounding": "round lines, discount, and tax separately; half up",
                       "tax_basis": "subtotal minus discount plus shipping only when taxable",
                       "expense_balance": "expenses minus advance; negative means amount to return",
                       "max_rows": 200, "max_draft_bytes": 262144,
                       "max_money_cents": 10**12, "max_quantity_milli": 10**9},
            "cases": cases}


def sanity_checks(payload: dict) -> None:
    """Hand-derived anchors catch an accidental change to the oracle itself."""
    by_id = {case["id"]: case for case in payload["cases"]}
    assert by_id["invoice-discount-tax-nontaxable-shipping"]["expected"] == {
        "line_cents": [4998, 2250], "subtotal_cents": 7248, "discount_cents": 725,
        "taxable_cents": 6523, "tax_cents": 1174, "shipping_cents": 500, "total_cents": 8197}
    assert by_id["time-planning-vector"]["expected"]["line_cents"] == [12000, 9375]
    assert by_id["expenses-planning-vector"]["expected"]["balance_cents"] == 1734
    assert by_id["round-lines-before-sum"]["expected"]["total_cents"] == 3
    assert by_id["discount-and-tax-half-cent-ties"]["expected"]["discount_cents"] == 1
    assert by_id["discount-and-tax-half-cent-ties"]["expected"]["tax_cents"] == 1
    assert by_id["expenses-advance-to-return"]["expected"]["balance_cents"] == -500
    assert by_id["maximum-row-count"]["expected"]["total_cents"] == 200
    assert by_id["maximum-quantity-and-line-result"]["expected"]["total_cents"] == 10**12
    original = commercial()
    copy = deepcopy(original)
    calculate(original)
    assert original == copy, "Oracle must not mutate a draft."


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--write", action="store_true", help="Regenerate the repository fixture.")
    mode.add_argument("--check", action="store_true", help="Check fixture drift (default).")
    args = parser.parse_args()
    payload = fixtures()
    sanity_checks(payload)
    encoded = (json.dumps(payload, ensure_ascii=False, indent=2) + "\n").encode("utf-8")
    if len(encoded) > MAX_FIXTURE_BYTES:
        raise SystemExit("Fixture exceeds the 1 MiB harness limit.")
    if args.write:
        DESTINATION.parent.mkdir(parents=True, exist_ok=True)
        DESTINATION.write_bytes(encoded)
    else:
        if not DESTINATION.is_file() or DESTINATION.stat().st_size > MAX_FIXTURE_BYTES:
            raise SystemExit("Missing or oversized fixture; regenerate explicitly with --write.")
        with DESTINATION.open("rb") as source:
            existing = source.read(MAX_FIXTURE_BYTES + 1)
        if existing != encoded:
            raise SystemExit("Fixture drift; inspect changes before explicitly running --write.")
    print(json.dumps({"status": "written" if args.write else "passed",
                      "cases": len(payload["cases"]), "bytes": len(encoded),
                      "sha256": hashlib.sha256(encoded).hexdigest()}))


if __name__ == "__main__":
    main()
