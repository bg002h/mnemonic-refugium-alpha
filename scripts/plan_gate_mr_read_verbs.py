#!/usr/bin/env python3
"""Plan gate for design/PLAN_pp-mr-read-verbs.md (unit pp-mr-read-verbs, spec section 18 + E107).

Stages (each prints PASS/FAIL lines; the run exits 0 iff every check passes):
  coverage  design/PLAN_pp-mr-read-verbs-coverage.tsv: every unit (sentence, bullet, table row) of spec
            section 18 and of erratum E107 has exactly one quote (the unit's first 110 characters, white
            space joined) and every quote is a unit and occurs in the spec; every owner cell is
            "covered by <tokens>", "not this plan's: <reason>" or "gap Gn", and each token resolves: a row of
            the plan's Rows table, a step (P0..P7, M, P8), BI-n, a test of the tests TSV, or a test fn
            defined under crates/; each Gn is a row of the plan's Gaps table.
  rows      the plan's tables against the spec: the Rows table holds exactly the spec's pp_rv_ rows (gated
            rows = the <!-- gate:red --> block; terminal, item 11, build rows from section 18), each at a
            step P1..P7 where what it asserts on already exists (the mechanical placement checks below),
            with a kind that matches the spec and a non-empty "wrong implementation" cell; the Tests table
            holds exactly the 132 tests of design/pp-mr-read-verbs-tests.tsv with the TSV's file and cause
            and steps that fit the cause; the BI table holds BI-1..BI-11 with owed ids
            pp-mr-read-verbs-bi-1..11 and a closing step not before the last step of any of its rows;
            the plan has no code fence and names its model.
  tests     a scan of crates/*/tests (and src/w1t_tests) for the old texts of items 4, 7 and 10: every
            hit (file, fn) is a TSV test or a row of the plan's "Scan hits" table with a disposition, and
            every such row is a real hit.
  red       the spec gate's red stage (scripts/spec-gate-mr-read-verbs.sh red) run with MR (an `mr` built from
            a tree whose crates/ and Cargo.lock equal origin/master's, checked here): every gated row's
            Today checks hold and its Expected checks do not all hold on that `mr`, so each is seen to
            fail for the reason its Today cell states; the output must name each gated plan row twice.
  all       coverage, rows, tests, red, in that order (each stage is announced).
  selftest  plants a bad owner token, an altered quote, a bad step, a deleted BI row, a code fence, a missing
            scan row, the item 7 (g) scan row removed, the stem row a step early and a missing MR into scratch
            copies and requires coverage, rows, tests and red to FAIL on them; exits 0 iff all fail.
No stage, or an unknown one: exit 2.

What it does NOT cover: the build (no row's Expected is seen to PASS: there is no implementation yet); the
mutants named in the Rows table's last column (not run: they need the build); that a row's phase is the
right one beyond the mechanical placement checks (flags, the fingerprint template, the unconfirmed flag,
export's fingerprint refusal, spend-line and stem flags, item 7 (g)'s help line, the procedure words);
the printed nextest filters and their match counts (nothing exists to match); the terminal row and the
harness and build rows (item 11's, the in-process rows, the AT, child and kit rows: no `mr` today runs
them; the spec gate does not either); that the scan's patterns name every old text (hand-picked);
the manual's new wording, the WORDING_REVIEW row, TRACE, CI; that the TSV and the scan list are complete
(the build's full-suite run is the authority, section 18 "Tests that change"); that an owner cell's
rows really exercise the sentence (a reviewer reads those).
"""
import os, re, subprocess, sys, tempfile, shutil

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = subprocess.run(['git', '-C', HERE, 'rev-parse', '--show-toplevel'], capture_output=True, text=True,
                      check=True).stdout.strip()
