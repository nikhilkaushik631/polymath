#!/usr/bin/env python3
"""Derive runtime data-only requests from frozen independent literals, no app/network."""
import base64
import hashlib
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
SOURCE = HERE / 'request-workspaces-research/fixtures-proposal.json'
SOURCE_SHA = '8a9edd1b97a8ecc0de7f65536e4cfcbf19d15269b3607c9b6a5e54fc980d1d55'
assert hashlib.sha256(SOURCE.read_bytes()).hexdigest() == SOURCE_SHA
raw = json.loads(SOURCE.read_text())
inline = json.loads((HERE.parent.parent / 'crates/request-tools/tests/fixtures/inline-adapter.json').read_text())
compact = lambda value: json.dumps(value, ensure_ascii=False, separators=(',', ':'))
quoted_source_fragment = lambda value: json.dumps(value, ensure_ascii=False)[1:-1]
cases, invalid = [], []

def positive(name, tool, request, fields, fragments=()):
    case = {'name': name, 'id': tool, 'input': compact(request), 'parameters': {},
            'expectedExtension': 'json', 'expected': {'type': 'json_fields', 'fields': fields}}
    if fragments:
        case['expectedContains'] = [quoted_source_fragment(v) for v in fragments]
    cases.append(case)

def negative(name, tool, request, error):
    invalid.append({'name':name,'id':tool,'input':compact(request),'parameters':{},'errorContains':error+':','errorClass':error})

for n, case in enumerate(raw['parseCases']):
    tool = 'http-client' if n % 2 == 0 else 'curl-converter'
    positive('import-'+case['name'], tool, {'operation':'import','command':case['command']},
             {'/operation':'import', **{'/request'+key:value for key,value in case['expectedFields'].items()}})
for case in raw['invalidCases']:
    negative('import-'+case['name'],'curl-converter',{'operation':'import','command':case['command']},case['errorClass'])
request = raw['codegenCases'][0]['request']
positive('validate-complete-model','http-client',{'operation':'validate','request':request},{'/operation':'validate','/valid':True})
languages={'curl':'shell','fetch':'javascript','axios':'javascript','httpie':'shell','python':'python','node':'javascript','go':'go','php':'php'}
for case in raw['codegenCases']:
    op={'operation':'generate','request':case['request'],'target':case['target']}
    if 'errorClass' in case:
        negative(case['name'],'curl-converter',op,case['errorClass'])
        continue
    # Literal raw body/source markers, not a substitute for the independent AST oracle.
    payload = base64.b64decode(case['expectedWire']['bodyBase64'],validate=True)
    fragment = payload.decode('utf-8') if case['target'] in ('curl','httpie') else case['expectedWire']['bodyBase64']
    positive(case['name'],'curl-converter',op,{'/operation':'generate','/code/target':case['target'],'/code/language':languages[case['target']]},[fragment])
for name, command, fields in [
    ('bundle-head-location','curl -IL https://example.invalid',{'/request/method':'HEAD','/request/redirects/follow':True}),
    ('bundle-get-silent',"curl -Gs --data-urlencode 'x=two words' https://example.invalid",{'/request/method':'GET','/request/url':'https://example.invalid?x=two%20words'}),
    ('compressed-explicit','curl --compressed https://example.invalid',{'/request/compressed':True}),
]:
    positive(name,'http-client',{'operation':'import','command':command},{'/operation':'import',**fields})
utf8_request = json.loads(json.dumps(request))
utf8_request['headers']=[{'name':'X-Name','value':'café 密','enabled':True}]
positive('python-utf8-header','curl-converter',{'operation':'generate','target':'python','request':utf8_request},{'/operation':'generate','/code/target':'python'},["connection.putheader(name, value.encode('utf-8'))",'café 密'])
suppressed = json.loads(json.dumps(request));suppressed['headers']=[];suppressed['suppressedHeaders']=['user-agent']
positive('go-user-agent-suppression','curl-converter',{'operation':'generate','target':'go','request':suppressed},{'/operation':'generate','/code/target':'go'},['req.Header["User-Agent"] = []string{}'])
binary = bytes([0,255,13,10,39,36,92,127])
binary_request=json.loads(json.dumps(request));binary_request['body']={'mode':'text','base64':base64.b64encode(binary).decode()}
for target in languages:
    fragment=''.join('\\0%03o'%v for v in binary) if target in ('curl','httpie') else binary_request['body']['base64']
    positive('binary-literal-'+target,'curl-converter',{'operation':'generate','target':target,'request':binary_request},{'/operation':'generate','/code/target':target},[fragment])
for case in inline['invalidCases']:
    if case['name']=='unknown-route':
        continue  # Registry lookup rejects unknown IDs before the core; unit-only case.
    negative('adapter-'+case['name'],case['id'],case['input'],case['errorClass'])
for name,newline in [('bare-lf','\n'),('bare-crlf','\r\n')]:
    negative(name,'curl-converter',{'operation':'import','command':'curl https://example.invalid'+newline+'--data x'},'shell-syntax')
for target in ('fetch','node','axios','httpie'):
    negative('nonascii-header-'+target,'curl-converter',{'operation':'generate','target':target,'request':utf8_request},'unsupported-target-projection')
nonascii=json.loads(json.dumps(request));nonascii['url']='https://example.invalid/é?x=密'
negative('python-nonascii-url','curl-converter',{'operation':'generate','target':'python','request':nonascii},'unsupported-target-projection')
for name,headers in [('go-empty-user-agent',[{'name':'User-Agent','value':'','enabled':True}]),('go-duplicate-user-agent',[{'name':'User-Agent','value':'one','enabled':True},{'name':'user-agent','value':'two','enabled':True}])]:
    model=json.loads(json.dumps(request));model['headers']=headers
    negative(name,'curl-converter',{'operation':'generate','target':'go','request':model},'unsupported-target-projection')
result={'schemaVersion':1,'scope':'Data-only import/validate/code generation. No Send, endpoint execution, native clipboard/dialog or external target program execution.',
        'provenance':{'source':'request-workspaces-research/fixtures-proposal.json','sourceSha256':SOURCE_SHA,'generator':Path(__file__).name,'derivation':'Structural operation wrapping and JSON-pointer prefixing only for frozen import/rejection cases. Source markers use independent literal raw bytes and Python JSON escaping; additional original review cases are separately named. No production outputs used.','sourceMarkerLimit':'Markers plus metadata do not establish executable target/wire parity; retain114-case independent AST/source oracle evidence separately.'},
        'cases':cases,'invalidCases':invalid,
        'resourceAssertions':['production inline::tests::serialized_input_is_bounded_before_parsing','production inline::tests::bounded_writer_preserves_prefix_and_never_crosses_limit','production inline::tests::generated_source_can_fit_while_escaped_json_explicitly_exceeds_transport_cap']}
path=HERE/'utilities-request-workspaces.json';path.write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n')
print(json.dumps({'positive':len(cases),'negative':len(invalid),'bytes':path.stat().st_size,'sha256':hashlib.sha256(path.read_bytes()).hexdigest()}))
