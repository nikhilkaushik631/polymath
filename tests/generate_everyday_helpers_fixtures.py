#!/usr/bin/env python3
"""Independently reproduce 39 everyday-helper full-JSON goldens.

Default: compare without writing. --write explicitly replaces the fixture.
Uses only Python's calendar/datetime, integer arithmetic, Decimal and reviewed
English phrases; never reads Rust source, calls the app or accesses the network.
"""
import argparse
import calendar
import datetime as dt
import json
from decimal import Decimal, ROUND_HALF_UP, localcontext
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FIXTURE = ROOT / "docs/testing/utilities-everyday-helpers.json"
STATUS = "registered_source_candidate"
AGE_RULE = (
    "Completed birthdays use the selected Feb 29 rule. From the last birthday, "
    "take up to 11 whole months (clamp to the destination month's last day), then "
    "remaining calendar days. Date intervals exclude the as-of date; no time of "
    "day or timezone is used."
)
TAX_RULE = (
    "Exact integer arithmetic. Round tax half up to cents once. Exclusive: tax = "
    "net × rate / 100; gross = net + tax. Inclusive: tax = gross × rate / "
    "(100 + rate); net = gross - tax. No legal rates, exemptions, multi-rate "
    "invoices or jurisdiction-specific rounding are inferred."
)
CHEQUE_RULE = (
    "English words with hyphenated tens; no 'and' within whole-number groups. "
    "Major and minor units are always written, including zero. Hundredths are "
    "exact; no rounding or currency conversion. Indian grouping uses crore, "
    "lakh and thousand."
)
CLOCK_RULE = (
    "Same day returns end minus start, which may be negative. Next occurrence "
    "adds one day only when end precedes start; equal clocks mean zero. Clock "
    "times have no date or timezone."
)
SHIFT_RULE = (
    "First is a 24-hour clock; second is a signed duration. Day offset is "
    "relative to the starting day. No date, timezone or daylight-saving adjustment."
)
DURATION_RULE = (
    "Signed durations with unlimited day rollover within the input bound of "
    "999999:59:59 each. Subtract means first minus second. Whole seconds only."
)

AGE_CASES = [
    ("2000-01-01", "2026-01-01", "February 28"),
    ("2000-02-29", "2023-02-28", "February 28"),
    ("2000-02-29", "2023-02-28", "March 1"),
    ("2000-02-29", "2023-03-01", "March 1"),
    ("2023-01-31", "2023-03-30", "February 28"),
    ("2024-02-29", "2024-02-29", "March 1"),
    ("0001-01-01", "9999-12-31", "February 28"),
    ("1900-02-28", "1900-03-01", "February 28"),
    ("2000-02-28", "2000-03-01", "February 28"),
]
# Hand-reviewed expected phrases; no copy of the Rust number-word algorithm.
CHEQUE_CASES = [
    ("1234.56", "International", "INR",
     "one thousand two hundred thirty-four rupees and fifty-six paise only"),
    ("12345678.01", "International", "USD",
     "twelve million three hundred forty-five thousand six hundred seventy-eight US dollars and one cent only"),
    ("12345678.01", "Indian", "INR",
     "one crore twenty-three lakh forty-five thousand six hundred seventy-eight rupees and one paisa only"),
    ("1.01", "International", "GBP", "one pound sterling and one penny only"),
    ("2.02", "International", "GBP", "two pounds sterling and two pence only"),
    ("0", "Indian", "EUR", "zero euros and zero cents only"),
    ("1", "International", "EUR", "one euro and zero cents only"),
    ("0.01", "International", "USD", "zero US dollars and one cent only"),
    ("999999999999.99", "Indian", "INR",
     "ninety-nine thousand nine hundred ninety-nine crore ninety-nine lakh ninety-nine thousand nine hundred ninety-nine rupees and ninety-nine paise only"),
    ("1000000", "Indian", "INR", "ten lakh rupees and zero paise only"),
]
TIME_CASES = [
    ("Clock difference", "08:00:00", "09:30:00", "Same day"),
    ("Clock difference", "23:59:59", "00:00:00", "Same day"),
    ("Clock difference", "23:59:59", "00:00:00", "Next occurrence"),
    ("Clock difference", "00:00:00", "00:00:00", "Next occurrence"),
    ("Shift clock", "00:00:00", "-00:00:01", "Same day"),
    ("Shift clock", "23:30:00", "49:00:00", "Same day"),
    ("Shift clock", "12:00:00", "-999999:59:59", "Same day"),
    ("Add durations", "-00:30:00", "00:45:00", "Same day"),
    ("Subtract durations", "999999:59:59", "-999999:59:59", "Same day"),
    ("Subtract durations", "-00:00:00", "00:00:00", "Same day"),
]
TAX_CASES = [
    ("100", "20", "Exclusive (net)"),
    ("120", "20", "Inclusive (gross)"),
    ("0.05", "10", "Exclusive (net)"),
    ("0.03", "100", "Inclusive (gross)"),
    ("100", "17.5555", "Exclusive (net)"),
    ("100", "17.5555", "Inclusive (gross)"),
    ("0", "1000", "Inclusive (gross)"),
    ("999999999999.99", "0", "Exclusive (net)"),
    ("999999999999.99", "1000", "Exclusive (net)"),
    ("999999999999.99", "1000", "Inclusive (gross)"),
]


