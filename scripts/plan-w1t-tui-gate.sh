#!/usr/bin/env bash
# plan-w1t-tui-gate.sh — machine checks for design/PLAN_w1t_tui.md (the W1T build: the `mr-sitting` TUI, practice
# mode, the wider closing check, the sealed plates file; spec design/SPEC_w1t_mr_sitting_tui.md).
#
# Usage (the design checkout holds this script, the spec, the plan, the map and FOLLOWUPS; the tree under test is
# BUILD, default the current directory; at plan time both are the design checkout):
#   bash scripts/plan-w1t-tui-gate.sh                   plan mode (the default; at plan time and at S0)
#   bash scripts/plan-w1t-tui-gate.sh --built           plan mode's checks plus the post-build checks
#   bash scripts/plan-w1t-tui-gate.sh --built --full    ... plus the repo's full gate, to files
# Env: BUILD (tree under test; default $PWD), BUILD_BASE (--built only, required: the commit the build branch was
#   cut from), SPEC, PLAN, TSV, FOLLOWUPS (defaults: the design/ files of the checkout holding this script), CHANGE_BASE
#   (c67260527, the commit CHANGE needles are read at; not named BASE because the spec gate reads a BASE of its own), CARGO_TARGET_DIR, GATE_LOG_DIR, TOOLKIT_DIR (a toolkit
#   checkout holding the manual change: --built runs its lint.sh against the built mr when set).
# Exit 0 = every check passed; 1 = a miss (each prints "MISS: <what>").
#
# Checks (plan mode):
#  1. scripts/spec-gate-w1t.sh passes ("0 miss(es)"); its counts (texts, rows, build items) are the ones used below;
#  2. every row of the coverage TSV (quote, section, owner): the quote occurs in the spec (whitespace-normalised); each
#     ms_w1t_ name in the owner cell is a row of the spec's §T16 or of the plan's table; each Sn is a step the plan
#     defines; each w1t-/w1-walk- id is a FOLLOWUPS line;
#  3. completeness: every spec line outside §T15.1's and §T16's tables (not blank, not a heading, not a fence, not a
#     rule) is a TSV quote; every §T15.1 text (all ST lines of the spec gate's count) and every §T16 row is in the
#     TSV; every spec row is in the plan's table once and every plan row once; the plan defines each plan row
#     (`ms_w1t_x_...`) in its "Plan rows" list; every row's step exists;
#  4. every §T18 item 1..21 has an ITEM line naming a FOLLOWUPS id; the OWNED, NOTOWNED and MINOR lists equal the
#     `w1t-*` ids of FOLLOWUPS; each OWNED id has a CLOSE line with an existing step; status `owed-to-build` (plan mode),
#     `owed-to-build` or `resolved` (--built), `resolved` (--built --full);
#  5. every FILTER line (package, count at the finished build, count now, nextest expression) is run with `cargo
#     nextest list` (now-count in plan mode, finished count in --built mode); the finished counts equal the rows of the
#     table per package and per file; a short or zero count is a miss;
#  6. every CHANGE line (file, line, needle): the needle is on that line of the file at CHANGE_BASE;
#  7. every existing test §T17 names (an `ms_` name that is not `ms_w1t_`) is a `fn` of the tree under test and is named
#     in the plan's section 5.
# Checks (--built, at the finished build):
#  8. every row of the plan's table is exactly one test of its package (nextest list) and occurs in
#     design/TRACE_mr_sitting.md; the FOLLOWUPS OWNED lines are resolved or owed;
#  9. the branch's diff against BUILD_BASE: no .snap, no `.github/`, no TUI crate in `Cargo.lock` (ratatui,
#     crossterm, tui, termion, cursive; the other crates section 1 names, aes-gcm, pbkdf2, hmac, getrandom and their
#     dependencies, are listed in the S10 and S16 commit messages and read by the whole-diff review, not machine-checked), crates/mr-codec/src/sitting holds exactly closing, handback, mod, payload, plan,
#     sealed, text; crates/mr-sitting/practice holds cases.txt and the seven case folders of five files; src/valve.rs exists;
# 10. scripts/trace-quote-check.py passes; with TOOLKIT_DIR the toolkit's lint.sh passes against the built mr.
# --full: cargo fmt --check, clippy -D warnings, `cargo nextest run --locked --workspace`, doc tests, rustdoc -D
#   warnings, vendor-freshness, code-docs-check, trace-quote-check and its test, trace-runs-check, to
#   GATE_LOG_DIR/*.log, then grepped.
#
# Does NOT check: that a RED test fails for the stated reason or that a named wrong implementation is caught (the
# build shows each RED run; the plan names the mutants); that a test's expected output equals the spec's; that the
# toolkit manual's words equal the spec's (the lint checks `mr` verbs and flag-table flags only, nothing of
# `mr-sitting`); that a coverage owner is the best one for its sentence (existence only; a section's default owner
# maps every line of it that names no row or text id); the order of steps beyond "a row's step exists"; that the
# frame driver can be built as plan section 6 says; the mutation gate; CI's other jobs (the PR runs them).
set -euo pipefail
MODE=plan; FULL=0
for a in "$@"; do
  case "$a" in
    --built) MODE=built ;;
    --full) FULL=1 ;;
    *) echo "usage: $0 [--built] [--full]" >&2; exit 2 ;;
  esac
