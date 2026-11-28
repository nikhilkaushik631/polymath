#!/usr/bin/env python3
"""Capture the existing native app with synthetic inputs for GPUI parity work."""
import hashlib, importlib.util, json, os, subprocess, time
from pathlib import Path
from parity_native import APP, fixtures

root=APP.parent
out=APP/'artifacts'/('legacy-baseline-'+time.strftime('%Y%m%d-%H%M%S'))
out.mkdir(parents=True)
files=fixtures(out/'fixtures')
spec=importlib.util.spec_from_file_location('bridge',root/'packaging/agent_bridge.py')
bridge=importlib.util.module_from_spec(spec);spec.loader.exec_module(bridge)
binary=root/'dist/Polymath.app/Contents/MacOS/Polymath'
endpoint=out/'control.json'
env=os.environ.copy();env.update(POLYMATH_NO_PREFS='1',PDFCRAFT_SYSTEM_FONTS='0')
log=(out/'app.log').open('w')
process=subprocess.Popen([str(binary),'--control',str(endpoint)],stdout=log,stderr=log,env=env)
report={'binary':str(binary),'binary_sha256':hashlib.sha256(binary.read_bytes()).hexdigest(),'pid':process.pid,'screenshots':[],'synthetic_only':True}
def call(method,params=None):return bridge.request(endpoint,method,params)
def shot(name):
    subprocess.run(['/usr/bin/swift','-e',f'import AppKit; NSRunningApplication(processIdentifier:{process.pid})?.activate(options:[.activateAllWindows])'],capture_output=True,check=True,timeout=25)
    time.sleep(.7)
    path=out/(name+'.png');call('ui.screenshot',{'path':str(path)})
    try:widgets=call('ui.inspect',{'limit':1000})
    except RuntimeError:widgets=[]
    (out/(name+'-widgets.json')).write_text(json.dumps(widgets,indent=2)+'\n')
    report['screenshots'].append({'name':name,'path':str(path)})
    print(path,flush=True)
try:
    deadline=time.monotonic()+45
    while not endpoint.exists():
        if process.poll() is not None or time.monotonic()>deadline:raise RuntimeError('Legacy app startup failed')
        time.sleep(.2)
    for dark in [False,True]:
        theme='dark' if dark else 'light'
        call('app.theme',{'dark':dark});call('app.workspace',{'workspace':'home'});shot('home-'+theme)
        call('app.open',{'path':str(files['pdf'])});call('app.workspace',{'workspace':'reader'});time.sleep(2);shot('pdf-reader-'+theme)
        call('app.workspace',{'workspace':'tools'});shot('pdf-tools-'+theme)
        try:call('ui.command',{'id':'page.organize'});shot('pdf-organize-'+theme)
        except RuntimeError as error:report.setdefault('notes',[]).append(str(error))
        call('app.settings',{'visible':True,'page':'appearance'});shot('settings-'+theme)
        call('app.settings',{'visible':False})
    call('app.theme',{'dark':False})
    for workspace in ['writer','sheets','slides','video','compress','whiteboard']:
        call('app.workspace',{'workspace':workspace});shot(workspace+'-light')
    report['status']='captured'
except BaseException as error:
    report.update(status='failed',error=str(error));raise
finally:
    if process.poll() is None:
        process.terminate()
        try:process.wait(timeout=5)
        except subprocess.TimeoutExpired:process.kill();process.wait(timeout=5)
    report['process_stopped']=process.poll() is not None
    (out/'report.json').write_text(json.dumps(report,indent=2)+'\n');log.close()
    print(out/'report.json',flush=True)
