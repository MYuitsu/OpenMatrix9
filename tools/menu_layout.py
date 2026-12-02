"""Look up the command IDs used to generate a menu's authored artwork."""
import json
from pathlib import Path


def menu_commands(resources, *names):
    layout = json.loads((Path(resources) / 'menu/layout.json').read_text(encoding='utf-8'))
    groups = [menu for menu in layout['menus'] if menu['name'] in names]
    if len(groups) != 1:
        raise ValueError(f'Expected one menu matching {names}')
    return groups[0]['commands']
