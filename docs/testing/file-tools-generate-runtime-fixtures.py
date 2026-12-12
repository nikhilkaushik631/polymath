#!/usr/bin/env python3
"""Derive original independent inline expectations without calling Polymath.

Hash/HMAC: Python hashlib/hmac; sizes: exact Python integers; archives: Python
zipfile; all other expectations are literal original author-defined values.
The legacy fixtures and original inline gate remain unchanged.
"""
import base64,hashlib,hmac,io,json,zipfile
from pathlib import Path
out=Path(__file__).resolve().parent
cases=[]
b64=lambda b:base64.b64encode(b).decode()
def add(name,tool,request,expected=None,error=None,zip_members=None):cases.append(dict(name=name,tool=tool,request=request,expected=expected,error=error,zip_members=zip_members))
def stored(members):
    target=io.BytesIO()
    with zipfile.ZipFile(target,'w',compression=zipfile.ZIP_STORED)as z:
        for name,data in members:
            info=zipfile.ZipInfo(name,(1980,1,1,0,0,0));info.external_attr=(0o40755 if name.endswith('/') else 0o100644)<<16;z.writestr(info,data)
    return target.getvalue()
members=[('folder/',b''),('folder/hello.txt',b'abc'),('other.bin',b'\x00\xff')];archive=b64(stored(members))
for source in ['', 'abc', 'नमस्ते 🌍']:
    expected={name:{'hex':getattr(hashlib,name)(source.encode()).hexdigest(),'base64':b64(getattr(hashlib,name)(source.encode()).digest())}for name in ['sha1','sha256','sha384','sha512']}
    add('text-hash-'+str(len(source)),'file-hash',{'operation':'hash','source':{'kind':'text','text':source}}, {'digests':expected,'size':len(source.encode())})
add('text-hmac','file-hash',{'operation':'hash','source':{'kind':'text','text':'abc'},'key':'secret'}, {'digests':{name:{'hex':hmac.new(b'secret',b'abc',name).hexdigest()}for name in ['sha1','sha256','sha384','sha512']}})
add('binary-hash','file-hash',{'operation':'hash','source':{'kind':'bytes','base64':'AP8='},'encoding':'Base64','uppercase':True},{'display':{'sha256':b64(hashlib.sha256(b'\0\xff').digest())}})
add('exact-compare','file-compare',{'operation':'compare','leftBase64':'YWJj','rightBase64':'YVhjZA=='},{'equal':False,'differingBytes':2,'firstDifference':1,'sizeA':3,'sizeB':4})
for route in ['file-size-analyzer','folder-inspector']:
    add(route+'-exact',route,{'operation':'summarize','entries':[{'path':'labels/large.bin','size':'9007199254740993'},{'path':'labels/small.txt','size':'7'}]},{'totalBytes':'9007199254741000','fileCount':2})
add('hex-window','hex-viewer',{'operation':'window','bytesBase64':'YWJjZA==','offset':'1','length':2,'rowBytes':8},{'bytesBase64':'YmM=','offset':1,'size':4})
add('hex-overlap','hex-viewer',{'operation':'search','bytesBase64':'YWFhYWE=','query':'aa','mode':'Text','limit':2},{'offsets':[0,1],'truncated':True,'nextStart':2})
add('hex-continued','hex-viewer',{'operation':'search','bytesBase64':'YWFhYWE=','query':'aa','mode':'Text','start':'2','limit':2},{'offsets':[2,3],'truncated':False,'nextStart':None})
add('int64-exact','hex-viewer',{'operation':'inspect','bytesBase64':'/////////38='},{'int64LE':'9223372036854775807'})
add('hex-empty-dump','hex-viewer',{'operation':'dump','bytesBase64':''},{'text':'','extension':'txt'})
add('zip-list','zip-create',{'operation':'list','archiveBase64':archive},{'entries':[{'index':0,'path':'folder/','directory':True},{'index':1,'path':'folder/hello.txt','size':3},{'index':2,'path':'other.bin','size':2}]})
add('zip-extract-one','zip-create',{'operation':'extract','archiveBase64':archive,'indices':[1],'expandedBudget':'3'},{'files':[{'path':'folder/hello.txt','directory':False,'bytesBase64':'YWJj'}],'expandedBytes':'3'})
add('zip-extract-none','zip-create',{'operation':'extract','archiveBase64':archive,'indices':[],'expandedBudget':'0'},{'files':[],'expandedBytes':'0'})
for level in [0,1,6,9]:
    add('zip-create-'+str(level),'zip-create',{'operation':'create','level':level,'entries':[{'path':name,'directory':True}if name.endswith('/')else{'path':name,'bytesBase64':b64(data)}for name,data in members]}, {'entryCount':3,'extension':'zip'},zip_members=[(name,b64(data),0 if name.endswith('/')or level==0 else 8)for name,data in members])
