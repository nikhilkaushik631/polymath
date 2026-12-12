"""Independent icon container/pixel checks; never imports a Polymath renderer.

Only PNG-backed ICO output and the frozen bounded ZIP export layouts are in scope.
Glyph identity is explicitly pending unless an independent pixel oracle is supplied.
"""
import argparse
import base64
import hashlib
import io
import json
import stat
import struct
import zipfile
import zlib
from html.parser import HTMLParser
from pathlib import Path, PurePosixPath

MAX_OUTPUT_BYTES = 32 * 1024 * 1024
MAX_ENTRY_BYTES = 8 * 1024 * 1024
MAX_EXPANDED_BYTES = 32 * 1024 * 1024
MAX_ENTRIES = 32
MAX_CENTRAL_BYTES = 64 * 1024
MAX_TEXT_BYTES = 64 * 1024
MAX_EDGE = 1024
MAX_PIXELS = MAX_EDGE ** 2
SIZES = [16, 24, 32, 48, 64, 128, 256]
FAVICON_MEMBERS = {
    'favicon.ico': {'frames': [16, 32, 48]},
    **{f'favicon-{n}x{n}.png': {'size': [n, n]} for n in [16, 32, 48]},
    'apple-touch-icon.png': {'size': [180, 180], 'opaque': True},
    'android-chrome-192x192.png': {'size': [192, 192]},
    'android-chrome-512x512.png': {'size': [512, 512]},
    'maskable-512x512.png': {'size': [512, 512], 'opaque': True},
    'site.webmanifest': {'type': 'JSON'}, 'favicon-snippet.html': {'type': 'HTML'},
}
ICON_REFS = ['/android-chrome-192x192.png', '/android-chrome-512x512.png', '/maskable-512x512.png']
HTML_LINKS = [
    {'rel': 'icon', 'href': '/favicon.ico', 'sizes': '48x48'},
    {'rel': 'icon', 'type': 'image/png', 'sizes': '32x32', 'href': '/favicon-32x32.png'},
    {'rel': 'icon', 'type': 'image/png', 'sizes': '16x16', 'href': '/favicon-16x16.png'},
    {'rel': 'apple-touch-icon', 'href': '/apple-touch-icon.png'},
    {'rel': 'manifest', 'href': '/site.webmanifest'},
]


def require(value, message):
    if not value:
        raise ValueError('Icon check: ' + message)


def decode_png(raw, dimensions):
    """CRC/framing checks plus full independent Pillow decode before pixel tests."""
    require(type(raw) is bytes and len(raw) <= MAX_ENTRY_BYTES, 'PNG byte budget')
    require(raw.startswith(b'\x89PNG\r\n\x1a\n'), 'PNG signature')
    width, height = dimensions
    require(type(width) is int and type(height) is int and 1 <= width <= MAX_EDGE
            and 1 <= height <= MAX_EDGE and width * height <= MAX_PIXELS, 'PNG dimension budget')
    offset, count, ended, saw_data = 8, 0, False, False
    while offset < len(raw):
        require(not ended and offset + 12 <= len(raw), 'PNG trailing/truncated framing')
        length = struct.unpack_from('!I', raw, offset)[0]
        kind = raw[offset + 4:offset + 8]
        end = offset + length + 12
        require(end <= len(raw), 'PNG truncated chunk')
        data = raw[offset + 8:end - 4]
        require(zlib.crc32(kind + data) & 0xffffffff == struct.unpack_from('!I', raw, end - 4)[0], 'PNG CRC')
        count += 1
        require(count <= 4096, 'PNG chunk budget')
        if count == 1:
            require(kind == b'IHDR' and length == 13, 'PNG first IHDR')
            require(struct.unpack_from('!II', data) == (width, height), 'PNG dimensions differ from expected')
        else:
            require(kind != b'IHDR', 'duplicate PNG IHDR')
        require(kind not in [b'acTL', b'fcTL', b'fdAT'], 'unexpected animated PNG')
        if kind == b'IDAT':
            saw_data = True
        if kind == b'IEND':
            require(length == 0 and saw_data, 'PNG IEND/image data')
            ended = True
        offset = end
    require(ended, 'PNG missing IEND')
    try:
        from PIL import Image
        with Image.open(io.BytesIO(raw)) as image:
            require(image.format == 'PNG' and image.size == (width, height), 'decoded PNG format/dimensions')
            require(getattr(image, 'n_frames', 1) == 1, 'PNG frame count')
            image.load()
            return image.convert('RGBA')
    except (ImportError, OSError, SyntaxError) as error:
        raise ValueError('Icon check: full Pillow PNG decode failed') from error


