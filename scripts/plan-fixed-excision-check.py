#!/usr/bin/env python3
"""Checks for the FIXED-excision plan gate (design/PLAN_fixed_excision.md).

Subcommands (stdlib only; run as `python3 -I`):
  coverage            the coverage tsv against SPEC, FOLLOWUPS, TRACE, PLAN, the gate
  list KIND           row names of a kind (red, control, delete, fixture, refix)
  filter KIND         the nextest filter expression for a kind
  count KIND N        compiled count: stdin is `nextest list --message-format json`
  residue             the residue rules (crates only)
  fixed-grep          the deleted w14s2-fixed name is found nowhere outside design
  plan-count N        rows of design/w14s2-plan-existing-tests.json
  redgreen LOG FAILK PASSK  kinds joined by +, - for none; nextest log
  wire BASE           changed paths vs BASE touch no corpus, vector or CI file but the allowed
  minors pre|post     the ten deferred-minor edits: unapplied (pre) or applied (post)
"""
import json, re, subprocess, sys, pathlib

ROOT = pathlib.Path(subprocess.check_output(["git", "rev-parse", "--show-toplevel"], text=True).strip())
TSV = ROOT / "design/PLAN_fixed_excision-coverage.tsv"
PLAN = "design/PLAN_fixed_excision.md"
GATE = "scripts/plan-fixed-excision-gate.sh"
SRC = {"SPEC": "design/SPEC_refugium_mr1.md", "FOLLOWUPS": "design/FOLLOWUPS.md",
       "TRACE": "design/TRACE_mr_v0_1.md"}
WANT = {"delete": 15, "red": 49, "control": 8, "fixture": 15, "refix": 34}
# The deleted file's name, built so that no script of this plan holds it.
OLD = "w14s2_" + "fixed"

# Uppercase FIXED in tests: the counts the spec leaves (negative assertions, comments).
FIXED_TEST_ALLOW = {"jf5_items": 2, "jf6_items": 1, "m11_address": 1}
# The retired flag in test files: only inside these six functions, on a comment
# line, or on a top-level const/static declaration.
FLAG_FNS = {"w14s2_create_flag_accept_creator_cannot_spend",
            "w14s2_upgrade_flag_accept_creator_cannot_spend", "w14s2_wloud_flag",
            "w14s2_wloud_flag_two_refuges", "w14s2_wloud_flag_unneeded", "w14s2_help_lines"}
FLAG_RE = re.compile(r"accept[-_]creator[-_]cannot[-_]spend")
# Lowercase forms of the shapes feature, in the nine src files that carry them.
LOWER_FILES = ("crates/mr-codec/src/api/typed.rs", "crates/mr-codec/src/api/plan.rs",
               "crates/mr-codec/src/app/create/shapes.rs", "crates/mr-codec/src/app/create/chainrun.rs",
               "crates/mr-codec/src/app/create.rs", "crates/mr-codec/src/app/request.rs",
               "crates/mr-codec/src/kits.rs", "crates/mr-codec/src/kits/refuges.rs",
               "crates/mr-cli/src/create.rs")
LOWER_RE = re.compile(r"fixed_refuges|\.fixed\b|\bfixed:|\bfixed,$|let mut fixed\b|\"fixed\"|`fixed`"
                      r"|, fixed\"|is fixed: no routine|Fixed shapes come")
WIRE_ALLOWED = {
    "crates/mr-codec/src/fold_j_pages.in",
    "crates/mr-cli/tests/snapshots/cli_tests__m11_golden__member_oh_for_spend_slot1.snap",
    "crates/mr-cli/tests/snapshots/cli_tests__m11_golden__pinned_constants.snap",
    "crates/mr-codec/tests/vectors/m10a_refuse_no_creator.json",
    "crates/mr-codec/tests/vectors/m10a_refuse_role_duplicate.json",
    "crates/mr-cli/tests/advice_runs/mod.rs",
    ".github/workflows/ci.yml", ".github/workflows/trace.yml"}
WIRE_DIRS = re.compile(r"(^|/)(vectors|corpus|golden|snapshots|fj[123]_base|root_fixtures|advice_runs)/|\.in$")

