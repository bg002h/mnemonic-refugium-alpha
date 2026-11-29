#!/usr/bin/env python3
from pathlib import Path
import gzip,hashlib,importlib.util,json,subprocess
ROOT=Path('/scratch/code/shibboleth/mr-w14s2-plan-analysis-build');GATE=ROOT/'target/public-plan-final-gate-51ed0859'
s=importlib.util.spec_from_file_location('ev',ROOT/'scripts/w14s2-plan/evidence.py');E=importlib.util.module_from_spec(s);s.loader.exec_module(E)
assert (ROOT/'target/public-plan-final-gate-driver.exit').read_text().strip()=='0','full gate not passing/completed'
status=[line.split('\t') for line in (GATE/'status.tsv').read_text().splitlines()]
assert all(code=='0' for label,code in status),status
E.I.compiled(json.loads((GATE/'discovery.json').read_text()),E.I.ALL)
E.I.outcomes((GATE/'runtime.log').read_text(),0,E.I.ALL,'PASS')
old=json.loads((ROOT/E.I.EXISTING).read_text());E.I.preserved_compiled(json.loads((GATE/'full-discovery.json').read_text()),old)
E.I.preserved_outcomes((GATE/'full-linux/nextest.log').read_text(),0,old)
count,counts,_=E.I.executions((GATE/'full-linux/nextest.log').read_text());assert counts['passed']==count
regcount,regcounts,_=E.I.executions((GATE/'full-linux/regtest.log').read_text());assert regcounts['passed']==regcount
runtime=E.runtime_files(ROOT);assert runtime==E.runtime_files(ROOT,'51ed0859')
OUT=ROOT/'design/agent-reports/w14-stage2-plan-full-gate';OUT.mkdir(exist_ok=True);art={}
for p in sorted(GATE.rglob('*')):
    if not p.is_file():continue
    rel=p.relative_to(GATE);raw=p.read_bytes();dest=OUT/'raw'/(str(rel)+'.gz');dest.parent.mkdir(parents=True,exist_ok=True);dest.write_bytes(gzip.compress(raw,mtime=0));art[str(dest.relative_to(OUT))]=hashlib.sha256(raw).hexdigest()
raw=(ROOT/'target/public-plan-final-gate-driver.log').read_bytes();(OUT/'driver.log.gz').write_bytes(gzip.compress(raw,mtime=0));art['driver.log.gz']=hashlib.sha256(raw).hexdigest()
record={'kind':'full local implementation gate, independent review/platform CI still required','runtime_commit':subprocess.check_output(['git','rev-parse','51ed0859'],cwd=ROOT,text=True).strip(),'gate_started_from':'aa2f020a','metadata_head_at_capture':subprocess.check_output(['git','rev-parse','HEAD'],cwd=ROOT,text=True).strip(),'runtime_files':runtime,'gate_exit':0,'gate_steps':status,'new_analyzer_tests':23,'preserved_compiled_and_passed':127,'runtime_passed':count,'runtime_counts':counts,'core_regtests_passed':regcount,'core_regtest_counts':regcounts,'external_clients':'44schema/1positive/5intended compile failures','mutations':'8 compiled variants,9passing controls,9ownassertion failures; separate archived receipt','artifacts_uncompressed_sha256':art}
(OUT/'receipt.json').write_text(json.dumps(record,indent=2)+'\n')
print(json.dumps({k:record[k] for k in ['gate_exit','new_analyzer_tests','preserved_compiled_and_passed','runtime_passed','runtime_counts','core_regtests_passed']},sort_keys=True))
