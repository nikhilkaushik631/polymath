#!/usr/bin/env python3
"""Independent decoded-output baseline and registered native Media workflows.

Generates only tiny synthetic tones, constant PCM and color clips. Invokes the
actual Rust core through the component exchange, then independently checks
ffprobe metadata and decoded PCM/RGB. No codec command-construction assertions.
The optional endpoint lane checks host timeline preservation, not native input.
"""
from __future__ import annotations

import argparse
from array import array
import hashlib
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
import wave

ROOT = Path(__file__).resolve().parents[1]
RESERVE = 3 * 1024**3
MAX_BYTES = 96 * 1024**2
sys.dont_write_bytecode = True


def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def executable(name):
    found = shutil.which(name) or shutil.which(f"/opt/homebrew/bin/{name}")
    if not found:
        raise RuntimeError(f"Installed local {name} is required; no installation is attempted")
    return found


def run(command, timeout=30):
    result = subprocess.run([str(x) for x in command], check=False, capture_output=True, timeout=timeout)
    if len(result.stdout) > 16 * 1024**2 or len(result.stderr) > 1024**2:
        raise RuntimeError("Synthetic command exceeded bounded capture output")
    if result.returncode:
        raise RuntimeError(f"Command failed ({result.returncode}): {result.stderr.decode(errors='replace')[:1500]}")
    return result.stdout


def ffmpeg(*args):
    return run([executable("ffmpeg"), "-nostdin", "-hide_banner", "-v", "error", "-threads", "1", *args])


def ffprobe(path):
    return json.loads(run([executable("ffprobe"), "-v", "error", "-show_format", "-show_streams", "-of", "json", path]))


def pcm(path, channels=2, seconds=None, stream=0):
    args = ["-i", str(path), "-map", f"0:a:{stream}", "-vn", "-ac", str(channels), "-ar", "48000"]
    if seconds is not None:
        args += ["-t", str(seconds)]
    data = ffmpeg(*args, "-f", "s16le", "pipe:1")
    values = array("h")
    values.frombytes(data)
    if sys.byteorder != "little":
        values.byteswap()
    return values


def frames(values, start, end, channel=0, channels=2):
    return values[round(start * 48000) * channels + channel:round(end * 48000) * channels:channels]


def rms(values):
    assert values, "nonempty decoded signal"
    return math.sqrt(sum(v*v for v in values)/len(values))


def mean(values):
    assert values
    return sum(values)/len(values)


def tone_amplitude(values, frequency):
    n = len(values)
    assert n
    c = sum(v * math.cos(2 * math.pi * frequency * i / 48000) for i,v in enumerate(values))
    s = sum(v * math.sin(2 * math.pi * frequency * i / 48000) for i,v in enumerate(values))
    return 2 * math.hypot(c,s) / n


def make_wav(path, seconds, rate, functions):
    count = round(seconds*rate)
    values = array("h", (max(-32768,min(32767,round(fn(i/rate)))) for i in range(count) for fn in functions))
    if sys.byteorder != "little":
        values.byteswap()
    with wave.open(str(path), "wb") as out:
        out.setparams((len(functions),2,rate,0,"NONE","not compressed"))
        out.writeframes(values.tobytes())


def fixtures(directory):
    directory.mkdir()
    paths = {name:directory/name for name in ("tone-a.wav","tone-b.wav","tone-44100.wav","stereo.wav","constant.wav","dc-a.wav","dc-b.wav","long-preview.wav","source.mp4","malformed.mp4","paused-audio.wav")}
    make_wav(paths["tone-a.wav"],1.25,48000,[lambda t:4096*math.sin(2*math.pi*440*t)])
    make_wav(paths["tone-b.wav"],.75,32000,[lambda t:6000*math.sin(2*math.pi*880*t)])
    make_wav(paths["tone-44100.wav"],1,44100,[lambda t:5000*math.sin(2*math.pi*330*t)])
    make_wav(paths["stereo.wav"],2,48000,[lambda t:8192*math.sin(2*math.pi*440*t),lambda t:4096*math.sin(2*math.pi*660*t)])
    make_wav(paths["constant.wav"],.5,48000,[lambda t:12000,lambda t:-4000])
    make_wav(paths["dc-a.wav"],1.25,48000,[lambda t:12000])
    make_wav(paths["dc-b.wav"],.75,32000,[lambda t:4000,lambda t:4000])
    make_wav(paths["long-preview.wav"],120,8000,[lambda t:12000])
    make_wav(paths["paused-audio.wav"],2,48000,[lambda t:10000 if .25<=t<.75 or 1.25<=t<1.75 else 0,lambda t:-5000 if .25<=t<.75 or 1.25<=t<1.75 else 0])
    ffmpeg("-f","lavfi","-i","color=c=red:s=96x64:r=24:d=1",
           "-f","lavfi","-i","color=c=blue:s=96x64:r=24:d=1",
           "-i",str(paths["stereo.wav"]),"-f","lavfi","-i","sine=frequency=880:sample_rate=32000:duration=2",
           "-filter_complex","[0:v][1:v]concat=n=2:v=1:a=0[v]","-map","[v]","-map","2:a","-map","3:a",
           "-c:v","libx264","-preset","ultrafast","-pix_fmt","yuv420p","-c:a","aac","-b:a","128k",
           "-t","2","-threads","1","-filter_complex_threads","1",str(paths["source.mp4"]))
    paths["malformed.mp4"].write_bytes(b"Polymath synthetic malformed media, not a real document.\n")
    return paths


def rgb(path, second=0):
    data = ffmpeg("-ss",str(second),"-i",str(path),"-frames:v","1","-vf","scale=1:1","-pix_fmt","rgb24","-f","rawvideo","pipe:1")
    assert len(data)==3
    return tuple(data)


def check_audio(path, duration, channels=2, rate=48000, codec="pcm_s16le", tolerance=.002):
    info = ffprobe(path)
    streams = info["streams"]
    assert len(streams)==1 and streams[0]["codec_type"]=="audio", (path,streams)
    stream = streams[0]
    assert stream["codec_name"]==codec and stream["channels"]==channels and int(stream["sample_rate"])==rate, (path,stream)
    actual = float(info["format"]["duration"])
    assert abs(actual-duration)<=tolerance, (path,actual,duration)
    return pcm(path,channels=channels)


