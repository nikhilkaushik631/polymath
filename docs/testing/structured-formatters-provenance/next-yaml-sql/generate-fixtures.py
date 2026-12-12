#!/usr/bin/env python3
"""Original proposal fixtures. Does not import/call application implementations."""
from pathlib import Path
import hashlib
import json

ROOT = Path(__file__).resolve().parent
cases = []
invalid = []

def add(name, tool, source, expected, **params):
    yaml = tool.startswith('yaml-')
    options = ({'operation': 'Format YAML' if tool == 'yaml-formatter' else 'YAML to JSON', 'indent': '2', 'sort_keys': 'false'} if yaml else {'mode': 'Format' if tool == 'sql-formatter' else 'Minify', 'dialect': 'sql', 'keyword_case': 'Upper', 'indent_width': '2', 'tabs': 'false', 'dense_operators': 'false'})
    options.update(params)
    extension = 'sql' if not yaml else ('json' if options['operation'] == 'YAML to JSON' else 'yaml')
    cases.append({'name': name, 'id': tool, 'input': source, 'parameters': options,
                  'expected': {'type': 'exact', 'text': expected}, 'extension': extension,
                  'utf8Bytes': {'input': len(source.encode()), 'output': len(expected.encode())}})

def reject(name, tool, source, reason, **params):
    invalid.append({'name': name, 'id': tool, 'input': source, 'parameters': params, 'reason': reason})

# All three YAML operations on both routes, with independent literal text.
for tool in ['yaml-formatter', 'yaml-json']:
    add(tool+' format', tool, 'name: Ada\ncount: 2\n', 'name: Ada\ncount: 2\n', operation='Format YAML')
    add(tool+' to JSON', tool, 'name: Ada\ncount: 2\n', '{\n  "name": "Ada",\n  "count": 2\n}', operation='YAML to JSON')
    add(tool+' from JSON', tool, '{"name":"Ada","count":2}', 'name: Ada\ncount: 2\n', operation='JSON to YAML')

for width in (2, 4):
    pad = ' '*width
    source = 'outer: {name: Ada, values: [1, 2]}\n'
    expected = 'outer:\n'+pad+'name: Ada\n'+pad+'values:\n'+pad*2+'- 1\n'+pad*2+'- 2\n'
    add('YAML block indent '+str(width), 'yaml-formatter', source, expected, indent=str(width))
    # Independent stdlib JSON pretty-print of an authored object, not YAML parser output.
    obj = {'outer': {'name': 'Ada', 'values': [1, 2]}}
    add('JSON output indent '+str(width), 'yaml-json', source, json.dumps(obj, indent=width), indent=str(width))

