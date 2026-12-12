#!/usr/bin/env python3
"""Original synthetic contract fixtures; no Polymath/reference execution or network."""
import base64, hashlib, json
from pathlib import Path
from urllib.parse import quote
out=Path(__file__).resolve().parent
b64=lambda value:base64.b64encode(value if isinstance(value,bytes) else value.encode()).decode()
parse=[];reject=[];code=[];transport=[]
def p(name,command,fields):parse.append({'name':name,'command':command,'expectedFields':fields})
def r(name,command,error):reject.append({'name':name,'command':command,'errorClass':error})
url='https://example.invalid/api?x=1&x=2'
p('get-repeat-query',f"curl '{url}'",{'/method':'GET','/url':url,'/headers':[],'/body/mode':'none','/body/base64':'','/redirects/follow':False})
for method in ['GET','POST','PUT','PATCH','DELETE','HEAD','OPTIONS']:
 p('method-'+method,f'curl -X {method.lower()} https://example.invalid/',{'/method':method,'/url':'https://example.invalid/'})
p('attached-short-and-long-equals',"curl --url=https://example.invalid/ -XPOST -H'X-A: one' --data-raw=abc",{'/method':'POST','/headers/0/name':'X-A','/headers/0/value':'one','/body/base64':b64('abc')})
p('lf-continuation',"curl \\\n'https://example.invalid/' \\\n-H 'X-A: one'",{'/method':'GET','/headers/0/value':'one'})
p('crlf-continuation',"curl \\\r\n'https://example.invalid/'",{'/url':'https://example.invalid/'})
p('quote-concatenation',"curl https://example.invalid/ --data-raw 'a'\"b\"c",{'/body/base64':b64('abc')})
p('literal-single-quoted-expansions',"curl https://example.invalid/ --data-raw '$HOME $(id) `id`;x'",{'/body/base64':b64('$HOME $(id) `id`;x')})
p('double-quoted-ordinary-backslash',r'curl https://example.invalid/ --data-raw "a\qb"',{'/body/base64':b64('a\\qb')})
p('explicit-empty-data',"curl https://example.invalid/ -d ''",{'/method':'POST','/body/base64':''})
p('repeated-inline-data',"curl https://example.invalid/ -d 'a=1' -d 'a=2'",{'/body/base64':b64('a=1&a=2')})
p('raw-at-is-data',"curl https://example.invalid/ --data-raw '@not-a-file'",{'/body/base64':b64('@not-a-file')})
p('raw-crlf-unicode',"curl https://example.invalid/ --data-binary 'é\r\n密'",{'/body/base64':b64('é\r\n密')})
for name,arg,expected in [('named','name=two words&x','name='+quote('two words&x',safe='')),('nameless','=é/密',quote('é/密',safe='')),('plain','two words',quote('two words',safe=''))]:
 p('urlencode-'+name,f"curl https://example.invalid/ --data-urlencode '{arg}'",{'/body/base64':b64(expected)})