PLAN = os.environ.get('PLAN', os.path.join(ROOT, 'design/PLAN_pp-mr-read-verbs.md'))
SPEC = os.environ.get('SPEC', os.path.join(ROOT, 'design/SPEC_refugium_mr1.md'))
ERR = os.environ.get('ERR', os.path.join(ROOT, 'design/SPEC_ERRATA_mr_v0_1.md'))
TSV = os.environ.get('TSV', os.path.join(ROOT, 'design/pp-mr-read-verbs-tests.tsv'))
COV = os.environ.get('COV', os.path.join(ROOT, 'design/PLAN_pp-mr-read-verbs-coverage.tsv'))
MR = os.environ.get('MR', '')
PFX = 110
STEPS = ['P0', 'P1', 'P2', 'P3', 'P4', 'P5', 'P6', 'P7', 'M', 'P8']
WARN_ROWS = ('pp_rv_warn_long_passphrase', 'pp_rv_warn_non_ascii', 'pp_rv_warn_two_seeds_once_each',
             'pp_rv_warn_none_at_100', 'pp_rv_warn_seat_lines')
ROW_STEPS = ['P1', 'P2', 'P3', 'P4', 'P5', 'P6', 'P7']
KINDS = ('gated', 'terminal', 'harness', 'build')
CAUSES = ('export', 'text', 'text-snapshot', 'corpus', 'kit-text', 'kit-golden', 'kit-base')
TSV_COUNT = 132
GATED_COUNT = 68

RESULTS = []


def check(name, ok, detail=''):
    RESULTS.append((bool(ok), name))
    print(('PASS ' if ok else 'FAIL ') + name + ('' if ok else f'  [{detail}]'))
    return bool(ok)


def norm(s):
    return re.sub(r'\s+', ' ', s).strip()


# ---- units of the spec section 18 and of E107 -------------------------------------------------------------

def split_sent(p):
    out, cur, inb, i = [], '', False, 0
    while i < len(p):
        c = p[i]
        cur += c
        if c == '`':
            inb = not inb
        if (not inb and c in '.?' and i + 2 < len(p) and p[i + 1] == ' ' and (p[i + 2].isupper() or p[i + 2] in '(`"')
                and not re.search(r'\b(e\.g|i\.e|etc|vs)\.$', cur) and not re.search(r'(^|[\s*#])\d+\.$', cur)
                and not cur.strip().endswith('18.')):
            out.append(cur)
            cur = ''
            i += 2
            continue
        i += 1
    if cur.strip():
        out.append(cur)
    return out


def sec18(text):
    return text[text.index('## 18. The read verbs take a passphrase'):]


def spec_units(text):
    lines = sec18(text).split('\n')
    blocks, cur = [], []
    for l in lines:
        if l.strip() == '':
            if cur:
                blocks.append(cur)
                cur = []
        else:
            cur.append(l)
    if cur:
        blocks.append(cur)
    res, ctx = [], 'head'
    for b in blocks:
        first = b[0]
        m = re.match(r'\*\*(\d+)\. ', first)
        if m:
            ctx = 'item' + m.group(1)
        elif first.startswith('**Status'):
            ctx = 'status'
        elif first.startswith('**What binds'):
            ctx = 'binds'
        elif first.startswith('**RED rows'):
            ctx = 'redrows'
        elif first.startswith('**Tests that change'):
            ctx = 'tests'
        elif first.startswith('**Build impact'):
            ctx = 'bi'
        elif first.startswith('Gate fixtures beyond'):
            ctx = 'fix'
        elif first.startswith('A row that needs a terminal'):
            ctx = 'terminal'
        elif first.startswith('The rows of item 11 need'):
            ctx = 'item11rows'
        if first.startswith('|') or first.startswith('<!--'):
            for l in b:
                if (l.startswith('|') and not re.match(r'^\|[-| ]+\|$', l) and not l.startswith('| Row |')
                        and not l.startswith('| |')):
                    res.append((ctx, norm(l)))
            continue
        paras, cp = [], []
        for l in b:
            if re.match(r'^(- |\d+\. |   ?- )', l) and cp:
                paras.append(cp)
                cp = [l]
            else:
                cp.append(l)
        if cp:
            paras.append(cp)
        for p in paras:
            for s in split_sent(norm(' '.join(p))):
                if s.strip():
                    res.append((ctx, s.strip()))
    return res


