#!/usr/bin/env python3
"""Original recipient table, merge-field/rule dialogs and native DOCX round trip."""
import argparse
import hashlib
import json
import time
import subprocess
import zipfile
import xml.etree.ElementTree as ET
from pathlib import Path
from PIL import Image
from parity_native import APP, WORKSPACE, Native, fixtures


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--binary',type=Path,default=WORKSPACE/'reader/target/debug/polymath-gpui')
    parser.add_argument('--helper',type=Path,required=True)
    parser.add_argument('--guards-from',type=Path,help='Continue guard checks from a previously generated mailing.docx')
    args=parser.parse_args();out=APP/'artifacts'/('writer-mailings-native-'+time.strftime('%Y%m%d-%H%M%S'));out.mkdir()
    doc=fixtures(out/'fixtures')['office']
    if args.guards_from:
        doc=out/'mailing.docx';doc.write_bytes(args.guards_from.read_bytes())
    original=hashlib.sha256(doc.read_bytes()).hexdigest()
    report={'checks':[],'processes':[],'synthetic_only':True,'binary_sha256':hashlib.sha256(args.binary.read_bytes()).hexdigest()}
    app=Native(args.binary.resolve(),args.helper.resolve(),out,report)
    def normalized(text):
        return ''.join(character for character in text.casefold() if character.isalnum())
    def locate(label,lowest=False):
        for attempt in range(5):
            app.raise_window();image,rects=app.shot('locate')
            boxes=[box for box in rects if box['text'].strip().rstrip('.…').casefold()==label.casefold()]
            if not boxes:boxes=[box for box in rects if normalized(box['text'])==normalized(label)]
            if not boxes:boxes=json.loads(app.call('ocr-phrase',str(image),label))
            # Large original ribbon controls wrap over two lines; OCR reports each
            # line separately. These visible fragments still identify one control.
            wrapped={'Select Recipients':'Select','Insert Merge Field':'Merge Field','Finish & Merge':'Finish &'}
            if not boxes and label in wrapped:
                boxes=[box for box in rects if box['text'].strip().casefold()==wrapped[label].casefold()]
            if boxes:return (min if lowest else max)(boxes,key=lambda box:box['y'])
            if attempt==4:raise AssertionError('Missing visible control '+label)
            closes=json.loads(app.call('ocr-phrase',str(image),'Close'));b=app.window['bounds']
            if closes:
                edge=max(closes,key=lambda box:box['y']);app.event('scroll',b['X']+(edge['x']+edge['width'])*b['Width']+10,b['Y']+b['Height']*.72,0,-360)
            else:
                tabs=json.loads(app.call('ocr-phrase',str(image),'Mailings'));assert tabs,'No visible ribbon scroll anchor'
                tab=max(tabs,key=lambda box:box['y']);app.event('scroll',b['X']+b['Width']-120,b['Y']+(1-tab['y']-tab['height']/2)*b['Height']+55*1.25,-500,0)
    def click(label,lowest=False):
        for attempt in range(2):
            box=locate(label,lowest);b=app.window['bounds']
            try:
                app.event('click',b['X']+(box['x']+box['width']/2)*b['Width'],b['Y']+(1-box['y']-box['height']/2)*b['Height']);return
            except RuntimeError as error:
                if not app._refused_main_window_input(error,attempt):raise
    def cell(column,row,value):
        box=locate(column);b=app.window['bounds']
        app.event('click',b['X']+(box['x']+box['width']/2)*b['Width'],b['Y']+(1-box['y']-box['height']/2)*b['Height']+28*1.25*(row+1));app.key(0,'cmd');app.text(value)
    def field(label,value):
        box=locate(label);b=app.window['bounds']
        app.event('click',b['X']+box['x']*b['Width']+190*1.25,b['Y']+(1-box['y']-box['height']/2)*b['Height']);app.key(0,'cmd');app.text(value)
    def prompt_button(label):
        deadline=time.monotonic()+12
        while time.monotonic()<deadline:
            panels=json.loads(app.call(str(app.process.pid),'panel-windows'))
            for panel in panels:
                if panel['owner_pid']!=app.process.pid:continue
                path=out/('prompt-'+str(panel['id'])+'.png')
                subprocess.run(['/usr/sbin/screencapture','-x','-o','-l',str(panel['id']),str(path)],check=True,capture_output=True)
                boxes=[box for box in json.loads(app.call('ocr-rects',str(path))) if normalized(box['text'])==normalized(label)]
                if not boxes:boxes=json.loads(app.call('ocr-phrase',str(path),label))
                if not boxes:continue
                box=max(boxes,key=lambda box:box['y'])
                with Image.open(path) as image:width,height=image.size
                bounds=next((candidate for candidate in [panel['bounds'],app.window['bounds']]
                    if min(abs(width/candidate['Width']-scale)+abs(height/candidate['Height']-scale) for scale in (1,2))<.03),None)
                assert bounds is not None,'Native prompt image does not match owned window bounds'
                app.event('click',bounds['X']+(box['x']+box['width']/2)*bounds['Width'],bounds['Y']+(1-box['y']-box['height']/2)*bounds['Height']);return
            time.sleep(.2)
        raise AssertionError('Missing native merge guard choice: '+label)
    w='{http://schemas.openxmlformats.org/wordprocessingml/2006/main}'
    try:
        app.launch(['--light','--workspace','writer',str(doc)],'1500x1000')
        click('Mailings');click('Select Recipients');click('Type a New List')
        app.key(48) # Move the caret off the first header before reading its label.
        if args.guards_from:
            # Recipient lists are session-only and are not stored in DOCX. Restore
            # just the two field values needed by the already-validated template.
            cell('First Name',0,'Ada');click('New Entry');cell('First Name',1,'Alan');click('OK',True)
            app.key(1,'cmd');app.expect('continuation-template-ready','Saved')
            saved=doc
            report['continuation_source']=str(args.guards_from.resolve())
        else:
            app.expect('original-recipient-table','Use an Existing List','First Name','Last Name','New Entry','Add Field')
            click('OK',True);app.expect('empty-recipient-list-retains-dialog','Type at least one recipient')
            cell('First Name',0,'Ada');cell('Last Name',0,'Lovelace');cell('City',0,'London')
            click('New Entry');cell('First Name',1,'Alan');cell('Last Name',1,'Turing');cell('City',1,'Wilmslow');click('OK',True)
            click('Insert Merge Field');app.expect('original-merge-field-list','First Name','Last Name','Field:');click('Insert',True)
            click('Find Recipient');field('Find:','Alan');click('Find',True);app.expect('recipient-preview','Alan')
            click('Match Fields');app.expect('original-address-matches','Courtesy Title','First Name','Postal Code','City');click('Close',True)
            click('Check for Errors');app.expect('merge-error-report','No errors found','Recipients: 2');click('Close',True)
            click('Rules');click('If…Then…Else');app.expect('original-conditional-rule','Equals:','Then insert:','Otherwise insert:')
            field('Equals:','Alan');field('Then insert:','Hello Alan');field('Otherwise insert:','Hello recipient');click('OK',True)
            saved=app.save_as('mailing.docx')
        with zipfile.ZipFile(saved)as archive:document=ET.fromstring(archive.read('word/document.xml'))
        codes=[item.get(w+'instr','') for item in document.iter(w+'fldSimple')]+[item.text or '' for item in document.iter(w+'instrText')]
        assert any('MERGEFIELD' in code and 'First Name' in code for code in codes),codes
        assert any(code.strip().startswith('IF ') and 'Hello Alan' in code for code in codes),codes
        if not args.guards_from:assert hashlib.sha256(doc.read_bytes()).hexdigest()==original
        report['checks'].append({'name':'continued-template-fields' if args.guards_from else 'native-recipient-preview-merge-field-rule-docx','status':'passed','codes':codes})
        # A successful save enables AutoSave. Turn it off before creating the
        # deliberately unsaved change required to exercise Save/Cancel guards.
        app.raise_window();bounds=app.window['bounds']
        app.event('click',bounds['X']+110,bounds['Y']+178)
        # Focus the visible page; paragraph glyph OCR is unreliable at document zoom.
        app.raise_window();bounds=app.window['bounds']
        app.event('click',bounds['X']+bounds['Width']*.5,bounds['Y']+bounds['Height']*.6);app.text(' Guard edit')
        app.expect('unsaved-change-before-merge','Edited')
        click('Mailings');click('Finish & Merge');prompt_button('Cancel')
        app.expect('merge-cancel-retains-template','mailing.docx')
        click('Finish & Merge');prompt_button('Save')
        deadline=time.monotonic()+12
        while time.monotonic()<deadline:
            with zipfile.ZipFile(saved)as archive:template=archive.read('word/document.xml')
            if b'Guard edit' in template:break
            time.sleep(.1)
        assert b'Guard edit' in template and b'MERGEFIELD' in template
        app.expect('merge-save-creates-unsaved-result','Untitled document')
        merged=app.save_as('merged.docx')
        with zipfile.ZipFile(merged)as archive:result=ET.fromstring(archive.read('word/document.xml'))
        merged_text=''.join(item.text or '' for item in result.iter(w+'t'))
        assert 'Ada' in merged_text and 'Alan' in merged_text,merged_text
        assert not any('MERGEFIELD' in (item.get(w+'instr','') or item.text or '') for item in result.iter())
        report['checks'].append({'name':'cancel-retains-template-save-finishes-merge-after-current-save','status':'passed','template':str(saved),'result':str(merged)})
        app.launch(['--dark','--workspace','writer',str(saved)],'640x600');click('Mailings');click('Select Recipients');click('Type a New List');app.expect('recipients-dark-narrow','Recipient List','Use an Existing List')
        report['status']='passed'
    except BaseException as error:
        report.update(status='failed',error=str(error));raise
    finally:
        app.stop();(out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(out/'report.json',flush=True)

if __name__=='__main__':main()
