#!/usr/bin/env python3
"""Native original show setup/custom-show dialogs and saved PPTX settings."""
import argparse, hashlib, json, time, zipfile
from pathlib import Path
from xml.etree import ElementTree as ET
from parity_native import APP, WORKSPACE, Native

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--helper', type=Path, required=True)
parser.add_argument('--binary', type=Path, default=WORKSPACE/'reader/target/debug/polymath-gpui')
args = parser.parse_args()
out = APP/'artifacts'/('slides-dialog-native-'+time.strftime('%Y%m%d-%H%M%S')); out.mkdir()
r = {'binary':str(args.binary),'binary_sha256':hashlib.sha256(args.binary.read_bytes()).hexdigest(),
     'synthetic_only':True,'checks':[],'processes':[]}
app = Native(args.binary,args.helper.resolve(),out,r)
ns = {'p':'http://schemas.openxmlformats.org/presentationml/2006/main'}
try:
    app.launch(['--light','--workspace','slides'],'1440x900')
    app.click_text('Slide Show',exact=True)
    app.click_text('Set Up')
    app.expect('setup','Show type','Show without animation','Use timings, if present')
    app.click_text('Browsed by an individual',exact=False)
    app.click_text('Show without animation')
    app.key(36)
    app.click_text('Custom Show',exact=True)
    app.expect('custom','New show name:','Slides (e.g. 1,3,5):')
    app.key(0,'cmd'); app.text('Native short show'); app.shot('name-entered'); app.key(48); app.shot('after-field-tab')
    app.key(0,'cmd'); app.text('0'); app.shot('invalid-before-submit'); app.key(36)
    app.expect('invalid-retained','Enter slide numbers from 1 to 1',timeout=10)
    app.key(0,'cmd'); app.text('1'); app.key(36)
    app.expect_absent('custom-closed','New show name:')
    saved = app.save_as('native-show-settings.pptx')
    with zipfile.ZipFile(saved) as archive:
        pres = ET.fromstring(archive.read('ppt/presentation.xml'))
        props = ET.fromstring(archive.read('ppt/presProps.xml'))
    show = props.find('p:showPr',ns)
    assert show is not None and show.get('showAnimation')=='0',ET.tostring(props)
    assert show.find('p:browse',ns) is not None,ET.tostring(props)
    custom = pres.find('p:custShowLst/p:custShow',ns)
    assert custom is not None and custom.get('name')=='Native short show',ET.tostring(pres)
    assert len(custom.findall('p:sldLst/p:sld',ns))==1
    r['checks'].append({'name':'setup and custom show saved in PPTX','status':'passed'})
    app.click_text('Play from',occurrence=0)
    app.expect('browsed-mode','Close')
    app.click_text('Close',exact=True)
    app.launch(['--dark','--workspace','slides',str(saved)],'640x600')
    app.shot('narrow-dark')
    r['status']='passed'
except BaseException as error:
    r.update(status='failed',error=str(error)); raise
finally:
    app.stop(); (out/'report.json').write_text(json.dumps(r,indent=2)); print(out/'report.json')