def e104_units(text):
    i = text.index('## E107 (erratum)')
    sec = text[i:]
    j = sec.find('\n## E', 10)
    sec = sec[:j] if j > 0 else sec
    out = []
    for p in [p for p in sec.split('\n\n') if p.strip()][1:]:
        for s in re.split(r'(?<=[.?]) (?=[A-Z`(§])', norm(p)):
            if s.strip():
                out.append(('E107', s.strip()))
    return out


def all_units(spec_path=None, err_path=None):
    return (spec_units(open(spec_path or SPEC, encoding='utf-8').read())
            + e104_units(open(err_path or ERR, encoding='utf-8').read()))


# ---- the plan's tables --------------------------------------------------------------------------------------

def table(text, head):
    i = text.index(head)
    out = []
    for line in text[i:].split('\n'):
        if line.startswith('|'):
            out.append([c.strip() for c in line.strip().strip('|').split(' | ')])
        elif out:
            break
    return out[2:]


def tick(c):
    return c.strip().strip('`')


def plan_tables(plan_path):
    p = open(plan_path, encoding='utf-8').read()
    t = {}
    t['text'] = p
    t['rows'] = {tick(r[0]): r for r in table(p, '| Row | Step |')}
    t['tests'] = {tick(r[0]): r for r in table(p, '| Test | File |')}
    t['bi'] = {r[0]: r for r in table(p, '| BI | Closed at |')}
    t['gaps'] = {r[0]: r for r in table(p, '| Gap | Sentence |')}
    t['scan'] = {(tick(r[0]), tick(r[1])): r for r in table(p, '| Scan file | Scan fn |')}
    return t


def tsv_tests(path=None):
    rows = [l.rstrip('\n').split('\t') for l in open(path or TSV, encoding='utf-8')
            if l.strip() and not l.startswith('#')]
    return rows


def crate_fns():
    names = set()
    for r, _, fs in os.walk(os.path.join(ROOT, 'crates')):
        for f in fs:
            if f.endswith('.rs'):
                try:
                    t = open(os.path.join(r, f), encoding='utf-8', errors='replace').read()
                except OSError:
                    continue
                names.update(re.findall(r'\bfn\s+(\w+)', t))
    return names


# ---- spec rows ---------------------------------------------------------------------------------------------

def spec_rows(spec_path=None):
    s = sec18(open(spec_path or SPEC, encoding='utf-8').read())
    a, b = s.find('<!-- gate:red -->'), s.find('<!-- /gate:red -->')
    gated = {}
    for line in s[a:b].split('\n'):
        if line.startswith('| pp_rv_'):
            cells = [c.strip() for c in line.strip().strip('|').split(' | ')]
            gated[cells[0]] = cells
    bi = s[s.index('**Build impact**'):]
    names = set(re.findall(r'pp_rv_\w+', s))
    items = {}
    for m in re.finditer(r'^(\d+)\. ', bi, re.M):
        items[int(m.group(1))] = m.start()
    order = sorted(items)
    bi_of = {}
    for k, n in enumerate(order):
        end = items[order[k + 1]] if k + 1 < len(order) else len(bi)
        for r in re.findall(r'pp_rv_\w+', bi[items[n]:end]):
            bi_of.setdefault(r, set()).add(n)
    order_rows = list(gated)
    a, b = order_rows.index('pp_rv_export_passphrase_stdin'), order_rows.index('pp_rv_stdin_tab_refused')
    for r in order_rows[a:b + 1]:
        bi_of.setdefault(r, set()).add(1)
    return gated, names, bi_of


# ---- stages ------------------------------------------------------------------------------------------------

