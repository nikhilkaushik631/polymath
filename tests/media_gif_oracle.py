#!/usr/bin/env python3
"""Original GIF composition, image layout and video timing fixtures.

Independent stdlib GIF/LZW/PNG parsing, hand-authored indexed GIFs and coordinate
expectations. FFmpeg only encodes/decodes synthetic video/JPEG fixtures. No
reference files, production decoder, UI clone or audible playback. Parent runs
this only under the single serialized component-test slot.
"""
from __future__ import annotations
import argparse
import binascii
from fractions import Fraction
import importlib.util
import json
import math
import os
from pathlib import Path
import shutil
import struct
import subprocess
import sys
import traceback
import zipfile
import zlib
sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[1]
CAP = 32 * 1024**2
spec = importlib.util.spec_from_file_location('gif_qa_helpers', ROOT/'tests/media_tools_smoke.py')
helpers = importlib.util.module_from_spec(spec); spec.loader.exec_module(helpers)


def chunk(kind, payload):
    return struct.pack('>I',len(payload))+kind+payload+struct.pack('>I',binascii.crc32(kind+payload)&0xffffffff)


def png_bytes(width,height,pixels):
    raw=b''.join(b'\0'+bytes(pixels[y*width*4:(y+1)*width*4]) for y in range(height))
    return b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>IIBBBBB',width,height,8,6,0,0,0))+chunk(b'IDAT',zlib.compress(raw))+chunk(b'IEND',b'')


def read_png(raw):
    if isinstance(raw,Path):raw=raw.read_bytes()
    assert raw[:8]==b'\x89PNG\r\n\x1a\n';pos=8;packed=b'';palette=None;alpha=b''
    while pos<len(raw):
        size=struct.unpack_from('>I',raw,pos)[0];kind=raw[pos+4:pos+8];data=raw[pos+8:pos+8+size]
        assert binascii.crc32(kind+data)&0xffffffff==struct.unpack_from('>I',raw,pos+8+size)[0]
        if kind==b'IHDR':w,h,depth,color,compression,filtering,interlace=struct.unpack('>IIBBBBB',data)
        if kind==b'IDAT':packed+=data
        if kind==b'PLTE':palette=[tuple(data[i:i+3]) for i in range(0,len(data),3)]
        if kind==b'tRNS':alpha=data
        pos+=12+size
        if kind==b'IEND':break
    assert depth==8 and interlace==0 and color in (0,2,3,4,6)
    channels={0:1,2:3,3:1,4:2,6:4}[color];stride=w*channels;data=zlib.decompress(packed);assert len(data)==h*(stride+1)
    rows=[];prior=[0]*stride
    for y in range(h):
        mode=data[y*(stride+1)];row=list(data[y*(stride+1)+1:(y+1)*(stride+1)])
        for i in range(stride):
            a=row[i-channels] if i>=channels else 0;b=prior[i];c=prior[i-channels] if i>=channels else 0
            if mode==1:value=a
            elif mode==2:value=b
            elif mode==3:value=(a+b)//2
            elif mode==4:
                estimate=a+b-c;dist=[abs(estimate-a),abs(estimate-b),abs(estimate-c)];value=(a,b,c)[dist.index(min(dist))]
            else:assert mode==0;value=0
            row[i]=(row[i]+value)&255
        rows.extend(row);prior=row
    result=[]
    for i in range(0,len(rows),channels):
        v=rows[i:i+channels]
        if color==6:result.extend(v)
        elif color==2:result.extend(v+[255])
        elif color==0:result.extend(v*3+[255])
        elif color==4:result.extend([v[0]]*3+[v[1]])
        else:result.extend(palette[v[0]]+(alpha[v[0]] if v[0]<len(alpha) else 255,))
    return w,h,bytes(result)


def subblocks(data):
    return b''.join(bytes([len(data[i:i+255])])+data[i:i+255] for i in range(0,len(data),255))+b'\0'


def literal_lzw(indices):
    # Reset before every literal; all codes are three bits. The fixture writer
    # intentionally avoids sharing the decoder's dictionary-growth algorithm.
    codes=[v for pixel in indices for v in (4,pixel)]+[5];bits=0;count=0;out=bytearray()
    for code in codes:
        bits|=code<<count;count+=3
        while count>=8:out.append(bits&255);bits>>=8;count-=8
    if count:out.append(bits)
    return bytes(out)


