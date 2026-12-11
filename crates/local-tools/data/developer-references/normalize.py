#!/usr/bin/env python3
"""Rebuild offline reference arrays from retained registry facts and original notes.

No requests, external packages, input execution or machine MIME database access.
Run from any directory. Review provenance when deliberately refreshing snapshots.
"""
import json
from pathlib import Path
import xml.etree.ElementTree as ET

ROOT = Path(__file__).resolve().parent
NS = {"i": "http://www.iana.org/assignments"}


def text(record, name):
    return record.findtext("i:" + name, default="", namespaces=NS).strip()


def references(record):
    found = []
    for ref in record.findall("i:xref", NS):
        kind, data = ref.get("type"), ref.get("data", "")
        if kind == "rfc":
            url = "https://www.rfc-editor.org/rfc/" + data + ".html"
            if ref.get("section"):
                url += "#section-" + ref.get("section")
        elif kind == "uri":
            url = data
        elif kind == "draft":
            url = "https://datatracker.ietf.org/doc/" + data + "/"
        else:
            continue
        if url.startswith(("https://", "http://")) and url not in found:
            found.append(url)
    return found


def write(name, value):
    (ROOT / name).write_text(json.dumps(value, ensure_ascii=False, indent=2) + "\n")


supplements = json.loads((ROOT / "supplements.json").read_text())
status = []
for row in ET.parse(ROOT / "http-status-codes.xml").findall(".//i:record", NS):
    value, phrase = text(row, "value"), text(row, "description")
    if not value.isdigit() or phrase == "Unassigned":
        continue
    lifecycle = ("unused" if phrase == "(Unused)" else
                 "obsolete" if "OBSOLETED" in phrase else
                 "temporary" if "TEMPORARY" in phrase else "assigned")
    description, usage = supplements["httpStatus"][value]
    status.append(dict(code=int(value), phrase=phrase, description=description,
                       usage=usage, status=lifecycle, references=references(row)))
write("http-status.json", status)

headers = {}
for row in ET.parse(ROOT / "http-fields.xml").findall(".//i:record", NS):
    name = text(row, "value")
    headers[name.lower()] = dict(name=name, status=text(row, "status"),
                                structuredType=text(row, "structured"),
                                direction="Unspecified", category="Registry",
                                description="Registered HTTP field; consult its linked specification for semantics.",
                                example="", references=references(row))
for name, direction, category, description, example, ref in supplements["headers"]:
    row = headers.setdefault(name.lower(), dict(name=name,
        status="proposed" if name == "Idempotency-Key" else "unregistered convention",
        structuredType="", references=[]))
    row.update(direction=direction, category=category, description=description, example=example)
    if ref and ref not in row["references"]:
        row["references"].append(ref)
write("http-headers.json", sorted(headers.values(), key=lambda x: x["name"].lower()))

media = {}
for group in ET.parse(ROOT / "media-types.xml").findall("i:registry", NS):
    for row in group.findall("i:record", NS):
        name = text(row, "file") or group.get("id", "") + "/" + text(row, "name")
        if "/" not in name or not text(row, "name"):
            continue
        media[name.lower()] = dict(type=name, extensions=[], source="IANA",
            references=references(row) + ["https://www.iana.org/assignments/media-types/" + name])
for name, entry in json.loads((ROOT / "mime-db.json").read_text()).items():
    # mime-db records where it originally saw an association; that attribution
    # does not prove membership in this separately downloaded IANA snapshot.
    upstream_source = entry.get("source")
    source = ("mime-db (reported source: " + upstream_source + ")"
              if upstream_source else "mime-db")
    row = media.setdefault(name, dict(type=name, extensions=[],
                                     source=source, references=[]))
    row["extensions"] = entry.get("extensions", [])
    for key in ("compressible", "charset"):
        if key in entry:
            row[key] = entry[key]
# One factual association absent from mime-db, checked in CPython v3.13.0.
media["text/x-python"] = dict(type="text/x-python", extensions=["py"],
    source="Polymath convention", references=[
        "https://raw.githubusercontent.com/python/cpython/v3.13.0/Lib/mimetypes.py"])
for row in media.values():
    row["description"] = supplements["mimeDescriptions"].get(row["type"],
        "Media type registered with IANA." if row["source"] == "IANA" else
        "Media type listed by " + row["source"] + ".")
write("mime-types.json", sorted(media.values(), key=lambda x: x["type"].lower()))
print(json.dumps(dict(httpStatuses=len(status), httpHeaders=len(headers), mediaTypes=len(media))))