add('Nested YAML key sort', 'yaml-formatter', 'z: 1\na: {z: 2, a: 3}\n', 'a:\n  a: 3\n  z: 2\nz: 1\n', sort_keys='true')
add('JSON output keeps input order despite stored sort option', 'yaml-json', 'z: 1\na: 2\n', '{\n  "z": 1,\n  "a": 2\n}', sort_keys='true')
add('Sort retains array order', 'yaml-formatter', 'z: [3, 1, 2]\na: true\n', 'a: true\nz:\n  - 3\n  - 1\n  - 2\n', sort_keys='true')
add('JSON schema strings stay strings', 'yaml-json', 'yes: yes\non: on\nzero: 012\nhex: 0x10\ninf: .inf\ndate: 2026-01-02\n', '{\n  "yes": "yes",\n  "on": "on",\n  "zero": "012",\n  "hex": "0x10",\n  "inf": ".inf",\n  "date": "2026-01-02"\n}')
add('JSON schema primitive types', 'yaml-json', 'enabled: true\ndisabled: false\nmissing: null\ncount: 12\nratio: 1.5\n', '{\n  "enabled": true,\n  "disabled": false,\n  "missing": null,\n  "count": 12,\n  "ratio": 1.5\n}')
add('Quoted scalar and explicit string tag', 'yaml-json', 'a: "true"\nb: !!str 12\n', '{\n  "a": "true",\n  "b": "12"\n}')
add('Exact large integers', 'yaml-json', 'a: 9007199254740993\nb: 18446744073709551616\n', '{\n  "a": 9007199254740993,\n  "b": 18446744073709551616\n}')
add('Exact JSON numbers to YAML', 'yaml-json', '{"a":9007199254740993,"b":18446744073709551616}', 'a: 9007199254740993\nb: 18446744073709551616\n', operation='JSON to YAML')
add('Decimal lexical precision and signed zero', 'yaml-json', 'a: 1.234567890123456789\nb: -0\nc: 1e-30\n', '{\n  "a": 1.234567890123456789,\n  "b": -0,\n  "c": 1e-30\n}')
add('Multiple YAML docs to array', 'yaml-json', 'a: 1\n---\nb: 2\n', '[\n  {\n    "a": 1\n  },\n  {\n    "b": 2\n  }\n]')
add('Multiple YAML docs format', 'yaml-formatter', 'a: 1\n---\nb: 2\n', 'a: 1\n---\nb: 2\n')
add('Explicit empty YAML document is null', 'yaml-json', '---\n---\na: 1\n', '[\n  null,\n  {\n    "a": 1\n  }\n]')
add('Acyclic alias expansion', 'yaml-json', 'base: &b {x: 1}\ncopy: *b\n', '{\n  "base": {\n    "x": 1\n  },\n  "copy": {\n    "x": 1\n  }\n}')
add('Merge key is ordinary string data', 'yaml-json', 'base: &b {x: 1}\nmerged: {<<: *b, y: 2}\n', '{\n  "base": {\n    "x": 1\n  },\n  "merged": {\n    "<<": {\n      "x": 1\n    },\n    "y": 2\n  }\n}')
add('Literal block clipping', 'yaml-json', 'text: |\n  first\n  second\n', '{\n  "text": "first\\nsecond\\n"\n}')
add('Folded block strip chomping', 'yaml-json', 'text: >-\n  first\n  second\n', '{\n  "text": "first second"\n}')
add('Unicode and escapes', 'yaml-json', 'message: "界\\n\\\"quoted\\\""\n', '{\n  "message": "界\\n\\\"quoted\\\""\n}')
add('Root YAML scalar', 'yaml-json', 'hello', '"hello"')
add('Root YAML null', 'yaml-json', 'null', 'null')
add('JSON array stays single YAML document', 'yaml-json', '[1,2]', '- 1\n- 2\n', operation='JSON to YAML')
for operation in ['Format YAML', 'YAML to JSON', 'JSON to YAML']:
    add('Empty input '+operation, 'yaml-json', '', '', operation=operation)

