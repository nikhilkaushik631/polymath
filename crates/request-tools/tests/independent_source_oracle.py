#!/usr/bin/env python3
"""Independent literal-source oracle. Never evaluates or executes generated programs.
The probe only calls the pure Rust library; no shell=True, endpoint, clipboard or user files.
This validates source projections, not HTTP client runtime semantics.
"""
import argparse
import ast
import base64
import hashlib
import json
import pathlib
import re
import shlex
import shutil
import subprocess
import time

FIXTURE_SHA = '8a9edd1b97a8ecc0de7f65536e4cfcbf19d15269b3607c9b6a5e54fc980d1d55'
MAX_CODE = 4 * 1024 * 1024
DECODER = json.JSONDecoder()


def json_after(text, marker):
    at = text.index(marker) + len(marker)
    return DECODER.raw_decode(text[at:].lstrip())[0]


def body64(value):
    return base64.b64encode(value).decode('ascii')


def php_literal_at(text, at):
    assert text[at] == "'"
    out, at = [], at + 1
    while at < len(text):
        char = text[at]
        if char == "'":
            return ''.join(out), at + 1
        if char == '\\' and at + 1 < len(text) and text[at + 1] in "\\'":
            out.append(text[at + 1])
            at += 2
        else:
            out.append(char)
            at += 1
    raise AssertionError('unterminated generated PHP literal')


def php_after(text, marker):
    at = text.index(marker) + len(marker)
    while text[at].isspace():
        at += 1
    return php_literal_at(text, at)[0]


def header_pair(value):
    if value.endswith(';') and ':' not in value:
        return [value[:-1], '']
    name, content = value.split(':', 1)
    return [name, content[1:] if content.startswith(' ') else content]


def octal_pipe(tokens):
    if tokens[:2] != ['printf', '%b']:
        return None, tokens
    assert len(tokens) > 4 and tokens[3] == '|'
    encoded = tokens[2]
    assert re.fullmatch(r'(?:\\0[0-7]{3})*', encoded)
    data = bytes(int(encoded[i + 2:i + 5], 8) for i in range(0, len(encoded), 5))
    return data, tokens[4:]


def posix_continuations(source):
    # shlex preserves backslash-newline as a newline token, unlike POSIX shell.
    # Strip only unquoted/double-quoted continuations; single-quoted bytes are literal.
    result, quote, at = [], None, 0
    while at < len(source):
        char = source[at]
        if quote != "'" and char == chr(92) and at + 1 < len(source):
            if source[at + 1] == chr(10):
                at += 2
                continue
            result.extend(source[at:at + 2])
            at += 2
            continue
        if quote is None and char in ("'", '"'):
            quote = char
        elif char == quote:
            quote = None
        result.append(char)
        at += 1
    return ''.join(result)


def shell_projection(source, target):
    tokens = shlex.split(posix_continuations(source), posix=True, comments=False)
    pipe_body, tokens = octal_pipe(tokens)
    assert tokens[0] == ('curl' if target == 'curl' else 'http')
    method, url, headers, body = None, None, [], b''
    at = 1
    body_present = pipe_body is not None
    if pipe_body is not None:
        body = pipe_body
    if target == 'curl':
        valued = {'--request', '--url', '--max-time', '--connect-timeout', '--max-redirs', '--header', '--data-raw', '--data-binary', '--proxy', '--proto', '--proto-redir'}
        flags = {'--disable', '--globoff', '--location', '--compressed', '--head'}
        while at < len(tokens):
            flag = tokens[at]
            at += 1
            if flag in flags:
                continue
            assert flag in valued, 'unexpected generated cURL switch'
            value = tokens[at]
            at += 1
            if flag == '--request':
                method = value
            elif flag == '--url':
                url = value
            elif flag == '--header':
                headers.append(header_pair(value))
            elif flag == '--data-raw':
                assert pipe_body is None
                body, body_present = value.encode('utf-8'), True
            elif flag == '--data-binary':
                assert value == '@-' and pipe_body is not None
    else:
        while at < len(tokens) and tokens[at] != '--':
            flag = tokens[at]
            at += 1
            if flag.startswith('--raw='):
                assert pipe_body is None
                body, body_present = flag[len('--raw='):].encode('utf-8'), True
            elif flag in {'--timeout', '--max-redirects'}:
                at += 1
            else:
                assert flag in {'--ignore-stdin', '--ignore-netrc', '--follow'}
        assert tokens[at] == '--'
        method, url = tokens[at + 1:at + 3]
        headers = [header_pair(v) for v in tokens[at + 3:]]
    assert method is not None and url is not None
    return dict(method=method, url=url, headers=headers, bodyBase64=body64(body)), body_present


