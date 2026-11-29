#!/usr/bin/env python3
"""Execute owned compiled mutants, preserving controls, discovery and raw outcomes."""
import gzip,hashlib,importlib.util,json,os,subprocess,sys
from pathlib import Path
ROOT=Path('/scratch/code/shibboleth/mr-w14s2-plan-analysis-build')
s=importlib.util.spec_from_file_location('ev',ROOT/'scripts/w14s2-plan/evidence.py');E=importlib.util.module_from_spec(s);s.loader.exec_module(E)
S='crates/mr-codec/src/'
CASES={
'collaborator-exhaustion-never':('plan_analysis/holders.rs',['w14s2_plan_collaborator_budget'],'''                            let mut issues = Problems::default();
                            issues.unavailable(
                                at,
                                PlanIssueCode::CollaboratorLimit,
                                "collaborator search reached its candidate budget before a proof",
                            );
                            issues.fact(None, at)''','''                            PlanFact::KnownUnderPlan(PlanAloneCell::Never)'''),
'quorum-all-seats':('plan_analysis/paths.rs',['w14s2_plan_limits'],'quorum: count,','quorum: if matches!(quorum, Quorum::Sets(_)) { count } else { keys.len() },'),
'collapsed-known-empty':('plan_analysis/paths.rs',['w14s2_plan_invariant_faults'],'''                            Err((code, detail)) => problems.unavailable(at, code, detail),''','''                            Err((code, detail)) => {
                                if code == PlanIssueCode::CollapsedPathLimit {
                                    value = Some(Vec::new());
                                    shape.spending = Some(Vec::new());
                                } else {
                                    problems.unavailable(at, code, detail);
                                }
                            }'''),
'missing-map-identity':('plan_analysis/paths.rs',['w14s2_plan_invariant_faults'],'''                        match computed(shape, mappings, timing, epoch, options) {''','''                        match {
                            let mut local_keys = Vec::new();
                            shape.template.walk.root.key_order(&mut local_keys);
                            let key_count = local_keys.iter().copied().collect::<BTreeSet<_>>().len();
                            let missing_from = shape.template.local_to_stored.len();
                            shape.template.local_to_stored.extend((missing_from..key_count).map(|i| i as u8));
                            computed(shape, mappings, timing, epoch, options)
                        } {'''),
'no-epoch-zero':('plan_analysis/normalize.rs',['w14s2_plan_no_epoch'],'''epoch
                                    .map_or(PlanEpoch::NoQualifyingEpoch, PlanEpoch::Selected)''','''PlanEpoch::Selected(epoch.unwrap_or(0))'''),
'root-child-index-only':('plan_analysis/graph.rs',['w14s2_plan_pending_indices'],'''if root_letters.insert((*root, l), group.id).is_some() {''','''if root_letters.insert((*root, l), group.id).is_some() && false {'''),
'regrow-first-nonempty':('spending.rs',['w14s2_plan_regrow'],'''.position(|p| !p.is_empty() && p.is_subset(closed))''','''.take(1).position(|p| !p.is_empty() && p.is_subset(closed))'''),
'needs-parent-or-letter-order':('spending.rs',['w14s2_plan_needs','w14s2_plan_invariant_faults'],'''    Some(Witness {
        held_groups: groups,''','''    Some(Witness {
        held_groups: {
            groups.sort_by_key(|group| retained.iter().find_map(|&i| {
                seat(i).filter(|(g, _, _)| g == group).map(|(_, letter, _)| letter)
            }));
            groups
        },'''),
}
LANES={'private':['collaborator-exhaustion-never','collapsed-known-empty','missing-map-identity'],
'a':['quorum-all-seats','no-epoch-zero','root-child-index-only'],
'b':['regrow-first-nonempty','needs-parent-or-letter-order']}
base,lane,*mode=sys.argv[1:];resume=mode==['retry-substitutions'];assert not mode or resume
ids=LANES[lane]
if resume:ids=[x for x in ids if x in {'collapsed-known-empty','missing-map-identity','regrow-first-nonempty','needs-parent-or-letter-order'}]
wt=ROOT.parent/('mr-w14s2-plan-mutants-'+lane);out=ROOT/'design/agent-reports/w14-stage2-plan-mutations';out.mkdir(exist_ok=True)
if not resume:
    assert not wt.exists(),wt
    subprocess.run(['git','worktree','add','--detach',str(wt),base],cwd=ROOT,check=True,capture_output=True)
