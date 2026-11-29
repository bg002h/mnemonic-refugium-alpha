#!/usr/bin/env python3
"""W14S2API adversarial probes in an exclusively owned detached worktree.
Each case restores its single source file, saves its diff/log, and requires
successful compilation followed by exactly one failing selected runtime test.
Use --resume after interruption; completed evidence is retained.
"""
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys

base = 'b1699d2114390944bd3dda98adc60aff483247b6'
wt = Path('/scratch/code/shibboleth/mr-w14s2-typed-mutations')
logs = Path('/scratch/code/shibboleth/w14-stage2-typed-evidence/mutations-b1699d21')
state_path = logs / 'status.json'
env = os.environ.copy()
env['PATH'] = '/home/bcg/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:/home/bcg/.cargo/bin:' + env['PATH']
env['CARGO_TARGET_DIR'] = '/scratch/cache/w14-stage2-typed-mutations-b1699d21'
env['CARGO_BUILD_JOBS'] = '4'
env['CARGO_TERM_COLOR'] = 'never'

cases = [
 ('missing-callback', 'crates/mr-codec/src/app/create.rs', 'io.record_kits(&typed_kits);', 'let _ = &typed_kits;', 'w14s2_typed_callback_order'),
 ('wrong-failure-kind', 'crates/mr-codec/src/app/create.rs',
  'io.record_failure(&crate::api::typed::FailureKind::GiftSpendsToday {\n                name: name.clone(),\n            });',
  'let _ = name;\n            io.record_failure(&crate::api::typed::FailureKind::LateUnlock { shape: 0 });', 'w14s2_typed_matches_print'),
 ('omitted-kit', 'crates/mr-codec/src/api.rs', 'self.kits = kits.to_vec();',
  'self.kits = kits.iter().take(kits.len().saturating_sub(1)).cloned().collect();', 'w14s2_typed_kitview_refuges'),
 ('omitted-holder', 'crates/mr-codec/src/kits/refuges.rs',
  'revocable_gift: revocable_gift(card, roles, &ps, &r),\n                seats,',
  'revocable_gift: revocable_gift(card, roles, &ps, &r),\n                seats: seats.into_iter().skip(1).collect(),', 'w14s2_typed_kitview_refuges'),
 ('wrong-quorum', 'crates/mr-codec/src/kits/refuges.rs', 'quorum: p.fewest(),', 'quorum: p.fewest() + 1,', 'w14s2_typed_kitview_refuges'),
 ('qms3-truncated-vector', 'crates/mr-codec/src/api.rs', 'self.failure = Some(kind.clone());',
  'self.failure = Some(match kind { typed::FailureKind::CreatorCannotSpend { refuges } => typed::FailureKind::CreatorCannotSpend { refuges: refuges.iter().copied().take(1).collect() }, _ => kind.clone() });', 'w14s2_typed_failure_kind'),
 ('parent-for-hot-child', 'crates/mr-codec/src/app/create/kitrun.rs',
  'kit.ms1.iter().map(|p| letter_char(p.letter())).collect();',
  'kit.ms1.iter().map(|p| letter_char(match p { kits::Ms1Plate::HotChild { parent, .. } => *parent, _ => p.letter() })).collect();', 'w14s2_typed_stdout_fields'),
]

def git(*args):
    return subprocess.check_output(['git', *args], cwd=wt)

def save():
    state_path.write_text(json.dumps(state, indent=2) + '\n')

def run(label, filter_text):
    cmd = ['cargo', 'nextest', 'run', '--locked', '-p', 'mr-codec', '--test', 'codec_tests', '--all-features', '--no-fail-fast', '-E', filter_text]
    path = logs / (label + '.log')
    if path.exists():
        # Keep an interrupted attempt instead of overwriting its evidence.
        n = 1
        while path.with_suffix('.attempt' + str(n) + '.log').exists(): n += 1
        path.rename(path.with_suffix('.attempt' + str(n) + '.log'))
    with path.open('w') as f:
        rc = subprocess.run(cmd, cwd=wt, env=env, stdout=f, stderr=subprocess.STDOUT).returncode
    data = path.read_text()
    return {'exit_code': rc, 'command': cmd, 'log': path.name, 'sha256': hashlib.sha256(path.read_bytes()).hexdigest()}, data

assert git('rev-parse', 'HEAD').decode().strip() == base
if state_path.exists():
    assert '--resume' in sys.argv, 'Existing evidence: use --resume.'
    state = json.loads(state_path.read_text())
    assert state['base'] == base
    if state.get('active'):
        active = next(c for c in cases if c[0] == state['active'])
        # Only the exclusive probe's recorded file may be dirty.
        dirty = git('diff', '--name-only').decode().splitlines()
        assert set(dirty) <= {active[1]}, dirty
        (wt / active[1]).write_bytes(git('show', f'HEAD:{active[1]}'))
else:
    logs.mkdir()
    state = {'base': base, 'worktree': str(wt), 'target': env['CARGO_TARGET_DIR'], 'pid': os.getpid(), 'active': None, 'completed': {}}
assert not git('status', '--porcelain').strip(), 'Probe worktree must be clean.'
state['pid'] = os.getpid()
save()
if 'control' not in state:
    filter_text = subprocess.check_output(['python3', '-I', 'scripts/w14s2-api-inventory.py', '--filter'], cwd=wt, text=True).strip()
    result, text = run('control', filter_text)
    assert result['exit_code'] == 0 and re.search(r'Summary.*10 tests run: 10 passed', text), text[-2500:]
    state['control'] = result
    save()
    print('PASS control: 10 selected tests', flush=True)
for label, rel, old, new, test in cases:
    if label in state['completed']: continue
    path = wt / rel
    original = git('show', f'HEAD:{rel}')
    source = original.decode()
    assert source.count(old) == 1, (label, source.count(old))
    state['active'] = label
    save()
    try:
        path.write_text(source.replace(old, new))
        diff = git('diff', '--', rel)
        (logs / (label + '.diff')).write_bytes(diff)
        result, text = run(label, f'test(/(^|::){test}$/)')
        result['diff_sha256'] = hashlib.sha256(diff).hexdigest()
        assert result['exit_code'] == 100, (label, result, text[-2500:])
        assert re.search(r'Summary.*1 test run: 0 passed, 1 failed', text), text[-2500:]
        assert 'panicked at' in text and test in text, text[-2500:]
        state['completed'][label] = result
        state['active'] = None
        save()
        print(f'KILLED {label}: one compiled runtime test failed (exit 100)', flush=True)
    finally:
        path.write_bytes(original)
        assert not git('diff', '--name-only').strip()
state['finished'] = True
state['active'] = None
save()
print('PASS: control and all seven mutation probes; worktree restored clean.', flush=True)
