#!/usr/bin/env python3
"""Original Import review, actual Copy/Move, undo and restart; synthetic files only."""
import hashlib
import json
import os
import re
from pathlib import Path
import subprocess
import sys
import time
from PIL import Image
from parity_native import Native, native_helper_source


def main():
    checkout=Path(__file__).resolve().parents[2]
    output=checkout/"gpui-app/artifacts"/time.strftime("images-import-native-%Y%m%d-%H%M%S");output.mkdir()
    binary=Path(sys.argv[1]).resolve() if len(sys.argv)>1 else checkout/"gpui-app/artifacts/native-test-app/Polymath GPUI QA.app/Contents/MacOS/polymath-gpui"
    helper=output/"helper";(output/"helper.swift").write_text(native_helper_source())
    subprocess.run(["/usr/bin/swiftc","-O",str(output/"helper.swift"),"-o",str(helper)],check=True,capture_output=True)
    sources=output/"Copy sources";sources.mkdir()
    for name,color in [("blue.png",(48,96,144)),("red.png",(144,96,48))]:
        Image.new("RGB",(640,480),color).save(sources/name)
    originals={path.name:hashlib.sha256(path.read_bytes()).hexdigest() for path in sources.iterdir()}
    copies=output/"Copies";copies.mkdir()
    move_source=output/"Synthetic move.png";Image.new("RGB",(96,72),(45,160,80)).save(move_source)
    move_digest=hashlib.sha256(move_source.read_bytes()).hexdigest()
    private=output/"private-library";previous=os.environ.get("POLYMATH_GPUI_IMAGES_DIR");os.environ["POLYMATH_GPUI_IMAGES_DIR"]=str(private)
    report={"synthetic_only":True,"checks":[],"processes":[],"errors":[]};app=Native(binary,helper,output,report)
    moved_target=None

    def panel_path(path):
        time.sleep(.4);app.key(5,"cmd+shift");time.sleep(.3)
        app.text(str(path));app.key(36);time.sleep(.4);app.key(36)

    def review(path):
        app.click_text("Import",exact=True);panel_path(path)
        app.expect("original-import-review","Import Photos","Transfer","Add in place","Check All")

    def locate(label,scroll=False):
        for _ in range(14 if scroll else 1):
            app.raise_window();shot,_=app.shot("import-find-"+label.replace(" ","-"))
            boxes=json.loads(app.call("ocr-phrase",str(shot),label))
            # The modal form label column is on the left; this excludes filename text.
            boxes=[box for box in boxes if .02<box["x"]<.55]
            if boxes:return sorted(boxes,key=lambda box:box["x"])[0]
            if scroll:
                bounds=app.window["bounds"]
                app.event("scroll",bounds["X"]+bounds["Width"]*.6,bounds["Y"]+bounds["Height"]*.68,0,-220)
                time.sleep(.15)
        raise AssertionError("Missing Import field: "+label)

    def field(label,text):
        box=locate(label,True);bounds=app.window["bounds"]
        app.click_window(box["x"]*bounds["Width"]+160,(1-box["y"]-box["height"]/2)*bounds["Height"])
        app.key(0,"cmd");app.text(text)

    def choice(label):
        box=locate(label,True);bounds=app.window["bounds"]
        app.click_window((box["x"]+box["width"]/2)*bounds["Width"],(1-box["y"]-box["height"]/2)*bounds["Height"])

    def selector(label):
        box=locate(label,True);bounds=app.window["bounds"]
        app.click_window(box["x"]*bounds["Width"]+170,(1-box["y"]-box["height"]/2)*bounds["Height"])

    def zero_selected(label, *texts):
        rows=app.expect(label, "of 2 selected", *texts)
        assert any(re.search(r"\b[0o]\s*of\s*2\s*selected", row["text"], re.I) for row in rows), "Zero selection count was not visible"

    def saved(label,predicate):
        deadline=time.monotonic()+30
        while time.monotonic()<deadline:
            try:
                state=json.loads((private/"library.json").read_text())
                if predicate(state):report["checks"].append({"name":label,"status":"passed"});return state
            except (FileNotFoundError,json.JSONDecodeError):pass
            time.sleep(.15)
        raise AssertionError("Private library did not reach: "+label)

    try:
        app.launch(["--light","--workspace","images"]);app.expect("empty-images-library","Import")
        review(sources)
        app.expect("two-reviewed-candidates","2 of 2 selected","blue.png","red.png")
        app.click_text("Uncheck All",exact=True);zero_selected("no-candidates-checked")
        app.click_text("Check All",exact=True);app.click_text("Copy",exact=True)
        app.click_text("Choose",exact=False);panel_path(copies)
        selector("Folders");choice("Into one folder")
        selector("Album");choice("New album")
        field("Name","Reviewed photos");field("Keywords","reviewed, synthetic")
        app.shot("original-copy-options")
        app.click_text("Import 2 Photos",exact=True)
        state=saved("copy-persists-original-options",lambda state:len(state["catalog"]["photos"])==2 and all("reviewed" in photo["meta"]["keywords"] for photo in state["catalog"]["photos"].values()))
        assert any(album["name"]=="Reviewed photos" and len(album["photos"])==2 for album in state["catalog"]["albums"].values())
        for name,digest in originals.items():assert hashlib.sha256((copies/name).read_bytes()).hexdigest()==digest
        report["checks"].append({"name":"copy-writes-verified-files-and-album-membership","status":"passed"})
        app.key(6,"cmd");saved("import-is-one-undo-step",lambda state:len(state["catalog"]["photos"])==0)
        app.key(6,"cmd+shift");saved("import-redo-restores-both-photos",lambda state:len(state["catalog"]["photos"])==2)
        review(move_source);app.click_text("Move",exact=True);app.shot("original-move-choice")
        app.click_text("Move 1 Photo",exact=True)
        state=saved("explicit-move-record-is-durable",lambda state:len(state["catalog"]["photos"])==3)
        moved=[photo for photo in state["catalog"]["photos"].values() if photo["file_name"]==move_source.name]
        assert len(moved)==1
        moved_target=Path(moved[0]["source"]["path"])
        assert moved_target!=move_source and not move_source.exists()
        assert hashlib.sha256(moved_target.read_bytes()).hexdigest()==move_digest
        assert not (private/"pending-import").exists()
        report["checks"].append({"name":"move-completes-catalog-handoff-before-removing-pending-journal","status":"passed"})
        app.launch(["--dark","--workspace","images"],size="760x680");app.expect("dark-imported-library","3 photos")
        review(sources);zero_selected("dark-duplicate-review","Already in library")
        app.shot("dark-narrow-original-import-review");app.key(53)
        report["status"]="passed"
    except Exception as error:
        report["status"]="failed";report["errors"].append(str(error))
        try:app.shot("failure")
        except Exception:pass
    finally:
        app.stop()
        if previous is None:os.environ.pop("POLYMATH_GPUI_IMAGES_DIR",None)
        else:os.environ["POLYMATH_GPUI_IMAGES_DIR"]=previous
        report["copy_sources_unchanged"]=all((sources/name).is_file() and hashlib.sha256((sources/name).read_bytes()).hexdigest()==digest for name,digest in originals.items())
        if moved_target is None and not move_source.exists():
            try:
                state=json.loads((private/"library.json").read_text())
                candidates=[photo for photo in state["catalog"]["photos"].values() if photo["file_name"]==move_source.name]
                if len(candidates)==1:moved_target=Path(candidates[0]["source"]["path"])
            except (FileNotFoundError,KeyError,json.JSONDecodeError):pass
        report["move_source_or_verified_copy_preserved"]=(move_source.exists() and hashlib.sha256(move_source.read_bytes()).hexdigest()==move_digest) or (moved_target is not None and moved_target.exists() and hashlib.sha256(moved_target.read_bytes()).hexdigest()==move_digest)
        if not report["copy_sources_unchanged"] or not report["move_source_or_verified_copy_preserved"]:report["status"]="failed"
        (output/"report.json").write_text(json.dumps(report,indent=2));print(output/"report.json",flush=True)

if __name__=="__main__":main()
