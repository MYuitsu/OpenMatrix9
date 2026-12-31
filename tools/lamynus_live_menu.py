# SPDX-License-Identifier: LGPL-2.1-or-later
"""Local MCP stdio adapter for the Lamynus Jewelry profile. Geometry stays in Lamynus."""
from collections import Counter, defaultdict
import json
import math
import os
from pathlib import Path
import re
import subprocess
import sys
import tomllib
import unicodedata
from uuid import UUID

ROOT = Path(__file__).resolve().parents[1]
MATRIX = Path('extensions/user/lamynus_matrix')
PROFILE = Path(os.environ.get('LAMYNUS_LIVE_PROFILE', ROOT / 'build/logs/pr11-runtime/live'))
DEMO = ROOT / 'build/DDLR-651/ChatGPT'
server = Path(os.environ.get('LAMYNUS_LIVE_EXECUTABLE', ROOT / 'target/release/lamynus.exe'))
if not server.is_file():
    server = ROOT / 'target/debug/lamynus.exe'
env = os.environ.copy()
env.update(LOCALAPPDATA=str(ROOT / 'build/logs/menu-DDLR-651/private-chatgpt'),
           RUST_MIN_STACK='16777216', PATH=str(server.parent) + os.pathsep + env['PATH'])
for key in ('CONTROL_PLANE_API_KEY', 'OPENAI_API_KEY'):
    env.pop(key, None)

TOOLS = {'lamynus_state', 'lamynus_dispatch', 'lamynus_select', 'lamynus_point', 'lamynus_command',
         'lamynus_undo', 'lamynus_redo'}
FILE_INPUT = {'SurfaceHeightfieldfromImage', 'BuilderImageTrace', 'OthersSaveStyle', 'OthersLoadStyle'}
MENU_TOOL = {
    'name': 'lamynus_menu',
    'description': ('Find Lamynus commands by task in Vietnamese or English. Try query with limit=3. '
                    'Exact names come first, then direct tools for the task. Check summary, first_step, '
                    'shortcut and tip against your inputs. Use feature for steps and settings. No args lists groups. '
                    'Read-only catalog, does not inspect the current selection.'),
    'annotations': {'readOnlyHint': True, 'openWorldHint': False},
    'inputSchema': {'type': 'object', 'additionalProperties': False, 'properties': {
        'menu': {'type': 'string', 'description': 'Restrict results to one group, e.g. Gems or Curve.'},
        'query': {'type': 'string', 'description': 'Short task, name, alias or ID, e.g. rải đá nhiều hàng, gem on curve, Mirror.'},
        'feature': {'type': 'string', 'description': 'Exact feature ID for full help instead of search.'},
        'offset': {'type': 'integer', 'minimum': 0},
        'limit': {'type': 'integer', 'minimum': 1, 'maximum': 100,
                  'description': 'Defaults to 5 search results or 40 items when browsing a menu.'},
    }},
}


def folded(value):
    return unicodedata.normalize('NFKD', value.casefold().replace('đ', 'd'))


def normal(value):
    return ''.join(c for c in folded(value) if c.isalnum())


def words(value):
    plain = ''.join(c for c in folded(value) if not unicodedata.combining(c))
    # Accept unaccented input, but keep "nhẫn" distinct from "nhân" when given.
    return frozenset(re.findall(r'[^\W_]+', plain + ' ' + unicodedata.normalize('NFC', value.casefold())))


MATCH_ORDER = ('exact', 'task', 'keywords', 'name', 'summary')


def menu_key(value):
    key = normal(value)
    return {'clayoo': 'subd', 'setting': 'settings', 'top11': 'quick', 'gem': 'gems',
            'cutter': 'cutters', 'art': 'emboss'}.get(key, key)


