#!/usr/bin/env python3
"""Check the spec's row/signature wiring, not its runtime or algorithm proof."""
import argparse
import json
from pathlib import Path
import re
import shutil
import tempfile

ROWS = (
    'catalogue mapping people_groups partial invalid holds_not_alone '
    'regrow root_hot pending_indices timing no_epoch limits invariants '
    'collaborators needs actual_parity comparison_basis'
).split()
ROWS = ['w14s2_plan_' + name for name in ROWS]
FILES = [
    'design/SPEC_w14_stage2_plan_analysis.md', 'design/SPEC_mr_codec_api.md',
    'design/SPEC_refugium_mr1.md', 'design/TRACE_mr_v0_1.md', 'design/FOLLOWUPS.md',
    'scripts/api-stub/plan.rs', 'scripts/api-stub/lib_stub.rs',
    'scripts/w14s2-plan/fixtures.json',
]


def require(condition, why):
    if not condition:
        raise ValueError(why)


def check(root):
    data = {p: (root / p).read_text() for p in FILES}
    spec = data[FILES[0]]
    fixtures = json.loads(data[FILES[-1]])
    require(fixtures['rows'] == ROWS, 'fixture row inventory differs')
    require(re.findall(r'^\| (w14s2_plan_\w+) \|', spec, re.M) == ROWS,
            'spec rows missing, reordered or duplicated')
    trace = data['design/TRACE_mr_v0_1.md']
    rows = re.findall(r'^\|[^\n]*\| W14S2PLAN \| (w14s2_plan_\w+) \|[^\n]*$', trace, re.M)
    require(rows == ROWS, 'TRACE rows missing, reordered or duplicated')
    stub = data['scripts/api-stub/plan.rs']
    code = '\n'.join(line.split('//', 1)[0] for line in stub.splitlines())
    forbidden = r'\b(CreateRequest|SeedRequest|Xpriv|PathBuf|MintedCard|KitCard|Io|Walk|Path)\b'
    require(not re.search(forbidden, code), 'secret/effect/admitted/tree input type in plan schema')
    catalogue = re.search(r'pub enum PlanCatalogue\s*\{([^}]+)\}', code).group(1)
    variants = re.findall(r'\b(\w+)\s*,', catalogue)
    require(variants == [v['variant'] for v in fixtures['catalogue']], 'catalogue variants differ')
    require(len(variants) == 6, 'catalogue count changed')
    for variant in ('KnownUnderPlan', 'Incomplete', 'Invalid', 'Unavailable'):
        require(re.search(r'\b' + variant + r'\(', code), 'missing fact variant ' + variant)
    require('pub const PLAN_COLLABORATOR_STEPS: u32 = 65_536;' in code, 'collaborator budget changed')
    entry = data['scripts/api-stub/lib_stub.rs']
    signature = re.compile(r'pub fn analyze_create_plan\(req: &plan::PlanRequest, network: Network\) -> plan::PlanAnalysis\s*\{\s*todo!\(\)\s*\}')
    require(len(signature.findall(entry)) == 1, 'signature is missing, changed or has an implementation body')
    require('include!("api_plan_stub.rs");' in entry, 'plan stub not wired')
    require('### 3.8 Public-plan analysis' in data['design/SPEC_mr_codec_api.md'], 'API3.8 missing')
    require('#### Public-plan analysis: separate stage-2 prerequisite' in data['design/SPEC_refugium_mr1.md'], 'main-spec entry missing')
    for n in range(1,5):
        require(data['design/FOLLOWUPS.md'].count(f'`w14-plan-build-{n}`') == 1, f'build debt {n} missing/duplicate')
    return {'rows':len(rows), 'catalogue':len(variants), 'build_items':4}


def self_test(root):
    target = root / 'target'
    target.mkdir(exist_ok=True)
    probes = [
        ('missing spec row', FILES[0], '| w14s2_plan_mapping |', '| removed_mapping |'),
        ('missing TRACE row', 'design/TRACE_mr_v0_1.md', '| W14S2PLAN | w14s2_plan_mapping |', '| OTHER | w14s2_plan_mapping |'),
        ('secret input type', 'scripts/api-stub/plan.rs', 'pub id: PlanId,', 'pub id: CreateRequest,'),
        ('missing unavailable', 'scripts/api-stub/plan.rs', 'Unavailable(Vec<PlanIssue>)', 'Hidden(Vec<PlanIssue>)'),
        ('changed signature', 'scripts/api-stub/lib_stub.rs', 'req: &plan::PlanRequest, network: Network', 'req: &plan::PlanRequest'),
        ('missing debt', 'design/FOLLOWUPS.md', '`w14-plan-build-4`', '`removed-build-4`'),
        ('changed budget', 'scripts/api-stub/plan.rs', '65_536', '65_535'),
    ]
    with tempfile.TemporaryDirectory(prefix='w14-plan-static-', dir=target) as tmp:
        dest = Path(tmp)
        for rel in FILES:
            (dest/rel).parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(root/rel, dest/rel)
        check(dest)
        for label, rel, old, new in probes:
            original=(dest/rel).read_text()
            require(old in original, 'negative probe has no anchor: '+label)
            (dest/rel).write_text(original.replace(old,new,1))
            try:
                check(dest)
            except (ValueError, AttributeError):
                pass
            else:
                raise ValueError('false PASS: '+label)
            (dest/rel).write_text(original)
        check(dest)
    return len(probes)


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--self-test', action='store_true')
    args=parser.parse_args()
    root=Path(__file__).resolve().parents[2]
    result=check(root)
    if args.self_test:
        result['deliberate_static_failures']=self_test(root)
    print(json.dumps(result, sort_keys=True))
    print('Scope: wiring/signatures only; not fixture behavior, analysis proof, runtime/GUI acceptance or review.')


if __name__ == '__main__':
    main()
