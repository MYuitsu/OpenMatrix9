"""Offline catalog, artwork and palette regression checks."""
import configparser
import hashlib
import json
from pathlib import Path
import shutil
import sys
import tempfile
import unittest
from xml.etree import ElementTree as ET

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools'))
from export_menu_assets import export_assets, refresh_authored
from icon_facets import palette
from test_export_menu_assets import rui


class FacetedIcons(unittest.TestCase):
    def test_legacy_export_keeps_authored_core_and_auxiliary_slots(self):
        source = ROOT / 'Resources'
        with tempfile.TemporaryDirectory() as tmp:
            ref = Path(tmp) / 'ref'
            ref.mkdir()
            (ref / 'Matrix.rui').write_text(rui(), encoding='utf-8')
            target = Path(tmp) / 'Resources'
            shutil.copytree(source / 'icons', target / 'icons')
            (target / 'menu').mkdir()
            shutil.copyfile(source / 'menu/icons.ini', target / 'menu/icons.ini')
            export_assets(ref, target, allow_original=True)
            ini = configparser.ConfigParser(interpolation=None)
            ini.read(target / 'menu/icons.ini', encoding='utf-8')
            for key in ('FileNew', 'CurveMeanCurve', 'ClayooEditRebuild', 'ReleaseFromCage',
                        'ClayooCreationClayooLibrary', 'F6ModeGeneral', 'ToolbarStandardPan'):
                path = ini[key]['image']
                self.assertEqual((source / path).read_bytes(), (target / path).read_bytes())

    def test_refresh_with_only_public_bindings(self):
        source = ROOT / 'Resources'
        with tempfile.TemporaryDirectory() as tmp:
            target = Path(tmp) / 'Resources'
            (target / 'menu').mkdir(parents=True)
            for name in ('icons.ini', 'source-manifest.json'):
                shutil.copyfile(source / 'menu' / name, target / 'menu' / name)
            counts = refresh_authored(target)
            bindings = configparser.ConfigParser(interpolation=None)
            bindings.read(source / 'menu/icons.ini', encoding='utf-8')
            self.assertEqual(counts['bindings'], len(bindings.sections()))
            self.assertEqual(counts['artwork'], len(list((source / 'icons').rglob('*.svg'))))
            for name in ('icons.ini', 'source-manifest.json'):
                self.assertEqual((source / 'menu' / name).read_bytes(),
                                 (target / 'menu' / name).read_bytes())
            records = json.loads((target / 'menu/source-manifest.json').read_text('utf-8'))
            for key in bindings.sections():
                with self.subTest(key=key):
                    path = bindings[key]['image']
                    raw = (target / path).read_bytes()
                    self.assertEqual(raw, (source / path).read_bytes())
                    record = records['authored_symbols'][key]
                    self.assertEqual(hashlib.sha256(raw).hexdigest(), record['sha256'])
                    self.assertEqual(palette(raw.decode()), record['palette'])
                    self.assertTrue(record['style'].startswith('faceted-'))
                    self.check_art(raw)

    def check_art(self, raw):
        svg = ET.fromstring(raw)
        self.assertEqual(svg.get('viewBox'), '0 0 32 32')
        ids = {e.get('id') for e in svg.iter() if 'id' in e.attrib}
        for e in svg.iter():
            self.assertNotIn(e.tag.split('}')[-1], ('image', 'text', 'script', 'filter',
                                                    'radialGradient', 'linearGradient'))
            if 'clip-path' in e.attrib:
                self.assertIn(e.get('clip-path')[5:-1], ids)

    def test_preview_materials(self):
        examples = {
            'curve/CurveFreeFormControlPoints': ['#FFFF00', '#FFFFFF'],
            'surface/SurfaceLoft': ['#0C7F0E', '#32BE3A', '#7FDA83'],
            'solid/SolidBoxCornertoCornerHeight': ['#713496', '#A163CC', '#CA95F1'],
            'transform/TransformArrayPolar': ['#BC3100', '#FF4E00', '#FF9575'],
            'builder/BuilderSignet': ['#930000', '#FC5B5E', '#FFCCCF'],
            'gems/BuilderGemLoader': ['#0081C0', '#00BDEF', '#C9EEFF'],
        }
        for name, colors in examples.items():
            group, key = name.split('/')
            f = ROOT / 'Resources/icons' / (group + '-minimal') / (key + '.svg')
            fills = {e.get('fill') for e in ET.parse(f).iter()}
            strokes = {e.get('stroke') for e in ET.parse(f).iter()}
            self.assertTrue(set(colors) <= fills | strokes, key)

    def test_bundled_addon_icons_match_individual_packages(self):
        for package in ('builders', 'subd', 'gem_on_curve'):
            for path in (ROOT / 'addons' / package / 'addon/icons').glob('*.svg'):
                self.check_art(path.read_bytes())
                self.assertEqual((ROOT / 'addons/matrix/addon/icons' / path.name).read_bytes(),
                                 path.read_bytes(), path.name)