done
export MODE FULL
D="$(cd "$(dirname "$0")/.." && pwd)"
export D
export BUILD="${BUILD:-$PWD}"
export SPEC="${SPEC:-$D/design/SPEC_w1t_mr_sitting_tui.md}"
export PLAN="${PLAN:-$D/design/PLAN_w1t_tui.md}"
export TSV="${TSV:-$D/design/PLAN_w1t_tui-coverage.tsv}"
export FOLLOWUPS="${FOLLOWUPS:-$D/design/FOLLOWUPS.md}"
export CHANGE_BASE="${CHANGE_BASE:-c67260527}"
export BUILD_BASE="${BUILD_BASE:-}"
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-/scratch/cache/target-w1t}"
export TOOLKIT_DIR="${TOOLKIT_DIR:-}"
GATE_LOG_DIR="${GATE_LOG_DIR:-$(dirname "$CARGO_TARGET_DIR")/plan-w1t-gate-$$}"
export GATE_LOG_DIR
mkdir -p "$GATE_LOG_DIR"
rc=0
if [ "$MODE" = built ] && [ -z "$BUILD_BASE" ]; then echo "MISS: --built needs BUILD_BASE (the commit the build branch was cut from)"; exit 1; fi

(cd "$D" && bash scripts/spec-gate-w1t.sh "$SPEC") > "$GATE_LOG_DIR/spec-gate.log" 2>&1 \
  || { echo "MISS: spec gate failed (see $GATE_LOG_DIR/spec-gate.log)"; tail -3 "$GATE_LOG_DIR/spec-gate.log"; rc=1; }
grep -q ' 0 miss(es)$' "$GATE_LOG_DIR/spec-gate.log" || { echo "MISS: spec gate did not end with 0 miss(es)"; rc=1; }
export SPEC_GATE_LINE="$(tail -1 "$GATE_LOG_DIR/spec-gate.log")"

python3 -I - <<'PY' || rc=1
import hashlib, json, os, re, subprocess, sys
env = os.environ
mode = env["MODE"]; base = env["CHANGE_BASE"]
spec = open(env["SPEC"], encoding="utf-8").read()
plan = open(env["PLAN"], encoding="utf-8").read()
fu = open(env["FOLLOWUPS"], encoding="utf-8").read()
tsv_lines = open(env["TSV"], encoding="utf-8").read().split("\n")
norm = lambda s: re.sub(r"\s+", " ", s).strip()
nspec = norm(spec)
SL = spec.split("\n")
misses = []
def miss(m): misses.append(m); print("MISS:", m)
build = env["BUILD"]
def sh(cmd, **kw):
    kw.setdefault("cwd", build)
    return subprocess.run(cmd, capture_output=True, text=True, **kw)