def age_result(birth, asof, policy):
    born = dt.date.fromisoformat(birth)
    now = dt.date.fromisoformat(asof)

    def anniversary(year):
        try:
            return born.replace(year=year)
        except ValueError:
            # Only a valid Feb 29 birth can fail replacement in these cases.
            return dt.date(year, 2, 28) if policy == "February 28" else dt.date(year, 3, 1)

    years = now.year - born.year
    if anniversary(now.year) > now:
        years -= 1
    anchor = anniversary(born.year + years)
    months = 0
    month_end = anchor
    for candidate in range(1, 12):
        year, zero_month = divmod(anchor.year * 12 + anchor.month - 1 + candidate, 12)
        if year > 9999:
            break
        month = zero_month + 1
        end = dt.date(year, month, min(anchor.day, calendar.monthrange(year, month)[1]))
        if end > now:
            break
        months, month_end = candidate, end
    days = (now - born).days
    weeks, remainder = divmod(days, 7)
    return dict(
        birth_date=birth, as_of_date=asof, leap_day_rule=policy,
        years=years, months=months, days=(now - month_end).days,
        total_days=days, completed_weeks=weeks,
        remaining_days_after_weeks=remainder, calendar_rule=AGE_RULE,
    )


def seconds(text):
    hours, minutes, secs = map(int, text.lstrip("-").split(":"))
    return (-1 if text.startswith("-") else 1) * (hours * 3600 + minutes * 60 + secs)


def time_label(value):
    hours, remainder = divmod(abs(value), 3600)
    minutes, secs = divmod(remainder, 60)
    return f'{"-" if value < 0 else ""}{hours:02}:{minutes:02}:{secs:02}'


def time_result(operation, first, second, rule):
    a, b = seconds(first), seconds(second)
    if operation == "Clock difference":
        day = int(rule == "Next occurrence" and b < a)
        delta = b - a + day * 86400
        return dict(
            operation=operation, start=time_label(a), end=time_label(b),
            clock_day_rule=rule, end_day_offset=day, duration=time_label(delta),
            total_seconds=delta, convention=CLOCK_RULE,
        )
    if operation == "Shift clock":
        day, clock = divmod(a + b, 86400)
        return dict(
            operation=operation, start=time_label(a), offset=time_label(b),
            clock=time_label(clock), day_offset=day, offset_seconds=b,
            convention=SHIFT_RULE,
        )
    total = a + b if operation == "Add durations" else a - b
    return dict(
        operation=operation, first=time_label(a), second=time_label(b),
        duration=time_label(total), total_seconds=total, convention=DURATION_RULE,
    )


def tax_result(amount, rate, basis):
    with localcontext() as context:
        context.prec = 60
        a, r = Decimal(amount), Decimal(rate)
        divisor = 100 + r if basis == "Inclusive (gross)" else 100
        tax = (a * r / divisor).quantize(Decimal(".01"), rounding=ROUND_HALF_UP)
        net, gross = (a - tax, a) if basis == "Inclusive (gross)" else (a, a + tax)
        return dict(
            basis=basis, rate_percent=f"{r:.4f}", net=f"{net:.2f}",
            tax=f"{tax:.2f}", gross=f"{gross:.2f}", rounding=TAX_RULE,
        )


def generate():
    cases = []

    def add(tool_id, parameters, expected):
        cases.append(dict(
            id=tool_id, input="", parameters=parameters, expectedExtension="json",
            expectedJson=expected, status=STATUS,
        ))

    for birth, asof, policy in AGE_CASES:
        add("age-calculator", dict(birth=birth, as_of=asof, leap_day=policy),
            age_result(birth, asof, policy))
    for amount, numbering, currency, words in CHEQUE_CASES:
        add("amount-in-words", dict(amount=amount, numbering=numbering, currency=currency),
            dict(amount=f"{Decimal(amount):.2f}", currency=currency, numbering=numbering,
                 words=words, convention=CHEQUE_RULE))
    for operation, first, second, rule in TIME_CASES:
        add("time-calculator", dict(operation=operation, first=first, second=second, clock_day=rule),
            time_result(operation, first, second, rule))
    for amount, rate, basis in TAX_CASES:
        add("vat-calculator", dict(amount=amount, rate=rate, basis=basis),
            tax_result(amount, rate, basis))
    return {
        "schemaVersion": 1,
        "status": STATUS,
        "scope": "Four isolated supplied-input helpers; not registered or verified against Rust, host UI, native app or package. Existing accepted counts unchanged.",
        "reference": "Independent Python datetime/calendar date arithmetic, integer seconds/divmod, Decimal(precision=60, ROUND_HALF_UP) tax calculations, and hand-reviewed cheque phrases. Full JSON contracts; no Rust output was used to generate expectations.",
        "cases": cases,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true", help="explicitly replace the fixture JSON")
    args = parser.parse_args()
    expected = generate()
    if args.write:
        FIXTURE.write_text(json.dumps(expected, indent=2, ensure_ascii=False) + "\n")
        print(f"Wrote {len(expected['cases'])} independent goldens to {FIXTURE}")
        return
    actual = json.loads(FIXTURE.read_text())
    if actual != expected:
        if len(actual.get("cases", [])) != len(expected["cases"]):
            print(f"Case count mismatch: found {len(actual.get('cases', []))}, expected {len(expected['cases'])}")
        for index, (found, wanted) in enumerate(zip(actual.get("cases", []), expected["cases"])):
            if found != wanted:
                print(f"Fixture mismatch at case {index}: {wanted['id']} {wanted['parameters']}")
        if {k: v for k, v in actual.items() if k != "cases"} != {k: v for k, v in expected.items() if k != "cases"}:
            print("Fixture metadata differs from the generator contract.")
        raise SystemExit(1)
    print(f"All {len(expected['cases'])} independent full-JSON goldens match; no files written. Rust not executed.")


if __name__ == "__main__":
    main()
