#!/usr/bin/env python3
"""Helper of scripts/plan-w14s3-gate.sh (design/PLAN_w14s3.md). Stdlib only.

Steps are P0 P1 R G1..G8 M B, in that order. A SET is spec81 (the 23 rows of
spec 8.1), plan (the 4 plan rows), new (both), step:S (rows of step S),
upto:S (rows of steps up to and including S), after:S (rows of later steps).
Commands (each exits 0 when its check holds):
  rows                    23 spec 8.1 rows, 25 gate rows, 4 plan rows, each in
                          one table row of the plan with a step
  steps                   every step is defined in the plan
  coverage                every quote of PLAN_w14s3-coverage.tsv is in the spec
                          (or the errata, ERRATA| prefix); every target is a
                          row, an 8.2 test or an owner; every row, 8.2 test,
                          section 11 item and w14s3-spec-* FOLLOWUPS entry is covered
  filter SET              print the nextest filterset of SET (leaf names)
  count SET N             stdin: nextest list json; each name of SET is one test
  passes LOG SET          LOG: nextest run; every test of SET passed exactly once
  fails LOG SET           LOG: nextest run; every test of SET failed exactly once
  specrows LOG STEP       LOG: spec gate --built; each gate row of steps <= STEP is ok
  edits pre|post          the rows of PLAN_w14s3-edits.tsv (old/new text present)
  followups STEP          FOLLOWUPS state after STEP (items closed or owed)
  followups-apply         P1: set the owner line of each parked entry
  oldtexts                the retired texts are gone from src, specs and S_HINT_LIT
Not covered: that a test's assertions are right; that a RED row fails for the
reason it names; the build's code.
"""
import json
import os
import re
import sys
from pathlib import Path

ROOT = Path(os.environ.get("PLAN_W14S3_ROOT") or Path(__file__).resolve().parent.parent)
SPEC = ROOT / "design" / "SPEC_w14_stage3_root.md"
PLAN = ROOT / "design" / "PLAN_w14s3.md"
COVER = ROOT / "design" / "PLAN_w14s3-coverage.tsv"
EDITS = ROOT / "design" / "PLAN_w14s3-edits.tsv"
FUP = ROOT / "design" / "FOLLOWUPS.md"
ERRATA = ROOT / "design" / "SPEC_ERRATA_mr_v0_1.md"
STEPS = ["P0", "P1", "R", "G1", "G2", "G3", "G4", "G5", "G6", "G7", "G8", "M", "B"]
SRC_OLD = ["this root makes letters", "mask does not list", "a root is made with letter A", "RootMaskEmpty"]
MR1_OLD = ["this root makes letters", "mask does not list", "a root is made with letter A"]
API_OLD = ["a root is made with letter A", "RootMaskEmpty"]
NOT_8_2 = {"e329ab29", "w14s3_root_t4m_gone", "w14s2_plan"}
OWED = {"w14s3-spec-r3-i1", "w14s3-spec-r3-i2", "w14s3-spec-r3-i3", "w14s3-spec-r3-items-20-21-both-forms", "w14s3-r3-I5"}


def norm(t):
    return re.sub(r"\s+", " ", t).replace('\\"', '"')


def read(p):
    return Path(p).read_text(encoding="utf-8")


def section(text, n):
    m = re.search(r"^## %d\. .*?(?=^## |\Z)" % n, text, re.S | re.M)
    if not m:
        raise SystemExit("no section %d in the spec" % n)
    return m.group(0)


def rows81():
    sec = section(read(SPEC), 8)
    sec = sec[: sec.index("### 8.2")]
    return re.findall(r"^\| `(w14s3_[a-z0-9_]+)` \|", sec, re.M)


def gate_rows():
    return re.findall(r"^row: (w14s3_gate_[a-z0-9_]+)$", section(read(SPEC), 9), re.M)


def tests82():
    sec = section(read(SPEC), 8)
    sec = sec[sec.index("### 8.2"):]
    out = []
    for n in re.findall(r"`([A-Za-z_][A-Za-z0-9_]{3,})`", sec):
        if n not in NOT_8_2 and n not in out:
            out.append(n)
    return out


