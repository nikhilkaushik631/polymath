"""Original handcrafted containers, never application/renderer-generated goldens."""
import io
import json
from pathlib import Path
import stat
import struct
import unittest
import warnings
import zipfile
import zlib
from unittest.mock import patch

import icon_output_checks as checker

CATALOGUE = json.loads((Path(__file__).resolve().parent / 'fixtures/icon-tools/package-fixtures.json').read_text())
PACKAGE_CASES = {c['name']: c for c in CATALOGUE['cases']}


def chunk(kind, data):
    return struct.pack('!I', len(data)) + kind + data + struct.pack('!I', zlib.crc32(kind + data) & 0xffffffff)


def png(size, color=(255, 0, 0, 255), scene=None, opaque=False, tamper=False):
    rows = []
    yellow = (255, 216, 77, 255)
    for y in range(size):
        row = bytearray()
        for x in range(size):
            pixel = color
            if scene == 'two-colors':
                if size / 4 <= y < size * 3 / 4:
                    pixel = (255, 0, 0, 255) if x < size / 2 else (0, 0, 255, 255)
                else:
                    pixel = yellow if opaque else (0, 0, 0, 0)
            elif scene == 'letter':
                pixel = (17, 17, 17, 255) if size / 3 < x < size * 2 / 3 and size / 3 < y < size * 2 / 3 else yellow
            if tamper and x == size - 1 and y == size - 1:
                pixel = (0, 255, 0, 255)
            row.extend(pixel)
        rows.append(b'\0' + row)
    return (b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('!IIBBBBB', size, size, 8, 6, 0, 0, 0))
            + chunk(b'IDAT', zlib.compress(b''.join(rows))) + chunk(b'IEND', b''))


def ico(sizes=(16, 32, 48), **kwargs):
    frames = [png(n, **kwargs) for n in sizes]
    offset = 6 + 16 * len(frames)
    directory = bytearray()
    for n, data in zip(sizes, frames):
        directory += struct.pack('<BBBBHHII', n % 256, n % 256, 0, 0, 1, 32, len(data), offset)
        offset += len(data)
    return struct.pack('<HHH', 0, 1, len(frames)) + directory + b''.join(frames)


def archive(members, extra=None):
    result = io.BytesIO()
    with warnings.catch_warnings():
        warnings.simplefilter('ignore', UserWarning)
        with zipfile.ZipFile(result, 'w', compression=zipfile.ZIP_DEFLATED) as output:
            for name, data in members.items():
                output.writestr(name, data)
            if extra:
                output.writestr(*extra)
    return result.getvalue()


def web_members(letter=False):
    scene = 'letter' if letter else 'two-colors'
    result = {'favicon.ico': ico(scene=scene)}
    for n in [16, 32, 48]:
        result[f'favicon-{n}x{n}.png'] = png(n, scene=scene)
    result['apple-touch-icon.png'] = png(180, scene=scene, opaque=True)
    result['android-chrome-192x192.png'] = png(192, scene=scene)
    result['android-chrome-512x512.png'] = png(512, scene=scene)
    result['maskable-512x512.png'] = png(512, scene=scene, opaque=True)
    name = 'My site' if letter else 'Synthetic'
    manifest = {'name': name, 'short_name': name, 'display': 'standalone', 'theme_color': '#FFD84D', 'background_color': '#FFD84D', 'icons': [
        {'src': '/android-chrome-192x192.png', 'sizes': '192x192', 'type': 'image/png'},
        {'src': '/android-chrome-512x512.png', 'sizes': '512x512', 'type': 'image/png'},
        {'src': '/maskable-512x512.png', 'sizes': '512x512', 'type': 'image/png', 'purpose': 'maskable'}]}
    result['site.webmanifest'] = json.dumps(manifest).encode()
    result['favicon-snippet.html'] = b'''<link rel="icon" href="/favicon.ico" sizes="48x48">
<link rel="icon" type="image/png" sizes="32x32" href="/favicon-32x32.png">
<link rel="icon" type="image/png" sizes="16x16" href="/favicon-16x16.png">
<link rel="apple-touch-icon" href="/apple-touch-icon.png">
<link rel="manifest" href="/site.webmanifest">
'''
    return result