# The ten deferred-minor edits. id -> [(file, kind, text, pre, post)]. kind "lit":
# whitespace runs in the text match any whitespace run (a re-wrap does not matter),
# the rest is literal; kind "re": the text is a regex (multiline).
MINORS = {
    "r1-M1": [("design/TRACE_mr_v0_1.md", "re", r"\n\n\| \*\*W14S2PLAN\*\*", 1, 0)],
    "r1-M2": [("design/SPEC_refugium_mr1.md", "lit", "over `crates/*/tests`", 1, 0),
              ("design/SPEC_refugium_mr1.md", "lit", "over `crates/mr-cli/tests crates/mr-codec/tests`", 0, 1)],
    "r1-M4": [("crates/mr-codec/src/api.rs", "lit", "including the creator-cannot-spend refusal", 0, 1),
              ("crates/mr-codec/src/api.rs", "lit", "including an unacknowledged creator-cannot-spend refusal", 1, 0),
              ("design/SPEC_refugium_mr1.md", "lit",
               "`crates/mr-codec/src/api.rs@5ed5b66f:L109` (a doc comment) reads \"including the creator-cannot-spend refusal\";", 0, 1)],
    "r1-M5": [("design/WORDING_REVIEW.md", "lit", "**Retired (E67, FIXED excision).**", 3, 11)],
    "r1-M6": [("design/FOLLOWUPS.md", "lit", "(ungraded; **may be a latent Important**", 1, 0),
              ("design/FOLLOWUPS.md", "lit", "(graded Minor by spec PR 142 review r1: every printed command", 0, 1),
              ("design/FOLLOWUPS.md", "lit", "none (ownerless residue), except the ETERNAL rollover concern", 1, 0)],
    "r1-N1": [("design/SPEC_refugium_mr1.md", "lit",
               "`create`, `upgrade` and `request` take no `--accept-creator-cannot-spend`", 1, 0),
              ("design/SPEC_refugium_mr1.md", "lit",
               "`create` and `upgrade` take no `--accept-creator-cannot-spend` and the typed request has no `accept_creator_cannot_spend` field", 0, 1)],
    "r2-M1": [("design/TRACE_mr_v0_1.md", "lit", "(the flag between X's last `--role` value and `--heir-card`)", 0, 1),
              ("design/TRACE_mr_v0_1.md", "lit",
               "(`rg1_run`'s argv: the flag right after the roles, the network and tip flags after it)", 0, 1)],
    "r2-M2": [("design/SPEC_ERRATA_mr_v0_1.md", "lit", "(items 1 to 9; item 10 is Build impact 14's)", 0, 1)],
    "r3-M1": [(f, "lit", t, a, b)
              for f in ("design/SPEC_w14_stage2_plan_analysis.md", "design/w14s2-plan-coverage.tsv")
              for t, a, b in (("NoHeldSeatOrRegrowPath maps to actual CreatorVerdict::Never only after successful admission.", 1, 0),
                              ("NoHeldSeatOrRegrowPath has no returned view to compare: W-LOUD refuses the run (mr spec §15).", 0, 1))],
    "r3-N1": [("design/SPEC_mr_codec_api.md", "lit",
               "and the W-LOUD refusal, which no consent overrides (mr spec §15).", 1, 0),
              ("design/SPEC_mr_codec_api.md", "lit",
               "final-success gate; the W-LOUD refusal, which no consent overrides (mr spec §15), is the codec's and stays out of the GUI's consent.", 0, 1)],
}


def rows():
    out = []
    for ln in TSV.read_text().splitlines():
        if ln and not ln.startswith("#") and not ln.startswith("source\t"):
            f = ln.split("\t")
            assert len(f) == 5, f"bad tsv line: {ln}"
            out.append(f)
    return out


def names(kind):
    ks = kind.split("+")
    return [f[4] for f in rows() if f[3] in ks]


def norm(t):
    return re.sub(r"\s+", " ", t)


def lit_re(text):
    return r"\s+".join(re.escape(w) for w in text.split())


def minor_count(text, kind, pat):
    rx = lit_re(pat) if kind == "lit" else pat
    return len(re.findall(rx, text, re.M))


def minors(phase):
    bad, n = [], 0
    for mid, ents in MINORS.items():
        for f, kind, pat, pre, post in ents:
            got = minor_count((ROOT / f).read_text(), kind, pat)
            want = pre if phase == "pre" else post
            n += 1
            if got != want:
                bad.append(f"minor {mid} {f}: {got} matches of {pat[:60]!r}, expected {want} ({phase})")
    print(f"minors {phase}: {n} checks over {len(MINORS)} minors")
    return bad