mm = re.search(r"spec-gate-w1t: (\d+) texts, (\d+) rows, (\d+) build items", env.get("SPEC_GATE_LINE", ""))
n_texts, n_rows_spec, n_items = (int(x) for x in mm.groups()) if mm else (0, 0, 0)
if not mm: miss("cannot read the spec gate's counts from its last line")

# spec structure
def ln(pat):
    for i, l in enumerate(SL):
        if re.match(pat, l): return i + 1
    miss(f"spec has no line {pat}"); return 0
l15, l152, l16, l17, l18 = ln(r"^### T15\.1"), ln(r"^### T15\.2"), ln(r"^## T16\."), ln(r"^## T17\."), ln(r"^## T18\.")
l19 = ln(r"^## T19\.")
spec_rows = re.findall(r"^\| (ms_w1t_[a-z0-9_]+) \|", "\n".join(SL[l16-1:l17-1]), re.M)
st_lines = [l for l in SL[l15-1:l152-1] if l.startswith("| ST-")]
st_ids = [re.match(r"^\| (ST-[A-Za-z0-9-]+) \|", l).group(1) for l in st_lines]
if len(spec_rows) != n_rows_spec: miss(f"spec has {len(spec_rows)} TRACE rows, the spec gate counted {n_rows_spec}")
if len(st_ids) != n_texts: miss(f"spec has {len(st_ids)} ST rows, the spec gate counted {n_texts}")

# plan structure
m = re.search(r"<!-- rows:begin -->(.*?)<!-- rows:end -->", plan, re.S)
plan_table = m.group(1) if m else ""
if not m: miss("plan has no rows table (<!-- rows:begin --> ... <!-- rows:end -->)")
# | `row` | kind | package file | step | red | wrong |
trs = re.findall(r"^\| `([a-z0-9_]+)` \| ([^|]+) \| ([^|]+) \| (S\d+) \| ([^|]+) \| ([^|]+) \|$", plan_table, re.M)
plan_rows = [t[0] for t in trs]
if len(plan_rows) != len(set(plan_rows)): miss("a plan row name is given twice")
steps = set(re.findall(r"\*\*(S\d+)\.\*\*", plan))
fu_ids = set(re.findall(r"^- `([a-z0-9-]+)` \(", fu, re.M))
x_rows = [r for r in plan_rows if r.startswith("ms_w1t_x_")]
for r, k, pf, st, red, wrong in trs:
    if st not in steps: miss(f"row {r}: step {st} is not a step of the plan")
    if not red.strip() or not wrong.strip(): miss(f"row {r}: empty RED or wrong-implementation cell")
    if r.startswith("ms_w1t_x_"):
        if "plan row" not in k: miss(f"row {r}: a plan row's kind must say 'plan row'")
        if not re.search(r"^- `%s`\." % re.escape(r), plan, re.M): miss(f"plan row {r} has no definition in the plan rows list")
    elif "architect row" in k: pass  # a row an architect ruling added (M-1), neither in the spec's §T16 nor a plan row
    elif r not in spec_rows: miss(f"plan row {r} is neither a spec row nor named ms_w1t_x_*")
for r in spec_rows:
    if r not in plan_rows: miss(f"spec row {r} is not in the plan's rows table")
all_rows = set(spec_rows) | set(plan_rows)