def app_members():
    result = {f'ios/AppIcon-{n}.png': png(n, scene='two-colors', opaque=True)
              for n in [1024, 180, 167, 152, 120, 87, 80, 76, 60, 58, 40, 29, 20]}
    for density, n in [('mdpi', 48), ('hdpi', 72), ('xhdpi', 96), ('xxhdpi', 144), ('xxxhdpi', 192)]:
        result[f'android/mipmap-{density}/ic_launcher.png'] = png(n, scene='two-colors')
    result['android/play-store-512.png'] = png(512, scene='two-colors')
    return result


class CheckerTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.web = web_members()
        cls.app = app_members()

    def test_ico_default_and_all_sizes(self):
        for name, sizes in [('ico-default', [16, 32, 48]), ('ico-all-sizes', [16, 24, 32, 48, 64, 128, 256])]:
            with self.subTest(name=name):
                result = checker.check_icon_output(ico(sizes), PACKAGE_CASES[name])
                self.assertTrue(result['acceptanceComplete'])
                self.assertEqual(result['frames'], sizes)

    def test_ico_transparent_and_contain_pixels(self):
        checker.check_icon_output(ico([16], color=(0, 0, 0, 0)), PACKAGE_CASES['transparent-input'])
        checker.check_icon_output(ico([32], scene='two-colors'), PACKAGE_CASES['contain-not-stretch'])

    def test_every_ico_pixel_checked(self):
        with self.assertRaisesRegex(ValueError, 'uniform pixels'):
            checker.check_icon_output(ico(tamper=True), PACKAGE_CASES['ico-default'])

    def test_ico_directory_header_offset_and_planes_tampering(self):
        for offset, value in [(0, 1), (2, 2), (4, 4), (6, 32), (10, 0), (12, 24), (18, 55)]:
            altered = bytearray(ico())
            altered[offset] = value
            with self.subTest(offset=offset), self.assertRaises(ValueError):
                checker.check_icon_output(bytes(altered), PACKAGE_CASES['ico-default'])

    def test_ico_trailing_and_truncated_data(self):
        raw = ico()
        for data in [raw[:-1], raw + b'\0', raw[:22]]:
            with self.assertRaises(ValueError):
                checker.check_icon_output(data, PACKAGE_CASES['ico-default'])

    def test_png_crc_and_invalid_compressed_payload(self):
        bad = bytearray(png(16));bad[-1] ^= 1
        with self.assertRaisesRegex(ValueError, 'CRC'):
            checker.decode_png(bytes(bad), (16, 16))
        invalid = b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('!IIBBBBB', 16, 16, 8, 6, 0, 0, 0)) + chunk(b'IDAT', b'invalid') + chunk(b'IEND', b'')
        with self.assertRaises(ValueError):
            checker.decode_png(invalid, (16, 16))

    def test_complete_website_package(self):
        report = checker.check_icon_output(archive(self.web), PACKAGE_CASES['website-package'])
        self.assertTrue(report['acceptanceComplete'])
        self.assertEqual(report['pngsFullyDecoded'], 7)
        self.assertEqual(report['icoFramesFullyDecoded'], 3)

    def test_complete_app_package(self):
        report = checker.check_icon_output(archive(self.app), PACKAGE_CASES['app-package'])
        self.assertEqual(report['pngsFullyDecoded'], 19)
        self.assertTrue(report['acceptanceComplete'])

    def test_text_visibility_does_not_claim_glyph_identity(self):
        report = checker.check_icon_output(archive(web_members(letter=True)), PACKAGE_CASES['text-package'])
        self.assertTrue(report['checksPassed'])
        self.assertFalse(report['acceptanceComplete'])
        self.assertIn('glyph', report['pending'][0])

    def test_missing_text_foreground_fails(self):
        members = web_members(letter=True)
        members['favicon-32x32.png'] = png(32, color=(255, 216, 77, 255))
        with self.assertRaisesRegex(ValueError, 'foreground'):
            checker.check_icon_output(archive(members), PACKAGE_CASES['text-package'])

    def test_exact_archive_names_and_duplicates(self):
        for extra in [('unexpected.png', b'x'), ('../escape', b'x'), ('favicon.ico', ico())]:
            with self.subTest(name=extra[0]), self.assertRaises(ValueError):
                checker.check_icon_output(archive(self.web, extra), PACKAGE_CASES['website-package'])
        missing = dict(self.web);del missing['site.webmanifest']
        with self.assertRaises(ValueError):
            checker.check_icon_output(archive(missing), PACKAGE_CASES['website-package'])

    def test_zip_crc_mismatch_rejects(self):
        raw = bytearray(archive(self.web))
        central = raw.index(b'PK\x01\x02')
        raw[central + 16] ^= 1
        with self.assertRaises(ValueError):
            checker.check_icon_output(bytes(raw), PACKAGE_CASES['website-package'])

    def test_zip_symlink_entry_rejects(self):
        members = dict(self.web);data = members.pop('favicon.ico')
        info = zipfile.ZipInfo('favicon.ico');info.create_system = 3
        info.external_attr = (stat.S_IFLNK | 0o777) << 16
        with self.assertRaisesRegex(ValueError, 'special/link'):
            checker.check_icon_output(archive(members, (info, data)), PACKAGE_CASES['website-package'])

    def test_zip_expansion_and_directory_budgets(self):
        raw = archive(self.web)
        with patch.object(checker, 'MAX_ENTRY_BYTES', 32):
            with self.assertRaises(ValueError):
                checker.check_icon_output(raw, PACKAGE_CASES['website-package'])
        with patch.object(checker, 'MAX_EXPANDED_BYTES', 64):
            with self.assertRaises(ValueError):
                checker.check_icon_output(raw, PACKAGE_CASES['website-package'])
        raw = bytearray(raw);raw[-12:-8] = struct.pack('<I', 100000)
        with self.assertRaises(ValueError):
            checker.check_icon_output(bytes(raw), PACKAGE_CASES['website-package'])

    def test_zip_trailing_and_truncation_reject(self):
        raw = archive(self.web)
        for bad in [raw + b'x', raw[:-1], raw[:50]]:
            with self.assertRaises(ValueError):
                checker.check_icon_output(bad, PACKAGE_CASES['website-package'])

    def test_manifest_fields_references_and_duplicate_keys(self):
        for kind in ['name', 'path', 'purpose', 'duplicate']:
            members = dict(self.web);manifest = json.loads(members['site.webmanifest'])
            if kind == 'name': manifest['name'] = 'Wrong'
            if kind == 'path': manifest['icons'][0]['src'] = 'https://example.invalid/icon.png'
            if kind == 'purpose': manifest['icons'][2]['purpose'] = 'any'
            value = json.dumps(manifest)
            if kind == 'duplicate':value = value.replace('{', '{"name":"shadow",', 1)
            members['site.webmanifest'] = value.encode()
            with self.subTest(kind=kind), self.assertRaises(ValueError):
                checker.check_icon_output(archive(members), PACKAGE_CASES['website-package'])

    def test_html_mismatched_reference_or_executable_content(self):
        for payload in [self.web['favicon-snippet.html'].replace(b'/favicon.ico', b'/missing.ico'), b'<script>alert(1)</script>', b'<link rel="icon" rel="manifest" href="/favicon.ico">']:
            members = dict(self.web);members['favicon-snippet.html'] = payload
            with self.assertRaises(ValueError):
                checker.check_icon_output(archive(members), PACKAGE_CASES['website-package'])

    def test_app_opacity_and_dimensions(self):
        for payload in [png(20, scene='two-colors'), png(16, scene='two-colors', opaque=True)]:
            members = dict(self.app);members['ios/AppIcon-20.png'] = payload
            with self.assertRaises(ValueError):
                checker.check_icon_output(archive(members), PACKAGE_CASES['app-package'])

    def test_nonempty_package_with_wrong_image_content_rejects(self):
        members = dict(self.web);members['favicon-32x32.png'] = png(32, color=(0, 255, 0, 255))
        with self.assertRaisesRegex(ValueError, 'interior pixels'):
            checker.check_icon_output(archive(members), PACKAGE_CASES['website-package'])



