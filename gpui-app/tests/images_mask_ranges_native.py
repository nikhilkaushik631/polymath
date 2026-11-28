#!/usr/bin/env python3
"""Original luminance/color range controls with real catalog assertions; synthetic only."""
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
    output=checkout/"gpui-app/artifacts"/time.strftime("images-mask-ranges-native-%Y%m%d-%H%M%S");output.mkdir()
    binary=Path(sys.argv[1]).resolve() if len(sys.argv)>1 else checkout/"gpui-app/artifacts/native-test-app/Polymath GPUI QA.app/Contents/MacOS/polymath-gpui"
    helper=output/"helper";(output/"helper.swift").write_text(native_helper_source())
    subprocess.run(["/usr/bin/swiftc","-O",str(output/"helper.swift"),"-o",str(helper)],check=True,capture_output=True)
    fixture=output/"Synthetic range.png";Image.new("RGB",(640,480),(48,96,144)).save(fixture)
    digest=hashlib.sha256(fixture.read_bytes()).hexdigest()
    private=output/"private-library";previous=os.environ.get("POLYMATH_GPUI_IMAGES_DIR");os.environ["POLYMATH_GPUI_IMAGES_DIR"]=str(private)
    report={"synthetic_only":True,"checks":[],"processes":[],"errors":[]};app=Native(binary,helper,output,report)
    def masks(label,predicate):
        deadline=time.monotonic()+25
        while time.monotonic()<deadline:
            try:
                state=json.loads((private/"library.json").read_text());values=next(iter(state["catalog"]["photos"].values()))["develop"]["masks"]
                if predicate(values):report["checks"].append({"name":label,"status":"passed"});return values
            except (FileNotFoundError,StopIteration,KeyError,json.JSONDecodeError):pass
            time.sleep(.15)
        raise AssertionError("Private masks did not reach: "+label)
    def locate(label,direction=-1):
        for _ in range(14):
            app.raise_window();shot,_=app.shot("range-find-"+label.replace(" ","-"))
            boxes=[box for box in json.loads(app.call("ocr-phrase",str(shot),label)) if box["x"]>.65]
            if boxes:return sorted(boxes,key=lambda box:-box["y"])[0]
            bounds=app.window["bounds"]
            app.event("scroll",bounds["X"]+bounds["Width"]-180,bounds["Y"]+bounds["Height"]*.58,0,direction*220)
            time.sleep(.15)
        raise AssertionError("Missing range control: "+label)
    def click_box(box):
        bounds=app.window["bounds"]
        app.click_window((box["x"]+box["width"]/2)*bounds["Width"],(1-box["y"]-box["height"]/2)*bounds["Height"])
    def number(label,old,new):
        row=locate(label);shot,_=app.shot("range-number-"+label)
        values=[box for box in json.loads(app.call("ocr-phrase",str(shot),str(old))) if box["x"]>.85 and abs(box["y"]-row["y"])<.025]
        assert values,"No numeric value for "+label
        click_box(min(values,key=lambda box:abs(box["y"]-row["y"])));app.key(0,"cmd");app.text(str(new));app.key(36)
    try:
        app.launch(["--light","--workspace","images",str(fixture)]);app.expect("range-photo-loaded","1 photo")
        app.click_window(app.window["bounds"]["Width"]*.4,app.window["bounds"]["Height"]*.4);app.key(46)
        click_box(locate("Luminanc"))  # Current tile wraps its final letter; target visible substring.
        masks("luminance-mask-created",lambda values:len(values)==1 and values[0]["components"][0]["shape"]["kind"]=="luminanceRange")
        number("Smoothness",20,40)
        masks("luminance-smoothness-updates-both-feathers",lambda values:all(abs(values[0]["components"][0]["shape"][key]-.2)<.001 for key in ["lo_feather","hi_feather"]))
        app.key(6,"cmd")
        masks("luminance-numeric-change-is-one-undo-step",lambda values:all(abs(values[0]["components"][0]["shape"][key]-.1)<.001 for key in ["lo_feather","hi_feather"]))
        app.shot("original-luminance-range-controls")
        locate("Create New Mask",1)
        click_box(locate("Color",1))
        masks("color-range-created",lambda values:len(values)==2 and values[1]["components"][0]["shape"]["kind"]=="colorRange")
        app.click_window(app.window["bounds"]["Width"]*.4,app.window["bounds"]["Height"]*.4)
        masks("native-color-picker-samples-the-photo",lambda values:len(values[1]["components"][0]["shape"]["samples"])==1)
        number("Refine",50,25)
        masks("color-refine-exact-entry",lambda values:values[1]["components"][0]["shape"]["refine"]==25)
        app.key(6,"cmd")
        masks("color-refine-undo-retains-sample",lambda values:values[1]["components"][0]["shape"]["refine"]==50 and len(values[1]["components"][0]["shape"]["samples"])==1)
        app.shot("original-color-range-controls")
        app.launch(["--dark","--workspace","images",str(fixture)]);app.expect("dark-range-reopen","1 photo")
        masks("range-masks-survive-restart",lambda values:len(values)==2 and len(values[1]["components"][0]["shape"]["samples"])==1)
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
        (output/"report.json").write_text(json.dumps(report,indent=2));print(output/"report.json",flush=True)
if __name__=="__main__":main()
