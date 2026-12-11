#!/usr/bin/env python3
"""Independent markup goldens; no production imports, outputs or parser calls."""
import hashlib
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
OUTPUT = HERE / "utilities-markup-formatters.json"
cases = []

def add(name, tool, source, result, *, language=None, mode=None, indent="2", **extra):
    language = language or ("CSS" if tool.startswith("css-") else "HTML")
    mode = mode or ("Beautify" if tool.endswith("formatter") else "Minify")
    params = {"language": language, "mode": mode, "indent": indent, "comments": "Preserve"}
    params.update(extra.pop("parameters", {}))
    item = {"name": name, "id": tool, "input": source, "parameters": params,
            "expected": {"type": "exact", "text": result},
            "expectedExtension": language.lower(),
            "expectedUtf8Bytes": {"input": len(source.encode()), "output": len(result.encode())}}
    item.update(extra)
    cases.append(item)

# All four entries expose both languages and both modes, not only route defaults.
for tool in ["css-formatter", "css-minifier", "html-formatter", "html-minifier"]:
    for language in ["CSS", "HTML"]:
        for mode in ["Beautify", "Minify"]:
            source = "a { color: red; }" if language == "CSS" else "<p>Hello <em>world</em> !</p>"
            expected = ("a {\n  color: red;\n}\n" if mode == "Beautify" else "a{color:red}") if language == "CSS" else source + ("\n" if mode == "Beautify" else "")
            add(f"{tool} shared {language} {mode}", tool, source, expected, language=language, mode=mode,
                oracle={"kind": "cssom" if language == "CSS" else "dom", "ignoreWhitespaceParents": ["body"]})

for indent, whitespace in [("2", "  "), ("4", "    "), ("Tab", "\t")]:
    add("CSS nested indentation " + indent, "css-formatter", "@media screen{a{color:red;}}",
        f"@media screen {{\n{whitespace}a {{\n{whitespace*2}color: red;\n{whitespace}}}\n}}\n", indent=indent, oracle={"kind": "cssom"})
    add("HTML indentation " + indent, "html-formatter", "<div><section><p>x</p></section></div>",
        f"<div>\n{whitespace}<section>\n{whitespace*2}<p>x</p>\n{whitespace}</section>\n</div>\n",
        indent=indent, oracle={"kind": "dom", "ignoreWhitespaceParents": ["body", "div", "section"]})

css_cases = [
    ("Descendant selector", ".a .b { color: red; }", ".a .b{color:red}"),
    ("Binary calc spaces", "a { width: calc(1px + 2px); height: calc(100% - 2px); }", "a{width:calc(1px + 2px);height:calc(100% - 2px)}"),
    ("Custom property spelling", "a{--pair: foo/**/bar;--spaces: 1px  2px;color: red;}", "a{--pair: foo/**/bar;--spaces: 1px  2px;color:red}"),
    ("Comment prevents token merger", "a { width: 1/**/px; height: 20px; }", "a{width:1/**/px;height:20px}"),
    ("Quoted content and URL", 'a { content: "a  b;{}"; background: url("x y"); }', 'a{content:"a  b;{}";background:url("x y")}'),
    ("Exact long number", "a { --large: 12345678901234567890.123456789; opacity: .5; }", "a{--large: 12345678901234567890.123456789;opacity:.5}"),
    ("Keep comment policy", "/*! License */ /* Ordinary */ a { color: red; }", "/*! License */ /* Ordinary */a{color:red}"),
    ("Nested keyframes", "@keyframes move { from { opacity: 0; } to { opacity: 1; } }", "@keyframes move{from{opacity:0}to{opacity:1}}"),
    ("Unicode and escape", '.café { content: "😀"; }', '.café{content:"😀"}'),
]
for name, source, expected in css_cases:
    add(name, "css-minifier", source, expected, oracle={"kind": "cssom"})
add("Explicit remove ordinary comments", "css-minifier", "/*! License */ /* Ordinary */ a { color: red; }",
    "/*! License */a{color:red}", parameters={"comments": "Remove ordinary"}, oracle={"kind": "cssom"})
add("Removal still preserves token separator", "css-minifier", "a { width: 1/**/px; height: 20px; }",
    "a{width:1/**/px;height:20px}", parameters={"comments": "Remove ordinary"}, oracle={"kind": "cssom"})

