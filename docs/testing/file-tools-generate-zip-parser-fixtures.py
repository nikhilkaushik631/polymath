#!/usr/bin/env python3
"""Independent segmented ZIP inputs. Never creates a large/sparse physical file.
Consumer should use a bounded virtual Read+Seek reader: unspecified bytes are zero.
"""
import base64,hashlib,io,json,pathlib,struct,zipfile
root=pathlib.Path(__file__).resolve().parent
enc=lambda b:base64.b64encode(b).decode('ascii')
def zip_bytes(names):
 out=io.BytesIO()
 with zipfile.ZipFile(out,'w',compression=zipfile.ZIP_STORED) as z:
  for name in names:z.writestr(zipfile.ZipInfo(name,date_time=(2024,1,1,0,0,0)),b'abc')
 return out.getvalue()
def segment(at,b):return {'offset':str(at),'base64':enc(b)}
def eocd(count,size,offset,comment=b''):
 return struct.pack('<IHHHHIIH',0x06054b50,0,0,count,count,size,offset,len(comment))+comment
cases=[]
def add(name,length,segments,pinned,maxfiles,maxbytes,expect,notes):
 cases.append({'name':name,'logicalLength':str(length),'segments':segments,'strictEndRecord':str(pinned),'maxFiles':maxfiles,'maxDirectoryBytes':maxbytes,'expected':expect,'notes':notes})
base=zip_bytes(['one.txt']);e=base.rfind(b'PK\x05\x06');count=struct.unpack_from('<H',base,e+10)[0];cdsize,cdoff=struct.unpack_from('<II',base,e+12)
# Huge ZIP64 extensible record: footer allocation is reached before central parsing
# by an unbounded library. Fixed-size segments total only a few hundred bytes.
for label,extra,expect in [('small-valid',0,'accept-one-file'),('huge-extensible',8*1024**3,'reject-resource-before-allocation')]:
 z64at=e;recordsize=44+extra;locatorat=z64at+12+recordsize;pinned=locatorat+20
 record=struct.pack('<IQHHIIQQQQ',0x06064b50,recordsize,45,45,0,0,count,count,cdsize,cdoff)
 locator=struct.pack('<IIQI',0x07064b50,0,z64at,1);tail=eocd(65535,0xffffffff,0xffffffff)
 add(label,pinned+22,[segment(0,base[:e]),segment(z64at,record),segment(locatorat,locator),segment(pinned,tail)],pinned,10,1024*1024,expect,'ZIP64 record_size includes44fixed payload bytes; unspecified extensible bytes zero. Logical8GiB case allocates no fixture-sized buffer.')
# Earlier valid two-entry archive followed by latest one-entry invalid AES directory.
# Latest entry passes header/variable-byte bounds but AES lacks mandatory extra data.
earlier=zip_bytes(['earlier-a','earlier-b']);last=bytearray(zip_bytes(['latest']));last_e=last.rfind(b'PK\x05\x06');last_cd=struct.unpack_from('<I',last,last_e+16)[0]
struct.pack_into('<H',last,last_cd+10,99);struct.pack_into('<I',last,last_cd+42,len(earlier));struct.pack_into('<I',last,last_e+16,len(earlier)+last_cd)
combined=earlier+last;pinned=len(earlier)+last_e
add('malformed-latest-must-not-fallback',len(combined),[segment(0,combined)],pinned,1,1024*1024,'reject-latest-central-error','Earlier archive has2files; latest claims1file. Default get_metadata retries earlier EOCD after central AES error. Strict parser must not return earlier archive or reserve its count.')
# Declared directory budget cannot authorize variable fields outside that span.
bad=bytearray(base);struct.pack_into('<H',bad,cdoff+30,65535)
add('entry-extra-exceeds-declared-directory',len(bad),[segment(0,bad)],e,10,1024,'reject-before-variable-field-allocation','Central fixed header claims65,535extra bytes but declared directory contains none; validate boundary before allocating/reading fields.')
# Repeated zero-length ZIP64 TLVs amplify current parse_extra_field copies.
extra=b'\x01\x00\x00\x00'*16383
old_header=bytearray(base[cdoff:e]);struct.pack_into('<H',old_header,30,len(extra));name_len=struct.unpack_from('<H',old_header,28)[0];insertion=46+name_len
central=old_header[:insertion]+extra+old_header[insertion:];repeated=base[:cdoff]+central+eocd(1,len(central),cdoff);pinned=cdoff+len(central)
add('repeated-zip64-extra-linear-or-reject',len(repeated),[segment(0,repeated)],pinned,10,1024*1024,'reject-duplicate-zip64-before-quadratic-work','16,383TLVs in65,532bytes. Existing removal clones65,528bytes each:1,073,545,224copied bytes per single entry. Strict duplicate-field rejection or proven linear parser needed.')
# Full-width ZIP64 count must be rejected before lossy usize conversion.
record=struct.pack('<IQHHIIQQQQ',0x06064b50,44,45,45,0,0,2**64-1,2**64-1,cdsize,cdoff);loc=e+56;pinned=loc+20
add('zip64-count-u64-max',pinned+22,[segment(0,base[:e]),segment(e,record),segment(loc,struct.pack('<IIQI',0x07064b50,0,e,1)),segment(pinned,eocd(65535,0xffffffff,0xffffffff))],pinned,100000,32*1024**2,'reject-count-before-usize-conversion','RawZIP64count must be checked against configured limit and usize::MAX before cast/reserve.')
# Strict EOCD selection should not scan another footer in a comment or earlier data.
fake=eocd(0,0,0);commented=base[:e]+eocd(count,cdsize,cdoff,fake)
add('pinned-footer-not-fake-comment-footer',len(commented),[segment(0,commented)],e,10,1024*1024,'accept-one-file','Pass explicit outer footer position; strict finder must not select fake empty EOCD inside its comment. Caller preflight determines pinned record policy separately.')
# A complete TLV envelope can still omit required ZIP64 values. The default
# parser suppresses extra-field EOF and can retain the 0xffffffff sentinel.
header=bytearray(base[cdoff:e]);struct.pack_into('<I',header,24,0xffffffff);struct.pack_into('<H',header,30,4)
name_len=struct.unpack_from('<H',header,28)[0];insertion=46+name_len
central=header[:insertion]+b'\x01\x00\x00\x00'+header[insertion:]
missing=base[:cdoff]+central+eocd(1,len(central),cdoff);pinned=cdoff+len(central)
add('zip64-required-value-missing',len(missing),[segment(0,missing)],pinned,10,1024*1024,'reject-missing-required-zip64-value','Central uncompressed size sentinel requires a u64 ZIP64 value, but TLV length is zero. Strict parser must reject rather than suppress EOF and retain sentinel metadata. Validate within this TLV, not bytes belonging to a following field.')
obj={'schemaVersion':1,'status':'independent-unexecuted-parser-security-fixtures','source':'Python zipfile constructs valid baseline then explicit documented ZIP header mutations. No zip3/Polymath output used.','cases':cases,'limits':['Consumer must not materialize logicalLength into a Vec.','No compilation/parser execution performed by generator.','Acceptance/error categories are independent constraints, not expected library error strings.','Strict mode tests must call patched parser directly; prototype preflight alone can hide parser-limit regressions.']}
p=root/'file-tools-zip-parser-fixtures.json';p.write_text(json.dumps(obj,indent=2)+'\n');print(json.dumps({'cases':len(cases),'bytes':p.stat().st_size,'maxLogicalLength':max(int(c['logicalLength']) for c in cases),'sha256':hashlib.sha256(p.read_bytes()).hexdigest()}))
