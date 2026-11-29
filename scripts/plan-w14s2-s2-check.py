#!/usr/bin/env python3
"""Checks for design/PLAN_w14s2_s2.md (W14S2 S2, spec section 16). Stdlib only.

usage: plan-w14s2-s2-check.py COMMAND [ARGS]
  rows                   spec rows: 36 = 17 red + 19 green, fixtures count printed
  edits pre|post         the spec delta (design/PLAN_w14s2_s2-edits.tsv) against
                         the spec and FOLLOWUPS: pre = every old text once and no
                         new text; post = every new text once (replace/delete: no
                         old text)
  coverage               design/PLAN_w14s2_s2-coverage.tsv: each quote occurs in
                         its source file (whitespace-normalised) and each target
                         is a spec row, a plan row of the plan file, `spec-unrowed`
                         or `not-plan: ...`; every spec row and plan row is the
                         target of some line
  filter SET             a nextest -E filter for SET: red, green, spec, typed,
                         plan, all, redall (spec red + typed + plan RED),
                         greenall (spec green + plan GREEN)
  count SET N            reads `cargo nextest list --message-format json` on
                         stdin; fails unless exactly N matching tests (a test
                         name counts once per binary) and every wanted name is
                         present
  redgreen LOG FAILSET PASSSET
                         reads a nextest run log: every test of FAILSET failed,
                         every test of PASSSET passed, each present exactly once
                         (`-` skips a side)
  rows-in-tests          every expected line of a spec row, and every long word
                         of a fixture, occurs verbatim in the test sources
  re-expected BASE       the test tree is committed; no test file that existed at
                         BASE is deleted or renamed;
                         an existing one changes (the two all.rs excepted) only in
                         commits whose subject starts `re-expect: `; a changed
                         snapshot or JSON baseline (same key tree) only gains lines
                         (a list of strings: elements) matching section 16's
                         five patterns; any other changed
                         non-.rs file fails; each changed file is listed and the
                         summary counts machine-checked and .rs reviewed by hand
  allowlist BASE         trace-runs-rows.txt gains exactly the 14 printed rows (the
                         13 of Build impact 4 and the plan's
                         w14s2s2_plan_ending_b_no_boundary) and may gain `not
                         printed` lines of this build's rows only;
                         trace-runs-allowlist.txt gains exactly the 14 lines, and
                         trace-quote-allowlist.txt does not change
  followups open|closed  the nine items of `w14s2-s2-build-impact`: all still
                         owed-to-build (open), or none (closed)
What it does not cover: that a re-expected .rs assertion change only adds
section 16's lines (listed, reviewed by hand); that a test's assertions are the right ones, that a
failing row fails for the reason it names, the build's code.
"""
import difflib, json, re, subprocess, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SPEC = ROOT / "design/SPEC_refugium_mr1.md"
FUP = ROOT / "design/FOLLOWUPS.md"
PLAN = ROOT / "design/PLAN_w14s2_s2.md"
EDITS = ROOT / "design/PLAN_w14s2_s2-edits.tsv"
COVER = ROOT / "design/PLAN_w14s2_s2-coverage.tsv"
SOURCES = {
    "SPEC": SPEC,
    "API": ROOT / "design/SPEC_mr_codec_api.md",
    "ERRATA": ROOT / "design/SPEC_ERRATA_mr_v0_1.md",
    "FOLLOWUPS": FUP,
}
TYPED = "w14s2s2_current_answer_boundary"
PLAN_ROW = re.compile(r"^\| `(w14s2s2_plan_[a-z0-9_]+)` \| (RED|GREEN) \|", re.M)
PRINTED = [
    "w14s2s2_boundary_create_line", "w14s2s2_boundary_upgrade_line",
    "w14s2s2_boundary_tie_smallest_i", "w14s2s2_boundary_reached_inverted",
    "w14s2s2_boundary_reached_short", "w14s2s2_boundary_reached_capped",
    "w14s2s2_boundary_create_line_skips_passed_epochs",
    "w14s2s2_current_no_seats_warns", "w14s2s2_current_creator_after_no_seats_warns",
    "w14s2s2_current_skips_passed_epochs", "w14s2s2_boundary_advice_address_runs",
    "w14s2s2_current_advice_address_runs", "w14s2s2_boundary_skip_advice_address_runs",
]
# The plan's own printed-command row (partial-command advice), listed `printed`.
PLAN_PRINTED = ["w14s2s2_plan_ending_b_no_boundary"]


