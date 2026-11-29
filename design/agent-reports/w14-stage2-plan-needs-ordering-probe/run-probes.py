#!/usr/bin/env python3
"""Rerun only this diagnosis's standalone clients against isolated built rlibs."""
from pathlib import Path
import hashlib
import json
import subprocess

RAW = Path(__file__).resolve().parent
SCRATCH = Path('/scratch/code/shibboleth/mr-w14-plan-needs-architect-probe-20261031')


def invoke(command, log):
    result = subprocess.run(command, capture_output=True, text=True)
    (RAW / log).write_text('$ ' + ' '.join(map(str, command)) + '\n'
                           + result.stdout + result.stderr)
    return result


records = []
cases = [
    ('baseline-member-probe', 'member_probe.rs', 'target-baseline', False, 0),
    ('frozen-member-probe', 'member_probe.rs', 'target', False, 0),
    ('baseline-cost-probe', 'cost_probe.rs', 'target-baseline', False, 0),
    ('frozen-cost-probe', 'cost_probe.rs', 'target', False, 0),
    ('original-needs', 'original_w14s2_plan.rs', 'target', True, 101),
    ('replacement-needs', 'replacement_w14s2_plan.rs', 'target', True, 0),
    *[(f'negative-{name}', f'negative-{name}.rs', 'target', True, 101)
      for name in ['person-major', 'reverse-person', 'wrong-witness', 'wrong-quorum']],
]
for name, source, target, test, expected in cases:
    command = ['rustc', '--edition=2024', str(RAW / source), '--extern',
               f'mr_codec={SCRATCH}/{target}/debug/libmr_codec.rlib',
               '-L', f'dependency={SCRATCH}/{target}/debug/deps',
               '-C', 'opt-level=2', '-C', 'debug-assertions=yes',
               '-C', 'overflow-checks=yes', '-o', str(SCRATCH / name)]
    if test:
        command.append('--test')
    compiled = invoke(command, f'{name}-compile.log')
    assert compiled.returncode == 0, compiled.stderr
    command = [str(SCRATCH / name)]
    if test:
        command += ['--exact', 'w14s2_plan_needs', '--nocapture']
    run = invoke(command, f'{name}.log')
    assert run.returncode == expected, (name, run.returncode, run.stderr)
    if name.startswith('negative-'):
        assert 'assertion `left == right` failed' in run.stderr
    if name == 'original-needs':
        assert 'InvalidTemplate' in run.stderr and 'Miniscript is malleable' in run.stderr
    records.append({'client': name, 'compile_exit': compiled.returncode,
                    'run_exit': run.returncode, 'expected_exit': expected})
    print(name, 'compile=0', f'run={run.returncode}', 'expected outcome confirmed')

toolchain = subprocess.check_output(['rustc', '--version'], text=True).strip()
identity = {}
for label, checkout in [('frozen', 'frozen'), ('baseline', 'baseline')]:
    gitroot = SCRATCH / checkout
    commit = subprocess.check_output(['git', '-C', str(gitroot), 'rev-parse', 'HEAD'], text=True).strip()
    files = ['Cargo.toml', 'Cargo.lock', 'crates/mr-codec/src/template.rs',
             'crates/mr-codec/src/eval.rs', 'crates/mr-codec/src/guard.rs',
             'crates/mr-codec/src/cost.rs']
    if label == 'frozen':
        files += ['crates/mr-codec/src/plan_analysis/normalize.rs',
                  'crates/mr-codec/tests/w14s2_plan.rs',
                  'design/SPEC_w14_stage2_plan_analysis.md',
                  'design/PLAN_build_w14-stage2-plan-analysis.md']
    identity[label] = {'commit': commit,
                       'sha256': {p: hashlib.sha256((gitroot / p).read_bytes()).hexdigest()
                                  for p in files}}
    guard = (gitroot / 'crates/mr-codec/src/guard.rs').read_text()
    start = guard.index('pub fn check_member_tree(')
    end = guard.index('\n}\n', start) + 3
    guard_body = guard[start:end]
    (RAW / f'{label}-check_member_tree.rs').write_text(guard_body)
    identity[label]['check_member_tree_sha256'] = hashlib.sha256(guard_body.encode()).hexdigest()
assert identity['frozen']['check_member_tree_sha256'] == identity['baseline']['check_member_tree_sha256']
artifacts = {p.name: hashlib.sha256(p.read_bytes()).hexdigest()
             for p in sorted(RAW.iterdir()) if p.is_file() and p.name != 'receipt.json'}
(RAW / 'receipt.json').write_text(json.dumps({
    'scope': 'Needs ordering fixture diagnosis only; no full suite or final build acceptance',
    'rustc': toolchain, 'source_identity': identity, 'runs': records,
    'counts': {'standalone_clients': len(records), 'expected_positive_runs': 5,
               'expected_original_failure_runs': 1, 'expected_negative_oracle_failures': 4},
    'negative_oracles': 'Wrong expected results; these are not product implementation mutant receipts.',
    'attempt_notes': 'attempt01 preserves an initial Rust1.85 rustc mismatch with a library Cargo built using system Rust1.98.1; attempt02 preserves a corrected probe assumption: member_valid is lock/epoch validity, not writer sanity. Final clients enable debug assertions and overflow checks explicitly.',
    'artifact_sha256': artifacts,
}, indent=2) + '\n')
