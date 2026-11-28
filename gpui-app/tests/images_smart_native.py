#!/usr/bin/env python3
"""Original Smart Album rules, atomic edits and undo; synthetic/private catalog only."""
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
    output = checkout / "gpui-app/artifacts" / time.strftime("images-smart-native-%Y%m%d-%H%M%S")
    output.mkdir()
    binary = Path(sys.argv[1]).resolve() if len(sys.argv)>1 else checkout / "gpui-app/artifacts/native-test-app/Polymath GPUI QA.app/Contents/MacOS/polymath-gpui"
    helper = output / "helper"
    (output / "helper.swift").write_text(native_helper_source())
    subprocess.run(["/usr/bin/swiftc", "-O", str(output / "helper.swift"), "-o", str(helper)], check=True, capture_output=True)
    source = output / "Synthetic smart.png"
    Image.new("RGB", (640,480), (48,96,144)).save(source)
    digest = hashlib.sha256(source.read_bytes()).hexdigest()
    private = output / "private-library"
    previous = os.environ.get("POLYMATH_GPUI_IMAGES_DIR")
    os.environ["POLYMATH_GPUI_IMAGES_DIR"] = str(private)
    report = {"synthetic_only": True, "checks": [], "processes": [], "errors": []}
    app = Native(binary, helper, output, report)

    def saved(label, predicate):
        deadline = time.monotonic()+25
        while time.monotonic()<deadline:
            try:
                state=json.loads((private / "library.json").read_text())
                if predicate(state):
                    report["checks"].append({"name":label,"status":"passed"})
                    return state
            except (FileNotFoundError, KeyError, json.JSONDecodeError):
                pass
            time.sleep(.15)
        raise AssertionError("Private catalog did not reach: "+label)

    def album(state):
        return next(iter(state["catalog"]["albums"].values()), None)

    def value(state):
        item=album(state)
        return item["smart"]["ruleSet"]["rules"][0]["value"] if item else None

    def number(old, new):
        _, rows = app.shot("smart-number-locate")
        exact = [row for row in rows if row["text"].strip() == str(old)]
        if exact:
            app.click_text(str(old), exact=True)
        else:
            # Vision omitted the isolated digit in the inspected 153508 capture.
            # Anchor inside the original 110-point value field after the operator.
            rating = next(row for row in rows if row["text"].startswith("Rating"))
            center = rating["y"] + rating["height"] / 2
            adjacent = sorted((row for row in rows if row["x"] > rating["x"] + rating["width"] and abs(row["y"] + row["height"] / 2 - center) < .02), key=lambda row: row["x"])
            assert adjacent, "Rating operator is not visible"
            operator = adjacent[0]
            bounds = app.window["bounds"]
            app.click_window((operator["x"] + operator["width"]) * bounds["Width"] + 45, (1-center) * bounds["Height"])
        app.key(0, "cmd")
        app.text(str(new))
        # Tab commits the typed field without submitting the dialog.
        app.key(48)

    try:
        app.launch(["--light", "--workspace", "images"])
        app.expect("smart-empty-library", "Import")
        app.click_text("Import", exact=True)
        time.sleep(.4); app.key(5,"cmd+shift"); time.sleep(.3)
        app.text(str(source)); app.key(36); time.sleep(.4); app.key(36)
        app.expect("smart-photo-import-review", "Import Photos", "1 of 1 selected")
        app.click_text("Import 1 Photo", exact=True)
        saved("smart-photo-is-in-library", lambda state: len(state["catalog"]["photos"])==1 and not next(iter(state["catalog"]["photos"].values())).get("local",False))
        app.expect("smart-photo-loaded", "1 photo")
        app.click_text("File", exact=True)
        app.click_text("New Smart Album...", exact=True)
        app.expect("original-smart-rule-dialog", "New Smart Album", "Match", "Rating", "Add Group")
        app.key(0,"cmd"); app.text("Dynamic picks")
        number(3, 0)
        app.expect("smart-match-count-updates", "1 photo match")
        app.shot("original-smart-rules")
        app.click_text("Save", exact=True)
        saved("native-smart-create-persists-rules", lambda state: album(state) and album(state)["name"]=="Dynamic picks" and value(state)==0)
        app.key(6,"cmd")
        saved("smart-create-is-one-undo-step", lambda state: len(state["catalog"]["albums"])==0 and len(state["catalog"]["photos"])==1)
        app.key(6,"cmd+shift")
        saved("smart-create-redo", lambda state: value(state)==0)
        app.click_text("Window",exact=True); app.click_text("My Photos sidebar",exact=True)
        app.expect("smart-album-sidebar", "Dynamic picks")
        shot,_=app.shot("smart-album-context")
        boxes=[box for box in json.loads(app.call("ocr-phrase",str(shot),"Dynamic picks")) if box["x"]<.35]
        assert boxes, "Smart album row is not visible"
        box=boxes[0]; bounds=app.window["bounds"]
        app.event("rightclick", bounds["X"]+(box["x"]+box["width"]/2)*bounds["Width"], bounds["Y"]+(1-box["y"]-box["height"]/2)*bounds["Height"])
        app.click_text("Edit Smart Album", exact=False)
        app.expect("existing-smart-editor", "Edit Smart Album", "Rating")
        app.key(0,"cmd"); app.text("Only rated photos")
        number(0,5)
        app.click_text("Save",exact=True)
        saved("smart-name-and-rules-save-together",lambda state: album(state) and album(state)["name"]=="Only rated photos" and value(state)==5)
        app.key(6,"cmd")
        saved("smart-edit-undo-restores-name-and-rules",lambda state: album(state) and album(state)["name"]=="Dynamic picks" and value(state)==0)
        app.launch(["--dark","--workspace","images"],size="760x680")
        app.expect("dark-smart-library-loaded", "1 photo")
        app.click_text("Window",exact=True); app.click_text("My Photos sidebar",exact=True)
        app.expect("dark-smart-album-visible", "Dynamic picks")
        saved("smart-rules-retained-on-dark-restart",lambda state: value(state)==0)
        app.shot("dark-smart-library")
        report["status"]="passed"
    except Exception as error:
        report["status"]="failed";report["errors"].append(str(error))
        try:app.shot("failure")
        except Exception:pass
    finally:
        app.stop()
        if previous is None:os.environ.pop("POLYMATH_GPUI_IMAGES_DIR",None)
        else:os.environ["POLYMATH_GPUI_IMAGES_DIR"]=previous
        report["source_unchanged"]=hashlib.sha256(source.read_bytes()).hexdigest()==digest
        if not report["source_unchanged"]:report["status"]="failed"
        (output/"report.json").write_text(json.dumps(report,indent=2))
        print(output/"report.json",flush=True)


if __name__=="__main__":main()