def check_pixels(image, expected, label):
    width, height = image.size
    if 'uniformRgba' in expected:
        rgba = bytes(expected['uniformRgba'])
        require(len(rgba) == 4, 'uniform RGBA fixture')
        row = rgba * width
        for y in range(height):
            with image.crop((0, y, width, y + 1)) as line:
                require(line.tobytes() == row, label + ' uniform pixels')
    if expected.get('opaque'):
        require(image.getchannel('A').getextrema() == (255, 255), label + ' must be fully opaque')
    for sample in expected.get('samples', []):
        x, y = sample['xy']
        require(0 <= x < width and 0 <= y < height, 'sample fixture bounds')
        require(list(image.getpixel((x, y))) == sample['rgba'], label + ' literal pixel sample')


def check_ico(raw, expected):
    require(type(raw) is bytes and 6 <= len(raw) <= MAX_ENTRY_BYTES, 'ICO byte budget/header')
    reserved, kind, count = struct.unpack_from('<HHH', raw)
    sizes = expected['frames']
    require(sizes == sorted(set(sizes)) and all(n in SIZES for n in sizes), 'ICO fixture sizes')
    require(reserved == 0 and kind == 1 and count == len(sizes) and 1 <= count <= 7, 'ICO header/count')
    cursor = 6 + 16 * count
    require(cursor <= len(raw), 'ICO directory truncated')
    frames = []
    for index, size in enumerate(sizes):
        w, h, colors, unused, planes, bpp, length, offset = struct.unpack_from('<BBBBHHII', raw, 6 + 16 * index)
        require((w or 256, h or 256) == (size, size), 'ICO frame dimensions/order')
        require(colors == 0 and unused == 0 and planes == 1 and bpp == 32, 'ICO directory planes/bpp/reserved')
        require(offset == cursor and 0 < length <= MAX_ENTRY_BYTES and offset + length <= len(raw), 'ICO frame offsets/lengths')
        image = decode_png(raw[offset:offset + length], (size, size))
        try:
            checks = {}
            if 'eachFrameRgba' in expected:
                checks['uniformRgba'] = expected['eachFrameRgba']
            if size == 32:
                checks['samples'] = expected.get('frame32Samples', [])
            check_pixels(image, checks, f'ICO {size}')
        finally:
            image.close()
        frames.append(size)
        cursor += length
    require(cursor == len(raw), 'ICO trailing bytes')
    return {'frames': frames, 'pngFramesFullyDecoded': len(frames)}


def _zip_preflight(raw):
    require(type(raw) is bytes and 22 <= len(raw) <= MAX_OUTPUT_BYTES, 'ZIP byte budget')
    offset = raw.rfind(b'PK\x05\x06', max(0, len(raw) - 65557))
    require(offset >= 0 and offset + 22 <= len(raw), 'ZIP end record')
    disk, central_disk, entries_disk, count, central_bytes, central_offset, comment = struct.unpack_from('<HHHHIIH', raw, offset + 4)
    require(offset + 22 + comment == len(raw), 'ZIP trailing/end record bytes')
    require(disk == central_disk == 0 and entries_disk == count and 0 < count <= MAX_ENTRIES, 'ZIP disk/count budget')
    require(central_bytes <= MAX_CENTRAL_BYTES and central_offset + central_bytes == offset, 'ZIP central bounds/unsupported ZIP64')
    # Bound central records before zipfile constructs Python entry objects.
    cursor = central_offset
    for _ in range(count):
        require(cursor + 46 <= offset and raw[cursor:cursor + 4] == b'PK\x01\x02', 'ZIP central record')
        name_len, extra_len, comment_len = struct.unpack_from('<HHH', raw, cursor + 28)
        cursor += 46 + name_len + extra_len + comment_len
        require(cursor <= offset, 'ZIP central variable fields')
    require(cursor == offset, 'ZIP central count/length mismatch')
    return count


