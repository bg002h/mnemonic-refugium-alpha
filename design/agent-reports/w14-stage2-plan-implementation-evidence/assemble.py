#!/usr/bin/env python3
"""Package genuine archived executions into the accepted evidence schema."""
from pathlib import Path
import gzip,hashlib,importlib.util,json,subprocess
ROOT=Path('/scratch/code/shibboleth/mr-w14s2-plan-analysis-build');REPORTS=ROOT/'design/agent-reports'
s=importlib.util.spec_from_file_location('ev',ROOT/'scripts/w14s2-plan/evidence.py');E=importlib.util.module_from_spec(s);s.loader.exec_module(E)
OUT=REPORTS/'w14-stage2-plan-implementation-evidence';OUT.mkdir(exist_ok=True)
def commit(short):return subprocess.check_output(['git','rev-parse',short],cwd=ROOT,text=True).strip()
def pack(path,name):
    raw=path.read_bytes()
    if path.suffix=='.gz':raw=gzip.decompress(raw)
    dest=OUT/(name+'.gz');dest.parent.mkdir(parents=True,exist_ok=True);dest.write_bytes(gzip.compress(raw,mtime=0))
    return {'path':str(dest.relative_to(OUT)),'sha256':hashlib.sha256(raw).hexdigest()}
def red(short,folder,discovery,log,names,ident):
    folder=REPORTS/folder;d=pack(folder/discovery,ident+'-discovery.json');l=pack(folder/log,ident+'-runtime.log');raw=E.artifact(OUT,l)
    E.I.compiled(json.loads(E.artifact(OUT,d)),names);fail=E.I.outcomes(raw,100,names,'FAIL')
    source=commit(short)
    return {'commit':source,'runtime_files':E.runtime_files(ROOT,source),'run':{'names':names,'exit_code':100,'discovery':d,'log':l,'assertions':fail}}
baseline=red('bbd8b2ed','w14-stage2-plan-row-range-response','public-red/discovery.json.gz','public-red/runtime.log.gz',E.I.PUBLIC,'baseline')
private=[]
for name,sha,folder,disc,log in [
 ('w14s2_plan_invariant_faults','baa653fe','w14-stage2-plan-private-invariant-red','public-plan-private-invariant-red-r2-discovery.json.gz','public-plan-private-invariant-red-r2.log.gz'),
 ('w14s2_plan_counting_boundaries','b2c61928','w14-stage2-plan-private-counting-red','public-plan-private-counting-red-r2-discovery.json','public-plan-private-counting-red-r2.log'),
 ('w14s2_plan_collaborator_budget','11d5a6d5','w14-stage2-plan-private-budget-red','public-plan-private-budget-red-discovery.json.gz','public-plan-private-budget-red.log.gz')]:
    record=red(sha,folder,disc,log,[name],name);record['test']=name;private.append(record)
mutants=[]
for ident in E.MUTANTS:
    folder=REPORTS/'w14-stage2-plan-mutations'/ident;record=json.loads((folder/'receipt.json').read_text())
    for phase in ['control','mutant']:
        for field in ['discovery','log']:
            artifact=record[phase][field];E.artifact(folder,artifact)
            record[phase][field]=pack(folder/artifact['path'],f'mutations/{ident}/{phase}-{field}')
    artifact=record['patch'];E.artifact(folder,artifact);record['patch']=pack(folder/artifact['path'],f'mutations/{ident}/source.patch')
    mutants.append(record)
data={'version':1,'runtime_files':E.runtime_files(ROOT),'baseline':baseline,'private_red':private,'proof':pack(REPORTS/'w14-stage2-plan-implementation-proof.md','route-proof.md'),'mutations':mutants}
print(json.dumps(E.audit(data,OUT,ROOT),sort_keys=True))
(OUT/'receipt.json').write_text(json.dumps(data,indent=2)+'\n')
print('Packaged and mechanically audited real evidence; proof and mutant cause still require independent review.')
