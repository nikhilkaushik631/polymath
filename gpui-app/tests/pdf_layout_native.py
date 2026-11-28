#!/usr/bin/env python3
"""Exercise original PDF page display modes through native controls."""
import argparse,hashlib,json,time
from pathlib import Path
from parity_native import Native,APP,WORKSPACE,fixtures
p=argparse.ArgumentParser(description=__doc__);p.add_argument('--helper',type=Path,required=True);args=p.parse_args()
out=APP/'artifacts'/('pdf-layout-native-'+time.strftime('%Y%m%d-%H%M%S'));out.mkdir()
files=fixtures(out/'fixtures');binary=WORKSPACE/'reader/target/debug/polymath-gpui'
r={'binary':str(binary),'binary_sha256':hashlib.sha256(binary.read_bytes()).hexdigest(),'synthetic_only':True,'checks':[],'processes':[]}
app=Native(binary,args.helper.resolve(),out,r)
try:
 app.launch(['--light',str(files['pdf'])]);app.expect('pdf-start','Native PDF fixture')
 for label in ['Continuous','Two pages','Two pages continuous','Single page']:
  # Page display is the penultimate 30-point footer icon at 125% scale.
  app.click_window(-65,-23);app.expect('display-menu-'+label,'Page display')
  app.click_text(label,exact=True);app.expect('layout-'+label,'Native PDF fixture')
  if label=='Two pages': app.expect('facing-second-page','Second page')
 app.launch(['--dark',str(files['pdf'])],'640x600');app.expect('pdf-narrow-dark','Native PDF fixture')
 r['status']='passed'
except BaseException as e:r.update(status='failed',error=str(e));raise
finally:app.stop();(out/'report.json').write_text(json.dumps(r,indent=2));print(out/'report.json')
