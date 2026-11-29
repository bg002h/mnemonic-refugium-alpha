"""Checks for design/PLAN_sitting_kit_day.md against design/SPEC_sitting_kit_day.md; run by
scripts/plan-gate-sitting-kit-day.sh (its header says what this covers and what it does not). stdlib only.

usage: python3 -I plan_gate_sitting_kit_day.py check  [PLAN SPEC TSV]
       python3 -I plan_gate_sitting_kit_day.py selftest
       python3 -I plan_gate_sitting_kit_day.py names  red|green N        (prints the nextest filter and the expected sets)
       python3 -I plan_gate_sitting_kit_day.py judge  red|green N LOG   (reads a nextest log)
"""
import os
import re
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
D_PLAN = os.path.join(ROOT, "design", "PLAN_sitting_kit_day.md")
D_SPEC = os.path.join(ROOT, "design", "SPEC_sitting_kit_day.md")
D_TSV = os.path.join(ROOT, "design", "PLAN_sitting_kit_day-coverage.tsv")
PLAN_ROWS = {"ms_kit_plan_two_payloads": "kitday-bi-3"}
STEPS = ["G1", "G2", "G3", "G4", "G5", "G6", "G7"]


def norm(t):
    return re.sub(r"\s+", " ", t).strip()


def section(s, head, nxt):
    return s.split(head, 1)[1].split(nxt, 1)[0]


def spec_facts(spec):
    s = open(spec).read()
    k11 = section(s, "## K11.", "## K12.")
    k13 = section(s, "## K13.", "## K14.")
    k14 = section(s, "## K14.", "## K15.")
    k18 = section(s, "## K18.", "## K19.")
    rows = {m.group(1): m.group(0) for m in re.finditer(r"^\| (ms_kit_\w+) \|.*$", k13, re.M)}
    ids = re.findall(r"^\| (ST-\S+) \|", k11, re.M)
    names14 = sorted(set(re.findall(r"`(ms_\w+)`", k14)) - set(rows))
    items = re.findall(r"^(\d+)\. ", k18, re.M)
    heads = set(re.findall(r"^#{2,3} (K\d+[a-z]?(?:\.\d+)?)[. ]", s, re.M))
    return dict(text=s, rows=rows, ids=ids, k14=k14, names14=names14, items=items, heads=heads)


def table(text, head):
    """Rows of the markdown table that follows the line starting `head`, as lists of cells."""
    i = text.index(head)
    out = []
    for line in text[i:].splitlines():
        if line.startswith("|"):
            out.append([c.strip() for c in line.strip().strip("|").split("|")])
        elif out:
            break
    return out[2:]  # drop header and separator


def tick(c):
    return c.strip("`")


def parse_plan(plan):
    p = open(plan).read()
    rows = {r[0].strip("`"): r for r in table(p, "| Row | Where |")}
    tests = {r[0].strip("`"): r for r in table(p, "| Test | Rule |")}
    k18 = {r[0]: r for r in table(p, "| Item | Owed id |")}
    return p, rows, tests, k18