class Catalog:
    def __init__(self, profile=PROFILE):
        layout = json.loads((ROOT / 'Resources/menu/layout.json').read_text(encoding='utf8'))
        package = profile / MATRIX
        if profile == PROFILE and 'LAMYNUS_LIVE_PROFILE' not in os.environ and not package.exists():
            # A clean checkout can still search the shipped catalog without a local DLL.
            package = ROOT / 'addons/matrix/addon'
        path = package / 'lamynus_addon.toml'
        with path.open('rb') as f:
            manifest = tomllib.load(f)
        if manifest.get('id') != 'lamynus_matrix':
            raise ValueError('Expected the standard Lamynus Jewelry manifest')
        self.version = manifest['version']
        vi = package / 'lang/vi.toml'
        locale = tomllib.loads(vi.read_text(encoding='utf8')) if vi.is_file() else {}
        labels = locale.get('commands', {})
        self.menu_names = {normal(label): menu_key(name)
                           for name, label in locale.get('menus', {}).items()}
        help_rows = json.loads(Path(__file__).with_name('lamynus_live_help.json').read_text(encoding='utf8'))
        routes = json.loads(Path(__file__).with_name('lamynus_live_routes.json').read_text())
        groups = defaultdict(list)
        for group in [dict(name='Quick', commands=layout['quick']), *layout['menus']]:
            name = {'Clayoo': 'SubD', 'Emboss': 'Art'}.get(group['name'], group['name'])
            for code in group['commands']:
                groups[code].append(name)
        self.entries = {}
        self.index = {}
        self.aliases = defaultdict(set)
        self.settings = defaultdict(list)
        self.commands = {row['id']: row for row in manifest['commands']}
        # The menu keeps its icon IDs. Resolve the renamed SubD provider once
        # so menu dispatch, help, options and both spellings agree.
        renamed = {}
        for row in manifest['commands']:
            code = row['id']
            if code.startswith('TSClay'):
                for alias in row.get('aliases', []):
                    if alias in groups and alias.startswith('Clayoo') and alias not in self.commands:
                        self.commands[alias] = row
                        renamed[alias] = code
            if code in ('BuilderBailCreator', 'BuilderGallery') and code not in groups:
                groups[code].append('Builder')
        # Extra Matrix items can appear in submenus outside the icon strip.
        if 'CurveMeanCurve' in self.commands and 'CurveMeanCurve' not in groups:
            groups['CurveMeanCurve'].append('Curve')
        # Native Surface submenu. Its icon is shared with the ordinary add-on Sweep 2.
        groups['Sweep2History'].append('Surface')
        self.commands['Sweep2History'] = dict(
            label='Sweep 2 History', aliases=['gvSweep2History'],
            summary='Sweep selected cross sections between two rails with History.',
            steps=['Select the inner rail, outside rail and ordered sections.',
                   'For the linked ring use four open sections from inner to outer at 12, 3, 6 and 9.',
                   'Set Closed=Yes and Flip=No, then press Enter. Repeat for the other side.'],
            options=['Closed', 'Flip', 'Slash'])
        self.excluded = {}
        for code, menus in groups.items():
            row = self.commands.get(code, {})
            if 'File' in menus or code in FILE_INPUT:
                self.excluded[code] = 'file access'
                continue
            if code not in routes and (not row or row.get('builtin')):
                self.excluded[code] = 'no verified menu route'
                continue
            label = row.get('label') or re.sub(r'(?<=[a-z])(?=[A-Z])', ' ', code)
            route = routes.get(code, renamed.get(code, code))
            aliases = row.get('aliases', [])
            help_row = help_rows.get(code, {})
            summary = row.get('summary') or help_row.get('summary') or labels.get(code, label)
            entry = dict(feature=code, label=label, menus=menus, aliases=aliases,
                         route=route, summary=summary)
            if row.get('steps'):
                entry['first_step'] = row['steps'][0]
            for field in ('shortcut', 'tip'):
                if field in help_row:
                    entry[field] = help_row[field]
            self.entries[code] = entry
            # Search phrases and translated labels must never become dispatch aliases.
            names = {normal(v) for v in [code, label, route, *aliases]} - {''}
            for name in names:
                self.aliases[name].add(code)
            phrases = [labels.get(code, ''), *help_row.get('terms', [])]
            title = words(' '.join([label, *aliases, *phrases]))
            self.index[code] = (set(map(menu_key, menus)), names,
                                {normal(v) for v in phrases} - {''}, title, title | words(summary))
        for opt in manifest.get('settings', []):
            for code in opt.get('commands', []):
                if opt.get('option'):
                    self.settings[code].append({k: opt[k] for k in
                        ('option','type','default','min','max','choices','unit') if k in opt})

    def resolve(self, feature):
        if not isinstance(feature, str) or not 0 < len(feature) <= 128:
            raise ValueError('Expected a menu command ID')
        if feature in self.entries:
            return self.entries[feature]
        matches = self.aliases.get(normal(feature), set())
        if len(matches) > 1:
            raise ValueError('Ambiguous name. Choose one of ' + ', '.join(sorted(matches)))
        if not matches:
            raise ValueError('Unavailable command. Use lamynus_menu to find an enabled menu ID.')
        return self.entries[next(iter(matches))]

    def ranked(self, group, text):
        query = normal(text)
        # Ignore a leading drawing verb, retaining qualifiers such as Multi or History.
        task = re.sub(r'^(?:(?:vẽ|ve|tạo|tao|dựng|dung)(?: (?:một|mot))?|(?:draw|create|make)(?: an?)?)\s+',
                      '', text, flags=re.IGNORECASE)
        key, tokens = normal(task), words(task)
        if text and not key:
            return
        hits = []
        for code, entry in self.entries.items():
            groups, names, phrases, title, purpose = self.index[code]
            if group and group not in groups:
                continue
            if not query:
                yield entry
                continue
            if query in names:
                match = 'exact'
            elif key in names or ((query in phrases or key in phrases) and tokens <= title):
                match = 'task'
            elif tokens <= title:
                match = 'keywords'
            elif any(query in name for name in names):
                match = 'name'
            elif tokens <= purpose:
                match = 'summary'
            else:
                continue
            # Prefer a direct shortcut over setup-heavy alternatives only for
            # comparable matches. Stable sort preserves menu order on ties.
            score = (MATCH_ORDER.index(match), 'quick' not in groups, 'shortcut' not in entry)
            hits.append((score, entry, match))
        for _, entry, match in sorted(hits, key=lambda hit: hit[0]):
            yield dict(entry, match=match)

    def search(self, args):
        if not isinstance(args, dict) or set(args) - set(MENU_TOOL['inputSchema']['properties']):
            raise ValueError('Invalid menu filters')
        start, count = args.get('offset', 0), args.get('limit', 5 if args.get('query') else 40)
        if type(start) != int or start < 0 or type(count) != int or not 1 <= count <= 100:
            raise ValueError('Invalid pagination')
        if not all(isinstance(args.get(k,''), str) for k in ('menu','feature','query')):
            raise ValueError('Expected text filters')
        if 'feature' in args:
            entry = self.resolve(args['feature'])
            code = entry['feature']
            row = self.commands.get(code, {})
            return {**entry, **{k: row[k] for k in ('summary','steps','options') if k in row},
                    'settings': self.settings.get(row.get('id', code), [])}
        group, query = menu_key(args.get('menu','')), args.get('query','').strip()
        group = self.menu_names.get(group, group)
        if not group and not query:
            return dict(version=self.version, unique=len(self.entries),
                        menus=dict(Counter(m for e in self.entries.values() for m in e['menus'])),
                        excluded=len(self.excluded))
        hits = list(self.ranked(group, query))
        result = dict(total=len(hits), offset=start, commands=hits[start:start+count])
        ambiguous = self.aliases.get(normal(query), set())
        if len(ambiguous) > 1:
            result['ambiguous'] = sorted(ambiguous)
        return result