# 2. coverage TSV
if tsv_lines[0] != "quote\tsection\trow or owner": miss("TSV header is not 'quote<TAB>section<TAB>row or owner'")
tsv_text = "\n".join(tsv_lines)
quotes = set(); sec_col = set(); n_tsv = 0
for i, ln_ in enumerate(tsv_lines[1:], 2):
    if not ln_.strip(): continue
    n_tsv += 1
    parts = ln_.split("\t")
    if len(parts) != 3: miss(f"TSV line {i}: {len(parts)} cells, not 3"); continue
    q, sec, own = parts
    quotes.add(norm(q)); sec_col.add(sec)
    if norm(q) not in nspec: miss(f"TSV line {i}: quote not in the spec: {q[:70]!r}")
    for t in re.findall(r"\bms_w1t_[a-z0-9_]*[a-z0-9]", own):
        if t not in all_rows: miss(f"TSV line {i}: no row named {t}")
    for t in re.findall(r"\bS(\d+)\b", own):
        if f"S{t}" not in steps: miss(f"TSV line {i}: the plan has no step S{t}")
    for t in re.findall(r"\b(w1t-[a-z0-9-]*[a-z0-9]|w1-walk-[a-z0-9-]*[a-z0-9])", own):
        if t not in fu_ids: miss(f"TSV line {i}: FOLLOWUPS has no {t}")
    if not own.strip(): miss(f"TSV line {i}: empty owner")

# 3. completeness
n_checked = 0
for n, l in enumerate(SL, 1):
    s = l.strip()
    if not s or re.match(r"^#{1,3} ", l) or s.startswith("```") or s == "---": continue
    if (l15 <= n < l152 or l16 <= n < l17) and s.startswith("|"): continue
    n_checked += 1
    if norm(s) not in quotes: miss(f"spec line {n} is in no TSV row: {s[:70]!r}")
for i in st_ids:
    if "T15.1 " + i not in sec_col: miss(f"§T15.1 text {i} is in no TSV row")
for r in spec_rows:
    if r not in quotes: miss(f"§T16 row {r} is in no TSV row")

# 4. FOLLOWUPS
def fu_line(i):
    return re.search(r"^- `%s` \(([a-z-]+)[^)]*\).*$" % re.escape(i), fu, re.M)
owned_ok = ("owed-to-build",) if mode == "plan" else ("resolved",) if env.get("FULL") == "1" else ("owed-to-build", "resolved")
items = dict(re.findall(r"^ITEM (\d+) (\S+)$", plan, re.M))
t18 = "\n".join(SL[l18-1:l19-1])
n18 = [int(x) for x in re.findall(r"^(\d+)\. ", t18, re.M)]
if n18 != list(range(1, n_items + 1)) or sorted(map(int, items)) != n18:
    miss(f"ITEM lines {sorted(map(int, items))} do not match §T18's items {n18}")
owned = set(re.findall(r"^OWNED (\S+)$", plan, re.M)); notowned = set(re.findall(r"^NOTOWNED (\S+)$", plan, re.M))
minor = set(re.findall(r"^MINOR (\S+)$", plan, re.M))
closes = dict(re.findall(r"^CLOSE (\S+) (S\d+)$", plan, re.M))
for it, i in items.items():
    if not fu_line(i): miss(f"ITEM {it}: FOLLOWUPS has no {i}")
    elif i not in owned and i not in notowned: miss(f"ITEM {it}: {i} is neither OWNED nor NOTOWNED")
for i in owned:
    mm2 = fu_line(i)
    if not mm2: miss(f"OWNED {i}: not in FOLLOWUPS"); continue
    if mm2.group(1) not in owned_ok: miss(f"OWNED {i}: status {mm2.group(1)!r}, wanted {' or '.join(owned_ok)}")
    if i not in closes: miss(f"OWNED {i}: no CLOSE line")
    elif closes[i] not in steps: miss(f"CLOSE {i}: no step {closes[i]}")
for i in notowned | minor:
    if not fu_line(i): miss(f"{i}: not in FOLLOWUPS")
for i, s in re.findall(r"^DEFERRED-CLOSED (\S+) (S\d+)$", plan, re.M):
    if not fu_line(i): miss(f"DEFERRED-CLOSED {i}: not in FOLLOWUPS")
    if s not in steps: miss(f"DEFERRED-CLOSED {i}: no step {s}")