def coverage():
    bad = []
    txt = {k: norm((ROOT / v).read_text()) for k, v in SRC.items()}
    plan = (ROOT / PLAN).read_text()
    gate = (ROOT / GATE).read_text() if (ROOT / GATE).exists() else ""
    tests = "".join(p.read_text(errors="ignore") for p in (ROOT / "crates").rglob("*.rs") if "/tests/" in str(p))
    rs = rows()
    for src, q, sec, kind, row in rs:
        if norm(q) not in txt[src]:
            bad.append(f"quote not in {src}: {q[:70]}")
        for tok in re.split(r"\s*;\s*", row):
            if re.fullmatch(r"[a-z0-9_]+", tok):
                if f"`{tok}`" in txt["TRACE"] or re.search(rf"fn {tok}\b", tests) or f"`{tok}`" in plan:
                    continue
                bad.append(f"row {tok} is in no TRACE row, test or plan row")
            elif tok.startswith("check:"):
                if f'"{tok[6:]}"' not in gate and f" {tok[6:]} " not in gate:
                    bad.append(f"{tok} names no gate check")
            elif tok.startswith("minor:"):
                if tok[6:] not in MINORS:
                    bad.append(f"{tok} is not in the MINORS table")
            elif not tok.startswith(("spec-only:", "P4 ")):
                bad.append(f"unrecognised token: {tok}")
    kinds = {k: len(names(k)) for k in WANT}
    for k, n in WANT.items():
        if kinds[k] != n:
            bad.append(f"kind {k}: {kinds[k]} rows, expected {n}")
    if len(set(names("+".join(WANT)))) != sum(WANT.values()):
        bad.append("a row name is in two kinds or twice")
    for mid in MINORS:
        if not any(f[3] == "minor" and f"minor:{mid}" in f[4] for f in rs):
            bad.append(f"no minor row for {mid}")
    secs = " ".join(f[2] for f in rs)
    for n in range(1, 15):
        if not re.search(rf"Build impact {n}\b", secs):
            bad.append(f"no line for Build impact {n}")
    for n in range(1, 10):
        if not re.search(rf"The items {n}\b", secs):
            bad.append(f"no line for section 15 item {n}")
    # every row the plan prints in a RED table is a red row of the tsv
    for n in re.findall(r"^\| `([a-z0-9_]+)` \|", plan, re.M):
        if n not in names("red"):
            bad.append(f"plan RED-table row {n} is not a red row of the tsv")
    print(f"coverage: {len(rs)} lines, kinds {kinds}")
    return bad


def flt(kind):
    ns = names(kind)
    return "test(/(^|::)(" + "|".join(sorted(ns)) + ")$/)"


def count(kind, n):
    data = json.load(sys.stdin)
    got = set()
    for suite in data["rust-suites"].values():
        for t, v in suite["testcases"].items():
            if v.get("filter-match", {}).get("status", "matches") == "matches":
                got.add(t)
    last = {t.split("::")[-1] for t in got}
    exp = set(names(kind))
    print(f"count {kind}: matched {len(got)} (distinct names {len(last)}), expected {n}")
    missing = sorted(exp - last)
    if missing:
        print("not compiled:", " ".join(missing))
    return [] if len(got) == n and len(last) == n else ["count mismatch"]


def fn_ranges(lines):
    """Top-level fns: name -> (first, last) line index, from a column-0 `fn` line
    to the next column-0 `}`. Module-level lines belong to no fn."""
    out, cur, start = {}, None, 0
    for i, ln in enumerate(lines):
        if cur is None:
            m = re.match(r"(?:pub(?:\([a-z]+\))? )?(?:async )?fn (\w+)", ln)
            if m:
                cur, start = m.group(1), i
                if ln.rstrip().endswith("}") and "{" in ln:  # one-line fn
                    out[cur] = (start, i)
                    cur = None
        elif ln.startswith("}"):
            out[cur] = (start, i)
            cur = None
    return out


def flag_test_offenders(lines):
    """Line numbers (1-based) of the retired flag in a test file that no rule allows."""
    rng = [r for n, r in fn_ranges(lines).items() if n in FLAG_FNS]
    const_lines, in_const = set(), False
    for i, ln in enumerate(lines):
        if in_const or re.match(r"(?:pub(?:\([a-z]+\))? )?(?:const|static) ", ln):
            const_lines.add(i)
            in_const = not ln.rstrip().endswith(";")
    bad = []
    for i, ln in enumerate(lines):
        if FLAG_RE.search(ln) and not ln.lstrip().startswith("//") and i not in const_lines \
                and not any(a <= i <= b for a, b in rng):
            bad.append(i + 1)
    return bad