# Each dialect gets an original distinctive lexical example in both modes.
# Flat select expressions avoid borrowing another formatter's style decisions.
dialects = [
    ('sql', 'select "Display Name" from "records";', 'SELECT\n  "Display Name"\nFROM\n  "records";', 'SELECT "Display Name" FROM "records";'),
    ('postgresql', 'select $tag$a  b -- c$tag$ as note;', 'SELECT\n  $tag$a  b -- c$tag$ AS note;', 'SELECT $tag$a  b -- c$tag$ AS note;'),
    ('mysql', 'select `Order Name` from `records`;', 'SELECT\n  `Order Name`\nFROM\n  `records`;', 'SELECT `Order Name` FROM `records`;'),
    ('mariadb', 'select `payload`, @value from `records`;', 'SELECT\n  `payload`,\n  @value\nFROM\n  `records`;', 'SELECT `payload`,@value FROM `records`;'),
    ('sqlite', 'select ?1, :name, @other;', 'SELECT\n  ?1,\n  :name,\n  @other;', 'SELECT ?1,:name,@other;'),
    ('transactsql', 'select [Order Name], @p from [records];', 'SELECT\n  [Order Name],\n  @p\nFROM\n  [records];', 'SELECT [Order Name],@p FROM [records];'),
    ('plsql', "select q'[a'b  c]' from dual;", "SELECT\n  q'[a'b  c]'\nFROM\n  dual;", "SELECT q'[a'b  c]' FROM dual;"),
    ('bigquery', "select r'''a\\b  c''' from `project.dataset.table`;", "SELECT\n  r'''a\\b  c'''\nFROM\n  `project.dataset.table`;", "SELECT r'''a\\b  c''' FROM `project.dataset.table`;"),
    ('snowflake', 'select $$a  b -- c$$ as note;', 'SELECT\n  $$a  b -- c$$ AS note;', 'SELECT $$a  b -- c$$ AS note;'),
    ('redshift', 'select value::INTEGER from events;', 'SELECT\n  value::INTEGER\nFROM\n  events;', 'SELECT value::INTEGER FROM events;'),
    ('spark', "select named_struct('a',1) as item;", "SELECT\n  named_struct('a',1) AS item;", "SELECT named_struct('a',1) AS item;"),
    ('duckdb', 'select [1,2] as items;', 'SELECT\n  [1,2] AS items;', 'SELECT [1,2] AS items;'),
    ('trino', 'select ARRAY[1,2] as items;', 'SELECT\n  ARRAY[1,2] AS items;', 'SELECT ARRAY[1,2] AS items;'),
]
for dialect, source, formatted, minified in dialects:
    add(dialect+' format protected syntax', 'sql-formatter', source, formatted, dialect=dialect)
    add(dialect+' minify protected syntax', 'sql-minifier', source, minified, dialect=dialect)
for width in [1,2,4,8]:
    pad=' '*width
    add('SQL indent '+str(width), 'sql-formatter', 'select a,b from t;', 'SELECT\n'+pad+'a,\n'+pad+'b\nFROM\n'+pad+'t;', indent_width=str(width))
add('SQL tabs', 'sql-formatter', 'select a,b from t;', 'SELECT\n\ta,\n\tb\nFROM\n\tt;', tabs='true')
for mode, tool in [('Format','sql-formatter'),('Minify','sql-minifier')]:
    add('SQL lowercase '+mode, tool, 'SELECT a FROM t;', 'select\n  a\nfrom\n  t;' if mode=='Format' else 'select a from t;', keyword_case='Lower')
    add('SQL preserve case '+mode, tool, 'Select a FroM t;', 'Select\n  a\nFroM\n  t;' if mode=='Format' else 'Select a FroM t;', keyword_case='Preserve')
add('SQL spaced operators', 'sql-minifier', 'select a from t where a=1;', 'SELECT a FROM t WHERE a = 1;')
add('SQL dense operators', 'sql-minifier', 'select a from t where a = 1;', 'SELECT a FROM t WHERE a=1;', dense_operators='true')
add('SQL comments retain separating tokens', 'sql-minifier', 'select a/* note */b from t;', 'SELECT a b FROM t;')
add('SQL no invented line comment', 'sql-minifier', 'select 1 - -2;', 'SELECT 1- -2;', dense_operators='true')
add('SQL quoted comment markers', 'sql-minifier', "select 'x -- y /* z */' as note;", "SELECT 'x -- y /* z */' AS note;")
add('TSQL GO batch boundaries', 'sql-minifier', 'select 1;\nGO\nselect 2;', 'SELECT 1;\nGO\nSELECT 2;', dialect='transactsql')
add('SQL two statement separator', 'sql-minifier', 'select 1; select 2;', 'SELECT 1;SELECT 2;')
add('SQL Unicode literal bytes', 'sql-minifier', "select '界  café' as note;", "SELECT '界  café' AS note;")
add('SQL empty formatter', 'sql-formatter', '', '')
add('SQL empty minifier', 'sql-minifier', '', '')

