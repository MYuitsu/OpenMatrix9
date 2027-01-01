#!/usr/bin/env python3
"""Author visibility toolbar icons from the local Rhino command inventory."""
import hashlib
from icon_facets import palette, toolbar_svg
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / 'Resources/icons/toolbar-visibility'
BULB = '<path d="M8 12a8 8 0 1 1 16 0q0 4-5 8v2h-6v-2q-5-4-5-8z" fill="{fill}" stroke="#eee" stroke-width="1.6"/><path d="M11 11q0-3 4-4M13 25h6m-5 3h4" fill="none" stroke="#eee" stroke-width="2"/>'
LOCK = '<rect x="9" y="14" width="14" height="13" rx="2" fill="#e3b83b" stroke="#eee" stroke-width="1.5"/><path d="M16 19v4" stroke="#534424" stroke-width="2.7"/><path d="{shackle}" fill="none" stroke="#eee" stroke-width="2.5"/>'
HIDE = BULB.format(fill='#777777')
SHOW = BULB.format(fill='#e3b83b')
LOCKED = LOCK.format(shackle='M12 14V9a4 4 0 0 1 8 0v5')
UNLOCK = LOCK.format(shackle='M12 14V9a4 4 0 0 1 8 0')
ARROW = '<path d="M3 24h7m-2-3 3 3-3 3" fill="none" stroke="#d34642" stroke-width="2"/>'
SELECT = '<path d="M23 4h6v6h-6z" fill="#d34642" stroke="#eee" stroke-width="1"/>'
INVERT = '<path d="M3 6h6v5H3zM23 23h6v5h-6z" fill="#d34642" stroke="#eee" stroke-width="1"/>'
SWAP = '<path d="M2 9h6l-2-2m22 16h-6l2 2" fill="none" stroke="#d34642" stroke-width="2"/>'
DOTS = '<circle cx="6" cy="8" r="2" fill="#eee"/><circle cx="26" cy="8" r="2" fill="#eee"/><circle cx="6" cy="24" r="2" fill="#eee"/><circle cx="26" cy="24" r="2" fill="#eee"/>'
CLIP = '<path d="M4 23 14 7l14 8-10 12z" fill="#ccc" stroke="#eee" stroke-width="1.5"/><path d="M8 8h15M8 12h10" stroke="#d34642" stroke-width="2"/>'
LETTERS = {
    'A': '<path d="M1 30 6 19l5 11M3 26h6" fill="none" stroke="#eee" stroke-width="2"/>',
    'B': '<path d="M1 19v11h6q5-1 0-5 5-3 0-6z" fill="none" stroke="#eee" stroke-width="2"/>',
    'C': '<path d="M10 20q-9-3-9 5t9 4" fill="none" stroke="#eee" stroke-width="2"/>',
}
def letter(name):
    return '<g transform="translate(1.8 3) scale(.87)">' + LETTERS[name] + '</g>'


MARKS = {
    'Hide': HIDE, 'Show': SHOW, 'ShowSelected': SHOW+SELECT, 'InvertHide': HIDE+INVERT,
    'HideSwap': HIDE+SWAP, 'Lock': LOCKED, 'Unlock': UNLOCK, 'UnlockSelected': UNLOCK+SELECT,
    'InvertLock': LOCKED+INVERT, 'LockSwap': LOCKED+SWAP, 'InvertHidePoints': HIDE+DOTS+INVERT,
    'HidePoints': HIDE+DOTS, 'ClippingPlane': CLIP, 'DisableClipping': CLIP+'<path d="M5 27 27 5" stroke="#d34642" stroke-width="3"/>',
    'HideA': HIDE + letter('A'), 'HideB': HIDE + letter('B'), 'HideC': HIDE + letter('C'),
    'HideCustom': HIDE+ARROW,
}

def main():
    OUT.mkdir(parents=True, exist_ok=True)
    mp = ROOT / 'Resources/menu/source-manifest.json'
    manifest = json.loads(mp.read_text(encoding='utf-8'))
    for name, mark in MARKS.items():
        key = 'ToolbarVisibility' + name
        path = OUT / (key + '.svg')
        svg = toolbar_svg(key, mark)
        path.write_text(svg, encoding='utf-8', newline='\n')
        manifest['authored_symbols'][key] = {'symbol': key, 'label': name, 'style': 'faceted-toolbar-visibility-v1', 'semantic_source': 'locally installed Matrix toolbar command labels and macros', 'palette': palette(svg), 'mapping': 'authored-command-symbol', 'sha256': hashlib.sha256(path.read_bytes()).hexdigest()}
    mp.write_text(json.dumps(manifest, ensure_ascii=False, indent=2) + '\n', encoding='utf-8')

if __name__ == '__main__':
    main()