html_cases = [
    ("Mixed inline spaces", "<p>a <b>b</b> c</p><p>d</p> <p>e</p>"),
    ("Attribute spaces and greater-than", '<div data-label="a  b" data-x=">"> x  y </div>'),
    ("Pre and textarea exact", "<pre> a  b\n c </pre><textarea> a  &amp; b </textarea>"),
    ("Inert script exact", '<script>const x = "<div>"; // note\n x();</script>'),
    ("Ordinary and conditional comments", "<!-- ordinary --><!--[if IE]>keep<![endif]--><p>x</p>"),
    ("Template content", "<template><div>{{ value }}</div></template>"),
    ("Foreign content", '<svg viewBox="0 0 1 1"><path d="M0 0"/></svg><math><mi>x</mi></math>'),
    ("Entity spelling and Unicode", "<p>é😀&nbsp;  &#x41; &amp;</p>"),
    ("Optional end tags preserved", "<ul><li>one<li>two</ul>"),
    ("Complete doctype identifiers", '<!DOCTYPE html PUBLIC "pub" "sys"><html><head></head><body><p>x</p></body></html>'),
]
for name, source in html_cases:
    add(name, "html-minifier", source, source, oracle={"kind": "dom", "ignoreWhitespaceParents": []})
add("Nested style minifies CSS only", "html-minifier",
    '<style>/*! License */ a { width: calc(1px + 2px); color: red; }</style><script>let x = 1 + 2;</script>',
    '<style>/*! License */a{width:calc(1px + 2px);color:red}</style><script>let x = 1 + 2;</script>',
    oracle={"kind": "dom-style-cssom", "ignoreWhitespaceParents": []})
add("Explicit HTML comment removal", "html-minifier", '<!-- ordinary --><!--[if IE]>keep<![endif]--><p>x</p>',
    '<!--[if IE]>keep<![endif]--><p>x</p>', parameters={"comments": "Remove ordinary"},
    oracle={"kind": "dom", "ignoreOrdinaryComments": True, "ignoreWhitespaceParents": []})
add("Format raw islands without internal changes", "html-formatter", '<div><pre> a  b\n c </pre><textarea> x  y </textarea></div>',
    '<div>\n  <pre> a  b\n c </pre>\n  <textarea> x  y </textarea>\n</div>\n',
    oracle={"kind": "dom", "ignoreWhitespaceParents": ["body", "div"]})
for tool in ["css-formatter", "css-minifier", "html-formatter", "html-minifier"]:
    add("Empty file remains empty " + tool, tool, "", "")


# Source-preservation edge cases are authored before the production adapter.
for tool in ["html-formatter", "html-minifier"]:
    for name, source in [
        ("Plain trailing spaces", "plain text  "),
        ("Trailing CRLF after markup", "<p>x</p> \r\n"),
        ("Leading BOM with trailing text", "\ufeff<p>x</p> tail  "),
        ("Whitespace-only source", " \t\r\n"),
        ("BOM only", "\ufeff"),
    ]:
        add(name + " " + tool, tool, source, source)
add("CSS BOM and protected CRLF", "css-minifier", "\ufeffa { --line: x\r\n y; color: red; }",
    "\ufeffa{--line: x\r\n y;color:red}")
add("CSS string continuation preserved", "css-minifier", 'a { content: "x\\\r\ny"; }',
    'a{content:"x\\\r\ny"}')
add("CSS BOM beautify", "css-formatter", "\ufeffa{color:red;}", "\ufeffa {\n  color: red;\n}\n")
add("CSS custom final value without semicolon", "css-formatter", "a{--x:1px}", "a {\n  --x:1px}\n")
add("CSS custom final value with spaces", "css-formatter", "a{--x: 1px  }", "a {\n  --x: 1px  }\n")
add("CSS custom value before semicolon", "css-formatter", "a{--x: 1px  ;}", "a {\n  --x: 1px  ;\n}\n")
add("CSS custom CRLF in beautify", "css-formatter", "a{--line: x\r\n y;}", "a {\n  --line: x\r\n y;\n}\n")
for name, source, expected in [
    ("Native CSS nesting", "a { color: red; & > b { color: blue; } }", "a{color:red;&>b{color:blue}}"),
    ("Supports and container nesting", "@supports (display: grid) { @container (width > 20px) { .a { display: grid; } } }", "@supports (display:grid){@container (width>20px){.a{display:grid}}}"),
    ("Unknown at-rule preserved", "@future custom { a { thing: value; } }", "@future custom { a { thing: value; } }"),
    ("Comma in selector attribute", '[data-v="a,b"], .x { color: red; }', '[data-v="a,b"],.x{color:red}'),
    ("Escaped identifier", r'.a\+b { color: red; }', r'.a\+b{color:red}'),
    ("Math functions preserve spaces", "a { width: min(1px + 2px, 10px); height: clamp(1px, 3px + 2px, 9px); }", "a{width:min(1px + 2px,10px);height:clamp(1px,3px + 2px,9px)}"),
    ("Empty comment separator retained", "a { margin: var(--a/**/--b); }", "a{margin:var(--a/**/--b)}"),
    ("Comments in selector preserved on removal", "a/**/.x { color: red; }", "a.x{color:red}"),
]:
    add(name, "css-minifier", source, expected,
        parameters={"comments": "Remove ordinary"} if name.startswith("Comments in selector") else {})

