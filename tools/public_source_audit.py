"""Fail closed on private references, binaries, unsafe SVGs or missing bindings."""
import argparse
import configparser
import hashlib
import json
from pathlib import Path
import re
import subprocess
import xml.etree.ElementTree as ET

FORBIDDEN_ROOTS={'analysis'}
FORBIDDEN_SUFFIXES={'.dll','.exe','.pyd','.pdb','.lib','.obj','.pdf','.chm','.frx',
                   '.frm','.vbp','.vbw','.ocx','.tlb','.bin','.3dm','.ghidra'}
EXCLUDED_DIRS={'.git','build','target','__pycache__','.vs','.idea'}
LAMYNUS_BRANDING={
    'launcher/Lamynus.ico': '2843934678984698596635902a651e7c0f711d982fedc6c93c974aff25c77dd0',
    'Resources/branding/Lamynus-Gold-Icon.png': '17ecbf4ed101ffa6914433fd02eaeaa7e210f8aa77426d56f502d1711e56f5bd',
    'Resources/branding/Lamynus-Gold-Icon.svg': '243889dde7935f8d9599af297aae1c651272d615f902ebc381e99fff588132f1',
}
ALLOWED_RASTERS={'Resources/branding/introduction.png','Resources/branding/workbench.png',
                 'docs/images/donate/momo-qr.png','lamynus-window.png'}
# External reference checkouts are not Lamynus public source. Historical milestone
# reference extracts are private manual material; the strict walk still reports
# them, while the publish scope skips them until they are moved to the archive.
PUBLIC_EXCLUDED_PREFIXES=('QymCAD/','vendor-research/')
PUBLIC_EVIDENCE_PREFIX='implementation/evidence/'
# User-approved public documentation only; never a general ref/ or PDF exemption.
# Official source: https://docs.mcneel.com/rhino/5/usersguide/en-us/windows_pdf_user_s_guide.pdf
PUBLIC_REFERENCE_GUIDES={
    'ref/rhino5/windows_pdf_user_s_guide.pdf':{
        'bytes':13533999,
        'sha256':'f42df0ecced753d98afcf93c5442597fe842df75efb03b321170e11790fa84ce',
    },
}
PUBLIC_REFERENCE_DIRS={'ref','ref/rhino5'}
PUBLIC_REFERENCE_METADATA={
    'ref/rhino5/README.md','ref/rhino5/SOURCES.json',
    'ref/rhino5/CORE_REFERENCE_INDEX.json',
}


def audit_public_reference(file,relative,errors):
    guide=PUBLIC_REFERENCE_GUIDES.get(relative)
    if guide:
        try:
            if file.stat().st_size!=guide['bytes']:
                errors.append('Public reference size mismatch: '+relative);return False
            if hashlib.sha256(file.read_bytes()).hexdigest()!=guide['sha256']:
                errors.append('Public reference hash mismatch: '+relative);return False
        except OSError:
            errors.append('Unreadable public reference: '+relative);return False
        return True
    if relative in PUBLIC_REFERENCE_METADATA:
        try:
            content=file.read_text(encoding='utf-8')
            if any(ord(char)<32 and char not in '\t\r\n' for char in content):raise ValueError
            if file.suffix=='.json' and not isinstance(json.loads(content),dict):raise ValueError
        except (OSError,UnicodeError,ValueError):
            errors.append('Invalid public reference metadata: '+relative);return False
        return True
    errors.append('Private reference artifact: '+relative)
    return False


def public_candidates(root, private_paths=None):
    """Files that can be published: tracked plus untracked, excluding gitignored
    private references and build output. A private local archive therefore does
    not make the public audit fail, while tracked private material still does."""
    try:
        result=subprocess.run(
            ['git','-C',str(root),'ls-files','-co','--exclude-standard','-z'],
            check=True,capture_output=True)
    except (OSError,subprocess.CalledProcessError):
        return None
    paths=[]
    for raw in result.stdout.split(b'\0'):
        if not raw:
            continue
        relative=raw.decode('utf-8','surrogateescape')
        if relative.startswith(PUBLIC_EXCLUDED_PREFIXES):
            continue
        folded=relative.casefold()
        if (folded.partition('/')[0].endswith('_milestones') and '/reference/' in folded) or folded.startswith('manuals/'):
            if private_paths is not None:
                private_paths.append(relative)
            continue
        paths.append(root/relative)
    return paths


