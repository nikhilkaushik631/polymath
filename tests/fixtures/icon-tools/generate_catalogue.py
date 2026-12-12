#!/usr/bin/env python3
"""Deterministically project frozen independent icon API positives; no renderer."""
import argparse
import hashlib
import json
from pathlib import Path

ROOT=Path(__file__).resolve().parent
REPO=ROOT.parents[2]
RAW_SHA='efce7cf8eba0d4defb99b4db66c3ecdd36ba8197e1cfc7b59f3ec1e088c7cad2'
PACKAGE_SHA='e15a30f0fc03c3bb8d0dcd4b4f2124e7aa0d02bf6d847c9bc2c6a95fc320ab00'


def content():
    raw=(ROOT/'host-api.json').read_bytes();packages=(ROOT/'package-fixtures.json').read_bytes()
    assert hashlib.sha256(raw).hexdigest()==RAW_SHA
    assert hashlib.sha256(packages).hexdigest()==PACKAGE_SHA
    document=json.loads(raw);positives=[c for c in document['cases'] if c['expected']['ok']]
    assert len(positives)==10 and sum(not c['expected']['ok'] for c in document['cases'])==23
    cases=[]
    for c in positives:
        e=c['expected']
        fields={'/route':c['route'],'/options':e['options'],'/preview/width':e['previewEdge'],'/preview/height':e['previewEdge']}
        if not e['export']:fields['/artifact']=None
        if c['route'] not in ['favicon-generator','text-favicon']:fields.update({'/manifest':None,'/snippet':None})
        cases.append({'name':c['name'],'id':c['route'],'input':c['input'],'parameters':{},'expectedExtension':'json','expected':{'type':'json_fields','fields':fields},'iconAssertions':e})
    result={'schemaVersion':1,'executionScope':'isolated-desktop-host','status':'independent host expectations; whole-app runtime pending','scope':'Four icon host routes with actual bounded preview and ICO/ZIP outputs. Data-only API never performs native Save/Copy or accepts a filesystem path.','provenance':{'method':'Structural positive projection of unchanged authored API fixtures; no expected value computed from implementation output. Full 33-case standalone source preserves 23 rejection cases outside the positive runtime catalogue.','sources':[{'path':'tests/fixtures/icon-tools/host-api.json','sha256':RAW_SHA},{'path':'tests/fixtures/icon-tools/package-fixtures.json','sha256':PACKAGE_SHA}],'priorEvidence':'Isolated host API 33/33 passed; not a full-app or native UI acceptance claim.','originalFixturesUnmodified':True},'cases':cases}
    return json.dumps(result,ensure_ascii=False,indent=2)+'\n'


def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--check',action='store_true');a=p.parse_args()
    target=REPO/'docs/testing/utilities-icon-tools.json';expected=content()
    if a.check:
        if not target.exists() or target.read_text()!=expected:raise SystemExit('Icon catalogue differs from frozen structural projection')
    else:target.write_text(expected)
    print(json.dumps({'cases':10,'routes':4,'standaloneRejectionsRetained':23,'sha256':hashlib.sha256(expected.encode()).hexdigest()}))


if __name__=='__main__':main()