def gif_fixture(width,height,frames,loop=None):
    palette=bytes([0,0,0,255,0,0,0,255,0,0,0,255])
    out=bytearray(b'GIF89a'+struct.pack('<HHBBB',width,height,0x81,0,0)+palette)
    if loop is not None:out+=b'!\xff\x0bNETSCAPE2.0\x03\x01'+struct.pack('<H',loop)+b'\0'
    for f in frames:
        disposal=f.get('disposal',1);transparent=f.get('transparent')
        out+=b'!\xf9\x04'+bytes([(disposal<<2)|(transparent is not None)])+struct.pack('<H',f.get('delay',0))+bytes([transparent or 0,0])
        if f.get('plain_text'):
            out+=b'!\x01\x0c'+struct.pack('<HHHHBBBB',0,0,1,1,1,1,1,0)+b'\0'
        x,y,w,h=f['rect'];flags=(0x81 if 'palette' in f else 0)|(0x40 if f.get('interlace') else 0)
        out+=b','+struct.pack('<HHHHB',x,y,w,h,flags)
        if 'palette' in f:out+=bytes(f['palette'])
        indices=f['indices']
        if f.get('interlace'):indices=[indices[y*w+x] for first,step in [(0,8),(4,8),(2,4),(1,2)] for y in range(first,h,step) for x in range(w)]
        out+=b'\x02'+subblocks(literal_lzw(indices))
    return bytes(out)+b';'