import base64
import copy
import hashlib
import sys
import icon_output_checks as check
containers = sys.modules[__name__]

API_CASES={c['name']:c for c in json.loads((Path(__file__).resolve().parent / 'fixtures/icon-tools/host-api.json').read_text())['cases']}


def base(name):
    c=API_CASES[name];e=c['expected'];n=e['previewEdge']
    return {'name':name,'ok':True,'result':{'route':c['route'],'options':copy.deepcopy(e['options']),'entries':[{'path':'favicon.ico','kind':'Ico','edge':max(e['options']['sizes']) if e['options']['sizes'] else None,'variant':'Ordinary'}],'preview':{'width':n,'height':n,'rgbaBase64':base64.b64encode(bytes([255,0,0,255])*n*n).decode()},'manifest':None,'snippet':None,'notes':[],'artifact':None}}


def ico_response():
    a=base('ico-seven-frames');raw=containers.ico([16,24,32,48,64,128,256]);a['result']['artifact']={'name':'favicon.ico','mediaType':'image/vnd.microsoft.icon','bytes':len(raw),'sha256':hashlib.sha256(raw).hexdigest(),'bytesBase64':base64.b64encode(raw).decode()};return a


class ApiCheckerTests(unittest.TestCase):
    def test_literal_seven_frame_ico(self):
        self.assertTrue(check.check_one(ico_response(),API_CASES['ico-seven-frames'])['passed'])
    def test_uniform_preview_cannot_be_wrong(self):
        a=ico_response();a['result']['preview']['rgbaBase64']=base64.b64encode(bytes([0,0,255,255])*32*32).decode()
        with self.assertRaisesRegex(ValueError,'Uniform preview'):check.check_one(a,API_CASES['ico-seven-frames'])
    def test_artifact_hash_is_checked(self):
        a=ico_response();a['result']['artifact']['sha256']='0'*64
        with self.assertRaisesRegex(ValueError,'hash mismatch'):check.check_one(a,API_CASES['ico-seven-frames'])
    def test_actual_ico_frames_are_parsed(self):
        a=ico_response();raw=containers.ico([16,32,48]);a['result']['artifact'].update(bytes=len(raw),sha256=hashlib.sha256(raw).hexdigest(),bytesBase64=base64.b64encode(raw).decode())
        with self.assertRaises(ValueError):check.check_one(a,API_CASES['ico-seven-frames'])
    def test_entry_path_is_exact(self):
        a=ico_response();a['result']['entries'][0]['path']='../favicon.ico'
        with self.assertRaisesRegex(ValueError,'Entries differ'):check.check_one(a,API_CASES['ico-seven-frames'])
    def test_entry_kind_is_exact(self):
        a=ico_response();a['result']['entries'][0]['kind']='Png'
        with self.assertRaisesRegex(ValueError,'Entries differ'):check.check_one(a,API_CASES['ico-seven-frames'])
    def test_empty_size_preview_is_valid(self):
        a=base('empty-ico-preview-only');self.assertTrue(check.check_one(a,API_CASES[a['name']])['passed'])
    def test_preview_only_cannot_export(self):
        a=base('empty-ico-preview-only');a['result']['artifact']={}
        with self.assertRaisesRegex(ValueError,'must not export'):check.check_one(a,API_CASES[a['name']])
    def test_noncanonical_base64_rejected(self):
        a=ico_response();a['result']['preview']['rgbaBase64']+='\n'
        with self.assertRaises(ValueError):check.check_one(a,API_CASES['ico-seven-frames'])
    def test_rejection_requires_no_result(self):
        c=API_CASES['source-path-unsupported'];a={'name':c['name'],'ok':False,'error':{'class':'input','message':'Unsupported field'}}
        self.assertTrue(check.check_one(a,c)['passed']);a['result']={}
        with self.assertRaisesRegex(ValueError,'fabricated'):check.check_one(a,c)
    def test_exit_or_empty_error_cannot_pass(self):
        c=API_CASES['empty-ico-export'];a={'name':c['name'],'ok':False,'error':{'class':'','message':''}}
        with self.assertRaises(ValueError):check.check_one(a,c)
    def test_returned_options_are_checked(self):
        a=ico_response();a['result']['options']['paddingPercent']=1
        with self.assertRaisesRegex(ValueError,'options mismatch'):check.check_one(a,API_CASES['ico-seven-frames'])



if __name__ == '__main__':
    unittest.main()
