#!/usr/bin/env python3
"""Run the eight accepted mutation families in an isolated worktree/target.
Never changes tests or the production target; a compile failure is not a kill.
"""
import difflib, hashlib, json, os, re, subprocess, sys
from pathlib import Path

root = Path(sys.argv[1]).resolve()
evidence = Path(sys.argv[2]).resolve()
target = Path(sys.argv[3]).resolve()
assert root.name == 'mr-w14s2-fixed-mutants'
assert target != Path('/scratch/cache/w14-stage2-fixed-target')
evidence.mkdir(parents=True, exist_ok=True)
prior = json.loads((evidence / 'receipt.json').read_text()) if (evidence / 'receipt.json').exists() else None
paths = ['crates/mr-codec/src/app/create.rs', 'crates/mr-codec/src/handout.rs', 'crates/mr-codec/src/fold_j_pages.in']
pristine = {p: (root / p).read_text() for p in paths}
head = subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=root, text=True).strip()
assert not subprocess.check_output(['git', 'status', '--porcelain'], cwd=root, text=True).strip()
blocks = [line[2:] for line in (root / 'design/SPEC_w14_stage2_fixed_advice.md').read_text().splitlines() if line.startswith('> ')]
migrate, fixed, choice, owner, unknown, deadline, retired = blocks
quote = lambda text: json.dumps(text, ensure_ascii=False)
env = os.environ.copy()
env['PATH'] = '/home/bcg/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:/home/bcg/.cargo/bin:' + env['PATH']
env['CARGO_TARGET_DIR'] = str(target)
env['CARGO_TERM_COLOR'] = 'never'
command = ['cargo','nextest','run','--locked','--workspace','--all-targets','--all-features','--no-fail-fast','-E']
manifest = {'source_commit':head, 'worktree':str(root), 'target':str(target), 'source_sha256':{p:hashlib.sha256(s.encode()).hexdigest() for p,s in pristine.items()}, 'cases':[], 'status':'running'}
manifest_path = evidence / 'receipt.json'
if prior:
    assert prior['source_commit'] == head and prior['source_sha256'] == manifest['source_sha256']
def save():
    manifest_path.write_text(json.dumps(manifest, indent=2)+'\n')
def run(name, expression, count, marker=None):
    path = evidence / (name+'.log')
    manifest['active'] = name
    save()
    status_path = evidence / (name+'.exit.json')
    if path.exists():
        saved=json.loads(status_path.read_text())
        assert saved['source_commit']==head
        assert saved['log_sha256']==hashlib.sha256(path.read_bytes()).hexdigest()
        returncode=saved['exit_code']
    else:
        with path.open('w') as out:
            result = subprocess.run(command+[expression], cwd=root, env=env, stdout=out, stderr=subprocess.STDOUT)
        returncode=result.returncode
        status_path.write_text(json.dumps({'source_commit':head,'exit_code':returncode,'log_sha256':hashlib.sha256(path.read_bytes()).hexdigest()},indent=2)+'\n')
    log = path.read_text()
    summary=re.search(r'(?m)^\s*Summary \[',log)
    main=log[:summary.start()] if summary else log
    found = re.findall(r'\b(PASS|FAIL)\s+\[[^\]]+\]\s+\(\s*\d+/\s*\d+\)\s+\S+\s+(\S+)',main)
    assert len(found)==count, (name, 'selection/compile failure', returncode, found)
    assert 'Finished `test` profile' in log, (name, 'no successful build')
    if marker is None:
        assert returncode==0 and all(status=='PASS' for status,_ in found), (name,'control failed')
    else:
        assert returncode==100 and all(status=='FAIL' for status,_ in found), (name,'surviving or unexpected mutant',found)
        assert marker in log and 'panicked at crates/mr-cli/tests/w14s2_fixed_advice.rs' in log, (name,'not the intended new assertion')
    record={'name':name,'selected':count,'result':returncode,'tests':found,'log_sha256':hashlib.sha256(path.read_bytes()).hexdigest()}
    manifest['cases'].append(record)
    save()
    print(name, 'PASS' if marker is None else 'KILLED', flush=True)

def replace(files, path, old, new):
    assert files[path].count(old)==1, (path,old[:100],files[path].count(old))
    files[path]=files[path].replace(old,new)