def text_result(req, value, error=False):
    data = value if isinstance(value,str) else json.dumps(value, ensure_ascii=False)
    return {'jsonrpc':'2.0','id':req.get('id'),
            'result':{'isError':error,'content':[{'type':'text','text':data}]}}


def rpc(child, req):
    child.stdin.write(json.dumps(req, allow_nan=False)+'\n')
    child.stdin.flush()
    reply = child.stdout.readline()
    if not reply:
        raise RuntimeError('Lamynus closed the MCP stream. Check the live window before retrying.')
    return json.loads(reply)


def simple_id(value):
    return isinstance(value, str) and str(UUID(value)) == value.lower()


def selection(args):
    fields = {'ids','labels','all','clear','subobjects','clear_subobjects','append_subobjects'}
    if not args or set(args)-fields:
        return False
    for key in ('all','clear','clear_subobjects','append_subobjects'):
        if key in args and type(args[key]) != bool:
            return False
    for key in ('ids','labels','subobjects'):
        items = args.get(key, [])
        if not isinstance(items,list) or len(items)>5000:
            return False
    if not all(simple_id(v) for v in args.get('ids', [])):
        return False
    if not all(isinstance(v,str) and 0<len(v)<=256 for v in args.get('labels', [])):
        return False
    for part in args.get('subobjects', []):
        if not isinstance(part,dict) or set(part)-{'id','label','kind','sub_id','index','a','b'}:
            return False
        if part.get('kind') not in ('brep_edge','brep_face','brep_vertex','mesh_face',
                                    'mesh_edge','mesh_vertex','cloud_point'):
            return False
        if 'id' in part and not simple_id(part['id']):
            return False
        if any(type(part[k])!=int or part[k]<0 for k in ('index','a','b') if k in part):
            return False
        if any(not isinstance(part[k],str) or len(part[k])>256 for k in ('label','sub_id') if k in part):
            return False
    return True