def check(plan, spec, tsv):
    f = spec_facts(spec)
    p, rows, tests, k18 = parse_plan(plan)
    res = []

    def ok(name, cond, detail=""):
        res.append((bool(cond), name, detail))

    ok("no code fence", "```" not in p)
    want = set(f["rows"])
    got = {n for n in rows if n.startswith("ms_kit_")}
    ok("every spec K13 row is in the plan's Rows table", want <= got, f"missing: {sorted(want - got)}")
    extra = got - want - set(PLAN_ROWS)
    ok("every plan ms_kit_ row names a spec row or the plan row", not extra, f"unknown: {sorted(extra)}")
    ok("plan rows name an owed id that is in the K18 map",
       all(any(r[1].strip("`") == i for r in k18.values()) for i in PLAN_ROWS.values()))
    badstep = [n for n, r in rows.items() if r[-1] not in STEPS]
    ok("every row has a step G1..G7", not badstep, str(badstep))
    badred = [n for n, r in rows.items() if not r[2]]
    ok("every row has a RED cell", not badred)
    n14 = set(f["names14"]) - {n for n in f["names14"] if n in want}
    t14 = set(tests)
    ok("every spec K14 name is in the Tests table", n14 <= t14, f"missing: {sorted(n14 - t14)}")
    ok("the Tests table holds only spec K14 names", t14 <= n14, f"unknown: {sorted(t14 - n14)}")
    bad = [n for n, r in tests.items() if r[1] not in "ABCD" or r[2] not in STEPS or r[3] not in ("fail", "report", "n/a")]
    ok("every Tests row has a rule A-D, a step and a RED word", not bad, str(bad))
    ok("K18 items 1..13 are all in the plan's map", [r[0] for r in k18.values()] == f["items"],
       f"spec {f['items']} plan {list(k18)}")
    # coverage tsv
    kinds = {"ID": [], "SEC": [], "Q": []}
    for line in open(tsv).read().splitlines():
        if not line or line.startswith("#"):
            continue
        c = line.split("\t")
        kinds[c[0]].append(c)
    # ids
    idmap = {c[1]: c[3] for c in kinds["ID"]}
    ok("tsv lists every K11 id once", sorted(idmap) == sorted(f["ids"]) and len(kinds["ID"]) == len(f["ids"]))
    k13text = f["rows"]
    for i in f["ids"]:
        pat = re.compile(re.escape(i) + r"(?![0-9A-Za-z])")
        r = [n for n, t in k13text.items() if pat.search(t)]
        exp = ",".join(r) if r else ("K14" if pat.search(f["k14"]) else None)
        got_t = idmap.get(i, "")
        if i == "ST-PL-21":
            good = got_t == "withdrawn"
        elif exp is not None:
            good = got_t == exp and all(x in rows for x in r)
        else:
            good = got_t == "unpinned" or (got_t.startswith("plan:") and got_t[5:] in p)
        if not good:
            ok(f"id {i} maps as the spec text says", False, f"tsv {got_t!r}, spec {exp!r}")
    unp = [i for i, t in idmap.items() if t == "unpinned"]
    plp = [i for i, t in idmap.items() if t.startswith("plan:")]
    ok("ids: unpinned and plan-pinned", True, f"unpinned {unp}; plan-pinned {plp}")
    # sections
    for c in kinds["SEC"]:
        sec, tgt = c[1], c[3]
        if sec not in f["heads"]:
            ok(f"section {sec} exists in the spec", False)
            continue
        for t in tgt.split(","):
            if t.startswith(("not-this-plan:", "ID lines", "Rows table", "K14", "K18 map", "step:")):
                continue
            if t not in rows:
                ok(f"section {sec} names row {t}", False)
    ok("every spec section K0..K20 has a tsv line", {c[1] for c in kinds["SEC"]} >= {h for h in f["heads"] if re.fullmatch(r"K\d+[a-z]?(\.\d+)?", h)},
       str(sorted({h for h in f["heads"]} - {c[1] for c in kinds["SEC"]})))
    # quotes
    spec_n = norm(f["text"])
    badq = [c[1] for c in kinds["Q"] if norm(c[1]) not in spec_n]
    ok(f"every quoted sentence occurs in the spec ({len(kinds['Q'])} quotes)", not badq, str(badq))
    badqr = [(c[1], t) for c in kinds["Q"] for t in c[3].split(",") if t not in rows]
    ok("every quote's rows exist in the plan", not badqr, str(badqr))
    badqs = [c[2] for c in kinds["Q"] if c[2] not in f["heads"]]
    ok("every quote's section exists", not badqs, str(badqs))
    # legs
    legs = re.findall(r"^- `(ms_kit_\w+)` plan leg \d+:", p, re.M)
    ok("every plan leg belongs to a row", all(l in rows for l in legs))
    # counts
    a = sum(1 for r in tests.values() if r[1] == "A")
    b = sum(1 for r in tests.values() if r[1] == "B")
    c_ = sum(1 for r in tests.values() if r[1] == "C")
    d = sum(1 for r in tests.values() if r[1] == "D")
    per = {s: sum(1 for r in rows.values() if r[-1] == s) for s in STEPS}
    exp_counts = [
        f"spec K13 rows {len(want)}",
        f"plan rows {len(PLAN_ROWS)} ({len(want) + len(PLAN_ROWS)} in the Rows table)",
        f"K14 tests {len(tests)} (A {a}, B {b}, C {c_}, D {d})",
        f"K18 items {len(f['items'])}",
        f"K11 ids {len(f['ids'])} (withdrawn 1; pinned by a spec row or K14 test {len(f['ids']) - 1 - len(unp) - len(plp)}; unpinned by the spec 7, of which the plan pins {len(plp)}",
        f"plan legs {len(legs)}",
        f"steps G1 {per['G1']} rows, G2 {per['G2']}, G3 {per['G3']}, G4 {per['G4']}, G5 {per['G5']}, G6 {per['G6']} (G7 {per['G7']})",
    ]
    cnt = p[p.index("Counts the gate checks"):]
    for e in exp_counts:
        ok(f"counts line holds: {e[:60]}", norm(e) in norm(cnt), e)
    ok("unpinned by the spec is 7 = plan-pinned + still unpinned", len(unp) + len(plp) == 7, f"{len(unp)}+{len(plp)}")
    return res


def report(res):
    bad = 0
    for good, name, detail in res:
        print(("PASS " if good else "FAIL ") + name + ("" if good or not detail else f": {detail}"))
        bad += 0 if good else 1
    print(f"plan gate: {len(res) - bad} passed, {bad} failed")
    return bad == 0


