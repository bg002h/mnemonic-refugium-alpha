#!/usr/bin/env python3
"""Public-plan build inventories: static coverage, preservation and discovery.

CI-safe: no reads of report/FOLLOWUPS files and no import of the manual spec
checker. Mechanical presence/accounting is not assertion or proof validation.
"""
import argparse
from collections import Counter
import csv
import hashlib
import importlib.util
import io
import json
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parents[2]
PLAN = 'design/PLAN_build_w14-stage2-plan-analysis.md'
SPEC = 'design/SPEC_w14_stage2_plan_analysis.md'
TRACE = 'design/TRACE_mr_v0_1.md'
COVERAGE = 'design/w14s2-plan-coverage.tsv'
SCHEMA = 'design/w14s2-plan-schema.json'
EXISTING = 'design/w14s2-plan-existing-tests.json'
LEGS = 'design/w14s2-plan-legs.json'
STUB = 'scripts/api-stub/plan.rs'
ROWS = ['w14s2_plan_' + x for x in (
    'catalogue mapping people_groups partial invalid holds_not_alone '
    'regrow root_hot pending_indices timing no_epoch limits invariants '
    'collaborators needs actual_parity comparison_basis').split()]
AUX = 'plan_analysis_cli_parity'
POLICY = 'w14s2_plan_policy'
PRIVATE = ['w14s2_plan_' + x for x in
           ('invariant_faults', 'counting_boundaries', 'collaborator_budget')]
PUBLIC = ROWS + [POLICY, AUX]
ALL = PUBLIC + PRIVATE
OWNERS = set(ALL) | {f'step {x}' for x in range(1, 9)} | {'later GUI'}