assert subprocess.check_output(['git','rev-parse','HEAD'],cwd=wt,text=True).strip()==base
assert not subprocess.check_output(['git','status','--porcelain','--untracked-files=no'],cwd=wt,text=True).strip()
assert (wt/'CLAUDE.md').read_bytes()==(ROOT/'CLAUDE.md').read_bytes()
env=os.environ.copy();env['PATH']='/home/bcg/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:/home/bcg/.cargo/bin:'+env['PATH'];env.update(CARGO_TARGET_DIR=str(wt/'target/owned'),CARGO_TERM_COLOR='never',CARGO_BUILD_JOBS='4')
assert subprocess.check_output(['rustc','--version'],cwd=wt,env=env,text=True).startswith('rustc 1.85.0 '), 'wrong mutation toolchain'
def art(folder,name,raw):
    dest=folder/(name+'.gz');dest.write_bytes(gzip.compress(raw,mtime=0));return {'path':dest.name,'sha256':hashlib.sha256(raw).hexdigest()}
def invoke(folder,name,args):
    with (folder/(name+'.raw')).open('wb') as f:r=subprocess.run(args,cwd=wt,env=env,stdout=f,stderr=subprocess.STDOUT)
    raw=(folder/(name+'.raw')).read_bytes();a=art(folder,name,raw);(folder/(name+'.raw')).unlink();return r.returncode,a,raw.decode()
def run(folder,phase,names,want):
    fil='test(/(^|::)('+ '|'.join(names) +')$/)'
    targets=['--lib'] if all(n in E.I.PRIVATE for n in names) else (['--all-targets'] if any(n in E.I.PRIVATE for n in names) else ['--test','codec_tests'])
    common=['--locked','-p','mr-codec',*targets,'--all-features','-E',fil]
    args=['cargo','nextest','list',*common,'--message-format','json']
    with (folder/(phase+'-discovery.log')).open('wb') as err:
        proc=subprocess.run(args,cwd=wt,env=env,stdout=subprocess.PIPE,stderr=err)
    art(folder,phase+'-discovery.log',(folder/(phase+'-discovery.log')).read_bytes());(folder/(phase+'-discovery.log')).unlink()
    discovery=art(folder,phase+'-discovery.json',proc.stdout)
    assert proc.returncode==0,(folder,phase,'compilation failed')
    E.I.compiled(json.loads(proc.stdout),names)
    code,log,raw=invoke(folder,phase+'.log',['cargo','nextest','run',*common,'--no-fail-fast','--status-level','all','--final-status-level','all'])
    fail=E.I.outcomes(raw,code,names,want)
    result={'names':names,'exit_code':code,'discovery':discovery,'log':log}
    if fail:result['assertions']=fail
    return result
records={}
# All passing controls use the same clean candidate, compiled once per target.
for ident in ids:
    file,names,old,new=CASES[ident];folder=out/ident
    if resume:
        archive=out/(ident+'-attempt01-additive');assert not archive.exists();folder.rename(archive)
    assert not folder.exists(),folder;folder.mkdir()
    assert (wt/(S+file)).read_text().count(old)==1,(ident,'anchor missing/ambiguous')
    records[ident]={'id':ident,'base_commit':base,'control':run(folder,'control',names,'PASS')}
    print('PASS control',ident,flush=True)
for ident in ids:
    file,names,old,new=CASES[ident];folder=out/ident;src=wt/(S+file)
    assert not subprocess.check_output(['git','status','--porcelain','--untracked-files=no'],cwd=wt,text=True).strip()
    original=src.read_text();assert original.count(old)==1;src.write_text(original.replace(old,new))
    patch=subprocess.check_output(['git','diff','--src-prefix=a/','--dst-prefix=b/','--',S+file],cwd=wt)
    records[ident]['patch']=art(folder,'source.patch',patch)
    try:
        records[ident]['mutant']=run(folder,'mutant',names,'FAIL')
        chosen=next(n for n in names if n in E.MUTANTS[ident]);key=' '.join(E.I.location(chosen))
        records[ident].update(discriminator=chosen,decisive_assertion=records[ident]['mutant']['assertions'][key])
        (folder/'receipt.json').write_text(json.dumps(records[ident],indent=2)+'\n')
        print('KILLED compiled',ident,flush=True)
    finally:
        src.write_text(original)
        assert not subprocess.check_output(['git','diff','--name-only'],cwd=wt,text=True).strip()
print('DONE',lane,'candidate restored; worktree retained',wt,flush=True)