# Additional independent output-quoting cases. JSON escaping is literal here;
# no YAML emitter or application implementation is consulted.
ambiguous_json = '{"truth":"true","falsehood":"false","nothing":"null","integer":"12","zero":"-0","decimal":"1.5","exponent":"1e3","empty":""}'
ambiguous_yaml = 'truth: "true"\nfalsehood: "false"\nnothing: "null"\ninteger: "12"\nzero: "-0"\ndecimal: "1.5"\nexponent: "1e3"\nempty: ""\n'
add('YAML output ambiguous strings stay strings', 'yaml-json', ambiguous_json, ambiguous_yaml, operation='JSON to YAML')
add('YAML formatter ambiguous strings stay strings', 'yaml-formatter', ambiguous_yaml, ambiguous_yaml)
add('YAML explicit string tags become quoted strings', 'yaml-formatter', 'truth: !!str true\nnumber: !!str 12\n', 'truth: "true"\nnumber: "12"\n')
add('YAML output safe JSON-schema words', 'yaml-json', '{"a":"yes","b":"on","c":"Ada"}', 'a: yes\nb: on\nc: Ada\n', operation='JSON to YAML')
add('YAML output non-word scalar spelling', 'yaml-json', '{"date":"2026-01-02","hex":"0x10","infinity":".inf","leading":"012"}', 'date: "2026-01-02"\nhex: "0x10"\ninfinity: ".inf"\nleading: "012"\n', operation='JSON to YAML')
add('YAML output Unicode key and value', 'yaml-json', '{"界":"café","message":"界"}', '"界": "café"\nmessage: "界"\n', operation='JSON to YAML')
add('YAML output empty and ambiguous keys', 'yaml-json', '{"":"empty","true":"truth","12":"number","a: b":"colon","#":"hash"}', '"": empty\n"true": truth\n"12": number\n"a: b": colon\n"#": hash\n', operation='JSON to YAML')
add('YAML output scalar punctuation and whitespace', 'yaml-json', '{"colon":"a: b","hash":"# note","edges":" padded ","alias":"*anchor","merge":"<<"}', 'colon: "a: b"\nhash: "# note"\nedges: " padded "\nalias: "*anchor"\nmerge: "<<"\n', operation='JSON to YAML')
add('YAML output quoted escape and controls', 'yaml-json', '{"text":"line\\nnext\\t\\\"quote\\\"\\\\tail\\r"}', 'text: "line\\nnext\\t\\\"quote\\\"\\\\tail\\r"\n', operation='JSON to YAML')
add('YAML literal block canonical quoted output', 'yaml-formatter', 'text: |\n  first\n  second\n', 'text: "first\\nsecond\\n"\n')
add('YAML folded block canonical quoted output', 'yaml-formatter', 'text: >-\n  first\n  second\n', 'text: "first second"\n')
add('YAML folded one-word uses canonical plain output', 'yaml-formatter', 'text: >-\n  word\n', 'text: word\n')
add('YAML output empty collections', 'yaml-json', '{"list":[],"map":{}}', 'list: []\nmap: {}\n', operation='JSON to YAML')

# Freeze complete source bytes for the previously planned protected spans.
protected_exact = [
    ('MySQL optimizer hint', 'mysql', 'select /*+ MAX_EXECUTION_TIME(1000) */ 1;', 'SELECT\n  /*+ MAX_EXECUTION_TIME(1000) */ 1;', 'SELECT /*+ MAX_EXECUTION_TIME(1000) */ 1;'),
    ('MySQL executable version comment', 'mysql', '/*!40101 SET @x=1 */', '/*!40101 SET @x=1 */', '/*!40101 SET @x=1 */'),
    ('PostgreSQL newline string concatenation', 'postgresql', "select 'first'\n'second';", "SELECT\n  'first'\n'second';", "SELECT 'first'\n'second';"),
    ('Oracle client slash terminator', 'plsql', 'BEGIN\n  NULL;\nEND;\n/\n', 'BEGIN\n  NULL;\nEND;\n/\n', 'BEGIN NULL;END;\n/\n'),
    ('Double-quoted identifier escape', 'sql', 'select "a""b" from t;', 'SELECT\n  "a""b"\nFROM\n  t;', 'SELECT "a""b" FROM t;'),
]
for name, dialect, source, formatted, minified in protected_exact:
    add(name+' Format exact', 'sql-formatter', source, formatted, dialect=dialect)
    add(name+' Minify exact', 'sql-minifier', source, minified, dialect=dialect)