def table():
    """[(name, step)] for every plan table row: | `w14s3_...` | ... | STEP |"""
    out = []
    for l in read(PLAN).split("\n"):
        m = re.match(r"^\| `(w14s3_[a-z0-9_]+)` \|.*\| (\w+) \|$", l)
        if m:
            out.append((m.group(1), m.group(2)))
    return out


def plan_rows():
    return [n for n, _ in table() if n.startswith("w14s3_plan_")]


def step_of():
    return dict(table())


def idx(s):
    return STEPS.index(s)


def names(kind):
    r, p = rows81(), plan_rows()
    sm = step_of()
    if kind == "spec81":
        return r
    if kind == "plan":
        return p
    if kind == "new":
        return r + p
    k, s = kind.split(":")
    allrows = r + p
    if k == "step":
        return [n for n in allrows if sm.get(n) == s]
    if k == "upto":
        return [n for n in allrows if n in sm and idx(sm[n]) <= idx(s)]
    if k == "after":
        return [n for n in allrows if n in sm and idx(sm[n]) > idx(s)]
    raise SystemExit("unknown set " + kind)


def read_tsv(p):
    return [l.split("\t") for l in read(p).split("\n")[1:] if l.strip()]


def cmd_rows(_):
    r, g, p, t = rows81(), gate_rows(), plan_rows(), table()
    bad, sm = [], step_of()
    if (len(r), len(g), len(p)) != (23, 25, 4):
        bad.append("counts 8.1/gate/plan = %d/%d/%d, want 23/25/4" % (len(r), len(g), len(p)))
    tn = [n for n, _ in t]
    for n in r + g + p:
        if tn.count(n) != 1:
            bad.append("row %s is in %d plan table rows, want 1" % (n, tn.count(n)))
        if sm.get(n) not in STEPS:
            bad.append("row %s: step %s is not a step" % (n, sm.get(n)))
    for n in tn:
        if n not in r + g + p:
            bad.append("plan table row %s is no spec row or plan row" % n)
    print("rows: 8.1 %d, gate %d, plan %d" % (len(r), len(g), len(p)))
    print("\n".join(bad))
    return 1 if bad else 0


def cmd_steps(_):
    plan = read(PLAN)
    bad = ["plan defines no step " + s for s in STEPS if not re.search(r"^- \*\*%s[ .]" % s, plan, re.M)]
    print("\n".join(bad) or "steps: all %d defined" % len(STEPS))
    return 1 if bad else 0


def fu_ids():
    return re.findall(r"^### `(w14s3-spec-[a-z0-9-]+)`", read(FUP), re.M)


def units():
    """Paragraph / list-item units of spec sections 2-4: [(first line, text)]."""
    text = read(SPEC)
    a, b = text.index("\n## 2. "), text.index("\n## 5. ")
    out, cur = [], []
    for l in text[a:b].split("\n"):
        if l.startswith("#") or not l.strip() or re.match(r"^\s*(- |\d+\. )", l):
            if cur:
                out.append(cur)
            cur = [] if (l.startswith("#") or not l.strip()) else [l]
        else:
            cur.append(l)
    if cur:
        out.append(cur)
    return [(u[0].strip()[:70], norm(" ".join(u))) for u in out]


def cmd_coverage(_):
    spec, err = norm(read(SPEC)), norm(read(ERRATA))
    bad, hit = [], set()
    t82 = set(tests82())
    rowset = set(rows81()) | set(gate_rows()) | set(plan_rows())
    for n, r in enumerate(read_tsv(COVER), 2):
        if len(r) != 4:
            bad.append("line %d: want 4 columns" % n)
            continue
        kind, key, where, target = r
        if kind == "Q":
            src, q = (err, key[7:]) if key.startswith("ERRATA|") else (spec, key)
            if norm(q) not in src:
                bad.append("line %d: quote not in the %s: %s" % (n, "errata" if src is err else "spec", q[:70]))
            for t in [x.strip() for x in target.split(",")]:
                if t in rowset or t in t82:
                    hit.add(t)
                elif not t.startswith("not-plan:"):
                    bad.append("line %d: unknown target %s" % (n, t))
        elif kind == "T82":
            hit.add(key)
            if key not in t82:
                bad.append("line %d: %s is not a section 8.2 test" % (n, key))
            if target not in STEPS:
                bad.append("line %d: unknown step %s" % (n, target))
        elif kind == "I11":
            hit.add("I" + key)
            if target not in STEPS:
                bad.append("line %d: unknown step %s" % (n, target))
        elif kind == "FU":
            hit.add("FU:" + key)
            if not re.match(r"^(applied:(P1|G\d|B)|parked:.+)$", target):
                bad.append("line %d: FU target %s" % (n, target))
        else:
            bad.append("line %d: unknown kind %s" % (n, kind))
    quotes = [norm(r[1][7:] if r[1].startswith("ERRATA|") else r[1]) for r in read_tsv(COVER) if r[0] == "Q"]
    for first, u in units():
        if not any(q in u for q in quotes):
            bad.append("spec 2-4 unit with no quote: " + first)
    for n in sorted(rowset - hit):
        bad.append("row with no coverage line: " + n)
    for n in sorted(t82 - hit):
        bad.append("8.2 test with no step: " + n)
    for i in range(1, 26):
        if "I%d" % i not in hit:
            bad.append("section 11 item %d has no step" % i)
    for f in fu_ids():
        if "FU:" + f not in hit:
            bad.append("FOLLOWUPS %s has no disposition" % f)
    print("\n".join(bad) or "coverage: %d lines, quotes, targets and rows all resolve" % len(read_tsv(COVER)))
    return 1 if bad else 0