# HTML5 tokenizer states: these strings are inert inputs, never executed.
html5 = [
    ("Script escaped comments", "<script><!-- if (a < b) x(); --></script><p>after</p>"),
    ("Script double escape", "<script><!--<script>first</script>still inside</script><p>after</p>"),
    ("Script false end-tag prefix", "<script>const x = '</scripted>'; // data\n</script><p>x</p>"),
    ("Script end-tag attributes", "<script>let x = 1;</script ignored><p>x</p>"),
    ("Script end-tag case", "<SCRIPT>let x = '<div>';</ScRiPt><p>x</p>"),
    ("XMP raw state", "<xmp><b>literal</b>&amp;</xmp>"),
    ("Iframe raw state", "<iframe><b>fallback</b>&amp;</iframe>"),
    ("Noembed raw state", "<noembed><b>fallback</b>&amp;</noembed>"),
    ("Noframes raw state", "<noframes><b>fallback</b>&amp;</noframes>"),
    ("Plaintext consumes rest", "<plaintext>literal <b>x</b>  \r\n"),
    ("RCDATA title entities", "<title> a  &amp; <b> literal </title>"),
    ("Textarea leading newline", "<textarea>\n a  b\r\n</textarea>"),
    ("SVG CDATA", '<svg><script><![CDATA[if (a < b) x();]]></script></svg>'),
    ("SVG integration point", '<svg><foreignObject><div><p>x</p></div></foreignObject></svg>'),
    ("MathML integration point", '<math><annotation-xml encoding="text/html"><div>x</div></annotation-xml></math>'),
    ("Nested template", '<template><template><p>x</p></template><p>y</p></template>'),
    ("Optional paragraph end", '<p>one<p>two'),
    ("Optional table end tags", '<table><tr><td>a<td>b</table>'),
    ("Foreign self closing", '<svg><path d="M0 0" /></svg>'),
    ("Data attributes keep whitespace", '<p data-value=" \t x  y \r\n ">t</p>'),
    ("Script MIME remains exact", '<script type="application/json">{"x": "<p>", "y":  2}</script>'),
]
for name, source in html5:
    add(name, "html-minifier", source, source,
        oracle={"kind": "dom", "ignoreWhitespaceParents": []})
add("Embedded CSS with independent raw neighbors", "html-minifier",
    '<pre>a  b\r\n</pre><style>a { --v: 1px  2px; width: calc(1px + 2px); }</style><textarea>x  y</textarea>',
    '<pre>a  b\r\n</pre><style>a{--v: 1px  2px;width:calc(1px + 2px)}</style><textarea>x  y</textarea>',
    oracle={"kind": "dom-style-cssom", "ignoreWhitespaceParents": []})
add("128 attributes allowed", "html-minifier", '<div '+ ' '.join(f'a{i}="x"' for i in range(128)) +'></div>',
    '<div '+ ' '.join(f'a{i}="x"' for i in range(128)) +'></div>')
add("Exact input byte boundary", "html-minifier", "x" * (256*1024), "x" * (256*1024))

# Frozen HTML namespace/MIME and raw-context preservation boundaries.
for name, source in [
    ("Noscript opaque contents", '<noscript><style>a { color: red; }</style><p> x  y </p></noscript>'),
    ("Non-CSS style remains opaque", '<style type="text/less">@color: red; a { color: @color; }</style>'),
    ("Foreign style CDATA remains opaque", '<svg><style><![CDATA[a { color: red; }]]></style></svg>'),
]:
    add(name, "html-minifier", source, source, oracle={"kind": "dom", "ignoreWhitespaceParents": []})
