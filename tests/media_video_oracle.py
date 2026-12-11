#!/usr/bin/env python3
"""Independent synthetic video geometry, timing, soundtrack and frame checks.

Expected pixels come from original Python coordinate arithmetic, never from the
Rust implementation or a reference product. FFmpeg only creates/decodes media;
the oracle uses inverse geometry, stream metadata, PCM frequency and ZIP/PNG
contents. Invoke only from the parent-controlled serial verification runner.
"""
from __future__ import annotations

import argparse
import importlib.util
import json
import math
import os
from pathlib import Path
import shutil
import struct
import subprocess
import sys
import time
import traceback
import zipfile

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[1]
RESERVE, CAP = 3 * 1024**3, 96 * 1024**2
spec = importlib.util.spec_from_file_location("video_qa_helpers", ROOT / "tests/media_tools_smoke.py")
helpers = importlib.util.module_from_spec(spec)
spec.loader.exec_module(helpers)


def rgb(x, y, frame, width=192, height=128):
    """Asymmetric gradient, timed blue plateaus and a moving top-edge marker."""
    if y < max(2, height // 16) and abs(x - (frame * 2 % width)) < 3:
        return (240, 235, 230)
    return (30 + int(180 * x / width), 30 + int(180 * y / height), 40 + 50 * min(3, frame // 15))


def fixtures(directory):
    directory.mkdir()
    tone = directory / "tone.wav"
    helpers.make_wav(tone, 2, 48000, [lambda t: 8192 * math.sin(2 * math.pi * 440 * t)])
    paths = {}
    for name, width, height in (("base", 192, 128), ("tiny", 32, 24), ("wide",2048,64)):
        fps = 1 if name=="wide" else 30
        raw = directory / (name + ".rgb")
        with raw.open("xb") as stream:
            for frame in range(fps*2):
                stream.write(bytes(channel for y in range(height) for x in range(width) for channel in rgb(x, y, frame*30//fps, width, height)))
        path = directory / (name + ".mp4")
        helpers.ffmpeg("-f", "rawvideo", "-pixel_format", "rgb24", "-video_size", f"{width}x{height}", "-framerate", str(fps), "-i", raw, "-i", tone,
                       "-c:v", "libx264", "-preset", "ultrafast", "-crf", "0", "-pix_fmt", "yuv444p", "-c:a", "aac", "-b:a", "128k", "-t", "2", path)
        raw.unlink()
        paths[name] = path
    paths["rotated"] = directory / "rotated.mp4"
    helpers.ffmpeg("-display_rotation", "90", "-i", paths["base"], "-map", "0", "-c", "copy", paths["rotated"])
    paths["sar"] = directory / "sar.mp4"
    helpers.ffmpeg("-i", paths["base"], "-vf", "setsar=2", "-c:v", "libx264", "-preset", "ultrafast", "-crf", "0", "-pix_fmt", "yuv444p", "-c:a", "copy", paths["sar"])
    paths["silent"] = directory / "silent.mp4"
    helpers.ffmpeg("-i", paths["base"], "-map", "0:v:0", "-c", "copy", "-an", paths["silent"])
    rotated_stream = next(s for s in helpers.ffprobe(paths["rotated"])["streams"] if s["codec_type"]=="video")
    assert any(abs(s.get("rotation",0)-90)<.001 for s in rotated_stream.get("side_data_list",[])), "Synthetic display matrix was not encoded"
    sar_stream = next(s for s in helpers.ffprobe(paths["sar"])["streams"] if s["codec_type"]=="video")
    assert sar_stream["sample_aspect_ratio"]=="2:1", "Synthetic anamorphic source was not encoded"
    for name,audio_start in (("offset-late",5.5),("offset-early",4.5)):
        paths[name] = directory/(name+".mov")
        helpers.ffmpeg("-copyts","-itsoffset","5","-i",paths["base"],"-itsoffset",str(audio_start),"-i",tone,"-map","0:v:0","-map","1:a:0","-c:v","copy","-c:a","pcm_s16le","-avoid_negative_ts","disabled",paths[name])
        streams = helpers.ffprobe(paths[name])["streams"]
        assert [float(s["start_time"]) for s in streams]==[5,audio_start]
        assert float(streams[0]["duration"])==2
    paths["offset-webm"] = directory/"offset-webm.webm"
    helpers.ffmpeg("-copyts","-itsoffset","5","-i",paths["base"],"-map","0:v:0","-c:v","libvpx-vp9","-lossless","1","-deadline","realtime","-cpu-used","8","-an",paths["offset-webm"])
    webm = helpers.ffprobe(paths["offset-webm"])
    assert float(webm["streams"][0]["start_time"])==5 and "duration" not in webm["streams"][0]
    assert float(webm["format"]["duration"])==7
    paths["tone3"] = directory/"tone3.wav"
    helpers.make_wav(paths["tone3"],3,48000,[lambda t:8192*math.sin(2*math.pi*440*t)])
    paths["longer-audio"] = directory/"longer-audio.webm"
    helpers.ffmpeg("-i",paths["base"],"-i",paths["tone3"],"-map","0:v:0","-map","1:a:0","-c:v","libvpx-vp9","-lossless","1","-deadline","realtime","-cpu-used","8","-c:a","libopus","-avoid_negative_ts","disabled",paths["longer-audio"])
    longer = helpers.ffprobe(paths["longer-audio"])
    longer_video = next(s for s in longer["streams"] if s["codec_type"]=="video")
    assert float(longer_video["start_time"])==0 and "duration" not in longer_video
    assert float(longer["format"]["duration"])>2.95
    for name,count in (("vfr",3),("long",120)):
        raw = directory/(name+".rgb")
        with raw.open("xb") as stream:
            for i in range(count):
                blue = (40,90,190)[i] if name=="vfr" else 190 if i>=100 else 40
                stream.write(bytes([30,60,blue])*32*24)
        paths[name] = directory/(name+".mp4")
        filters = ["-vf","settb=1/1000,setpts='if(eq(N,0),0,if(eq(N,1),200,800))'","-fps_mode","vfr","-enc_time_base","1/1000"] if name=="vfr" else []
        helpers.ffmpeg("-f","rawvideo","-pixel_format","rgb24","-video_size","32x24","-framerate","1","-i",raw,*filters,"-c:v","libx264","-preset","ultrafast","-crf","0",paths[name])
        raw.unlink()
    vfr = helpers.ffprobe(paths["vfr"])
    assert float(vfr["streams"][0]["duration"])==1.8
    frame_info = json.loads(helpers.run([helpers.executable("ffprobe"),"-v","error","-show_entries","frame=pts_time,duration_time","-of","json",paths["vfr"]]))["frames"]
    assert [float(f["pts_time"]) for f in frame_info]==[0,.2,.8]
    assert [float(f["duration_time"]) for f in frame_info]==[.2,.6,1]
    assert float(helpers.ffprobe(paths["long"])["streams"][0]["duration"])==120
    paths["tone"] = tone
    return paths


def jobs(sources, output):
    plan = []
    def video(name, source="base", action=None, error=False, **options):
        fmt = options.setdefault("format", "mp4")
        job = dict(id=name, tool="video-transform", sources=[str(sources[source])], output=str(output / (name + (".png" if action == "transformed-thumbnail" else "." + fmt))), video_options=options)
        if action:
            job.update(action=action, seconds=.75)
        if error:
            job["error"] = True
        plan.append(job)
        return job
    video("identity")
    video("trim", start=.5, end=1.5)
    for crop in ("1:1", "9:16", "4:5", "16:9", "4:3"):
        for pos in (0, 100):
            video("crop-" + crop.replace(":", "x") + "-" + str(pos), crop=crop, position_x_percent=pos, position_y_percent=pos)
    for rotation in (90, 180, 270):
        video("rotate-" + str(rotation), rotation_degrees=rotation)
    video("flip-h", flip_horizontal=True)
    video("flip-v", flip_vertical=True)
    video("combined", crop="9:16", position_x_percent=100, rotation_degrees=90, flip_horizontal=True, flip_vertical=True, scale_percent=50)
    for source in ("rotated", "sar"):
        video("display-" + source, source)
    for scale in (20, 55):
        video("scale-" + str(scale), scale_percent=scale)
    for fps in (24, 60):
        video("fps-" + str(fps), fps=fps)
    for speed in (.25, 4):
        video("speed-" + str(speed), speed=speed)
    video("webm", format="webm")
    video("medium", quality="medium")
    video("small", quality="small")
    video("mute", remove_audio=True)
    video("no-audio", "silent")
    for source in ("offset-late","offset-early","offset-webm"):
        video(source,source)
    video("offset-late-trim","offset-late",start=.25,end=1.25)
    video("offset-early-trim","offset-early",start=1,end=2)
    video("offset-late-speed","offset-late",speed=2)
    video("longer-audio","longer-audio")
    video("longer-audio-summary","longer-audio",action="video-summary")
    video("longer-audio-probe","longer-audio",action="probe")
    video("invalid-longer-audio-end","longer-audio",end=2.5,error=True)
    video("transformed-preview", action="transformed-thumbnail", crop="1:1", rotation_degrees=90, scale_percent=50)
    video("offset-transformed-preview", "offset-late", action="transformed-thumbnail", crop="1:1", rotation_degrees=90, scale_percent=50)
    video("summary", action="video-summary", crop="9:16", rotation_degrees=90, scale_percent=50, speed=2)
    def frame(name, source="base", action=None, **options):
        mode, fmt = options.get("mode", "current"), options.get("format", "png")
        extension = "zip" if mode == "many" and action is None else "png" if action else "jpg" if fmt == "jpeg" else "png"
        job = dict(id=name, tool="video-frames", sources=[str(sources[source])], output=str(output / (name + "." + extension)), frame_options=options)
        if action:
            job["action"] = action
        plan.append(job)
        return job
    frame("current", seconds=.76, format="png")
    frame("current-jpeg", seconds=1.26, format="jpeg")
    frame("current-rotated", "rotated", seconds=.76, format="png")
    frame("offset-current", "offset-late", seconds=.76, format="png")
    frame("offset-original-preview", "offset-late", action="thumbnail", seconds=.76)["seconds"] = .76
    frame("many", mode="many", count=4, format="png")
    frame("offset-many", "offset-late", mode="many", count=4, format="png")
    frame("many-jpeg", mode="many", count=2, format="jpeg")
    frame("many-wide", "wide", mode="many", count=2, format="png")
    frame("many-eof", "tiny", mode="many", count=61, format="png")
    frame("vfr-last","vfr",seconds=1.7,format="png")
    frame("vfr-many","vfr",mode="many",count=5,format="png")
    frame("long-last","long",seconds=119.5,format="png")
    frame("longer-audio-current","longer-audio",seconds=1.8,format="png")
    frame("longer-audio-many","longer-audio",mode="many",count=4,format="png")
    frame("invalid-longer-audio-time","longer-audio",seconds=2.5,format="png")["error"] = True
    frame("sheet", mode="sheet", count=5, columns=3, format="png")
    frame("offset-sheet", "offset-late", mode="sheet", count=5, columns=3, format="png")
    frame("sheet-column", mode="sheet", count=2, columns=1, format="jpeg")
    frame("sheet-300", "tiny", mode="sheet", count=300, columns=10, format="png")
    frame("frames-preview", action="frames-thumbnail", mode="sheet", count=300, columns=10, format="png")
    for name, options in (("crop-position", {"position_x_percent":101}), ("rotation", {"rotation_degrees":45}), ("scale-low", {"scale_percent":19}), ("scale-step", {"scale_percent":21}), ("speed-low", {"speed":.24}), ("speed-step", {"speed":1.1}), ("fps", {"fps":25}), ("end", {"end":3}), ("range", {"start":1.5,"end":1}), ("negative-start", {"start":-.1})):
        video("invalid-" + name, error=True, **options)
    video("audio-as-video", "tone", error=True)
    for name, options in (("count-low", {"mode":"many","count":1}), ("count-high", {"mode":"many","count":301}), ("columns", {"mode":"sheet","count":2,"columns":11}), ("time", {"seconds":2}), ("negative-time", {"seconds":-.1})):
        frame("invalid-" + name, **options)["error"] = True
    video("collision", error=True)
    video("cancelled", error=True)["cancel"] = True
    video("source-alias", error=True)["output"] = str(sources["base"])
    frame("frame-collision", seconds=.5)["error"] = True
    frame("frames-cancelled", mode="many", count=300)["cancel"] = True
    plan[-1]["error"] = True
    assert len(plan) <= 128
    return plan


def geometry(options, source):
    width, height = ((128,192) if source == "rotated" else (384,128) if source == "sar" else (32,24) if source == "tiny" else (192,128))
    crop = options.get("crop", "original")
    cw, ch = width, height
    if crop != "original":
        a, b = map(int, crop.split(":"))
        if width * b > height * a:
            cw = height * a // b
        else:
            ch = width * b // a
    cw, ch = cw // 2 * 2, ch // 2 * 2
    left = (width - cw) * options.get("position_x_percent",50) // 100
    top = (height - ch) * options.get("position_y_percent",50) // 100
    rotated = options.get("rotation_degrees",0) in (90,270)
    rw, rh = (ch,cw) if rotated else (cw,ch)
    scale = options.get("scale_percent",100)
    return (rw * scale // 200 * 2, rh * scale // 200 * 2), (cw,ch,left,top,rw,rh)


def original_point(x, y, output_size, crop_geometry, options, source):
    cw,ch,left,top,rw,rh = crop_geometry
    x,y = (x+.5)*rw/output_size[0]-.5, (y+.5)*rh/output_size[1]-.5
    if options.get("flip_horizontal"):
        x = rw-1-x
    if options.get("flip_vertical"):
        y = rh-1-y
    rotation = options.get("rotation_degrees",0)
    if rotation == 90:
        x,y = y,ch-1-x
    elif rotation == 180:
        x,y = cw-1-x,ch-1-y
    elif rotation == 270:
        x,y = cw-1-y,x
    x,y = x+left,y+top
    if source == "rotated":  # positive display matrix angle is counterclockwise
        x,y = 191-y,x
    elif source == "sar":
        x = (x+.5)/2-.5
    return x,y


def decoded_image(path, seconds=None):
    info = helpers.ffprobe(path)
    stream = next(row for row in info["streams"] if row["codec_type"] == "video")
    args = ["-i",path]
    if seconds is not None:
        args += ["-ss",str(seconds)]
    data = helpers.ffmpeg(*args,"-frames:v","1","-f","rawvideo","-pix_fmt","rgb24","pipe:1")
    width,height = stream["width"],stream["height"]
    assert len(data) == width*height*3, (path,len(data),width,height)
    return width,height,data


def pixel(data,width,x,y):
    index = (y*width+x)*3
    return tuple(data[index:index+3])


def check_geometry(path, options, source="base", source_seconds=.75, video=True):
    expected, transform = geometry(options,source)
    seconds = (source_seconds-options.get("start",0))/options.get("speed",1) if video else None
    width,height,data = decoded_image(path,seconds)
    assert (width,height) == expected, (path,(width,height),expected)
    checked = 0
    for fx,fy in ((.18,.22),(.5,.22),(.82,.22),(.18,.53),(.5,.53),(.82,.53),(.18,.81),(.5,.81),(.82,.81)):
        x,y = min(width-1,int(width*fx)),min(height-1,int(height*fy))
        sx,sy = original_point(x,y,expected,transform,options,source)
        if sy < 10:
            continue
        expected_rgb = rgb(sx,sy,math.ceil(source_seconds*30-1e-8))
        observed = pixel(data,width,x,y)
        assert max(abs(a-b) for a,b in zip(observed,expected_rgb)) <= 19, (path,x,y,sx,sy,observed,expected_rgb)
        checked += 1
    assert checked >= 6


def verify(sources, output, plan, outcomes, checks):
    result = {row["id"]:row for row in outcomes}
    for job in plan:
        if job.get("error") or job.get("action") in ("video-summary","probe"):
            continue
        path = Path(job["output"])
        source = next(name for name,p in sources.items() if str(p) == job["sources"][0])
        if job["tool"] != "video-transform":
            continue
        options = job["video_options"]
        preview = job.get("action") == "transformed-thumbnail"
        sample_time = min(options.get("end",2)-.1,max(.75,options.get("start",0)+.25))
        check_geometry(path, options, source, source_seconds=sample_time,video=not preview)
        if preview:
            continue
        probe = helpers.ffprobe(path)
        video = next(s for s in probe["streams"] if s["codec_type"] == "video")
        audio = [s for s in probe["streams"] if s["codec_type"] == "audio"]
        webm = options["format"] == "webm"
        assert video["codec_name"] == ("vp9" if webm else "h264"), (job["id"],video)
        assert video.get("sample_aspect_ratio","1:1") in ("1:1","N/A")
        expected_duration = (options.get("end",2)-options.get("start",0))/options.get("speed",1)
        assert abs(float(probe["format"]["duration"])-expected_duration) <= .12, (job["id"],probe["format"]["duration"],expected_duration)
        numerator,denominator = map(int,video["avg_frame_rate"].split("/"))
        assert abs(numerator/denominator-options.get("fps",30)) < .01
        muted = options.get("remove_audio",False) or source in ("silent","offset-webm")
        assert bool(audio) != muted, (job["id"],audio)
        if audio:
            assert audio[0]["codec_name"] == ("opus" if webm else "aac")
            if job["id"] in ("identity","trim","speed-0.25","speed-4","webm","longer-audio"):
                pcm = helpers.pcm(path,channels=1)
                assert abs(len(pcm)/48000-expected_duration) <= .12
                middle = pcm[len(pcm)//4:len(pcm)*3//4]
                crossings = [i-a/(b-a) for i,(a,b) in enumerate(zip(middle,middle[1:])) if a<=0<b]
                frequency = 48000*(len(crossings)-1)/(crossings[-1]-crossings[0])
                assert abs(frequency-440) < 6, (job["id"],frequency)
                assert 5000 < helpers.tone_amplitude(middle,440) < 10000
    for name,silent_windows,tone_windows,duration in (
        ("offset-late",[(.08,.4)],[(.65,1.8)],2),
        ("offset-early",[(1.65,1.9)],[(.1,1.3)],2),
        ("offset-late-trim",[(.04,.18)],[(.4,.9)],1),
        ("offset-early-trim",[(.65,.9)],[(.08,.4)],1),
        ("offset-late-speed",[(.04,.18)],[(.4,.9)],1),
    ):
        values = helpers.pcm(output/(name+".mp4"),channels=1)
        assert abs(len(values)/48000-duration)<.12
        for start,end in silent_windows:
            assert helpers.rms(values[round(start*48000):round(end*48000)])<40,(name,start,end)
        for start,end in tone_windows:
            assert 5000<helpers.tone_amplitude(values[round(start*48000):round(end*48000)],440)<10000,(name,start,end)
    checks.append("Actual nonzero video/audio origins: delayed/early sound, source-relative trim and speed preserve silence placement; WebM missing stream duration excludes5-second container origin")
    checks.append("Independent inverse coordinates: all crop ratios/extremes, rotations/flips, combined order, SAR/display rotation, scale and preview; codecs/FPS/trim/speed and retained440Hz soundtrack")
    for name,seconds,source in (("current",.76,"base"),("current-jpeg",1.26,"base"),("current-rotated",.76,"rotated"),("longer-audio-current",1.8,"longer-audio"),("offset-current",.76,"offset-late"),("offset-original-preview",.76,"offset-late")):
        job = next(j for j in plan if j["id"]==name)
        check_geometry(Path(job["output"]),{},source,seconds,video=False)
    for name,count,extension,source_name,dimensions in (("many",4,"png","base",(192,128)),("many-jpeg",2,"jpg","base",(192,128)),("many-wide",2,"png","wide",(2048,64)),("many-eof",61,"png","tiny",(32,24)),("vfr-many",5,"png","vfr",(32,24)),("longer-audio-many",4,"png","longer-audio",(192,128)),("offset-many",4,"png","offset-late",(192,128))):
        with zipfile.ZipFile(output/(name+".zip")) as archive:
            expected_names = [f"frames/frame-{i+1:04d}.{extension}" for i in range(count)]
            assert sorted(archive.namelist()) == sorted(["manifest.json",*expected_names])
            assert archive.testzip() is None
            manifest = json.loads(archive.read("manifest.json"))
            assert manifest["version"] == 1 and len(manifest["frames"]) == count
            assert manifest["source"]["filename"] == sources[source_name].name
            assert "path" not in manifest["source"], "Archive must not disclose the source's absolute path"
            assert manifest["source"]["size_bytes"] == sources[source_name].stat().st_size
            duration = 1.8 if source_name=="vfr" else 2
            assert abs(manifest["source"]["duration"]-duration) < .001
            for i,item in enumerate(manifest["frames"]):
                assert item["index"]==i+1 and item["filename"]==expected_names[i]
                assert (item["width"],item["height"])==dimensions
                requested = duration*i/count
                assert abs(item["timestamp_seconds"]-requested)<1e-8
                last_pts = .8 if source_name=="vfr" else 1 if source_name=="wide" else 59/30
                assert abs(item["effective_seek_seconds"]-min(requested,last_pts))<1e-5
                extracted = output/("decode-"+name+"."+extension)
                extracted.write_bytes(archive.read(expected_names[i]))
                if source_name=="vfr":
                    width,height,data = decoded_image(extracted)
                    assert (width,height)==dimensions
                    blue = 40 if i==0 else 190
                    assert max(abs(a-b) for a,b in zip(pixel(data,width,16,12),(30,60,blue)))<=5
                elif source_name in ("wide","tiny"):
                    width,height,data = decoded_image(extracted)
                    assert (width,height)==dimensions
                    for x in (width//8,width//2,width*7//8):
                        expected_rgb = rgb(x,height//2,min(59,math.ceil(60*i/count-1e-8)),width,height)
                        assert max(abs(a-b) for a,b in zip(pixel(data,width,x,height//2),expected_rgb))<=19
                else:
                    check_geometry(extracted,{},source_seconds=2*i/count,video=False)
                extracted.unlink()
    for name in ("vfr-last","long-last"):
        width,height,data = decoded_image(output/(name+".png"))
        assert (width,height)==(32,24)
        assert max(abs(a-b) for a,b in zip(pixel(data,width,16,12),(30,60,190)))<=5
        assert result[name]["elapsed_ms"]<15000,(name,result[name]["elapsed_ms"])
    for name,count,columns,tw,th,extension in (("sheet",5,3,192,128,"png"),("sheet-column",2,1,192,128,"jpg"),("sheet-300",300,10,32,24,"png"),("offset-sheet",5,3,192,128,"png")):
        width,height,data = decoded_image(output/(name+"."+extension))
        rows = math.ceil(count/columns)
        assert (width,height)==(columns*tw+(columns+1)*8,rows*th+(rows+1)*8)
        assert max(width,height)<=4096 and width*height<=16_000_000
        assert max(abs(c-24) for c in pixel(data,width,1,1))<=3
        for i in range(count):
            x,y = 8+(i%columns)*(tw+8)+tw//2,8+(i//columns)*(th+8)+th//2
            expected_blue = rgb(tw//2,th//2,min(59,math.ceil(60*i/count-1e-8)),tw,th)[2]
            assert abs(pixel(data,width,x,y)[2]-expected_blue)<=18,(name,i,pixel(data,width,x,y),expected_blue)
        if count%columns:
            x,y = 8+(count%columns)*(tw+8)+tw//2,8+(rows-1)*(th+8)+th//2
            assert pixel(data,width,x,y)==(24,24,24)
    w,h,_ = decoded_image(output/"frames-preview.png")
    assert max(w,h)<=640 and w>0 and h>0
    summary = result["summary"]["result"]
    assert (summary["width"],summary["height"]) == (64,36), summary
    assert (summary["start"],summary["end"],summary["source_duration"],summary["output_duration"],summary["has_audio"]) == (0,2,2,1,True), summary
    longer_summary = result["longer-audio-summary"]["result"]
    assert (longer_summary["width"],longer_summary["height"],longer_summary["start"],longer_summary["has_audio"]) == (192,128,0,True), longer_summary
    assert all(abs(longer_summary[key]-2)<.001 for key in ("source_duration","end","output_duration")), longer_summary
    probed_video = next(s for s in result["longer-audio-probe"]["result"]["streams"] if s["kind"]=="video")
    assert abs(probed_video["duration"]-2)<.001,probed_video
    checks.append("Zero-origin WebM video duration absent: two-second video wins over three-second audio/container for summary/export/PCM/Current/Many; times beyond video end rejected")
    checks.append("Current PNG/JPEG source timestamps; complete ZIP manifests and every decoded entry; row-major sheet pixels, partial row,1column,300count boundary, bounded preview")
    checks.append("Nonzero-origin source frame selection: Current PNG, original and transformed previews, every ZIP entry and Sheet tile retain source-relative timing and geometry")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary",type=Path,required=True)
    parser.add_argument("--output",type=Path,required=True)
    parser.add_argument("--reserve-gib", type=int, choices=(2,3), default=3, help="Explicit reserve for bounded component tests; default3GiB")
    args = parser.parse_args()
    reserve = args.reserve_gib * 1024**3
    output = args.output.resolve()
    output.mkdir(parents=True,exist_ok=False)
    report = {"status":"running","checks":[],"free_before":shutil.disk_usage(ROOT).free}
    started = time.monotonic()
    report["reserve_bytes"] = reserve
    try:
        assert report["free_before"] >= reserve+CAP,"Configured reserve plus96MiB evidence headroom required"
        sources = fixtures(output/"sources")
        hashes = {name:helpers.digest(path) for name,path in sources.items()}
        plan = jobs(sources,output)
        sentinels = [output/"collision.mp4",output/"frame-collision.png"]
        for path in sentinels:
            path.write_bytes(b"Existing synthetic destination must remain unchanged.\n")
        before = {str(p):helpers.digest(p) for p in sentinels}
        request,response = output/"requests.json",output/"responses.json"
        request.write_text(json.dumps(plan,indent=2)+"\n")
        env = {**os.environ,"POLYMATH_MEDIA_TOOLS_REQUEST":str(request),"POLYMATH_MEDIA_TOOLS_RESPONSE":str(response)}
        with (output/"exchange.log").open("xb") as log:
            completed = subprocess.run([str(args.binary.resolve()),"media_tools_qa_requests","--ignored","--test-threads=1","--nocapture"],env=env,stdout=log,stderr=subprocess.STDOUT,timeout=240)
        assert completed.returncode==0,"Video exchange failed; see exchange.log"
        outcomes = json.loads(response.read_text())
        assert len(outcomes)==len(plan)
        for job,result in zip(plan,outcomes):
            assert job["id"]==result["id"] and result["ok"]!=job.get("error",False),(job,result)
            if job.get("error") and job["id"] not in ("collision","frame-collision","source-alias"):
                assert not Path(job["output"]).exists(),job
            if job.get("cancel"):
                assert "cancel" in result["error"].lower() and result["elapsed_ms"]<2000,result
        verify(sources,output,plan,outcomes,report["checks"])
        assert hashes=={name:helpers.digest(path) for name,path in sources.items()}
        assert before=={str(p):helpers.digest(p) for p in sentinels}
        assert not [p for p in output.rglob("*") if p.is_dir() and p.name.startswith(".polymath")]
        assert sum(p.stat().st_size for p in output.rglob("*") if p.is_file())<=CAP
        assert shutil.disk_usage(ROOT).free>=reserve
        assert time.monotonic()-started<300,"Video oracle exceeded300-second budget"
        report.update(status="passed",jobs=len(plan),source_hashes=hashes)
        report["checks"].append("Invalid controls, audio-only input, collision/sourcealias/pre-cancel preserve source/destination bytes; staging retired; storage bounded")
    except Exception as error:
        report.update(status="failed",error=f"{type(error).__name__}: {error}",traceback=traceback.format_exc())
    finally:
        report.update(elapsed_seconds=time.monotonic()-started,free_after=shutil.disk_usage(ROOT).free)
        report["evidence"] = [{"path":str(p.relative_to(output)),"sha256":helpers.digest(p),"bytes":p.stat().st_size} for p in output.rglob("*") if p.is_file()]
        destination = output/"video-oracle-report.json"
        destination.write_text(json.dumps(report,indent=2)+"\n")
        print(json.dumps({"status":report["status"],"report":str(destination),"error":report.get("error")}))
    return 0 if report["status"]=="passed" else 1


if __name__=="__main__":
    raise SystemExit(main())