add('zip-repack-selected','zip-create',{'operation':'repack','archiveBase64':archive,'indices':[2],'expandedBudget':'2','level':6},{'entryCount':1},zip_members=[('other.bin','AP8=',8)])
for name,tool,request,error in [
    ('wrong-route','file-compare',{'operation':'list','archiveBase64':''},'invalid-option'),
    ('unknown-field','file-compare',{'operation':'compare','leftBase64':'','rightBase64':'','path':'/etc/passwd'},'invalid-input'),
    ('filesystem-source','file-hash',{'operation':'hash','source':{'kind':'file','path':'/etc/passwd'}},'invalid-input'),
    ('binary-hmac','file-hash',{'operation':'hash','source':{'kind':'bytes','base64':'YWJj'},'key':'key'},'invalid-option'),
    ('missing-hmac-key','file-hash',{'operation':'hash','source':{'kind':'text','text':'abc'},'key':''},'missing-key'),
    ('invalid-base64','file-compare',{'operation':'compare','leftBase64':'abc','rightBase64':''},'invalid-input'),
    ('invalid-count','folder-inspector',{'operation':'summarize','entries':[{'path':'a','size':'1e6'}]},'invalid-input'),
    ('hex-bad-width','hex-viewer',{'operation':'window','bytesBase64':'YWJj','rowBytes':7},'invalid-option'),
    ('hex-empty-inspector','hex-viewer',{'operation':'inspect','bytesBase64':''},'invalid-offset'),
    ('zip-too-small-budget','zip-create',{'operation':'extract','archiveBase64':archive,'indices':[1],'expandedBudget':'2'},'expansion-budget'),
    ('zip-too-large-budget','zip-create',{'operation':'extract','archiveBase64':archive,'indices':[1],'expandedBudget':'786433'},'resource-limit'),
    ('zip-duplicate-index','zip-create',{'operation':'extract','archiveBase64':archive,'indices':[1,1],'expandedBudget':'6'},'duplicate-path'),
    ('zip-unsafe-path','zip-create',{'operation':'create','entries':[{'path':'../x','bytesBase64':''}]},'unsafe-path'),
    ('zip-directory-content','zip-create',{'operation':'create','entries':[{'path':'folder/','directory':True,'bytesBase64':'YWJj'}]},'invalid-input'),
    ('decoded-budget','file-hash',{'operation':'hash','source':{'kind':'text','text':'a'*(768*1024+1)}},'resource-limit'),
    ('hex-output-budget','hex-viewer',{'operation':'dump','bytesBase64':b64(bytes(300*1024)),'rowBytes':8},'resource-limit')]:add(name,tool,request,error=error)

def leaves(value, path=""):
    if isinstance(value,dict):
        return {p:v for k,item in value.items() for p,v in leaves(item,path+"/"+k.replace("~","~0").replace("/","~1")).items()}
    if isinstance(value,list) and value:
        return {p:v for i,item in enumerate(value) for p,v in leaves(item,path+"/"+str(i)).items()}
    return {path:value}
positive=[];negative=[];seen=set()
for case in cases:
    base={"name":case["name"],"id":case["tool"],"input":json.dumps(case["request"],ensure_ascii=False,separators=(",",":")),"parameters":{}}
    if case["error"]:
        base["errorContains"]=case["error"];negative.append(base);continue
    base["expectedExtension"]="json"
    if case["zip_members"]:
        base["expected"]={"type":"zip_archive","fields":case["expected"],"members":[{"path":p,"base64":b,"method":m} for p,b,m in case["zip_members"]]}
    elif case["tool"] not in seen:
        base["expected"]={"type":"json_fields","fields":leaves(case["expected"])}
        # Retain exact array lengths in the runtime oracle as well as leaf
        # projections compatible with native all-forms' first-case checker.
        base["expectedJsonSubset"]=case["expected"]
    else:base["expected"]={"type":"json_subset","value":case["expected"]}
    seen.add(case["tool"])
    positive.append(base)
document={"schemaVersion":1,"scope":"Bounded data-only runtime API; no native paths, pickers, clipboard, or streaming-large-file acceptance.","provenance":{"source":"artifacts/file-tools-prototype-verification/inline-api-gate.py","sourceSha256":"96afe59105aca8e28e534da6e6936b51ef812264add274e384f43fc3f436966c","oracle":"Independent Python stdlib hashlib/hmac/integer arithmetic/zipfile plus original literal expectations. No production output was used to derive these values.","derivation":"Original 21 positive and 16 rejection requests/expectations preserved; object subset assertions retain required keys and arrays retain exact length/order. ZIP outputs are independently reopened; compressed-byte equality is deliberately not asserted.","generator":"file-tools-generate-runtime-fixtures.py"},"cases":positive,"invalidCases":negative}
assert len(positive)==21 and len(negative)==16
output=out/"file-tools-runtime-fixtures.json";output.write_text(json.dumps(document,ensure_ascii=False,indent=2)+"\n")
print(json.dumps({"positive":len(positive),"rejections":len(negative),"tools":len({case['id']for case in positive}),"bytes":output.stat().st_size,"sha256":hashlib.sha256(output.read_bytes()).hexdigest()}))
