#!/usr/bin/env python3
"""Original synthetic contract goldens, independent of Polymath implementation.
Python standard library only; never opens user files or generates large artifacts.
Schema is a proposal, not registered runtime catalogue.
"""
import base64, hashlib, hmac, json, pathlib, struct
ROOT = pathlib.Path(__file__).resolve().parent
cases = []
def add(tool, name, request, expected):
    cases.append(dict(tool=tool, name=name, request=request, expected=expected))
def encoded(data): return base64.b64encode(data).decode('ascii')
for name, data in [('empty',b''),('abc',b'abc'),('utf8','é\n界'.encode()),('binary',bytes([0,255,65,10])),('chunk-edge',bytes(range(256))*257+b'END')]:
    values={a:{'hex':hashlib.new(a,data).hexdigest(),'base64':encoded(hashlib.new(a,data).digest())} for a in ['sha256','sha384','sha512','sha1']}
    add('file-hash',name,{'bytesBase64':encoded(data)}, {'size':len(data),'digests':values})
for name,key,data in [('rfc4231',b'\x0b'*20,b'Hi There'),('utf8-key','clé'.encode(),'a界'.encode())]:
    add('file-hash','hmac-'+name,{'mode':'Text','keyBase64':encoded(key),'textBytesBase64':encoded(data)}, {'digests':{a:hmac.new(key,data,a).hexdigest() for a in ['sha256','sha384','sha512','sha1']}})
add('file-hash','sum-file-independent-of-display',{'files':[{'name':'alpha.txt','bytesBase64':encoded(b'abc')},{'name':'empty.bin','bytesBase64':''}],'display':'Base64'}, {'checksumText':hashlib.sha256(b'abc').hexdigest()+'  alpha.txt\n'+hashlib.sha256(b'').hexdigest()+'  empty.bin\n'})
for name,a,b in [('empty',b'',b''),('equal',b'abc',b'abc'),('one-byte',b'abc',b'abd'),('prefix',b'ab',b'abcd'),('binary',b'\0\xff',b'\xff\0'),('same-sized-many',b'abcdef',b'aBcDeF'),('chunk-edge',b'a'*65535+b'XY',b'a'*65535+b'XZ')]:
    offsets=[i for i in range(max(len(a),len(b))) if i>=len(a) or i>=len(b) or a[i]!=b[i]]
    add('file-compare',name,{'aBase64':encoded(a),'bBase64':encoded(b)}, {'equal':not offsets,'sizeA':len(a),'sizeB':len(b),'differingBytes':len(offsets),'firstDifference':offsets[0] if offsets else None,'sha256A':hashlib.sha256(a).hexdigest(),'sha256B':hashlib.sha256(b).hexdigest()})
for n in [0,1,15,16,17,33]:
    data=bytes(range(n));width=16
    rows=[]
    for i in range(0,len(data),width):
        part=data[i:i+width];he=' '.join(f'{v:02x}' for v in part).ljust(3*width-1);asc=''.join(chr(v) if 32<=v<=126 else '.' for v in part)
        rows.append(f'{i:08x}  {he}  {asc}')
    add('hex-viewer','dump-length-'+str(n),{'bytesBase64':encoded(data),'rowBytes':width},{'dump':'\n'.join(rows)})
for width in [8,32]:
    data=b'Hello\0\xff\nWorld';rows=[]
    for i in range(0,len(data),width):
        part=data[i:i+width];rows.append(f'{i:08x}  '+ ' '.join(f'{v:02x}' for v in part).ljust(width*3-1)+'  '+''.join(chr(v) if 32<=v<=126 else '.' for v in part))
    add('hex-viewer','dump-width-'+str(width),{'bytesBase64':encoded(data),'rowBytes':width},{'dump':'\n'.join(rows)})
for name,data,needle in [('overlap',b'aaaaa',b'aa'),('binary',b'\0\xff\0\xff',b'\0\xff'),('utf8','é界é'.encode(),'é'.encode()),('no-match',b'ab',b'z'),('chunk-boundary',b'a'*65535+b'XYZ',b'aXYZ')]:
    hits=[i for i in range(len(data)-len(needle)+1) if data[i:i+len(needle)]==needle]
    add('hex-viewer','search-'+name,{'bytesBase64':encoded(data),'needleBase64':encoded(needle)}, {'offsets':hits[:1000],'truncated':len(hits)>1000})
