"""Bounded independent icon input-decoder JSONL checker (no application imports)."""
import argparse
import base64
import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent
MAX_FILE = 2 * 1024 * 1024


def require(value, message):
    if not value:raise ValueError(message)


def unique_object(pairs):
    result = {}
    for key, value in pairs:
        require(key not in result, 'Duplicate JSON key')
        result[key] = value
    return result


def read_fixture(path):
    require(path.stat().st_size <= MAX_FILE, 'Fixture budget')
    fixture = json.loads(path.read_text(), object_pairs_hook=unique_object)
    cases = fixture['cases'];require(len(cases) <= 128, 'Case budget')
    require(len({c['name'] for c in cases}) == len(cases), 'Duplicate fixture name')
    for case in cases:
        raw = base64.b64decode(case['inputBase64'], validate=True)
        require(base64.b64encode(raw).decode() == case['inputBase64'], 'Noncanonical input Base64')
        require(len(raw) == case['inputBytes'] and hashlib.sha256(raw).hexdigest() == case['inputSha256'], 'Input fixture integrity')
        if case['expected']['ok']:
            expected = case['expected'];require(len(expected['rgba']) == expected['width'] * expected['height'] * 4, 'Fixture raster shape')
    return cases


def check_one(actual, case):
    require(isinstance(actual, dict) and actual.get('name') == case['name'], 'Response identity')
    expected = case['expected']
    require(type(actual.get('ok')) is bool and actual['ok'] == expected['ok'], 'Success/rejection differs from independent expectation')
    if not expected['ok']:
        error = actual.get('error')
        require(isinstance(error, dict) and isinstance(error.get('class'), str) and 0 < len(error['class']) <= 128, 'Explicit bounded rejection class required')
        require(isinstance(error.get('message'), str) and 0 < len(error['message']) <= 4096, 'Explicit bounded rejection message required')
        require(error['class'] in expected['allowedErrorClasses'], 'Unexpected rejection class: ' + error['class'])
        require(not any(key in actual for key in ['width','height','rgba']), 'Rejected input returned fabricated raster fields')
        return {'name':case['name'],'status':'passed','rejection':error['class']}
    w, h = actual.get('width'), actual.get('height')
    require(type(w) is int and type(h) is int and (w,h) == (expected['width'],expected['height']), 'Oriented dimensions mismatch')
    fmt = actual.get('format')
    require(isinstance(fmt,str), 'Missing format')
    canonical = {'jpg':'jpeg','tif':'tiff'}.get(fmt.lower(),fmt.lower())
    require(canonical == expected['format'], 'Detected format mismatch')
    notes = actual.get('notes')
    require(isinstance(notes,list) and len(notes)<=32 and all(isinstance(n,str) and len(n)<=4096 for n in notes), 'Bounded decoder notes array required')
    for word in expected.get('notesMustMention',[]):
        require(word.lower() in ' '.join(notes).lower(), 'Missing first-frame interpretation notice')
    rgba = actual.get('rgba')
    require(isinstance(rgba,list) and len(rgba) == w*h*4 and len(rgba)<=256*1024, 'RGBA array dimensions/budget')
    require(all(type(c) is int and 0<=c<=255 for c in rgba), 'RGBA byte values')
    max_error=0
    for index,(value,reference) in enumerate(zip(rgba,expected['rgba'])):
        delta=abs(value-reference)
        allowed=expected['alphaTolerance'] if index%4==3 else expected['rgbTolerance']
        require(delta<=allowed, f'Pixel mismatch at x={(index//4)%w}, y={(index//4)//w}, channel={index%4}: expected {reference}, got {value}, tolerance {allowed}')
        max_error=max(max_error,delta)
    return {'name':case['name'],'status':'passed','width':w,'height':h,'format':canonical,'maximumChannelError':max_error}


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--fixtures',type=Path,default=ROOT/'fixtures/icon-tools/decoder.json')
    p.add_argument('--requests',action='store_true')
    p.add_argument('--responses',type=Path)
    p.add_argument('--report',type=Path)
    args=p.parse_args();cases=read_fixture(args.fixtures)
    if args.requests:
        for case in cases:print(json.dumps({'name':case['name'],'inputBase64':case['inputBase64']},separators=(',',':')))
        return 0
    require(args.responses is not None and args.report is not None,'Supply --responses and --report')
    require(args.responses.stat().st_size<=MAX_FILE,'Response file exceeds2MiB')
    lines=args.responses.read_text().splitlines();require(len(lines)<=128,'Response count budget')
    rows=[json.loads(line,object_pairs_hook=unique_object) for line in lines if line.strip()]
    require(all(isinstance(r,dict) and isinstance(r.get('name'),str) for r in rows),'Response identity shape')
    by_name={r['name']:r for r in rows}
    require(len(by_name)==len(rows) and set(by_name)=={c['name'] for c in cases},'Missing,extra or duplicate responses')
    results=[]
    for case in cases:
        try:results.append(check_one(by_name[case['name']],case))
        except ValueError as error:results.append({'name':case['name'],'status':'failed','error':str(error)})
    failed=sum(r['status']=='failed' for r in results)
    report={'status':'passed' if not failed else 'failed','cases':len(cases),'passed':len(cases)-failed,'failed':failed,
            'fixtureSha256':hashlib.sha256(args.fixtures.read_bytes()).hexdigest(),
            'responseSha256':hashlib.sha256(args.responses.read_bytes()).hexdigest(),
            'checkerSha256':hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
            'scope':'Tiny decoder bytes/orientation/first-frame/error outputs only; no renderer/export/native UI or process-memory proof.',
            'results':results}
    args.report.write_text(json.dumps(report,indent=2)+'\n')
    print(json.dumps({k:v for k,v in report.items() if k!='results'}));return bool(failed)


if __name__=='__main__':raise SystemExit(main())