def norm(t):
    return re.sub(r"\s+", " ", t)


def section(text):
    m = re.search(r"^## 16\. .*?(?=^## |\Z)", text, re.S | re.M)
    if not m:
        raise SystemExit("no section 16 in the spec")
    return m.group(0)


def spec_rows(text=None):
    """[(name, today, [(key, value)])], {fixture: value}."""
    sec = section(text if text is not None else SPEC.read_text(encoding="utf-8"))
    rows, fx = [], {}
    for b in re.findall(r"^```text\n(.*?)^```", sec, re.S | re.M):
        lines = b.splitlines()
        if lines and lines[0].startswith("fixture: "):
            for l in lines:
                k, v = l[len("fixture: "):].split(" = ", 1)
                fx[k] = v
        elif lines and lines[0].startswith("row: "):
            name = today = None
            checks = []
            for l in lines:
                k, v = l.split(": ", 1)
                if k == "row":
                    name = v
                elif k == "today":
                    today = v
                elif k not in ("cmd", "exit"):
                    checks.append((k, v))
            rows.append((name, today, checks))
    return rows, fx


def plan_rows_kind():
    return PLAN_ROW.findall(PLAN.read_text(encoding="utf-8")) if PLAN.exists() else []


def plan_rows():
    return [n for n, _ in plan_rows_kind()]


def names(kind):
    rows, _ = spec_rows()
    red = [n for n, t, _ in rows if t == "red"]
    green = [n for n, t, _ in rows if t == "green"]
    return {
        "red": red, "green": green, "spec": red + green, "typed": [TYPED],
        "plan": plan_rows(), "all": red + green + [TYPED] + plan_rows(),
        "redall": red + [TYPED] + [n for n, k in plan_rows_kind() if k == "RED"],
        "greenall": green + [n for n, k in plan_rows_kind() if k == "GREEN"],
    }[kind]


def read_tsv(p):
    out = []
    for l in p.read_text(encoding="utf-8").split("\n")[1:]:
        if l.strip():
            out.append(l.split("\t"))
    return out


def cmd_rows(_):
    rows, fx = spec_rows()
    red = sum(t == "red" for _, t, _ in rows)
    green = sum(t == "green" for _, t, _ in rows)
    print("rows %d red %d green %d fixtures %d" % (len(rows), red, green, len(fx)))
    return 0 if (len(rows), red, green) == (36, 17, 19) else 1


def edit_state(spec_text, fup_text, which):
    bad = []
    texts = {"SPEC": norm(spec_text), "FOLLOWUPS": norm(fup_text)}
    for i, f, kind, old, new in (r + [""] * (5 - len(r)) for r in read_tsv(EDITS)):
        t = texts[f]
        o, n = norm(old), norm(new)
        co, cn = t.count(o), (t.count(n) if n else 0)
        if which == "pre":
            ok = co == 1 and cn == 0
        else:
            ok = (cn == 1) if kind in ("replace", "add") else True
            if kind in ("replace", "delete"):
                ok = ok and co == 0
        if not ok:
            bad.append("%s (%s): old x%d new x%d in %s" % (i, which, co, cn, f))
    return bad