def stage_coverage(plan_path=None, spec_path=None, err_path=None, cov_path=None):
    t = plan_tables(plan_path or PLAN)
    units = all_units(spec_path, err_path)
    spec_n = norm(open(spec_path or SPEC, encoding='utf-8').read())
    err_n = norm(open(err_path or ERR, encoding='utf-8').read())
    cov = [l.rstrip('\n').split('\t') for l in open(cov_path or COV, encoding='utf-8')
           if l.strip() and not l.startswith('# ')]
    check('coverage: 3 columns per row', all(len(r) == 3 for r in cov), 'bad row')
    cov = [r for r in cov if len(r) == 3]
    quotes = [r[0] for r in cov]
    check('coverage: no duplicate quote', len(set(quotes)) == len(quotes), f'{len(quotes) - len(set(quotes))} dup')
    want = [u[:PFX].rstrip() for _, u in units]
    check('coverage: unit prefixes are unique', len(set(want)) == len(want), 'two units share 110 chars')
    check(f'coverage: {len(want)} units, each has its quote', set(want) <= set(quotes),
          f'missing: {sorted(set(want) - set(quotes))[:3]}')
    check('coverage: every quote is a unit', set(quotes) <= set(want), f'stale: {sorted(set(quotes) - set(want))[:3]}')
    for q in quotes:
        if not (q in spec_n or q in err_n):
            check(f'coverage: quote occurs in the spec: {q[:50]!r}', False, 'not in the spec')
    check('coverage: every quote occurs in the spec or E107', all(q in spec_n or q in err_n for q in quotes))
    tsv_names = {r[0] for r in tsv_tests()}
    fns = crate_fns()
    steps = set(STEPS) | {'BI-%d' % i for i in range(1, 12)}
    for q, sec, owner in cov:
        if owner.startswith("not this plan's: "):
            check(f'coverage owner not-plan reason: {q[:40]!r}', len(owner) > 20, 'empty reason')
            continue
        if owner.startswith('gap '):
            gs = [g.strip() for g in owner[4:].split(',')]
            check(f'coverage gap resolves: {q[:40]!r}', all(g in t['gaps'] for g in gs), f'{gs}')
            continue
        if not owner.startswith('covered by '):
            check(f'coverage owner grammar: {q[:40]!r}', False, owner[:40])
            continue
        toks = [x.strip() for x in owner[len('covered by '):].split(',') if x.strip()]
        bad = [x for x in toks if not (x in t['rows'] or x in steps or x in tsv_names or x in fns)]
        check(f'coverage tokens resolve: {q[:40]!r}', toks and not bad, f'unresolved {bad}')
    used = {x.strip() for _, _, o in cov if o.startswith('covered by ')
            for x in o[len('covered by '):].split(',')}
    used_gaps = {g.strip() for _, _, o in cov if o.startswith('gap ') for g in o[4:].split(',')}
    unrow = sorted(set(t['rows']) - used)
    check('coverage: every plan row is the owner of some sentence', not unrow, f'unused: {unrow}')
    check('coverage: every gap in the Gaps table is used', set(t['gaps']) <= used_gaps,
          f'unused: {sorted(set(t["gaps"]) - used_gaps)}')


def step_index(s):
    return STEPS.index(s)


