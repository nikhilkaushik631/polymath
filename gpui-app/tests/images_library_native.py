#!/usr/bin/env python3
"""Original Images organization: explicit folder import, album membership, undo and reopen."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import time
from PIL import Image
from parity_native import Native,native_helper_source


def main():
    checkout=Path(__file__).resolve().parents[2]
    output=checkout/"gpui-app/artifacts"/time.strftime("images-library-native-%Y%m%d-%H%M%S");output.mkdir()
    binary=Path(sys.argv[1]).resolve() if len(sys.argv)>1 else checkout/"gpui-app/artifacts/native-test-app/Polymath GPUI QA.app/Contents/MacOS/polymath-gpui"
    helper=output/"helper";(output/"helper.swift").write_text(native_helper_source())
    subprocess.run(["/usr/bin/swiftc","-O",str(output/"helper.swift"),"-o",str(helper)],check=True,capture_output=True)
    folder=output/"selected-folder";folder.mkdir()
    for name,color in [("a.png",(48,96,144)),("b.png",(144,96,48))]:Image.new("RGB",(640,480),color).save(folder/name)
    hashes={p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in folder.iterdir()}
    private=output/"private-library";previous=os.environ.get("POLYMATH_GPUI_IMAGES_DIR");os.environ["POLYMATH_GPUI_IMAGES_DIR"]=str(private)
    report={"synthetic_only":True,"checks":[],"processes":[],"errors":[]};app=Native(binary,helper,output,report)
    def phrase(text):
        app.raise_window();shot,_=app.shot("library-phrase")
        boxes=json.loads(app.call("ocr-phrase",str(shot),text));assert boxes,"Missing phrase: "+text
        box=sorted(boxes,key=lambda b:-b["y"])[0];b=app.window["bounds"]
        app.event("click",b["X"]+(box["x"]+box["width"]/2)*b["Width"],b["Y"]+(1-box["y"]-box["height"]/2)*b["Height"])
    def saved(label,predicate):
        deadline=time.monotonic()+20
        while time.monotonic()<deadline:
            try:
                state=json.loads((private/"library.json").read_text())
                if predicate(state):report["checks"].append({"name":label,"status":"passed"});return state
            except (FileNotFoundError,json.JSONDecodeError):pass
            time.sleep(.15)
        raise AssertionError("Private library did not reach: "+label)
    def albums(state):return list(state["catalog"].get("albums",{}).values())
    try:
        app.launch(["--light","--workspace","images"])
        app.expect("empty-library","Import")
        app.click_text("Import",exact=True)
        time.sleep(.4);app.key(5,"cmd+shift");time.sleep(.3);app.text(str(folder));app.key(36);time.sleep(.4);app.key(36)
        app.expect("folder-import","2 photos","a.png","b.png")
        saved("explicit-folder-import-keeps-two-library-photos",lambda s:len(s["catalog"]["photos"])==2 and all(not p.get("local",False) for p in s["catalog"]["photos"].values()))
        app.click_text("a.png",exact=True);app.key(0,"cmd")
        phrase("File");app.click_text("New Album",exact=False)
        app.expect("album-dialog","Include selected photos")
        app.key(0,"cmd");app.text("Favorites")
        app.click_text("Include selected photos",exact=False)
        app.click_text("Save",exact=True)
        saved("album-captures-selected-photos",lambda s:any(a["name"]=="Favorites" and len(a["photos"])==2 for a in albums(s)))
        app.key(6,"cmd")
        saved("album-creation-undo-preserves-original-photos",lambda s:not albums(s) and len(s["catalog"]["photos"])==2)
        app.key(6,"cmd+shift")
        saved("album-creation-redo-restores-membership",lambda s:any(a["name"]=="Favorites" and len(a["photos"])==2 for a in albums(s)))
        app.key(37,"cmd+shift")
        app.expect("original-library-sidebar","My Photos","Favorites","Folders")
        app.click_text("Folders",exact=True)
        app.expect("original-date-keyword-groups","By Date","Keywords")
        phrase("Help");app.click_text("About Images",exact=True)
        app.expect("original-about","Polymath Images","Contributors","Models")
        app.click_text("Contributors",exact=True)
        app.expect("original-contributor-controls","Username","Display name","Real name","Grab bag","Table")
        app.click_text("Models",exact=True)
        app.expect("original-model-credits","Company","Model","Commits")
        app.key(53)
        app.launch(["--dark","--workspace","images"])
        app.expect("dark-library-reopen","2 photos")
        app.click_text("a.png",exact=True);app.key(37,"cmd+shift")
        app.expect("dark-persisted-album","Favorites","My Photos")
        app.click_text("Favorites",exact=False)
        app.expect("dark-album-contents","a.png","b.png")
        report["status"]="passed"
    except Exception as error:
        report["status"]="failed";report["errors"].append(str(error))
        try:app.shot("failure")
        except Exception:pass
    finally:
        app.stop()
        if previous is None:os.environ.pop("POLYMATH_GPUI_IMAGES_DIR",None)
        else:os.environ["POLYMATH_GPUI_IMAGES_DIR"]=previous
        report["fixtures_unchanged"]=all(hashlib.sha256((folder/name).read_bytes()).hexdigest()==value for name,value in hashes.items())
        if not report["fixtures_unchanged"]:report["status"]="failed"
        (output/"report.json").write_text(json.dumps(report,indent=2));print(output/"report.json",flush=True)
if __name__=="__main__":main()
