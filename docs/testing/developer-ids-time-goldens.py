#!/usr/bin/env python3
"""Independent identifier/regex/time fixtures. Never calls Polymath or Rust.

Regex expectations below were produced by standard ECMAScript RegExp in an
isolated background Chromium page, using original synthetic test inputs.
Timestamp calculations use Python integer arithmetic, datetime and zoneinfo.
Random generation is checked structurally, not against an observed random value.
"""
import calendar
from datetime import datetime, timedelta, timezone
from decimal import Decimal
import hashlib
import json
from pathlib import Path
import uuid
from zoneinfo import ZoneInfo

ROOT = Path(__file__).resolve().parents[2]
MANIFEST = ROOT / "docs/testing/developer-ids-time-sources.json"
OUTPUT = ROOT / "docs/testing/utilities-developer-ids-time.json"
REGEX_ORACLE = json.loads(r'''{"engine":"Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/158.0.0.0 Safari/537.36","method":"Independent ECMAScript RegExp in isolated background page; no application or reference output used","results":[{"name":"pattern 1 Email address positive","input":"ada@example.com","pattern":"[\\w.+-]+@[\\w-]+\\.[\\w.-]+","flags":"g","replace":false,"replacement":"","count":1,"matches":[{"start":0,"end":15,"text":"ada@example.com","textLossless":true,"captures":[],"groups":{}}],"replacementResult":null,"literal":"/[\\w.+-]+@[\\w-]+\\.[\\w.-]+/g"},{"name":"pattern 1 Email address negative","input":"not-an-email","pattern":"[\\w.+-]+@[\\w-]+\\.[\\w.-]+","flags":"g","replace":false,"replacement":"","count":0,"matches":[],"replacementResult":null,"literal":"/[\\w.+-]+@[\\w-]+\\.[\\w.-]+/g"},{"name":"pattern 2 URL positive","input":"https://example.com/docs","pattern":"https?:\\/\\/[^\\s/$.?#].[^\\s]*","flags":"gi","replace":false,"replacement":"","count":1,"matches":[{"start":0,"end":24,"text":"https://example.com/docs","textLossless":true,"captures":[],"groups":{}}],"replacementResult":null,"literal":"/https?:\\/\\/[^\\s/$.?#].[^\\s]*/gi"},{"name":"pattern 2 URL negative","input":"example","pattern":"https?:\\/\\/[^\\s/$.?#].[^\\s]*","flags":"gi","replace":false,"replacement":"","count":0,"matches":[],"replacementResult":null,"literal":"/https?:\\/\\/[^\\s/$.?#].[^\\s]*/gi"},{"name":"pattern 3 Phone (international) positive","input":"+1 212 555 0199","pattern":"\\+?\\d{1,3}[\\s.-]?\\(?\\d{2,4}\\)?[\\s.-]?\\d{3,4}[\\s.-]?\\d{3,4}","flags":"g","replace":false,"replacement":"","count":1,"matches":[{"start":0,"end":15,"text":"+1 212 555 0199","textLossless":true,"captures":[],"groups":{}}],"replacementResult":null,"literal":"/\\+?\\d{1,3}[\\s.-]?\\(?\\d{2,4}\\)?[\\s.-]?\\d{3,4}[\\s.-]?\\d{3,4}/g"},{"name":"pattern 3 Phone (international) negative","input":"123","pattern":"\\+?\\d{1,3}[\\s.-]?\\(?\\d{2,4}\\)?[\\s.-]?\\d{3,4}[\\s.-]?\\d{3,4}","flags":"g","replace":false,"replacement":"","count":0,"matches":[],"replacementResult":null,"literal":"/\\+?\\d{1,3}[\\s.-]?\\(?\\d{2,4}\\)?[\\s.-]?\\d{3,4}[\\s.-]?\\d{3,4}/g"},{"name":"pattern 4 ISO date (YYYY-MM-DD) positive","input":"2024-02-29","pattern":"\\b(\\d{4})-(0[1-9]|1[0-2])-(0[1-9]|[12]\\d|3[01])\\b","flags":"g","replace":false,"replacement":"","count":1,"matches":[{"start":0,"end":10,"text":"2024-02-29","textLossless":true,"captures":[{"index":1,"text":"2024","textLossless":true,"start":0,"end":4},{"index":2,"text":"02","textLossless":true,"start":5,"end":7},{"index":3,"text":"29","textLossless":true,"start":8,"end":10}],"groups":{}}],"replacementResult":null,"literal":"/\\b(\\d{4})-(0[1-9]|1[0-2])-(0[1-9]|[12]\\d|3[01])\\b/g"},{"name":"pattern 4 ISO date (YYYY-MM-DD) negative","input":"2024-13-32","pattern":"\\b(\\d{4})-(0[1-9]|1[0-2])-(0[1-9]|[12]\\d|3[01])\\b","flags":"g","replace":false,"replacement":"","count":0,"matches":[],"replacementResult":null,"literal":"/\\b(\\d{4})-(0[1-9]|1[0-2])-(0[1-9]|[12]\\d|3[01])\\b/g"},{"name":"pattern 5 Time (24h HH:MM) positive","input":"23:59","pattern":"\\b([01]\\d|2[0-3]):([0-5]\\d)\\b","flags":"g","replace":false,"replacement":"","count":1,"matches":[{"start":0,"end":5,"text":"23:59","textLossless":true,"captures":[{"index":1,"text":"23","textLossless":true,"start":0,"end":2},{"index":2,"text":"59","textLossless":true,"start":3,"end":5}],"groups":{}}],"replacementResult":null,"literal":"/\\b([01]\\d|2[0-3]):([0-5]\\d)\\b/g"},{"name":"pattern 5 Time (24h HH:MM) negative","input":"24:60","pattern":"\\b([01]\\d|2[0-3]):([0-5]\\d)\\b","flags":"g","replace":false,"replacement":"","count":0,"matches":[],"replacementResult":null,"literal":"/\\b([01]\\d|2[0-3]):([0-5]\\d)\\b/g"},{"name":"pattern 6 IPv4 address positive","input":"192.168.1.1","pattern":"\\b(?:(?:25[0-5]|2[0-4]\\d|1?\\d?\\d)\\.){3}(?:25[0-5]|2[0-4]\\d|1?\\d?\\d)\\b","flags":"g","replace":false,"replacement":"","count":1,"matches":[{"start":0,"end":11,"text":"192.168.1.1","textLossless":true,"captures":[],"groups":{}}],"replacementResult":null,"literal":"/\\b(?:(?:25[0-5]|2[0-4]\\d|1?\\d?\\d)\\.){3}(?:25[0-5]|2[0-4]\\d|1?\\d?\\d)\\b/g"},{"name":"pattern 6 IPv4 address negative","input":"999.999.999.999","pattern":"\\b(?:(?:25[0-5]|2[0-4]\\d|1?\\d?\\d)\\.){3}(?:25[0-5]|2[0-4]\\d|1?\\d?\\d)\\b","flags":"g","replace":false,"replacement":"","count":0,"matches":[],"replacementResult":null,"literal":"/\\b(?:(?:25[0-5]|2[0-4]\\d|1?\\d?\\d)\\.){3}(?:25[0-5]|2[0-4]\\d|1?\\d?\\d)\\b/g"},{"name":"pattern 7 Hex color positive","input":"#a1B2c3","pattern":"#(?:[0-9a-fA-F]{3}){1,2}\\b","flags":"g","replace":false,"replacement":"","count":1,"matches":[{"start":0,"end":7,"text":"#a1B2c3","textLossless":true,"captures":[],"groups":{}}],"replacementResult":null,"literal":"/#(?:[0-9a-fA-F]{3}){1,2}\\b/g"},{"name":"pattern 7 Hex color negative","input":"#zzzzzz","pattern":"#(?:[0-9a-fA-F]{3}){1,2}\\b","flags":"g","replace":false,"replacement":"","count":0,"matches":[],"replacementResult":null,"literal":"/#(?:[0-9a-fA-F]{3}){1,2}\\b/g"},{"name":"pattern 8 UUID positive","input":"550e8400-e29b-41d4-a716-446655440000","pattern":"\\b[0-9a-f]{8}-[0-9a-f]{4}-[1-8][0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}\\b","flags":"gi","replace":false,"replacement":"","count":1,"matches":[{"start":0,"end":36,"text":"550e8400-e29b-41d4-a716-446655440000","textLossless":true,"captures":[],"groups":{}}],"replacementResult":null,"literal":"/\\b[0-9a-f]{8}-[0-9a-f]{4}-[1-8][0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}\\b/gi"},{"name":"pattern 8 UUID negative","input":"not-a-uuid","pattern":"\\b[0-9a-f]{8}-[0-9a-f]{4}-[1-8][0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}\\b","flags":"gi","replace":false,"replacement":"","count":0,"matches":[],"replacementResult":null,"literal":"/\\b[0-9a-f]{8}-[0-9a-f]{4}-[1-8][0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}\\b/gi"},{"name":"pattern 9 Slug positive","input":"native-tool-42","pattern":"^[a-z0-9]+(?:-[a-z0-9]+)*$","flags":"gm","replace":false,"replacement":"","count":1,"matches":[{"start":0,"end":14,"text":"native-tool-42","textLossless":true,"captures":[],"groups":{}}],"replacementResult":null,"literal":"/^[a-z0-9]+(?:-[a-z0-9]+)*$/gm"},{"name":"pattern 9 Slug negative","input":"Bad_slug","pattern":"^[a-z0-9]+(?:-[a-z0-9]+)*$","flags":"gm","replace":false,"replacement":"","count":0,"matches":[],"replacementResult":null,"literal":"/^[a-z0-9]+(?:-[a-z0-9]+)*$/gm"},{"name":"pattern 10 Strong password positive","input":"StrongPass12!","pattern":"^(?=.*[a-z])(?=.*[A-Z])(?=.*\\d)(?=.*[^\\w\\s]).{12,}$","flags":"gm","replace":false,"replacement":"","count":1,"matches":[{"start":0,"end":13,"text":"StrongPass12!","textLossless":true,"captures":[],"groups":{}}],"replacementResult":null,"literal":"/^(?=.*[a-z])(?=.*[A-Z])(?=.*\\d)(?=.*[^\\w\\s]).{12,}$/gm"},{"name":"pattern 10 Strong password negative","input":"short","pattern":"^(?=.*[a-z])(?=.*[A-Z])(?=.*\\d)(?=.*[^\\w\\s]).{12,}$","flags":"gm","replace":false,"replacement":"","count":0,"matches":[],"replacementResult":null,"literal":"/^(?=.*[a-z])(?=.*[A-Z])(?=.*\\d)(?=.*[^\\w\\s]).{12,}$/gm"},{"name":"pattern 11 Hashtag positive","input":"#café_42","pattern":"(?<![\\w#])#[\\p{L}\\p{N}_]+","flags":"gu","replace":false,"replacement":"","count":1,"matches":[{"start":0,"end":8,"text":"#café_42","textLossless":true,"captures":[],"groups":{}}],"replacementResult":null,"literal":"/(?<![\\w#])#[\\p{L}\\p{N}_]+/gu"},{"name":"pattern 11 Hashtag negative","input":"word#tag","pattern":"(?<![\\w#])#[\\p{L}\\p{N}_]+","flags":"gu","replace":false,"replacement":"","count":0,"matches":[],"replacementResult":null,"literal":"/(?<![\\w#])#[\\p{L}\\p{N}_]+/gu"},{"name":"pattern 12 Duplicate words positive","input":"same SAME","pattern":"\\b(\\w+)\\s+\\1\\b","flags":"gi","replace":false,"replacement":"","count":1,"matches":[{"start":0,"end":9,"text":"same SAME","textLossless":true,"captures":[{"index":1,"text":"same","textLossless":true,"start":0,"end":4}],"groups":{}}],"replacementResult":null,"literal":"/\\b(\\w+)\\s+\\1\\b/gi"},{"name":"pattern 12 Duplicate words negative","input":"one two","pattern":"\\b(\\w+)\\s+\\1\\b","flags":"gi","replace":false,"replacement":"","count":0,"matches":[],"replacementResult":null,"literal":"/\\b(\\w+)\\s+\\1\\b/gi"},{"name":"pattern 13 Trailing whitespace positive","input":"line \t","pattern":"[ \\t]+$","flags":"gm","replace":false,"replacement":"","count":1,"matches":[{"start":4,"end":6,"text":" \t","textLossless":true,"captures":[],"groups":{}}],"replacementResult":null,"literal":"/[ \\t]+$/gm"},{"name":"pattern 13 Trailing whitespace negative","input":"line","pattern":"[ \\t]+$","flags":"gm","replace":false,"replacement":"","count":0,"matches":[],"replacementResult":null,"literal":"/[ \\t]+$/gm"},{"name":"pattern 14 HTML tag positive","input":"<section id=\"x\">","pattern":"<\\/?([a-z][a-z0-9]*)\\b[^>]*>","flags":"gi","replace":false,"replacement":"","count":1,"matches":[{"start":0,"end":16,"text":"<section id=\"x\">","textLossless":true,"captures":[{"index":1,"text":"section","textLossless":true,"start":1,"end":8}],"groups":{}}],"replacementResult":null,"literal":"/<\\/?([a-z][a-z0-9]*)\\b[^>]*>/gi"},{"name":"pattern 14 HTML tag negative","input":"plain text","pattern":"<\\/?([a-z][a-z0-9]*)\\b[^>]*>","flags":"gi","replace":false,"replacement":"","count":0,"matches":[],"replacementResult":null,"literal":"/<\\/?([a-z][a-z0-9]*)\\b[^>]*>/gi"},{"name":"pattern 15 Semantic version positive","input":"v1.2.3-beta.1","pattern":"\\bv?(0|[1-9]\\d*)\\.(0|[1-9]\\d*)\\.(0|[1-9]\\d*)(?:-([\\w.-]+))?\\b","flags":"g","replace":false,"replacement":"","count":1,"matches":[{"start":0,"end":13,"text":"v1.2.3-beta.1","textLossless":true,"captures":[{"index":1,"text":"1","textLossless":true,"start":1,"end":2},{"index":2,"text":"2","textLossless":true,"start":3,"end":4},{"index":3,"text":"3","textLossless":true,"start":5,"end":6},{"index":4,"text":"beta.1","textLossless":true,"start":7,"end":13}],"groups":{}}],"replacementResult":null,"literal":"/\\bv?(0|[1-9]\\d*)\\.(0|[1-9]\\d*)\\.(0|[1-9]\\d*)(?:-([\\w.-]+))?\\b/g"},{"name":"pattern 15 Semantic version negative","input":"version one","pattern":"\\bv?(0|[1-9]\\d*)\\.(0|[1-9]\\d*)\\.(0|[1-9]\\d*)(?:-([\\w.-]+))?\\b","flags":"g","replace":false,"replacement":"","count":0,"matches":[],"replacementResult":null,"literal":"/\\bv?(0|[1-9]\\d*)\\.(0|[1-9]\\d*)\\.(0|[1-9]\\d*)(?:-([\\w.-]+))?\\b/g"},{"name":"pattern 16 Credit card (digits) positive","input":"4111 1111 1111 1111","pattern":"\\b(?:\\d[ -]?){13,16}\\b","flags":"g","replace":false,"replacement":"","count":1,"matches":[{"start":0,"end":19,"text":"4111 1111 1111 1111","textLossless":true,"captures":[],"groups":{}}],"replacementResult":null,"literal":"/\\b(?:\\d[ -]?){13,16}\\b/g"},{"name":"pattern 16 Credit card (digits) negative","input":"12345","pattern":"\\b(?:\\d[ -]?){13,16}\\b","flags":"g","replace":false,"replacement":"","count":0,"matches":[],"replacementResult":null,"literal":"/\\b(?:\\d[ -]?){13,16}\\b/g"},{"name":"named and unmatched captures","input":"a ab","pattern":"(?<letter>a)(b)?","flags":"g","replace":true,"replacement":"[$1][$2][$<letter>][$$][$&]","count":2,"matches":[{"start":0,"end":1,"text":"a","textLossless":true,"captures":[{"index":1,"text":"a","textLossless":true,"start":0,"end":1},{"index":2,"text":null,"textLossless":true}],"groups":{"letter":{"text":"a","textLossless":true,"start":0,"end":1}}},{"start":2,"end":4,"text":"ab","textLossless":true,"captures":[{"index":1,"text":"a","textLossless":true,"start":2,"end":3},{"index":2,"text":"b","textLossless":true,"start":3,"end":4}],"groups":{"letter":{"text":"a","textLossless":true,"start":2,"end":3}}}],"replacementResult":{"text":"[a][][a][$][a] [a][b][a][$][ab]","textLossless":true},"literal":"/(?<letter>a)(b)?/g"},{"name":"replacement prefix suffix","input":"xay","pattern":"(a)","flags":"g","replace":true,"replacement":"$`|$&|$'|$$|$1","count":1,"matches":[{"start":1,"end":2,"text":"a","textLossless":true,"captures":[{"index":1,"text":"a","textLossless":true,"start":1,"end":2}],"groups":{}}],"replacementResult":{"text":"xx|a|y|$|ay","textLossless":true},"literal":"/(a)/g"},{"name":"delete matches","input":"a-b-a","pattern":"a","flags":"g","replace":true,"replacement":"","count":2,"matches":[{"start":0,"end":1,"text":"a","textLossless":true,"captures":[],"groups":{}},{"start":4,"end":5,"text":"a","textLossless":true,"captures":[],"groups":{}}],"replacementResult":{"text":"-b-","textLossless":true},"literal":"/a/g"},{"name":"first match without global","input":"a a","pattern":"a","flags":"","replace":false,"replacement":"","count":1,"matches":[{"start":0,"end":1,"text":"a","textLossless":true,"captures":[],"groups":{}}],"replacementResult":null,"literal":"/a/"},{"name":"sticky stops at first mismatch","input":"aa ba","pattern":"a","flags":"gy","replace":false,"replacement":"","count":2,"matches":[{"start":0,"end":1,"text":"a","textLossless":true,"captures":[],"groups":{}},{"start":1,"end":2,"text":"a","textLossless":true,"captures":[],"groups":{}}],"replacementResult":null,"literal":"/a/gy"},{"name":"sticky requires index zero","input":" ba","pattern":"a","flags":"y","replace":false,"replacement":"","count":0,"matches":[],"replacementResult":null,"literal":"/a/y"},{"name":"multiline anchors","input":"a\nb\na","pattern":"^a$","flags":"gm","replace":false,"replacement":"","count":2,"matches":[{"start":0,"end":1,"text":"a","textLossless":true,"captures":[],"groups":{}},{"start":4,"end":5,"text":"a","textLossless":true,"captures":[],"groups":{}}],"replacementResult":null,"literal":"/^a$/gm"},{"name":"dotall newline","input":"a\nb","pattern":".","flags":"gs","replace":false,"replacement":"","count":3,"matches":[{"start":0,"end":1,"text":"a","textLossless":true,"captures":[],"groups":{}},{"start":1,"end":2,"text":"\n","textLossless":true,"captures":[],"groups":{}},{"start":2,"end":3,"text":"b","textLossless":true,"captures":[],"groups":{}}],"replacementResult":null,"literal":"/./gs"},{"name":"Unicode code point","input":"😀x","pattern":".","flags":"gu","replace":false,"replacement":"","count":2,"matches":[{"start":0,"end":2,"text":"😀","textLossless":true,"captures":[],"groups":{}},{"start":2,"end":3,"text":"x","textLossless":true,"captures":[],"groups":{}}],"replacementResult":null,"literal":"/./gu"},{"name":"UTF16 surrogate halves","input":"😀x","pattern":".","flags":"g","replace":true,"replacement":"[$&]","count":3,"matches":[{"start":0,"end":1,"text":"�","textLossless":false,"utf16":[55357],"captures":[],"groups":{}},{"start":1,"end":2,"text":"�","textLossless":false,"utf16":[56832],"captures":[],"groups":{}},{"start":2,"end":3,"text":"x","textLossless":true,"captures":[],"groups":{}}],"replacementResult":{"text":"[�][�][x]","textLossless":false,"utf16":[91,55357,93,91,56832,93,91,120,93]},"literal":"/./g"},{"name":"zero width advances Unicode","input":"😀x","pattern":"(?=.)","flags":"gu","replace":false,"replacement":"","count":2,"matches":[{"start":0,"end":0,"text":"","textLossless":true,"captures":[],"groups":{}},{"start":2,"end":2,"text":"","textLossless":true,"captures":[],"groups":{}}],"replacementResult":null,"literal":"/(?=.)/gu"},{"name":"lookbehind custom","input":"xab yab","pattern":"(?<=x)ab","flags":"g","replace":false,"replacement":"","count":1,"matches":[{"start":1,"end":3,"text":"ab","textLossless":true,"captures":[],"groups":{}}],"replacementResult":null,"literal":"/(?<=x)ab/g"},{"name":"unmatched capture before supplementary codepoint","input":"😀b","pattern":"(a)?(b)","flags":"g","replace":false,"replacement":"","count":1,"matches":[{"start":2,"end":3,"text":"b","textLossless":true,"captures":[{"index":1,"text":null,"textLossless":true},{"index":2,"text":"b","textLossless":true,"start":2,"end":3}],"groups":{}}],"replacementResult":null,"literal":"/(a)?(b)/g"},{"name":"escaped literal serialization","input":"a/b\na/b","pattern":"a/b","flags":"g","replace":false,"replacement":"","count":2,"matches":[{"start":0,"end":3,"text":"a/b","textLossless":true,"captures":[],"groups":{}},{"start":4,"end":7,"text":"a/b","textLossless":true,"captures":[],"groups":{}}],"replacementResult":null,"literal":"/a\\/b/g"},{"name":"literal bare slash","pattern":"/","input":"/","flags":"g","replace":false,"replacement":"","count":1,"matches":[{"start":0,"end":1,"text":"/","textLossless":true,"captures":[],"groups":{}}],"replacementResult":null,"literal":"/\\//g"},{"name":"literal escaped slash","pattern":"\\/","input":"/","flags":"g","replace":false,"replacement":"","count":1,"matches":[{"start":0,"end":1,"text":"/","textLossless":true,"captures":[],"groups":{}}],"replacementResult":null,"literal":"/\\//g"},{"name":"literal slash in class","pattern":"[a/]","input":"/a","flags":"g","replace":false,"replacement":"","count":2,"matches":[{"start":0,"end":1,"text":"/","textLossless":true,"captures":[],"groups":{}},{"start":1,"end":2,"text":"a","textLossless":true,"captures":[],"groups":{}}],"replacementResult":null,"literal":"/[a/]/g"},{"name":"literal slash-only class","pattern":"[/]","input":"/","flags":"g","replace":false,"replacement":"","count":1,"matches":[{"start":0,"end":1,"text":"/","textLossless":true,"captures":[],"groups":{}}],"replacementResult":null,"literal":"/[/]/g"},{"name":"literal even backslashes then slash","pattern":"\\\\/","input":"\\/","flags":"g","replace":false,"replacement":"","count":1,"matches":[{"start":0,"end":2,"text":"\\/","textLossless":true,"captures":[],"groups":{}}],"replacementResult":null,"literal":"/\\\\\\//g"},{"name":"literal odd backslashes then slash","pattern":"\\\\\\/","input":"\\/","flags":"g","replace":false,"replacement":"","count":1,"matches":[{"start":0,"end":2,"text":"\\/","textLossless":true,"captures":[],"groups":{}}],"replacementResult":null,"literal":"/\\\\\\//g"},{"name":"literal raw line feed","pattern":"line\nbreak","input":"line\nbreak","flags":"g","replace":false,"replacement":"","count":1,"matches":[{"start":0,"end":10,"text":"line\nbreak","textLossless":true,"captures":[],"groups":{}}],"replacementResult":null,"literal":"/line\\nbreak/g"},{"name":"literal escaped line feed","pattern":"\\\n","input":"\n","flags":"g","replace":false,"replacement":"","count":1,"matches":[{"start":0,"end":1,"text":"\n","textLossless":true,"captures":[],"groups":{}}],"replacementResult":null,"literal":"/\\n/g"},{"name":"literal raw carriage return","pattern":"\r","input":"\r","flags":"g","replace":false,"replacement":"","count":1,"matches":[{"start":0,"end":1,"text":"\r","textLossless":true,"captures":[],"groups":{}}],"replacementResult":null,"literal":"/\\r/g"},{"name":"literal Unicode line separator","pattern":" ","input":" ","flags":"g","replace":false,"replacement":"","count":1,"matches":[{"start":0,"end":1,"text":" ","textLossless":true,"captures":[],"groups":{}}],"replacementResult":null,"literal":"/\\u2028/g"},{"name":"literal escaped Unicode paragraph separator","pattern":"\\ ","input":" ","flags":"g","replace":false,"replacement":"","count":1,"matches":[{"start":0,"end":1,"text":" ","textLossless":true,"captures":[],"groups":{}}],"replacementResult":null,"literal":"/\\u2029/g"},{"name":"literal escaped bracket and slash in class","pattern":"[/\\]]","input":"/]","flags":"g","replace":false,"replacement":"","count":2,"matches":[{"start":0,"end":1,"text":"/","textLossless":true,"captures":[],"groups":{}},{"start":1,"end":2,"text":"]","textLossless":true,"captures":[],"groups":{}}],"replacementResult":null,"literal":"/[/\\]]/g"}]}''')

