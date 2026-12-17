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
import om9_live_menu as m
from om9_mcp_client import Client


class TestLiveAnswer(unittest.TestCase):
    def test_one_call_and_no_replay_on_error(self):
        req = dict(id=8, method='tools/call', params=dict(name='om9_command', arguments={'text':'1.25'}))
        for response in [m.text_result(req, 'ok'), m.text_result(req, 'No OM9 prompt is active.', True),
                         {'error': {'message': 'timeout'}}]:
            with patch.object(m, 'rpc', return_value=response) as rpc:
                self.assertEqual(m.handle(None, None, req), response)
                self.assertEqual(rpc.call_count, 1)
                self.assertEqual(rpc.call_args.args[1]['params']['name'], 'om9_answer')
        with patch.object(m, 'rpc') as rpc:
            for text in ['Save', 'Open', 'Delete all', 'a/b', 'Run script']:
                req['params']['arguments']['text'] = text
                self.assertTrue(m.handle(None, None, req)['result']['isError'])
            rpc.assert_not_called()


class TestMenu(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.catalog=m.Catalog()
        os.environ.update(PATH=m.env['PATH'],RUST_MIN_STACK='16777216',OM9_CONFIG_DIR=str(m.PROFILE))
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
        req=dict(jsonrpc='2.0',id=31,method='tools/call',params=dict(name='om9_'+name,arguments=params))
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
        self.assertEqual(self.call('menu',feature='Cylinder')['route'],'OM9-SOLID-016')
        self.assertEqual(self.call('menu',feature='gvSweep2History')['route'],'OM9-SURFACE-104')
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
        s=self.step('Circle',[4,0,0],'1')
        self.assertEqual(s['objects_total'],1)
        self.call('select',ids=[s['objects'][0]['id']])
        s=self.step('Mirror','Copy=Yes','YAxis')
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
                reply=self.om.tool('om9_export_stl',path=str(path))
                self.assertFalse(reply['is_error'])
                tris=struct.iter_unpack('<12fH',path.read_bytes()[84:])
                xs=[x for tri in tris for x in tri[3:12:3]]
                centers.append(round((min(xs)+max(xs))/2,4))
        self.assertEqual(sorted(centers),[-4.,4.])
        self.assertEqual(len({o['id'] for o in s['objects']}),2)
        for o in s['objects']:
            self.assertEqual(o['layer'],'Gem 01')
            self.assertEqual(o['extensions']['om9.gem']['payload']['spec']['width_mm'],1.5)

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