p('json-large-number',"curl https://example.invalid/ --json '{\"n\":9007199254740993}'",{'/method':'POST','/body/mode':'json','/body/base64':b64('{"n":9007199254740993}')})
p('json-pieces',"curl https://example.invalid/ --json '{\"n\":' --json '1}'",{'/body/base64':b64('{"n":1}')})
p('duplicate-header-order',"curl https://example.invalid/ -H 'X-A: one' -H 'x-a: two'",{'/headers':[{'name':'X-A','value':'one','enabled':True},{'name':'x-a','value':'two','enabled':True}]})
p('empty-and-suppressed-header',"curl https://example.invalid/ -H 'X-Empty;' -H 'Accept:'",{'/headers':[{'name':'X-Empty','value':'','enabled':True}],'/suppressedHeaders':['accept']})
p('basic-auth-utf8',"curl https://example.invalid/ -u 'é:密:x'",{'/headers/0/name':'Authorization','/headers/0/value':'Basic '+b64('é:密:x')})
p('explicit-cookie-user-agent-referer',"curl https://example.invalid/ -b 'a=1; b=2' -A 'Agent/1' -e https://example.invalid/ref",{'/headers':[{'name':'Cookie','value':'a=1; b=2','enabled':True},{'name':'User-Agent','value':'Agent/1','enabled':True},{'name':'Referer','value':'https://example.invalid/ref','enabled':True}]})
p('get-encoded-data',"curl 'https://example.invalid/?old=1' -G --data-urlencode 'a=two words'",{'/method':'GET','/url':'https://example.invalid/?old=1&a=two%20words','/body/mode':'none','/body/base64':''})
p('redirect-timeout-policy',"curl https://example.invalid/ -L --max-redirs 3 --max-time 5.125 --connect-timeout 1.5",{'/redirects/follow':True,'/redirects/max':3,'/timeoutMs':5125,'/connectTimeoutMs':1500})
p('options-end',"curl -- https://example.invalid/",{'/url':'https://example.invalid/'})
p('output-is-note',"curl https://example.invalid/ -o /synthetic/never-written -w '%{status}'",{'/method':'GET','/url':'https://example.invalid/'})
p('head',"curl -I https://example.invalid/",{'/method':'HEAD','/body/mode':'none'})
for name,command,error in [
 ('unclosed',"curl 'https://example.invalid",'invalid-syntax'),('missing-value','curl https://example.invalid/ -H','missing-option-value'),
 ('attached-unknown','curl https://example.invalid/ --unknown=value','unsupported-option'),('bare-command','https://example.invalid/','invalid-command'),
 ('two-urls','curl https://one.invalid/ https://two.invalid/','multiple-transfers'),('semicolon','curl https://example.invalid/ ; echo x','shell-syntax'),
 ('pipe','curl https://example.invalid/ | cat','shell-syntax'),('redirect','curl https://example.invalid/ > out','shell-syntax'),
 ('env','curl "$URL"','shell-expansion'),('command-expansion','curl https://example.invalid/ -d "$(id)"','shell-expansion'),
 ('backtick','curl https://example.invalid/ -d "`id`"','shell-expansion'),('ansi-c',"curl https://example.invalid/ -d $'a\\n'",'unsupported-shell-dialect'),
 ('file-body','curl https://example.invalid/ --data-binary @secret','file-reference'),('stdin-body','curl https://example.invalid/ -d @-','file-reference'),
 ('file-json','curl https://example.invalid/ --json @secret','file-reference'),('file-header','curl https://example.invalid/ -H @headers','file-reference'),
 ('file-urlencode','curl https://example.invalid/ --data-urlencode name@secret','file-reference'),('cookie-file','curl https://example.invalid/ -b cookies.txt','file-reference'),
 ('basic-prompt','curl https://example.invalid/ -u user','interactive-auth'),('auth-conflict',"curl https://example.invalid/ -u u:p -H 'Authorization: Bearer token'",'conflicting-auth'),
 ('header-injection',"curl https://example.invalid/ -H 'X-A: one\r\nX-B: two'",'invalid-header'),('framing',"curl https://example.invalid/ -H 'Content-Length: 9'",'transport-header'),
 ('head-body',"curl https://example.invalid/ -I -d abc",'method-body-conflict'),('get-body',"curl https://example.invalid/ -X GET -d abc",'method-body-conflict'),
 ('custom-method','curl https://example.invalid/ -X PROPFIND','unsupported-method'),('json-data-mix',"curl https://example.invalid/ --json '{}' -d x",'conflicting-body-options'),
 ('get-raw-space',"curl https://example.invalid/ -G -d 'a=two words'",'invalid-query-data'),('userinfo','curl https://u:p@example.invalid/','url-userinfo'),
 ('fragment','curl https://example.invalid/#fragment','url-fragment'),('scheme','curl file:///synthetic','unsupported-scheme'),
 ('zero-timeout','curl https://example.invalid/ --max-time 0','invalid-timeout'),('fraction-sub-ms','curl https://example.invalid/ --max-time 0.0001','invalid-timeout'),
 ('too-many-redirects','curl https://example.invalid/ -L --max-redirs 11','invalid-redirect-limit'),('nul','curl https://example.invalid/ -d "a\0b"','invalid-syntax')]:r(name,command,error)
for flag in ['--proxy http://proxy.invalid','--insecure','--config /synthetic/config','--netrc','--cert /synthetic/cert','--key /synthetic/key','--upload-file /synthetic/file','--form a=b','--retry 2','--parallel','--resolve example.invalid:443:127.0.0.1','--unix-socket /synthetic/socket','--cookie-jar /synthetic/cookies','--next https://two.invalid/']:
 r('unsupported-'+flag.split()[0][2:],'curl https://example.invalid/ '+flag,'unsupported-option')