def read_zip(raw, names):
    count = _zip_preflight(raw)
    try:
        with zipfile.ZipFile(io.BytesIO(raw)) as archive:
            infos = archive.infolist()
            actual_names = [item.filename for item in infos]
            require(len(infos) == count and len(set(actual_names)) == len(actual_names), 'ZIP duplicate members')
            require(set(actual_names) == set(names), 'ZIP exact member paths')
            total = 0
            output = {}
            for info in infos:
                path = PurePosixPath(info.filename)
                require(not path.is_absolute() and '\\' not in info.filename and '..' not in path.parts
                        and str(path) == info.filename and not info.is_dir(), 'unsafe ZIP member name')
                mode = info.external_attr >> 16
                require(stat.S_IFMT(mode) in (0, stat.S_IFREG), 'ZIP special/link member')
                require(not info.flag_bits & 1 and info.compress_type in (zipfile.ZIP_STORED, zipfile.ZIP_DEFLATED), 'ZIP encryption/compression')
                require(0 <= info.file_size <= MAX_ENTRY_BYTES, 'ZIP entry expansion budget')
                total += info.file_size
                require(total <= MAX_EXPANDED_BYTES, 'ZIP aggregate expansion budget')
                with archive.open(info) as stream:
                    value = stream.read(MAX_ENTRY_BYTES + 1)
                    require(len(value) == info.file_size and len(value) <= MAX_ENTRY_BYTES and not stream.read(1), 'ZIP exact decompressed size')
                # Reading to EOF verifies zipfile's CRC. Explicit calculation also
                # makes this assertion independent of a future read-path change.
                require(zlib.crc32(value) & 0xffffffff == info.CRC, 'ZIP member CRC')
                output[info.filename] = value
            return output
    except (zipfile.BadZipFile, RuntimeError, NotImplementedError, EOFError, zlib.error) as error:
        raise ValueError('Icon check: ZIP parsing/decompression failed') from error


def unique_object(pairs):
    result = {}
    for key, value in pairs:
        require(key not in result, 'duplicate JSON manifest key')
        result[key] = value
    return result


def text(raw, label):
    require(len(raw) <= MAX_TEXT_BYTES, label + ' text budget')
    try:
        return raw.decode('utf-8')
    except UnicodeError as error:
        raise ValueError('Icon check: ' + label + ' must be UTF-8') from error


class Links(HTMLParser):
    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.links = []

    def handle_starttag(self, tag, attrs):
        require(tag == 'link', 'unexpected HTML snippet element')
        require(len(dict(attrs)) == len(attrs), 'duplicate HTML attribute')
        self.links.append(dict(attrs))

    handle_startendtag = handle_starttag

    def handle_endtag(self, tag):
        require(False, 'unexpected closing HTML snippet tag')

    def handle_data(self, data):
        require(not data.strip(), 'unexpected HTML snippet text')

    def handle_decl(self, decl):
        require(False, 'unexpected HTML declaration')

    def handle_comment(self, data):
        require(False, 'unexpected HTML comment')


def check_web_metadata(members, expected, options):
    try:
        manifest = json.loads(text(members['site.webmanifest'], 'manifest'), object_pairs_hook=unique_object)
    except (json.JSONDecodeError, RecursionError) as error:
        raise ValueError('Icon check: invalid manifest JSON') from error
    require(isinstance(manifest, dict), 'manifest object')
    baseline = expected.get('manifest', {'name': options.get('siteName', 'My site'),
        'short_name': options.get('siteName', 'My site'), 'display': 'standalone',
        'theme_color': options.get('background', '#FFD84D'), 'background_color': options.get('background', '#FFD84D')})
    for key, value in baseline.items():
        require(manifest.get(key) == value, 'manifest ' + key)
    icons = manifest.get('icons')
    require(isinstance(icons, list) and len(icons) == 3 and all(isinstance(item, dict) for item in icons), 'manifest icon entries')
    refs = expected.get('manifestIconSources', ICON_REFS)
    require([item.get('src') for item in icons] == refs, 'manifest icon paths/order')
    for icon, size, purpose in zip(icons, [192, 512, 512], [None, None, 'maskable']):
        require(icon.get('sizes') == f'{size}x{size}' and icon.get('type') == 'image/png', 'manifest icon size/type')
        require(icon.get('purpose') == purpose and icon['src'][1:] in members, 'manifest purpose/reference')
    parser = Links()
    parser.feed(text(members['favicon-snippet.html'], 'HTML'))
    parser.close()
    require(parser.links == HTML_LINKS, 'HTML installation links')
    require(all(link['href'][1:] in members for link in parser.links), 'HTML unresolved output reference')