def cmd_filter(a):
    print("test(/(^|::)(%s)$/)" % "|".join(names(a[0])))
    return 0


def cmd_count(a):
    want = names(a[0])
    js = json.load(sys.stdin)
    seen = {}
    for suite in js.get("rust-suites", {}).values():
        for t, v in suite.get("testcases", {}).items():
            if v.get("filter-match", {}).get("status", "matches") == "matches":
                seen.setdefault(t.split("::")[-1], []).append(t)
    bad = ["%s matches %d tests" % (n, len(seen.get(n, []))) for n in want if len(seen.get(n, [])) != 1]
    extra = sorted(set(seen) - set(want))
    print("count %s: %d wanted (expected %s), %d match exactly once, extra %s" % (a[0], len(want), a[1], len(want) - len(bad), extra))
    print("\n".join(bad))
    return 1 if bad or extra or len(want) != int(a[1]) else 0


def parse_log(txt):
    seen = {}  # one status per distinct (binary, test): nextest prints each test again in its final summary
    for m in re.finditer(r"^\s+(PASS|FAIL|SIGABRT|SIGSEGV|TIMEOUT)\s+\[[^\]]*\]\s+(?:\(\s*\d+/\d+\)\s+)?(\S+)\s+(\S+)", txt, re.M):
        seen[(m.group(2), m.group(3))] = "PASS" if m.group(1) == "PASS" else "FAIL"
    res = {}
    for (_, full), st in seen.items():
        res.setdefault(full.split("::")[-1], []).append(st)
    return res


def cmd_passes(a, want="PASS"):
    res = parse_log(read(a[0]))
    ns = names(a[1])
    bad = [n for n in ns if res.get(n) != [want]]
    print("%s: %d of %d rows %s exactly once" % (a[1], len(ns) - len(bad), len(ns), want))
    print("\n".join("not %s once: %s (%s)" % (want, n, res.get(n)) for n in bad))
    return 1 if bad else 0


def cmd_fails(a):
    return cmd_passes(a, "FAIL")


def cmd_specrows(a):
    log = read(a[0])
    sm = step_of()
    want = [g for g in gate_rows() if idx(sm[g]) <= idx(a[1])]
    bad = [g for g in want if not re.search(r"^ok\s+%s\b" % g, log, re.M)]
    print("specrows %s: %d gate rows due, %d ok" % (a[1], len(want), len(want) - len(bad)))
    print("\n".join("not ok: " + g for g in bad))
    return 1 if bad else 0


def cmd_edits(a):
    bad, rows = [], read_tsv(EDITS)
    for eid, path, old, new in rows:
        t = norm(read(ROOT / path))
        o, n = norm(old) in t, norm(new) in t
        if a[0] == "pre" and not (o and not n):
            bad.append("%s: pre wants old present, new absent (old %s, new %s)" % (eid, o, n))
        if a[0] == "post" and not (n and not o):
            bad.append("%s: post wants new present, old absent (old %s, new %s)" % (eid, o, n))
    print("\n".join(bad) or "edits %s: %d rows ok" % (a[0], len(rows)))
    return 1 if bad else 0


