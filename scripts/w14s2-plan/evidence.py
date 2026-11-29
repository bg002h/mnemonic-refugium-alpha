#!/usr/bin/env python3
"""Audit archived RED/proof/mutation receipts, not proof or assertion quality.

Receipt v1: runtime_files (current tracked crate/manifests SHA256 map), baseline
(commit/run), private_red (test/commit/run), proof (artifact), mutations
(id/base_commit/patch/control/mutant/discriminator/decisive_assertion). A run contains
names, exit_code, discovery and log artifacts. FAIL runs also contain assertions,
an exact map from 'suite full_name' to an assertion-panic excerpt in that test's
own captured stderr. An artifact contains path and sha256;
paths are relative to the receipt and hashes cover uncompressed contents.
Logs may be gzip. Reviewed source checkpoints must be ancestors of HEAD.
The auditor cannot authenticate who ran a command or prove a mutant's cause;
independent review must read the archived source patch, assertion and proof.
"""
import argparse
import gzip
import hashlib
import importlib.util
import json
from pathlib import Path
import re
import subprocess
import sys

S=importlib.util.spec_from_file_location('evidence_inventory',Path(__file__).with_name('inventory.py'))
I=importlib.util.module_from_spec(S);S.loader.exec_module(I)
MUTANTS={
    'collaborator-exhaustion-never': ['w14s2_plan_collaborator_budget'],
    'quorum-all-seats': ['w14s2_plan_limits'],
    'collapsed-known-empty': ['w14s2_plan_invariant_faults'],
    'missing-map-identity': ['w14s2_plan_mapping','w14s2_plan_invariant_faults'],
    'no-epoch-zero': ['w14s2_plan_no_epoch'],
    'root-child-index-only': ['w14s2_plan_pending_indices'],
    'regrow-first-nonempty': ['w14s2_plan_regrow'],
    'needs-parent-or-letter-order': ['w14s2_plan_needs','w14s2_plan_actual_parity','w14s2_plan_invariant_faults'],
}
PROOF_SECTIONS=['Fresh unique IDs','Immutable slot-zero tree','Total mappings',
                'Collapsed enumeration first','Injective composition',
                'Intermediate threshold states','Precise failure results',
                'Separate collaborator budget']


def git(root,*args):
    return subprocess.check_output(['git','-C',str(root),*args],stderr=subprocess.PIPE)


def runtime_files(root,commit=None):
    paths=['crates','Cargo.toml','Cargo.lock','rust-toolchain.toml']
    if commit:
        names=git(root,'ls-tree','-r','--name-only',commit,'--',*paths).decode().splitlines()
    else:
        names=git(root,'ls-files','--',*paths).decode().splitlines()
    I.require(bool(names),'empty runtime input inventory')
    return {p:hashlib.sha256(git(root,'show',commit+':'+p) if commit else (root/p).read_bytes()).hexdigest() for p in names}


def artifact(folder,record):
    I.require(isinstance(record,dict) and set(record)=={'path','sha256'},'invalid artifact record')
    p=Path(record['path'])
    I.require(not p.is_absolute() and '..' not in p.parts,'artifact path escapes receipt')
    target=(folder/p).resolve()
    I.require(target.is_relative_to(folder.resolve()),'artifact symlink escapes receipt')
    raw=target.read_bytes()
    if target.suffix=='.gz': raw=gzip.decompress(raw)
    I.require(hashlib.sha256(raw).hexdigest()==record['sha256'],'artifact hash differs: '+str(p))
    return raw.decode()


def checkpoint(root,commit):
    I.require(isinstance(commit,str) and re.fullmatch('[0-9a-f]{40}',commit),'full source commit required')
    git(root,'cat-file','-e',commit+'^{commit}')
    git(root,'merge-base','--is-ancestor',commit,'HEAD')


def run(folder,record,names,state):
    I.require(record['names']==names and len(set(names))==len(names),'receipt test names differ')
    I.require(bool(names) and all(n in I.ALL for n in names),'unknown/empty receipt tests')
    I.compiled(json.loads(artifact(folder,record['discovery'])),names)
    log=artifact(folder,record['log'])
    failures=I.outcomes(log,record['exit_code'],names,state)
    if state=='FAIL':
        assertions=record.get('assertions')
        I.require(isinstance(assertions,dict) and set(assertions)==set(failures),
                  'assertion excerpt owners differ')
        for key,excerpt in assertions.items():
            I.require(isinstance(excerpt,str) and I.ASSERTION.search(excerpt) is not None
                      and excerpt in failures[key], 'assertion excerpt absent from own stderr: '+key)
    return failures