def mutate(name):
    files=pristine.copy(); hand=paths[1]; create=paths[0]; page=paths[2]
    if name=='unconditional-create':
        a=files[create].index("    // The checklist uses this card's current metadata")
        b=files[create].index('    close.extend(checklist);',a)
        files[create]=files[create][:a]+'''    if ev.axis().has_axis() || more_evs.iter().any(|e| e.axis().has_axis()) {
        close.push(mr_codec::handout::MIGRATE_ON_SPEND.to_owned());
    }
'''+files[create][b:]
    elif name in ['owner-restriction','unknown-restriction']:
        old=owner if name=='owner-restriction' else unknown
        suffix=old[old.index(' For an ordinary owner/co-signer spend from a retired source card,'):]
        prefix="the address chosen for this spend." if name=='owner-restriction' else "if you are an heir spending after the owner, an address of a wallet of your own, never this card's; otherwise, the address chosen for this spend."
        replace(files,hand,quote(old),quote(prefix+suffix))
    elif name=='source-zero':
        replace(files,hand,'FIXED keeps epoch {e}, slot {s}', 'FIXED keeps epoch 0, slot {s}')
    elif name=='source-current':
        needle='    if ev.axis().has_axis() && matches!(to, SweepTo::Current | SweepTo::Unknown) {\n'
        replacement=needle+'''        // Deliberately wrong: use a receiving-current answer for source change.
        let args: Vec<_> = call.tail.split_whitespace().collect();
        let value = |flag: &str| -> i64 {
            args[args.iter().position(|a| *a == flag).unwrap() + 1].parse().unwrap()
        };
        let q = crate::current::Query {
            slot: s,
            tip: crate::eval::Tip { height: value("--height"), time: value("--time") },
            lead: 30 * 86_400, lead_text: "30d",
            min_lead: 30 * 86_400, min_lead_text: "30d",
            min_lead_given: false, min_lead_days: false,
            beyond_horizon: false, horizon_years: 11,
        };
        let e = match crate::current::answer(ev, &q).unwrap() {
            crate::current::Outcome::Answer(answer) => answer.epoch,
            _ => panic!("mutation fixture must have a receiving-current answer"),
        };
'''
        replace(files,hand,needle,replacement)
    elif name=='deadline-unconditional':
        replace(files,hand,quote(deadline.replace('<current command>','{}')),quote('to hand out a member of this slot, take its epoch from {}'))
    elif name=='retired-old-selector':
        replace(files,page,'when it gives the ordinary owner/co-signer destination\nwithout the heir alternative','when it names only the address `mr address` gave')
    elif name=='retired-no-precedence':
        replace(files,page,'This retired-card recovery rule takes precedence over the\nordinary FIXED/ETERNAL return-funds and migrate-on-spend advice; those instructions\ndo not authorize returning funds to the retired card. ','')
    else: raise ValueError(name)
    diff=''.join(''.join(difflib.unified_diff(pristine[p].splitlines(True),files[p].splitlines(True),fromfile='a/'+p,tofile='b/'+p)) for p in paths if files[p]!=pristine[p])
    assert diff
    patch=evidence/(name+'.patch')
    if patch.exists(): assert patch.read_text()==diff, 'resume patch differs'
    else: patch.write_text(diff)
    for p in paths:
        if files[p]!=pristine[p]: (root/p).write_text(files[p])

cases=[
 ('unconditional-create',['all_fixed','mixed'],'independent complete advice items/order/prefix'),
 ('owner-restriction',['owner_destination_runs'],'DESTINATION is {OWNER}'),
 ('unknown-restriction',['unknown_destination_runs'],'DESTINATION is {UNKNOWN}'),
 ('source-zero',['birthday_destination_runs'],'complete independent choice text'),
 ('source-current',['birthday_destination_runs','owner_destination_runs'],'complete independent choice text'),
 ('deadline-unconditional',['address_refusal'],'complete conditional refusal'),
 ('retired-old-selector',['owner_destination_runs'],'when it gives the ordinary owner/co-signer destination'),
 ('retired-no-precedence',['owner_destination_runs','unknown_destination_runs'],'This retired-card recovery rule takes precedence'),
]
try:
    expression=subprocess.check_output(['python3','-I','scripts/w14s2-fixed-inventory.py','--filter'],cwd=root,text=True).strip()
    run('control-15',expression,15)
    for name,rows,marker in cases:
        mutate(name)
        try:
            expression='test(/(^|::)('+'|'.join('w14s2_fixed_'+r for r in rows)+')$/)'
            run(name,expression,len(rows),marker)
        finally:
            for p,text in pristine.items():
                if (root/p).read_text()!=text:(root/p).write_text(text)
    assert not subprocess.check_output(['git','status','--porcelain'],cwd=root,text=True).strip()
    manifest['status']='complete'
    manifest['restored_clean']=True
    manifest.pop('active',None)
    save()
except BaseException as error:
    for p,text in pristine.items():
        if (root/p).read_text()!=text:(root/p).write_text(text)
    manifest['status']='failed'
    manifest['error']=repr(error)
    manifest['restored_clean']=not subprocess.check_output(['git','status','--porcelain'],cwd=root,text=True).strip()
    save()
    raise