for name, opening in [("Explicit CSS style MIME", '<style type="text/css">'), ("Empty style MIME", '<style type="">'), ("Case-insensitive CSS style MIME", '<style type="TEXT/CSS">')]:
    add(name, "html-minifier", opening+'a { color: red; }</style>', opening+'a{color:red}</style>',
        oracle={"kind": "dom-style-cssom", "ignoreWhitespaceParents": []})
for name, source in [
    ("Plaintext beautify has no invented newline", '<plaintext>word'),
    ("Recovered optional tags beautify stays compact", '<p>one<p>two'),
    ("Mixed final text stays exact", '<p>x</p>tail  '),
]:
    add(name, "html-formatter", source, source, oracle={"kind": "dom", "ignoreWhitespaceParents": []})
add("Listing preserved during beautify", "html-formatter", '<listing><b>x</b>\r\n y</listing>', '<listing><b>x</b>\r\n y</listing>\n',
    oracle={"kind": "dom", "ignoreWhitespaceParents": ["body"]})

# Unknown at-rule grammar is opaque, including statement and EOF-only forms.
for name, source in [
    ("Unknown at-rule statement", "@future  a  b ;"),
    ("Unknown at-rule EOF prelude", "@future  a  b  "),
]:
    for route in ["css-formatter", "css-minifier"]:
        add(name + " " + route, route, source, source,
            oracle={"kind": "cssom", "ignoreWhitespaceParents": []})

for case in cases:
    if "oracle" not in case and len(case["input"].encode()) <= 4096:
        case["oracle"] = {"kind": "cssom" if case["parameters"]["language"] == "CSS" else "dom", "ignoreWhitespaceParents": []}

rejections = [
    {"name": "CSS missing closing block", "id": "css-formatter", "input": "a { color: red;", "errorClass": "UnclosedBlock"},
    {"name": "CSS unfinished comment", "id": "css-minifier", "input": "/* unfinished", "errorClass": "UnclosedComment"},
    {"name": "CSS unfinished string", "id": "css-minifier", "input": 'a{content:"unfinished}', "errorClass": "UnclosedString"},
    {"name": "CSS unfinished function", "id": "css-formatter", "input": 'a{width:calc(1px + 2px}', "errorClass": "UnclosedBlock"},
    {"name": "HTML unfinished attribute quote", "id": "html-minifier", "input": '<div title="unfinished>', "errorClass": "UnclosedAttribute"},
    {"name": "HTML unfinished comment", "id": "html-formatter", "input": '<!-- unfinished', "errorClass": "UnclosedComment"},
    {"name": "HTML unfinished raw element", "id": "html-minifier", "input": '<script>const x = 1;', "errorClass": "UnclosedRawElement"},
    {"name": "Invalid language", "id": "html-formatter", "input": '<p>x</p>', "parameters": {"language": "XML"}, "errorClass": "InvalidOption"},
    {"name": "Invalid mode", "id": "css-formatter", "input": 'a{}', "parameters": {"mode": "Optimize"}, "errorClass": "InvalidOption"},
    {"name": "Invalid indent", "id": "css-formatter", "input": 'a{}', "parameters": {"indent": "3"}, "errorClass": "InvalidOption"},
]
rejections.extend([
    {"name": "Invalid comment policy", "id": "html-minifier", "input": "<p>x</p>", "parameters": {"comments": "Erase"}, "errorClass": "InvalidOption"},
    {"name": "Input byte cap ASCII", "id": "html-minifier", "input": "x" * (256*1024+1), "errorClass": "InputLimit"},
    {"name": "Input byte cap Unicode", "id": "html-minifier", "input": "é" * (128*1024+1), "errorClass": "InputLimit"},
    {"name": "CSS nesting cap", "id": "css-formatter", "input": "@media all{"*129+"a{}"+"}"*129, "errorClass": "DepthLimit"},
    {"name": "HTML nesting cap", "id": "html-formatter", "input": "<div>"*129+"x"+"</div>"*129, "errorClass": "DepthLimit"},
    {"name": "HTML template nesting cap", "id": "html-minifier", "input": "<template>"*129+"x"+"</template>"*129, "errorClass": "DepthLimit"},
    {"name": "SVG nesting cap", "id": "html-formatter", "input": "<svg>"*129+"</svg>"*129, "errorClass": "DepthLimit"},
    {"name": "CSS token cap", "id": "css-minifier", "input": "a{"+";"*200001+"}", "errorClass": "TokenLimit"},
    {"name": "HTML attribute cap", "id": "html-minifier", "input": '<div '+ ' '.join(f'a{i}="x"' for i in range(129)) +'></div>', "errorClass": "AttributeLimit"},
    {"name": "Output expansion cap", "id": "css-formatter", "input": "@media all{"*100+"a{color:red;}"*2000+"}"*100, "parameters": {"indent": "4"}, "errorClass": "OutputLimit"},
    {"name": "Unsupported SCSS selector interpolation", "id": "css-minifier", "input": ".#{$name}{color:red}", "errorClass": "UnsupportedSyntax"},
    {"name": "Unsupported Less selector interpolation", "id": "css-formatter", "input": ".@{name}{color:red}", "errorClass": "UnsupportedSyntax"},
    {"name": "Unsupported nested selector interpolation", "id": "css-minifier", "input": ":is(.#{$name}){color:red}", "errorClass": "UnsupportedSyntax"},
    {"name": "CSS unmatched closing delimiter", "id": "css-minifier", "input": "a{color:red;}}", "errorClass": "UnexpectedDelimiter"},
    {"name": "CSS bad URL token", "id": "css-minifier", "input": 'a{background:url(a"b)}', "errorClass": "InvalidToken"},
    {"name": "HTML unclosed style", "id": "html-minifier", "input": "<style>a{color:red}", "errorClass": "UnclosedRawElement"},
    {"name": "HTML unclosed textarea", "id": "html-formatter", "input": "<textarea>text", "errorClass": "UnclosedRawElement"},
    {"name": "Embedded CSS unclosed block", "id": "html-minifier", "input": "<style>a{color:red;</style>", "errorClass": "EmbeddedCssSyntax"},
])
for case in rejections:
    defaults = {"language": "CSS" if case["id"].startswith("css-") else "HTML", "mode": "Beautify" if case["id"].endswith("formatter") else "Minify", "indent": "2", "comments": "Preserve"}
    defaults.update(case.get("parameters", {}))
    case["parameters"] = defaults

