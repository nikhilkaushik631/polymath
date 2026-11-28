#!/usr/bin/env python3
"""Native EPUB reading acceptance; synthetic files and read-only local-book option."""
import argparse, hashlib, io, json, socket, time, zipfile
from pathlib import Path
from PIL import Image, ImageCms
from parity_native import APP, Native

p=argparse.ArgumentParser(description=__doc__)
p.add_argument('--binary',type=Path,required=True)
p.add_argument('--helper',type=Path,required=True)
p.add_argument('--book',type=Path)
a=p.parse_args()
out=APP/'artifacts'/('epub-native-'+time.strftime('%Y%m%d-%H%M%S'));out.mkdir()
r={'checks':[],'processes':[],'binary_sha256':hashlib.sha256(a.binary.read_bytes()).hexdigest()}
app=Native(a.binary.resolve(),a.helper.resolve(),out,r)
book=out/'Reading acceptance.epub'
image=io.BytesIO();Image.new('RGB',(600,900),(37,111,151)).save(image,format='PNG')
entries={
'mimetype':'application/epub+zip',
'META-INF/container.xml':'<container><rootfiles><rootfile full-path="OPS/book.opf"/></rootfiles></container>',
'OPS/book.opf':'<package><metadata><title>Local Reading</title><creator>Polymath QA</creator></metadata><manifest><item id="cover" href="cover.xhtml" media-type="application/xhtml+xml"/><item id="one" href="one.xhtml" media-type="application/xhtml+xml"/><item id="two" href="two.xhtml" media-type="application/xhtml+xml"/><item id="nav" href="nav.xhtml" properties="nav" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="cover"/><itemref idref="one"/><itemref idref="two"/></spine></package>',
'OPS/cover.xhtml':'<html><body><img src="cover.png" alt="Synthetic cover"/></body></html>',
'OPS/cover.png':image.getvalue(),
'OPS/one.xhtml':'<html><body><h1>Opening chapter</h1>'+''.join(f'<h2 id="note-{n}">Reading note {n}</h2><p>'+('Readable prose stays in a comfortable column. '*35)+'</p>' for n in range(1,31))+'</body></html>',
'OPS/two.xhtml':'<html><body><h1>Final chapter</h1><p>Another section of the local book.</p></body></html>',
'OPS/nav.xhtml':'<html xmlns:epub="http://www.idpf.org/2007/ops"><body><nav epub:type="toc"><ol><li><a href="cover.xhtml">Cover</a></li><li><a href="one.xhtml">Opening chapter</a></li><li><a href="two.xhtml">Final chapter</a></li>'+''.join(f'<li><a href="one.xhtml#note-{n}">Reading note {n}: a long title that wraps</a></li>' for n in range(1,31))+'</ol></nav></body></html>'}
with zipfile.ZipFile(book,'w',zipfile.ZIP_DEFLATED) as z:
    for name,value in entries.items():z.writestr(name,value)
before=hashlib.sha256(book.read_bytes()).hexdigest()
def state():
    endpoint=json.loads(app.endpoint.read_text());assert endpoint['host']=='127.0.0.1'
    with socket.create_connection((endpoint['host'],endpoint['port']),timeout=5) as conn:
        conn.sendall((json.dumps({'id':1,'token':endpoint['token'],'method':'document.inspect','params':{'workspace':'epub'}})+'\n').encode())
        response=json.loads(conn.makefile('rb').readline(1024*1024))
    assert response.get('ok'),response
    return response['result']
def check(name,predicate):
    deadline=time.monotonic()+10
    while True:
        value=state()
        if predicate(value):break
        if time.monotonic()>deadline:raise AssertionError(f'{name}: {value}')
        time.sleep(.1)
    r['checks'].append({'name':name,'status':'passed','state':value})