w1t_fu = {i for i in fu_ids if i.startswith("w1t-")}
if (owned | notowned | minor) != w1t_fu:
    miss(f"w1t- ids differ from FOLLOWUPS: plan-only {sorted((owned|notowned|minor) - w1t_fu)}, FOLLOWUPS-only {sorted(w1t_fu - owned - notowned - minor)}")

# 5. FILTER lines
filters = re.findall(r"^FILTER (\S+) (\d+) (\d+) (.+)$", plan, re.M)
if not filters: miss("the plan has no FILTER lines")
env2 = dict(os.environ)
ws = sh(["cargo", "metadata", "--no-deps", "--locked", "--format-version", "1"], env=env2)
have_pkgs = {p["name"] for p in json.loads(ws.stdout)["packages"]} if ws.returncode == 0 else set()
def nextest_list(pkg, expr):
    if pkg not in have_pkgs: return None, f"package {pkg} is not in the workspace"
    p = sh(["cargo", "nextest", "list", "--locked", "-p", pkg, "-E", expr, "--message-format", "oneline"], env=env2)
    if p.returncode != 0: return None, p.stderr[-300:]
    return [l for l in p.stdout.splitlines() if l.strip()], ""
def prefix_of(pf):
    f = pf.strip().split(" ", 1)[1].strip()
    m1 = re.match(r"src/w1t_tests/([a-z_]+)\.rs$", f)
    if m1: return f"w1t_tests::{m1.group(1)}::"
    if f == "tests/sitting.rs": return "sitting::"
    m2 = re.match(r"tests/([a-z0-9_]+)\.rs$", f)
    return f"{m2.group(1)}::" if m2 else None
cnt = {}
for r, k, pf, st, red, wrong in trs:
    key = (pf.strip().split(" ", 1)[0], prefix_of(pf))
    if key[1] is None: miss(f"row {r}: cannot read the module of {pf!r}")
    cnt[key] = cnt.get(key, 0) + 1
seen = set()
for pkg, built, now, expr in filters:
    mx = re.fullmatch(r"test\(/\^(.+)ms_w1t_/\)", expr)
    if not mx: miss(f"FILTER {expr}: not of the form test(/^<module>::ms_w1t_/)"); continue
    key = (pkg, mx.group(1)); seen.add(key)
    if int(built) != cnt.get(key, 0): miss(f"FILTER {pkg} [{expr}] says {built} at the finished build, the table has {cnt.get(key, 0)} rows")
    want = int(built if mode == "built" else now)
    got, err = nextest_list(pkg, expr)
    if got is None: miss(f"FILTER {expr}: nextest list failed: {err}"); continue
    print(f"filter {pkg} [{expr}] -> {len(got)} (want {want})")
    if len(got) != want: miss(f"FILTER {pkg} [{expr}]: {len(got)} tests, expected {want}")
for key in cnt:
    if key not in seen: miss(f"the table's group {key} has no FILTER line")

# 6. CHANGE lines
for f, n, needle in re.findall(r"^CHANGE (\S+) (\d+) (.+)$", plan, re.M):
    p = sh(["git", "show", f"{base}:{f}"], cwd=env["D"])
    if p.returncode != 0: miss(f"CHANGE {f}: not in {base}"); continue
    lines = p.stdout.split("\n")
    if int(n) > len(lines) or needle not in lines[int(n) - 1]:
        miss(f"CHANGE {f} L{n}: needle {needle!r} is not on that line at {base}")

# 7. existing tests named by §T17
t17 = "\n".join(SL[l17-1:l18-1])
names17 = sorted({n for n in re.findall(r"`(ms_[a-z0-9_]+)`", t17) if not n.startswith("ms_w1t_")})
withdrawn = {"ms_walk_start08_paths", "ms_start_closing_flags_first", "ms_start_closing_flags"}
s5 = plan[plan.index("## 5. Tests that change"):plan.index("## 6. Test seams")]
src = ""
g = sh(["git", "grep", "-h", "-E", r"fn ms_[a-z0-9_]+", "--", "crates"])
have_fn = set(re.findall(r"fn (ms_[a-z0-9_]+)", g.stdout))
for n in names17:
    if n in withdrawn and mode == "built":
        if n in have_fn: miss(f"{n} is withdrawn (§T17) but still a fn")
        continue
    if n not in have_fn: miss(f"§T17 names {n}, which is no `fn` under crates/ of the tree under test")
    if n not in s5: miss(f"§T17 names {n}, which plan section 5 does not name")