def stage_rows(plan_path=None, spec_path=None):
    t = plan_tables(plan_path or PLAN)
    gated, names, bi_of = spec_rows(spec_path)
    rows = t['rows']
    check('rows: plan rows = the spec rows', set(rows) == names,
          f'missing {sorted(names - set(rows))[:4]}, extra {sorted(set(rows) - names)[:4]}')
    check(f'rows: {len(gated)} gated rows in the spec block', len(gated) == GATED_COUNT, str(len(gated)))
    for n, r in rows.items():
        if len(r) != 5:
            check(f'rows {n}: 5 cells', False, f'{len(r)}')
            continue
        step, kind, expected, mutant = tick(r[1]), tick(r[2]), r[3], r[4]
        spec_kind = 'gated' if n in gated else None
        ok = (step in ROW_STEPS and kind in KINDS and expected.strip() and mutant.strip()
              and ((kind == 'gated') == (n in gated)))
        check(f'rows {n}: step, kind, expected, mutant', ok, f'{step} {kind}')
        if n in gated:
            args, stdin, today, exp = gated[n][1], gated[n][2], gated[n][3], gated[n][4]
            need = 'P1' if ('--passphrase-stdin' in args or '--passphrase-file' in args) else 'P0'
            if 'passphrase was given' in exp:
                need = 'P2'
            if '--accept-unconfirmed-seeds' in args or 'is unconfirmed' in exp or 'confirmed by' in exp:
                need = 'P3'
            if n == 'pp_rv_export_fp_refused':
                need = 'P3'
            if args.startswith('export') and 'mr: seat @' in exp and 'no given seed has its fingerprint' in exp:
                need = 'P3'
            if 'Use seeds nothing on the card confirms' in exp:
                need = 'P3'
            if '--seat-lines' in args and 'passphrase was given' in exp:
                need = 'P4'
            if n in WARN_ROWS:
                need = 'P5'
            if n in ('pp_rv_export_spend_line_carries_seed_seat_value',) or 'GIVEN_SEED' in exp or 'then, after the empty line' in exp:
                need = 'P4'
            if any(x.strip().startswith('out~') and '--passphrase-stdin ' in x and 'stem:' in x
                   for x in exp.split(';;')):
                need = 'P4'
            if "Refused (exit 2): give a seed's passphrase" in exp:
                need = 'P4'
            if args.startswith('procedure'):
                need = 'P7'
            if n.startswith('pp_rv_passphrase_note') or n in ('pp_rv_verify_card_form_note', 'pp_rv_verify_seat_lines_text',
                                                              'pp_rv_verify_hot_record_passphrase_text'):
                need = 'P4'
            check(f'rows {n}: step {step} is at or after the step its assertions need ({need})',
                  step_index(step) >= step_index(need) if step in STEPS else False)
            parts = [x.strip() for x in expected.split(' ;; ') if x.strip()]
            parts = [x[:-3].rstrip() if x.endswith('...') else x for x in parts]
            check(f'rows {n}: expected cell is an abridgement of the spec cell', parts and parts[0].startswith('rc=')
                  and all(x in exp for x in parts), 'a part is not in the spec row')
    bis = t['bi']
    check('BI: BI-1..BI-11', set(bis) == {'BI-%d' % i for i in range(1, 12)}, str(sorted(bis)))
    for k in range(1, 12):
        r = bis.get('BI-%d' % k)
        if not r or len(r) != 4:
            check(f'BI-{k}: 4 cells', False)
            continue
        closed = tick(r[1])
        check(f'BI-{k}: owed id', tick(r[2]) == f'pp-mr-read-verbs-bi-{k}', r[2])
        check(f'BI-{k}: closing step valid', closed in STEPS, closed)
        mine = [n for n, s in bi_of.items() if k in s and n in rows]
        late = [n for n in mine if closed in STEPS and step_index(tick(rows[n][1])) > step_index(closed)]
        check(f'BI-{k}: no row of the item lands after its closing step', not late, f'late: {late}')
    tests = tsv_tests()
    check(f'tests: {TSV_COUNT} rows in the TSV', len(tests) == TSV_COUNT, str(len(tests)))
    check('tests: plan Tests table = the TSV tests', set(t['tests']) == {r[0] for r in tests},
          f'missing {sorted({r[0] for r in tests} - set(t["tests"]))[:3]}, extra {sorted(set(t["tests"]) - {r[0] for r in tests})[:3]}')
    for name, f, cause in tests:
        r = t['tests'].get(name)
        if not r or len(r) != 4:
            continue
        sts = [s.strip() for s in tick(r[3]).split(',') if s.strip()]
        ok = (tick(r[1]) == f and tick(r[2]) == cause and sts and all(s in STEPS for s in sts))
        causes = cause.split('+')
        for c in causes:
            if c == 'export':
                ok = ok and 'P3' in sts
            if c in ('kit-text', 'kit-golden', 'kit-base'):
                ok = ok and 'P7' in sts
            if c == 'text-snapshot':
                ok = ok and 'P4' in sts
            if c == 'text':
                ok = ok and any(s in sts for s in ('P2', 'P4'))
            if c == 'corpus':
                ok = ok and any(s in sts for s in ('P2', 'P3', 'P4', 'P7'))
        check(f'tests {name}: file, cause, steps fit', ok, f'{r[1:]}')
    p = t['text']
    check('plan: no code fence', '```' not in p)
    check('plan: names its model', 'Claude Sonnet 5.5 (claude-sonnet-5-5)' in p)
    for s in STEPS:
        check(f'plan: step heading {s}', re.search(r'^## Step %s\b' % s, p, re.M) is not None)