def direct_input(line):
    return line in ('Cancel','Delete') or bool(re.fullmatch(r'Layer=\d{1,3}',line))


def valid_input(line):
    # CMD receives one option, coordinate, text or answer. Never pass arbitrary idle commands.
    if not isinstance(line,str) or len(line)>512 or not line.isprintable():
        return False
    if direct_input(line):
        return True
    if any(c in line for c in '\\/:;|') or '..' in line:
        return False
    if re.match(r'(?i)^[ _!-]*(?:file|open|save(?:as)?|export|import|write|loadstyle|run|script|print|new|quit|exit|delete|purge)(?:\s|$)',line):
        return False
    return True


def legacy_prompt_active(child):
    req = {'jsonrpc':'2.0','id':0,'method':'tools/call',
           'params':{'name':'lamynus_state','arguments':{'limit':1}}}
    response = rpc(child, req).get('result', {})
    if response.get('isError') or not response.get('content'):
        return False
    state = json.loads(response['content'][0]['text'])
    command = state.get('command', {})
    # Legacy interactive sessions (e.g. Circle) may report running=false while
    # requesting a point or radius. A bare Command: prompt is not an input step.
    prompt = command.get('prompt', '').strip()
    return command.get('running') is True or prompt not in ('', 'Command:', 'Lệnh:')


def forward(catalog, name, args):
    if not isinstance(args,dict) or name not in TOOLS:
        raise ValueError('Tool unavailable in this local Lamynus profile')
    value = ''
    if name=='lamynus_dispatch':
        if set(args)-{'feature','origin'} or args.get('origin','menu')!='menu':
            raise ValueError('Only menu dispatch is available')
        e = catalog.resolve(args.get('feature'))
        return {'feature':e['route'],'origin':'menu'}, e['label']+' / '+e['feature']
    if name=='lamynus_command':
        value=args.get('text')
        valid = set(args)=={'text'} and valid_input(value)
        value=value or 'Enter'
    elif name=='lamynus_point':
        p=args.get('point')
        valid = set(args)=={'point'} and isinstance(p,list) and len(p)==3 and all(
            type(x) in (int,float) and math.isfinite(x) and abs(x)<=1e6 for x in p)
        value=str(p)
    elif name=='lamynus_state':
        limit=args.get('limit',100)
        valid=set(args)<={'limit'} and type(limit)==int and 1<=limit<=5000
    elif name=='lamynus_select':
        valid=selection(args)
        value='Selection'
    else:
        valid=not args
    if not valid:
        raise ValueError('Invalid input or idle command. Start with lamynus_dispatch and read lamynus_state.')
    return args,value