def lzw_decode(data,minimum):
    clear=1<<minimum;stop=clear+1;table={i:bytes([i]) for i in range(clear)};size=minimum+1;next_code=stop+1;position=0;previous=None;out=bytearray();ended=False
    while position+size<=len(data)*8:
        code=sum(((data[(position+i)//8]>>((position+i)%8))&1)<<i for i in range(size));position+=size
        if code==clear:table={i:bytes([i]) for i in range(clear)};size=minimum+1;next_code=stop+1;previous=None;continue
        if code==stop:ended=True;break
        if code in table:value=table[code]
        else:assert previous is not None and code==next_code;value=previous+previous[:1]
        out+=value
        if previous is not None and next_code<4096:
            table[next_code]=previous+value[:1];next_code+=1
            if next_code==(1<<size) and size<12:size+=1
        previous=value
    assert ended,'Missing LZW end code'
    return out


def read_gif(path):
    raw=path.read_bytes() if isinstance(path,Path) else path
    assert raw[:6] in (b'GIF87a',b'GIF89a');w,h,flags,bg,_=struct.unpack_from('<HHBBB',raw,6);pos=13
    def palette_at(count):
        nonlocal pos
        p=[tuple(raw[i:i+3]) for i in range(pos,pos+count*3,3)];pos+=count*3;return p
    global_palette=palette_at(2**((flags&7)+1)) if flags&128 else None
    def blocks():
        nonlocal pos
        output=bytearray()
        while True:
            size=raw[pos];pos+=1
            if not size:return bytes(output)
            assert pos+size<=len(raw);output+=raw[pos:pos+size];pos+=size
    canvas=bytearray(w*h*4);gce=None;frames=[];loop=None;timestamp=0;trailer=False
    while pos<len(raw):
        tag=raw[pos];pos+=1
        if tag==0x3b:trailer=True;break
        if tag==0x21:
            label=raw[pos];pos+=1
            if label==0xf9:
                assert raw[pos]==4;packed,delay,transparent=struct.unpack_from('<BHB',raw,pos+1);pos+=5;assert raw[pos]==0;pos+=1;gce=(packed>>2&7,delay,transparent if packed&1 else None)
            else:
                payload=blocks()
                if label==0xff and payload[:11] in (b'NETSCAPE2.0',b'ANIMEXTS1.0') and len(payload)>=14:loop=struct.unpack_from('<H',payload,12)[0]
                if label==0x01:gce=None
            continue
        assert tag==0x2c,(tag,pos)
        x,y,fw,fh,packed=struct.unpack_from('<HHHHB',raw,pos);pos+=9;assert x+fw<=w and y+fh<=h
        palette=palette_at(2**((packed&7)+1)) if packed&128 else global_palette;assert palette
        minimum=raw[pos];pos+=1;indices=lzw_decode(blocks(),minimum);assert len(indices)==fw*fh
        if packed&64:
            reordered=bytearray(len(indices));cursor=0
            for first,step in [(0,8),(4,8),(2,4),(1,2)]:
                for row in range(first,fh,step):reordered[row*fw:(row+1)*fw]=indices[cursor:cursor+fw];cursor+=fw
            indices=reordered
        disposal,delay,transparent=gce or (0,0,None);gce=None;assert disposal<=3
        previous=canvas[:]
        for row in range(fh):
            for col in range(fw):
                index=indices[row*fw+col]
                if index!=transparent:
                    offset=((y+row)*w+x+col)*4;canvas[offset:offset+4]=bytes(palette[index]+(255,))
        frames.append({'index':len(frames),'delay_cs':delay,'timestamp_cs':timestamp,'left':x,'top':y,'width':fw,'height':fh,'disposal':disposal,'rgba':bytes(canvas)})
        timestamp+=delay
        if disposal==2:
            for row in range(fh):start=((y+row)*w+x)*4;canvas[start:start+fw*4]=bytes(fw*4)
        if disposal==3:canvas=previous
    assert trailer and frames
    return {'width':w,'height':h,'loop_count':loop,'duration_cs':timestamp,'frames':frames}


def composition_fixture():
    red=(255,0,0,255);green=(0,255,0,255);blue=(0,0,255,255);yellow=(255,255,0,255);black=(0,0,0,255);clear=(0,0,0,0)
    a=[red]*16;b=a.copy()
    for i in (5,6,9,10):b[i]=green
    c=a.copy();c[0]=blue
    d=[clear,red,red,red,green,red,green,green,blue,blue,red,blue,red,red,red,red]
    e=d.copy()
    for i in (3,7,11,15):e[i]=yellow
    f=e.copy();f[0]=black
    specs=[{'rect':(0,0,4,4),'indices':[1]*16,'delay':3},
           {'rect':(1,1,2,2),'indices':[2]*4,'disposal':3,'delay':0},
           {'rect':(0,0,1,1),'indices':[3],'disposal':2,'delay':1},
           {'rect':(0,0,4,4),'indices':[0,1,1,1,2,0,2,2,3,3,0,3,1,1,1,0],'transparent':0,'interlace':True,'delay':4},
           {'rect':(3,0,1,4),'indices':[1]*4,'palette':[0,0,0,255,255,0,0,255,255,255,0,255],'delay':2},
           {'rect':(3,0,1,4),'indices':[1]*4,'palette':[0,0,0,255,255,0,0,255,255,255,0,255],'delay':0},
           {'rect':(0,0,1,1),'indices':[0],'transparent':0,'plain_text':True,'disposal':3,'delay':25}]
    expected=[bytes(v for pixel in frame for v in pixel) for frame in (a,b,c,d,e,e,f)]
    return gif_fixture(4,4,specs,loop=2),expected


def synthetic_rgb_profile(linear=False):
    """Original ICC v4 display profile: D50-adapted sRGB primaries and explicit TRCs."""
    fixed=lambda value:struct.pack('>i',round(value*65536))
    xyz=lambda v:b'XYZ '+bytes(4)+b''.join(fixed(x) for x in v)
    curve=b'para'+bytes(4)+struct.pack('>HH',0 if linear else 4,0)+b''.join(fixed(x) for x in ((1.0,) if linear else (2.4,1/1.055,.055/1.055,1/12.92,.04045,0,0)))
    desc='Original synthetic linear sRGB QA' if linear else 'Original synthetic sRGB QA'
    description=desc.encode('utf-16-be');mluc=b'mluc'+bytes(4)+struct.pack('>II',1,12)+b'enUS'+struct.pack('>II',len(description),28)+description
    tags=[(b'desc',mluc),(b'cprt',mluc),(b'wtpt',xyz((.96422,1,.82521))),(b'rXYZ',xyz((.4360747,.2225045,.0139322))),(b'gXYZ',xyz((.3850649,.7168786,.0971045))),(b'bXYZ',xyz((.1430804,.0606169,.7141733))),(b'rTRC',curve),(b'gTRC',curve),(b'bTRC',curve)]
    header=bytearray(128);header[4:8]=b'QA  ';header[8:12]=struct.pack('>I',0x04300000);header[12:24]=b'mntrRGB XYZ ';header[24:36]=struct.pack('>6H',2026,12,11,0,0,0);header[36:40]=b'acsp';header[40:44]=b'APPL';header[68:80]=b''.join(fixed(v) for v in (.96422,1,.82521));header[80:84]=b'QA  '
    table=bytearray(struct.pack('>I',len(tags)));payload=bytearray();offset=128+4+12*len(tags)
    for name,data in tags:
        table+=name+struct.pack('>II',offset+len(payload),len(data));payload+=data+bytes((-len(data))%4)
    result=header+table+payload;result[:4]=struct.pack('>I',len(result));return bytes(result)


def fixtures(directory):
    directory.mkdir();paths={};expect={}
    def put(name,extension,content):paths[name]=directory/(name+extension);paths[name].write_bytes(content)
    raw,expected=composition_fixture();put('composite','.gif',raw);expect['composite']=expected
    # A hand-authored expected canvas validates our parser before testing Rust.
    parsed=read_gif(raw);assert [f['rgba'] for f in parsed['frames']]==expected and parsed['duration_cs']==10
    put('missing-trailer','.gif',raw[:-1]);put('truncated','.gif',raw[:-5]);
    put('short-lzw','.gif',gif_fixture(2,2,[{'rect':(0,0,2,2),'indices':[1]}]));put('empty','.gif',gif_fixture(1,1,[]));put('bad-disposal','.gif',gif_fixture(1,1,[{'rect':(0,0,1,1),'indices':[1],'disposal':4}]))
    put('bad-rect','.gif',gif_fixture(1,1,[{'rect':(1,0,1,1),'indices':[1]}]))
    put('oversize','.gif',gif_fixture(5000,5000,[{'rect':(0,0,1,1),'indices':[1]}]))
    put('many-frames','.gif',gif_fixture(1,1,[{'rect':(0,0,1,1),'indices':[i%3+1],'delay':1} for i in range(1001)]))
    for name,w,h,color in [('red',4,2,(255,0,0,255)),('blue',2,4,(0,0,255,255)),('alpha',4,4,(220,140,60,128)),('clear',4,4,(255,20,230,0))]:
        put(name,'.png',png_bytes(w,h,bytes(color)*(w*h)))
    for name,linear in [('icc-srgb',False),('icc-linear',True)]:
        normal=png_bytes(4,4,bytes([64,128,192,255])*16)
        put(name,'.png',normal[:33]+chunk(b'iCCP',b'Original QA profile\0\0'+zlib.compress(synthetic_rgb_profile(linear)))+normal[33:])
    if os.name=='posix':
        paths['fifo']=directory/'owned-input.fifo';os.mkfifo(paths['fifo'],0o600)
    # Asymmetric left/right and top/bottom bands make fit/fill and orientation observable.
    pixels=bytes(v for y in range(4) for x in range(8) for v in ((255,0,0,255) if x<4 else (0,0,255,255)))
    put('bands','.png',png_bytes(8,4,pixels))
    jpeg=directory/'orientation.jpg';helpers.ffmpeg('-i',paths['bands'],'-pix_fmt','yuvj444p','-q:v','1',jpeg)
    tiff=b'II\x2a\0\x08\0\0\0'+struct.pack('<H',1)+struct.pack('<HHI',0x112,3,1)+struct.pack('<H',6)+b'\0\0'+b'\0'*4
    encoded=jpeg.read_bytes();jpeg.write_bytes(encoded[:2]+b'\xff\xe1'+struct.pack('>H',len(tiff)+8)+b'Exif\0\0'+tiff+encoded[2:]);paths['orientation']=jpeg
    colors=[(240,20,20),(20,230,20),(20,20,230),(230,220,20),(220,20,220),(20,220,220),(220,120,20),(100,40,200)]
    rawpath=directory/'video.rgb';rawpath.write_bytes(bytes(channel for color in colors for y in range(12) for x in range(16) for channel in ((250,250,250) if x<4 and y<3 else (10,10,10) if x>=12 and y>=9 else color)))
    base=directory/'video.mp4';helpers.ffmpeg('-f','rawvideo','-pixel_format','rgb24','-video_size','16x12','-framerate','4','-i',rawpath,'-c:v','libx264','-preset','ultrafast','-crf','0','-pix_fmt','yuv444p',base);rawpath.unlink();paths['video']=base
    paths['sar']=directory/'sar.mp4';helpers.ffmpeg('-i',base,'-vf','setsar=2','-c:v','libx264','-preset','ultrafast','-crf','0','-pix_fmt','yuv444p',paths['sar'])
    paths['rotated']=directory/'rotated.mp4';helpers.ffmpeg('-display_rotation','90','-i',base,'-c','copy',paths['rotated'])
    paths['offset']=directory/'offset.mov';helpers.ffmpeg('-copyts','-itsoffset','5','-i',base,'-c','copy','-avoid_negative_ts','disabled',paths['offset'])
    paths['vfr']=directory/'vfr.mp4';helpers.ffmpeg('-i',base,'-vf',"select='lt(n,4)',setpts='if(eq(N,0),0,if(eq(N,1),0.25,if(eq(N,2),0.75,1.5)))/TB'",'-fps_mode','vfr','-c:v','libx264','-preset','ultrafast','-crf','0','-pix_fmt','yuv444p',paths['vfr'])
    for name in ['video','sar','rotated','offset','vfr']:
        data=helpers.ffprobe(paths[name]);video=next(s for s in data['streams'] if s['codec_type']=='video')
        timing=json.loads(subprocess.check_output([helpers.executable('ffprobe'),'-v','error','-select_streams','v:0','-show_frames','-show_entries','frame=best_effort_timestamp_time','-of','json',str(paths[name])],timeout=20))
        origin=float(video.get('start_time',0));pts=[float(f['best_effort_timestamp_time'])-origin for f in timing['frames']]
        assert pts[0]==0 and pts==sorted(pts)
        expect[name]={'pts':pts,'colors':colors[:len(pts)],'duration':float(video.get('duration',data['format']['duration'])),'width':video['width'],'height':video['height']}
    assert expect['offset']['pts']==expect['video']['pts']
    assert expect['vfr']['pts']==[0,.25,.75,1.5]
    expect['source_hashes']={name:helpers.digest(path) for name,path in paths.items() if path.is_file()}
    return paths,expect


def jobs(paths,out):
    plan=[]
    def add(name,tool,source_names,options=None,action='export',extension=None,**extra):
        ext=extension or ('json' if action in ('preview','summary','inspect') else ('zip' if tool=='gif-extract' and (options or {}).get('mode','all')=='all' else 'png' if tool=='gif-extract' else 'gif'))
        plan.append({'id':name,'tool':tool,'sources':[str(paths[n]) for n in source_names],'output':str(out/(name+'.'+ext)),'gif_options':options or {},'action':action,**extra})
    add('extract-info','gif-extract',['composite'],action='inspect')
    add('extract-all','gif-extract',['composite'])
    add('extract-preview','gif-extract',['composite'],action='preview')
    for index in range(7):add('extract-'+str(index),'gif-extract',['composite'],{'mode':'current','index':index})
    add('extract-preview-current','gif-extract',['composite'],{'mode':'current','index':5},action='preview')
    for name in ['missing-trailer','truncated','short-lzw','empty','bad-disposal','bad-rect','oversize','many-frames']:
        add('invalid-'+name,'gif-extract',[name],error=True)
    add('invalid-frame-index','gif-extract',['composite'],{'mode':'current','index':7},error=True)
    add('invalid-current-tail','gif-extract',['missing-trailer'],{'mode':'current','index':0},error=True)
    for name,inputs,options in [
        ('ordered',['red','blue','red'],{'width':4,'height':4,'delay_ms':130}),
        ('fit',['bands'],{'width':4,'height':4,'fit':'fit'}),
        ('fill',['bands'],{'width':4,'height':4,'fit':'fill'}),
        ('alpha',['alpha'],{'background':[20,40,60]}),
        ('clear',['clear'],{'background':[20,40,60]}),
        ('orientation',['orientation'],{}),
        ('icc-srgb',['icc-srgb'],{}),('icc-linear',['icc-linear'],{}),
        ('once',['red','red'],{'loop_forever':False,'delay_ms':20}),
        ('max-delay',['blue'],{'delay_ms':10000}),
        ('best',['red'],{'quality':'best'}),
        ('fast',['blue'],{'quality':'fast'}),
    ]:
        add('images-'+name,'gif-images',inputs,options)
    add('images-preview','gif-images',['red','blue','red'],{'width':4,'height':4,'delay_ms':130},action='preview')
    add('images-prefix-full','gif-images',['red']*121)
    add('images-prefix-preview','gif-images',['red']*121,action='preview')
    if 'fifo' in paths:add('invalid-fifo','gif-images',['fifo'],action='summary',error=True)
    add('images-summary','gif-images',['red','blue','red'],{'width':4,'height':4,'delay_ms':130},action='summary')
    for name,options in [('width',{'width':4097,'height':4}),('pixels',{'width':3000,'height':3000}),('delay-low',{'delay_ms':10}),('delay-step',{'delay_ms':25}),('delay-high',{'delay_ms':10010})]:
        add('invalid-images-'+name,'gif-images',['red'],options,error=True)
    add('invalid-animated-input','gif-images',['composite'],error=True)
    add('invalid-no-images','gif-images',[],error=True)
    for source in ['video','vfr','sar','rotated','offset']:
        add('video-'+source,'gif-video',[source],{'start':0,'end':1.75,'fps':4})
    add('video-trim','gif-video',['video'],{'start':.125,'end':1.625,'fps':3,'width':13,'loop_forever':False})
    add('video-timing','gif-video',['video'],{'start':0,'end':1,'fps':30})
    add('video-final','gif-video',['vfr'],{'start':1.6,'end':1.74,'fps':20})
    add('video-preview','gif-video',['video'],{'start':.125,'end':1.625,'fps':3,'width':13,'loop_forever':False},action='preview')
    for name,options in [('fps-low',{'fps':0}),('fps-high',{'fps':31}),('negative',{'start':-1}),('inverted',{'start':1,'end':.5}),('past-end',{'end':3}),('tiny-delay',{'start':0,'end':.001}),('width',{'width':4097}),('nan',{'start':'NaN'})]:
        add('invalid-video-'+name,'gif-video',['video'],options,error=True)
    for tool,source in [('gif-extract','composite'),('gif-images','red'),('gif-video','video')]:
        add(tool+'-cancel',tool,[source],cancel=True,error=True)
        add(tool+'-collision',tool,[source],error=True)
        add(tool+'-source-alias',tool,[source],output=str(paths[source]),error=True)
    add('images-mid-cancel','gif-images',['red']*150,{'width':128,'height':128},cancel_after_ms=1,error=True)
    assert len(plan)<=100
    return plan


def assert_rgba(actual,w,h,expected,tolerance=0):
    aw,ah,pixels=actual;assert (aw,ah)==(w,h),((aw,ah),(w,h));assert len(pixels)==len(expected)
    maximum=max(abs(a-b) for a,b in zip(pixels,expected));assert maximum<=tolerance,maximum


def frame_pixel(frame,w,x,y):
    offset=(y*w+x)*4;return tuple(frame['rgba'][offset:offset+4])


def half_up(value):
    value=Fraction(value);return (2*value.numerator+value.denominator)//(2*value.denominator)


def verify(paths,expected,out,plan,outcomes):
    result={r['id']:r['result'] for r in outcomes if r['ok']};by_name={j['id']:j for j in plan};checks=[]
    source=read_gif(paths['composite']);info=result['extract-info']
    for key in ('width','height','loop_count','duration_cs'):assert info[key]==source[key],(key,info)
    assert info['frame_count']==7
    assert [{k:v for k,v in f.items() if k!='rgba'} for f in source['frames']]==info['frames']
    with zipfile.ZipFile(out/'extract-all.zip') as archive:
        expected_names=['manifest.json']+[f'frames/frame-{i+1:06}.png' for i in range(7)]
        assert set(archive.namelist())==set(expected_names) and len(archive.namelist())==8
        assert archive.testzip() is None
        manifest=json.loads(archive.read('manifest.json'))
        assert manifest['version']==1 and manifest['source']=={'filename':paths['composite'].name,'size_bytes':paths['composite'].stat().st_size}
        for key in ('width','height','loop_count'):assert manifest[key]==source[key]
        for index,frame in enumerate(manifest['frames']):
            assert frame['filename']==expected_names[index+1]
            assert {k:v for k,v in frame.items() if k!='filename'}=={k:v for k,v in source['frames'][index].items() if k!='rgba'}
            assert_rgba(read_png(archive.read(frame['filename'])),4,4,expected['composite'][index])
            assert_rgba(read_png(out/f'extract-{index}.png'),4,4,expected['composite'][index])
    checks.append('All seven manually specified composited canvases, exact selected PNGs, ZIP membership/CRC, raw delays/timestamps/disposal/rectangles, finite-loop metadata, duplicate and zero-delay frames, local palettes/interlace and Plain Text control consumption')
    for name in ['ordered','fit','fill','alpha','clear','orientation','icc-srgb','icc-linear','once','max-delay','best','fast']:
        image=read_gif(out/f'images-{name}.gif');job=by_name['images-'+name];opts=job['gif_options'];assert len(image['frames'])==len(job['sources'])
        assert image['loop_count']==(0 if opts.get('loop_forever',True) else None),(name,image['loop_count'])
        assert all(f['delay_cs']==opts.get('delay_ms',100)//10 for f in image['frames'])
        assert all(f['disposal']==1 and f['left']==f['top']==0 and f['width']==image['width'] and f['height']==image['height'] for f in image['frames'])
        assert all(f['rgba'][i]==255 for f in image['frames'] for i in range(3,len(f['rgba']),4)),name
    ordered=read_gif(out/'images-ordered.gif');assert (ordered['width'],ordered['height'])==(4,4)
    for i,color in enumerate([(255,0,0,255),(0,0,255,255),(255,0,0,255)]):assert frame_pixel(ordered['frames'][i],4,1,1)==color
    assert ordered['frames'][0]['rgba']==ordered['frames'][2]['rgba']
    fit=read_gif(out/'images-fit.gif');fill=read_gif(out/'images-fill.gif')
    for x in range(4):assert frame_pixel(fit['frames'][0],4,x,0)==(255,255,255,255) and frame_pixel(fit['frames'][0],4,x,3)==(255,255,255,255)
    for y in range(4):
        assert frame_pixel(fill['frames'][0],4,0,y)[0]>=230 and frame_pixel(fill['frames'][0],4,3,y)[2]>=230
    for name,color in [('alpha',(120,90,60,255)),('clear',(20,40,60,255))]:
        image=read_gif(out/f'images-{name}.gif');assert_rgba((image['width'],image['height'],image['frames'][0]['rgba']),4,4,bytes(color)*16,tolerance=1)
    for name,linear in [('icc-srgb',False),('icc-linear',True)]:
        values=[64,128,192]
        if linear:values=[round(255*(12.92*(v/255) if v/255<=.0031308 else 1.055*(v/255)**(1/2.4)-.055)) for v in values]
        image=read_gif(out/('images-'+name+'.gif'))
        assert_rgba((4,4,image['frames'][0]['rgba']),4,4,bytes(values+[255])*16,tolerance=2)
    oriented=read_gif(out/'images-orientation.gif');assert (oriented['width'],oriented['height'])==(4,8)
    assert frame_pixel(oriented['frames'][0],4,1,1)[0]>220 and frame_pixel(oriented['frames'][0],4,1,6)[2]>220
    checks.append('Ordered stills and duplicates, opaque alpha flattening, exact delay bounds, Once/Forever metadata, all palette qualities, centered Fit/Fill and EXIF orientation')
    for name,job in by_name.items():
        if job['tool']!='gif-video' or job.get('error') or job['action']!='export':continue
        output=read_gif(Path(job['output']));source_name=next(key for key,path in paths.items() if str(path)==job['sources'][0]);source_data=expected[source_name];opts=job['gif_options'];start=Fraction(str(opts.get('start',0)));end=Fraction(str(opts.get('end',source_data['duration'])));fps=opts.get('fps',10);duration=end-start;count=math.ceil(duration*fps)
        assert len(output['frames'])==count,(name,len(output['frames']),count)
        boundaries=[half_up(100*min(Fraction(k,fps),duration)) for k in range(count+1)]
        assert [f['delay_cs'] for f in output['frames']]==[b-a for a,b in zip(boundaries,boundaries[1:])],name
        assert output['duration_cs']==half_up(duration*100)
        width,height=(32,12) if source_name=='sar' else (12,16) if source_name=='rotated' else (16,12)
        ow=opts.get('width',width);oh=half_up(Fraction(height*ow,width));assert (output['width'],output['height'])==(ow,oh),(name,output['width'],output['height'])
        for index,frame in enumerate(output['frames']):
            t=float(start+Fraction(index,fps));source_index=next((i for i,pts in enumerate(source_data['pts']) if pts>=t-1e-6),len(source_data['pts'])-1)
            color=source_data['colors'][source_index];actual=frame_pixel(frame,ow,ow//2,oh//2)[:3]
            assert max(abs(a-b) for a,b in zip(actual,color))<=5,(name,index,t,source_index,actual,color)
        marker_x,marker_y=(max(0,ow//8),max(0,oh-oh//8-1)) if source_name=='rotated' else (max(0,ow//8),max(0,oh//8))
        marker=frame_pixel(output['frames'][0],ow,marker_x,marker_y)[:3]
        assert min(marker)>=220,(name,'oriented corner marker',marker,marker_x,marker_y)
    checks.append('CFR/VFR first-frame-at-or-after sampling, held final fallback, source origin, SAR/rotation dimensions, odd width, explicit trims, exact centisecond cumulative timing and no frame merge')
    for preview_name,full_name in [('extract-preview','extract-all'),('extract-preview-current','extract-5'),('images-preview','images-ordered'),('video-preview','video-trim')]:
        preview=result[preview_name];assert preview['truncated'] is False
        if preview_name.startswith('extract'):
            indices=[5] if preview_name.endswith('current') else list(range(7));pixels=[expected['composite'][i] for i in indices];delays=[source['frames'][i]['delay_cs'] for i in indices];w=h=4
        else:
            full=read_gif(out/(full_name+'.gif'));indices=list(range(len(full['frames'])));pixels=[f['rgba'] for f in full['frames']];delays=[f['delay_cs'] for f in full['frames']];w,h=full['width'],full['height']
        assert [f['index'] for f in preview['frames']]==indices
        assert [f['delay_cs'] for f in preview['frames']]==delays
        for frame,rgba in zip(preview['frames'],pixels):assert_rgba(read_png(Path(frame['png'])),w,h,rgba)
    prefix=result['images-prefix-preview'];full=read_gif(out/'images-prefix-full.gif')
    assert len(full['frames'])==121 and prefix['summary']['frame_count']==121 and prefix['truncated'] is True and len(prefix['frames'])==120
    for i,frame in enumerate(prefix['frames']):
        assert frame['index']==i and frame['delay_cs']==10
        assert_rgba(read_png(Path(frame['png'])),4,2,full['frames'][i]['rgba'])
    summary=result['images-summary'];assert (summary['width'],summary['height'],summary['frame_count'],summary['duration_cs'])==(4,4,3,39)
    checks.append('Every small preview PNG matches the quantized exported frame exactly, preserves raw frame indices/delays and reports no truncation; summary matches decoded output')
    return checks


def main():
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('--binary',type=Path,required=True);parser.add_argument('--output',type=Path,required=True);parser.add_argument('--reserve-gib',type=int,choices=(2,3),default=3);args=parser.parse_args()
    out=args.output.resolve();out.mkdir(parents=True,exist_ok=False);reserve=args.reserve_gib*1024**3;report={'status':'running','scope':__doc__.strip(),'reserve_bytes':reserve,'free_before':shutil.disk_usage(ROOT).free}
    try:
        assert report['free_before']>=reserve+CAP
        paths,expected=fixtures(out/'sources');plan=jobs(paths,out)
        sentinels=[]
        for job in plan:
            if job['id'].endswith('-collision'):
                p=Path(job['output']);p.write_bytes(b'Original synthetic destination must remain unchanged.\n');sentinels.append(p)
        sentinel_hashes={str(p):helpers.digest(p) for p in sentinels}
        request,response=out/'requests.json',out/'responses.json';request.write_text(json.dumps(plan,indent=2,allow_nan=False)+'\n')
        env={**os.environ,'POLYMATH_MEDIA_TOOLS_REQUEST':str(request),'POLYMATH_MEDIA_TOOLS_RESPONSE':str(response)}
        with (out/'exchange.log').open('xb') as log:
            process=subprocess.run([str(args.binary.resolve()),'media_tools_qa_requests','--ignored','--test-threads=1','--nocapture'],env=env,stdout=log,stderr=subprocess.STDOUT,timeout=240)
        assert process.returncode==0,'Typed exchange failed; see exchange.log'
        outcomes=json.loads(response.read_text());assert len(plan)==len(outcomes)
        protected=set(paths.values())|set(sentinels)
        for job,result in zip(plan,outcomes):
            assert result['id']==job['id'] and result['ok']!=job.get('error',False),(job,result)
            if job.get('error') and Path(job['output']) not in protected:assert not Path(job['output']).exists(),job
            if job.get('cancel') or job.get('cancel_after_ms'):assert 'cancel' in result['error'].lower() and result['elapsed_ms']<2000,result
        report['checks']=verify(paths,expected,out,plan,outcomes)
        assert expected['source_hashes']=={name:helpers.digest(path) for name,path in paths.items() if path.is_file()}
        assert sentinel_hashes=={str(p):helpers.digest(p) for p in sentinels}
        assert not [p for p in out.rglob('*') if p.is_dir() and p.name.startswith('.polymath')]
        assert sum(p.stat().st_size for p in out.rglob('*') if p.is_file())<=CAP
        assert shutil.disk_usage(ROOT).free>=reserve
        report.update(status='passed',jobs=len(plan),successes=sum(r['ok'] for r in outcomes),expected_errors=sum(not r['ok'] for r in outcomes),source_hashes=expected['source_hashes'])
        report['checks'].append('Invalid/truncated/out-of-range inputs, occupied destinations/source aliases and cancellation reject without partial publication; source/sentinel hashes preserved and staging cleaned')
    except Exception as error:report.update(status='failed',error=f'{type(error).__name__}: {error}',traceback=traceback.format_exc())
    finally:
        report['free_after']=shutil.disk_usage(ROOT).free
        report['evidence']=[{'path':str(p.relative_to(out)),'bytes':p.stat().st_size,'sha256':helpers.digest(p)} for p in out.rglob('*') if p.is_file()]
        destination=out/'gif-oracle-report.json';destination.write_text(json.dumps(report,indent=2)+'\n');print(json.dumps({'status':report['status'],'report':str(destination),'error':report.get('error')}))
    return 0 if report['status']=='passed' else 1

if __name__=='__main__':raise SystemExit(main())