def request_jobs(sources, output):
    jobs=[]
    def add(name,tool,inputs,extension="wav",**options):
        job={"id":name,"tool":tool,"sources":[str(sources[x]) for x in inputs],"output":str(output/f"{name}.{extension}"),**options}
        jobs.append(job)
        return job
    add("probe","video-inspector",["source.mp4"],"json",action="probe")
    add("report","video-inspector",["source.mp4"],"json")
    add("frame","video-inspector",["source.mp4"],"png",action="thumbnail",seconds=1.25)
    add("trim","video-trim",["source.mp4"],"mp4",start=.5,end=1.5)
    add("mute","mute-video",["source.mp4"],"mp4")
    add("extract","extract-audio",["source.mp4"])
    add("extract-m4a","extract-audio",["source.mp4"],"m4a",format="m4a")
    add("extract-second-track","extract-audio",["source.mp4"],stream_index=2)
    add("extract-range","extract-audio",["source.mp4"],audio_start=.5,audio_end=1.5)
    add("extract-fades","extract-audio",["source.mp4"],audio_start=.25,audio_end=1.75,fade_in=.25,fade_out=.25)
    add("audio-trim","audio-trimmer",["stereo.wav"],start=.25,end=1.5)
    add("audio-trim-fades","audio-trimmer",["dc-a.wav"],start=.25,end=1.0,fade_in=.25,fade_out=.25)
    add("audio-trim-gain-mono","audio-trimmer",["constant.wav"],start=0,end=.5,audio_gain=.5,channels="mono")
    add("join","audio-joiner",["tone-a.wav","tone-b.wav"])
    add("join-reverse","audio-joiner",["tone-b.wav","tone-a.wav"])
    add("join-gap","audio-joiner",["tone-a.wav","tone-b.wav"],join_gap=.2)
    add("join-crossfade","audio-joiner",["dc-a.wav","dc-b.wav"],join_crossfade=.25)
    add("join-m4a","audio-joiner",["tone-a.wav","tone-b.wav"],"m4a",format="m4a")
    add("join-fades","audio-joiner",["dc-a.wav","dc-b.wav"],fade_in=.25,fade_out=.25)
    for name,gain in (("gain-half",.5),("gain-zero",0),("gain-four",4)):
        add(name,"audio-volume",["constant.wav"],gain=gain)
    add("gain-fades","audio-volume",["dc-a.wav"],gain=.5,fade_in=.25,fade_out=.25)
    add("gain-m4a","audio-volume",["stereo.wav"],"m4a",format="m4a",gain=.5)
    add("preserve-44100","audio-volume",["tone-44100.wav"],gain=1)
    add("mono","audio-volume",["constant.wav"],gain=1,channels="mono")
    add("trim-gain-four","audio-trimmer",["constant.wav"],start=0,end=.5,audio_gain=4)
    add("waveform-source","audio-volume",["constant.wav"],"json",action="waveform")
    jobs.append({"id":"waveform-half","action":"waveform","sources":[str(output/"gain-half.wav")],"output":str(output/"waveform-half.json")})
    jobs.append({"id":"waveform-silence","action":"waveform","sources":[str(output/"gain-zero.wav")],"output":str(output/"waveform-silence.json")})
    add("long-selection-preview","audio-volume",["long-preview.wav"],action="preview",gain=1,fade_in=45,fade_out=60)
    # Actual error paths; all output paths are new except explicit collision.
    add("bad-range","video-trim",["source.mp4"],"mp4",start=1.5,end=.5,error=True)
    add("past-end","audio-trimmer",["tone-a.wav"],start=0,end=9,error=True)
    add("missing-stream","extract-audio",["source.mp4"],stream_index=999,error=True)
    add("video-stream-as-audio","extract-audio",["source.mp4"],stream_index=0,error=True)
    add("malformed","video-inspector",["malformed.mp4"],"json",action="probe",error=True)
    add("incompatible-join-modes","audio-joiner",["tone-a.wav","tone-b.wav"],join_gap=.2,join_crossfade=.2,error=True)
    add("crossfade-too-long","audio-joiner",["tone-a.wav","tone-b.wav"],join_crossfade=.8,error=True)
    add("fades-too-long","audio-volume",["constant.wav"],fade_in=.4,fade_out=.4,error=True)
    add("invalid-gain","audio-volume",["constant.wav"],gain=4.01,error=True)
    add("collision","audio-volume",["constant.wav"],gain=1,error=True)
    add("cancel-before","video-trim",["source.mp4"],"mp4",start=0,end=2,cancel=True,error=True)
    add("cancel-during-probe","video-trim",["source.mp4"],"mp4",start=0,end=2,cancel_after_ms=1,error=True)
    same=add("source-as-output","audio-volume",["constant.wav"],gain=1,error=True)
    same["output"]=str(sources["constant.wav"])
    # Follow-up extracts from an actual silent output, verifying absent audio.
    jobs.append({"id":"silent-extract","tool":"extract-audio","sources":[str(output/"mute.mp4")],"output":str(output/"silent-extract.wav"),"error":True})
    return jobs


