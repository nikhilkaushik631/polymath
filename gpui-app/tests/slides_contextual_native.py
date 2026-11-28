#!/usr/bin/env python3
"""Original contextual ribbon controls, dialogs, undo, and saved presentation output."""
import argparse,base64,hashlib,io,json,time,zipfile
from pathlib import Path
from PIL import Image
from parity_native import APP,WORKSPACE,Native
from slides_native import query
p=argparse.ArgumentParser(description=__doc__)
p.add_argument('--binary',type=Path,default=WORKSPACE/'reader/target/debug/polymath-gpui')
p.add_argument('--helper',type=Path,required=True)
a=p.parse_args();out=APP/'artifacts'/('slides-contextual-native-'+time.strftime('%Y%m%d-%H%M%S'));out.mkdir()
r={'checks':[],'processes':[],'synthetic_only':True,'binary_sha256':hashlib.sha256(a.binary.read_bytes()).hexdigest()}
app=Native(a.binary.resolve(),a.helper.resolve(),out,r)
def click(label,lowest=False,scroll=False):
    aliases={'Alt Text':'Alt','Insert Below':'Below','Change Chart Type':'Chart Type','Edit Data':'Data','Slide Size':'Slide Size'}
    for attempt in range(6 if scroll else 1):
        app.raise_window();shot,rects=app.shot('locate')
        boxes=[b for b in rects if b['text'].strip().rstrip('….▾ ').replace(' %','%')==label]
        boxes=boxes or json.loads(app.call('ocr-phrase',str(shot),label))
        if not boxes and label in aliases:boxes=[b for b in rects if b['text'].strip()==aliases[label]]
        if boxes:break
        w=app.window['bounds'];app.event('scroll',w['X']+w['Width']*.6,w['Y']+min(310,w['Height']*.4),-450,0)
    assert boxes,'Missing original control: '+label
    b=(min if lowest else max)(boxes,key=lambda b:b['y']);w=app.window['bounds']
    app.event('click',w['X']+(b['x']+b['width']/2)*w['Width'],w['Y']+(1-b['y']-b['height']/2)*w['Height'])
def shape():return query(app,'shape.inspect')['shape']
def table_summary():return next(s['table']for s in query(app,'slide.inspect')['shapes']if 'table'in s)
def chart_summary():return next(s['chart']for s in query(app,'slide.inspect')['shapes']if 'chart'in s)
try:
    app.launch(['--light','--workspace','slides'],'1500x1000')
    query(app,'shape.insert',{'preset':'rect','rect':[80,80,150,90]})
    click('Shape Format');click('Alt Text',scroll=True)
    app.expect('alt-text-original','Mark as decorative','How would you describe')
    app.text('Native contextual object description');click('OK',lowest=True)
    assert shape()['descr']=='Native contextual object description'
    r['checks'].append({'name':'original Alt Text dialog writes actual selected object description','status':'passed'})
    query(app,'insert.table',{'rows':2,'cols':3,'rect':[80,220,330,100]})
    click('Table Design',scroll=True);app.expect('table-design-original','Header Row','Total Row','First Column','Banded Rows','Banded Columns')
    before=shape();click('Header Row');after=shape();assert before!=after
    click('Undo');assert shape()==before
    click('Layout',scroll=True);click('Insert Below',scroll=True);assert table_summary()['rows']==3
    click('Undo');assert table_summary()['rows']==2
    r['checks'].append({'name':'table options and insert-row original controls retain one-step Undo','status':'passed'})
    query(app,'insert.chart',{'type':'column','categories':['January','February'],'series':[{'name':'Sales','values':[10,20]}],'rect':[450,100,250,180]})
    click('Chart Design',scroll=True);click('Change Chart Type');click('Pie');assert chart_summary()['type']=='Pie'
    click('Edit Data');app.expect('chart-data-original','first row','series names','+ Row','+ Series')
    # Initial focus is the original blank top-left grid cell; the next field is the series name.
    app.key(48);app.key(0,'cmd');app.text('Native series');click('OK',lowest=True)
    assert chart_summary()['series'][0]['name']=='Native series'
    r['checks'].append({'name':'chart contextual type/data dialogs update actual series','status':'passed'})
    raw=io.BytesIO();Image.new('RGB',(180,100),(40,110,170)).save(raw,format='PNG')
    query(app,'insert.picture',{'name':'context.png','data':base64.b64encode(raw.getvalue()).decode(),'rect':[450,320,180,100]})
    click('Picture Format',scroll=True);click('Transparency');click('50%')
    picture=shape();assert picture['kind']['fill']['alpha']==0.5,picture
    click('Crop',scroll=True);click('Crop 10% each side');assert shape()!=picture
    click('Undo');assert shape()==picture
    r['checks'].append({'name':'picture transparency and crop controls update selected picture with Undo','status':'passed'})
    click('Design');click('Slide Size',scroll=True);click('Custom Slide Size')
    app.expect('custom-slide-size','Slides sized for','Width (in)','Height (in)','Maximize content')
    app.key(0,'cmd');app.text('12');click('OK',lowest=True)
    saved=app.save_as('original-context-controls.pptx')
    with zipfile.ZipFile(saved)as archive:
        assert b'Native contextual object description'in archive.read('ppt/slides/slide1.xml')
        assert any(b'Native series'in archive.read(name)for name in archive.namelist()if name.startswith('ppt/charts/chart')and name.endswith('.xml'))
        assert b'cx="10972800"'in archive.read('ppt/presentation.xml')
    r['checks'].append({'name':'native custom slide size and contextual changes persist to PPTX','status':'passed','path':str(saved)})
    app.launch(['--dark','--workspace','slides',str(saved)],'640x700');app.shot('contextual-dark-narrow')
    r['status']='passed'
except BaseException as error:r.update(status='failed',error=str(error));raise
finally:app.stop();(out/'report.json').write_text(json.dumps(r,indent=2));print(out/'report.json',flush=True)
