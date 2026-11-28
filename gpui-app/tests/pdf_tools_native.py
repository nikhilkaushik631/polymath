#!/usr/bin/env python3
"""Original PDF tools: native dialogs, save/undo, encrypted reopen and split outputs."""
from __future__ import annotations
import argparse,hashlib,json,time
from pathlib import Path
from pypdf import PdfReader,PdfWriter
from pypdf.generic import ArrayObject,DictionaryObject,NameObject,NumberObject,TextStringObject
from parity_native import APP,Native,fixtures


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--binary',type=Path,required=True);p.add_argument('--helper',type=Path,required=True);p.add_argument('--output',type=Path)
    p.add_argument('--case',action='append',choices=['crop','protect','split','replace'])
    args=p.parse_args();out=(args.output or APP/'artifacts'/('pdf-tools-native-'+time.strftime('%Y%m%d-%H%M%S'))).resolve();out.mkdir(parents=True,exist_ok=False)
    files=fixtures(out/'fixtures');source=files['pdf']
    writer=PdfWriter();writer.append(PdfReader(source));writer.add_annotation(0,DictionaryObject({NameObject('/Type'):NameObject('/Annot'),NameObject('/Subtype'):NameObject('/Text'),NameObject('/Rect'):ArrayObject([NumberObject(v)for v in [50,100,70,120]]),NameObject('/Contents'):TextStringObject('Keep original note')}));writer.write(source)
    replacement=out/'fixtures'/'replacement.pdf';writer=PdfWriter();writer.add_page(PdfReader(source).pages[1]);writer.write(replacement)
    original_hash=hashlib.sha256(source.read_bytes()).hexdigest();replacement_hash=hashlib.sha256(replacement.read_bytes()).hexdigest()
    report={'binary':str(args.binary),'synthetic_only':True,'checks':[],'processes':[],'cases':args.case or ['crop','protect','split','replace']};app=Native(args.binary.resolve(),args.helper.resolve(),out,report)
    def check(name,value):
        assert value,name
        report['checks'].append({'name':name,'status':'passed'})
    def box(text,name='locate',exact=False,bottom=False):
        app.raise_window();path,_=app.shot(name)
        records=json.loads(app.call('ocr-rects' if exact else 'ocr-phrase',str(path),*(() if exact else(text,))))
        if exact:records=[r for r in records if r['text'].casefold()==text.casefold()]
        assert records,f'Visible control missing: {text}'
        record=(min if bottom else max)(records,key=lambda r:r['y']);b=app.window['bounds']
        return b['X']+(record['x']+record['width']/2)*b['Width'],b['Y']+(1-record['y']-record['height']/2)*b['Height'],record
    def click(text,exact=False,bottom=False):x,y,_=box(text,exact=exact,bottom=bottom);app.event('click',x,y)
    def field(label,value):
        x,y,r=box(label);b=app.window['bounds'];app.event('click',x,y+r['height']*b['Height']/2+24)
        app.key(0,'cmd');app.text(value)
    def open_tool(group,tool):
        app.launch(['--light','--workspace','tools',str(source)],'1100x900');app.expect('pdf-tools-start','Tool catalog','Native PDF fixture')
        click(group);click(tool);time.sleep(.5)
    def choose_path(path):
        app.key(5,'cmd+shift');time.sleep(.3);app.text(str(path));app.key(36);time.sleep(.5);app.key(36);time.sleep(.5)
    def save(name,page_text='Native PDF fixture'):
        click(page_text);app.key(1,'cmd+shift');time.sleep(.5)
        app.key(5,'cmd+shift');time.sleep(.3);app.text(str(out));app.key(36);time.sleep(.5)
        app.panel_shots('save-folder-'+name)
        app.key(0,'cmd');app.text(name);app.key(36)
        path=out/name;deadline=time.monotonic()+30
        while not path.exists() and time.monotonic()<deadline:time.sleep(.2)
        check('Saved '+name,path.exists() and path.stat().st_size>0);time.sleep(.6);return path
    try:
        if not args.case or 'crop' in args.case:
            open_tool('Organize pages','Crop pages');app.expect('crop-dialog','Set Page Boxes','Inches')
            field('Left','0.25')
            field('Top','0.25')
            click('Apply',exact=True);time.sleep(.8)
            cropped=save('cropped.pdf');page=PdfReader(cropped).pages[0]
            check('Native crop writes expected page geometry',all(abs(float(a)-b)<.1 for a,b in zip(page.cropbox,[18,0,612,774])))
            click('Native PDF fixture');app.key(6,'cmd');time.sleep(.6)
            undone=save('crop-undone.pdf');page=PdfReader(undone).pages[0]
            check('Native undo restores full page geometry',all(abs(float(a)-b)<.1 for a,b in zip(page.cropbox,[0,0,612,792])))
        if not args.case or 'protect' in args.case:
            open_tool('Protect a PDF','Protect with');app.expect('protect-dialog','Protect Using Password','Type password')
            field('Type password','native-protection-47');field('Retype password','native-protection-47')
            click('Apply',exact=True);time.sleep(1)
            protected=save('protected-copy.pdf');encrypted=PdfReader(protected)
            check('Native protection produces encrypted PDF',encrypted.is_encrypted)
            check('Saved password decrypts output',bool(encrypted.decrypt('native-protection-47')))
            check('Protected output retains pages',len(encrypted.pages)==2)
            app.launch(['--dark',str(protected)],'640x600');app.expect('protected-reopen','Unlock PDF')
            x,y,_=box('Unlock',exact=True);app.event('click',x,y-48);app.text('native-protection-47');click('Unlock',exact=True)
            app.expect('protected-unlocked','Native PDF fixture');check('Native password reopen succeeds',True)
        if not args.case or 'split' in args.case:
            open_tool('Organize pages','Split');app.expect('split-dialog','Split Document','Number of pages')
            split=out/'split';split.mkdir();click('Split',bottom=True);time.sleep(.4);choose_path(split)
            deadline=time.monotonic()+30
            while len(list(split.glob('*.pdf')))<2 and time.monotonic()<deadline:time.sleep(.2)
            parts=sorted(split.glob('*.pdf'));check('Native split writes two files',len(parts)==2)
            check('Each native split part has one page',all(len(PdfReader(part).pages)==1 for part in parts))
        if not args.case or 'replace' in args.case:
            open_tool('Organize pages','Replace');choose_path(replacement);app.expect('replace-dialog','Replace Pages','Replacement first page')
            click('Apply',exact=True);time.sleep(.8)
            replaced=save('replaced.pdf','Second page searchable');doc=PdfReader(replaced)
            check('Replacement uses selected source content','Second page searchable' in doc.pages[0].extract_text())
            check('Replacement preserves original comment',any(a.get_object().get('/Contents')=='Keep original note' for a in doc.pages[0].get('/Annots',[])))
        check('Original PDF remains byte-identical',hashlib.sha256(source.read_bytes()).hexdigest()==original_hash)
        check('Replacement source remains byte-identical',hashlib.sha256(replacement.read_bytes()).hexdigest()==replacement_hash)
        report['status']='passed'
    except BaseException as error:report.update(status='failed',error=str(error));raise
    finally:
        app.stop();(out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(out/'report.json',flush=True)

if __name__=='__main__':main()
