#!/usr/bin/env python3
"""Independent Python stdlib oracle for private synthetic backend outputs only."""
import hashlib,json,pathlib,sys,zipfile
root=pathlib.Path(sys.argv[1]);mode=sys.argv[2]
if mode=='reports':
    raw=(root/'alpha.bin').read_bytes();assert raw==b'abc'
    digest=hashlib.sha256(raw).hexdigest()
    assert (root/'SHA256SUMS').read_bytes()==(digest+'  alpha.bin\n').encode()
    comparison=json.loads((root/'compare.json').read_bytes())
    assert comparison['equal'] is True and comparison['differingBytes']==0
    assert comparison['sha256A']==digest==comparison['sha256B']
    summary=json.loads((root/'metadata.json').read_bytes())
    assert summary['summary']['totalBytes']=='3' and summary['summary']['fileCount']==1
elif mode=='partial':
    assert (root/'partial-sums').read_bytes()==(hashlib.sha256(b'abc').hexdigest()+'  good\n').encode()
    assert (root/'good').read_bytes()==b'abc' and (root/'changed').read_bytes()==b'after'
elif mode=='retry':
    expected=''.join(hashlib.sha256(value).hexdigest()+'  '+name+'\n' for name,value in [('a',b'abc'),('b',b'def')])
    assert (root/'retry-sums').read_bytes()==expected.encode()
    assert (root/'a').read_bytes()==b'abc' and (root/'b').read_bytes()==b'def'
elif mode=='hex':
    raw=(root/'bytes.bin').read_bytes();assert raw==bytes([0,1,0,1,255])
    # Original literal format: 8-digit offset, two spaces, eight padded cells,
    # two spaces, printable ASCII (all five bytes here are non-printable).
    expected='00000000  '+' '.join(f'{b:02x}' for b in raw).ljust(8*3-1)+'  .....'
    assert (root/'bytes.hex.txt').read_bytes()==expected.encode()
elif mode=='zip':
    raw=b'hello\0world';assert (root/'source/a.txt').read_bytes()==raw
    with zipfile.ZipFile(root/'created.zip') as z:
        assert set(z.namelist())=={'source/','source/a.txt','source/empty/'}
        assert z.testzip() is None and z.read('source/a.txt')==raw
        assert z.getinfo('source/a.txt').compress_type==8
        assert z.getinfo('source/').compress_type==0==z.getinfo('source/empty/').compress_type
    assert (root/'extracted/source/a.txt').read_bytes()==raw
    assert (root/'extracted/source/empty').is_dir()
    with zipfile.ZipFile(root/'selected.zip') as z:
        assert z.namelist()==['source/a.txt'] and z.testzip() is None and z.read('source/a.txt')==raw
else:raise SystemExit('Unknown synthetic oracle mode')
print('Independent export oracle passed:',mode)