def apply_edits(spec_text, fup_text):
    """The edits applied to whitespace-normalised texts, for edit_state only:
    the result has no line breaks, so never write it back to a file."""
    texts = {"SPEC": norm(spec_text), "FOLLOWUPS": norm(fup_text)}
    for i, f, kind, old, new in (r + [""] * (5 - len(r)) for r in read_tsv(EDITS)):
        texts[f] = texts[f].replace(norm(old), norm(new), 1)
    return texts["SPEC"], texts["FOLLOWUPS"]


def cmd_edits(a):
    bad = edit_state(SPEC.read_text(encoding="utf-8"), FUP.read_text(encoding="utf-8"), a[0])
    print("\n".join(bad) or "edits %s: %d edits as expected" % (a[0], len(read_tsv(EDITS))))
    return 1 if bad else 0


def coverage_problems(spec_text=None, plan_text=None):
    spec_text = spec_text if spec_text is not None else SPEC.read_text(encoding="utf-8")
    rows, _ = spec_rows(spec_text)
    srows = {n for n, _, _ in rows} | {TYPED}
    prows = {n for n, _ in PLAN_ROW.findall(plan_text if plan_text is not None else PLAN.read_text(encoding="utf-8"))}
    texts = {k: norm(p.read_text(encoding="utf-8")) for k, p in SOURCES.items()}
    texts["SPEC"] = norm(spec_text)
    bad, hit = [], set()
    for n, r in enumerate(read_tsv(COVER), 2):
        if len(r) != 4:
            bad.append("line %d: want 4 columns" % n)
            continue
        src, quote, where, target = r
        if src not in texts or norm(quote) not in texts[src]:
            bad.append("line %d: quote not in %s: %s" % (n, src, quote[:60]))
        for t in [x.strip() for x in target.split(",")]:
            if t in srows or t in prows:
                hit.add(t)
            elif t != "spec-unrowed" and not t.startswith("not-plan:") and not t.startswith("edit:"):
                bad.append("line %d: unknown target %s" % (n, t))
    for t in sorted((srows | prows) - hit):
        bad.append("row with no coverage line: " + t)
    return bad


def cmd_coverage(_):
    bad = coverage_problems()
    print("\n".join(bad) or "coverage: %d lines, all quotes and targets resolve" % len(read_tsv(COVER)))
    return 1 if bad else 0


def regex_for(ns):
    return "test(/(^|::)(%s)$/)" % "|".join(ns)


def cmd_filter(a):
    print(regex_for(names(a[0])))
    return 0


def listed(js):
    out = []
    for binary, suite in js.get("rust-suites", {}).items():
        for t, v in suite.get("testcases", {}).items():
            if v.get("filter-match", {}).get("status", "matches") == "matches":
                out.append((binary, t))
    return out


def cmd_count(a):
    want = names(a[0])
    got = listed(json.load(sys.stdin))
    leaf = [t.split("::")[-1] for _, t in got]
    miss = [n for n in want if n not in leaf]
    extra = [t for t in leaf if t not in want]
    dup = sorted({t for t in leaf if leaf.count(t) > 1})
    print("count %s: %d listed, %d wanted, missing %s, extra %s, duplicated %s" % (a[0], len(got), len(want), miss, extra, dup))
    return 0 if len(got) == int(a[1]) == len(want) and not (miss or extra or dup) else 1


def parse_log(txt):
    """leaf test name -> one status per distinct (binary, test); nextest prints a
    test in its status lines and again in the final summary, counted once."""
    seen = {}
    for m in re.finditer(r"^\s+(PASS|FAIL|SIGABRT|SIGSEGV|TIMEOUT)\s+\[[^\]]*\]\s+(?:\(\s*\d+/\d+\)\s+)?(\S+)\s+(\S+)", txt, re.M):
        seen[(m.group(2), m.group(3))] = "PASS" if m.group(1) == "PASS" else "FAIL"
    res = {}
    for (_, full), st in seen.items():
        res.setdefault(full.split("::")[-1], []).append(st)
    return res