def handle(child, catalog, req, note=None):
    method = req.get('method')
    if method=='ping':
        return {'jsonrpc':'2.0','id':req.get('id'),'result':{}}
    if method not in ('initialize','tools/list','tools/call'):
        return {'jsonrpc':'2.0','id':req.get('id'),'error':{'code':-32601,'message':'Unknown method'}}
    if method=='tools/call':
        params=req.get('params',{})
        name=params.get('name')
        args=params.get('arguments',{})
        try:
            if name=='lamynus_menu':
                return text_result(req,catalog.search(args))
            args,label=forward(catalog,name,args)
        except (ValueError, TypeError, OverflowError) as exc:
            return text_result(req,str(exc),True)
        req={**req,'params':{'name':name,'arguments':args}}
        if note and name!='lamynus_state':
            try:
                note.write_text(name+'   '+label[:85],encoding='utf8')
            except OSError:
                pass
    if method=='tools/call' and name=='lamynus_command' and not direct_input(args['text']):
        # The live window checks the prompt and consumes the answer atomically.
        # Only an explicit unsupported-tool response permits a legacy retry.
        answer = rpc(child, {**req, 'params':{'name':'lamynus_answer','arguments':args}})
        reply = answer.get('result', {})
        if not (reply.get('isError') is True and reply.get('content') == [
                {'type':'text', 'text':'unknown tool `lamynus_answer`'}]):
            return answer
        if not legacy_prompt_active(child):
            return text_result(req,'No Lamynus prompt is active.',True)
    result=rpc(child,req)
    if 'result' not in result:
        return result
    if method=='tools/list':
        tools=[t for t in result['result']['tools'] if t['name'] in TOOLS]
        for tool in tools:
            name=tool['name']
            tool['annotations']={'readOnlyHint':name=='lamynus_state','openWorldHint':False}
            schema=tool['inputSchema']
            schema['additionalProperties']=False
            if name=='lamynus_dispatch':
                schema['properties']['origin']['enum']=['menu']
                tool['description']='Run the exact feature returned by lamynus_menu with origin menu. Never dispatch a task description. Check result.ok and the next prompt.'
            if name=='lamynus_command':
                schema['required']=['text']
                tool['description']='Answer the active Lamynus prompt. Empty text means Enter. Cancel aborts. Layer=N selects a layer. Delete removes the selection and requires user permission.'
        result['result']['tools']=[MENU_TOOL,*tools]
    if method=='initialize':
        result['result']['instructions']=('Read lamynus_state first. Search lamynus_menu by task with limit=3. '
            'Prefer a direct command or array when inputs and required output match. '
            'Resolve ambiguity by feature ID. Check the returned prompt before each answer. '
            'Use lamynus_dispatch with origin menu. Ask before deleting geometry. No file or export tools.')
    return result


def main():
    sys.stdin.reconfigure(encoding='utf8')
    sys.stdout.reconfigure(encoding='utf8')
    catalog=Catalog()
    with subprocess.Popen([str(server),'--mcp-live'],cwd=ROOT,env=env,stdin=subprocess.PIPE,
                          stdout=subprocess.PIPE,text=True,encoding='utf8') as child:
        try:
            for line in sys.stdin:
                try:
                    req=json.loads(line)
                    if not isinstance(req,dict) or 'id' not in req:
                        continue
                    answer=handle(child,catalog,req,DEMO/'last-command.txt')
                except (ValueError,TypeError,AttributeError):
                    answer={'jsonrpc':'2.0','id':None,'error':{'code':-32600,'message':'Invalid request'}}
                print(json.dumps(answer,allow_nan=False),flush=True)
        finally:
            child.stdin.close()


if __name__=='__main__':
    main()