def residue():
    bad, tot = [], {"FIXED": 0, "flag": 0, "lower": 0}
    cr = ROOT / "crates"
    for p in sorted(cr.rglob("*")):
        if not p.is_file() or "/target/" in str(p) or p.suffix in (".png", ".bin", ".gz"):
            continue
        rel = str(p.relative_to(ROOT))
        text = p.read_text(errors="ignore")
        lines = text.splitlines()
        in_src = "/src/" in rel
        in_tests = "/tests/" in rel
        nf = [i for i, ln in enumerate(lines) if re.search(r"\bFIXED\b", ln)]
        if nf:
            allow = FIXED_TEST_ALLOW.get(p.stem, 0) if (in_tests and p.suffix == ".rs") else 0
            if len(nf) != allow:
                tot["FIXED"] += len(nf)
                bad.append(f"{rel}: {len(nf)} uppercase FIXED, allowed {allow} (first at line {nf[0]+1})")
        if p.suffix not in (".rs", ".in") or not (in_src or in_tests):
            continue
        if in_src:
            for i, ln in enumerate(lines):
                if FLAG_RE.search(ln):
                    tot["flag"] += 1
                    bad.append(f"{rel}:{i+1} retired flag in src")
        elif p.suffix == ".rs":
            for i in flag_test_offenders(lines):
                tot["flag"] += 1
                bad.append(f"{rel}:{i} retired flag in test code outside the allowed functions, comments and consts")
    for rel in LOWER_FILES:
        for i, ln in enumerate((ROOT / rel).read_text().splitlines()):
            if LOWER_RE.search(ln):
                tot["lower"] += 1
                bad.append(f"{rel}:{i+1} lowercase shapes-feature form")
    print(f"residue: {tot}")
    return bad


def fixed_grep():
    r = subprocess.run(["git", "grep", "-n", "-F", OLD, "--", ".", ":!design",
                        ":!scripts/plan-gift-excision-gate.sh"], cwd=ROOT, text=True, capture_output=True)
    hits = r.stdout.splitlines()
    print(f"fixed-grep: {len(hits)} lines outside design")
    return [f"deleted name still found: {h[:110]}" for h in hits]


def plan_count(n):
    d = json.loads((ROOT / "design/w14s2-plan-existing-tests.json").read_text())
    rows_ = d["tests"] if isinstance(d, dict) and "tests" in d else (d["rows"] if isinstance(d, dict) and "rows" in d else d)
    print(f"plan-count: {len(rows_)} rows, expected {n}")
    return [] if len(rows_) == n else ["plan json row count"]


def redgreen(log, failk, passk, skip=()):
    txt = pathlib.Path(log).read_text()
    st = {}
    for m in re.finditer(r"^\s+(PASS|FAIL|SIGABRT|SIGSEGV|TIMEOUT)\s+\[[^\]]*\]\s+(?:\(\s*\d+/\d+\)\s+)?(\S+)\s+(\S+)", txt, re.M):
        st[m.group(3).split("::")[-1]] = m.group(1)
    bad = []
    for kinds, want in ((failk, "FAIL"), (passk, "PASS")):
        if kinds == "-":
            continue
        for n in names(kinds):
            s_ = st.get(n)
            if n in skip:
                print(f"redgreen: skipped {n} (named in the skip list)")
            elif s_ is None:
                bad.append(f"{kinds} {n}: not run")
            elif (want == "PASS") != (s_ == "PASS"):
                bad.append(f"{kinds} {n}: {s_}, expected {want}")
    print(f"redgreen: {len(st)} tests seen; fail {failk} pass {passk}")
    return bad


def wire(base):
    ch = subprocess.check_output(["git", "diff", "--name-only", base, "HEAD"], text=True, cwd=ROOT).split()
    bad = [p for p in ch if WIRE_DIRS.search(p) and p not in WIRE_ALLOWED]
    bad += [p for p in ch if p.startswith(".github/") and p not in WIRE_ALLOWED]
    bad += [p for p in ch if p.startswith("vendor/") or p == "Cargo.lock"]
    print(f"wire: {len(ch)} changed paths vs {base[:8]}")
    return [f"wire or CI path changed: {p}" for p in sorted(set(bad))]


def main(a):
    c = a[0]
    if c == "coverage": bad = coverage()
    elif c == "list": print("\n".join(names(a[1]))); return 0
    elif c == "filter": print(flt(a[1])); return 0
    elif c == "count": bad = count(a[1], int(a[2]))
    elif c == "residue": bad = residue()
    elif c == "fixed-grep": bad = fixed_grep()
    elif c == "plan-count": bad = plan_count(int(a[1]))
    elif c == "redgreen": bad = redgreen(a[1], a[2], a[3], tuple(a[4].split(",")) if len(a) > 4 else ())
    elif c == "wire": bad = wire(a[1])
    elif c == "minors": bad = minors(a[1])
    else: print(__doc__); return 2
    for b in bad[:40]:
        print("FAIL:", b)
    if len(bad) > 40:
        print(f"... {len(bad)-40} more")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