SCAN_PATS = ['no passphrase yet', 'take no passphrase', 'takes no passphrase', 'cannot fill its seats in `export` yet',
             'until `mr` takes passphrases', 'that has no passphrase of its own', 'compare the xpub your signer shows',
             'card form cannot take yet', 'tried there as a candidate', 'only seeds with a passphrase',
             'which `export` takes none for', 'mr` takes no passphrase',
             # plan review r1 I-3: item 7 (g)'s refusal and help line, item 7 (h)
             "parent's passphrase on stdin, twice", 'is asked on stdin when', 'takes none here']


def scan_hits():
    names = {(r[1], r[0]) for r in tsv_tests()}
    hits = {}
    for root, _, fs in os.walk(os.path.join(ROOT, 'crates')):
        if '/tests' not in root and '/src/w1t_tests' not in root:
            continue
        for f in fs:
            p = os.path.join(root, f)
            rel = os.path.relpath(p, ROOT)
            try:
                t = open(p, encoding='utf-8', errors='replace').read()
            except OSError:
                continue
            for pat in SCAN_PATS:
                for m in re.finditer(re.escape(pat), t):
                    if rel.endswith('.rs'):
                        fn = None
                        for mm in re.finditer(r'\bfn\s+(\w+)', t[:m.start()]):
                            fn = mm.group(1)
                        key = (rel, fn or '<top>')
                    else:
                        key = (rel, '<file>')
                    hits.setdefault(key, set()).add(pat)
    tsv_files = {r[1] for r in tsv_tests()}
    return {k: v for k, v in hits.items() if k not in names}, tsv_files


def stage_tests(plan_path=None):
    t = plan_tables(plan_path or PLAN)
    hits, _ = scan_hits()
    listed = set(t['scan'])
    check(f'scan: {len(hits)} hits outside the TSV, each listed in the plan', set(hits) <= listed,
          f'unlisted: {sorted(set(hits) - listed)[:4]}')
    check('scan: every listed row is a real hit', listed <= set(hits), f'stale: {sorted(listed - set(hits))[:4]}')
    for k, r in t['scan'].items():
        check(f'scan {k[1]}: disposition', len(r) == 3 and len(r[2]) > 8, 'empty')


def stage_red(plan_path=None, mr=None):
    mr = mr if mr is not None else MR
    ok = bool(mr) and os.path.exists(mr)
    check('red: MR is set and exists', ok, 'set MR to an mr built from origin/master code')
    if not ok:
        return
    git = lambda *a: subprocess.run(['git', '-C', ROOT] + list(a), capture_output=True, text=True).stdout.strip()
    for path in ('crates', 'Cargo.lock'):
        a, b = git('rev-parse', 'origin/master:' + path), git('rev-parse', 'HEAD:' + path)
        check(f'red: {path} at HEAD equals origin/master ({a[:8]})', a and a == b, f'{a[:8]} vs {b[:8]}')
    env = dict(os.environ, MR=mr)
    r = subprocess.run(['bash', os.path.join(HERE, 'spec-gate-mr-read-verbs.sh'), 'red'], capture_output=True,
                       text=True, env=env)
    last = [l for l in r.stdout.split('\n') if l.startswith('GATE:')]
    check('red: the spec gate red stage passes (Today holds, Expected fails, every gated row)',
          r.returncode == 0 and last and 'GATE: PASS' in last[-1], (last or [r.stderr[-200:]])[-1])
    t = plan_tables(plan_path or PLAN)
    for n, row in t['rows'].items():
        if tick(row[2]) == 'gated':
            a = f'PASS red {n}: today holds' in r.stdout
            b = f'PASS red {n}: expected fails today' in r.stdout
            check(f'red {n}: seen to fail on origin/master code for its Today reason', a and b)


