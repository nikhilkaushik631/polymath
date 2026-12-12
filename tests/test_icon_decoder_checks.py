import copy
import unittest
from pathlib import Path
from icon_decoder_checks import check_one, read_fixture

FIXTURE_ROOT = Path(__file__).resolve().parent / 'fixtures/icon-tools'

# Original independent fixture-authoring coordinate transform; no decoder imports.
def transform(pixels, w, h, orientation):
    """Explicit TIFF/EXIF source-to-destination coordinate mapping."""
    dw, dh = (h, w) if orientation >= 5 else (w, h)
    result = [None] * (dw * dh)
    for y in range(h):
        for x in range(w):
            dx, dy = {
                1: (x, y), 2: (w - 1 - x, y), 3: (w - 1 - x, h - 1 - y),
                4: (x, h - 1 - y), 5: (y, x), 6: (h - 1 - y, x),
                7: (h - 1 - y, w - 1 - x), 8: (y, w - 1 - x),
            }[orientation]
            result[dy * dw + dx] = pixels[y * w + x]
    assert all(p is not None for p in result)
    return dw, dh, [c for p in result for c in p]


class DecoderOracleTests(unittest.TestCase):
    def test_all_eight_explicit_coordinate_maps(self):
        # Distinct row labels: A B C / D E F. These literal permutations are
        # independent from the transform function's coordinate expressions.
        expected={1:'ABCDEF',2:'CBAFED',3:'FEDCBA',4:'DEFABC',5:'ADBECF',6:'DAEBFC',7:'FCEBDA',8:'CFBEAD'}
        source=[(ord(c),0,0,255) for c in 'ABCDEF']
        for orientation,letters in expected.items():
            w,h,rgba=transform(source,3,2,orientation)
            self.assertEqual((w,h),(2,3) if orientation>=5 else (3,2))
            self.assertEqual(''.join(chr(rgba[i]) for i in range(0,len(rgba),4)),letters)

    def test_fixture_integrity(self):
        cases=read_fixture(FIXTURE_ROOT / 'decoder.json')
        self.assertEqual(len(cases),32)
        self.assertEqual(sum(c['expected']['ok'] for c in cases),22)
        avif=read_fixture(FIXTURE_ROOT / 'avif.json')
        self.assertEqual(len(avif),10)
        self.assertEqual(sum(c['expected']['ok'] for c in avif),8)

    def test_checker_exact_pixels_orientation_and_types(self):
        case=read_fixture(FIXTURE_ROOT / 'decoder.json')[0]
        e=case['expected']
        actual={'name':case['name'],'ok':True,'width':e['width'],'height':e['height'],'format':'Png','notes':[],'rgba':e['rgba'].copy()}
        self.assertEqual(check_one(actual,case)['status'],'passed')
        for modified in [{'width':True},{'height':6},{'rgba':actual['rgba'][:-1]},{'format':'JPEG'}]:
            bad=copy.deepcopy(actual);bad.update(modified)
            with self.assertRaises(ValueError):check_one(bad,case)
        bad=copy.deepcopy(actual);bad['rgba'][7]=254
        with self.assertRaises(ValueError):check_one(bad,case)

    def test_jpeg_tolerance_has_exact_alpha(self):
        case=next(c for c in read_fixture(FIXTURE_ROOT / 'decoder.json') if c['name']=='jpeg-asymmetric')
        e=case['expected'];actual={'name':case['name'],'ok':True,'width':e['width'],'height':e['height'],'format':'Jpeg','notes':[],'rgba':e['rgba'].copy()}
        index=next(i for i,v in enumerate(actual['rgba']) if i%4!=3 and v<=251)
        actual['rgba'][index]+=3;check_one(actual,case)
        actual['rgba'][index]+=1
        with self.assertRaises(ValueError):check_one(actual,case)
        actual['rgba']=e['rgba'].copy();actual['rgba'][3]=254
        with self.assertRaises(ValueError):check_one(actual,case)

    def test_rejection_requires_real_error_and_no_raster(self):
        case=next(c for c in read_fixture(FIXTURE_ROOT / 'decoder.json') if c['name']=='unknown-format')
        actual={'name':case['name'],'ok':False,'error':{'class':'image-format','message':'Unsupported image.'}}
        check_one(actual,case)
        for changes in [{'rgba':[]},{'error':{}},{'ok':True}]:
            bad=copy.deepcopy(actual);bad.update(changes)
            with self.assertRaises(ValueError):check_one(bad,case)


if __name__=='__main__':unittest.main()
