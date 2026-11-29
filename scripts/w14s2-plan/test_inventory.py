#!/usr/bin/env python3
"""Adversarial tests of inventory/coverage/discovery/outcome rejection.

Synthetic nextest records here test only the checker, not runtime discovery.
"""
import copy
import csv
import importlib.util
import io
import json
from pathlib import Path
import shutil
import tempfile
import unittest

P=Path(__file__).with_name('inventory.py')
S=importlib.util.spec_from_file_location('plan_inventory',P)
I=importlib.util.module_from_spec(S);S.loader.exec_module(I)


def discovery(names):
    suites={}
    for name in names:
        suite,full=I.location(name)
        suites.setdefault(suite,{'testcases':{}})['testcases'][full]={
            'ignored':False,'filter-match':{'status':'matches'}}
    return {'rust-suites':suites}


def assertion(name):
    return f"    thread '{I.location(name)[1]}' panicked at fixtures/{name}.rs:1:1:\n    assertion `left == right` failed: {name}"


def log(names,state):
    lines=[]
    for n,name in enumerate(names,1):
        s,f=I.location(name)
        lines.append(f'    {state} [ 0.01s] ({n}/{len(names)}) {s} {f}')
        if state=='FAIL':
            lines.append('  stdout ───\n\n    running 1 test\n\n  stderr ───\n\n'+assertion(name)+'\n')
    noun='test' if len(names)==1 else 'tests'
    lines.append(f' Summary [ 0.1s] {len(names)} {noun} run: '+
                 (f'{len(names)} passed, 0 failed, 99 skipped' if state=='PASS' else
                  f'0 passed, {len(names)} failed, 99 skipped'))
    # Real nextest repeats failures after Summary; they are not extra executions.
    if state=='FAIL': lines.append(lines[0])
    return '\n'.join(lines)+'\n'


def preserved_discovery(data):
    suites={}
    for r in data['tests']:
        suites.setdefault(r['suite'],{'testcases':{}})['testcases'][r['full_name']]={
            'ignored':False,'filter-match':{'status':'matches'}}
    suites['other']={'testcases':{'unrelated':{'ignored':False,'filter-match':{'status':'matches'}}}}
    return {'rust-suites':suites}


def preserved_log(data):
    return '\n'.join(f"    PASS [ 0.01s] {r['suite']} {r['full_name']}" for r in data['tests'])+\
        '\n    PASS [ 0.01s] other unrelated\n Summary [ 0.1s] 128 tests run: 128 passed, 34 skipped\n'


class InventoryTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.plan=(I.ROOT/I.PLAN).read_text();cls.trace=(I.ROOT/I.TRACE).read_text()
        cls.spec=(I.ROOT/I.SPEC).read_text();cls.tsv=(I.ROOT/I.COVERAGE).read_text()
        cls.stub=(I.ROOT/I.STUB).read_text()
        cls.schema=json.loads((I.ROOT/I.SCHEMA).read_text())
        cls.existing=json.loads((I.ROOT/I.EXISTING).read_text())

    def test_static_control(self):
        self.assertEqual(I.static(I.ROOT),{'tests':22,'paragraphs':104,'schema':44,'preserved_tests':95,'plan_legs':7})

    def test_inventory_mutants(self):
        mutations=[('missing row',self.plan.replace('| w14s2_plan_mapping |','| removed |',1)),
                   ('wrong owner',self.plan.replace('| w14s2_plan_mapping | codec-public','| w14s2_plan_mapping | cli-public',1)),
                   ('wrong count',self.plan.replace('| codec-public | 1 |','| codec-public | 0 |',1)),
                   ('wrong RED phase',self.plan.replace('| LATER-RED |','| RED |',1)),
                   ('missing step',self.plan.replace('8. **Land','9. **Land',1)),
                   ('code block',self.plan+'\n```rust\nfn foo() {}\n```\n'),
                   ('duplicate marker',self.plan+'\n<!-- gate-rows-begin -->')]
        for label,changed in mutations:
            with self.subTest(label=label),self.assertRaises(ValueError): I.inventory(changed,self.trace)

    def test_trace_mutants(self):
        for changed in (self.trace.replace('| W14S2PLAN | w14s2_plan_mapping |','| OTHER | w14s2_plan_mapping |',1),
                        self.trace.replace('| W14S2PLAN | w14s2_plan_mapping |','| W14S2PLAN | removed |',1)):
            with self.assertRaises(ValueError): I.inventory(self.plan,changed)

    def test_legs_control_and_red_transition(self):
        data=json.loads((I.ROOT/I.LEGS).read_text())
        self.assertEqual(I.legs(self.spec,self.trace,data),7)
        base=self.trace
        for row in data:
            extra=' '.join('plan leg: '+x['fixture']+' => '+x['expected']+
                           ' Wrong implementation: '+x['wrong'] for x in row['legs'])
            if extra:
                old='| '+row['base_rule']+' | A | W14S2PLAN | '+row['test']+' |'
                full='| '+row['base_rule']+' '+extra+' | A | W14S2PLAN | '+row['test']+' |'
                self.assertEqual(base.count(old)+base.count(full),1)
                base=base.replace(full,old,1)
        self.assertEqual(I.legs(self.spec,base,data),7)
        with self.assertRaises(ValueError): I.legs(self.spec,base,data,True)
        trace=base
        for row in data:
            extra=' '.join('plan leg: '+x['fixture']+' => '+x['expected']+
                           ' Wrong implementation: '+x['wrong'] for x in row['legs'])
            if extra:
                old='| '+row['base_rule']+' | A | W14S2PLAN | '+row['test']+' |'
                full='| '+row['base_rule']+' '+extra+' | A | W14S2PLAN | '+row['test']+' |'
                self.assertIn(old,trace)
                trace=trace.replace(old,full,1)
        self.assertEqual(I.legs(self.spec,trace,data,True),7)
        with self.assertRaises(ValueError):
            I.legs(self.spec,trace.replace('plan leg:','lost leg:',1),data)

    def test_leg_mutants(self):
        base=json.loads((I.ROOT/I.LEGS).read_text());cases=[base[:-1],base+[base[0]]]
        for key,value in [('quote','wrong sentence'),('base_rule','wrong expectation')]:
            d=copy.deepcopy(base);d[1][key]=value;cases.append(d)
        for key,value in [('red','step 4'),('wrong',''),('fixture','')]:
            d=copy.deepcopy(base);d[1]['legs'][0][key]=value;cases.append(d)
        for data in cases:
            with self.assertRaises(ValueError): I.legs(self.spec,self.trace,data)

    def test_transition_with_both_live_states(self):
        data=json.loads((I.ROOT/I.LEGS).read_text())
        original=self.trace
        for row in data:
            extra=' '.join('plan leg: '+x['fixture']+' => '+x['expected']+
                           ' Wrong implementation: '+x['wrong'] for x in row['legs'])
            if extra:
                old='| '+row['base_rule']+' | A | W14S2PLAN | '+row['test']+' |'
                full='| '+row['base_rule']+' '+extra+' | A | W14S2PLAN | '+row['test']+' |'
                original=original.replace(full,old,1)
        augmented=original
        for row in data:
            extra=' '.join('plan leg: '+x['fixture']+' => '+x['expected']+
                           ' Wrong implementation: '+x['wrong'] for x in row['legs'])
            if extra:
                old='| '+row['base_rule']+' | A | W14S2PLAN | '+row['test']+' |'
                full='| '+row['base_rule']+' '+extra+' | A | W14S2PLAN | '+row['test']+' |'
                augmented=augmented.replace(old,full,1)
        for trace in [original,augmented]:
            case=InventoryTests('test_legs_control_and_red_transition')
            case.trace=trace
            case.test_legs_control_and_red_transition()

    def test_coverage_mutants(self):
        base=list(csv.DictReader(io.StringIO(self.tsv),delimiter='\t'))
        mutations=[]
        mutations.append(('missing',base[:-1]));mutations.append(('duplicate',base+[base[0]]))
        d=copy.deepcopy(base);d[0],d[1]=d[1],d[0];mutations.append(('reordered',d))
        d=copy.deepcopy(base);d[0]['quote']+=' changed';mutations.append(('stale',d))
        d=copy.deepcopy(base);d[0]['targets']='imaginary';mutations.append(('unknown owner',d))
        d=copy.deepcopy(base);next(r for r in d if r['quote'].startswith('| w14s2_plan_catalogue |'))['targets']='step 1';mutations.append(('wrong acceptance owner',d))
        d=copy.deepcopy(base);next(r for r in d if r['section']=='9')['targets']='w14s2_plan_comparison_basis';mutations.append(('lost GUI owner',d))
        for label,data in mutations:
            out=io.StringIO();w=csv.DictWriter(out,fieldnames=base[0].keys(),delimiter='\t');w.writeheader();w.writerows(data)
            with self.subTest(label=label),self.assertRaises(ValueError): I.coverage(self.spec,out.getvalue())

    def test_schema_mutants(self):
        for label,source in [('field type',self.stub.replace('pub typed: u8,','pub typed: u32,',1)),
                             ('missing variant',self.stub.replace('    InvalidPolicy,\n','')),
                             ('derive',self.stub.replace('PartialEq, Eq','PartialEq',1))]:
            with self.subTest(label=label),self.assertRaises(ValueError): I.schema(source,self.schema)
        d=copy.deepcopy(self.schema);d[0]['targets']=['unknown']
        with self.assertRaises(ValueError): I.schema(self.stub,d)
        with self.assertRaises(ValueError): I.schema(self.stub,self.schema[:-1])

    def test_preservation_mutants(self):
        d=copy.deepcopy(self.existing);d['tests'].pop()
        with self.assertRaises(ValueError): I.existing(d,I.ROOT)
        d=copy.deepcopy(self.existing);d['tests'][0]['body_sha256']='0'*64
        with self.assertRaises(ValueError): I.existing(d,I.ROOT)
        d=copy.deepcopy(self.existing);d['tests'][0]['test']='invented_test'
        with self.assertRaises(ValueError): I.existing(d,I.ROOT)
        d=copy.deepcopy(self.existing);d['tests'][0]['action']='rewrite'
        with self.assertRaises(ValueError): I.existing(d,I.ROOT)
        for field in ['suite','full_name']:
            d=copy.deepcopy(self.existing);d['tests'][0][field]='wrong'
            with self.assertRaises(ValueError): I.existing(d,I.ROOT)

    def test_preserved_compiled_and_outcomes(self):
        self.assertEqual(I.preserved_compiled(preserved_discovery(self.existing),self.existing),95)
        self.assertEqual(I.preserved_outcomes(preserved_log(self.existing),0,self.existing),95)

    def test_preserved_discovery_rejects_lost_owners(self):
        r=next(r for r in self.existing['tests'] if r['test']=='jf13_min_signers_within_past_cap')
        for kind in ['ignored','absent','duplicate','module','unselected']:
            d=preserved_discovery(self.existing);tests=d['rust-suites'][r['suite']]['testcases']
            if kind=='ignored':tests[r['full_name']]['ignored']=True
            elif kind=='absent':tests.pop(r['full_name'])
            elif kind=='duplicate':d['rust-suites']['other']['testcases'][r['full_name']]=copy.deepcopy(tests[r['full_name']])
            elif kind=='module':tests['wrong::'+r['test']]=tests.pop(r['full_name'])
            else:tests[r['full_name']]['filter-match']['status']='mismatch'
            with self.subTest(kind=kind),self.assertRaises(ValueError):I.preserved_compiled(d,self.existing)

    def test_preserved_outcome_rejects_equal_total_replacement(self):
        r=next(r for r in self.existing['tests'] if r['test']=='jf13_min_signers_within_past_cap')
        good=preserved_log(self.existing);entry=f"    PASS [ 0.01s] {r['suite']} {r['full_name']}"
        for changed in [good.replace(entry,'    PASS [ 0.01s] other new_replacement'),
                        good.replace(entry,entry.replace('PASS','SKIP')),
                        good.replace(entry,entry+'\n'+entry),
                        good.replace(entry,entry.replace(r['full_name'],'wrong::'+r['test']))]:
            with self.assertRaises(ValueError):I.preserved_outcomes(changed,0,self.existing)
        with self.assertRaises(ValueError):I.preserved_outcomes(good,100,self.existing)

    def test_ignored_attribute_passes_body_layer_but_fails_discovery(self):
        # This explicitly pins the bounded body-only layer and its complement.
        (I.ROOT/'target').mkdir(exist_ok=True)
        with tempfile.TemporaryDirectory(prefix='preserved-unit-',dir=I.ROOT/'target') as tmp:
            root=Path(tmp)
            for rel in {r['path'] for r in self.existing['tests']}:
                dest=root/rel;dest.parent.mkdir(parents=True,exist_ok=True);shutil.copy2(I.ROOT/rel,dest)
            p=root/'crates/mr-codec/tests/jf_items.rs';t=p.read_text()
            t=t.replace('fn jf13_min_signers_within_past_cap()', '#[ignore]\nfn jf13_min_signers_within_past_cap()',1);p.write_text(t)
            self.assertEqual(I.existing(self.existing,root),95)
        d=preserved_discovery(self.existing)
        d['rust-suites']['mr-codec::codec_tests']['testcases']['jf_items::jf13_min_signers_within_past_cap']['ignored']=True
        with self.assertRaises(ValueError):I.preserved_compiled(d,self.existing)

    def test_compiled_controls(self):
        self.assertEqual(I.compiled(discovery(I.ALL),I.ALL),22)
        self.assertEqual(I.compiled(discovery(I.PUBLIC),I.PUBLIC),19)

    def test_compiled_missing_duplicate_wrong_module(self):
        name=I.ROWS[0];suite,full=I.location(name)
        cases=[]
        d=discovery(I.ALL);del d['rust-suites'][suite]['testcases'][full];cases.append(d)
        d=discovery(I.ALL);d['rust-suites']['extra']={'testcases':{full:{'ignored':False,'filter-match':{'status':'matches'}}}};cases.append(d)
        d=discovery(I.ALL);meta=d['rust-suites'][suite]['testcases'].pop(full);d['rust-suites'][suite]['testcases']['wrong::'+name]=meta;cases.append(d)
        for d in cases:
            with self.assertRaises(ValueError): I.compiled(d,I.ALL)

    def test_compiled_metadata_and_extra_selection(self):
        name=I.ROWS[0];suite,full=I.location(name)
        for meta in ({'ignored':True,'filter-match':{'status':'matches'}},
                     {'filter-match':{'status':'matches'}},
                     {'ignored':False,'filter-match':{'status':'mismatch'}},{}):
            d=discovery(I.ALL);d['rust-suites'][suite]['testcases'][full]=meta
            with self.assertRaises(ValueError): I.compiled(d,I.ALL)
        d=discovery(I.ALL);d['rust-suites'][suite]['testcases']['another_test']={'ignored':False,'filter-match':{'status':'matches'}}
        with self.assertRaises(ValueError): I.compiled(d,I.ALL)
        for d in ({},{'rust-suites':{}},{'rust-suites':{'mr-codec':{}}}):
            with self.assertRaises(ValueError): I.compiled(d,I.ALL)

    def test_absence_probe_cannot_be_runtime_acceptance(self):
        d={'rust-suites':{'mr-codec':{'testcases':{'some_existing_test':{'ignored':False,'filter-match':{'status':'mismatch'}}}}}}
        self.assertEqual(I.absent(d),22)
        with self.assertRaises(ValueError): I.compiled(d,I.ALL)
        with self.assertRaises(ValueError): I.absent(discovery(I.ALL))
        with self.assertRaises(ValueError): I.absent({})

    def test_runtime_outcome_controls(self):
        I.outcomes(log(I.ALL,'PASS'),0,I.ALL,'PASS')
        I.outcomes(log(I.PUBLIC,'FAIL'),100,I.PUBLIC,'FAIL')
        I.outcomes(log(I.PRIVATE[:1],'FAIL'),100,I.PRIVATE[:1],'FAIL')
        first=I.PUBLIC[0]
        worker=assertion(first).replace("thread '"+I.location(first)[1]+"'", "thread '<unnamed>'")
        worker+="\n    thread 'outer' panicked at fixture.rs:2:1:\n    called `Result::unwrap()` on an `Err` value: Any"
        I.outcomes(log(I.PUBLIC,'FAIL').replace(assertion(first),worker),100,I.PUBLIC,'FAIL')

    def test_failure_blocks_do_not_borrow_assertions(self):
        good=log(I.PUBLIC,'FAIL');setup='    fixture setup panicked before analyzer call'
        only_one=good
        for name in I.PUBLIC[1:]:only_one=only_one.replace(assertion(name),setup)
        none=good
        for name in I.PUBLIC:none=none.replace(assertion(name),setup)
        cases=[only_one,good.replace(assertion(I.PUBLIC[-1]),setup),
               assertion(I.PUBLIC[0])+'\n'+none,none+'\n'+assertion(I.PUBLIC[0]),
               good.replace('  stderr ───','  stdout ───',1),
               good.replace('  stderr ───','  stderr ───\n  stderr ───',1)]
        for changed in cases:
            with self.assertRaises(ValueError):I.outcomes(changed,100,I.PUBLIC,'FAIL')

    def test_runtime_outcome_mutants(self):
        good=log(I.PUBLIC,'FAIL');suite,full=I.location(I.PUBLIC[0])
        cases=[('wrong exit',good,1),('compile failure','error[E0308]: mismatch\n',100),
               ('no summary',good.split(' Summary')[0],100),('duplicate summary',good+good,100),
               ('false counts',good.replace('19 tests run:','18 tests run:'),100),
               ('wrong name',good.replace(full,'wrong::missing',1),100),
               ('passing row',good.replace('FAIL [','PASS [',1),100),
               ('timeout',good.replace('FAIL [','TIMEOUT [',1),100),
               ('duplicate failure block',good.replace(' Summary',f'    FAIL [ 0.01s] {suite} {full}\n  stderr ───\n'+assertion(I.PUBLIC[0])+'\n Summary',1),100),
               ('compile plus fake outcomes','error: could not compile\n'+good,100)]
        for label,text,code in cases:
            with self.subTest(label=label),self.assertRaises(ValueError): I.outcomes(text,code,I.PUBLIC,'FAIL')


if __name__=='__main__':
    unittest.main()