def selftest():
    tmp = tempfile.mkdtemp(prefix="plan-self-", dir=os.environ.get("TMPDIR", "/scratch/cache"))
    plan, tsv = open(D_PLAN).read(), open(D_TSV).read()
    plants = [
        ("row deleted", lambda p, t: (re.sub(r"^\| `ms_kit_wipe` .*\n", "", p, flags=re.M), t)),
        ("row renamed", lambda p, t: (p.replace("| `ms_kit_help` |", "| `ms_kit_helpx` |", 1), t)),
        ("K14 test dropped", lambda p, t: (re.sub(r"^\| `ms_ram_none_warns` .*\n", "", p, flags=re.M), t)),
        ("K18 item dropped", lambda p, t: (re.sub(r"^\| 5 \| .*\n", "", p, flags=re.M), t)),
        ("quote changed", lambda p, t: (p, t.replace("No limit on tries.", "No limit on tryes.", 1))),
        ("count changed", lambda p, t: (p.replace("K18 items 13", "K18 items 12", 1), t)),
        ("code fence added", lambda p, t: (p + "\n" + "`" * 3 + "\nx\n" + "`" * 3 + "\n", t)),
    ]
    caught = 0
    for name, fn in plants:
        pp, tt = fn(plan, tsv)
        if pp == plan and tt == tsv:
            print(f"FAIL self-test {name}: plant did not change anything")
            continue
        pf, tf = os.path.join(tmp, "plan.md"), os.path.join(tmp, "cov.tsv")
        open(pf, "w").write(pp)
        open(tf, "w").write(tt)
        res = check(pf, D_SPEC, tf)
        if any(not g for g, _, _ in res):
            print(f"PASS self-test {name}: caught ({next(n for g, n, _ in res if not g)})")
            caught += 1
        else:
            print(f"FAIL self-test {name}: not caught")
    os.remove(os.path.join(tmp, "plan.md"))
    os.remove(os.path.join(tmp, "cov.tsv"))
    os.rmdir(tmp)
    print(f"self-test: {caught} of {len(plants)} caught")
    return caught == len(plants)


def sets(mode, n):
    p, rows, tests, _ = parse_plan(D_PLAN)
    idx = STEPS.index(n)
    upto = lambda s: STEPS.index(s) <= idx
    before = lambda s: STEPS.index(s) < idx
    dd = [x for x, r in tests.items() if r[1] == "D"]
    if mode == "red":
        fail = [x for x, r in rows.items() if r[-1] == n]
        fail += [x for x, r in tests.items() if r[1] in "BC" and r[2] == n and r[3] == "fail"]
        keep = [x for x, r in rows.items() if before(r[-1])]
        keep += [x for x, r in tests.items() if r[1] in "BC" and before(r[2])] + dd
        return fail, keep, [], []
    ps = [x for x, r in rows.items() if upto(r[-1])]
    ps += [x for x, r in tests.items() if r[1] in "BC" and upto(r[2])] + dd
    gone = [x for x, r in tests.items() if r[1] == "A" and upto(r[2])]
    return [], ps, gone, []


def names(mode, n):
    fail, keep, gone, _ = sets(mode, n)
    allnames = sorted(set(fail + keep + gone))
    print("(^|::)(" + "|".join(allnames) + ")$")
    return 0


def judge(mode, n, log):
    fail, keep, gone, _ = sets(mode, n)
    text = open(log).read()
    seen = {}
    for m in re.finditer(r"^\s*(PASS|FAIL|SIGABRT|SIGSEGV|TIMEOUT|LEAK)\s+\[[^\]]*\]\s+(?:\(\s*\d+/\s*\d+\)\s+)?(.*\S)\s*$", text, re.M):
        seen.setdefault(m.group(2).split()[-1].split("::")[-1], []).append(m.group(1))
    good = True

    def say(c, msg):
        nonlocal good
        print(("PASS " if c else "FAIL ") + msg)
        good = good and c

    say(bool(seen), f"nextest ran tests ({len(seen)} names; a compile failure or an empty filter leaves none)")
    for x in sorted(set(fail)):
        r = seen.get(x, [])
        say(len(r) >= 1 and all(v != "PASS" for v in r), f"{mode} {n}: {x} fails ({r or 'not run'})")
    for x in sorted(set(keep)):
        r = seen.get(x, [])
        say(len(r) >= 1 and all(v == "PASS" for v in r), f"{mode} {n}: {x} passes ({r or 'not run'})")
    for x in sorted(set(gone)):
        say(x not in seen, f"{mode} {n}: {x} is deleted")
    if mode == "green":
        for x in sorted({r for r in keep if r.startswith("ms_kit_")}):
            say(len(seen.get(x, [])) == 1, f"{x} matched once")
    return good


def main(argv):
    cmd = argv[1] if len(argv) > 1 else "check"
    if cmd == "check":
        a = argv[2:]
        plan, spec, tsv = (a + [D_PLAN, D_SPEC, D_TSV][len(a):])[:3]
        return 0 if report(check(plan, spec, tsv)) else 1
    if cmd == "selftest":
        return 0 if selftest() else 1
    if cmd == "names":
        return names(argv[2], argv[3])
    if cmd == "judge":
        return 0 if judge(argv[2], argv[3], argv[4]) else 1
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv))
