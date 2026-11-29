#!/usr/bin/env python3
"""Synthetic receipts test the auditor only, never product acceptance."""
import copy
import gzip
import hashlib
import importlib.util
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch


def module(name,file):
    s=importlib.util.spec_from_file_location(name,Path(__file__).with_name(file))
    m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m


E=module('test_plan_evidence','evidence.py')
T=module('test_plan_inventory_helpers','test_inventory.py')


class EvidenceTests(unittest.TestCase):
    def setUp(self):
        target=E.I.ROOT/'target';target.mkdir(exist_ok=True)
        self.tmp=tempfile.TemporaryDirectory(prefix='evidence-unit-',dir=target)
        self.addCleanup(self.tmp.cleanup);self.folder=Path(self.tmp.name)
        self.serial=0
        self.hashes={'crates/mr-codec/src/example.rs':'a'*64}
        self.data={'version':1,'runtime_files':self.hashes,'baseline':{
            'commit':'b'*40,'runtime_files':self.hashes,'run':self.record(E.I.PUBLIC,'FAIL')},
            'private_red':[{'test':n,'commit':'b'*40,'runtime_files':self.hashes,
                            'run':self.record([n],'FAIL')} for n in E.I.PRIVATE],
            'proof':self.artifact('\n'.join('## '+h+'\nSynthetic unit-test body.\n' for h in E.PROOF_SECTIONS)),
            'mutations':[]}
        for name,tests in E.MUTANTS.items():
            self.data['mutations'].append({'id':name,'base_commit':'c'*40,
                'patch':self.artifact('diff --git a/crates/mr-codec/src/example.rs b/crates/mr-codec/src/example.rs\n--- a/crates/mr-codec/src/example.rs\n+++ b/crates/mr-codec/src/example.rs\n@@ -1 +1 @@\n-good\n+bad\n'),
                'control':self.record(tests[:1],'PASS'), 'mutant':self.record(tests[:1],'FAIL'),
                'discriminator':tests[0], 'decisive_assertion':T.assertion(tests[0])})

    def artifact(self,text):
        self.serial+=1;p=self.folder/f'{self.serial}.txt.gz'
        p.write_bytes(gzip.compress(text.encode(),mtime=0))
        return {'path':p.name,'sha256':hashlib.sha256(text.encode()).hexdigest()}

    def record(self,names,state):
        text=T.log(names,state)
        record={'names':names,'exit_code':100 if state=='FAIL' else 0,
                'discovery':self.artifact(json.dumps(T.discovery(names))), 'log':self.artifact(text)}
        if state=='FAIL':record['assertions']={' '.join(E.I.location(n)):T.assertion(n) for n in names}
        return record

    def check(self,data):
        with patch.object(E,'runtime_files',return_value=self.hashes),patch.object(E,'checkpoint'):
            return E.audit(data,self.folder,E.I.ROOT)

    def test_control(self):
        self.assertEqual(self.check(self.data),{'public_red':19,'private_red':3,'mutants':8,'proof_sections':8})

    def test_needs_projection_discriminator_ownership(self):
        for name in ['w14s2_plan_needs','w14s2_plan_actual_parity','w14s2_plan_invariant_faults']:
            d=copy.deepcopy(self.data)
            m=next(x for x in d['mutations'] if x['id']=='needs-parent-or-letter-order')
            m['control']=self.record([name],'PASS');m['mutant']=self.record([name],'FAIL')
            m['discriminator']=name;m['decisive_assertion']=T.assertion(name)
            with self.subTest(name=name):self.check(d)
        name='w14s2_plan_root_hot'
        m['control']=self.record([name],'PASS');m['mutant']=self.record([name],'FAIL')
        m['discriminator']=name;m['decisive_assertion']=T.assertion(name)
        with self.assertRaises(ValueError):self.check(d)

    def test_source_and_inventory_mutations(self):
        cases=[]
        for key,value in [('version',2),('runtime_files',{}),('private_red',[]),('mutations',[])]:
            d=copy.deepcopy(self.data);d[key]=value;cases.append(d)
        d=copy.deepcopy(self.data);d['baseline']['runtime_files']={};cases.append(d)
        d=copy.deepcopy(self.data);d['private_red'][0]['runtime_files']={};cases.append(d)
        d=copy.deepcopy(self.data);d['mutations'][0]['id']='invented';cases.append(d)
        for d in cases:
            with self.assertRaises(ValueError):self.check(d)

    def test_receipt_names_and_compilation_rejected(self):
        for kind in ['names','exit','compile','ignored','timeout','panic']:
            d=copy.deepcopy(self.data);r=d['baseline']['run']
            if kind=='names':r['names']=r['names'][:-1]
            elif kind=='exit':r['exit_code']=101
            elif kind=='compile':r['log']=self.artifact('error[E0308]: compiler failure\n')
            elif kind=='timeout':r['log']=self.artifact(T.log(E.I.PUBLIC,'FAIL').replace('FAIL [','TIMEOUT [',1))
            elif kind=='panic':r['log']=self.artifact(E.I.ASSERTION.sub('    setup panic',T.log(E.I.PUBLIC,'FAIL')))
            else:
                j=T.discovery(E.I.PUBLIC);s,f=E.I.location(E.I.PUBLIC[0]);j['rust-suites'][s]['testcases'][f]['ignored']=True
                r['discovery']=self.artifact(json.dumps(j))
            with self.subTest(kind=kind),self.assertRaises(ValueError):self.check(d)

    def test_proof_missing_duplicate_or_unfinished(self):
        valid=E.artifact(self.folder,self.data['proof'])
        for text in [valid.replace('## Fresh unique IDs','## Missing',1),valid+valid,
                     valid.replace('Synthetic unit-test body.','TODO',1)]:
            d=copy.deepcopy(self.data);d['proof']=self.artifact(text)
            with self.assertRaises(ValueError):self.check(d)

    def test_mutation_missing_control_assertion_or_discriminator(self):
        for kind in ['control','assertion','discriminator']:
            d=copy.deepcopy(self.data);m=d['mutations'][0]
            if kind=='control':m['control']['exit_code']=100
            elif kind=='assertion':m['decisive_assertion']='not observed'
            else:
                m['control']=self.record([E.I.ROWS[0]],'PASS');m['mutant']=self.record([E.I.ROWS[0]],'FAIL')
            with self.subTest(kind=kind),self.assertRaises(ValueError):self.check(d)

    def test_assertion_excerpt_owner_and_body(self):
        for kind in ['missing','swapped','outside','setup-batch']:
            d=copy.deepcopy(self.data);r=d['baseline']['run'];keys=list(r['assertions'])
            if kind=='missing':r['assertions'].pop(keys[0])
            elif kind=='swapped':r['assertions'][keys[0]],r['assertions'][keys[1]]=r['assertions'][keys[1]],r['assertions'][keys[0]]
            elif kind=='outside':r['assertions'][keys[0]]=T.assertion(E.I.PRIVATE[0])
            else:
                text=T.log(E.I.PUBLIC,'FAIL')
                for name in E.I.PUBLIC[1:]:text=text.replace(T.assertion(name),'    fixture setup panicked')
                r['log']=self.artifact(text)
            with self.subTest(kind=kind),self.assertRaises(ValueError):self.check(d)

    def test_two_test_mutation_discriminator_cannot_borrow_output(self):
        d=copy.deepcopy(self.data);m=d['mutations'][0];names=[m['discriminator'],E.I.ROWS[0]]
        m['control']=self.record(names,'PASS');m['mutant']=self.record(names,'FAIL')
        self.check(d)
        m['decisive_assertion']=T.assertion(names[1])
        with self.assertRaises(ValueError):self.check(d)
        m['decisive_assertion']=T.assertion(names[0])
        m['mutant']['log']=self.artifact(T.log(names,'FAIL').replace(T.assertion(names[0]),'    fixture setup panicked'))
        with self.assertRaises(ValueError):self.check(d)

    def test_patch_not_source_substitution(self):
        original=E.artifact(self.folder,self.data['mutations'][0]['patch'])
        for text in ['',original.replace('crates/mr-codec/src/','crates/mr-codec/tests/'),
                     original.replace('-good',' good'),original.replace('+bad',' bad')]:
            d=copy.deepcopy(self.data);d['mutations'][0]['patch']=self.artifact(text)
            with self.assertRaises(ValueError):self.check(d)

    def test_artifact_hash_missing_and_escape(self):
        for value in [{'path':'1.txt.gz','sha256':'0'*64},{'path':'missing','sha256':'0'*64},
                      {'path':'../outside','sha256':'0'*64},{'path':'/outside','sha256':'0'*64}]:
            with self.assertRaises((ValueError,OSError)):E.artifact(self.folder,value)

    def test_checkpoint_rejects_short_or_absent_commit(self):
        with self.assertRaises(ValueError):E.checkpoint(E.I.ROOT,'short')
        with self.assertRaises(E.subprocess.CalledProcessError):E.checkpoint(E.I.ROOT,'0'*40)


if __name__=='__main__':
    unittest.main()