def run_all():
    for s in ('coverage', 'rows', 'tests', 'red'):
        print(f'== stage {s}')
        {'coverage': stage_coverage, 'rows': stage_rows, 'tests': stage_tests, 'red': stage_red}[s]()


def fails():
    return sum(1 for ok, _ in RESULTS if not ok)


def stage_fails(fn, *a, **k):
    RESULTS.clear()
    import io, contextlib
    with contextlib.redirect_stdout(io.StringIO()):
        try:
            fn(*a, **k)
        except Exception:
            return True
    return fails() > 0


def selftest():
    d = tempfile.mkdtemp(dir=os.environ.get('TMPDIR', '/scratch/cache'))
    ok_all = True
    try:
        plan = open(PLAN, encoding='utf-8').read()
        cov = open(COV, encoding='utf-8').read()

        def w(name, text):
            p = os.path.join(d, name)
            open(p, 'w', encoding='utf-8').write(text)
            return p
        first_cov = [l for l in cov.split('\n') if '\tcovered by ' in l][0]
        bad_owner = cov.replace(first_cov, first_cov.rsplit('\t', 1)[0] + '\tcovered by pp_rv_no_such_row')
        altered = cov.replace(first_cov, 'X' + first_cov, 1)
        tests = [
            ('coverage: a bad owner token', stage_coverage, dict(cov_path=w('c1.tsv', bad_owner))),
            ('coverage: an altered quote', stage_coverage, dict(cov_path=w('c2.tsv', altered))),
            ('rows: a row at step P9', stage_rows, dict(plan_path=w('p1.md', re.sub(r'(\| `pp_rv_export_passphrase_stdin` \| )P1', r'\1P9', plan, count=1)))),
            ('rows: a deleted BI row', stage_rows, dict(plan_path=w('p2.md', re.sub(r'^\| BI-7 \|.*\n', '', plan, flags=re.M)))),
            ('rows: a code fence', stage_rows, dict(plan_path=w('p3.md', plan + '\n```\nx\n```\n'))),
            ('tests: a missing scan row', stage_tests, dict(plan_path=w('p4.md', re.sub(r'^\| `?crates/mr-cli/tests/fi8_checklist.rs`? \|.*\n', '', plan, count=1, flags=re.M)))),
            ('tests: the item 7 (g) scan row removed (review r1 I-3 pattern)', stage_tests, dict(plan_path=w('p5.md', re.sub(r'^\| `crates/mr-cli/tests/pr51_build.rs` \| `m11_verify_flag_passphrase` \|.*\n', '', plan, count=1, flags=re.M)))),
            ('rows: the stem row at P3 (needs P4)', stage_rows, dict(plan_path=w('p6.md', re.sub(r'(\| `pp_rv_export_stem_carries_passphrase_flag` \| )P4', r'\1P3', plan, count=1)))),
            ('red: a missing MR', stage_red, dict(mr='/nonexistent/mr')),
        ]
        for label, fn, kw in tests:
            bad = stage_fails(fn, **kw)
            print(('PASS' if bad else 'FAIL') + ' selftest: ' + label + (' (stage failed as required)' if bad else ' (stage did NOT fail)'))
            ok_all = ok_all and bad
    finally:
        shutil.rmtree(d, ignore_errors=True)
    return 0 if ok_all else 1


def main(argv):
    if len(argv) != 2 or argv[1] not in ('coverage', 'rows', 'tests', 'red', 'all', 'selftest'):
        print('usage: plan-gate-mr-read-verbs.sh coverage|rows|tests|red|all|selftest', file=sys.stderr)
        return 2
    s = argv[1]
    if s == 'selftest':
        return selftest()
    if s == 'all':
        run_all()
    else:
        {'coverage': stage_coverage, 'rows': stage_rows, 'tests': stage_tests, 'red': stage_red}[s]()
    n, f = len(RESULTS), fails()
    print(f'GATE: {"PASS" if f == 0 else "FAIL"} ({n} checks, {f} failed)')
    return 0 if f == 0 else 1


if __name__ == '__main__':
    sys.exit(main(sys.argv))