def verify(sources, output, outcomes, checks):
    by_id={r["id"]:r for r in outcomes}
    check=lambda name: checks.append(name)
    probe=by_id["probe"]["result"]
    assert abs(probe["duration"]-2)<.05 and probe["size_bytes"]==sources["source.mp4"].stat().st_size, probe
    assert len(probe["streams"])==3, probe
    assert json.loads((output/"report.json").read_text()), "nonempty metadata JSON export"
    check("inspector: actual duration, byte size, three streams and JSON report")
    frame=output/"frame.png"
    assert frame.read_bytes().startswith(b"\x89PNG\r\n\x1a\n")
    image=ffprobe(frame)["streams"][0]
    assert (image["width"],image["height"])==(96,64), ("Thumbnail must not upscale", image["width"], image["height"])
    assert rgb(frame)[2]>180 and rgb(frame)[0]<60
    check("inspector: requested blue frame decoded from bounded PNG")
    trim=ffprobe(output/"trim.mp4")
    assert abs(float(trim["format"]["duration"])-1)<.06
    assert len([s for s in trim["streams"] if s["codec_type"]=="audio"])==1
    assert rgb(output/"trim.mp4",.15)[0]>180 and rgb(output/"trim.mp4",.85)[2]>180
    check("video trim: one-second interval crosses red-to-blue source boundary and retains one audio stream")
    mute=ffprobe(output/"mute.mp4")
    assert len(mute["streams"])==1 and mute["streams"][0]["codec_type"]=="video"
    assert rgb(output/"mute.mp4",.25)[0]>180 and rgb(output/"mute.mp4",1.25)[2]>180
    check("mute: zero audio streams, original visible frame order")
    extracted=check_audio(output/"extract.wav",2)
    baseline=pcm(sources["source.mp4"],seconds=2)
    assert len(extracted)==len(baseline) and max(abs(a-b) for a,b in zip(extracted,baseline))<=2
    ranged=check_audio(output/"extract-range.wav",1)
    expected=baseline[48000:144000]
    assert len(ranged)==len(expected) and mean([abs(a-b) for a,b in zip(ranged,expected)])<2
    check("extraction: selected source PCM and exact one-second range, preserved stereo channels")
    second=check_audio(output/"extract-second-track.wav",2,rate=32000)
    left=frames(second,.2,.4)
    assert tone_amplitude(left,880)>3000 and tone_amplitude(left,440)<100
    assert second[0::2]==second[1::2], "mono selected track duplicated without channel difference"
    check("extraction: explicit second audio stream, source rate preserved, mono duplicated")
    extracted_m4a=check_audio(output/"extract-m4a.m4a",2,codec="aac",tolerance=.05)
    assert abs(rms(frames(extracted_m4a,.2,.4))/rms(frames(baseline,.2,.4))-1)<.05
    trim_audio=check_audio(output/"audio-trim.wav",1.25)
    original=pcm(sources["stereo.wav"])
    assert trim_audio==original[24000:144000]
    check("audio trim: sample-exact WAV interval; M4A extraction codec/duration/amplitude")
    joined=check_audio(output/"join.wav",2)
    for start,end,freq,amplitude in ((.1,.3,440,4096),(1.4,1.6,880,6000)):
        signal=frames(joined,start,end)
        assert abs(tone_amplitude(signal,freq)/amplitude-1)<.015
    assert joined[0::2]==joined[1::2]
    assert abs(joined[round(1.25*48000)*2]-joined[round(1.25*48000)*2-2])<500
    reverse=check_audio(output/"join-reverse.wav",2,rate=32000)
    assert tone_amplitude(frames(reverse,.1,.3),880)>5900 and tone_amplitude(frames(reverse,.9,1.1),440)>4000
    gap=check_audio(output/"join-gap.wav",2.2)
    assert max(abs(x) for x in frames(gap,1.27,1.43))==0
    assert tone_amplitude(frames(gap,1.6,1.8),880)>5900
    cross=check_audio(output/"join-crossfade.wav",1.75)
    assert abs(mean(frames(cross,.2,.4))-12000)<2
    assert abs(mean(frames(cross,1.1,1.15))-8000)<5
    assert abs(mean(frames(cross,1.4,1.6))-4000)<2
    joined_m4a=check_audio(output/"join-m4a.m4a",2,codec="aac",tolerance=.05)
    assert tone_amplitude(frames(joined_m4a,.1,.3),440)>3900 and tone_amplitude(frames(joined_m4a,1.4,1.6),880)>5700
    check("join: order/reversal, rate conversion, unchanged level, no overlap/gap in hard join, silence gap, triangular crossfade and M4A")
    for name,values in (("gain-half",(6000,-2000)),("gain-zero",(0,0)),("gain-four",(32767,-16000)),("trim-gain-four",(32767,-16000))):
        actual=check_audio(output/f"{name}.wav",.5)
        assert all(abs(a-values[i%2])<=1 for i,a in enumerate(actual)), name
    mono=check_audio(output/"mono.wav",.5,channels=1)
    assert all(abs(a-4000)<=1 for a in mono)
    trim_mono=check_audio(output/"audio-trim-gain-mono.wav",.5,channels=1)
    assert all(abs(a-2000)<=1 for a in trim_mono)
    gain_m4a=check_audio(output/"gain-m4a.m4a",2,codec="aac",tolerance=.05)
    assert abs(rms(frames(gain_m4a,.2,.4))/rms(frames(original,.2,.4))-.5)<.03
    original_rate=check_audio(output/"preserve-44100.wav",1,rate=44100)
    assert abs(tone_amplitude(frames(original_rate,.2,.4),330)/5000-1)<.015
    check("gain: zero/half/four, deliberate clipping, arithmetic stereo-to-mono, trim gain once, AAC amplitude and 44.1kHz preservation")
    peaks={name:by_id[name]["result"] for name in ("waveform-source","waveform-half","waveform-silence")}
    for waveform in peaks.values():
        assert abs(waveform["duration"]-.5)<.002 and 0<len(waveform["peaks"])<=512
        assert all(math.isfinite(p) and 0<=p<=1 for p in waveform["peaks"])
    assert abs(mean(peaks["waveform-source"]["peaks"])-12000/32768)<.00001
    assert abs(mean(peaks["waveform-half"]["peaks"])/mean(peaks["waveform-source"]["peaks"])-.5)<.0001
    assert max(peaks["waveform-silence"]["peaks"])==0
    check("waveform: at most512 finite bins, source duration, true peak scaling by one half and silent zero peaks")
    preview=check_audio(output/"long-selection-preview.wav",30,rate=8000)
    for start,end in ((10,10.1),(27,27.1),(29.7,29.8)):
        expected=12000*((start+end)/2)/45
        assert abs(mean(frames(preview,start,end))-expected)<5,(start,expected)
    check("bounded preview: 120-second selection renders only30seconds while retaining its45-second fade-in and60-second end fade without premature fade-out")
    for name,duration,level,last in (("audio-trim-fades",.75,12000,12000),("join-fades",2,12000,4000),("gain-fades",1.25,6000,6000)):
        data=check_audio(output/f"{name}.wav",duration)
        assert abs(mean(frames(data,.1,.15))-level*.5)<5, name
        assert abs(mean(frames(data,duration-.15,duration-.1))-last*.5)<5, name
    faded=check_audio(output/"extract-fades.wav",1.5)
    source=baseline[24000:168000]
    assert .45<rms(frames(faded,.115,.135))/rms(frames(source,.115,.135))<.55
    check("fades: independent linear envelopes on extraction, trim, join and gain outputs")