def page_focus():app.click_window(-100,-100)
try:
    app.launch(['--light',str(book)],'1100x850')
    app.expect('cover-fit','Local Reading','Fit to page','Page 1 of 1')
    cover_pixels=Image.open(out/'cover-fit.png')
    if cover_pixels.info.get('icc_profile'):
        cover_pixels=ImageCms.profileToProfile(cover_pixels,ImageCms.ImageCmsProfile(io.BytesIO(cover_pixels.info['icc_profile'])),ImageCms.createProfile('sRGB'),outputMode='RGB')
    else:cover_pixels=cover_pixels.convert('RGB')
    assert sum(abs(red-37)<3 and abs(green-111)<3 and abs(blue-151)<3 for red,green,blue in cover_pixels.getdata())>10000, 'Cover pixel color was not preserved'
    r['checks'].append({'name':'cover image pixels rendered correctly','status':'passed'})
    check('cover fits without scrolling',lambda s:s['scrollMax']<2 and s['chapterCount']==3)
    page_focus();app.key(24)
    check('plus zooms',lambda s:s['zoom']>1.05)
    app.key(29);check('zero fits',lambda s:s['zoom']==1 and s['scrollY']==0)
    app.key(124);check('right opens next section',lambda s:s['chapter']==2 and not s['loading'])
    app.expect('prose-column','Opening chapter','Reading note 1')
    check('long chapter has screen pages',lambda s:s['pageCount']>3)
    app.key(121);check('page down scrolls',lambda s:s['scrollY']>100)
    app.key(115,'fn');app.key(121,'fn');check('Fn page down scrolls',lambda s:s['scrollY']>100)
    app.key(119,'fn');check('end reaches last screen page',lambda s:s['page']==s['pageCount'] and s['progress']==100)
    app.key(115,'fn');check('home returns to start',lambda s:s['page']==1 and s['scrollY']<1)
    app.key(97,'fn');app.key(119,'fn');check('contents has independent scroll',lambda s:s['contentsScrollY']>100 and s['scrollY']<1)
    app.key(36);check('contents enter jumps to anchor',lambda s:s['chapter']==2 and s['scrollY']>1000)
    app.key(115,'fn');page_focus()
    b=app.window['bounds'];app.event('scroll',b['X']+b['Width']-100,b['Y']+b['Height']-100,0,-500)
    check('wheel scrolls reading page',lambda s:s['scrollY']>100)
    app.click_text('Text size',exact=True);app.key(124)
    check('text size slider supports arrows',lambda s:s['textSize']==19)
    app.key(48);app.key(48,'shift');app.key(124)
    check('Tab returns to text slider',lambda s:s['textSize']==20)
    rendered=state();app.expect('reflow-page-footer',f"Page {rendered['page']} of {rendered['pageCount']}")
    app.key(53);page_focus();app.key(3)
    check('fullscreen enabled',lambda s:s['fullscreen'] and not s['contentsVisible'])
    time.sleep(1.5);app.shot('fullscreen-reading')
    app.key(53);check('escape restores reader chrome',lambda s:not s['fullscreen'] and s['contentsVisible'])
    time.sleep(1.5)
    app.launch(['--dark',str(book)],'640x700')
    app.expect('dark-narrow-cover','Contents','Text size')
    app.click_text('View',exact=True);app.key(119,'fn');app.key(53)
    check('zoomed narrow cover has horizontal extent',lambda s:s['zoom']==3 and s['scrollMaxX']>20)
    b=app.window['bounds'];app.event('scroll',b['X']+b['Width']-100,b['Y']+b['Height']-100,-600,0)
    check('zoomed cover pans horizontally',lambda s:s['scrollX']>10)
    page_focus();app.key(29);check('fit clears both scroll axes',lambda s:s['zoom']==1 and s['scrollX']==0 and s['scrollY']==0)
    app.key(124);check('narrow chapter loads',lambda s:s['chapter']==2 and not s['loading'])
    app.shot('dark-narrow-prose')
    assert hashlib.sha256(book.read_bytes()).hexdigest()==before
    r['checks'].append({'name':'source EPUB unchanged','status':'passed'})
    if a.book:
        original=hashlib.sha256(a.book.read_bytes()).hexdigest()
        app.launch(['--dark',str(a.book)],'1200x850')
        check('local book loaded',lambda s:s['chapterCount']>1 and s['error'] is None)
        app.shot('local-book-cover');page_focus();app.key(124)
        check('local book next section',lambda s:s['chapter']==2 and not s['loading'])
        app.shot('local-book-section')
        assert hashlib.sha256(a.book.read_bytes()).hexdigest()==original
        r['checks'].append({'name':'local book unchanged','status':'passed'})
    r['status']='passed'
except BaseException as error:r.update(status='failed',error=str(error));raise
finally:
    app.stop();(out/'report.json').write_text(json.dumps(r,indent=2));print(out/'report.json',flush=True)
