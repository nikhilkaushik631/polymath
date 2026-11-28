#!/usr/bin/env python3
"""Native original Paragraph dialog and PPTX paragraph property round trip."""
import argparse
import hashlib
import json
import time
import zipfile
import xml.etree.ElementTree as ET
from pathlib import Path
from parity_native import APP, WORKSPACE, Native
from slides_native import query


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--binary',type=Path,default=WORKSPACE/'reader/target/debug/polymath-gpui')
    parser.add_argument('--helper',type=Path,required=True)
    args=parser.parse_args()
    out=APP/'artifacts'/('slides-home-native-'+time.strftime('%Y%m%d-%H%M%S'));out.mkdir()
    report={'binary_sha256':hashlib.sha256(args.binary.read_bytes()).hexdigest(),'synthetic_only':True,'checks':[],'processes':[]}
    app=Native(args.binary.resolve(),args.helper.resolve(),out,report)
    def paragraph_spacing():
        for attempt in range(3):
            app.raise_window();image,_=app.shot('paragraph-group-locate')
            boxes=json.loads(app.call('ocr-phrase',str(image),'Paragraph'))
            if boxes:
                box=max(boxes,key=lambda b:b['y']);w=app.window['bounds']
                # Original two-row Paragraph controls: the line-spacing icon is
                # 65px right and64px above the caption center at125% scale.
                app.event('click',w['X']+(box['x']+box['width']/2)*w['Width']+65,
                          w['Y']+(1-box['y']-box['height']/2)*w['Height']-64)
                return
            w=app.window['bounds'];app.event('scroll',w['X']+w['Width']-180,w['Y']+300,-450,0)
        raise AssertionError('Original Paragraph group is not visible')
    try:
        app.launch(['--light','--workspace','slides'],'1500x900')
        app.click_text('Click to add title');app.text('Paragraph native proof')
        app.click_text('Home',exact=True);paragraph_spacing()
        app.expect('spacing-menu','Line Spacing Options')
        app.click_text('Line Spacing Options')
        app.expect('paragraph-dialog','Before text','Special','Spacing before','Spacing after','Line spacing')
        for index,value in enumerate(['1.25','0.5','6','12','NaN']):
            if index:app.key(48)
            app.key(0,'cmd');app.text(value)
        app.click_text('OK',exact=True)
        app.expect('invalid-paragraph-retained','finite number','1.25')
        app.click_text('NaN',exact=True);app.key(0,'cmd');app.text('1.5');app.click_text('OK',exact=True)
        saved=app.save_as('paragraph.pptx')
        ns={'a':'http://schemas.openxmlformats.org/drawingml/2006/main'}
        with zipfile.ZipFile(saved) as archive:
            slide=ET.fromstring(archive.read('ppt/slides/slide1.xml'))
        paragraphs=slide.findall('.//a:p',ns)
        proof=next(p for p in paragraphs if 'Paragraph native proof' in ''.join(p.itertext()))
        props=proof.find('a:pPr',ns);assert props is not None
        assert int(props.attrib['marL'])==1143000,props.attrib
        assert int(props.attrib['indent'])==-457200,props.attrib
        assert props.find('a:spcBef/a:spcPts',ns).attrib['val']=='600'
        assert props.find('a:spcAft/a:spcPts',ns).attrib['val']=='1200'
        assert props.find('a:lnSpc/a:spcPct',ns).attrib['val']=='150000'
        report['checks'].append({'name':'native-paragraph-dialog-save','status':'passed','path':str(saved)})
        app.launch(['--dark','--workspace','slides',str(saved)],'640x600')
        app.expect('reopened-dark','Paragraph native proof')
        report['status']='passed'
    except BaseException as error:
        report.update(status='failed',error=str(error));raise
    finally:
        app.stop();(out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(out/'report.json',flush=True)

if __name__=='__main__':main()