# Lexical-only disconnected operators need not be executable SQL. The tool must
# not turn them into a different token stream or report database validation.
for name, source, expected in [
    ('slash star', 'select a / * b;', 'SELECT a/ *b;'),
    ('less greater', 'select a < > b;', 'SELECT a< >b;'),
    ('colon colon', 'select a : : b;', 'SELECT a: :b;'),
    ('pipe pipe', 'select a | | b;', 'SELECT a| |b;'),
]:
    add('SQL lexical-only disconnected '+name, 'sql-minifier', source, expected, dense_operators='true')
add('SQL preserve existing compound operators', 'sql-minifier', 'select a <> b, a <= b, a || b;', 'SELECT a<>b,a<=b,a||b;', dense_operators='true')
add('SQL numeric exponent token preserved', 'sql-minifier', 'select 1e-2 + 3;', 'SELECT 1e-2+3;', dense_operators='true')
add('SQL number word comment boundary', 'sql-minifier', 'select 12/* note */e3;', 'SELECT 12 e3;', dense_operators='true')
add('SQL number dot comment boundary', 'sql-minifier', 'select 1/* note */.5;', 'SELECT 1 .5;', dense_operators='true')
add('SQL line comment removal keeps next token', 'sql-minifier', 'select 1 -- comment\n+ 2;', 'SELECT 1+2;', dense_operators='true')
add('SQL line comment Format keeps newline', 'sql-formatter', 'select 1 -- comment\n+ 2;', 'SELECT\n  1 -- comment\n  + 2;')

# Original procedural layout contract, after observing reference capability.
# Reference outputs are separate evidence, not these expected layout bytes.
procedural = [
    ('Oracle block formats lowercase source', 'plsql', 'begin null; end;\n/\n', 'BEGIN\n  NULL;\nEND;\n/\n', 'BEGIN NULL;END;\n/\n'),
    ('Oracle IF branches', 'plsql', 'begin if flag = 1 then null; elsif flag = 2 then null; else null; end if; end;\n/\n', 'BEGIN\n  IF flag = 1 THEN\n    NULL;\n  ELSIF flag = 2 THEN\n    NULL;\n  ELSE\n    NULL;\n  END IF;\nEND;\n/\n', 'BEGIN IF flag = 1 THEN NULL;ELSIF flag = 2 THEN NULL;ELSE NULL;END IF;END;\n/\n'),
    ('Oracle declaration and LOOP', 'plsql', 'declare n integer := 0; begin loop n := n + 1; exit when n > 2; end loop; end;\n/\n', 'DECLARE\n  n INTEGER := 0;\nBEGIN\n  LOOP\n    n := n + 1;\n    EXIT WHEN n > 2;\n  END LOOP;\nEND;\n/\n', 'DECLARE n INTEGER := 0;BEGIN LOOP n := n + 1;EXIT WHEN n > 2;END LOOP;END;\n/\n'),
    ('Oracle nested BEGIN', 'plsql', 'begin begin null; end; null; end;\n/\n', 'BEGIN\n  BEGIN\n    NULL;\n  END;\n  NULL;\nEND;\n/\n', 'BEGIN BEGIN NULL;END;NULL;END;\n/\n'),
    ('TSQL declaration and IF blocks', 'transactsql', 'declare @x int; begin if @x = 1 begin select 1; end else begin select 2; end end;', 'DECLARE @x INT;\nBEGIN\n  IF @x = 1\n  BEGIN\n    SELECT\n      1;\n  END\n  ELSE\n  BEGIN\n    SELECT\n      2;\n  END\nEND;', 'DECLARE @x INT;BEGIN IF @x = 1 BEGIN SELECT 1;END ELSE BEGIN SELECT 2;END END;'),
]
for name, dialect, source, formatted, minified in procedural:
    add(name+' Format', 'sql-formatter', source, formatted, dialect=dialect)
    add(name+' Minify', 'sql-minifier', source, minified, dialect=dialect)