def check_icon_output(raw: bytes, case: dict):
    """Return scoped evidence; failed assertions raise ValueError.

    Text/emoji glyph correctness cannot be inferred merely from a nonblank icon.
    Those cases return acceptanceComplete=False until their independent oracle exists.
    """
    require(isinstance(case, dict) and isinstance(case.get('expected'), dict), 'case schema')
    expected, options = case['expected'], case.get('options', {})
    route = case.get('id')
    report = {'case': case.get('name'), 'outputBytes': len(raw), 'sha256': hashlib.sha256(raw).hexdigest(),
              'checksPassed': False, 'acceptanceComplete': False, 'pending': []}
    if route == 'image-to-ico':
        ico_expected = dict(expected)
        ico_expected.setdefault('frames', options.get('sizes', [16, 32, 48]))
        report.update(check_ico(raw, ico_expected))
    else:
        require(route in ('favicon-generator', 'text-favicon', 'app-icon-generator'), 'unsupported route')
        specs = expected.get('archiveMembers')
        if specs is None and route == 'text-favicon':
            specs = FAVICON_MEMBERS
        require(isinstance(specs, dict), 'archive fixture member map required')
        members = read_zip(raw, specs)
        report.update({'members': list(members), 'pngsFullyDecoded': 0, 'icoFramesFullyDecoded': 0})
        for name, spec in specs.items():
            if 'frames' in spec:
                result = check_ico(members[name], spec)
                report['icoFramesFullyDecoded'] += result['pngFramesFullyDecoded']
            elif 'size' in spec:
                image = decode_png(members[name], tuple(spec['size']))
                try:
                    check_pixels(image, spec, name)
                    if case.get('source') == 'red-blue-8x4' and options.get('shape') == 'Square' and options.get('paddingPercent') == 0:
                        w, h = image.size
                        require(image.getpixel((w // 4, h // 2)) == (255, 0, 0, 255)
                                and image.getpixel((3 * w // 4, h // 2)) == (0, 0, 255, 255), name + ' synthetic source interior pixels')
                        if not spec.get('opaque') and not options.get('fillBackground', False):
                            require(image.getpixel((w // 2, 0))[3] == 0, name + ' contain padding alpha')
                    if name.startswith('ios/') and 'iosBlankCorners' in expected:
                        require(list(image.getpixel((0, 0))) == expected['iosBlankCorners'], 'iOS opaque corner color')
                    if expected.get('hasVisibleForeground') and name == 'favicon-32x32.png':
                        # The frozen Latin case uses solid known yellow/near-black.
                        require(any(a > 0 and r < 80 and g < 80 and b < 80 for r, g, b, a in [image.getpixel((x, y)) for y in range(image.height) for x in range(image.width)]), 'missing dark foreground')
                    report['pngsFullyDecoded'] += 1
                finally:
                    image.close()
        if route != 'app-icon-generator':
            check_web_metadata(members, expected, options)
        if 'memberCount' in expected:
            require(len(members) == expected['memberCount'], 'archive member count')
        if route == 'text-favicon' or isinstance(case.get('source'), dict) and 'text' in case['source']:
            report['pending'].append('Independent shaped-glyph identity, cluster preservation and offline font evidence; nonblank pixels are insufficient.')
    report['checksPassed'] = True
    report['acceptanceComplete'] = not report['pending']
    return report


# Promoted from independently authored icon container and host API checkers.
# Original fixture bytes are retained in tests/fixtures/icon-tools.
# No application or renderer module is imported.
ROOT = Path(__file__).resolve().parent


def require(ok,message):
    if not ok:raise ValueError(message)


def decode64(value,limit):
    require(isinstance(value,str) and len(value)<=4*((limit+2)//3),'Base64 size/type')
    try:raw=base64.b64decode(value,validate=True)
    except Exception as error:raise ValueError('Invalid Base64') from error
    require(len(raw)<=limit and base64.b64encode(raw).decode()==value,'Noncanonical Base64/budget')
    return raw


def expected_entries(case):
    route=case['route'];expected=case['expected'];options=expected['options']
    if route=='image-to-ico':return [{'path':'favicon.ico','kind':'Ico','edge':max(options['sizes']) if options['sizes'] else None,'variant':'Ordinary'}]
    specs=expected.get('package',{}).get('expected',{}).get('archiveMembers',FAVICON_MEMBERS)
    entries=[]
    for path,spec in specs.items():
        if 'frames' in spec:kind,edge='Ico',max(spec['frames'])
        elif 'size' in spec:kind,edge='Png',spec['size'][0]
        else:kind,edge=('Manifest' if path.endswith('.webmanifest') else 'Html'),None
        variant='Maskable' if path=='maskable-512x512.png' else ('Opaque' if path.startswith('ios/') or path=='apple-touch-icon.png' else 'Ordinary')
        entries.append({'path':path,'kind':kind,'edge':edge,'variant':variant})
    return entries


def check_one(actual,case):
    require(isinstance(actual,dict) and actual.get('name')==case['name'],'Response identity')
    expected=case['expected'];require(type(actual.get('ok')) is bool and actual['ok']==expected['ok'],'Unexpected success/rejection')
    if not expected['ok']:
        error=actual.get('error');require(isinstance(error,dict),'Explicit error object required')
        require(isinstance(error.get('class'),str) and 0<len(error['class'])<=128,'Bounded nonempty error class')
        require(isinstance(error.get('message'),str) and 0<len(error['message'])<=4096,'Bounded nonempty error message')
        require(not any(k in actual for k in ['result','preview','artifact','rgbaBase64']),'Failure must not return fabricated output')
        return {'name':case['name'],'passed':True,'rejectionClass':error['class']}
    result=actual.get('result');require(isinstance(result,dict),'Result object required')
    require(len(json.dumps(result,ensure_ascii=False,separators=(',',':')).encode())<=4*1024**2,'Result exceeds 4 MiB')
    require(all(k in result for k in ['route','options','entries','preview','manifest','snippet','notes','artifact']),'Missing result field')
    require(result['route']==case['route'] and result['options']==expected['options'],'Route/options mismatch')
    require(result['entries']==expected_entries(case),'Entries differ from independent route/path/dimension/variant contract')
    require(isinstance(result['notes'],list) and len(result['notes'])<=64 and all(isinstance(n,str) and len(n.encode())<=4096 for n in result['notes']),'Unbounded notes')
    preview=result['preview'];edge=expected['previewEdge']
    require(isinstance(preview,dict) and type(preview.get('width')) is int and type(preview.get('height')) is int and preview['width']==edge and preview['height']==edge,'Preview dimensions mismatch')
    pixels=decode64(preview.get('rgbaBase64'),640*640*4);require(len(pixels)==edge*edge*4,'Preview RGBA length')
    rule=expected.get('previewPixels',{})
    if 'uniform' in rule:require(pixels==bytes(rule['uniform'])*(edge*edge),'Uniform preview pixels differ')
    for x,y,rgba in rule.get('samples',[]):require(pixels[(y*edge+x)*4:(y*edge+x+1)*4]==bytes(rgba),'Preview pixel mismatch at '+str((x,y)))
    if rule.get('visibleDarkForeground'):require(any(pixels[i+3]>0 and max(pixels[i:i+3])<80 for i in range(0,len(pixels),4)),'Missing dark text foreground')
    if rule.get('coloredNonBackground'):
        require(any(pixels[i+3]>=128 and max(pixels[i:i+3])-min(pixels[i:i+3])>=32 and pixels[i:i+3]!=bytes([255,216,77]) for i in range(0,len(pixels),4)),'Missing colored non-background glyph pixels')
    website=case['route'] in ['favicon-generator','text-favicon']
    specs=expected.get('package',{}).get('expected',{}).get('archiveMembers',FAVICON_MEMBERS)
    if website:
        require(isinstance(result['manifest'],str) and isinstance(result['snippet'],str) and len(result['manifest'].encode())<65536 and len(result['snippet'].encode())<65536,'Missing bounded web metadata')
        metadata={name:b'' for name in specs};metadata['site.webmanifest']=result['manifest'].encode();metadata['favicon-snippet.html']=result['snippet'].encode()
        check_web_metadata(metadata,expected.get('package',{}).get('expected',{}),expected['options'])
    else:require(result['manifest'] is None and result['snippet'] is None,'Nonwebsite routes must return null web metadata')
    outcome={'name':case['name'],'passed':True,'previewBytes':len(pixels),'glyphIdentity':'not claimed by this API checker'}
    if not expected['export']:
        require(result['artifact'] is None,'Preview-only request must not export an artifact')
        return outcome
    artifact=result['artifact'];require(isinstance(artifact,dict),'Missing artifact')
    name,media=('favicon.ico','image/vnd.microsoft.icon') if case['route']=='image-to-ico' else (('app-icons.zip','application/zip') if case['route']=='app-icon-generator' else ('favicons.zip','application/zip'))
    require(artifact.get('name')==name and artifact.get('mediaType')==media,'Artifact name/media type')
    raw=decode64(artifact.get('bytesBase64'),2*1024**2)
    require(type(artifact.get('bytes')) is int and artifact['bytes']==len(raw),'Artifact length mismatch')
    require(artifact.get('sha256')==hashlib.sha256(raw).hexdigest(),'Artifact hash mismatch')
    outcome['package']=check_icon_output(raw,expected['package'])
    if website:
        members=read_zip(raw,specs)
        require(members['site.webmanifest'].decode()==result['manifest'],'Manifest output differs from delivered bytes')
        require(members['favicon-snippet.html'].decode()==result['snippet']+'\n','Snippet package must match copied text plus final LF')
    return outcome


def validate_icon_spec(case):
    """Validate the promoted positive API projection before any application launch."""
    require(case.get("id") in {"favicon-generator", "image-to-ico", "text-favicon", "app-icon-generator"}, "Unknown icon route")
    require(isinstance(case.get("iconAssertions"), dict) and case["iconAssertions"].get("ok") is True, "Missing positive icon assertions")
    require(isinstance(case.get("input"), str) and len(case["input"].encode()) <= 1024*1024, "Icon input budget")
    require(case.get("parameters") == {}, "Icon API parameters must be in its strict JSON input")
    require(type(case["iconAssertions"].get("previewEdge")) is int and 1 <= case["iconAssertions"]["previewEdge"] <= 640, "Icon preview fixture bounds")
    require(type(case["iconAssertions"].get("export")) is bool and isinstance(case["iconAssertions"].get("options"), dict), "Incomplete icon options fixture")
    if case["iconAssertions"]["export"]:
        require(isinstance(case["iconAssertions"].get("package"), dict), "Missing icon package expectation")


def check_icon_api_output(actual, case):
    """Check a real shared-Utilities JSON output using the unchanged API assertions."""
    validate_icon_spec(case)
    original = {"name": case["name"], "route": case["id"], "input": case["input"], "expected": case["iconAssertions"]}
    return check_one({"name": case["name"], "ok": True, "result": actual}, original)


def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--fixtures',type=Path,default=ROOT/'fixtures/icon-tools/host-api.json');p.add_argument('--responses',type=Path,required=True);p.add_argument('--report',type=Path,required=True)
    a=p.parse_args();require(a.fixtures.stat().st_size<=1024**2,'Fixture budget');cases=json.loads(a.fixtures.read_text(),object_pairs_hook=unique_object)['cases']
    require(a.responses.stat().st_size<=32*1024**2,'Total response budget');rows=[]
    for line in a.responses.read_text().splitlines():
        require(len(line.encode())<=4*1024**2+8192,'Response line budget')
        if line.strip():rows.append(json.loads(line,object_pairs_hook=unique_object))
    require(len(rows)==len(cases) and len({r['name'] for r in rows})==len(rows) and {r['name'] for r in rows}=={c['name'] for c in cases},'Missing/extra/duplicate response')
    by_name={r['name']:r for r in rows};results=[]
    for case in cases:
        try:results.append(check_one(by_name[case['name']],case))
        except Exception as error:results.append({'name':case['name'],'passed':False,'error':str(error)})
    failed=sum(not r['passed'] for r in results)
    report={'status':'passed' if not failed else 'failed','cases':len(cases),'passed':len(cases)-failed,'failed':failed,'fixtureSha256':hashlib.sha256(a.fixtures.read_bytes()).hexdigest(),'checkerSha256':hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),'responsesSha256':hashlib.sha256(a.responses.read_bytes()).hexdigest(),'scope':'Isolated data-only host result and exact independent container/pixel semantics; no native dialogs/clipboard/file publication or broad emoji identity acceptance.','results':results}
    a.report.write_text(json.dumps(report,indent=2)+'\n');print(json.dumps({k:v for k,v in report.items() if k!='results'}));return bool(failed)


if __name__=='__main__':raise SystemExit(main())