def native_timeline(endpoint, sources, output, capture=True):
    spec=importlib.util.spec_from_file_location("media_bridge",ROOT/"packaging/agent_bridge.py")
    module=importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    call=lambda method,params=None:module.request(endpoint,method,params)
    assert not call("app.video.inspect")["clips"], "Use an owned fresh QA app, not a user's timeline"
    call("app.video.add",{"path":str(sources["source.mp4"])})
    deadline=time.monotonic()+30
    while True:
        clips=call("app.video.inspect")["clips"]
        assert len(clips)==1,("Expected one owned timeline clip after add",clips)
        if clips[0].get("ready"):
            break
        assert time.monotonic()<deadline
        time.sleep(.05)
    before=call("app.video.inspect")["clips"]
    tool_ids={"video-trim","mute-video","extract-audio","audio-trimmer","audio-joiner","audio-volume","video-inspector",
              "audio-fade","stereo-to-mono","audio-inspector","audio-waveform",
              "audio-converter","audio-speed","audio-tempo","audio-pitch",
              "video-resize","video-crop","video-rotate","video-speed","video-converter",
              "video-compress","video-frames","video-thumbnails","normalize-audio","audio-spectrogram",
              "tone-generator","binaural-beats","dtmf-generator","frequency-sweep","metronome",
              "reverse-audio","remove-silence","noise-generator",
              "gif-frames","gif-maker-media","video-to-gif"}
    assert {t["id"] for t in call("app.media_tools.list")["tools"]}==tool_ids
    def state():
        inspected=call("app.media_tools.inspect")
        return inspected.get("state",inspected)
    def wait(allow_error=False):
        deadline=time.monotonic()+45
        while True:
            current=state()
            if not current["busy"]:
                assert allow_error or not current.get("notice"),current
                return current
            assert time.monotonic()<deadline
            time.sleep(.05)
    records=[]
    captures=[]
    plans=[
        ("video-trim",["source.mp4"],"mp4",{"start_seconds":.5,"end_seconds":1.5}),
        ("mute-video",["source.mp4"],"mp4",{}),
        ("extract-audio",["source.mp4"],"wav",{"stream_index":2}),
        ("audio-trimmer",["stereo.wav"],"wav",{"start_seconds":.25,"end_seconds":1.5}),
        ("audio-joiner",["tone-a.wav","tone-b.wav"],"wav",{"source_order":[1,0]}),
        ("audio-volume",["constant.wav"],"wav",{"gain_percent":50}),
        ("video-inspector",["source.mp4"],"json",{"preview_seconds":1.25}),
        ("audio-fade",["constant.wav"],"wav",{"fade_in":.1,"fade_out":.1,"gain_db":-6}),
        ("stereo-to-mono",["constant.wav"],"wav",{"channel_mode":"right"}),
        ("audio-inspector",["stereo.wav"],"json",{}),
        ("audio-waveform",["constant.wav"],"png",{"waveform_width":640,"waveform_height":240,
             "waveform_foreground":[18,69,120],"waveform_background":[240,241,242]}),
        ("audio-converter",["tone-44100.wav"],"wav",{"wav_encoding":"float32","output_sample_rate":32000}),
        ("audio-speed",["stereo.wav"],"wav",{"speed_factor":2}),
        ("audio-tempo",["stereo.wav"],"wav",{"tempo_factor":.5}),
        ("audio-pitch",["stereo.wav"],"wav",{"pitch_semitones":12}),
        ("video-resize",["source.mp4"],"mp4",{"video_scale_percent":50}),
        ("video-crop",["source.mp4"],"mp4",{"video_crop":"square","video_crop_x":100}),
        ("video-rotate",["source.mp4"],"mp4",{"video_rotation":90}),
        ("video-speed",["source.mp4"],"mp4",{"video_speed":2}),
        ("video-converter",["source.mp4"],"webm",{"video_format":"webm"}),
        ("video-compress",["source.mp4"],"mp4",{"video_scale_percent":50,"video_quality":"small","video_fps":24}),
        ("video-frames",["source.mp4"],"png",{"frames_mode":"current","frames_seconds":1.25,"frames_format":"png"}),
        ("video-thumbnails",["source.mp4"],"png",{"frames_mode":"sheet","frames_count":4,"frames_columns":2,"frames_format":"png"}),
    ]
    for tool,inputs,extension,options in plans:
        call("app.media_tools.browse")
        call("app.media_tools.open",{"id":tool})
        assert call("app.media_tools.inspect")["visible"]
        call("app.media_tools.clear")
        call("app.media_tools.add",{"paths":[str(sources[name]) for name in inputs]})
        assert len(state()["sources"])==len(inputs)
        call("app.media_tools.probe")
        inspected=wait()
        reset={"start_seconds":0,"end_seconds":inspected["sources"][0]["info"]["duration"],
               "trim_enabled":False,"stream_index":None,"format":"wav","gain_percent":100,
               "channels":2,"fade_in":0,"fade_out":0,"join_gap":0,"join_crossfade":0,
               "preview_seconds":0,"active_index":0,"gain_db":0,"speed_factor":1,
               "tempo_factor":1,"pitch_semitones":0,"output_sample_rate":None,
               "wav_encoding":"pcm16","channel_mode":"mono_mix","inspector_export":"json",
               "waveform_width":1280,"waveform_height":320,"waveform_foreground":[17,17,17],
               "waveform_background":[255,255,255],
               "video_start":None,"video_end":None,"video_crop":"original","video_crop_x":50,"video_crop_y":50,
               "video_rotation":0,"video_flip_horizontal":False,"video_flip_vertical":False,
               "video_scale_percent":100,"video_speed":1,"video_quality":"high","video_fps":30,
               "video_remove_audio":False,"video_format":"mp4","frames_mode":"current",
               "frames_seconds":0,"frames_count":12,"frames_columns":4,"frames_format":"jpeg"}
        call("app.media_tools.configure",reset|options)
        if tool=="stereo-to-mono":
            # A stale generic layout must not override the named extraction preset.
            call("app.media_tools.configure",{"channels":2})
        configured=state()
        assert configured["tool"]==tool
        if tool=="audio-joiner":
            assert [p["name"] for p in configured["sources"]]==["tone-b.wav","tone-a.wav"]
        elif tool in ("extract-audio","audio-trimmer","audio-volume","audio-fade","stereo-to-mono",
                       "audio-inspector","audio-waveform","audio-converter","audio-speed","audio-tempo","audio-pitch"):
            call("app.media_tools.waveform")
            assert wait()["waveform"],tool
        if tool=="video-inspector":
            call("app.media_tools.thumbnail")
            assert wait()["frame_preview"]
        elif tool in ("video-resize","video-crop","video-rotate","video-speed","video-converter",
                       "video-compress","video-frames","video-thumbnails"):
            call("app.media_tools.thumbnail")
            previewed=wait()
            assert previewed.get("video_preview",{}).get("original") and previewed["video_preview"].get("result"),tool
        prior_parameters=state()["parameters"]
        try:
            call("app.media_tools.configure",{"gain_percent":401,"channels":1})
        except RuntimeError:
            pass
        else:
            raise AssertionError("Native configure accepted invalid gain")
        assert state()["parameters"]==prior_parameters,"Native invalid configure must be atomic"
        target=output/f"native-{tool}.{extension}"
        call("app.media_tools.export",{"path":str(target)})
        exported=wait()
        assert exported["result"] and Path(exported["result"]["output"])==target
        if tool=="video-trim":
            assert abs(float(ffprobe(target)["format"]["duration"])-1)<.06
            assert rgb(target,.15)[0]>180 and rgb(target,.85)[2]>180
        elif tool=="mute-video":
            assert all(s["codec_type"]!="audio" for s in ffprobe(target)["streams"])
        elif tool=="extract-audio":
            decoded=check_audio(target,2,rate=32000)
            assert tone_amplitude(frames(decoded,.2,.4),880)>3000
            assert decoded[0::2]==decoded[1::2]
        elif tool=="audio-trimmer":
            decoded=check_audio(target,1.25)
            assert decoded==pcm(sources["stereo.wav"])[24000:144000]
        elif tool=="audio-joiner":
            decoded=check_audio(target,2,rate=32000)
            assert tone_amplitude(frames(decoded,.1,.3),880)>5900
            assert tone_amplitude(frames(decoded,.9,1.1),440)>4000
        elif tool=="audio-volume":
            decoded=check_audio(target,.5)
            assert all(abs(sample-(6000 if i%2==0 else -2000))<=1 for i,sample in enumerate(decoded))
        elif tool=="audio-fade":
            decoded=check_audio(target,.5)
            factor=10**(-6/20)
            assert abs(mean(frames(decoded,.025,.075))-12000*factor*.5)<3
            assert abs(mean(frames(decoded,.2,.3))-12000*factor)<2
        elif tool=="stereo-to-mono":
            decoded=check_audio(target,.5,channels=1)
            assert all(abs(sample+4000)<=1 for sample in decoded)
        elif tool=="audio-waveform":
            info=ffprobe(target)["streams"][0]
            assert info["codec_name"]=="png" and info["width"]==640 and info["height"]==240
            raw=ffmpeg("-i",target,"-frames:v","1","-pix_fmt","rgb24","-f","rawvideo","pipe:1")
            colors={tuple(raw[i:i+3]) for i in range(0,len(raw),3)}
            assert (18,69,120) in colors and (240,241,242) in colors
            details=state()["waveform_details"]
            assert abs(details["peak_dbfs"]-20*math.log10(12000/32768))<.01
            assert abs(details["rms_dbfs"]-20*math.log10(math.sqrt((12000**2+4000**2)/2)/32768))<.01
        elif tool=="audio-converter":
            decoded=check_audio(target,1,rate=32000,codec="pcm_f32le")
            assert tone_amplitude(frames(decoded,.2,.4),330)>4950
        elif tool in ("audio-speed","audio-tempo","audio-pitch"):
            duration={"audio-speed":1,"audio-tempo":4,"audio-pitch":2}[tool]
            frequency=440 if tool=="audio-tempo" else 880
            decoded=check_audio(target,duration,tolerance=.09)
            assert tone_amplitude(frames(decoded,.2,.7),frequency)>6000
        elif tool in ("video-resize","video-crop","video-rotate","video-speed","video-converter","video-compress"):
            details=ffprobe(target)
            video=next(x for x in details["streams"] if x["codec_type"]=="video")
            expected_size={"video-resize":(48,32),"video-crop":(64,64),"video-rotate":(64,96),
                           "video-speed":(96,64),"video-converter":(96,64),"video-compress":(48,32)}[tool]
            assert (video["width"],video["height"])==expected_size,(tool,video)
            assert video["codec_name"]==("vp9" if tool=="video-converter" else "h264")
            assert any(x["codec_type"]=="audio" for x in details["streams"])
            assert abs(float(details["format"]["duration"])-(1 if tool=="video-speed" else 2))<.15
            if tool=="video-speed":assert tone_amplitude(frames(pcm(target),.15,.4),440)>7000
        elif tool in ("video-frames","video-thumbnails"):
            frame=ffprobe(target)["streams"][0]
            assert frame["codec_name"]=="png"
            if tool=="video-frames":
                assert (frame["width"],frame["height"])==(96,64) and rgb(target)[2]>180
            else:
                assert frame["width"]>96 and frame["height"]>64
                raw=ffmpeg("-i",target,"-frames:v","1","-pix_fmt","rgb24","-f","rawvideo","pipe:1")
                assert any(raw[i]>180 and raw[i+2]<80 for i in range(0,len(raw),3))
                assert any(raw[i+2]>180 and raw[i]<80 for i in range(0,len(raw),3))
        else:
            metadata=json.loads(target.read_text())
            name="stereo.wav" if tool=="audio-inspector" else "source.mp4"
            assert metadata["size_bytes"]==sources[name].stat().st_size
            assert len(metadata["streams"])==(1 if tool=="audio-inspector" else 3)
        if capture and tool in {"video-resize","video-crop","video-rotate","video-speed","video-converter","video-compress","video-frames","video-thumbnails"}:
            capture_path=output/(tool+"-native.png")
            call("ui.screenshot",{"path":str(capture_path)})
            assert capture_path.is_file() and capture_path.stat().st_size<8*1024**2
            captures.append({"tool":tool,"path":capture_path.name,"sha256":digest(capture_path),"review":"pending"})
        # Every result uses the app's existing Reader route, then returns to Video.
        call("app.open",{"path":str(target)})
        call("app.workspace",{"workspace":"video"})
        assert call("app.video.inspect")["clips"]==before,tool
        records.append({"tool":tool,"output":target.name,"sha256":digest(target),
                        "parameters":prior_parameters,"timeline_preserved":True})
    # Many frames shares the frame tool, exports an archive and stays out of the timeline.
    call("app.media_tools.open",{"id":"video-frames"})
    call("app.media_tools.configure",{"frames_mode":"many","frames_count":4,"frames_format":"jpeg"})
    frames_zip=output/"native-video-frames.zip"
    call("app.media_tools.export",{"path":str(frames_zip)})
    assert Path(wait()["result"]["output"])==frames_zip
    import zipfile
    with zipfile.ZipFile(frames_zip) as archive:
        members=archive.namelist()
        stills=[n for n in members if n.lower().endswith((".jpg",".jpeg"))]
        assert len(stills)==4 and len(stills)==len(set(stills))
        assert all(not n.startswith("/") and ".." not in n.split("/") for n in members)
        assert all(archive.read(n).startswith(b"\xff\xd8") for n in stills)
    call("app.open",{"path":str(frames_zip)})
    call("app.workspace",{"workspace":"video"})
    assert call("app.video.inspect")["clips"]==before
    # Audio Inspector's separate waveform-image export uses the same safe destination flow.
    call("app.media_tools.open",{"id":"audio-inspector"})
    call("app.media_tools.configure",{"inspector_export":"png"})
    inspector_png=output/"native-audio-inspector-waveform.png"
    call("app.media_tools.export",{"path":str(inspector_png)})
    assert Path(wait()["result"]["output"])==inspector_png
    assert ffprobe(inspector_png)["streams"][0]["codec_name"]=="png"
    call("app.media_tools.configure",{"inspector_export":"json"})
    # Actual host export-collision path, using the inspector operation.
    collision=output/"native-collision.json"
    collision.write_bytes(b"existing native destination\n")
    original_hash=digest(collision)
    call("app.media_tools.export",{"path":str(collision)})
    assert wait(allow_error=True)["notice"]
    assert digest(collision)==original_hash
    # New source-free generators and source-based analysis use the actual host
    # worker/Reader routes. No generated sound is played automatically here.
    for tool, source_name, options, duration in [
        ("normalize-audio","constant.wav",{"normalize_target_dbfs":-1,"wav_encoding":"pcm16","stream_index":None},None),
        ("audio-spectrogram","stereo.wav",{"spectrogram_axis":"linear","spectrogram_quality":"balanced","spectrogram_noise_floor_db":-90},None),
        ("tone-generator",None,{"generator_frequency_hz":261.63,"generator_waveform":"sine"},1),
        ("binaural-beats",None,{"generator_frequency_hz":440,"generator_beat_hz":10},1),
        ("dtmf-generator",None,{"generator_digits":"1A#"},.54),
        ("frequency-sweep",None,{"generator_sweep_start_hz":100,"generator_sweep_end_hz":1000},1),
        ("metronome",None,{"generator_bpm":120,"generator_beats_per_bar":4},1),
        ("reverse-audio","stereo.wav",{"wav_encoding":"pcm16","stream_index":None},2),
        ("remove-silence","paused-audio.wav",{"wav_encoding":"pcm16","stream_index":None,"silence_threshold_dbfs":-40,"silence_minimum_ms":250,"silence_padding_ms":50},1.2),
        ("noise-generator",None,{"generator_noise_color":"pink","generator_noise_seed":18446744073709551615},1),
    ]:
        call("app.media_tools.open",{"id":tool})
        call("app.media_tools.clear")
        if source_name:
            call("app.media_tools.add",{"paths":[str(sources[source_name])]})
            call("app.media_tools.probe")
            wait()
        call("app.media_tools.configure",{"generator_duration_seconds":1,"generator_volume_percent":30}|options)
        if tool=="audio-spectrogram":
            call("app.media_tools.thumbnail")
            assert wait()["spectrogram_preview"]
        extension="png" if tool=="audio-spectrogram" else "wav"
        target=output/f"native-{tool}.{extension}"
        call("app.media_tools.export",{"path":str(target)})
        exported=wait()
        assert Path(exported["result"]["output"])==target
        stream=ffprobe(target)["streams"][0]
        if extension=="png":
            assert (stream["width"],stream["height"])==(1536,768)
        elif source_name:
            original=ffprobe(sources[source_name])["streams"][0]
            assert (stream["sample_rate"],stream["channels"])==(original["sample_rate"],original["channels"])
            actual=pcm(target)
            if tool=="normalize-audio":
                assert abs(max(abs(x) for x in actual)-round(32768*10**(-1/20)))<=2
            elif tool=="reverse-audio":
                original_pcm=pcm(sources[source_name])
                assert list(actual[0::2])==list(original_pcm[0::2][::-1])
                assert list(actual[1::2])==list(original_pcm[1::2][::-1])
            elif tool=="remove-silence":
                original_pcm=pcm(sources[source_name])
                expected=original_pcm[round(.2*48000)*2:round(.8*48000)*2]+original_pcm[round(1.2*48000)*2:round(1.8*48000)*2]
                assert actual==expected
                assert abs(float(ffprobe(target)["format"]["duration"])-duration)<1/48000
        else:
            assert stream["codec_name"]=="pcm_s16le" and int(stream["sample_rate"])==48000
            assert stream["channels"]==(2 if tool=="binaural-beats" else 1)
            assert abs(float(ffprobe(target)["format"]["duration"])-duration)<1/48000
            assert not state()["sources"]
        if capture:
            capture_path=output/(tool+"-native.png")
            call("ui.screenshot",{"path":str(capture_path)})
            assert capture_path.is_file() and capture_path.stat().st_size<8*1024**2
            captures.append({"tool":tool,"path":capture_path.name,"sha256":digest(capture_path),"review":"pending"})
        call("app.open",{"path":str(target)})
        call("app.workspace",{"workspace":"video"})
        assert call("app.video.inspect")["clips"]==before
        records.append({"tool":tool,"output":target.name,"sha256":digest(target),"timeline_preserved":True})
    # Original tiny animation fixtures. Independent PNG/GIF parsers inspect
    # actual host exports, without claiming animated Reader playback.
    from media_gif_oracle import png_bytes, gif_fixture, read_gif, read_png
    red=output/"native-animation-red.png"
    blue=output/"native-animation-blue.png"
    red.write_bytes(png_bytes(4,4,bytes([255,0,0,255])*16))
    blue.write_bytes(png_bytes(4,4,bytes([0,0,255,255])*16))
    source_gif=output/"native-animation-source.gif"
    source_gif.write_bytes(gif_fixture(4,4,[
        {"rect":(0,0,4,4),"indices":[1]*16,"delay":7},
        {"rect":(0,0,4,4),"indices":[3]*16,"delay":13}],loop=0))
    animation_sources={path:digest(path) for path in (red,blue,source_gif)}
    for tool,inputs,extension,options in [
        ("gif-frames",[source_gif],"zip",{"gif_extract_mode":"all"}),
        ("gif-maker-media",[red,blue,red],"gif",{"gif_source_order":[1,0,2],
             "gif_width":4,"gif_height":4,"gif_delay_ms":130,"gif_loop_forever":False}),
        ("video-to-gif",[sources["source.mp4"]],"gif",{"gif_video_start":0,
             "gif_video_end":2,"gif_video_width":48,"gif_video_fps":4,"gif_loop_forever":True}),
    ]:
        call("app.media_tools.open",{"id":tool})
        call("app.media_tools.clear")
        call("app.media_tools.add",{"paths":[str(path) for path in inputs]})
        call("app.media_tools.configure",options)
        call("app.media_tools.thumbnail")
        preview=wait()["animation_preview"]
        assert preview["ready"] and not preview["playing"] and preview["preview_frames"]>0,preview
        assert not preview["truncated"]
        target=output/f"native-{tool}.{extension}"
        call("app.media_tools.export",{"path":str(target)})
        assert Path(wait()["result"]["output"])==target
        if tool=="gif-frames":
            with zipfile.ZipFile(target) as archive:
                assert archive.testzip() is None
                manifest=json.loads(archive.read("manifest.json"))
                assert [f["delay_cs"] for f in manifest["frames"]]==[7,13]
                assert len(archive.namelist())==3
                for frame,color in zip(manifest["frames"],[(255,0,0,255),(0,0,255,255)]):
                    assert read_png(archive.read(frame["filename"]))==(4,4,bytes(color)*16)
        else:
            animation=read_gif(target)
            if tool=="gif-maker-media":
                assert animation["loop_count"] is None and animation["duration_cs"]==39
                assert [f["rgba"] for f in animation["frames"]]==[
                    bytes(color)*16 for color in [(0,0,255,255),(255,0,0,255),(255,0,0,255)]]
            else:
                assert (animation["width"],animation["height"],len(animation["frames"]))==(48,32,8)
                assert animation["duration_cs"]==200 and animation["loop_count"]==0
                for frame in animation["frames"][:4]:
                    assert frame["rgba"][0]>180 and frame["rgba"][2]<80
                for frame in animation["frames"][4:]:
                    assert frame["rgba"][2]>180 and frame["rgba"][0]<80
        if capture:
            capture_path=output/(tool+"-native.png")
            call("ui.screenshot",{"path":str(capture_path)})
            assert capture_path.is_file() and capture_path.stat().st_size<8*1024**2
            captures.append({"tool":tool,"path":capture_path.name,"sha256":digest(capture_path),"review":"pending"})
        call("app.open",{"path":str(target)})
        call("app.workspace",{"workspace":"video"})
        assert call("app.video.inspect")["clips"]==before
        records.append({"tool":tool,"output":target.name,"sha256":digest(target),
                        "preview":preview,"timeline_preserved":True})
    assert animation_sources=={path:digest(path) for path in animation_sources}
    # Real local playback lifecycle, intentionally silent: no audible fixture.
    preview_tmp=Path(os.environ["POLYMATH_MEDIA_QA_TMPDIR"]).resolve()
    assert preview_tmp.is_dir(),"Owned app preview TMPDIR must exist"
    assert not list(preview_tmp.glob("polymath-media-listen-*")),"Preview TMPDIR was not clean"
    call("app.media_tools.open",{"id":"audio-volume"})
    call("app.media_tools.clear")
    call("app.media_tools.add",{"paths":[str(sources["stereo.wav"])]})
    call("app.media_tools.probe")
    wait()
    call("app.media_tools.configure",{"start_seconds":0,"end_seconds":2,"trim_enabled":False,
         "stream_index":None,"format":"wav","gain_percent":0,"channels":2,
         "fade_in":0,"fade_out":0,"join_gap":0,"join_crossfade":0,"active_index":0})
    def wait_playback():
        deadline=time.monotonic()+45
        observed=[]
        while True:
            current=state()
            if current.get("playback_status") not in observed:
                observed.append(current.get("playback_status"))
            if not current["playback_busy"]:
                return current,observed
            assert time.monotonic()<deadline,"Native inline playback did not finish"
            time.sleep(.02)
    call("app.media_tools.play")
    finished,play_states=wait_playback()
    assert finished["playback_status"]=="Preview finished",finished
    assert "Playing selection" in play_states,play_states
    assert not list(preview_tmp.glob("polymath-media-listen-*")),"Completed preview leaked staging"
    call("app.media_tools.play")
    call("app.media_tools.cancel")
    cancelled,cancel_states=wait_playback()
    assert any(word in cancelled["playback_status"].lower() for word in ("stopped","cancel")),cancelled
    assert not list(preview_tmp.glob("polymath-media-listen-*")),"Cancelled preview leaked staging"
    call("app.media_tools.clear")
    silent_source=output/"native-original-silence.wav"
    make_wav(silent_source,2,8000,[lambda t:0])
    silent_hash=digest(silent_source)
    call("app.media_tools.add",{"paths":[str(silent_source)]})
    call("app.media_tools.probe")
    wait()
    call("app.media_tools.configure",{"start_seconds":0,"end_seconds":2,"gain_percent":400})
    call("app.media_tools.play_original")
    original,original_states=wait_playback()
    assert original["playback_status"]=="Preview finished",original
    assert "Playing selection" in original_states
    assert digest(silent_source)==silent_hash
    assert not list(preview_tmp.glob("polymath-media-listen-*"))
    call("app.media_tools.clear")
    assert not state()["sources"] and not state()["result"]
    after=call("app.video.inspect")["clips"]
    assert after==before
    return {"status":"passed","registered_tools":sorted(tool_ids),"checks":records,"captures":captures,
            "visual_status":"captured_pending_review" if capture else "not_run_explicit_no_captures",
            "before":before,"after":after,"collision_preserved":True,"inspector_png_sha256":digest(inspector_png),"frames_zip_sha256":digest(frames_zip),
            "silent_playback":{"finished_states":play_states,"cancelled_states":cancel_states,"original_states":original_states,
                               "temporary_directory_clean":True,"physical_audibility_tested":False},
            "scope":"All 36 authenticated host/schema workflows, waveform/frame/spectrogram/animation jobs, queue reorder, Reader transitions and real silent afplay lifecycle; generator audio is not played; not mouse/keyboard/picker or physical audibility acceptance"}


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary",type=Path)
    parser.add_argument("--endpoint",type=Path)
    parser.add_argument("--fixtures-only",action="store_true")
    parser.add_argument("--no-captures",action="store_true",help="Endpoint lane only: skip visual capture without claiming UI acceptance")
    parser.add_argument("--output",type=Path,required=True)
    parser.add_argument("--reserve-gib",type=int,choices=(2,3),default=3,help="Component reserve only; native reserve remains2.5GiB")
    args=parser.parse_args()
    assert sum((bool(args.binary),bool(args.endpoint),args.fixtures_only))==1,"Choose exactly one lane"
    assert not args.no_captures or args.endpoint,"--no-captures requires an endpoint"
    output=args.output.resolve()
    output.mkdir(parents=True,exist_ok=False)
    reserve=int(2.5*1024**3) if args.endpoint else args.reserve_gib*1024**3
    headroom=MAX_BYTES if args.endpoint else 64*1024**2
    report={"status":"running","scope":__doc__.strip(),"checks":[],"free_before":shutil.disk_usage(ROOT).free,
            "reserve_bytes":reserve,"evidence_budget_bytes":MAX_BYTES}
    try:
        assert report["free_before"]>=reserve+headroom,"Storage reserve plus bounded evidence headroom"
        sources=fixtures(output/"sources")
        hashes={name:digest(path) for name,path in sources.items()}
        report["sources"]={name:{"sha256":hashes[name],"bytes":p.stat().st_size} for name,p in sources.items()}
        report["runtimes"]={name:run([executable(name),"-version"]).decode(errors="replace").splitlines()[0] for name in ("ffmpeg","ffprobe")}
        if args.binary:
            jobs=request_jobs(sources,output)
            sentinel=output/"collision.wav"
            sentinel.write_bytes(b"existing destination must remain byte-identical\n")
            sentinel_hash=digest(sentinel)
            request=output/"requests.json"; response=output/"responses.json"
            request.write_text(json.dumps(jobs,indent=2)+"\n")
            env=os.environ.copy()
            env.update(POLYMATH_MEDIA_TOOLS_REQUEST=str(request),POLYMATH_MEDIA_TOOLS_RESPONSE=str(response))
            with (output/"exchange.log").open("xb") as log:
                completed=subprocess.run([str(args.binary.resolve()),"media_tools_qa_requests","--ignored","--test-threads=1","--nocapture"],
                                         env=env,stdout=log,stderr=subprocess.STDOUT,timeout=180)
            assert completed.returncode==0,"Actual Rust exchange failed; inspect exchange.log"
            outcomes=json.loads(response.read_text())
            assert len(outcomes)==len(jobs)
            for job,result in zip(jobs,outcomes):
                assert result["id"]==job["id"]
                assert result["ok"] != job.get("error",False),(job["id"],result)
                if job.get("error") and job["id"] not in ("collision","source-as-output"):
                    assert not Path(job["output"]).exists(),job["id"]
                if "cancel" in job["id"]:
                    assert "cancel" in result["error"].lower() and result["elapsed_ms"]<2000,result
            assert digest(sentinel)==sentinel_hash
            verify(sources,output,outcomes,report["checks"])
            report["checks"].append("Actual invalid ranges/streams/media/gain/fades/join modes rejected; collision and source aliases protected; pre/in-flight probe cancellation leaves no output")
        elif args.endpoint:
            report["native_timeline"]=native_timeline(args.endpoint,sources,output,capture=not args.no_captures)
        else:
            report["checks"].append("Synthetic fixtures generated only; application/core not executed")
        assert hashes=={name:digest(path) for name,path in sources.items()},"Source bytes changed"
        report["checks"].append("Every original synthetic source remained byte-identical")
        assert not [p for p in output.rglob("*") if p.is_dir() and p.name.startswith(".polymath")],"Unretired staging directory"
        assert sum(p.stat().st_size for p in output.rglob("*") if p.is_file())<MAX_BYTES
        assert shutil.disk_usage(ROOT).free>=reserve
        report["status"]="fixtures_only" if args.fixtures_only else "passed"
    except Exception as error:
        report["status"]="failed"
        report["error"]=f"{type(error).__name__}: {error}"
        report["traceback"]=traceback.format_exc()
    finally:
        report["free_after"]=shutil.disk_usage(ROOT).free
        report["evidence"]=[{"path":str(p.relative_to(output)),"bytes":p.stat().st_size,"sha256":digest(p)} for p in output.rglob("*") if p.is_file()]
        (output/"smoke-report.json").write_text(json.dumps(report,indent=2)+"\n")
        print(json.dumps({"status":report["status"],"report":str(output/"smoke-report.json"),"error":report.get("error")}))
    return 0 if report["status"] in ("passed","fixtures_only") else 1


if __name__=="__main__":
    raise SystemExit(main())
