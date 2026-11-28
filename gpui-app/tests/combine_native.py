#!/usr/bin/env python3
"""Original Tools landing, native mixed-source combine and generated-tab save."""
import argparse,hashlib,json,socket,time
from pathlib import Path
from pypdf import PdfReader
from parity_native import APP,WORKSPACE,Native,fixtures
p=argparse.ArgumentParser(description=__doc__);p.add_argument('--helper',type=Path,required=True);p.add_argument('--binary',type=Path,default=WORKSPACE/'reader/target/debug/polymath-gpui');args=p.parse_args()
out=APP/'artifacts'/('combine-native-'+time.strftime('%Y%m%d-%H%M%S'));out.mkdir();files=fixtures(out/'fixtures')
text_file=out/'fixtures'/'native.txt';text_file.write_text('Combined text page fixture\n')
sources=[files['pdf'],text_file];hashes={str(path):hashlib.sha256(path.read_bytes()).hexdigest() for path in sources}
r={'binary_sha256':hashlib.sha256(args.binary.read_bytes()).hexdigest(),'synthetic_only':True,'checks':[],'processes':[]}
app=Native(args.binary.resolve(),args.helper.resolve(),out,r)
def inspect():
    endpoint=json.loads(app.endpoint.read_text());assert endpoint['host']=='127.0.0.1'
    with socket.create_connection((endpoint['host'],endpoint['port']),timeout=5) as stream:
        stream.sendall((json.dumps({'id':1,'token':endpoint['token'],'method':'app.inspect','params':{}})+'\n').encode())
        response=json.loads(stream.makefile('rb').readline(1024*1024))
    assert response.get('ok');return response['result']
try:
    app.launch(['--light','--workspace','pdf-tools'])
    app.expect('tools-landing','Work with PDFs','Tool catalog','Choose a PDF','Open combine','MORE TOOLS')
    app.click_text('Open combine');app.expect('combine-empty','Combine Files','Add files')
    for index,path in enumerate(sources):
        app.click_text('Add files',occurrence=-1)
        time.sleep(.5);app.key(5,'cmd+shift');time.sleep(.3);app.text(str(path));app.key(36);time.sleep(.4);app.key(36)
        app.expect('combined-source-'+str(index),path.name,f'{index+1} files')
    app.click_text('Combine',exact=True,occurrence=-1)
    app.expect('generated-pdf','Combined.pdf','Native PDF fixture')
    state=inspect();assert state['readerTabs']==1 and state['dirty'],state
    r['checks'].append({'name':'generated PDF is a distinct unsaved tab','status':'passed'})
    app.click_window(450,380);saved=app.save_as('combined-output.pdf',None)
    reader=PdfReader(saved);assert len(reader.pages)==3,len(reader.pages)
    assert 'Native PDF fixture' in reader.pages[0].extract_text()
    assert 'Combined text page fixture' in reader.pages[2].extract_text()
    deadline=time.monotonic()+10
    while inspect()['dirty'] and time.monotonic()<deadline:time.sleep(.1)
    assert not inspect()['dirty'],'Save Copy did not clear generated PDF dirty state'
    r['checks'].append({'name':'mixed PDF/text order and generated save lifecycle','status':'passed','pages':3})
    for path in sources:assert hashlib.sha256(path.read_bytes()).hexdigest()==hashes[str(path)],path
    app.launch(['--dark','--workspace','pdf-tools'],'640x600');app.expect('tools-narrow-dark','Work with PDFs','Tool catalog')
    r['status']='passed'
except BaseException as e:r.update(status='failed',error=str(e));raise
finally:app.stop();(out/'report.json').write_text(json.dumps(r,indent=2));print(out/'report.json')
