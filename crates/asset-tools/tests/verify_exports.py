#!/usr/bin/env python3
"""Independently decode small synthetic outputs produced by a later prototype run.

No renderer invocation, network, clipboard, downloads or user-file scanning.
The caller supplies an explicit owned output manifest. This script never updates
goldens. Limits are intentionally tiny for this gate, not application limits.
"""
import argparse
import base64
import hashlib
import io
import json
from pathlib import Path
import re
import statistics
import urllib.parse
import xml.etree.ElementTree as ET
from PIL import Image

HERE=Path(__file__).resolve().parent/'fixtures'
Image.MAX_IMAGE_PIXELS=1_000_000


def read_owned(root,relative):
    path=Path(relative)
    if path.is_absolute() or '..' in path.parts:raise ValueError('Output must be relative to manifest')
    current=root
    for part in path.parts:
        current=current/part
        if current.is_symlink():raise ValueError('Output symlink rejected')
    if not current.is_file() or current.stat().st_size>8*1024*1024:raise ValueError('Invalid output size/type')
    return current.read_bytes()


def decode(raw,fmt,size):
    with Image.open(io.BytesIO(raw)) as image:
        assert image.format==fmt,(image.format,fmt)
        assert image.size==tuple(size),(image.size,size)
        image.load()
        return list(image.convert('RGBA').getdata())


def safe_svg(raw,size):
    assert len(raw)<=4*1024*1024
    assert b'<!DOCTYPE' not in raw.upper() and b'<!ENTITY' not in raw.upper()
    root=ET.fromstring(raw)
    assert root.tag=='{http://www.w3.org/2000/svg}svg'
    assert [float(root.attrib[k]) for k in ('width','height')]==list(size)
    allowed={'svg','defs','g','path','rect','line','circle','ellipse','polyline','polygon',
             'pattern','linearGradient','radialGradient','stop','clipPath','use','metadata','title','desc',
             'filter','feTurbulence','feColorMatrix'}
    for node in root.iter():
        assert node.tag.rsplit('}',1)[-1] in allowed,node.tag
        for key,value in node.attrib.items():
            key=key.rsplit('}',1)[-1]
            assert not key.lower().startswith('on'),key
            if key=='href':assert value.startswith('#'),'External resource'
            if 'url(' in value:
                assert re.fullmatch(r'url\(#[A-Za-z_][\w.-]*\)',value),'External paint resource'
    return root


def css_svg(css):
    match=re.search(r'url\([\s]*[\"\']?(data:image/svg\+xml[^\"\'\)]+)[\"\']?\s*\)',css)
    assert match,'CSS must contain canonical scene data URI'
    header,payload=match.group(1).split(',',1)
    return base64.b64decode(payload,validate=True) if ';base64' in header else urllib.parse.unquote_to_bytes(payload)


def verify(manifest):
    root=manifest.parent.resolve()
    request=json.loads(manifest.read_text())
    assert len(request['outputs'])<=64
    fixtures=json.loads((HERE/'native-geometry-fixtures.json').read_text())
    cases={c['name']:c for c in fixtures['cases']}
    spatial={c['name']:c for c in json.loads((HERE/'native-spatial-vectors.json').read_text())['cases']}
    reports=[]
    for output in request['outputs']:
        case=cases[output['case']]
        p=case['parameters'];size=[p['width'],p['height']]
        png_raw=read_owned(root,output['png']);pixels=decode(png_raw,'PNG',size)
        raw=bytes(c for pixel in pixels for c in pixel)
        if case['exactRgbaSha256']:
            assert hashlib.sha256(raw).hexdigest()==case['exactRgbaSha256'],output['case']+' exact RGBA'
        for sample in case['samples']+spatial[case['name']]['samples']:
            x,y=sample['xy'];actual=pixels[y*size[0]+x]
            assert max(abs(a-b) for a,b in zip(actual,sample['rgba']))<=case['tolerance'],(output['case'],sample,actual)
        checks=['PNG signature/dimensions','independent geometry samples']
        if 'jpg' in output:
            jpg=decode(read_owned(root,output['jpg']),'JPEG',size)
            diffs=[abs(a-b) for actual,expected in zip(jpg,pixels) for a,b in zip(actual[:3],expected[:3])]
            # These fixtures are opaque; alpha-to-black is covered separately.
            assert statistics.mean(diffs)<=18,'JPEG error exceeds frozen fixture bound'
            assert sorted(diffs)[int(.99*(len(diffs)-1))]<=64,'JPEG tail error'
            checks.append('JPEG signature/dimensions/mean and tail pixel error')
        if case['copyCss']:
            svg=read_owned(root,output['svg']);safe_svg(svg,size)
            css=read_owned(root,output['css']).decode('utf8')
            assert css_svg(css)==svg,'Copied CSS differs from canonical raster scene'
            checks.append('Copied CSS embeds exact canonical SVG bytes')
        reports.append(dict(case=output['case'],checks=checks,pngSha256=hashlib.sha256(png_raw).hexdigest()))
    for output in request.get('placeholderSolidOutputs',[]):
        size=output['size'];expected=output['rgba']
        assert expected in ([32,64,96,255],[17,34,51,68]),'Only frozen solid placeholder cases'
        for key,fmt in [('png','PNG'),('jpg','JPEG'),('webp','WEBP')]:
            pixels=decode(read_owned(root,output[key]),fmt,size)
            if key=='jpg':
                target=[int(c*expected[3]/255+.5) for c in expected[:3]]+[255];tolerance=4
            else:target=expected;tolerance=0 if key=='png' else 4
            assert max(abs(a-b) for pix in pixels for a,b in zip(pix[:3],target[:3]))<=tolerance
            assert all(pix[3]==target[3] for pix in pixels),'Alpha not preserved/composited'
        svg=read_owned(root,output['svg']);safe_svg(svg,size)
        uri=read_owned(root,output['dataUri']).decode('utf8')
        assert uri.startswith('data:image/svg+xml;charset=utf-8,')
        assert urllib.parse.unquote_to_bytes(uri.split(',',1)[1])==svg
        reports.append(dict(case=output['name'],checks=['PNG/JPEG/WebP actual codecs/dimensions/alpha/pixels','SVG safety','Copy SVG/data URI exact byte parity']))
    return dict(status='passed',outputs=reports,scope='Only supplied synthetic outputs; no UI, cancellation, max-size or package acceptance')


if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('manifest',type=Path)
    args=parser.parse_args()
    print(json.dumps(verify(args.manifest),indent=2))
