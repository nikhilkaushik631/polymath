#!/usr/bin/env python3
"""Independent tiny CSS-grain fidelity gate; frozen browser expectations are never rewritten."""
import argparse, hashlib, importlib.util, json, math, statistics
from pathlib import Path
import re
import xml.etree.ElementTree as ET
BASE=Path(__file__).resolve().parent/'fixtures'
spec=importlib.util.spec_from_file_location('asset_exports', Path(__file__).resolve().parent/'verify_exports.py')
exports=importlib.util.module_from_spec(spec);spec.loader.exec_module(exports)

def values(node):
    return [float(x) for x in node.attrib['values'].split()]

def verify(manifest):
    root=manifest.parent.resolve();data=json.loads(manifest.read_text())
    frozen={x['name']:x for x in json.loads((BASE/'css-noise-independent-scenes.json').read_text())}
    oracle={x['name']:x for x in json.loads((BASE/'css-noise-browser-oracle.json').read_text())['cases']}
    expected={(n,b)for n in frozen for b in ['transparent','opaque','alpha']}
    rows=data['outputs'];assert len(rows)==len(expected)==15
    assert {(r['case'],r['background'])for r in rows}==expected
    alpha_by_case={};reports=[]
    ns={'s':'http://www.w3.org/2000/svg'}
    for row in rows:
        name=row['case'];reference=frozen[name]
        svg=exports.read_owned(root,row['svg']);css=exports.read_owned(root,row['css']).decode('utf8')
        assert exports.css_svg(css)==svg
        tree=exports.safe_svg(svg,[240,240]);ref=ET.fromstring(reference['svg'])
        actual_filter=tree.find('.//s:filter',ns);ref_filter=ref.find('.//s:filter',ns)
        for key in ['filterUnits','x','y','width','height']:
            assert actual_filter.attrib[key]==ref_filter.attrib[key],(name,key)
        actual_turb=tree.find('.//s:feTurbulence',ns);ref_turb=ref.find('.//s:feTurbulence',ns)
        assert actual_turb.attrib==ref_turb.attrib,(name,'turbulence parameters changed')
        assert values(tree.find('.//s:feColorMatrix',ns))==values(ref.find('.//s:feColorMatrix',ns))
        rgba={'transparent':[0,0,0,0],'opaque':[77,111,255,255],'alpha':[17,34,51,68]}[row['background']]
        assert row['rgba']==rgba
        assert re.search(r'background-color:\s*#'+''.join(f'{c:02x}'for c in rgba)+r'\s*;',css)
        native=exports.decode(exports.read_owned(root,row['preview']),'PNG',[240,240])
        composed=exports.decode(exports.read_owned(root,row['composite']),'PNG',[240,240])
        tile=exports.decode(exports.read_owned(root,row['tile']),'PNG',[240,240])
        assert native==composed,(name,row['background'],'native preview differs from copied CSS composition')
        assert all(p[:3]==(0,0,0) for p in tile),(name,'noise RGB not black')
        alpha=[p[3]for p in tile]
        if name in alpha_by_case:assert alpha==alpha_by_case[name],'Background changed noise tile'
        else:alpha_by_case[name]=alpha
        if row['background']=='transparent':assert native==tile
        if row['background']=='opaque':assert all(p[3]==255 for p in native)
        mean=statistics.mean(alpha)/255;std=statistics.pstdev(alpha)/255
        assert abs(mean-oracle[name]['meanAlpha'])<=.025,(name,'mean',mean,oracle[name]['meanAlpha'])
        assert abs(std-oracle[name]['stdAlpha'])<=.025,(name,'std',std,oracle[name]['stdAlpha'])
        reports.append({'case':name,'background':row['background'],'exactPreviewCssParity':True,'meanAlpha':mean,'stdAlpha':std,'tileSha256':hashlib.sha256(bytes(c for p in tile for c in p)).hexdigest()})
    strong=alpha_by_case['strong']
    for name in ['default','weak']:
        fraction=frozen[name]['strength']/100
        assert max(abs(a-math.floor(b*fraction+.5))for a,b in zip(alpha_by_case[name],strong))<=1,(name,'strength scaling')
    return {'status':'passed','outputs':reports,'cases':5,'backgroundsPerCase':3,'tolerances':'Frozen mean/std0.025 and strength scaling1alpha byte; complete native/CSS pixel parity exact','scope':'Synthetic240pxfilter fidelity only; no native UI or browser bit-for-bit turbulence claim'}

if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('manifest',type=Path);a=p.parse_args();print(json.dumps(verify(a.manifest),indent=2))
