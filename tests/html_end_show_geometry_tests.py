#!/usr/bin/env python3
"""Synthetic geometry regression checks; no app, AX, input or capture access."""
import copy
import unittest
from html_end_show_geometry import end_show_geometry


def rectangle(x, y, w, h):
    return {"min": {"x": x, "y": y}, "max": {"x": x+w, "y": y+h}}


def fixture(fullscreen=False, native=2.0, zoom=1.25):
    outer = (0, 0, 1680, 1050) if fullscreen else (80, 80, 1100, 760)
    x, y, w, h = outer
    title = 0 if fullscreen else 32
    state = {"path": "/owned/fixture.html", "preview": True, "presenting": True,
             "fullscreen": fullscreen, "error": None, "slide": 1,
             "geometry": {"ui_pass": 100, "minimized": False, "occluded": True,
                "pixels_per_point": native*zoom, "native_pixels_per_point": native,
                "inner_rect": rectangle(x/zoom, (y+title)/zoom, w/zoom, (h-title)/zoom),
                "outer_rect": rectangle(x/zoom, y/zoom, w/zoom, h/zoom),
                "end_show_rect": rectangle(307.25, 3, 85.34375, 31.59375)}}
    after = copy.deepcopy(state);after["geometry"]["ui_pass"] += 2
    window = {"title": "Polymath — Reader", "id": 123, "onScreen": True,
              "bounds": dict(zip(("X", "Y", "Width", "Height"), outer)),
              "width": w*2, "height": h*2+60}  # capture padding is irrelevant
    return state, after, window


class GeometryTests(unittest.TestCase):
    def test_windowed_origin_and_titlebar(self):
        result = end_show_geometry(*fixture(), 1)
        self.assertAlmostEqual(result["point"]["x"], 80+349.921875*1.25)
        self.assertAlmostEqual(result["point"]["y"], 112+18.796875*1.25)

    def test_fullscreen_padding_does_not_shift_button(self):
        result = end_show_geometry(*fixture(True), 1)
        self.assertAlmostEqual(result["point"]["y"], 18.796875*1.25)

    def test_densities_and_zoom_convert_once(self):
        for density,zoom in ((1,1),(2,1.25),(3,1.5)):
            with self.subTest(density=density,zoom=zoom):
                result=end_show_geometry(*fixture(native=density,zoom=zoom),1)
                self.assertAlmostEqual(result["point"]["x"],80+349.921875*zoom)

    def test_capture_bounds_mismatch_rejected(self):
        a,b,w=fixture();w["bounds"]["Width"]+=30
        with self.assertRaisesRegex(ValueError,"disagrees"):end_show_geometry(a,b,w,1)

    def test_changed_button_or_window_rejected(self):
        for key in ("end_show_rect","inner_rect","outer_rect"):
            a,b,w=fixture();b["geometry"][key]["min"]["x"]+=1
            with self.assertRaisesRegex(ValueError,"changed"):end_show_geometry(a,b,w,1)

    def test_unchanged_or_backward_pass_rejected(self):
        for ui_pass in (100,99):
            a,b,w=fixture();b["geometry"]["ui_pass"]=ui_pass
            with self.assertRaisesRegex(ValueError,"fresh"):end_show_geometry(a,b,w,1)

    def test_slow_capture_is_stale(self):
        with self.assertRaisesRegex(ValueError,"stale"):end_show_geometry(*fixture(),8.01)

    def test_nonpresenting_or_changed_document_rejected(self):
        a,b,w=fixture();b["presenting"]=False
        with self.assertRaises(ValueError):end_show_geometry(a,b,w,1)
        a,b,w=fixture();b["path"]="/other.html"
        with self.assertRaisesRegex(ValueError,"changed"):end_show_geometry(a,b,w,1)

    def test_nonfinite_density_missing_and_outside_rect_rejected(self):
        for key,value in (("pixels_per_point",float('nan')),("native_pixels_per_point",0),
                          ("end_show_rect",None),("end_show_rect",rectangle(0,-4,80,30))):
            a,b,w=fixture();a["geometry"][key]=value;b["geometry"][key]=value
            with self.assertRaises(ValueError):end_show_geometry(a,b,w,1)

    def test_wrong_or_hidden_window_rejected(self):
        for key,value in (("title","Other app"),("onScreen",False),("id",0)):
            a,b,w=fixture();w[key]=value
            with self.assertRaisesRegex(ValueError,"owned Reader"):end_show_geometry(a,b,w,1)


if __name__ == "__main__":unittest.main()
