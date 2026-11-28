#!/usr/bin/env python3
"""Original Images export form; synthetic photos and an isolated GPUI catalog only."""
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
    output = checkout / "gpui-app/artifacts" / time.strftime("images-export-native-%Y%m%d-%H%M%S")
    output.mkdir()
    binary = Path(sys.argv[1]).resolve() if len(sys.argv)>1 else checkout / "gpui-app/artifacts/native-test-app/Polymath GPUI QA.app/Contents/MacOS/polymath-gpui"
    helper = output / "helper"
    (output / "helper.swift").write_text(native_helper_source())
    subprocess.run(["/usr/bin/swiftc", "-O", str(output / "helper.swift"), "-o", str(helper)],check=True,capture_output=True)
    fixture=output / "Synthetic export photo.png"
    Image.new("RGB",(640,480),(48,96,144)).save(fixture)
    digest=hashlib.sha256(fixture.read_bytes()).hexdigest()
    destination=output / "exported";destination.mkdir()
    private=output / "private-library"
    previous=os.environ.get("POLYMATH_GPUI_IMAGES_DIR")
    os.environ["POLYMATH_GPUI_IMAGES_DIR"]=str(private)
    report={"synthetic_only":True,"checks":[],"processes":[],"errors":[]}
    app=Native(binary,helper,output,report)

    def locate(label, scroll=True):
        for attempt in range(12 if scroll else 1):
            app.raise_window()
            shot,_=app.shot("export-find-"+label.replace(" ","-").replace("/","-"))
            boxes=json.loads(app.call("ocr-phrase",str(shot),label))
            if boxes:return sorted(boxes,key=lambda b:b["x"])[0]
            if scroll:
                b=app.window["bounds"]
                app.event("scroll",b["X"]+b["Width"]*.65,b["Y"]+b["Height"]*.55,0,-300)
                time.sleep(.15)
        raise AssertionError("Export control missing: "+label)

    def field(label,value):
        box=locate(label)
        b=app.window["bounds"]
        # Form label column is 124 logical px (155 at original 125% scale).
        x=b["X"]+box["x"]*b["Width"]+185
        y=b["Y"]+(1-box["y"]-box["height"]/2)*b["Height"]
        app.event("click",x,y);app.key(0,"cmd");app.text(str(value))

    def press(label):
        box=locate(label)
        b=app.window["bounds"]
        app.event("click",b["X"]+(box["x"]+box["width"]/2)*b["Width"],b["Y"]+(1-box["y"]-box["height"]/2)*b["Height"])

    def export(filename):
        # The fixed footer's Export is the lowest matching label.
        app.click_text("Export",exact=True,occurrence=-1)
        deadline=time.monotonic()+35
        while time.monotonic()<deadline:
            if (destination/filename).exists():break
            time.sleep(.2)
        assert (destination/filename).exists(), "Export did not create " + filename
        app.expect("export-complete","1 photo")

    try:
        app.launch(["--light","--workspace","images",str(fixture)])
        app.expect("photo-loaded","1 photo")
        app.click_window(app.window["bounds"]["Width"]*.4,app.window["bounds"]["Height"]*.4)
        app.key(14,"cmd+shift")
        app.expect("export-original-form","File type","Color space")
        press("PNG")
        press("Full size")
        field("Pixels","320")
        field("File naming","resized")
        field("Export to",destination)
        app.shot("export-destination-options")
        export("resized.png")
        assert Image.open(destination/"resized.png").size==(320,240)
        report["checks"].append({"name":"original-export-form-writes-selected-size-and-format","status":"passed"})
        app.key(14,"cmd+shift")
        app.expect("export-recalled-settings","File type")
        field("File naming","resized")
        export("resized-2.png")
        assert Image.open(destination/"resized-2.png").size==(320,240)
        report["checks"].append({"name":"unique-conflict-preserves-previous-export","status":"passed"})
        deadline=time.monotonic()+12
        while time.monotonic()<deadline:
            try:
                options=json.loads((private/"library.json").read_text()).get("last_export",{})
                if options.get("format")=="png" and options.get("resize",{}).get("value")==320 and options.get("dir")==str(destination):break
            except (FileNotFoundError,json.JSONDecodeError):pass
            time.sleep(.15)
        else:raise AssertionError("Export options were not saved in the private library")
        report["checks"].append({"name":"persisted-original-export-options","status":"passed"})
        app.launch(["--dark","--workspace","images",str(fixture)])
        app.expect("reopened-photo","1 photo")
        app.click_window(app.window["bounds"]["Width"]*.4,app.window["bounds"]["Height"]*.4)
        app.key(14,"cmd+shift")
        app.expect("dark-export-form","File type","Color space")
        app.key(53)
        report["status"]="passed"
    except Exception as error:
        report["status"]="failed";report["errors"].append(str(error))
        try:app.shot("failure")
        except Exception:pass
    finally:
        app.stop()
        if previous is None:os.environ.pop("POLYMATH_GPUI_IMAGES_DIR",None)
        else:os.environ["POLYMATH_GPUI_IMAGES_DIR"]=previous
        report["fixtures_unchanged"]=hashlib.sha256(fixture.read_bytes()).hexdigest()==digest
        if not report["fixtures_unchanged"]:report["status"]="failed"
        (output/"report.json").write_text(json.dumps(report,indent=2))
        print(output/"report.json",flush=True)

if __name__=="__main__":main()