add('Oracle procedural four-space indent', 'sql-formatter', 'begin begin null; end; end;\n/\n', 'BEGIN\n    BEGIN\n        NULL;\n    END;\nEND;\n/\n', dialect='plsql', indent_width='4')
add('Oracle procedural tab indent', 'sql-formatter', 'begin begin null; end; end;\n/\n', 'BEGIN\n\tBEGIN\n\t\tNULL;\n\tEND;\nEND;\n/\n', dialect='plsql', tabs='true')
add('Oracle procedural lowercase keywords', 'sql-formatter', 'BEGIN NULL; END;\n/\n', 'begin\n  null;\nend;\n/\n', dialect='plsql', keyword_case='Lower')

# Exact diagnostics intentionally not fixed before parser policy agreement.
reject('Duplicate YAML mapping key', 'yaml-json', 'a: 1\na: 2\n', 'DuplicateKey')
reject('Duplicate JSON object key', 'yaml-json', '{"a":1,"a":2}', 'DuplicateKey', operation='JSON to YAML')
reject('Complex YAML key', 'yaml-json', '? [a,b]\n: value\n', 'NonStringKey')
reject('Numeric YAML key', 'yaml-json', '1: value\n', 'NonStringKey')
reject('Unknown YAML tag', 'yaml-json', 'a: !custom value\n', 'UnsupportedTag')
reject('YAML alias cycle', 'yaml-json', 'a: &a [*a]\n', 'AliasCycle')
reject('YAML undefined alias', 'yaml-json', 'a: *missing\n', 'UndefinedAlias')
reject('YAML malformed sequence', 'yaml-formatter', 'a: [1,2\n', 'Syntax')
reject('YAML indentation option', 'yaml-formatter', 'a: 1\n', 'InvalidOption', indent='3')
reject('YAML unknown operation', 'yaml-json', 'a: 1\n', 'InvalidOption', operation='Execute')
reject('Malformed JSON', 'yaml-json', '{"a":}', 'Syntax', operation='JSON to YAML')
reject('YAML input bytes', 'yaml-json', 'x'*(256*1024+1), 'InputBudget')
reject('YAML depth', 'yaml-json', '['*129+'0'+']'*129, 'DepthBudget')
reject('YAML document count', 'yaml-json', ('---\n0\n')*129, 'DocumentBudget')
reject('YAML alias count', 'yaml-json', 'base: &b 1\nrefs: ['+','.join(['*b']*10001)+']\n', 'AliasBudget')
reject('SQL unterminated string', 'sql-minifier', "select 'unfinished", 'Syntax')
reject('SQL unterminated dollar quote', 'sql-minifier', 'select $tag$unfinished', 'Syntax', dialect='postgresql')
reject('SQL unterminated comment', 'sql-formatter', 'select /*unfinished', 'Syntax')
reject('SQL unsupported dialect', 'sql-formatter', 'select 1;', 'InvalidOption', dialect='invented')
reject('SQL invalid indent', 'sql-formatter', 'select 1;', 'InvalidOption', indent_width='9')
reject('SQL unknown keyword case', 'sql-formatter', 'select 1;', 'InvalidOption', keyword_case='Title')
reject('SQL input bytes', 'sql-minifier', 'x'*(256*1024+1), 'InputBudget')
reject('SQL nesting budget', 'sql-formatter', 'select '+'('*129+'1'+')'*129+';', 'DepthBudget')
for tool in ['sql-formatter', 'sql-minifier']:
    reject('PostgreSQL COPY data rejects '+tool, tool, 'COPY demo (id, note) FROM STDIN;\n1\talpha\n2\tbeta\n\\.\n', 'UnsupportedClientSyntax', dialect='postgresql')
    reject('MySQL DELIMITER script rejects '+tool, tool, 'DELIMITER $$\nCREATE PROCEDURE demo() BEGIN SELECT 1; END$$\nDELIMITER ;', 'UnsupportedClientSyntax', dialect='mysql')

