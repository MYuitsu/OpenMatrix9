# SPDX-License-Identifier: LGPL-2.1-or-later
"""Run with Python 3.11+ in the checkout. Uses only an isolated headless Controller."""
import os
import struct
import tempfile
import collections
import json
import sys
import unittest
from unittest.mock import patch
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import lamynus_live_menu as m
from lamynus_mcp_client import Client


class TestDiscovery(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.catalog = m.Catalog()

    def first(self, query, **filters):
        result = self.catalog.search(dict(query=query, limit=1, **filters))
        self.assertTrue(result['commands'], query)
        return result['commands'][0]

    def test_help_and_exact_ids(self):
        for code in self.catalog.entries:
            row = self.first(code)
            self.assertEqual((row['feature'], row['match']), (code, 'exact'))
            self.assertTrue(row['summary'].strip(), code)
            detail = self.catalog.search(dict(feature=code))
            self.assertEqual(row['summary'], detail['summary'])
            if detail.get('steps'):
                self.assertEqual(row['first_step'], detail['steps'][0])
        self.assertIn('YAxis', self.first('Mirror')['shortcut'])
        self.assertEqual(self.first('LAMYNUS-SOLID-016')['feature'], 'SolidCylinder')
        self.assertEqual(self.first('gvSweep2History')['feature'], 'Sweep2History')

    def test_task_examples(self):
        rows = json.loads(Path(m.__file__).with_name('lamynus_live_help.json').read_text(encoding='utf8'))
        for feature, info in rows.items():
            for term in info.get('terms', []):
                with self.subTest(term=term):
                    self.assertEqual(self.first(term)['feature'], feature)

    def test_specificity(self):
        for query, code in [
            ('ve duong thang', 'CurveLineSingleLine'),
            ('draw a circle', 'CurveCircleCenterRadius'),
            ('vẽ một hình tròn', 'CurveCircleCenterRadius'),
            ('nhẫn', 'TopIconRingRail'),
            ('nhân bản', 'TopIconDuplicate'),
            ('tạo nhẫn trơn', 'ClayooCreationRing'),
            ('đo khoảng cách giữa hai điểm', 'AnalyzeDistance'),
            ('rai da theo duong cong', 'BuilderGemOnCrv'),
            ('rải đá theo đường cong nâng cao', 'BuilderGemOnCrvAdvanced'),
            ('rai da nhieu hang', 'BuilderGemOnCrvMulti'),
            ('đối xứng bốn góc', 'BuilderQuadFlip'),
            ('Sweep2', 'SurfaceSweepSweep2Rails'),
            ('sweep 2 history', 'Sweep2History'),
            ('ống theo đường cong', 'SolidPipe'),
        ]:
            self.assertEqual(self.first(query)['feature'], code, query)
        self.assertEqual(self.first('Pipe', menu='SubD')['feature'], 'ClayooCreationPipe')
        self.assertEqual(self.first('rải đá', menu='Đá')['feature'], 'BuilderGemOnCrv')
        self.assertEqual(self.first('Offset', menu='duong cong')['feature'], 'CurveOffsetCurve')
        for text in ('rải đá không mesh', 'FileSave', '...', 'unknown query'):
            self.assertEqual(self.catalog.search(dict(query=text))['total'], 0)

    def test_shortcuts_filters_and_paging(self):
        hits = self.catalog.search(dict(query='Ring Rail', limit=1))
        self.assertEqual(hits['commands'][0]['feature'], 'TopIconRingRail')
        self.assertEqual(hits['ambiguous'], ['BuilderRingRail', 'TopIconRingRail'])
        self.assertEqual(self.first('Ring Rail', menu='Tools')['feature'], 'BuilderRingRail')
        all_hits = self.catalog.search(dict(query='đá', limit=100))
        self.assertEqual(self.catalog.search(dict(query='đá'))['commands'], all_hits['commands'][:5])
        self.assertEqual(self.catalog.search(dict(query='đá', offset=3, limit=4))['commands'],
                         all_hits['commands'][3:7])
        self.assertEqual(self.catalog.search(dict(menu='Quick'))['commands'][0]['feature'],
                         'TopIconDuplicate')

    def test_search_is_local_and_never_extends_dispatch(self):
        with patch.object(m, 'rpc') as rpc:
            req = dict(id=3, method='tools/call', params=dict(
                name='lamynus_menu', arguments=dict(query='rải đá nhiều hàng')))
            reply = m.handle(None, self.catalog, req)['result']
            self.assertFalse(reply['isError'])
            for text in ('rải đá nhiều hàng', 'Ring Rail', 'Offset', 'FileSave'):
                with self.assertRaises(ValueError):
                    m.forward(self.catalog, 'lamynus_dispatch', dict(feature=text, origin='menu'))
            rpc.assert_not_called()


class TestLiveAnswer(unittest.TestCase):
    def test_one_call_and_no_replay_on_error(self):
        req = dict(id=8, method='tools/call', params=dict(name='lamynus_command', arguments={'text':'1.25'}))
        for response in [m.text_result(req, 'ok'), m.text_result(req, 'No Lamynus prompt is active.', True),
                         {'error': {'message': 'timeout'}}]:
            with patch.object(m, 'rpc', return_value=response) as rpc:
                self.assertEqual(m.handle(None, None, req), response)
                self.assertEqual(rpc.call_count, 1)
                self.assertEqual(rpc.call_args.args[1]['params']['name'], 'lamynus_answer')
        with patch.object(m, 'rpc') as rpc:
            for text in ['Save', 'Open', 'Delete all', 'a/b', 'Run script']:
                req['params']['arguments']['text'] = text
                self.assertTrue(m.handle(None, None, req)['result']['isError'])
            rpc.assert_not_called()


class TestMenu(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.catalog=m.Catalog()
        os.environ.update(PATH=m.env['PATH'],RUST_MIN_STACK='16777216',LAMYNUS_CONFIG_DIR=str(m.PROFILE))
        cls.om=Client(str(m.server))

    @classmethod
    def tearDownClass(cls):
        cls.om.close()

    def setUp(self):
        self.fresh()

    def fresh(self):
        r=self.om.new(load_addons=True,addons_dir=str(m.PROFILE))
        self.assertEqual(r['data']['objects_total'],0)

    def tool(self, name, **params):
        req=dict(jsonrpc='2.0',id=31,method='tools/call',params=dict(name='lamynus_'+name,arguments=params))
        return m.handle(self.om.proc,self.catalog,req)['result']

    def call(self,name,**params):
        result=self.tool(name,**params)
        line=result['content'][0]['text']
        self.assertFalse(result.get('isError'),line[:140])
        obj=json.loads(line)
        self.assertTrue(obj.get('result',{}).get('ok',True),(name,params,obj.get('result')))
        return obj.get('state',obj)

    def state(self):
        return self.call('state',limit=200)

    def step(self,feature,*steps):
        s=self.call('dispatch',feature=feature,origin='menu')
        for arg in steps:
            if isinstance(arg,list):
                s=self.call('point',point=arg)
            else:
                s=self.call('command',text=arg)
        return s

    def test_catalog(self):
        about=self.call('menu')
        self.assertGreaterEqual(about['unique'],374)
        self.assertEqual(self.call('menu',feature='Mirror')['feature'],'TopIconMirror')
        self.assertIn('Thickness',[v['option'] for v in self.call('menu',feature='Bezel')['settings']])
        self.assertEqual(self.call('menu',feature='Cylinder')['route'],'LAMYNUS-SOLID-016')
        self.assertEqual(self.call('menu',feature='gvSweep2History')['route'],'LAMYNUS-SURFACE-104')
        self.assertEqual(self.call('menu',feature='Sweep2')['route'],'SurfaceSweepSweep2Rails')
        self.assertEqual(self.call('menu',menu='Clayoo')['total'],about['menus']['SubD'])
        self.assertGreaterEqual(self.call('menu',query='array',menu='Transform')['total'],6)
        for code in self.catalog.entries:
            self.assertEqual(self.catalog.resolve(code)['feature'],code)

    def test_safety(self):
        for name,args in [('open',{}),('save',{}),('export_stl',{}),('command',dict(text='Open')),
                          ('dispatch',dict(feature='FileSave')),('dispatch',dict(feature='OthersLoadStyle')),
                          ('dispatch',dict(feature='BuilderBezel',origin='cmd')),
                          ('dispatch',dict(feature='Offset')),('command',dict(text='Mirror')),
                          ('select',dict(ids=['bad'])),('select',dict(all=1)),
                          ('point',dict(point=[True,0,1])),('state',dict(limit=5001))]:
            self.assertTrue(self.tool(name,**args)['isError'],(name,args))
        self.step('Circle')
        for text in ['SaveAs','Open','a\nb','C:/file','../foo']:
            self.assertTrue(self.tool('command',text=text)['isError'])
        self.assertEqual(self.state()['objects_total'],0)

    def test_circle_mirror(self):
        circle=self.call('menu',query='ve duong tron',limit=1)['commands'][0]
        s=self.step(circle['feature'],[4,0,0],'1')
        self.assertEqual(s['objects_total'],1)
        self.call('select',ids=[s['objects'][0]['id']])
        mirror=self.call('menu',query='đối xứng giữ bản gốc',limit=1)['commands'][0]
        s=self.step(mirror['feature'],'Copy=Yes','YAxis')
        self.assertEqual(s['objects_total'],2,s['command'])
        self.assertEqual(sorted(o['geometry']['value']['Curve']['Circle']['center'][0]
                                for o in s['objects']),[-4.,4.])
        self.assertEqual(self.call('undo')['objects_total'],1)
        self.assertEqual(self.call('redo')['objects_total'],2)

    def test_bezel(self):
        s=self.step('BuilderGemLoader','Cut=Diamond','Shape=Round','Size=6.3','Depth=3.78','BRep=No',[0,0,14.617264],'')
        self.assertEqual(s['objects_total'],1)
        self.call('select',labels=[s['objects'][0]['label']])
        s=self.step('Bezel','Thickness=0.4','Height=1.2','Lip=0.1','')
        self.assertEqual(sorted(o['label'] for o in s['objects']),['Bezel','Finger Rail','Round Diamond Cut'])
        bezel=next(o for o in s['objects'] if o['label']=='Bezel')
        self.assertGreater(bezel['geometry']['faces'],0)
        self.assertEqual(self.call('undo')['objects_total'],1)

    def test_array(self):
        self.step('Circle',[0,0,0],'1')
        self.call('select',all=True)
        s=self.step('ArrayLinear','3',[0,0,0],[5,0,0])
        self.assertEqual(s['objects_total'],3,s['command'])

    def test_mirror_stone(self):
        s=self.step('BuilderGemLoader','Shape=Round','Size=1.5','BRep=No',[4,0,0],'')
        self.assertEqual(s['objects_total'],1)
        self.call('select',all=True)
        s=self.step('Mirror','Copy=Yes','YAxis')
        self.assertEqual(s['objects_total'],2)
        # Mirror can bake the reflection into mesh coordinates. Check world vertices
        # through a test-only export in the isolated host, never the live adapter.
        centers=[]
        with tempfile.TemporaryDirectory() as tmp:
            for i, stone in enumerate(s['objects']):
                self.call('select',ids=[stone['id']])
                path=Path(tmp)/f'stone{i}.stl'
                reply=self.om.tool('lamynus_export_stl',path=str(path))
                self.assertFalse(reply['is_error'])
                tris=struct.iter_unpack('<12fH',path.read_bytes()[84:])
                xs=[x for tri in tris for x in tri[3:12:3]]
                centers.append(round((min(xs)+max(xs))/2,4))
        self.assertEqual(sorted(centers),[-4.,4.])
        self.assertEqual(len({o['id'] for o in s['objects']}),2)
        for o in s['objects']:
            self.assertEqual(o['layer'],'Gem 01')
            self.assertEqual(o['extensions']['lamynus.gem']['payload']['spec']['width_mm'],1.5)

    def test_measure(self):
        s=self.step('AnalyzeDistance',[0,0,0],[3,4,0])
        self.assertFalse(s['command']['running'],s['command'])
        self.assertEqual(s['objects_total'],0)

    def test_routes(self):
        errors={}
        checked=collections.Counter()
        for code in self.catalog.entries:
            self.fresh()
            if code == 'Sweep2History':
                # The history command rejects an empty selection. Check that refusal
                # and dispatch again with the two rails and their section in order.
                reply=json.loads(self.tool('dispatch',feature=code,origin='menu')['content'][0]['text'])
                self.assertEqual(reply['result']['error'],'invalid rail and profile selection')
                ids=[]
                for a,b in [([0,0,0],[10,0,0]),([0,10,0],[10,10,0]),([0,0,0],[0,10,0])]:
                    state=self.step('CurveLineSingleLine',a,b)
                    ids.append(next(o['id'] for o in state['objects'] if o['id'] not in ids))
                self.call('select',ids=ids)
            result=self.tool('dispatch',feature=code,origin='menu')
            reply=json.loads(result['content'][0]['text'])
            status=reply.get('result',{})
            if status.get('ok') is True:
                checked['accepted']+=1
            elif status.get('error') in {'missing fit bounds','missing selection bounds','missing bounding box selection','missing length selection','invalid one curve selection','missing spotlight','invalid join selection','invalid select one circle or arc','invalid select one annotation'}:
                checked['precondition']+=1
            else:
                errors[code]=status
        print('Dispatch results',checked)
        self.assertEqual(errors,{})


if __name__=='__main__':
    unittest.main(verbosity=2)