def redgreen_problems(txt, failset, passset):
    res, bad = parse_log(txt), []
    for kind, want in ((failset, "FAIL"), (passset, "PASS")):
        if kind == "-":
            continue
        for n in names(kind):
            got = res.get(n)
            if not got:
                bad.append("%s: not run" % n)
            elif len(got) != 1 or got[0] != want:
                bad.append("%s: %s, want one %s" % (n, got, want))
    return bad


def cmd_redgreen(a):
    bad = redgreen_problems(Path(a[0]).read_text(encoding="utf-8", errors="replace"), a[1], a[2])
    print("\n".join(bad) or "redgreen: as expected (fail %s, pass %s)" % (a[1], a[2]))
    return 1 if bad else 0


def cmd_rows_in_tests(_):
    rows, fx = spec_rows()
    src = "".join(p.read_text(encoding="utf-8", errors="replace")
                  for d in ("crates/mr-cli/tests", "crates/mr-codec/tests") for p in (ROOT / d).rglob("*.rs"))
    bad = []
    for n, _, checks in rows:
        for k, v in checks:
            if k.endswith("-has") and v not in src:
                bad.append("%s: %s not in tests: %s" % (n, k, v[:70]))
    for k, v in fx.items():
        for w in v.split(" "):
            if len(w) >= 20 and w not in src:
                bad.append("fixture %s: word not in tests: %s" % (k, w[:50]))
    print("\n".join(bad) or "rows-in-tests: every expected line and long fixture word is in the test sources")
    return 1 if bad else 0


def git(*a):
    return subprocess.run(["git", "-C", str(ROOT), *a], capture_output=True, text=True, check=True).stdout


ALL_RS = {"crates/mr-cli/tests/all.rs", "crates/mr-codec/tests/all.rs"}
SNAP_DIR = "crates/mr-cli/tests/snapshots/"
REEXPECT_PREFIX = "re-expect: "
# The five line shapes section 16 adds (item 2's warning and note, item 3's
# warnings, item 4's line, item 5's warning), the spec's texts with their
# variables generalized.
ADDED_PATTERNS = [re.compile(x) for x in (
    r'^warning: refuge \d+( "[^"]*")?: spending path \d+ opens before spending path \d+ for a coin deposited at height [\d,]+ or later: give path \d+ an older\(\) of at least [\d,]+ blocks to keep the order for every coin$',
    r'^note: refuge \d+( "[^"]*")?: a spending path has a time lock, so mr checks the unlock order for every coin only between height after\(\) and block older\(\) locks$',
    r'^warning: refuge \d+( "[^"]*")?, spending path \d+: its after\(\) opens [\d,]+ (blocks|seconds) after the tip, under (65,535|39,321,000), so it can open before an older\(\) wait at mr\'s cap$',
    r"^\s*epoch move: from block [\d,]+ \(.*\), a coin deposited in epoch [\d,]+ opens spending path \d+ no earlier than spending path \d+'s after\(\) date(, so .*)?$",
    r"^warning: if path \S+ is an heir's: at slot \d+, epoch [\d,]+ passed its boundary at block [\d,]+: .*$",
)]


def line_problems(old, new):
    """None, or a problem text: `new` must be `old` with lines inserted, each
    inserted line matching one of the five ADDED_PATTERNS."""
    return lines_problems(old.split("\n"), new.split("\n"))


def lines_problems(a, b):
    """line_problems on two lists of lines (a JSON list of strings is one)."""
    for op, i1, i2, j1, j2 in difflib.SequenceMatcher(None, a, b, autojunk=False).get_opcodes():
        if op not in ("equal", "insert"):
            return "removed or changed line: %s" % " | ".join(a[i1:i2])[:80]
        if op == "insert":
            for l in b[j1:j2]:
                if not any(r.match(l) for r in ADDED_PATTERNS):
                    return "added line matches none of the five patterns: %s" % l[:80]
    return None