def load_module(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


QUOTES = load_module('plan_inventory_quotes', ROOT / 'scripts/trace-quote-check.py')
RUNS = load_module('plan_inventory_runs', ROOT / 'scripts/trace-runs-check.py')


def require(condition, message):
    if not condition:
        raise ValueError(message)


def location(name):
    if name == AUX:
        return 'mr-cli::cli_tests', 'api_parity::' + name
    if name in PRIVATE:
        return 'mr-codec', 'plan_analysis::tests::' + name
    require(name in ROWS + [POLICY], 'unknown test: ' + name)
    return 'mr-codec::codec_tests', 'w14s2_plan::' + name


def inventory(plan, trace):
    begin, end = '<!-- gate-rows-begin -->', '<!-- gate-rows-end -->'
    require(plan.count(begin) == plan.count(end) == 1, 'plan markers missing/duplicated')
    require(plan.index(begin) < plan.index(end), 'reversed plan markers')
    require(not re.search(r'(?m)^\s*(```|~~~)', plan), 'slim plan carries a code block')
    require(set(re.findall(r'(?m)^([1-8])\. \*\*', plan)) == set('12345678'),
            'missing numbered plan step')
    found = []
    for line in plan.split(begin)[1].split(end)[0].splitlines():
        if not line.strip():
            continue
        require(line.startswith('|'), 'non-table content in inventory')
        row = QUOTES.split_cells(line)
        if row[0] == 'Test' or set(row[0]) <= set('-:'):
            continue
        require(len(row) == 5, 'malformed inventory row')
        name, owner, count, baseline, observation = row
        require(name in ALL, 'unknown inventory name')
        wanted = 'codec-private' if name in PRIVATE else ('cli-public' if name == AUX else 'codec-public')
        require(owner == wanted and count == '1', 'wrong owner/count: ' + name)
        require(baseline == ('LATER-RED' if name in PRIVATE else 'RED'), 'wrong RED phase: ' + name)
        require(bool(observation.strip()), 'missing decisive observation')
        found.append(name)
    require(found == ALL, 'inventory missing, duplicated or reordered')
    traced = []
    for line in trace.splitlines():
        if not line.startswith('|'):
            continue
        row = QUOTES.split_cells(line)
        if len(row) == 8 and (row[5] == 'W14S2PLAN' or row[6].strip('`') in ROWS):
            require(row[4:6] == ['A', 'W14S2PLAN'], 'wrong TRACE kind/phase')
            traced.append(row[6].strip('`'))
    require(traced == ROWS, 'TRACE inventory differs')
    return len(found)


def paragraphs(text):
    """All body paragraphs/list items/table data rows; no preamble/headings."""
    result, pending, section = [], [], None
    headers = {'Fact', 'Input', 'Output', 'Planned fact', 'Row (phase W14S2PLAN)'}
    def flush():
        if pending:
            result.append((section, ' '.join(' '.join(pending).split())))
            pending.clear()
    for line in text.splitlines():
        heading = re.match(r'^## (\d+)\.', line)
        if heading:
            flush(); section = heading.group(1); continue
        if section is None:
            continue
        if not line.strip() or line.startswith('<!--') or line.startswith('#'):
            flush(); continue
        if line.startswith('|'):
            flush()
            row = QUOTES.split_cells(line)
            if row[0] in headers or set(row[0]) <= set('-:'):
                continue
            result.append((section, ' '.join(line.split())))
        else:
            if re.match(r'^(?:\d+\. |[-*] |>)', line):
                flush()
            pending.append(line)
    flush()
    return result


def targets(value):
    require(isinstance(value, list) and bool(value), 'missing coverage owners')
    require(len(value) == len(set(value)) and all(x in OWNERS for x in value), 'unknown/duplicate coverage owner')


def legs(spec, trace, data, require_appended=False):
    """Pin original Rule/Quote cells and exact additions, not test quality."""
    require(isinstance(data, list) and [r['test'] for r in data] == ROWS,
            'leg matrix missing/duplicate/reordered')
    expected = {}
    for line in spec.splitlines():
        if line.startswith('| w14s2_plan_'):
            row = QUOTES.split_cells(line); expected[row[0]] = row[1]
    traced = {}
    for line in trace.splitlines():
        if line.startswith('|'):
            row = QUOTES.split_cells(line)
            if len(row) == 8 and row[5] == 'W14S2PLAN':
                require(row[6] not in traced, 'duplicate TRACE leg owner')
                traced[row[6]] = row
    total = 0
    for item in data:
        name = item['test']; row = traced[name]
        require(set(item) == {'test', 'quote', 'base_rule', 'legs'}, 'leg columns differ')
        require(item['quote'] == row[2], 'TRACE quote drift: ' + name)
        require(item['base_rule'] == expected[name], 'base Rule differs from spec: ' + name)
        additions = []
        require(isinstance(item['legs'], list), 'invalid plan legs')
        for leg in item['legs']:
            require(set(leg) == {'fixture', 'expected', 'wrong', 'red'}, 'leg fields differ')
            require(all(isinstance(v, str) and v.strip() for v in leg.values()), 'empty leg')
            require(leg['red'] == 'step 2; positive first, remaining legs may be unreached', 'wrong leg RED state')
            additions.append('plan leg: ' + leg['fixture'] + ' => ' + leg['expected'] +
                             ' Wrong implementation: ' + leg['wrong'])
        full = item['base_rule'] + ((' ' + ' '.join(additions)) if additions else '')
        allowed = [full] if require_appended else [item['base_rule'], full]
        require(row[3] in allowed, 'TRACE Rule/plan legs differ: ' + name)
        total += len(additions)
    return total


def coverage(spec, tsv):
    data = list(csv.DictReader(io.StringIO(tsv), delimiter='\t'))
    require(bool(data) and set(data[0]) == {'id', 'section', 'targets', 'quote'}, 'invalid coverage columns')
    require([(r['section'], r['quote']) for r in data] == paragraphs(spec), 'coverage missing/stale/duplicated/reordered')
    require([r['id'] for r in data] == [f'C{i:03}' for i in range(1, len(data)+1)], 'coverage IDs differ')
    for row in data:
        names = row['targets'].split(';')
        targets(names)
        match = re.match(r'\| (w14s2_plan_\w+) \|', row['quote'])
        if match:
            require(match.group(1) in names, 'acceptance row assigned away from its own test')
        if row['section'] == '9':
            require('later GUI' in names, 'comparison paragraph lost later GUI owner')
    return len(data)


def declarations(stub):
    """Top-level public declarations, including every field/variant and derives."""
    masked = RUNS.mask(stub)
    out = []
    for m in re.finditer(r'(?m)^pub (?:struct|enum|const)\s+(\w+)', masked):
        start = m.start()
        before = stub[:start].rstrip()
        if before.endswith(']'):
            line_start = before.rfind('\n') + 1
            if before[line_start:].startswith('#[derive('):
                start = line_start
        bracket = masked.find('{', m.end())
        semi = masked.find(';', m.end())
        if semi >= 0 and (bracket < 0 or semi < bracket):
            end = semi + 1
        else:
            require(bracket >= 0, 'unclosed schema item')
            end = RUNS.close_of(masked, bracket) + 1
        # Removing whole-line docs retains syntax, attributes and values.
        text = '\n'.join(x for x in stub[start:end].splitlines() if not x.lstrip().startswith('//'))
        out.append((m.group(1), ' '.join(text.split())))
    require(bool(out), 'empty public schema')
    return out


def schema(stub, data):
    require(isinstance(data, list) and bool(data), 'missing schema inventory')
    require([(r['name'], r['declaration']) for r in data] == declarations(stub), 'schema fields/variants/derives missing or stale')
    for row in data:
        require(set(row) == {'name', 'declaration', 'targets'}, 'schema columns differ')
        targets(row['targets'])
    return len(data)


def existing(data, root):
    require(isinstance(data, dict) and data.get('baseline') == '5b9a17bb42f2037449ef0e4026f1dddfebf86aca', 'wrong preservation baseline')
    records = data.get('tests')
    require(isinstance(records, list) and len(records) == 95, 'expected95 preservation owners')
    seen, parsed = set(), {}
    for row in records:
        path, name = row['path'], row['test']
        require(path.startswith('crates/') and '..' not in Path(path).parts, 'invalid preservation path')
        suite = {'mr-codec': 'mr-codec::codec_tests', 'mr-cli': 'mr-cli::cli_tests'}.get(Path(path).parts[1])
        require(suite and row['suite'] == suite and row['full_name'] == Path(path).stem+'::'+name,
                'preserved test binary/module differs: '+name)
        require((path, name) not in seen, 'duplicate preservation owner'); seen.add((path,name))
        require(row['action'] == 'preserve' and row['step'] == 6, 'wrong preservation action/phase')
        if path not in parsed:
            parsed[path] = RUNS.rust_fns((root/path).read_text(), Path(path))
        found = [f for f in parsed[path] if f.name == name and f.test]
        require(len(found) == 1, 'missing/ambiguous existing test: ' + name)
        require(hashlib.sha256(found[0].raw.encode()).hexdigest() == row['body_sha256'], 'preserved test body changed: ' + name)
    required = {'w14s2_typed_'+x for x in ('kitview_refuges alone_spend creator_verdict failure_kind band matches_print callback_order late_unlock shapes_errors stdout_fields').split()}
    required |= {'api_parity_create_owner_heir','api_parity_create_hot_child','api_parity_create_needs_keys','fi_shapes_create_sorts_keys_branches_and_units','jf13_key_sets_past_cap_threshold','jf13_key_sets_past_cap_no_form','jf13_min_signers_within_past_cap','jf13_same_seed_groups_not_transitive'}
    require(required <= {n for _,n in seen}, 'required preservation owner omitted')
    return len(records)


def compiled(discovery, names):
    suites = discovery.get('rust-suites')
    require(isinstance(suites, dict) and bool(suites), 'missing compiled rust-suites')
    found, selected = {n:[] for n in names}, []
    for suite, value in suites.items():
        require(isinstance(value,dict) and isinstance(value.get('testcases'),dict), 'malformed compiled suite')
        for full, meta in value['testcases'].items():
            require(isinstance(meta,dict), 'malformed compiled metadata')
            leaf = full.rsplit('::',1)[-1]
            if leaf in found:
                found[leaf].append((suite,full,meta))
            if meta.get('filter-match',{}).get('status') == 'matches':
                selected.append((suite,full))
    for name, entries in found.items():
        require(len(entries) == 1, f'{name}: expected 1 compiled test, got {len(entries)}')
        suite,full,meta=entries[0]
        require((suite,full) == location(name), f'{name}: wrong binary/module')
        require(meta.get('ignored') is False, f'{name}: ignored/unknown ignored status')
        require(meta.get('filter-match',{}).get('status') == 'matches', f'{name}: not selected')
    require(Counter(selected) == Counter(location(n) for n in names), 'selection has extra/missing tests')
    return len(names)


def absent(discovery):
    suites=discovery.get('rust-suites')
    require(isinstance(suites,dict) and bool(suites), 'missing compiled rust-suites')
    found=[]
    for value in suites.values():
        require(isinstance(value,dict) and isinstance(value.get('testcases'),dict), 'malformed compiled suite')
        found.extend(n for n in value['testcases'] if n.rsplit('::',1)[-1] in ALL)
    require(not found, 'missing-test probe has product tests already: '+str(found))
    return len(ALL)


def preserved_compiled(discovery, data):
    """The full unfiltered listing must retain every regression owner."""
    suites = discovery.get('rust-suites')
    require(isinstance(suites, dict) and bool(suites), 'missing preserved rust-suites')
    wanted = {r['test']: (r['suite'], r['full_name']) for r in data['tests']}
    require(len(wanted) == 95, 'expected95 preserved compiled identities')
    found = {n: [] for n in wanted}
    for suite, value in suites.items():
        require(isinstance(value, dict) and isinstance(value.get('testcases'), dict), 'malformed preserved suite')
        for full, meta in value['testcases'].items():
            leaf = full.rsplit('::', 1)[-1]
            if leaf in found:
                found[leaf].append((suite, full, meta))
    for name, entries in found.items():
        require(len(entries) == 1, 'preserved missing/duplicate: '+name)
        suite, full, meta = entries[0]
        require((suite, full) == wanted[name], 'preserved wrong binary/module: '+name)
        require(isinstance(meta, dict) and meta.get('ignored') is False, 'preserved ignored: '+name)
        require(meta.get('filter-match', {}).get('status') == 'matches', 'preserved not selected: '+name)
    return len(wanted)


RESULT = re.compile(r'(?m)^[ \t]*(PASS|FAIL|TIMEOUT|EXECFAIL|LEAK|SKIP) \[[^\]\n]+\] (?:\(\s*\d+/\d+\) )?(\S+) (\S+)[ \t]*$')
ASSERTION = re.compile(r"(?m)^    thread [^\n]+ panicked at [^\n]+:\n    assertion[^\n]*failed[^\n]*$")


def executions(log):
    """Pre-Summary terminal records and their own captured output only."""
    summaries=list(re.finditer(r'(?m)^[ \t]*Summary \[[^\]\n]+\] (\d+) tests? run: ([^\n]+)$',log))
    require(len(summaries)==1, 'missing/ambiguous test Summary')
    s=summaries[0]
    counts=re.findall(r'(\d+) (passed|failed|skipped)',s.group(2))
    require(len({k for _,k in counts})==len(counts), 'duplicate Summary fields')
    counts={k:int(n) for n,k in counts}
    records=list(RESULT.finditer(log[:s.start()]))
    blocks=[(*m.groups(),log[m.end():records[i+1].start() if i+1<len(records) else s.start()])
            for i,m in enumerate(records)]
    require(not re.search(r'error\[E\d+\]|error: could not compile',log), 'compile error is not a test outcome')
    return int(s.group(1)),counts,blocks


def failure_outputs(blocks):
    """Map each FAIL to its stderr with a real Rust assertion-panic shape.

    This associates diagnostics, not semantic causes. A fixture assertion can
    still be the wrong assertion; parent and independent review judge that.
    """
    result={}
    for state,suite,full,output in blocks:
        require(state=='FAIL', 'non-FAIL in RED evidence')
        key=suite+' '+full
        require(key not in result, 'duplicate failure block: '+key)
        headers=list(re.finditer(r'(?m)^  (stdout|stderr) ─{3,}[ \t]*$',output))
        stderr=[(i,h) for i,h in enumerate(headers) if h.group(1)=='stderr']
        require(len(stderr)==1, 'missing/ambiguous captured stderr: '+key)
        i,h=stderr[0]
        text=output[h.end():headers[i+1].start() if i+1<len(headers) else len(output)]
        require(ASSERTION.search(text) is not None, 'no assertion in test stderr: '+key)
        result[key]=text
    return result


def outcomes(log, code, names, state):
    require(code == (100 if state=='FAIL' else 0), 'wrong test-process exit code')
    total,counts,blocks=executions(log)
    require(total==len(names), 'Summary count differs')
    require(counts.get('passed',0)==(len(names) if state=='PASS' else 0) and counts.get('failed',0)==(len(names) if state=='FAIL' else 0), 'Summary outcomes differ')
    seen=[b[:3] for b in blocks]
    require(Counter(seen)==Counter((state,*location(n)) for n in names), 'executed names/statuses differ')
    return failure_outputs(blocks) if state=='FAIL' else {}


def preserved_outcomes(log, code, data):
    require(code==0, 'full regression run failed')
    total,counts,blocks=executions(log)
    require(total>0 and counts.get('passed')==total and counts.get('failed',0)==0,
            'full regression Summary is not all passing')
    wanted={r['test']:(r['suite'],r['full_name']) for r in data['tests']}
    require(len(wanted)==95,'expected95 preserved outcome identities')
    found={name:[] for name in wanted}
    for state,suite,full,_ in blocks:
        name=full.rsplit('::',1)[-1]
        if name in found:found[name].append((state,suite,full))
    for name,entries in found.items():
        require(entries==[('PASS',*wanted[name])], 'preserved test did not PASS exactly once: '+name)
    return len(wanted)


def static(root, require_legs=False):
    return {'tests':inventory((root/PLAN).read_text(),(root/TRACE).read_text()),
            'paragraphs':coverage((root/SPEC).read_text(),(root/COVERAGE).read_text()),
            'schema':schema((root/STUB).read_text(),json.loads((root/SCHEMA).read_text())),
            'preserved_tests':existing(json.loads((root/EXISTING).read_text()),root),
            'plan_legs':legs((root/SPEC).read_text(), (root/TRACE).read_text(),
                             json.loads((root/LEGS).read_text()), require_legs)}


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--phase',choices=['baseline','implementation'],default='implementation')
    p.add_argument('--filter',action='store_true')
    p.add_argument('--nextest-json',type=Path)
    p.add_argument('--expect-absent',action='store_true')
    p.add_argument('--require-legs',action='store_true')
    p.add_argument('--run-log',type=Path)
    p.add_argument('--exit-code',type=int)
    p.add_argument('--assertions-output',type=Path)
    p.add_argument('--preserved-nextest-json',type=Path)
    p.add_argument('--preserved-run-log',type=Path)
    p.add_argument('--preserved-exit-code',type=int)
    a=p.parse_args();names=PUBLIC if a.phase=='baseline' else ALL
    try:
        result=static(ROOT, a.require_legs)
        if a.expect_absent:
            require(a.nextest_json is not None,'absence probe needs real discovery JSON')
        if a.nextest_json:
            d=json.loads(a.nextest_json.read_text())
            result['absent_tests' if a.expect_absent else 'compiled_tests']=absent(d) if a.expect_absent else compiled(d,names)
        if a.run_log:
            require(not a.expect_absent, 'absence probe cannot claim runtime outcomes')
            failures=outcomes(a.run_log.read_text(),a.exit_code,names,'FAIL' if a.phase=='baseline' else 'PASS')
            result['executed_tests']=len(names)
            if a.assertions_output:
                require(a.phase=='baseline', 'assertion excerpts require RED mode')
                a.assertions_output.write_text(json.dumps({k:ASSERTION.search(v).group() for k,v in failures.items()},indent=2)+'\n')
        elif a.assertions_output:
            require(False, 'assertion excerpts need a run log')
        existing_data=json.loads((ROOT/EXISTING).read_text())
        if a.preserved_nextest_json:
            result['preserved_compiled']=preserved_compiled(json.loads(a.preserved_nextest_json.read_text()),existing_data)
        if a.preserved_run_log:
            result['preserved_passed']=preserved_outcomes(a.preserved_run_log.read_text(),a.preserved_exit_code,existing_data)
        if a.filter:
            print('test(/(^|::)('+'|'.join(names)+')$/)')
        else:
            print(json.dumps(result,sort_keys=True))
            print('Mechanical only: not assertion quality, proof, mutant cause, GUI behavior or independent acceptance.')
    except (ValueError,OSError,KeyError,TypeError,AttributeError) as e:
        print('FAIL: '+str(e),file=sys.stderr);return 1
    return 0


if __name__=='__main__':
    sys.exit(main())
