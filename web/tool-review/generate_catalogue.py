#!/usr/bin/env python3
"""Generate the offline review catalogue from the frozen 548-tool inventory.

No network or dependencies. IDs/names/order are preserved exactly. The inventory
does not contain feature descriptions: companion files provide original concise
explanations of each named function, not claims of shipped app support.
Both catalogue.js and all-tools.html are generated from these same rows.
Run with --check to verify both checked-in outputs without writing them.
"""
import argparse
from collections import Counter
import hashlib
from html import escape
import json
from pathlib import Path
import sys

DIRECTORY = Path(__file__).resolve().parent
ROOT = DIRECTORY.parents[1]
SOURCE = ROOT / "docs/research/jellykit/catalogue.json"
OUTPUT = DIRECTORY / "catalogue.js"
EXPLAINED_OUTPUT = DIRECTORY / "all-tools.html"
EXPECTED_COUNT = 548
DESCRIPTION_FILES = ["descriptions-everyday.json", "descriptions-code.json",
                     "descriptions-media.json", "descriptions-text.json"]


def load_descriptions():
    result = {}
    for filename in DESCRIPTION_FILES:
        entries = json.loads((DIRECTORY / filename).read_text())
        for identifier, description in entries.items():
            if identifier in result or not isinstance(description, str) or len(description.strip()) < 20:
                raise ValueError(f"Invalid or duplicate description: {identifier}")
            result[identifier] = description
    if len(result) != EXPECTED_COUNT:
        raise ValueError("Every tool must have one original description")
    if len(set(result.values())) != EXPECTED_COUNT:
        raise ValueError("Each tool must have its own description")
    return result


def render_explained(rows):
    """Render the static, script-free list using the existing exact markup."""
    categories = sorted({row["category"] for row in rows})
    grouped = {
        category: sorted(
            (row for row in rows if row["category"] == category),
            key=lambda row: row["name"].lower(),
        )
        for category in categories
    }
    lines = [
        '<!doctype html><html lang="en"><head><meta charset="utf-8">'
        '<meta name="viewport" content="width=device-width,initial-scale=1">'
        '<title>All tools explained · Polymath</title>'
        '<link rel="stylesheet" href="style.css"></head><body>'
        '<main class="full-list-page"><header class="page-heading"><div>'
        '<h1>All 548 tools, explained.</h1>'
        '<p>What each tool is for. Choose what you want in the selector.</p>'
        '</div><a class="button primary" href="index.html">Keep / Reject tools</a>'
        '</header><nav class="bulk-actions" aria-label="Jump to category">'
    ]
    for category in categories:
        lines.append(
            f'<a class="button" href="#{escape(category.lower())}">'
            f'{escape(category)} · {len(grouped[category])}</a>'
        )
    lines.append(
        '</nav><p class="quiet">Descriptions explain the intended functions. '
        'This catalogue does not indicate which tools are already implemented.</p>'
    )
    for category in categories:
        lines.append(
            f'<section id="{escape(category.lower())}" class="explained-section">'
            f'<h2>{escape(category)} <span class="quiet">'
            f'{len(grouped[category])} tools</span></h2><dl class="explained-list">'
        )
        for row in grouped[category]:
            lines.append(
                f'<div><dt>{escape(row["name"])}</dt>'
                f'<dd>{escape(row["description"])}</dd></div>'
            )
        lines.append('</dl></section>')
    lines.append('</main></body></html>')
    return "\n".join(lines)



def generate():
    descriptions = load_descriptions()
    raw = SOURCE.read_bytes()
    source = json.loads(raw)
    metadata = source["metadata"]
    tools = source["tools"]
    if metadata["unique_tools"] != EXPECTED_COUNT or len(tools) != EXPECTED_COUNT:
        raise ValueError("Frozen inventory must contain exactly 548 tools")
    categories = metadata["categories"]
    labels = {category["id"]: category["name"] for category in categories}
    if len(labels) != len(categories):
        raise ValueError("Frozen primary category definitions changed")
    seen = set()
    rows = []
    counts = Counter()
    for tool in tools:
        identifier, name, category = tool["id"], tool["name"], tool["primary_category"]
        if not isinstance(identifier, str) or not identifier or identifier in seen:
            raise ValueError("Missing or duplicate tool ID")
        if not isinstance(name, str) or not name:
            raise ValueError("Missing tool name")
        if category not in labels:
            raise ValueError("Unknown primary category")
        seen.add(identifier)
        counts[category] += 1
        rows.append({
            "id": identifier,
            "name": name,
            "category": labels[category],
            "description": descriptions[identifier],
        })
    if seen != set(descriptions):
        raise ValueError("Description IDs must match the entire frozen inventory")
    expected = {category["id"]: category["unique_primary_count"] for category in categories}
    if dict(counts) != expected:
        raise ValueError("Primary category counts differ from frozen metadata")
    # A standalone JS file needs no HTML escaping, but these escapes also make
    # accidental inline embedding safe without changing any parsed string.
    data = json.dumps(rows, ensure_ascii=False, indent=2)
    data = data.replace("<", "\\u003c").replace("\u2028", "\\u2028").replace("\u2029", "\\u2029")
    digest = hashlib.sha256(raw).hexdigest()
    text = (
        "// Generated by generate_catalogue.py; do not edit by hand.\n"
        "// Source: docs/research/jellykit/catalogue.json\n"
        f"// Source SHA256: {digest}\n"
        "// Descriptions explain intended functions, not implementation status; exact names are unchanged.\n"
        "window.TOOL_CATALOGUE = " + data + ";\n"
    )
    return {
        OUTPUT: text,
        EXPLAINED_OUTPUT: render_explained(rows),
    }, {labels[key]: counts[key] for key in sorted(counts)}, digest


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="Verify deterministic output without writing")
    args = parser.parse_args()
    outputs, counts, source_hash = generate()
    for path, text in outputs.items():
        if args.check:
            if not path.is_file() or path.read_bytes() != text.encode("utf-8"):
                raise ValueError(f"{path.name} is absent or stale; run generate_catalogue.py")
        else:
            path.write_text(text, encoding="utf-8", newline="\n")
    print(json.dumps({
        "status": "verified" if args.check else "generated",
        "tools": EXPECTED_COUNT,
        "uniqueIds": EXPECTED_COUNT,
        "categoryCounts": counts,
        "sourceSha256": source_hash,
        "outputSha256": hashlib.sha256(outputs[OUTPUT].encode("utf-8")).hexdigest(),
        "explainedOutputSha256": hashlib.sha256(outputs[EXPLAINED_OUTPUT].encode("utf-8")).hexdigest(),
    }, ensure_ascii=False, sort_keys=True))


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, KeyError, TypeError) as error:
        print(f"Catalogue generation failed: {error}", file=sys.stderr)
        raise SystemExit(1)