cases = []
invalid = []


def fields(name, tool, input_text, parameters, expected):
    cases.append({"name": name, "id": tool, "input": input_text,
                  "parameters": parameters, "expectedExtension": "json",
                  "expected": {"type": "json_fields", "fields": expected}})


def reject(name, tool, input_text, parameters):
    invalid.append({"name": name, "id": tool, "input": input_text, "parameters": parameters})


def identifier(name, mode="Nano ID", count=3, length=21, uppercase=False,
               hyphens=True, braces=False, reference=None):
    p = {"action": "Generate", "mode": mode, "count": str(count), "length": str(length),
         "uppercase": "Yes" if uppercase else "No", "hyphens": "Yes" if hyphens else "No",
         "braces": "Yes" if braces else "No"}
    expected = {"mode": mode, "count": count, "length": length, "uppercase": uppercase,
                "hyphens": hyphens, "braces": braces}
    if reference is not None:
        p["reference"] = reference
        expected["reference"] = reference
        reference_date = datetime.fromisoformat(reference.replace("Z", "+00:00"))
        expected["unixMilliseconds"] = str(calendar.timegm(reference_date.utctimetuple()) * 1000
                                           + reference_date.microsecond // 1000)
    cases.append({"name": name, "id": "nanoid-generator", "input": "", "parameters": p,
                  "expectedExtension": "json", "expected": {"type": "identifier_batch", "fields": expected}})


identifier("Nano generation for native workflow", count=3)
identifier("Shortest declared Nano ID", count=4, length=4)
identifier("Longest declared Nano ID", count=2, length=64)
identifier("UUID v4 canonical", mode="UUID v4")
identifier("UUID v4 uppercase compact braced", mode="UUID v4", uppercase=True, hyphens=False, braces=True)
identifier("UUID v4 lowercase hyphenated braced", mode="UUID v4", count=1, braces=True)
identifier("UUID v7 fixed reference", mode="UUID v7", reference="2026-12-12T12:34:56.789Z")
identifier("UUID v7 formatted reference", mode="UUID v7", uppercase=True, hyphens=False,
           braces=True, reference="1970-01-01T00:00:00Z")


def inspect(name, raw, canonical=None, version=None, variant=None, label=None, ns=None):
    e = {"/inspection/valid": canonical is not None, "/inspection/canonical": canonical}
    if canonical is not None:
        e.update({"/inspection/version": version, "/inspection/variant": variant,
                  "/inspection/versionLabel": label, "/inspection/timestamp": None,
                  "/inspection/unixMilliseconds": None})
        if ns is not None:
            e["/inspection/timestamp"] = instant(ns)[0]
            e["/inspection/unixMilliseconds"] = str(ns // 1_000_000)
    fields(name, "nanoid-generator", raw, {"action": "Inspect"}, e)


EPOCH = datetime(1970, 1, 1, tzinfo=timezone.utc)


def epoch_ns(value):
    if isinstance(value, int):
        return value
    normalized = value.replace("Z", "+00:00")
    # Fixture datetimes use microsecond precision here; separate integer ns cases
    # below independently exercise the remaining three digits.
    d = datetime.fromisoformat(normalized)
    delta = d.astimezone(timezone.utc) - EPOCH
    return ((delta.days * 86400 + delta.seconds) * 1_000_000 + delta.microseconds) * 1000


def instant(ns, zone="UTC"):
    seconds, fraction = divmod(ns, 1_000_000_000)
    d = (EPOCH + timedelta(seconds=seconds)).astimezone(ZoneInfo(zone))
    suffix = ("." + f"{fraction:09d}".rstrip("0")) if fraction else ""
    delta = d.utcoffset()
    offset_seconds = int(delta.total_seconds())
    sign = "+" if offset_seconds >= 0 else "-"
    hours, remainder = divmod(abs(offset_seconds), 3600)
    minutes, seconds_offset = divmod(remainder, 60)
    offset = f"{sign}{hours:02d}:{minutes:02d}"
    if seconds_offset:
        offset += f":{seconds_offset:02d}"
    stamp = d.strftime("%Y-%m-%dT%H:%M:%S") + suffix
    return stamp + ("Z" if zone == "UTC" else offset), d, stamp + offset, offset


for name, raw, canonical, version, variant in [
    ("UUID v4 inspection", "550e8400-e29b-41d4-a716-446655440000", "550e8400-e29b-41d4-a716-446655440000", 4, "RFC 9562"),
    ("Braced uppercase inspection", " {550E8400-E29B-41D4-A716-446655440000} ", "550e8400-e29b-41d4-a716-446655440000", 4, "RFC 9562"),
    ("NCS variant", "550e8400-e29b-41d4-0716-446655440000", "550e8400-e29b-41d4-0716-446655440000", 4, "NCS (legacy)"),
    ("Microsoft variant", "550e8400-e29b-41d4-c716-446655440000", "550e8400-e29b-41d4-c716-446655440000", 4, "Microsoft (legacy)"),
    ("Reserved variant", "550e8400-e29b-41d4-e716-446655440000", "550e8400-e29b-41d4-e716-446655440000", 4, "Reserved"),
]:
    inspect(name, raw, canonical, version, variant, f"v{version}")
inspect("Nil special case", "00000000-0000-0000-0000-000000000000",
        "00000000-0000-0000-0000-000000000000", None, "Nil", "Nil UUID")
inspect("Max special case", "ffffffff-ffff-ffff-ffff-ffffffffffff",
        "ffffffff-ffff-ffff-ffff-ffffffffffff", None, "Max", "Max UUID")
# RFC v1 epoch is 1582-10-15, offset 122192928000000000 units of 100 ns.
v1 = "550e8400-e29b-11d4-a716-446655440000"
inspect("UUID v1 timestamp", v1, v1, 1, "RFC 9562", "v1",
        (uuid.UUID(v1).time - 122192928000000000) * 100)
v7 = "01890f3e-7c00-7000-8000-000000000000"
inspect("UUID v7 timestamp", v7, v7, 7, "RFC 9562", "v7",
        int(v7.replace("-", "")[:12], 16) * 1_000_000)
v6 = "1ec9414c-232a-6b00-b3c8-9f6bdeced846"
digits = v6.replace("-", "")
ticks = (int(digits[:12], 16) << 12) | int(digits[13:16], 16)
inspect("UUID v6 reordered timestamp", v6, v6, 6, "RFC 9562", "v6",
        (ticks - 122192928000000000) * 100)
for raw in ["", "nope", "550e8400e29b41d4a716446655440000", "550e8400-e29b-41d4-a716-44665544000z"]:
    inspect("Inspector malformed " + repr(raw), raw)

# Exact semantic fields from an independent standard-JavaScript oracle.
for r in REGEX_ORACLE["results"]:
    e = {"/count": r["count"], "/truncated": False, "/offsetUnit": "UTF-16 code units",
         "/literal": r["literal"]}
    for i, match in enumerate(r["matches"]):
        base = f"/matches/{i}"
        for key in ("start", "end", "text", "textLossless", "utf16"):
            if key in match:
                e[base + "/" + key] = match[key]
        for j, capture in enumerate(match["captures"]):
            for key, value in capture.items():
                e[base + f"/captures/{j}/" + key] = value
        for group, capture in match["groups"].items():
            escaped = group.replace("~", "~0").replace("/", "~1")
            for key, value in capture.items():
                e[base + "/groups/" + escaped + "/" + key] = value
    if r["replacementResult"] is None:
        e["/replacement"] = None
    else:
        for key, value in r["replacementResult"].items():
            e["/replacement/" + key] = value
    fields(r["name"], "regex-library", r["input"],
           {"action": "Test", "pattern": r["pattern"], "flags": r["flags"],
            "replace": "Yes" if r["replace"] else "No", "replacement": r["replacement"]}, e)
fields("Complete regex catalogue", "regex-library", "", {"action": "Browse"},
       {"/count": 16})
fields("Empty regex is an input state", "regex-library", "abc", {"pattern": ""},
       {"/count": 0, "/truncated": False})
fields("Match count is visibly truncated", "regex-library", "a" * 5001,
       {"pattern": "a", "flags": "g"}, {"/count": 5000, "/truncated": True,
       "/matches/0/start": 0, "/matches/4999/end": 5000})

REFERENCE = "2026-12-12T00:00:00Z"


def time_case(name, input_text, ns, unit="Auto", zone="UTC", action="Convert",
              policy="Reject", zones="", reference=REFERENCE, relative=None):
    iso, _, _, _ = instant(ns)
    _, d, local, offset = instant(ns, zone)
    utc = (EPOCH + timedelta(seconds=ns // 1_000_000_000))
    iso_calendar = d.isocalendar()
    e = {"/nanoseconds": str(ns), "/microseconds": str(ns // 1000),
         "/milliseconds": str(ns // 1_000_000), "/seconds": str(ns // 1_000_000_000),
         "/iso": iso, "/local": local, "/dayOfYear": d.timetuple().tm_yday,
         "/isoWeek": iso_calendar.week, "/isoWeekYear": iso_calendar.year,
         "/rfc2822": utc.strftime("%a, %d %b %Y %H:%M:%S +0000"),
         "/tzdbVersion": "2026f",
         "/zones/0/timezone": zone, "/zones/0/local": local, "/zones/0/offset": offset}
    if relative is not None:
        e["/relative"] = relative
    fields(name, "timestamp-converter", input_text,
           {"action": action, "unit": unit, "timezone": zone, "zones": zones,
            "reference": reference, "disambiguation": policy}, e)


time_case("Timestamp native UTC example", "1700000000", 1700000000 * 10**9)
time_case("Epoch zero", "0", 0)
time_case("Negative fraction floors integer units", "-0.5", -500000000)
time_case("One nanosecond after epoch", "0.000000001", 1, "Seconds")
time_case("One nanosecond before epoch", "-1", -1, "Nanoseconds")
time_case("Exact large nanosecond input", "1700000000000000001", 1700000000000000001)
time_case("Exact microsecond fraction", "1700000000000000.001", 1700000000000000001, "Microseconds")
time_case("Exact millisecond fraction", "1700000000000.000001", 1700000000000000001, "Milliseconds")
time_case("Extra zero precision is exact", "1.0000000000", 10**9, "Seconds")
for value, expected_seconds in [("99999999999", 99999999999), ("100000000000", 100000000),
                                ("100000000000000", 100000000), ("100000000000000000", 100000000),
                                ("-100000000000", -100000000)]:
    time_case("Auto threshold " + value, value, expected_seconds * 10**9)
time_case("ISO nanoseconds retained", "2024-01-01T00:00:00.123456789Z",
          epoch_ns("2024-01-01T00:00:00Z") + 123456789)
time_case("Date-only is UTC despite local zone", "2024-01-01", epoch_ns("2024-01-01T00:00:00Z"),
          zone="Asia/Kolkata")
time_case("Unzoned datetime uses selected zone", "2024-01-01T00:00:00",
          epoch_ns("2023-12-31T18:30:00Z"), zone="Asia/Kolkata")
time_case("Local year and ISO week differ from UTC", "-1", -10**9, zone="Asia/Kolkata")
time_case("Leap day", "2024-02-29T12:34:56Z", epoch_ns("2024-02-29T12:34:56Z"))
time_case("ISO week belongs to previous year", "2021-01-01T12:00:00Z", epoch_ns("2021-01-01T12:00:00Z"))
time_case("Explicit offset", "2024-01-01T05:30:00+05:30", epoch_ns("2024-01-01T00:00:00Z"))
time_case("Frozen case-insensitive now", "NOW", epoch_ns(REFERENCE), relative="now")
time_case("Reverse UTC epoch", "1970-01-01T00:00:00", 0, action="Reverse")
time_case("Reverse Kolkata epoch wall time", "1970-01-01T00:00:00",
          -19800 * 10**9, zone="Asia/Kolkata", action="Reverse")
for wall in ["2026-03-08T02:30:00", "2026-11-01T01:30:00"]:
    civil = datetime.fromisoformat(wall)
    possible = sorted({epoch_ns(civil.replace(tzinfo=ZoneInfo("America/New_York"), fold=f).isoformat())
                       for f in (0, 1)})
    for policy, ns in [("Earlier", possible[0]), ("Later", possible[-1])]:
        time_case("DST " + wall + " " + policy, wall, ns, zone="America/New_York",
                  action="Reverse", policy=policy)
for delta, relative in [(1, "in 1 second"), (-1, "1 second ago"), (59, "in 59 seconds"),
                        (60, "in 1 minute"), (90, "in 2 minutes"), (-90, "1 minute ago"),
                        (3599, "in 60 minutes"), (3600, "in 1 hour"),
                        (86399, "in 24 hours"), (86400, "tomorrow"),
                        (604800, "next week"), (2592000, "next month"), (31536000, "next year")]:
    ns = epoch_ns(REFERENCE) + delta * 10**9
    time_case("Relative " + str(delta), instant(ns)[0], ns, relative=relative)
time_case("Ordered comparison zones", "0", 0, zone="Asia/Kolkata",
          zones="UTC,America/New_York,UTC")
cases[-1]["expected"]["fields"].update({
    "/zones/1/timezone": "UTC", "/zones/1/local": "1970-01-01T00:00:00+00:00",
    "/zones/2/timezone": "America/New_York", "/zones/2/local": "1969-12-31T19:00:00-05:00"})

for params in [{"length": "3"}, {"length": "65"}, {"length": "4.5"}, {"count": "0"},
               {"count": "10001"}, {"count": "2.5"}, {"mode": "bad"},
               {"action": "bad"}, {"mode": "UUID v7"},
               {"mode": "UUID v7", "reference": "1969-12-31T23:59:59Z"}]:
    reject("Invalid identifier options " + json.dumps(params), "nanoid-generator", "", params)
for ref in ["2016-12-31T23:59:60Z", "2024-01-01T00:00:00Z[UTC]"]:
    reject("Invalid UUID v7 reference " + ref, "nanoid-generator", "",
           {"mode": "UUID v7", "reference": ref})
reject("Oversized inspector", "nanoid-generator", "x" * 129, {"action": "Inspect"})
for params in [{"pattern": "["}, {"pattern": "a", "flags": "gg"}, {"pattern": "a", "flags": "d"},
               {"pattern": "a", "flags": "v"}, {"pattern": "a", "flags": "z"},
               {"pattern": "x" * 4097}, {"pattern": "a", "replacement": "x" * 4097}]:
    reject("Invalid regex options " + str(len(invalid)), "regex-library", "a", params)
reject("Oversized regex test text", "regex-library", "x" * 65537, {"pattern": "a"})
for value, changes in [
    ("", {}), ("nope", {}), ("2024-02-30", {}), ("1e3", {}), ("+1", {}),
    ("0.0000000001", {"unit": "Seconds"}), ("0.1", {"unit": "Nanoseconds"}),
    ("0", {"timezone": "Missing/Zone"}), ("0", {"zones": "Missing/Zone"}),
    ("0", {"reference": "not-a-date"}), ("0", {"unit": "bad"}),
    ("0", {"action": "bad"}), ("0", {"disambiguation": "bad"}),
    ("2026-03-08T02:30:00", {"action": "Reverse", "timezone": "America/New_York"}),
    ("2026-11-01T01:30:00", {"action": "Reverse", "timezone": "America/New_York"}),
    ("2024-01-01T00:00:00Z[UTC]", {}),
    ("2024-01-01T00:00:00Z", {"action": "Reverse"}),
    ("2024-01-01T00:00:00+05:30", {"action": "Reverse"}),
    ("2024-01-01T00:00:00[UTC]", {"action": "Reverse"}),
    ("2016-12-31T23:59:60Z", {}),
    ("2016-12-31T23:59:60", {"action": "Reverse"}),
    ("0", {"reference": "2016-12-31T23:59:60Z"}),
    ("0", {"reference": "2024-01-01T00:00:00Z[UTC]"}), ("x" * 513, {})]:
    params = {"reference": REFERENCE, "timezone": "UTC", "zones": ""}
    params.update(changes)
    reject("Invalid timestamp " + value[:45], "timestamp-converter", value, params)
reject("Missing timestamp reference", "timestamp-converter", "0", {})

payload = {"schemaVersion": 1,
           "scope": "Independent original synthetic fixtures, language-standard regex oracle and Python calendar arithmetic; no Rust output.",
           "provenance": {"generator": str(Path(__file__).relative_to(ROOT)),
               "generatorSha256": hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
               "researchManifestSha256": hashlib.sha256(MANIFEST.read_bytes()).hexdigest(),
               "regexOracleEngine": REGEX_ORACLE["engine"], "regexOracleMethod": REGEX_ORACLE["method"],
               "calendarMethod": "Python integers, datetime, uuid and system zoneinfo; nanoseconds are never parsed through floats.",
               "timezoneScope": "UTC/Kolkata/New York known 2026 DST transitions, independent of Jiff",
               "acceptance": "Fixture definitions only; no application, native or release verification"},
           "cases": cases, "invalidCases": invalid}
if __name__ == "__main__":
    OUTPUT.write_text(json.dumps(payload, ensure_ascii=False, indent=2) + "\n")
    print(json.dumps({"positiveCases": len(cases), "invalidCases": len(invalid),
                      "sha256": hashlib.sha256(OUTPUT.read_bytes()).hexdigest()}))