def entry(text, fid):
    m = re.search(r"^### `%s`.*?(?=^### |\Z)" % re.escape(fid), text, re.S | re.M)
    return m.group(0) if m else None


def status_of(blk):
    m = re.search(r"^- \*\*Status:\*\* `([a-z-]+)`", blk, re.M)
    return m.group(1) if m else None


def cmd_followups(a):
    st = a[0]
    text, bad = read(FUP), []
    bi = entry(text, "w14s3-build-impact")
    if bi is None:
        bad.append("w14s3-build-impact missing")
    else:
        for n, s in ((r[1], r[3]) for r in read_tsv(COVER) if r[0] == "I11"):
            line = re.search(r"^  - \*\*\(%s\)\*\*.*$" % n, bi, re.M)
            if not line:
                bad.append("item (%s) missing" % n)
                continue
            due = idx(s) <= idx(st)
            closed = "`closed`" in line.group(0) and "owed-to-build" not in line.group(0)
            owed = "`owed-to-build`" in line.group(0) and "`closed`" not in line.group(0)
            if (due and not closed) or (not due and not owed):
                bad.append("item (%s) should be %s after %s: %s" % (n, "closed" if due else "owed-to-build", st, line.group(0)[-60:]))
        want = "closed" if idx("B") <= idx(st) else "owed-to-build"
        if status_of(bi) != want:
            bad.append("w14s3-build-impact status is %s, want %s" % (status_of(bi), want))
    for r in read_tsv(COVER):
        if r[0] != "FU":
            continue
        fid, tgt = r[1], r[3]
        blk = entry(text, fid)
        if blk is None:
            bad.append(fid + ": entry missing")
            continue
        s = status_of(blk)
        if tgt.startswith("applied:"):
            due = idx(tgt[8:]) <= idx(st)
            was = "owed-to-build" if fid in OWED else "deferred-minor"
            if (due and s != "closed") or (not due and s != was):
                bad.append("%s: status %s after %s, want %s" % (fid, s, st, "closed" if due else was))
        else:
            owner = tgt[7:]
            if idx(st) >= idx("P1") and ("**Owning phase:** " + owner) not in blk:
                bad.append("%s: owner is not '%s'" % (fid, owner))
            if s != "deferred-minor":
                bad.append("%s: parked entry has status %s" % (fid, s))
    print("\n".join(bad) or "followups after %s: ok" % st)
    return 1 if bad else 0


def cmd_followups_apply(_):
    text = read(FUP)
    n = 0
    for r in read_tsv(COVER):
        if r[0] == "FU" and r[3].startswith("parked:"):
            blk = entry(text, r[1])
            new = re.sub(r"^(- \*\*Owning phase:\*\* ).*$", lambda x: x.group(1) + r[3][7:], blk, count=1, flags=re.M)
            if new != blk:
                text = text.replace(blk, new)
                n += 1
    FUP.write_text(text, encoding="utf-8")
    print("followups-apply: %d owner lines rewritten" % n)
    return 0


def cmd_oldtexts(_):
    hits = []
    for d in ("crates/mr-cli/src", "crates/mr-codec/src"):
        for p in sorted((ROOT / d).rglob("*")):
            if p.is_file() and p.suffix in (".rs", ".in", ".txt"):
                t = read(p)
                hits += ["%s: %s" % (p.relative_to(ROOT), o) for o in SRC_OLD if o in t]
    for f, olds in (("design/SPEC_refugium_mr1.md", MR1_OLD), ("design/SPEC_mr_codec_api.md", API_OLD)):
        t = read(ROOT / f)
        hits += ["%s: %s (%d)" % (f, o, t.count(o)) for o in olds if o in t]
    if "S_HINT_LIT" in read(ROOT / "crates/mr-cli/tests/fj3_common/mod.rs"):
        hits.append("crates/mr-cli/tests/fj3_common/mod.rs: S_HINT_LIT")
    print("\n".join(hits) or "oldtexts: none left")
    return 1 if hits else 0


CMDS = {k[4:].replace("_", "-"): v for k, v in globals().items() if k.startswith("cmd_")}

if __name__ == "__main__":
    if len(sys.argv) < 2 or sys.argv[1] not in CMDS:
        sys.exit(__doc__)
    sys.exit(CMDS[sys.argv[1]](sys.argv[2:]))