def python_projection(source):
    tree = ast.parse(source)
    initial = {}
    for statement in tree.body:
        if isinstance(statement, ast.Assign) and len(statement.targets) == 1 and isinstance(statement.targets[0], ast.Name):
            initial[statement.targets[0].id] = statement.value
    method = ast.literal_eval(initial['method'])
    url = ast.literal_eval(initial['current_url'])
    headers = ast.literal_eval(initial['headers'])
    body_node = initial['body']
    if isinstance(body_node, ast.Constant) and body_node.value is None:
        body, present = b'', False
    else:
        assert isinstance(body_node, ast.Call) and isinstance(body_node.func, ast.Attribute)
        assert isinstance(body_node.func.value, ast.Name) and body_node.func.value.id == 'base64' and body_node.func.attr == 'b64decode'
        body, present = base64.b64decode(ast.literal_eval(body_node.args[0]), validate=True), True
    names = {n.func.attr for n in ast.walk(tree) if isinstance(n, ast.Call) and isinstance(n.func, ast.Attribute)}
    assert {'putrequest', 'putheader', 'endheaders', 'getresponse'} <= names
    return dict(method=method, url=url, headers=headers, bodyBase64=body64(body)), present


def javascript_projection(source, target):
    if target == 'axios':
        url = json_after(source, '\n  url: ')
        headers = json_after(source, '\n  headers: Object.fromEntries(')
        body_marker = '\n  data: '
        assert 'transformRequest: [data => data]' in source
    else:
        url = json_after(source, 'await fetch(')
        headers = json_after(source, '\n  headers: ')
        body_marker = '\n  body: '
    method = json_after(source, '\n  method: ')
    body_text = source.split(body_marker, 1)[1]
    if body_text.startswith('undefined'):
        body, present = b'', False
    else:
        value = json_after(body_text, 'Uint8Array.from(atob(')
        body, present = base64.b64decode(value, validate=True), True
    return dict(method=method, url=url, headers=headers, bodyBase64=body64(body)), present


def go_projection(source):
    call = source.split('http.NewRequest(', 1)[1]
    method, end = DECODER.raw_decode(call)
    assert call[end:].startswith(', ')
    url = DECODER.raw_decode(call[end + 2:])[0]
    encoded = json_after(source, 'base64.StdEncoding.DecodeString(')
    body = base64.b64decode(encoded, validate=True)
    headers = []
    for line in source.splitlines():
        if 'req.Header.Add(' in line:
            args = line.split('req.Header.Add(', 1)[1]
            name, end = DECODER.raw_decode(args)
            assert args[end:].startswith(', ')
            headers.append([name, DECODER.raw_decode(args[end + 2:])[0]])
    return dict(method=method, url=url, headers=headers, bodyBase64=body64(body)), None


def php_projection(source):
    method = php_after(source, 'CURLOPT_CUSTOMREQUEST => ')
    url = php_after(source, 'curl_init(')
    at = source.index('CURLOPT_HTTPHEADER => [') + len('CURLOPT_HTTPHEADER => [')
    headers = []
    while source[at] != ']':
        literal, at = php_literal_at(source, at)
        headers.append(header_pair(literal))
        if source[at:at + 2] == ', ':
            at += 2
    if 'CURLOPT_POSTFIELDS' in source:
        body, present = base64.b64decode(php_after(source, 'base64_decode('), validate=True), True
    else:
        body, present = b'', False
    return dict(method=method, url=url, headers=headers, bodyBase64=body64(body)), present


def project(source, target):
    assert len(source.encode('utf-8')) <= MAX_CODE and '\0' not in source
    if target in {'curl', 'httpie'}:
        return shell_projection(source, target)
    if target == 'python':
        return python_projection(source)
    if target in {'fetch', 'node', 'axios'}:
        return javascript_projection(source, target)
    if target == 'go':
        return go_projection(source)
    if target == 'php':
        return php_projection(source)
    raise AssertionError('unknown target')