request={'method':'POST','url':url,'headers':[{'name':'X-Note','value':'quote " and slash \\','enabled':True},{'name':'Content-Type','value':'application/json','enabled':True}], 'body':{'mode':'json','base64':b64('{"n":9007199254740993,"text":"é\\n"}\r\n')},'redirects':{'follow':False,'max':5},'timeoutMs':30000,'connectTimeoutMs':10000}
for target in ['curl','fetch','axios','httpie','python','node','go','php']:
 code.append({'name':'exact-payload-'+target,'target':target,'request':request,'expectedWire':{'method':'POST','url':url,'headers':[[h['name'],h['value']]for h in request['headers']],'bodyBase64':request['body']['base64']},'assertions':['No code execution in app','No ambient credentials/config references','Complete Copy/Save bytes','Body preserves numeric lexeme and CRLF; independent interceptor must see exact bytes']})
for target in ['fetch','axios','httpie','node']:
 code.append({'name':'duplicate-rejected-'+target,'target':target,'request':dict(request,headers=[{'name':'X-A','value':'one','enabled':True},{'name':'x-a','value':'two','enabled':True}]),'errorClass':'unsupported-target-projection'})
for name,scenario,expected in [
 ('no-implicit-network',{'events':['open','edit','import','generate-code','copy-code']},{'requests':0}),
 ('send-once',{'events':['explicit-send','complete']},{'requests':1,'currentResult':True}),
 ('cancel-before-send',{'events':['explicit-send','cancel','transport-ready']},{'requests':0,'state':'cancelled'}),
 ('cancel-late-result',{'events':['explicit-send','headers','cancel','late-body']},{'currentResult':False,'state':'cancelled'}),
 ('overall-timeout',{'clockMs':[0,29999,30000],'transport':'pending'},{'stateAt29999':'running','stateAt30000':'timeout'}),
 ('connect-timeout',{'clockMs':[0,10000],'transport':'connect-pending'},{'stateAt10000':'connect-timeout'}),
 ('budget-exact',{'limitBytes':1048576,'chunks':[524288,524288]},{'complete':True,'bytes':1048576}),
 ('budget-exceeded',{'limitBytes':1048576,'chunks':[524288,524289]},{'complete':False,'errorClass':'response-limit','saveEnabled':False}),
 ('inflate-budget',{'wireBytes':1024,'decodedBytes':1048577,'limitBytes':1048576},{'errorClass':'response-limit'}),
 ('json-precision',{'responseBase64':b64('{"n":9007199254740993}')},{'rawBodyBase64':b64('{"n":9007199254740993}'),'prettyNumberLexeme':'9007199254740993'}),
 ('invalid-utf8',{'responseBase64':b64(b'\0\xff')},{'rawBodyBase64':b64(b'\0\xff'),'textCopyEnabled':False,'rawSaveEnabled':True}),
 ('cross-origin-redirect',{'status':302,'from':'https://one.invalid/','to':'https://two.invalid/','headers':['Authorization','Cookie','X-Note']},{'forwardedHeaders':['X-Note']}),
 ('stale-ticket',{'events':['send-ticket1','edit','send-ticket2','complete-ticket1']},{'ticket1Accepted':False}),
 ('certificate-failure',{'transport':'invalid-certificate'},{'errorClass':'tls','insecureRetry':False})]:transport.append({'name':name,'scenario':scenario,'expected':expected})
doc={'schemaVersion':1,'status':'independent-proposal-not-implementation-fixtures','provenance':'Original literal commands and scenarios. Python Base64/urllib percent encoding/integer arithmetic only; never executes shell, Polymath or reference code. Header names/values and byte payloads are exact; codegen expectedWire needs independent target interceptors before acceptance.','parseCases':parse,'invalidCases':reject,'codegenCases':code,'transportCases':transport,'resourceCases':[{'field':'commandUtf8Bytes','limit':1048576},{'field':'urlUtf8Bytes','limit':16384},{'field':'headerRows','limit':128},{'field':'headerUtf8Bytes','limit':65536},{'field':'generatedCodeBytes','limit':4194304}]}
p=out/'fixtures-proposal.json';p.write_text(json.dumps(doc,ensure_ascii=False,indent=2)+'\n')
print(json.dumps({'parse':len(parse),'rejections':len(reject),'codegen':len(code),'transport':len(transport),'bytes':p.stat().st_size,'sha256':hashlib.sha256(p.read_bytes()).hexdigest()}))