# ----- built-mode checks
if mode == "built":
    bb = env["BUILD_BASE"]
    listing = {}
    for pkg in ("mr-cli", "mr-codec", "mr-sitting"):
        got, err = nextest_list(pkg, "all()")
        if got is None: miss(f"nextest list {pkg}: {err}"); got = []
        listing[pkg] = got
    tp = os.path.join(build, "design/TRACE_mr_sitting.md")
    trace = open(tp, encoding="utf-8").read() if os.path.exists(tp) else ""
    for r, k, pf, st, red, wrong in trs:
        pkg_ = pf.strip().split(" ", 1)[0]
        if r not in trace: miss(f"row {r}: not in design/TRACE_mr_sitting.md")
        hits = [l for l in listing[pkg_] if re.search(r"(^|\s|::)" + re.escape(r) + r"$", l)]
        if len(hits) != 1: miss(f"row {r}: {len(hits)} tests in {pkg_}, expected exactly 1")
    d = sh(["git", "diff", "--name-only", f"{bb}...HEAD"]).stdout.split()
    # Files that came only from a merge of origin/master (changed on master since BUILD_BASE and equal to master's
    # at HEAD) are master's, not the build's: not counted.
    om = sh(["git", "diff", "--name-only", bb, "origin/master"]).stdout.split()
    d = [f for f in d if not (f in om and sh(["git", "diff", "--quiet", "origin/master", "HEAD", "--", f]).returncode == 0)]
    allowed = [r"^crates/mr-codec/", r"^crates/mr-cli/", r"^crates/mr-sitting/", r"^Cargo\.(toml|lock)$", r"^vendor/", r"^design/", r"^scripts/",
               r"^ci/toolkit-manual\.rev$", r"^ci/code-docs-exempt\.txt$", r"^ci/repro/", r"^README\.md$"]
    for f in d:
        if f.startswith(".github/"): miss(f"the diff touches {f}: no .github/ change is planned")
        elif not any(re.search(a, f) for a in allowed): miss(f"the diff touches {f}, which the plan does not allow (a test outside §T17's list is a STOP)")
        if f.endswith(".snap"): miss(f"the diff touches {f}: no golden is re-blessed")
    lk = sh(["git", "diff", f"{bb}...HEAD", "--", "Cargo.lock"]).stdout
    for l in lk.split("\n"):
        mm3 = re.match(r'^\+name = "([^"]+)"', l)
        if mm3 and mm3.group(1) in ("ratatui", "crossterm", "tui", "termion", "cursive"): miss(f"Cargo.lock adds the TUI crate {mm3.group(1)} (spec §T2 decides none)")
    sd = os.path.join(build, "crates/mr-codec/src/sitting")
    have = sorted(os.listdir(sd)) if os.path.isdir(sd) else []
    if have != ["closing.rs", "handback.rs", "mod.rs", "payload.rs", "plan.rs", "sealed.rs", "text.rs"]: miss(f"{sd} holds {have}")
    if not os.path.exists(os.path.join(build, "crates/mr-sitting/src/valve.rs")): miss("crates/mr-sitting/src/valve.rs is missing (W1b)")
    pd = os.path.join(build, "crates/mr-sitting/practice")
    cases = []
    cf = os.path.join(pd, "cases.txt")
    if not os.path.exists(cf): miss("crates/mr-sitting/practice/cases.txt is missing")
    else:
        cases = [l.split(" ", 1)[0] for l in open(cf, encoding="utf-8") if l.strip()]
        if len(cases) != 7: miss(f"cases.txt lists {len(cases)} cases, §T12.6 has 7")
    for c in cases:
        h = sorted(os.listdir(os.path.join(pd, c))) if os.path.isdir(os.path.join(pd, c)) else []
        if h != ["closing-in.txt", "closing-out.txt", "hand-back.txt", "plan.txt", "practice.txt"]: miss(f"practice case {c} holds {h}")
    m = re.search(r"\n```\n(case full-1 .*?)\n```\n", spec, re.S)
    ci = os.path.join(pd, "cases.in")
    if not m or not os.path.exists(ci) or open(ci, encoding="utf-8").read() != m.group(1) + "\n": miss("crates/mr-sitting/practice/cases.in differs from the spec's §T12.6 case block")
    p = sh(["python3", "scripts/trace-quote-check.py"])
    if p.returncode != 0: miss("scripts/trace-quote-check.py fails: " + p.stdout[-200:])
    td = env.get("TOOLKIT_DIR", "")
    if td:
        mr_bin = os.path.join(env["CARGO_TARGET_DIR"], "debug", "mr")
        b = sh(["cargo", "build", "--locked", "--bin", "mr"])
        if b.returncode != 0 or not os.access(mr_bin, os.X_OK): miss("cargo build --bin mr failed")
        else:
            import tempfile, shutil
            tmp = tempfile.mkdtemp(prefix="manual-mr-tests.")
            man = os.path.join(td, "docs", "manual")
            shutil.copytree(os.path.join(man, "tests"), tmp, dirs_exist_ok=True)
            lst = [l for l in open(os.path.join(man, "tests", "cli-subcommands.list")) if re.match(r"mr( |$)", l)]
            open(os.path.join(tmp, "cli-subcommands.list"), "w").write("".join(lst))
            lint = sh(["bash", os.path.join(man, "tests", "lint.sh"), f"SRC_DIR={man}/src", f"TESTS_DIR={tmp}",
                       "MNEMONIC_BIN=true", "MD_BIN=true", "MS_BIN=true", "MK_BIN=true", f"MR_BIN={mr_bin}"], cwd=man)
            out = lint.stdout + lint.stderr
            if lint.returncode != 0 or "MR_BIN unset" in out:
                fails = [l for l in out.split("\n") if "FAIL" in l]
                miss("manual lint fails or skipped the mr lines: " + " | ".join(fails or ["(no FAIL line; MR_BIN unset?)"]))