actions = []
for tool in ["css-formatter", "css-minifier", "html-formatter", "html-minifier"]:
    item = next(c for c in cases if c['id'] == tool and c['parameters']['language'] == ('CSS' if tool.startswith('css-') else 'HTML') and c['parameters']['mode'] == ('Beautify' if tool.endswith('formatter') else 'Minify'))
    actions.append({"id": tool, "sourceFilename": "synthetic-source.bin", "encoding": "UTF-8",
        "input": item['input'], "parameters": item['parameters'], "expectedCopyText": item['expected']['text'],
        "expectedSaveUtf8Hex": item['expected']['text'].encode().hex(),
        "expectedExtension": item['expectedExtension'], "saveNamePolicy": "User-selected native destination; neutral suggested name",
        "sequence": ["native Open", "explicit Format/Minify", "Copy with RAM restoration", "Save cancel preserves state", "Save new file", "native reopen exact bytes"],
        "status": "Draft only, not executed"})
payload = {"schemaVersion": 1, "status": "Independent contract fixtures; implementation/native/package acceptance pending",
    "provenance": {"method": "Original literal expectations authored before implementation; no reference or production output copied",
        "generator": str(Path(__file__).relative_to(ROOT)), "generatorSha256": hashlib.sha256(Path(__file__).read_bytes()).hexdigest()},
    "cases": cases, "invalidCases": rejections, "nativeActionPlans": actions,
    "boundsPlans": ["input 256 KiB + 1 rejected before parsing", "output exceeds 1 MiB rejected atomically", "nested blocks depth 129 rejected", "token 200001 rejected", "attribute 129 rejected", "invalid UTF-8 file rejected without replacing draft"]}
OUTPUT.write_text(json.dumps(payload, ensure_ascii=False, indent=2)+'\n')
print(json.dumps({"positive":len(cases),"negative":len(rejections),"nativePlans":len(actions),"sha256":hashlib.sha256(OUTPUT.read_bytes()).hexdigest()}))
