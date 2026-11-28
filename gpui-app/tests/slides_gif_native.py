#!/usr/bin/env python3
"""Original animated-picture clock and native pause/resume control, using synthetic pixels."""
import argparse, base64, hashlib, io, json, time
from pathlib import Path
from PIL import Image, ImageCms
from parity_native import APP, WORKSPACE, Native
from slides_native import query

p = argparse.ArgumentParser(description=__doc__)
p.add_argument('--binary', type=Path, default=WORKSPACE/'reader/target/debug/polymath-gpui')
p.add_argument('--helper', type=Path, required=True)
a = p.parse_args()
out = APP/'artifacts'/('slides-gif-native-'+time.strftime('%Y%m%d-%H%M%S'))
out.mkdir()
r = {'checks': [], 'processes': [], 'synthetic_only': True,
     'binary_sha256': hashlib.sha256(a.binary.read_bytes()).hexdigest()}
app = Native(a.binary.resolve(), a.helper.resolve(), out, r)

def frame(name):
    path, _ = app.shot(name)
    source = Image.open(path)
    profile = source.info.get('icc_profile')
    rgb = (ImageCms.profileToProfile(source, ImageCms.ImageCmsProfile(io.BytesIO(profile)),
                                    ImageCms.createProfile('sRGB'), outputMode='RGB')
           if profile else source.convert('RGB'))
    red, blue, points = 0, 0, []
    for y in range(int(rgb.height*.4), int(rgb.height*.94), 3):
        for x in range(int(rgb.width*.1), int(rgb.width*.95), 3):
            rr, gg, bb = rgb.getpixel((x, y))
            if rr > 210 and gg < 50 and bb < 50:
                red += 1; points.append((x, y))
            elif bb > 210 and rr < 50 and gg < 50:
                blue += 1; points.append((x, y))
    assert max(red, blue) > 400, (name, red, blue)
    return ('red' if red > blue else 'blue'), points, rgb.size

def alternates(name):
    observed = set()
    for i in range(8):
        colour, _, _ = frame(name+'-'+str(i)); observed.add(colour)
        if len(observed) == 2: return
        time.sleep(.17)
    raise AssertionError((name, 'GIF never advanced to both actual frame colours', observed))

def toggle():
    _, points, (width, height) = frame('gif-button-locate')
    w = app.window['bounds']
    # Original button: 24-unit circle, 6-unit inset, at retained125% UI scale.
    x = min(p[0] for p in points)*w['Width']/width + 22.5
    y = max(p[1] for p in points)*w['Height']/height - 22.5
    app.event('click', w['X']+x, w['Y']+y)

try:
    raw = io.BytesIO()
    Image.new('RGB', (320, 180), (255, 0, 0)).save(raw, format='GIF', save_all=True,
        append_images=[Image.new('RGB', (320, 180), (0, 0, 255))], duration=[400, 400], loop=0)
    app.launch(['--light', '--workspace', 'slides'], '1500x1000')
    query(app, 'insert.picture', {'name':'two-frames.gif', 'data':base64.b64encode(raw.getvalue()).decode(),
                                 'rect':[220, 190, 360, 220]})
    r['inserted_shape'] = query(app, 'shape.inspect')
    rendered = query(app, 'file.render', {'scale': .6, 'edit': True})
    (out/'engine-first-frame.png').write_bytes(base64.b64decode(rendered['png']))
    saved_bytes = query(app, 'file.saveBytes', {'format':'deckcraft'})
    (out/'diagnostic-animation.deckcraft').write_bytes(base64.b64decode(saved_bytes['data']))
    before = query(app, 'document.inspect')['undo']
    time.sleep(1.0)  # The retained renderer completes asynchronously after insertion.
    alternates('editor-playing')
    toggle(); time.sleep(1.2)  # Allow the already-running raster frame to finish.
    held = frame('editor-paused')[0]
    time.sleep(.55); assert frame('editor-still-paused')[0] == held
    time.sleep(.55); assert frame('editor-held-again')[0] == held
    toggle(); alternates('editor-resumed')
    assert query(app, 'document.inspect')['undo'] == before
    r['checks'].append({'name':'native animated GIF advances, holds on Pause, resumes without changing Undo', 'status':'passed'})
    saved = app.save_as('animated-original.deckcraft')
    app.launch(['--dark', '--workspace', 'slides', str(saved)], '640x700')
    app.shot('gif-dark-narrow')
    r['status'] = 'passed'
except BaseException as error:
    r.update(status='failed', error=str(error)); raise
finally:
    app.stop(); (out/'report.json').write_text(json.dumps(r, indent=2)); print(out/'report.json', flush=True)