def json_problems(old, new, where="$"):
    """Problems of a JSON baseline: same key tree, and every changed string value
    differs only by inserted lines that match the five patterns; a list of
    strings (a kit's `notes`, one line per element) that changes length only
    by inserted elements that match them."""
    if isinstance(old, dict) and isinstance(new, dict):
        if sorted(old) != sorted(new):
            return ["%s: key tree changed: %s" % (where, sorted(set(old) ^ set(new))[:3])]
        return [p for k in old for p in json_problems(old[k], new[k], "%s.%s" % (where, k))]
    if isinstance(old, list) and isinstance(new, list):
        if len(old) != len(new):
            if all(isinstance(x, str) for x in old + new):
                p = lines_problems(old, new)
                return ["%s: %s" % (where, p)] if p else []
            return ["%s: list length changed" % where]
        return [p for i, (o, n) in enumerate(zip(old, new)) for p in json_problems(o, n, "%s[%d]" % (where, i))]
    if isinstance(old, str) and isinstance(new, str):
        if old == new:
            return []
        p = line_problems(old, new)
        return ["%s: %s" % (where, p)] if p else []
    return [] if old == new and type(old) is type(new) else ["%s: key tree changed (value kind or value)" % where]


def re_expected_problems(entries, subjects_of, diff_of, blob_of=None):
    """entries: (status, path) of the test tree against BASE; subjects_of(path):
    subjects of the commits BASE..HEAD touching it; diff_of(path): its
    `git diff -U0 BASE` lines; blob_of(which, path): the file's text at "BASE"
    or "HEAD" (JSON baselines). Returns (problems, re-expected paths)."""
    bad, changed = [], []
    for st, path in entries:
        if st.startswith("A"):
            continue
        if st[0] in "DR":
            bad.append("deleted or renamed: %s" % path)
            continue
        if path in ALL_RS:
            continue
        changed.append(path)
        for s in subjects_of(path):
            if not s.startswith(REEXPECT_PREFIX):
                bad.append("%s changed by a commit that is not a re-expect: commit: %s" % (path, s))
        if path.startswith(SNAP_DIR):
            for l in diff_of(path):
                if l.startswith(("---", "+++", "@@", "diff ", "index ")):
                    continue
                if l.startswith("-"):
                    bad.append("%s: removed line: %s" % (path, l[:80]))
                elif l.startswith("+") and not any(r.match(l[1:]) for r in ADDED_PATTERNS):
                    bad.append("%s: added line matches none of the five patterns: %s" % (path, l[1:80]))
        elif path.endswith(".json") and path.startswith("crates/") and "/tests/" in path:
            try:
                old, new = json.loads(blob_of("BASE", path)), json.loads(blob_of("HEAD", path))
            except Exception as e:
                bad.append("%s: cannot read the JSON baseline at BASE and HEAD: %s" % (path, e))
                continue
            bad.extend("%s: %s" % (path, p) for p in json_problems(old, new))
        elif not path.endswith(".rs"):
            bad.append("%s: not a re-expectable file (a snapshot, a JSON baseline or a .rs)" % path)
    return bad, changed


def re_expected_summary(changed):
    rs = sum(p.endswith(".rs") for p in changed)
    return "re-expected BASE: %d files (%d machine-checked, %d `.rs` reviewed by hand; the two all.rs excepted)" % (
        len(changed), len(changed) - rs, rs)


def cmd_re_expected(a):
    base = a[0]
    dirty = git("status", "--porcelain", "--untracked-files=no", "--", ":(glob)crates/*/tests/**")
    if dirty.strip():
        print("re-expected: uncommitted test changes (JSON baselines are read at HEAD, subjects from the log): commit first\n" + dirty.rstrip())
        return 1
    out = git("diff", "--name-status", "-M", base, "--", ":(glob)crates/*/tests/**")
    entries = [(l.split("\t", 1)[0], l.split("\t")[-1]) for l in out.splitlines() if l.strip()]
    bad, changed = re_expected_problems(
        entries,
        lambda p: git("log", "--format=%s", base + "..HEAD", "--", p).splitlines(),
        lambda p: git("diff", "--unified=0", base, "--", p).splitlines(),
        lambda which, p: git("show", "%s:%s" % (base if which == "BASE" else "HEAD", p)))
    for p in changed:
        print("re-expected: %s%s" % (p, " (.rs: reviewed, not machine-checked)" if p.endswith(".rs") else ""))
    print("\n".join(bad) or re_expected_summary(changed))
    return 1 if bad else 0


