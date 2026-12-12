#!/usr/bin/env python3
"""Independent, bounded, literal SELECT-only proposal checks; never user SQL."""
import hashlib
import json
import sqlite3
from pathlib import Path

ROOT = Path(__file__).resolve().parent
checks = [
    ('Unary minus separator', 'select 1 - -2;', 'SELECT 1- -2;', [[3]]),
    ('Quoted comment text', "select 'x -- y /* z */';", "SELECT 'x -- y /* z */';", [['x -- y /* z */']]),
    ('Unicode text bytes', "select '界  café';", "SELECT '界  café';", [['界  café']]),
    ('Ordinary comment token boundary', 'select 1/*note*/+2;', 'SELECT 1 + 2;', [[3]]),
    ('Numeric exponent preserved', 'select 1e-2 + 3;', 'SELECT 1e-2+3;', [[3.01]]),
    ('Number alias cannot become exponent', 'select 12/* note */e3;', 'SELECT 12 e3;', [[12]]),
    ('Line comment removal keeps following expression', 'select 1 -- comment\n+ 2;', 'SELECT 1+2;', [[3]]),
    ('Escaped identifier spelling', 'select 1 as "a""b";', 'SELECT 1 AS "a""b";', [[1]]),
]
connection = sqlite3.connect(':memory:')
connection.execute('PRAGMA query_only=ON')
connection.set_progress_handler(lambda: 1, 10000)
rows = []
for name, original, proposed, expected in checks:
    assert original.lower().startswith('select ') and proposed.startswith('SELECT ')
    before = [list(r) for r in connection.execute(original).fetchall()]
    after = [list(r) for r in connection.execute(proposed).fetchall()]
    assert before == expected and after == expected, name
    rows.append({'name': name, 'original': original, 'proposed': proposed, 'expectedLiteralRows': expected, 'passed': True})
connection.close()
result={'status':'independent-authored-pairs-only','engine':'Python stdlib sqlite3 '+sqlite3.sqlite_version,'checks':rows,'scriptSha256':hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),'limits':['Eight literal table-free SELECTs in memory; no application or user SQL.','SQLite does not establish other dialect conformance.','Lexical-only disconnected operator cases are not executed.','No production formatter output was used.']}
p=ROOT/'sqlite-oracle.json';p.write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n')
print('Passed8 independent synthetic SELECT pairs; no production SQL executed')