def audit_file(file,relative,errors):
    in_reference=relative.casefold()=='ref' or relative.casefold().startswith('ref/')
    if file.is_symlink():
        errors.append('Symlink: '+relative)
        return
    if relative in LAMYNUS_BRANDING:
        if hashlib.sha256(file.read_bytes()).hexdigest()!=LAMYNUS_BRANDING[relative]:
            errors.append('Unreviewed Lamynus branding: '+relative)
    elif file.suffix.lower() in {'.png','.jpg','.jpeg','.bmp','.gif','.webp'} and relative not in ALLOWED_RASTERS:
        if not relative.startswith(PUBLIC_EVIDENCE_PREFIX) or '/reference/' in relative:
            errors.append('Unreviewed raster artifact: '+relative)
    approved_reference=audit_public_reference(file,relative,errors) if in_reference else False
    if file.suffix.lower() in FORBIDDEN_SUFFIXES and not approved_reference:
        errors.append('Private/binary artifact: '+relative)
    if file.name=='.env' or file.name.startswith('.env.') and file.name!='.env.example':
        errors.append('Credential file: '+relative)
    if file.suffix.lower() in {'.pem','.key','.p12','.pfx'}:
        errors.append('Key material: '+relative)
    if relative.startswith('Resources/icons/') and file.suffix!='.svg':
        errors.append('Non-vector icon: '+relative)


def audit(root, strict=False, publication=False):
    root=Path(root).resolve();errors=[];files=[]
    for folder in FORBIDDEN_ROOTS:
        if (root/folder).exists():errors.append('Private directory: '+folder)
    private_paths=[]
    candidates=public_candidates(root,private_paths) if not strict else None
    if publication and candidates is None:
        errors.append('Publication review requires the Git index')
    if publication and private_paths:
        errors.append(f'Private reference paths in publication scope: {len(private_paths)}')
    if candidates is not None:
        for file in candidates:
            if file.is_symlink() or not file.is_file():
                continue
            relative=file.relative_to(root).as_posix()
            files.append(file)
            audit_file(file,relative,errors)
    else:
        stack=[root]
        while stack:
            directory=stack.pop()
            for file in directory.iterdir():
                relative=file.relative_to(root).as_posix()
                if file.is_symlink():errors.append('Symlink: '+relative);continue
                # Windows paths are case-insensitive; alternate spelling must not bypass ref checks.
                in_reference=relative.casefold()=='ref' or relative.casefold().startswith('ref/')
                if file.is_dir():
                    if in_reference and relative not in PUBLIC_REFERENCE_DIRS:
                        errors.append('Private directory: '+relative)
                    if in_reference or file.name not in EXCLUDED_DIRS:stack.append(file)
                    continue
                files.append(file)
                audit_file(file,relative,errors)
    resources=root/'Resources'
    ini=configparser.ConfigParser(interpolation=None);ini.read(resources/'menu/icons.ini',encoding='utf-8')
    report=json.loads((resources/'menu/source-manifest.json').read_text(encoding='utf-8'))
    assets=set()
    for key in ini.sections():
        relative=ini[key].get('image','');file=(resources/relative).resolve()
        if not file.is_relative_to(resources.resolve()):errors.append('Escaping binding: '+key);continue
        if file.suffix!='.svg' or ini[key].get('source')!='Lamynus-authored-svg':errors.append('Non-authored binding: '+key);continue
        if not file.is_file():errors.append('Missing asset: '+key);continue
        assets.add(file)
        try:svg=ET.parse(file).getroot()
        except ET.ParseError:errors.append('Invalid XML: '+key);continue
        if svg.attrib.get('viewBox')!='0 0 32 32':errors.append('Invalid viewBox: '+key)
        for node in svg.iter():
            tag=node.tag.split('}')[-1]
            if tag in {'image','script','foreignObject'}:errors.append('Non-self-contained SVG: '+key)
            if any(k.startswith('on') or k.split('}')[-1] in {'href'} for k in node.attrib):errors.append('External/executable SVG attribute: '+key)
        recorded=report.get('authored_symbols',{}).get(key,{})
        if recorded.get('sha256')!=hashlib.sha256(file.read_bytes()).hexdigest():errors.append('Hash mismatch: '+key)
        if 'reference_image' in recorded:errors.append('Private reference metadata: '+key)
    for file in (resources/'icons').rglob('*.svg'):
        if file.resolve() not in assets:errors.append('Unbound icon artifact: '+file.relative_to(root).as_posix())
    return {'private_reference_paths':len(private_paths), 'source_files':len(files),'icon_bindings':len(ini.sections()),'svg_files':len(assets),'errors':errors}


if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--project-root',type=Path,default=Path(__file__).resolve().parents[1])
    parser.add_argument('--strict',action='store_true',
                        help='Audit the whole filesystem, including gitignored private material')
    parser.add_argument('--publication',action='store_true',
                        help='Reject tracked or publishable milestone references and manuals')
    args=parser.parse_args()
    if args.strict and args.publication:
        parser.error('Choose either --strict or --publication')
    result=audit(args.project_root,args.strict,args.publication)
    print(json.dumps(result,ensure_ascii=False));raise SystemExit(bool(result['errors']))
