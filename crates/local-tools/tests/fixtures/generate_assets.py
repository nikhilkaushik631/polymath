#!/usr/bin/env python3
"""Project independent pre-implementation geometry into the public preview API."""
import hashlib, json
from pathlib import Path
HERE=Path(__file__).parent
CORE=HERE.parents[2]/'asset-tools/tests/fixtures'
def read(name):return json.loads((CORE/name).read_text())
def ref(name):return {'path':'crates/asset-tools/tests/fixtures/'+name,'sha256':hashlib.sha256((CORE/name).read_bytes()).hexdigest()}
cases=[]
def add(name,id,options,edge,fields,**extra):
    fields={'/tool':id,'/operation':'preview','/preview/format':'PNG','/preview/mime':'image/png','/preview/alpha':'straight','/preview/jpegMatteApplied':False,**fields}
    cases.append({'name':name,'id':id,'input':json.dumps({'options':options,'previewEdge':edge},separators=(',',':'),ensure_ascii=False),'parameters':{},'expectedExtension':'json','expected':{'type':'json_fields','fields':fields},**extra})
for c in read('css-noise-independent-scenes.json'):
    options={k:c[k] for k in ('grain','detail','strength')};options['color']='#0000'
    add('css-'+c['name'],'css-noise-generator',options,240,{'/width':240,'/height':240,'/preview/width':240,'/preview/height':240,'/requestedFormat':'CSS','/svg':None,'/svgDataUri':None,'/options/grain':c['grain'],'/options/detail':c['detail'],'/options/strength':c['strength']},cssNoise={'baseFrequency':format(c['grain']/100,'g'),'octaves':str(c['detail']),'strength':c['strength']})
for c in read('native-geometry-fixtures.json')['cases']:
    o=c['parameters'];fields={'/width':o['width'],'/height':o['height'],'/preview/width':o['width'],'/preview/height':o['height'],'/requestedFormat':None,'/svg':None,'/svgDataUri':None,'/options/mode':o['mode'],'/options/seed':o['seed']}
    if c['exactRgbaSha256']:fields['/preview/rgbaSha256']=c['exactRgbaSha256']
    if not c['copyCss']:fields['/css']=None
    add(c['name'],c['id'],o,128,fields,pixelSamples=c['samples'],pixelTolerance=c['tolerance'],cssExpected=c['copyCss'])
for fmt in ['PNG','JPG','WebP','SVG']:
    rgba=bytes([17,34,51,68])*16*8
    add('placeholder-alpha-'+fmt,'placeholder-image',{'width':16,'height':8,'text':' ','background':'#1234','foreground':'#fff','pattern':'none','format':fmt},128,{'/width':16,'/height':8,'/preview/width':16,'/preview/height':8,'/requestedFormat':fmt,'/preview/rgbaSha256':hashlib.sha256(rgba).hexdigest(),'/css':None},uniformRgba=[17,34,51,68],svgExpected=True)
for pattern in ['cross','grid']:
    add('placeholder-'+pattern,'placeholder-image',{'width':64,'height':48,'text':'Original\nA & B','background':'#ffffff','foreground':'#000000','pattern':pattern,'format':'PNG'},64,{'/width':64,'/height':48,'/preview/width':64,'/preview/height':48,'/options/pattern':pattern,'/options/text':'Original\nA & B','/requestedFormat':'PNG','/css':None},svgExpected=True,requiresNonuniformPixels=True)
# Dimensions are derived from the specified aspect ratio; this remains only a preview.
add('large-source-small-preview','noise-texture-generator',{'mode':'solid','width':8000,'height':4000,'colors':['#f00','#00f']},16,{'/width':8000,'/height':4000,'/preview/width':16,'/preview/height':8,'/preview/rgbaSha256':hashlib.sha256(bytes([255,0,0,255])*16*8).hexdigest()},uniformRgba=[255,0,0,255],cssExpected=True)
invalid=[]
for c in read('fixtures-proposal.json')['invalidCases']:
    invalid.append({'name':c['name'],'id':c['id'],'input':json.dumps({'options':c['parameters'],'previewEdge':16},separators=(',',':')),'parameters':{}})
for name,payload in [('unknown-wrapper',{'options':{},'path':'/synthetic/not-opened'}),('native-action',{'options':{},'operation':'save'}),('edge-zero',{'previewEdge':0}),('edge-high',{'previewEdge':1025}),('edge-fractional',{'previewEdge':1.5}),('options-null',{'options':None})]:
    invalid.append({'name':name,'id':'placeholder-image','input':json.dumps(payload),'parameters':{}})
for name,text in [('duplicate-wrapper','{"options":{},"previewEdge":16,"previewEdge":32}'),('duplicate-option','{"options":{"width":16,"width":32}}')]:invalid.append({'name':name,'id':'placeholder-image','input':text,'parameters':{}})
result={'schemaVersion':1,'status':'independent expectations frozen before public adapter execution','provenance':{'method':'Structural projection of original pre-implementation geometry/options; new uniform RGBA hashes from Python hashlib, no production output used','sources':[ref(x) for x in ['native-geometry-fixtures.json','css-noise-independent-scenes.json','fixtures-proposal.json']],'nativeExportNotExercised':True},'cases':cases,'invalidCases':invalid}
(HERE/'asset_workspaces.json').write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n')
print(len(cases),'positives,',len(invalid),'rejections')
