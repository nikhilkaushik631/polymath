#!/usr/bin/env python3
"""Native SVG artwork and structured CSV preview at normal/narrow sizes."""
import argparse,hashlib,json,time
from pathlib import Path
from PIL import Image
from parity_native import APP,WORKSPACE,Native
p=argparse.ArgumentParser(description=__doc__);p.add_argument('--helper',type=Path,required=True);p.add_argument('--binary',type=Path,default=WORKSPACE/'reader/target/debug/polymath-gpui');a=p.parse_args()
out=APP/'artifacts'/('source-preview-native-'+time.strftime('%Y%m%d-%H%M%S'));out.mkdir()
svg=out/'fixture.svg';svg.write_text('<svg xmlns="http://www.w3.org/2000/svg" width="400" height="200"><rect width="400" height="200" fill="#e52323"/><text x="30" y="105" font-size="28" fill="white">Native SVG artwork</text></svg>')
csv=out/'fixture.csv';csv.write_text('Product,Count,Note\nApples,12,"Fresh, local"\nPears,7,Green\n'+'\n'.join(f'Row {i},{i},Value' for i in range(3,200)))
hashes={path:hashlib.sha256(path.read_bytes()).hexdigest() for path in [svg,csv]}
r={'binary_sha256':hashlib.sha256(a.binary.read_bytes()).hexdigest(),'checks':[],'processes':[],'synthetic_only':True};app=Native(a.binary.resolve(),a.helper.resolve(),out,r)
try:
 app.launch(['--light',str(svg)]);app.expect('svg','Source','Preview','Native SVG artwork')
 path,_=app.shot('svg-pixels');im=Image.open(path).convert('RGB');right=im.crop((im.width//2,0,im.width,im.height));red=sum(1 for red,green,blue in right.getdata() if red>180 and green<80 and blue<80)
 assert red>5000,red
 r['checks'].append({'name':'SVG preview has actual red artwork pixels','status':'passed','pixels':red})
 for theme,size in [('light',None),('dark','640x600')]:
  app.launch(['--'+theme,str(csv)],size);app.expect('csv-'+theme,'Product','Count','Note','Apples','Pears')
 for path,before in hashes.items():assert hashlib.sha256(path.read_bytes()).hexdigest()==before
 r['status']='passed'
except BaseException as e:r.update(status='failed',error=str(e));raise
finally:app.stop();(out/'report.json').write_text(json.dumps(r,indent=2));print(out/'report.json')
