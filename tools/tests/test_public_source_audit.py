import configparser
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from public_source_audit import audit, PUBLIC_REFERENCE_GUIDES


class PublicSourceAuditTests(unittest.TestCase):
    def make(self,root):
        # Audit fixtures are authored public SVGs, independent of private Matrix.rui.
        resources=root/'Resources';(resources/'menu').mkdir(parents=True);(resources/'icons').mkdir()
        svg='<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32"><path d="M4 4 L28 28"/></svg>'
        (resources/'icons/FileNew.svg').write_text(svg,encoding='utf8')
        (resources/'menu/icons.ini').write_text('[FileNew]\nimage=icons/FileNew.svg\nsource=Lamynus-authored-svg\n')
        (resources/'menu/source-manifest.json').write_text(json.dumps({'authored_symbols':{'FileNew':{'sha256':hashlib.sha256(svg.encode()).hexdigest()}}}))

    def copy_public_guide(self,root):
        source=Path(__file__).resolve().parents[2]/'ref/rhino5/windows_pdf_user_s_guide.pdf'
        guide=root/'ref/rhino5/windows_pdf_user_s_guide.pdf'
        guide.parent.mkdir(parents=True,exist_ok=True)
        if source.is_file():
            shutil.copyfile(source,guide)
        else:
            # Clean public clones contain only the metadata. Keep the real audit
            # pins unchanged outside this test and exercise the same code paths.
            data=b'%PDF-1.4\nSynthetic reference fixture\n%%EOF\n'
            guide.write_bytes(data)
            relative=guide.relative_to(root).as_posix()
            self.enterContext(patch.dict(PUBLIC_REFERENCE_GUIDES,{relative:{
                'bytes':len(data),'sha256':hashlib.sha256(data).hexdigest(),
            }}))
        return guide

    def test_public_guide_pin_matches_reviewed_metadata(self):
        path=Path(__file__).resolve().parents[2]/'ref/rhino5/SOURCES.json'
        doc=next(d for d in json.loads(path.read_bytes())['documents']
                 if d['id']=='RHINO5-WINDOWS-USER-GUIDE')
        self.assertEqual(PUBLIC_REFERENCE_GUIDES,{'ref/rhino5/'+doc['path']:{
            'bytes':doc['bytes'],'sha256':doc['sha256'],
        }})

    def test_publication_detects_even_tracked_ignored_reference_documents(self):
        with tempfile.TemporaryDirectory() as tmp:
            root=Path(tmp)
            self.make(root)
            subprocess.run(['git','init','-q',str(root)],check=True)
            file=root/'Lamynus_Milestones/M01/L3/reference/notes.md'
            file.parent.mkdir(parents=True)
            file.write_text('fixture',encoding='utf-8')
            (root/'.gitignore').write_text('/Lamynus_Milestones/**/reference/\n',encoding='utf-8')
            self.assertEqual(audit(root,publication=True)['errors'],[])
            subprocess.run(['git','-C',str(root),'add','-f',str(file)],check=True)
            self.assertEqual(audit(root)['private_reference_paths'],1)
            self.assertIn('Private reference paths in publication scope: 1',audit(root,publication=True)['errors'])

    def test_branding_is_checked_against_the_supplied_artwork(self):
        with tempfile.TemporaryDirectory() as tmp:
            root=Path(tmp)
            self.make(root)
            for name in ('launcher/Lamynus.ico','Resources/branding/Lamynus-Gold-Icon.png',
                         'Resources/branding/Lamynus-Gold-Icon.svg'):
                dest=root/name
                dest.parent.mkdir(parents=True,exist_ok=True)
                shutil.copyfile(Path(__file__).resolve().parents[2]/name,dest)
            self.assertEqual(audit(root)['errors'],[])
            dest.write_bytes(b'tampered')
            self.assertIn('Unreviewed Lamynus branding: '+name,audit(root)['errors'])

    def test_private_directory_and_unbound_bitmap_fail(self):
        with tempfile.TemporaryDirectory() as tmp:
            root=Path(tmp);self.make(root)
            self.assertEqual(audit(root)['errors'],[])
            (root/'analysis').mkdir();(root/'Resources/icons/private.png').write_bytes(b'not-approved')
            errors=audit(root)['errors']
            self.assertTrue(any('Private directory' in e for e in errors))
            self.assertTrue(any('Non-vector icon' in e for e in errors))

    def test_exact_public_guide_and_reference_metadata_pass(self):
        with tempfile.TemporaryDirectory() as tmp:
            root=Path(tmp);self.make(root);self.copy_public_guide(root)
            reference=root/'ref/rhino5'
            (reference/'README.md').write_text('# Rhino 5 public documentation\n',encoding='utf-8')
            (reference/'SOURCES.json').write_text('{"sources":[]}',encoding='utf-8')
            (reference/'CORE_REFERENCE_INDEX.json').write_text('{"topics":[]}',encoding='utf-8')
            self.assertEqual(audit(root)['errors'],[])

    def test_public_guide_same_size_tampering_fails(self):
        with tempfile.TemporaryDirectory() as tmp:
            root=Path(tmp);self.make(root);guide=self.copy_public_guide(root)
            with guide.open('r+b') as stream:
                first=stream.read(1);stream.seek(0);stream.write(bytes([first[0]^1]))
            self.assertTrue(any('Public reference hash mismatch' in e for e in audit(root)['errors']))

    def test_public_guide_truncation_fails(self):
        with tempfile.TemporaryDirectory() as tmp:
            root=Path(tmp);self.make(root);guide=self.copy_public_guide(root)
            with guide.open('r+b') as stream:stream.truncate(guide.stat().st_size-1)
            self.assertTrue(any('Public reference size mismatch' in e for e in audit(root)['errors']))

    def test_public_guide_other_paths_fail(self):
        for relative in ('ref/rhino5/other.pdf','ref/other/windows_pdf_user_s_guide.pdf',
                         'docs/windows_pdf_user_s_guide.pdf'):
            with self.subTest(path=relative),tempfile.TemporaryDirectory() as tmp:
                root=Path(tmp);self.make(root);guide=self.copy_public_guide(root)
                destination=root/relative;destination.parent.mkdir(parents=True,exist_ok=True)
                guide.rename(destination)
                errors=audit(root)['errors']
                self.assertTrue(any('Private/binary artifact: '+relative in e for e in errors))

    def test_unapproved_reference_files_fail(self):
        for relative in ('ref/private.md','Ref/rhino5/private.md','ref/rhino5/private.md','ref/rhino5/private.json',
                         'ref/rhino5/recovered.py','ref/rhino5/recovered.cpp',
                         'ref/rhino5/resources.svg','ref/rhino5/private.dll'):
            with self.subTest(path=relative),tempfile.TemporaryDirectory() as tmp:
                root=Path(tmp);self.make(root);file=root/relative
                file.parent.mkdir(parents=True,exist_ok=True);file.write_text('unapproved')
                self.assertTrue(any('Private reference artifact: '+relative in e for e in audit(root)['errors']))

    def test_unapproved_reference_directories_fail_even_if_excluded(self):
        for relative in ('ref/private','ref/rhino5/private','ref/rhino5/build','ref/rhino5/.git',
                         'ref/rhino5/__pycache__','ref/rhino5/README.md'):
            with self.subTest(path=relative),tempfile.TemporaryDirectory() as tmp:
                root=Path(tmp);self.make(root);(root/relative).mkdir(parents=True)
                self.assertTrue(any('Private directory: '+relative in e for e in audit(root)['errors']))

    def test_reference_metadata_rejects_binary_and_invalid_json(self):
        for name,data in (('README.md',b'raw\x00resource'),('README.md',b'\xff'),
                          ('SOURCES.json',b'not JSON'),('CORE_REFERENCE_INDEX.json',b'[]')):
            with self.subTest(name=name,data=data),tempfile.TemporaryDirectory() as tmp:
                root=Path(tmp);self.make(root);reference=root/'ref/rhino5'
                reference.mkdir(parents=True);(reference/name).write_bytes(data)
                self.assertTrue(any('Invalid public reference metadata' in e for e in audit(root)['errors']))

    def test_reference_exception_keeps_credential_and_binary_checks(self):
        with tempfile.TemporaryDirectory() as tmp:
            root=Path(tmp);self.make(root);self.copy_public_guide(root)
            (root/'ref/rhino5/.env').write_text('TOKEN=private')
            (root/'ref/rhino5/private.key').write_text('private key')
            (root/'ref/rhino5/private.exe').write_bytes(b'private resource')
            errors=audit(root)['errors']
            self.assertTrue(any('Credential file: ref/rhino5/.env' in e for e in errors))
            self.assertTrue(any('Key material: ref/rhino5/private.key' in e for e in errors))
            self.assertTrue(any('Private/binary artifact: ref/rhino5/private.exe' in e for e in errors))

    def test_tampered_svg_and_path_escape_fail(self):
        with tempfile.TemporaryDirectory() as tmp:
            root=Path(tmp);self.make(root)
            ini=configparser.ConfigParser();ini.read(root/'Resources/menu/icons.ini')
            file=root/'Resources'/ini['FileNew']['image']
            file.write_text('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32"><script>bad()</script></svg>')
            self.assertTrue(any('Non-self-contained' in e for e in audit(root)['errors']))
            ini['FileNew']['image']='../../outside.svg'
            with (root/'Resources/menu/icons.ini').open('w') as stream:ini.write(stream)
            self.assertTrue(any('Escaping binding' in e for e in audit(root)['errors']))

    def test_reference_screenshot_in_skill_assets_is_rejected(self):
        with tempfile.TemporaryDirectory() as tmp:
            root=Path(tmp);self.make(root)
            file=root/'skills/example/assets/reference.png';file.parent.mkdir(parents=True)
            file.write_bytes(b'private reference screenshot')
            self.assertIn('Unreviewed raster artifact: skills/example/assets/reference.png',audit(root)['errors'])


class LamynusCatalogTests(unittest.TestCase):
    def test_command_ids_and_authored_icon_references(self):
        root = Path(__file__).resolve().parents[2]
        catalog = json.loads((root / "crates/lamynus-app/assets/features.json").read_bytes())
        ids = [row["id"] for row in catalog]
        self.assertTrue(ids)
        self.assertEqual(len(ids), len(set(ids)))
        for code in ids:
            self.assertRegex(code, r"^LAMYNUS-[A-Z0-9]+-[A-Z0-9]+$")

        manifest = json.loads((root / "Resources/menu/source-manifest.json").read_bytes())
        for icon, symbol in manifest["authored_symbols"].items():
            code = symbol.get("spec_id")
            if not code:
                continue
            with self.subTest(icon=icon, code=code):
                if code.startswith("LAMYNUS-L3-"):
                    _, _, group, module, item = code.split("-")
                    path = f"M*/L2-{group}-{module}*/L3-{item}*/l3.json"
                    matches = (root / "Lamynus_Milestones").glob(path)
                    self.assertIn(code, [json.loads(p.read_bytes())["id"] for p in matches])
                else:
                    self.assertIn(code, ids)


if __name__=='__main__':unittest.main()