def audit(data,folder,root):
    I.require(data['version']==1,'unknown receipt version')
    current=runtime_files(root)
    I.require(data['runtime_files']==current,'runtime inputs changed since evidence')
    baseline=data['baseline'];checkpoint(root,baseline['commit'])
    I.require(baseline['runtime_files']==runtime_files(root,baseline['commit']),'baseline source hashes differ')
    run(folder,baseline['run'],I.PUBLIC,'FAIL')
    private=data['private_red']
    I.require([r['test'] for r in private]==I.PRIVATE,'private RED missing/duplicate/reordered')
    for record in private:
        checkpoint(root,record['commit'])
        I.require(record['runtime_files']==runtime_files(root,record['commit']),'private RED source hashes differ')
        run(folder,record['run'],[record['test']],'FAIL')
    proof=artifact(folder,data['proof'])
    for heading in PROOF_SECTIONS:
        I.require(proof.count('## '+heading+'\n')==1,'missing/duplicate proof obligation: '+heading)
        body=proof.split('## '+heading+'\n',1)[1].split('\n## ',1)[0].strip()
        I.require(bool(body) and not re.search(r'\b(TODO|TBD|OWED)\b',body),'unfinished proof obligation: '+heading)
    mutants=data['mutations']
    I.require([m['id'] for m in mutants]==list(MUTANTS),'mutation inventory differs')
    for record in mutants:
        checkpoint(root,record['base_commit'])
        I.require(runtime_files(root,record['base_commit'])==current,'mutation base differs from candidate runtime')
        patch=artifact(folder,record['patch'])
        I.require('diff --git a/crates/mr-codec/src/' in patch and
                  bool(re.search(r'(?m)^-(?!-).+',patch)) and
                  bool(re.search(r'(?m)^\+(?!\+).+',patch)), 'missing compiled source substitution')
        # A mutant receipt must not modify expectations or other gate inputs.
        paths=re.findall(r'(?m)^diff --git a/(\S+) b/(\S+)$',patch)
        I.require(bool(paths) and all(a==b and a.startswith('crates/mr-codec/src/')
                                     and a.endswith('.rs') and '..' not in Path(a).parts
                                     for a,b in paths),'mutation escapes codec source')
        names=record['mutant']['names']
        I.require(bool(set(names)&set(MUTANTS[record['id']])),'mutation lacks intended discriminator')
        run(folder,record['control'],names,'PASS')
        failed=run(folder,record['mutant'],names,'FAIL')
        discriminator=record['discriminator']
        I.require(discriminator in names and discriminator in MUTANTS[record['id']],
                  'invalid intended mutation discriminator')
        key=' '.join(I.location(discriminator))
        assertion=record['decisive_assertion']
        I.require(isinstance(assertion,str) and I.ASSERTION.search(assertion) is not None
                  and assertion in failed[key], 'decisive assertion absent from intended discriminator stderr')
    return {'public_red':len(I.PUBLIC),'private_red':len(private),'mutants':len(mutants),'proof_sections':len(PROOF_SECTIONS)}


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('receipt',type=Path,nargs='?')
    p.add_argument('--runtime-files',action='store_true')
    a=p.parse_args()
    try:
        if a.runtime_files:
            print(json.dumps(runtime_files(I.ROOT),sort_keys=True,indent=2));return 0
        I.require(a.receipt is not None,'implementation evidence receipt is required')
        result=audit(json.loads(a.receipt.read_text()),a.receipt.parent,I.ROOT)
        print(json.dumps(result,sort_keys=True))
        print('Mechanical evidence audit only: independent review owns proof, assertion quality and mutant cause.')
    except (ValueError,OSError,KeyError,TypeError,AttributeError,subprocess.CalledProcessError) as e:
        print('FAIL: '+str(e),file=sys.stderr);return 1
    return 0


if __name__=='__main__':
    sys.exit(main())
