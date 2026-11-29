#!/usr/bin/env python3
"""Extra consumer-specific check: only member loses the deadline qualification."""
import difflib,hashlib,json,os,re,subprocess
from pathlib import Path
root=Path('/scratch/code/shibboleth/mr-w14s2-fixed-mutants')
output=Path('/scratch/code/shibboleth/w14-stage2-fixed-evidence/mutations-member-r1')
output.mkdir(exist_ok=True)
head=subprocess.check_output(['git','rev-parse','HEAD'],cwd=root,text=True).strip()
assert not subprocess.check_output(['git','status','--porcelain'],cwd=root,text=True).strip()
prior=json.loads(Path('/scratch/code/shibboleth/w14-stage2-fixed-evidence/mutations-r1/receipt.json').read_text())
assert prior['source_commit']==head and prior['status']=='complete' and prior['restored_clean']
assert prior['cases'][0]['name']=='control-15' and prior['cases'][0]['result']==0
p=root/'crates/mr-cli/src/member.rs'; old=p.read_text()
anchor='''        ) {
            text.push('\\n');
            text.push_str(&l);
        }
        return Err(Failure::fail(text));'''
replacement='''        ) {
            let l = if l.starts_with("FIXED or ETERNAL is not stored on this card:") {
                format!("to hand out a member of this slot, take its epoch from {}",
                    handout::current_command(&call, tip, s))
            } else { l };
            text.push('\\n');
            text.push_str(&l);
        }
        return Err(Failure::fail(text));'''
assert old.count(anchor)==1
new=old.replace(anchor,replacement)
(output/'member-only.patch').write_text(''.join(difflib.unified_diff(old.splitlines(True),new.splitlines(True),fromfile='a/crates/mr-cli/src/member.rs',tofile='b/crates/mr-cli/src/member.rs')))
env=os.environ.copy();env['PATH']='/home/bcg/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:/home/bcg/.cargo/bin:'+env['PATH'];env['CARGO_TARGET_DIR']='/scratch/cache/w14-stage2-fixed-mutant-target';env['CARGO_TERM_COLOR']='never'
receipt={'source_commit':head,'control':'mutations-r1/control-15.log: same clean source; all15 passed','scope':'Member caller only; address remains corrected. The single new test exercises both consumers before its complete-text assertions.','status':'running'}
(output/'receipt.json').write_text(json.dumps(receipt,indent=2)+'\n')
try:
    p.write_text(new)
    with (output/'member-only.log').open('w') as log:
        result=subprocess.run(['cargo','nextest','run','--locked','--workspace','--all-targets','--all-features','--no-fail-fast','-E','test(/(^|::)w14s2_fixed_address_refusal$/)'],cwd=root,env=env,stdout=log,stderr=subprocess.STDOUT)
    text=(output/'member-only.log').read_text()
    summary=re.search(r'(?m)^\s*Summary \[',text)
    main=text[:summary.start()] if summary else text
    found=re.findall(r'\b(PASS|FAIL)\s+\[[^\]]+\]\s+\(\s*\d+/\s*\d+\)\s+\S+\s+(\S+)',main)
    assert result.returncode==100 and found==[('FAIL','w14s2_fixed_advice::w14s2_fixed_address_refusal')]
    assert 'Finished `test` profile' in text
    assert 'panicked at crates/mr-cli/tests/w14s2_fixed_advice.rs' in text
    assert 'complete conditional refusal:' in text and 'to hand out a member of this slot' in text
    receipt.update(status='killed',exit_code=result.returncode,selected=1)
except BaseException as error:
    receipt.update(status='failed',error=repr(error));raise
finally:
    p.write_text(old)
    receipt['restored_clean']=not subprocess.check_output(['git','status','--porcelain'],cwd=root,text=True).strip()
    receipt['sha256']={f.name:hashlib.sha256(f.read_bytes()).hexdigest() for f in output.iterdir() if f.name!='receipt.json'}
    (output/'receipt.json').write_text(json.dumps(receipt,indent=2)+'\n')
print('member-only deadline mutant KILLED; source restored clean')
