#!/usr/bin/env python3
"""Native original Writer Paragraph dialog, validation, RTL units and DOCX persistence."""
import argparse
import hashlib
import json
import time
import zipfile
import xml.etree.ElementTree as ET
from pathlib import Path
from parity_native import APP, WORKSPACE, Native, fixtures


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--binary', type=Path, default=WORKSPACE/'reader/target/debug/polymath-gpui')
    parser.add_argument('--helper', type=Path, required=True)
    args = parser.parse_args()
    out = APP/'artifacts'/('writer-paragraph-native-'+time.strftime('%Y%m%d-%H%M%S'))
    out.mkdir()
    document = fixtures(out/'fixtures')['office']
    original = hashlib.sha256(document.read_bytes()).hexdigest()
    report = {'checks': [], 'processes': [], 'synthetic_only': True,
              'binary_sha256': hashlib.sha256(args.binary.read_bytes()).hexdigest()}
    app = Native(args.binary.resolve(), args.helper.resolve(), out, report)

    def phrase(label, offset=(0, 0), lowest=False):
        for attempt in range(2):
            app.raise_window(); image, _ = app.shot('locate')
            boxes = json.loads(app.call('ocr-phrase', str(image), label))
            if not boxes and label in ('OK', 'Line spacing', 'Before (pt)', 'After (pt)', 'Indents and Spacing', 'Line and Page Breaks', 'Asian Typography'):
                bounds=app.window['bounds']
                app.event('scroll', bounds['X']+bounds['Width']*.62, bounds['Y']+bounds['Height']*.7, 0, 700 if label in ('Indents and Spacing','Line and Page Breaks','Asian Typography') else -520)
                image,_=app.shot('dialog-scrolled')
                boxes=json.loads(app.call('ocr-phrase',str(image),label))
            assert boxes, 'Missing visible control '+label
            box = (min if lowest else max)(boxes, key=lambda b:b['y'])
            bounds = app.window['bounds']
            x = bounds['X']+(box['x']+box['width']/2)*bounds['Width']+offset[0]
            y = bounds['Y']+(1-box['y']-box['height']/2)*bounds['Height']+offset[1]
            try:
                app.event('click', x, y)
                return
            except RuntimeError as error:
                if not app._refused_main_window_input(error, attempt): raise

    def field(label, value):
        # Original dialog labels occupy150 logical px, then12px gap. The field
        # begins to their right. Locate the actual label and click its row.
        app.raise_window(); image, _ = app.shot('field-locate')
        boxes = json.loads(app.call('ocr-phrase', str(image), label))
        if not boxes:
            bounds=app.window['bounds']
            app.event('scroll',bounds['X']+bounds['Width']*.62,bounds['Y']+bounds['Height']*.7,0,-420 if label in ('Before (pt)','After (pt)','Line spacing') else 420)
            image,_=app.shot('field-scrolled')
            boxes=json.loads(app.call('ocr-phrase',str(image),label))
        assert boxes, label
        box = max(boxes, key=lambda b:b['y']); bounds = app.window['bounds']
        app.event('click', bounds['X']+box['x']*bounds['Width']+190*1.25,
                  bounds['Y']+(1-box['y']-box['height']/2)*bounds['Height'])
        app.key(0, 'cmd'); app.text(value)

    try:
        app.launch(['--light', '--workspace', 'writer', str(document)], '1500x1000')
        phrase('Home', lowest=True)
        # The original group has seven26px icons, six2px gaps,14px padding.
        # Its launcher is11px from its right edge; all geometry uses125% scale.
        phrase('Paragraph', ((208/2-11)*1.25, 0), lowest=True)
        app.expect('paragraph-original-tabs', 'Indents and Spacing', 'Line and Page Breaks', 'Asian Typography')
        phrase('Right-to-left')
        field('Left (inches)', '1.25'); field('Right (inches)', '0.5')
        field('First line (inches)', '-0.25'); field('Before (pt)', '6'); field('After (pt)', '12')
        field('Line spacing', 'NaN'); phrase('OK', lowest=True)
        app.expect('invalid-value-retains-dialog', 'finite number')
        field('Line spacing', '1.5')
        phrase('Line and Page Breaks'); phrase('Keep with next'); phrase('Page break before')
        phrase('Asian Typography'); app.expect('asian-original-controls', 'Line-breaking rules', 'Asian and Latin text')
        phrase('OK', lowest=True)
        saved = app.save_as('paragraph-edited.docx')
        with zipfile.ZipFile(saved) as archive:
            tree = ET.fromstring(archive.read('word/document.xml'))
        ns = {'w':'http://schemas.openxmlformats.org/wordprocessingml/2006/main'}
        w = '{'+ns['w']+'}'
        props = tree.find('.//w:pPr', ns)
        assert props is not None
        indent = props.find('w:ind', ns)
        assert indent is not None and indent.get(w+'left', indent.get(w+'start')) == '720', ET.tostring(props)
        assert indent.get(w+'right', indent.get(w+'end')) == '1800', ET.tostring(props)
        assert indent.get(w+'hanging') == '360', ET.tostring(props)
        spacing = props.find('w:spacing', ns)
        assert spacing is not None and spacing.get(w+'before') == '120' and spacing.get(w+'after') == '240', ET.tostring(props)
        assert spacing.get(w+'line') == '360', ET.tostring(props)
        assert props.find('w:bidi', ns) is not None and props.find('w:keepNext', ns) is not None and props.find('w:pageBreakBefore', ns) is not None
        assert hashlib.sha256(document.read_bytes()).hexdigest() == original
        report['checks'].append({'name':'native-paragraph-save', 'status':'passed', 'path':str(saved), 'paragraph_properties':ET.tostring(props).decode()})
        app.launch(['--dark', '--workspace', 'writer', str(saved)], '640x600')
        # The supplemental command search is hidden at this narrow width. Keep
        # the narrow acceptance to saved document rendering until launcher scroll QA.
        app.expect('saved-dark-narrow','paragraph-edited')
        report['status'] = 'passed'
    except BaseException as error:
        report.update(status='failed', error=str(error)); raise
    finally:
        app.stop(); (out/'report.json').write_text(json.dumps(report, indent=2)+'\n'); print(out/'report.json', flush=True)

if __name__ == '__main__': main()
