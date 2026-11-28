#!/usr/bin/env python3
"""Original Presets create/favorite/export/import; private catalog and synthetic photo."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import time
from PIL import Image
from parity_native import Native, native_helper_source


def main():
    checkout = Path(__file__).resolve().parents[2]
    output = checkout / 'gpui-app/artifacts' / time.strftime('images-presets-native-%Y%m%d-%H%M%S')
    output.mkdir()
    binary = Path(sys.argv[1]).resolve() if len(sys.argv)>1 else checkout / 'gpui-app/artifacts/native-test-app/Polymath GPUI QA.app/Contents/MacOS/polymath-gpui'
    helper = output/'helper'
    (output/'helper.swift').write_text(native_helper_source())
    subprocess.run(['/usr/bin/swiftc','-O',str(output/'helper.swift'),'-o',str(helper)],check=True,capture_output=True)
    source = output/'Synthetic preset.png'
    Image.new('RGB',(640,480),(48,96,144)).save(source)
    digest = hashlib.sha256(source.read_bytes()).hexdigest()
    private = output/'private-library'
    previous = os.environ.get('POLYMATH_GPUI_IMAGES_DIR')
    os.environ['POLYMATH_GPUI_IMAGES_DIR'] = str(private)
    report = {'synthetic_only':True,'checks':[],'processes':[],'errors':[]}
    app = Native(binary,helper,output,report)

    def saved(label,predicate):
        deadline = time.monotonic()+25
        while time.monotonic()<deadline:
            try:
                state=json.loads((private/'library.json').read_text())
                if predicate(state):
                    report['checks'].append({'name':label,'status':'passed'})
                    return state
            except (FileNotFoundError,KeyError,json.JSONDecodeError):pass
            time.sleep(.15)
        raise AssertionError('Private preset catalog did not reach '+label)

    def user(state):return state.get('presets',{}).get('user',[])

    def context(name):
        shot,_=app.shot('preset-context-locate')
        boxes=json.loads(app.call('ocr-phrase',str(shot),name))
        assert boxes,'Preset row is not visible'
        box=boxes[0];bounds=app.window['bounds']
        app.event('rightclick',bounds['X']+(box['x']+box['width']/2)*bounds['Width'],bounds['Y']+(1-box['y']-box['height']/2)*bounds['Height'])

    def panel_count(expected):
        deadline=time.monotonic()+12
        while time.monotonic()<deadline:
            windows=json.loads(app.call(str(app.process.pid),'panel-windows'))
            if len(windows)==expected:return
            time.sleep(.2)
        raise AssertionError(f'Native preset export expected {expected} owned windows; found {len(windows)}')

    def export_file(name):
        # The first Save panel can take longer than a fixed delay to appear.
        # Wait for both the panel and Go To Folder sheet before typing paths.
        target=output/name
        app.click_text('Export Presets...',exact=True)
        panel_count(2)
        app.key(5,'cmd+shift');panel_count(3)
        app.text(str(output));app.key(36);panel_count(2)
        app.key(123,'cmd');app.key(124,'cmd+shift');app.text(name)
        app.panel_shots('preset-export-name-entered')
        app.key(36)
        deadline=time.monotonic()+25
        while time.monotonic()<deadline:
            if target.exists() and target.stat().st_size:return target
            time.sleep(.2)
        raise AssertionError('Native preset export did not publish '+str(target))

    try:
        app.launch(['--light','--workspace','images',str(source)])
        app.expect('preset-photo-loaded','1 photo')
        app.click_window(app.window['bounds']['Width']*.4,app.window['bounds']['Height']*.4)
        app.key(14)
        app.click_text('B&W',exact=True)
        saved('preset-source-edit-saved',lambda s: next(iter(s['catalog']['photos'].values()))['develop']['treatment']=='bw')
        app.click_text('File',exact=True);app.click_text('Create Preset...',exact=True)
        app.expect('original-preset-create-checklist','Settings to include','White Balance','Cancel')
        # The original checklist exceeds the viewport; verify its scrollable tail
        # without assuming every setting is visible at once.
        bounds=app.window['bounds']
        app.event('scroll',bounds['X']+bounds['Width']*.55,bounds['Y']+bounds['Height']*.62,0,-600)
        app.expect('preset-checklist-scrolls-to-masking','Masking','Cancel','Create')
        app.event('scroll',bounds['X']+bounds['Width']*.55,bounds['Y']+bounds['Height']*.62,0,1200)
        app.expect('preset-checklist-returns-to-name','Preset name','User Presets')
        app.key(0,'cmd');app.text('Synthetic monochrome');app.key(48)
        app.key(0,'cmd');app.text('AAA Synthetic');app.key(36)
        saved('preset-settings-and-group-persist',lambda s: any(p['name']=='Synthetic monochrome' and p['group']=='AAA Synthetic' and p['settings'].get('treatment')=='bw' for p in user(s)))
        app.expect('grouped-presets-column','Presets','AAA Synthetic','Synthetic monochrome')
        app.shot('original-presets-column')
        context('Synthetic monochrome');app.click_text('Add to Favorites',exact=True)
        saved('preset-favorite-persists',lambda s: any(p['name']=='Synthetic monochrome' and p['favorite'] for p in user(s)))
        app.click_text('File',exact=True)
        exported=export_file('Synthetic presets.lcpreset')
        data=json.loads(exported.read_text())
        assert 'Synthetic monochrome' in exported.read_text()
        report['checks'].append({'name':'native-preset-export-wrote-json','status':'passed','path':str(exported),'bytes':exported.stat().st_size})
        app.expect('preset-export-return','Synthetic monochrome')
        context('Synthetic monochrome');app.click_text('Delete Preset',exact=True)
        saved('preset-delete-persists',lambda s: not user(s))
        app.click_text('File',exact=True);app.click_text('Import Profiles & Presets...',exact=True)
        time.sleep(.4);app.key(5,'cmd+shift');time.sleep(.3)
        app.text(str(exported));app.key(36);time.sleep(.4);app.key(36)
        saved('native-preset-reimport-retains-settings',lambda s: any(p['name']=='Synthetic monochrome' and p['settings'].get('treatment')=='bw' for p in user(s)))
        app.launch(['--dark','--workspace','images'],size='960x760')
        app.expect('preset-dark-library-reopened','1 photo')
        app.click_window(app.window['bounds']['Width']*.4,app.window['bounds']['Height']*.4)
        app.key(35,'shift')
        app.expect('dark-original-presets-column','Presets','Synthetic monochrome')
        app.shot('dark-presets-column')
        report['status']='passed'
    except Exception as error:
        report['status']='failed';report['errors'].append(str(error))
        try:app.shot('failure')
        except Exception:pass
    finally:
        app.stop()
        if previous is None:os.environ.pop('POLYMATH_GPUI_IMAGES_DIR',None)
        else:os.environ['POLYMATH_GPUI_IMAGES_DIR']=previous
        report['source_unchanged']=hashlib.sha256(source.read_bytes()).hexdigest()==digest
        if not report['source_unchanged']:report['status']='failed'
        (output/'report.json').write_text(json.dumps(report,indent=2))
        print(output/'report.json',flush=True)


if __name__=='__main__':main()