def syntax_check(source, target):
    """Parser-only invocations, never execute generated statements."""
    if target == 'python':
        ast.parse(source)
        return 'python-ast'
    if target in {'curl', 'httpie'}:
        command = ['/bin/sh', '-n']
    elif target in {'fetch', 'node', 'axios'}:
        node = shutil.which('node')
        if not node:
            return 'unavailable-node-parser'
        command = [node, '--check', '--input-type=module']
    elif target == 'go':
        gofmt = shutil.which('gofmt')
        if not gofmt:
            return 'unavailable-gofmt-parser'
        command = [gofmt]
    elif target == 'php':
        php = shutil.which('php')
        if not php:
            return 'unavailable-php-parser'
        command = [php, '-n', '-l']
    else:
        raise AssertionError('unknown syntax target')
    result = subprocess.run(command, input=source.encode(), stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=5, check=False)
    assert result.returncode == 0 and len(result.stdout) <= MAX_CODE + 65536 and len(result.stderr) <= 65536, 'target syntax parser rejected generated source'
    return pathlib.Path(command[0]).name + '-parse-only'


def pointer(value, path):
    for key in path.lstrip('/').split('/'):
        key = key.replace('~1', '/').replace('~0', '~')
        value = value[int(key)] if isinstance(value, list) else value[key]
    return value


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--probe', required=True, type=pathlib.Path)
    parser.add_argument('--syntax', action='store_true', help='Run available parser-only sh/node/gofmt/php syntax checks, never generated programs')
    parser.add_argument('--report', required=True, type=pathlib.Path)
    args = parser.parse_args()
    fixture = pathlib.Path(__file__).parent / 'fixtures/research-contract.json'
    data = fixture.read_bytes()
    assert hashlib.sha256(data).hexdigest() == FIXTURE_SHA, 'independent fixture changed'
    cases = json.loads(data)
    start, checks, failures, syntax = time.monotonic(), [], [], []
    def call(value):
        assert time.monotonic() - start < 120, 'oracle wall-time bound reached'
        payload = json.dumps(value, ensure_ascii=False).encode()
        assert len(payload) <= 2 * 1024 * 1024
        result = subprocess.run([str(args.probe.resolve())], input=payload, stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=5, check=False)
        assert result.returncode == 0 and len(result.stdout) <= 6 * 1024 * 1024 and len(result.stderr) <= 65536, 'bounded pure probe failed'
        return json.loads(result.stdout)
    def record(name, action):
        try:
            action()
            checks.append(name)
        except Exception as exc:
            # Only fixture names and exception types; no credentials, generated code or raw responses.
            failures.append({'name': name, 'exception': type(exc).__name__})
    for case in cases['parseCases']:
        def check(case=case):
            result = call({'action': 'parse', 'command': case['command']})['ok']
            for path, expected in case['expectedFields'].items():
                assert pointer(result, path) == expected, 'literal independent import field differs'
        record(case['name'], check)
    for case in cases['invalidCases']:
        def check(case=case):
            assert call({'action': 'parse', 'command': case['command']})['error']['class'] == case['errorClass']
        record(case['name'], check)
    for case in cases['codegenCases']:
        def check(case=case):
            result = call({'action': 'generate', 'request': case['request'], 'target': case['target']})
            if 'errorClass' in case:
                assert result['error']['class'] == case['errorClass']
            else:
                actual, present = project(result['ok']['text'], case['target'])
                if args.syntax:
                    syntax.append({'name': case['name'], 'parser': syntax_check(result['ok']['text'], case['target'])})
                assert actual == case['expectedWire'], 'literal source projection differs'
                assert present is not False
        record(case['name'], check)
    # Additional independent literal octets, deliberately not derived from generated output.
    request = json.loads(json.dumps(cases['codegenCases'][0]['request']))
    binary = bytes([0, 255, 13, 10, 39, 36, 92, 127])
    request['body'] = {'mode': 'text', 'base64': body64(binary)}
    expected = dict(method=request['method'], url=request['url'], headers=[[h['name'], h['value']] for h in request['headers']], bodyBase64=body64(binary))
    for target in ('curl', 'fetch', 'axios', 'httpie', 'python', 'node', 'go', 'php'):
        def check(target=target):
            generated = call({'action': 'generate', 'request': request, 'target': target})['ok']
            actual, present = project(generated['text'], target)
            assert actual == expected and present is not False
        record('binary-literal-' + target, check)
    # Original independent review cases; frozen research fixture remains untouched.
    for name, command, expected in [
        ('bundle-head-location', 'curl -IL https://example.invalid', {'method':'HEAD','follow':True}),
        ('bundle-get-silent', "curl -Gs --data-urlencode 'x=two words' https://example.invalid", {'method':'GET','url':'https://example.invalid?x=two%20words'}),
    ]:
        def check(command=command, expected=expected):
            value=call({'action':'parse','command':command})['ok']
            assert value['method']==expected['method']
            if 'follow' in expected: assert value['redirects']['follow']==expected['follow']
            if 'url' in expected: assert value['url']==expected['url']
        record(name,check)
    for name, command in [('bare-lf', 'curl https://example.invalid\n--data x'),('bare-crlf','curl https://example.invalid\r\n--data x')]:
        def check(command=command):
            assert call({'action':'parse','command':command})['error']['class']=='shell-syntax'
        record(name,check)
    unicode_request=json.loads(json.dumps(cases['codegenCases'][0]['request']))
    unicode_request['headers']=[{'name':'X-Name','value':'café 密','enabled':True}]
    for target in ('fetch','node','axios','httpie'):
        def check(target=target):
            assert call({'action':'generate','request':unicode_request,'target':target})['error']['class']=='unsupported-target-projection'
        record('nonascii-header-explicit-'+target,check)
    def python_utf8_header():
        import http.client
        source=call({'action':'generate','request':unicode_request,'target':'python'})['ok']['text']
        tree=ast.parse(source)
        matches=[node for node in ast.walk(tree) if isinstance(node,ast.Call) and isinstance(node.func,ast.Attribute) and node.func.attr=='putheader' and len(node.args)==2 and isinstance(node.args[0],ast.Name) and node.args[0].id=='name']
        assert len(matches)==1
        value=matches[0].args[1]
        assert isinstance(value,ast.Call) and isinstance(value.func,ast.Attribute) and isinstance(value.func.value,ast.Name) and value.func.value.id=='value' and value.func.attr=='encode' and ast.literal_eval(value.args[0])=='utf-8'
        # Handwritten standard-library buffer experiment; never endheaders/connect/send.
        connection=http.client.HTTPConnection('example.invalid')
        def deny_connection(): raise AssertionError('oracle must not connect')
        connection.connect=deny_connection
        connection.putrequest('GET','/')
        connection.putheader('X-Name','café 密'.encode('utf-8'))
        assert connection._buffer[-1]==b'X-Name: caf\xc3\xa9 \xe5\xaf\x86'
        connection.close()
    record('python-utf8-header-buffer',python_utf8_header)
    for name, command, rejects in [
        ('go-user-agent-suppressed',"curl -H 'User-Agent:' https://example.invalid",False),
        ('go-user-agent-empty',"curl -H 'User-Agent;' https://example.invalid",True),
        ('go-user-agent-repeated',"curl -H 'User-Agent: one' -H 'user-agent: two' https://example.invalid",True),
    ]:
        def check(command=command,rejects=rejects):
            request=call({'action':'parse','command':command})['ok']
            result=call({'action':'generate','request':request,'target':'go'})
            if rejects: assert result['error']['class']=='unsupported-target-projection'
            else: assert 'req.Header["User-Agent"] = []string{}' in result['ok']['text']
        record(name,check)
    for name,url,rejects in [('python-unicode-url','https://example.invalid/é?x=密',True),('python-encoded-url','https://example.invalid/%C3%A9?x=%E5%AF%86',False)]:
        def check(url=url,rejects=rejects):
            request=json.loads(json.dumps(cases['codegenCases'][0]['request']));request['url']=url
            result=call({'action':'generate','request':request,'target':'python'})
            if rejects: assert result['error']['class']=='unsupported-target-projection'
            else: assert python_projection(result['ok']['text'])[0]['url']==url
        record(name,check)
    report = {'status': 'passed' if not failures else 'failed', 'scope': 'independent import fields and literal generated-source projection only; no target runtime or endpoint execution', 'fixtureSha256': FIXTURE_SHA, 'oracleSha256': hashlib.sha256(pathlib.Path(__file__).read_bytes()).hexdigest(), 'passed': len(checks), 'syntaxChecks': syntax, 'checks': checks, 'failures': failures, 'elapsedSeconds': round(time.monotonic() - start, 3), 'notVerified': ['target runtime semantics', 'HTTP wire behavior', 'TLS', 'native UI', 'clipboard', 'transport cancellation']}
    args.report.parent.mkdir(parents=True, exist_ok=True)
    args.report.write_text(json.dumps(report, indent=2) + '\n')
    print(json.dumps({'status': report['status'], 'passed': len(checks), 'failed': len(failures)}))
    raise SystemExit(1 if failures else 0)

if __name__ == '__main__':
    main()