print(f"RESULT: {'PASS' if not misses else 'FAIL'} ({len(misses)} misses; {n_tsv} coverage rows; {n_checked} spec lines; {len(st_ids)} texts; {len(spec_rows)} spec rows; {len(x_rows)} plan rows; {len(items)} items; {len(filters)} filters; mode {mode})")
sys.exit(1 if misses else 0)
PY

if [ "$FULL" = 1 ]; then
  [ "$MODE" = built ] || { echo "MISS: --full needs --built"; exit 1; }
  L="$GATE_LOG_DIR"
  cd "$BUILD"
  run() { name="$1"; shift; if "$@" > "$L/$name.log" 2>&1; then echo "full $name: ok"; else echo "MISS: full $name failed (see $L/$name.log)"; rc=1; fi; }
  run fmt cargo fmt --check
  run clippy cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
  run nextest cargo nextest run --locked --workspace --all-targets --all-features --no-fail-fast
  run doctest cargo test --locked --workspace --doc --all-features
  RUSTDOCFLAGS="-D warnings" run rustdoc cargo doc --locked --workspace --no-deps --document-private-items --all-features
  run vendor bash ci/repro/vendor-freshness.sh
  run codedocs bash ci/code-docs-check.sh
  run tracequote python3 scripts/trace-quote-check.py
  run tracequote_test python3 scripts/test_trace_quote_check.py
  run traceruns python3 scripts/trace-runs-check.py
  grep -E 'Summary|tests run' "$L/nextest.log" | tail -2 || true
fi
[ "$rc" = 0 ] && echo "GATE PASS" || echo "GATE FAIL"
exit "$rc"