protected = [
 {'name':'MySQL executable/hint comments', 'dialect':'mysql', 'input':'select /*+ MAX_EXECUTION_TIME(1000) */ 1; /*!40101 SET @x=1 */', 'requiredExactSpans':['/*+ MAX_EXECUTION_TIME(1000) */','/*!40101 SET @x=1 */'], 'policy':'Keep semantic comments in both modes; separate complete exact goldens cover hints and executable comments.'},
 {'name':'PostgreSQL newline string concatenation', 'dialect':'postgresql', 'input':"select 'first'\n'second';", 'requiredExactSpans':["'first'\n'second'"], 'policy':'A space replacing this newline changes SQL meaning; preserve newline.'},
 {'name':'Oracle client slash terminator', 'dialect':'plsql', 'input':'BEGIN\n  NULL;\nEND;\n/\n', 'requiredExactSpans':['END;\n/\n'], 'policy':'Do not join slash terminator into the prior statement; complete exact goldens cover this minimal block, not arbitrary PL/SQL.'},
 {'name':'Double-quoted escape spelling', 'dialect':'sql', 'input':'select "a""b" from t;', 'requiredExactSpans':['"a""b"'], 'policy':'Never unescape and reserialize a quoted identifier as a different source spelling.'},
]
plans = [
 {'name':'YAML expanded node budget','inputDescription':'Small anchored sequence repeated through aliases until expanded nodes exceed100000 while source staysbelow256KiB','expected':'Atomic bounded rejection before expansion allocation; cycles checked separately'},
 {'name':'Output byte budget','inputDescription':'Nested structured source whose chosen4/8indent exceeds1MiB output','expected':'Reject before publishing partial output'},
 {'name':'SQL token budget','inputDescription':'Morethan100000 lexical tokens under256KiB input, counting actualtokensnotUnicodecharacters','expected':'Reject atomically'},
 {'name':'Native exact-byte actions','inputDescription':'Synthetic UTF8 import, execute, copy withRAMrestore, Savecancel, Save/reopen','expected':'Exactfilebytes/currentresult, cancelleddraftpreserved; no realSQLexecution'},
]
# Check independent JSON fixtures structurally without losing authored number spellings.
for case in cases:
    if case['extension']=='json' and case['expected']['text']:
        json.loads(case['expected']['text'], parse_int=str, parse_float=str)
assert set(d[0] for d in dialects)==set(['sql','postgresql','mysql','mariadb','sqlite','transactsql','plsql','bigquery','snowflake','redshift','spark','duckdb','trino'])
assert len({c['name'] for c in cases})==len(cases)
result={'schemaVersion':1,'status':'Independent draft proposal; not registered or accepted; API/options/layout require agreement','provenance':{'method':'Original literal expectations; stdlib JSON emission only for an authored nested object. No production/reference output used as goldens.','generatorSha256':hashlib.sha256(Path(__file__).read_bytes()).hexdigest()},'cases':cases,'invalidCases':invalid,'protectedSpanPlans':protected,'resourceAndNativePlans':plans}
p=ROOT/'fixtures.json';p.write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n')
print(json.dumps({'positive':len(cases),'rejection':len(invalid),'dialects':len(dialects),'protectedPlans':len(protected),'sha256':hashlib.sha256(p.read_bytes()).hexdigest()}))