def added(base, path):
    out = git("diff", "--unified=0", base, "--", path)
    return [l[1:] for l in out.splitlines() if l.startswith("+") and not l.startswith("+++")]


def allowlist_problems(rows, al, quote_changed):
    """rows, al: the parsed JSON lines the build adds to trace-runs-rows.txt and
    trace-runs-allowlist.txt. The printed additions must be exactly PRINTED plus
    PLAN_PRINTED; any other addition must be class `not printed` and a row of this
    plan; the allowlist additions must equal the printed set."""
    bad, want = [], sorted(PRINTED + PLAN_PRINTED)
    printed = sorted(r[0] for r in rows if r[1] == "printed")
    if printed != want:
        bad.append("trace-runs-rows.txt printed additions are not the %d printed rows: %s" % (len(want), printed))
    known = names("all")
    for r in rows:
        if r[1] not in ("printed", "not printed"):
            bad.append("trace-runs-rows.txt: class %r is neither printed nor not printed: %s" % (r[1], r[0]))
        elif r[1] == "not printed" and r[0] not in known:
            bad.append("trace-runs-rows.txt: a not printed addition that is no row of this build: %s" % r[0])
    if sorted(r[0] for r in al) != want or any(r[1] != "runs nothing printed" for r in al):
        bad.append("trace-runs-allowlist.txt additions are not the %d lines of the printed set: %s" % (len(want), sorted(r[0] for r in al)))
    if quote_changed:
        bad.append("trace-quote-allowlist.txt changed")
    return bad


def cmd_allowlist(a):
    rows = [json.loads(l) for l in added(a[0], "scripts/trace-runs-rows.txt") if l.strip() and not l.startswith("#")]
    al = [json.loads(l) for l in added(a[0], "scripts/trace-runs-allowlist.txt") if l.strip() and not l.startswith("#")]
    bad = allowlist_problems(rows, al, bool(git("diff", "--stat", a[0], "--", "scripts/trace-quote-allowlist.txt").strip()))
    n = len(PRINTED + PLAN_PRINTED)
    print("\n".join(bad) or "allowlist: %d printed rows, %d allowlist lines, quote allowlist unchanged" % (n, n))
    return 1 if bad else 0


def cmd_followups(a):
    t = FUP.read_text(encoding="utf-8")
    m = re.search(r"^### `w14s2-s2-build-impact`.*?(?=^### |\Z)", t, re.S | re.M)
    items = re.findall(r"^  - \*\*\((\d)\)\*\*.*$", m.group(0), re.M)
    owed = [i for i in re.findall(r"^  - \*\*\((\d)\)\*\*.*owed-to-build\W*$", m.group(0), re.M)]
    ok = len(items) == 9 and (len(owed) == 9 if a[0] == "open" else len(owed) == 0)
    print("followups %s: %d items, %d still owed-to-build" % (a[0], len(items), len(owed)))
    return 0 if ok else 1


CMDS = {
    "rows": cmd_rows, "edits": cmd_edits, "coverage": cmd_coverage, "filter": cmd_filter,
    "count": cmd_count, "redgreen": cmd_redgreen, "rows-in-tests": cmd_rows_in_tests,
    "re-expected": cmd_re_expected, "allowlist": cmd_allowlist, "followups": cmd_followups,
}

if __name__ == "__main__":
    if len(sys.argv) < 2 or sys.argv[1] not in CMDS:
        sys.exit(__doc__)
    sys.exit(CMDS[sys.argv[1]](sys.argv[2:]))
