#!/usr/bin/env python3
"""Independent follow-up vectors; does not change the first frozen catalogue."""
import base64,hashlib,io,json,pathlib,struct,zipfile
root=pathlib.Path(__file__).resolve().parent
b64=lambda b:base64.b64encode(b).decode('ascii')
cases=[]
def add(tool,name,request,expected): cases.append(dict(tool=tool,name=name,request=request,expected=expected))
for mode,query,expect in [('Auto','4142',b'AB'),('Auto','41 42',b'AB'),('Auto','0x41:0x42',b'AB'),('Auto','41-42',b'AB'),('Auto','abc',b'abc'),('Auto',' é ',' é '.encode()),('Text','4142',b'4142'),('Hex','0x41, 42',b'AB'),('Hex','f',None),('Hex','0x',None),('Text','',None)]:
 add('hex-viewer','parse-'+str(len(cases)),{'mode':mode,'query':query},{'bytesBase64':None if expect is None else b64(expect),'invalid':mode=='Hex' and expect is None,'empty':query==''})
h=hashlib.sha256(b'abc').hexdigest();bs=b64(hashlib.sha256(b'abc').digest())
for expected,match in [(h,True),(h.upper(),True),('  '+h+'  ',True),('sha256:'+h,True),('SHA256-'+h,True),(bs,True),(bs.lower(),False),('0'*64,False),('sha256:'+bs,False),('',None)]:
 add('file-hash','verify-'+str(len(cases)),{'algorithm':'SHA-256','digestHex':h,'expected':expected},{'match':match})
for name,line in [('alpha.txt',h+'  alpha.txt\n'),('a\\b', '\\'+h+'  a\\\\b\n'),('a\nb','\\'+h+'  a\\nb\n'),('a\\\nb','\\'+h+'  a\\\\\\nb\n')]:
 add('file-hash','checksum-name-'+str(len(cases)),{'filename':name,'sha256':h},{'checksumText':line})
# Literal ZIP containers generated independently, never passed through production.
def zip_bytes(name,body=b'abc',symlink=False):
 out=io.BytesIO()
 with zipfile.ZipFile(out,'w',compression=zipfile.ZIP_STORED) as z:
  info=zipfile.ZipInfo(name,date_time=(2024,1,1,0,0,0));info.create_system=3
  if symlink:info.external_attr=(0o120777<<16)
  z.writestr(info,body)
 return out.getvalue()
for name in ['../escape','/absolute','a/../../escape','C:\\escape']:
 add('zip-create','unsafe-extract-'+str(len(cases)),{'action':'Extract','zipBase64':b64(zip_bytes(name))},{'rejectClass':'unsafe-path','mustWriteFiles':False})
add('zip-create','symlink-entry',{'action':'Extract','zipBase64':b64(zip_bytes('link',b'../outside',True))},{'rejectClass':'unsafe-entry-type','mustWriteFiles':False})
good=zip_bytes('a.txt');central=good.index(b'PK\x01\x02')
for label,reject_class,change in [('malformed-aes-extra-missing','invalid-archive',[(8,99),(central+10,99)]),('unsupported-method','unsupported-method',[(8,93),(central+10,93)]),('encrypted','encrypted',[(6,1),(central+8,1)])]:
 data=bytearray(good)
 for off,val in change:struct.pack_into('<H',data,off,val)
 add('zip-create',label,{'action':'Extract','zipBase64':b64(data)},{'rejectClass':reject_class,'mustWriteFiles':False})
add('zip-create','truncated-central-directory',{'action':'Extract','zipBase64':b64(good[:-12])},{'rejectClass':'invalid-archive','mustWriteFiles':False})
add('zip-create','signature-only',{'action':'Extract','zipBase64':b64(b'PK\x03\x04')},{'rejectClass':'invalid-archive','mustWriteFiles':False})
# EOCD claims an entry table beyond the actual buffer; validate bounds before allocation/seek.
bad=struct.pack('<IHHHHIIH',0x06054b50,0,0,65534,65534,0xfffffff0,0xfffffff0,0)
add('zip-create','central-directory-overflow',{'action':'Extract','zipBase64':b64(bad)},{'rejectClass':'invalid-archive','mustWriteFiles':False})
obj={'schemaVersion':1,'status':'independent-follow-up-policy-proposal','provenance':'Literal expected search/checksum behavior; hashlib SHA256 and Python zipfile/struct synthetic archive headers. No prototype outputs used. Reject class is proposed category, not finalized API text.','cases':cases,'notes':['SHA prefix applies to hex only; Base64 remains case-sensitive. Empty verification means not requested.','GNU checksum escape prefix precedes digest if filename contains backslash or LF; CR filenames rejected separately by native policy.','ZIP unsafe paths/symlink entries must be rejected before writing, even if a library silently sanitizes them.','Encrypted/method fixtures alter headers only; these test rejection, not successful decryption.']}
p=root/'file-tools-boundary-fixtures.json';p.write_text(json.dumps(obj,ensure_ascii=False,indent=2)+'\n');print(json.dumps({'cases':len(cases),'sha256':hashlib.sha256(p.read_bytes()).hexdigest(),'bytes':p.stat().st_size}))