data=bytes([0,1,65,255,10,0,65]);off=3
add('hex-viewer','inspector-signed-endian',{'bytesBase64':encoded(data),'offset':off},{'int8':-1,'uint8':255,'int16LE':struct.unpack_from('<h',data,off)[0],'int16BE':struct.unpack_from('>h',data,off)[0],'uint16LE':struct.unpack_from('<H',data,off)[0],'uint16BE':struct.unpack_from('>H',data,off)[0],'int32LE':struct.unpack_from('<i',data,off)[0],'uint32LE':struct.unpack_from('<I',data,off)[0],'float32LE':struct.unpack_from('<f',data,off)[0],'binary':'11111111','available64':False})
for tool in ['file-size-analyzer','folder-inspector']:
    entries=[{'path':'root/a.txt','size':'3','mime':'text/plain'},{'path':'root/sub/b.png','size':'5','mime':'image/png'},{'path':'root/sub/deep/c','size':'1','mime':''}]
    add(tool,'grouped-metadata',{'entries':entries},{'totalBytes':'9','fileCount':3,'largest':'root/sub/b.png','folders':[{'name':'root/sub','bytes':'6','count':2},{'name':'root','bytes':'3','count':1}],'types':[{'name':'Images','bytes':'5','count':1},{'name':'Text','bytes':'3','count':1},{'name':'Other','bytes':'1','count':1}]})
    add(tool,'large-exact-metadata-no-content',{'entries':[{'path':'large.bin','size':'9007199254740993','mime':''},{'path':'tail.bin','size':'7','mime':''}]},{'totalBytes':'9007199254741000','fileCount':2,'largest':'large.bin'})
    add(tool,'zero-byte-files',{'entries':[{'path':'empty','size':'0','mime':''}]},{'totalBytes':'0','fileCount':1,'largest':'empty','displayShare':'0.0%'})
for level in [0,1,6,9]:
    add('zip-create','level-'+str(level),{'level':level,'entries':[{'path':'a.txt','bytesBase64':encoded(b'abc')},{'path':'nested/é.txt','bytesBase64':encoded('界'.encode())},{'path':'empty','bytesBase64':''},{'path':'empty-dir/','directory':True}]},{'verification':'Independent Python zipfile reopen, ordered member names, exact bytes/CRC, no absolute paths. Compressed byte stream deliberately not a golden.','names':['a.txt','nested/é.txt','empty','empty-dir/'],'memberMethod':0 if level==0 else 8,'contentSha256':[hashlib.sha256(b'abc').hexdigest(),hashlib.sha256('界'.encode()).hexdigest(),hashlib.sha256(b'').hexdigest(),hashlib.sha256(b'').hexdigest()]})
rejects=[{'tool':'zip-create','name':'unsafe-member-'+str(i),'request':{'member':n},'errorClass':'unsafe-path'} for i,n in enumerate(['../escape','/absolute','a/../../escape','C:\\absolute','a\x00b'])]
rejects += [{'tool':'hex-viewer','name':'offset-'+str(i),'request':{'offset':v,'size':'100'},'errorClass':'invalid-offset'} for i,v in enumerate(['-1','0x','12junk','18446744073709551616','101'])]
rejects += [{'tool':'zip-create','name':'duplicate-member','request':{'members':['a','a']},'errorClass':'duplicate-path'},{'tool':'file-hash','name':'hmac-empty-key','request':{'hmac':True,'key':''},'errorClass':'missing-key'},{'tool':'file-size-analyzer','name':'checked-total-overflow','request':{'sizes':['18446744073709551615','1']},'errorClass':'size-overflow'}]
root={'schemaVersion':1,'status':'independent-proposal-not-runtime-registered','generator':'generate-fixtures.py','provenance':'Python standard-library hashlib/hmac/base64/struct and literal independently authored fixtures; no production/reference output used as golden. Metadata uses decimal strings for exact u64.','cases':cases,'rejections':rejects,'separateHostTests':['Regular-file handles only; symlink/FIFO/device refusal','Per-chunk cancellation and unchanged source identity','Sparse >512MiB file hashing/compare/view without physical fill; memory bounded','Directory cancellation/empty dirs/permission failures/hardlinks/non-UTF8 names','Archive output-inside-input tree exclusion and collision no-overwrite','ZIP64 structure with sparse logical input under explicit storage/time guard','Native picker/copy/save/cancel/reopen, no user files']}
p=ROOT/'file-tools-fixtures.json';p.write_text(json.dumps(root,ensure_ascii=False,indent=2)+'\n');print(json.dumps({'positive':len(cases),'rejection':len(rejects),'bytes':p.stat().st_size,'sha256':hashlib.sha256(p.read_bytes()).hexdigest()}))
