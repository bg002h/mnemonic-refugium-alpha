#!/usr/bin/env bash
# plan-w1-phase0-gate.sh — machine checks for design/PLAN_w1_phase0.md (W1 phase 0:
# `mr create --root-record`, `mr child`'s seed passphrase, the texts a run cannot tell).
#
# Usage (the design checkout holds this script, the spec, the plan and FOLLOWUPS; the tree under
# test is BUILD, default the current directory; at plan time both are the design checkout):
#   bash scripts/plan-w1-phase0-gate.sh            plan mode (the default; at plan time)
#   bash scripts/plan-w1-phase0-gate.sh --built    plan mode plus the post-build checks
#   bash scripts/plan-w1-phase0-gate.sh --built --full   ... plus the repo's full gate to a file
# Env: BUILD (the tree under test; default $PWD), SPEC, PLAN, TSV, FOLLOWUPS (defaults: the
#   design/ files of the checkout that holds this script),
#   BASE (4e927cc7, mr master the build branches from), CARGO_TARGET_DIR,
#   GATE_LOG_DIR (default: a fresh folder under $CARGO_TARGET_DIR/../plan-w1p0-gate),
#   TOOLKIT_DIR (a toolkit checkout holding the manual change: --built runs CI's
#   manual-mr lint against the built mr when it is set).
# Exit 0 = every check passed; 1 = a miss (each prints "MISS: <what>").
#
# Checks (plan mode):
#  1. scripts/spec-gate-mr-sitting.sh passes (the spec's own checks are not re-derived here);
#  2. every row of the coverage TSV (quote, section, owner): the quote occurs in the spec
#     (whitespace-normalised); each ms_… name in the owner cell is a row of the spec's §18.2
#     table or a plan row of the plan's rows table; each step Cn names a step the plan defines;
#     each w1-bi-… id is a FOLLOWUPS line;
#  3. inventory: every phase-0 row of the spec (ms_rr_, ms_child_, ms_stop7_) is a row of the plan's
#     rows table and occurs in the TSV; every plan row occurs in the TSV; the plan's file groups
#     hold as many rows as the FILTER lines expect;
#  4. every FILTER line of the plan (package, count at the finished build, count now, nextest
#     expression) is run with `cargo nextest list`: now-count in plan mode, built-count in
#     --built mode; a short or zero count is a miss;
#  5. every CHANGE line (file, line, needle): the needle is on that line of the file at BASE;
#  6. FOLLOWUPS: every OWNED id is `owed-to-build` (plan mode), `owed-to-build` or `resolved <step>`
#     (--built), `resolved <step>` (--built --full), and "Owning phase: W1 phase 0"; every NOTOWNED
#     id exists; the MINOR ids are exactly the FOLLOWUPS lines whose owning phase is "W1 phase 0 build"
#     (review or build).
# Checks (--built, at the finished build):
#  7. every row of the plan's rows table is exactly one test of its package (nextest list);
#  8. the branch's diff against BASE touches no crates/mr-sitting, no runs.json, .snap or
#     fj3_base/kits.json, leaves fj3_kits.rs's G_RS_REHEARSAL_BASE line as at BASE, and only the paths the plan allows; crates/mr-codec/src/sitting holds exactly
#     mod.rs, text.rs, handback.rs;
#  9. root_procedures.in: every changed hunk is wrapped greedily at 76 columns (the line before a list
#     item's first line, `N. `, `- ` or `(a) ` at column 0, is not held to the next word);
# 10. scripts/trace-quote-check.py passes; with TOOLKIT_DIR, CI's manual-mr lint passes.
# --full: cargo fmt --check, clippy -D warnings, `cargo nextest run --locked --workspace`, doc tests,
#   rustdoc -D warnings, ci/repro/vendor-freshness.sh, all to GATE_LOG_DIR/*.log, then grepped.
#
# Does NOT check: that a RED test fails for the stated reason or that a mutant is caught (the
# build shows each RED run; the plan names the mutants); that a test's expected output equals the
# spec's (the reviewer reads tests against the spec rows); that the toolkit manual's words equal
# the spec's (the reviewer reads the manual diff; the lint checks flags only); the exact start of
# a wrapped hunk (only greedy wrap inside it); whether a plan step order is the best one.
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
export SPEC="${SPEC:-$D/design/SPEC_mr_sitting.md}"
export PLAN="${PLAN:-$D/design/PLAN_w1_phase0.md}"
export TSV="${TSV:-$D/design/PLAN_w1_phase0-coverage.tsv}"
export FOLLOWUPS="${FOLLOWUPS:-$D/design/FOLLOWUPS.md}"
export BASE="${BASE:-4e927cc7}"
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-/scratch/cache/target-w1p0}"
export TOOLKIT_DIR="${TOOLKIT_DIR:-}"
GATE_LOG_DIR="${GATE_LOG_DIR:-$(dirname "$CARGO_TARGET_DIR")/plan-w1p0-gate-$$}"
export GATE_LOG_DIR
mkdir -p "$GATE_LOG_DIR"
rc=0

(cd "$D" && bash scripts/spec-gate-mr-sitting.sh "$SPEC") > "$GATE_LOG_DIR/spec-gate.log" 2>&1 \
  || { echo "MISS: spec gate failed (see $GATE_LOG_DIR/spec-gate.log)"; tail -3 "$GATE_LOG_DIR/spec-gate.log"; rc=1; }

python3 -I - <<'PY' || rc=1
import os, re, subprocess, sys
env = os.environ
mode = env["MODE"]; base = env["BASE"]
spec = open(env["SPEC"], encoding="utf-8").read()
plan = open(env["PLAN"], encoding="utf-8").read()
fu = open(env["FOLLOWUPS"], encoding="utf-8").read()
tsv_lines = open(env["TSV"], encoding="utf-8").read().split("\n")
norm = lambda s: re.sub(r"\s+", " ", s)
nspec = norm(spec)
misses = []
def miss(m): misses.append(m); print("MISS:", m)
build = env["BUILD"]
def sh(cmd, **kw):
    kw.setdefault("cwd", build)
    return subprocess.run(cmd, capture_output=True, text=True, **kw)

# spec rows of §18.2 (first cell of a table line) and phase-0 rows
spec_rows = set(re.findall(r"^\| (ms_[a-z0-9_]+) \|", spec, re.M))
p0 = sorted(r for r in spec_rows if r.startswith(("ms_rr_", "ms_child_", "ms_stop7_")))
# plan: the rows table (lines "| `name` | ..." between the markers) and step headings
m = re.search(r"<!-- rows:begin -->(.*?)<!-- rows:end -->", plan, re.S)
plan_table = m.group(1) if m else ""
if not m: miss("plan has no rows table (<!-- rows:begin --> ... <!-- rows:end -->)")
plan_rows = re.findall(r"^\| `([a-z0-9_]+)` \|", plan_table, re.M)
if len(plan_rows) != len(set(plan_rows)): miss("a plan row name is given twice")
steps = set(re.findall(r"^\*\*(C\d+)\.", plan, re.M))
fu_ids = set(re.findall(r"^- `([a-z0-9-]+)` \(", fu, re.M))

# 2. coverage TSV
if tsv_lines[0] != "quote\tsection\trow or owner": miss("TSV header is not 'quote<TAB>section<TAB>row or owner'")
tsv_text = "\n".join(tsv_lines)
n_rows = 0
for i, ln in enumerate(tsv_lines[1:], 2):
    if not ln.strip(): continue
    n_rows += 1
    parts = ln.split("\t")
    if len(parts) != 3: miss(f"TSV line {i}: {len(parts)} cells, not 3"); continue
    q, sec, own = parts
    if norm(q) not in nspec: miss(f"TSV line {i}: quote not in the spec: {q[:70]!r}")
    if not (own.startswith("not this plan's:") or own.startswith("covered by")):
        for t in re.findall(r"\bms_[a-z0-9_]+", own):
            if t not in spec_rows and t not in plan_rows: miss(f"TSV line {i}: no row named {t}")
    for t in re.findall(r"\bms_[a-z0-9_]+", own):
        if t not in spec_rows and t not in plan_rows: miss(f"TSV line {i}: no row named {t}")
    for t in re.findall(r"\b[Ss]teps? (C\d+)|\b(C\d+)\b", own):
        t = t[0] or t[1]
        if t not in steps: miss(f"TSV line {i}: the plan has no step {t}")
    for t in re.findall(r"\bw1-bi-[0-9a-z]+", own):
        if t not in fu_ids: miss(f"TSV line {i}: FOLLOWUPS has no {t}")
    if not own.strip(): miss(f"TSV line {i}: empty owner")

# 3. inventory
for r in p0:
    if r not in plan_rows: miss(f"spec row {r} is not in the plan's rows table")
    if r not in tsv_text: miss(f"spec row {r} is in no TSV owner cell")
for r in plan_rows:
    if r not in spec_rows and r not in tsv_text: miss(f"plan row {r} is in no TSV owner cell")
if len(p0) != 32: miss(f"expected 32 phase-0 rows in the spec, found {len(p0)}")

# 4. FILTER lines
filters = re.findall(r"^FILTER (\S+) (\d+) (\d+) (.+)$", plan, re.M)
if not filters: miss("the plan has no FILTER lines")
env2 = dict(os.environ)
def nextest_list(pkg, expr):
    p = sh(["cargo", "nextest", "list", "--locked", "-p", pkg, "-E", expr, "--message-format", "oneline"], env=env2)
    if p.returncode != 0: return None, p.stderr[-300:]
    return [l for l in p.stdout.splitlines() if l.strip()], ""
for pkg, built, now, expr in filters:
    want = int(built if mode == "built" else now)
    got, err = nextest_list(pkg, expr)
    if got is None: miss(f"FILTER {expr}: nextest list failed: {err}"); continue
    print(f"filter {pkg} [{expr}] -> {len(got)} (want {want})")
    if len(got) != want or len(got) == 0 and want != 0:
        miss(f"FILTER {pkg} [{expr}]: {len(got)} tests, expected {want}")
# the built counts of the file groups equal the plan's rows per file group
groups = {}
for r in re.finditer(r"^\| `([a-z0-9_]+)` \| [^|]+\| ([a-z0-9_]+\.rs|sitting\.rs) \|", plan_table, re.M):
    groups.setdefault(r.group(2), []).append(r.group(1))
for pkg, built, now, expr in filters:
    mm = re.search(r"\^([a-z0-9_]+)::", expr)
    if mm and "ms_" not in expr.split("::")[0]:
        f = mm.group(1) + ".rs"
        if f in groups and int(built) != len(groups[f]):
            miss(f"FILTER [{expr}] expects {built} but the plan's rows table has {len(groups[f])} rows in {f}")
    if "sitting::ms_rr_" in expr and "sitting.rs" in groups and int(built) != len(groups["sitting.rs"]):
        miss(f"FILTER [{expr}] expects {built} but the plan's rows table has {len(groups['sitting.rs'])} codec rows")

# 5. CHANGE lines
for f, n, needle in re.findall(r"^CHANGE (\S+) (\d+) (.+)$", plan, re.M):
    p = sh(["git", "show", f"{base}:{f}"])
    if p.returncode != 0: miss(f"CHANGE {f}: not in {base}"); continue
    lines = p.stdout.split("\n")
    if int(n) > len(lines) or needle not in lines[int(n) - 1]:
        miss(f"CHANGE {f} L{n}: needle {needle!r} is not on that line at {base}")

# 6. FOLLOWUPS
def fu_line(i):
    mm = re.search(r"^- `%s` \(([a-z-]+)[^)]*\).*$" % re.escape(i), fu, re.M)
    return mm
owned_ok = ("owed-to-build",) if mode == "plan" else ("resolved",) if env.get("FULL") == "1" else ("owed-to-build", "resolved")
for i in re.findall(r"^OWNED (\S+)$", plan, re.M):
    mm = fu_line(i)
    if not mm: miss(f"OWNED {i}: not in FOLLOWUPS"); continue
    if mm.group(1) not in owned_ok or "Owning phase: W1 phase 0." not in mm.group(0):
        miss(f"OWNED {i}: not {' or '.join(owned_ok)} as a line of W1 phase 0")
for i in re.findall(r"^NOTOWNED (\S+)$", plan, re.M):
    if not fu_line(i): miss(f"NOTOWNED {i}: not in FOLLOWUPS")
minor_plan = set(re.findall(r"^MINOR (\S+)$", plan, re.M))
minor_fu = {mm.group(1) for mm in re.finditer(r"^- `(w1-spec-[a-z0-9-]+)` \((?:deferred-minor|resolved [^)]*)\).*Owning phase: W1 phase 0 build", fu, re.M)}
if minor_plan != minor_fu:
    miss(f"MINOR ids differ from FOLLOWUPS: plan-only {sorted(minor_plan - minor_fu)}, FOLLOWUPS-only {sorted(minor_fu - minor_plan)}")

# ----- built-mode checks
if mode == "built":
    # 7. each plan row is exactly one test of its package
    pk = {"sitting.rs": "mr-codec"}
    listing = {}
    for pkg in ("mr-cli", "mr-codec"):
        got, err = nextest_list(pkg, "all()")
        if got is None: miss(f"nextest list {pkg}: {err}"); got = []
        listing[pkg] = got
    for mm in re.finditer(r"^\| `([a-z0-9_]+)` \| [^|]+\| ([a-z0-9_]+\.rs) \|", plan_table, re.M):
        row, f = mm.group(1), mm.group(2)
        pkg = pk.get(f, "mr-cli")
        hits = [l for l in listing[pkg] if re.search(r"(^|\s|::)" + re.escape(row) + r"$", l)]
        print(f"row {row}: {len(hits)} test(s) in {pkg}")
        if len(hits) != 1: miss(f"row {row}: {len(hits)} tests in {pkg}, expected exactly 1")
    # 8. the diff
    d = sh(["git", "diff", "--name-only", f"{base}...HEAD"]).stdout.split()
    allowed = [r"^crates/mr-codec/src/", r"^crates/mr-codec/tests/(all|sitting)\.rs$", r"^crates/mr-codec/tests/fixtures/j1-lf\.handback$", r"^crates/mr-cli/src/",
               r"^crates/mr-cli/tests/(all\.rs|w1p0_[a-z0-9_]+\.rs|root_fixtures/mod\.rs)$",
               r"^design/", r"^scripts/", r"^ci/toolkit-manual\.rev$", r"^\.gitattributes$"]
    changed_ok = set(f for f, _n, _x in re.findall(r"^CHANGE (\S+) (\d+) (.+)$", plan, re.M))
    for f in d:
        if f in changed_ok or any(re.search(a, f) for a in allowed): pass
        else: miss(f"the diff touches {f}, which the plan does not allow (a test outside the list is a STOP)")
        if f.startswith("crates/mr-sitting") or f.endswith("runs.json") or f.endswith(".snap") or f.endswith("fj3_base/kits.json"):
            miss(f"the diff touches {f}: phase 0 never does")
    # fj3_kits.rs may change (STOP 1: its hash puts ST-C-16's lines back), never its frozen J3 base line
    fk = "crates/mr-cli/tests/fj3_kits.rs"
    frozen = lambda t: [l for l in t.split("\n") if l.startswith("const G_RS_REHEARSAL_BASE: &str = ")]
    fb, fh = frozen(sh(["git", "show", f"{base}:{fk}"]).stdout), frozen(open(build + "/" + fk, encoding="utf-8").read())
    if len(fb) != 1 or fh != fb: miss(f"{fk}: its G_RS_REHEARSAL_BASE line is not {base}'s, once")
    if os.path.isdir(build + "/crates/mr-sitting"): miss("crates/mr-sitting exists")
    sd = build + "/crates/mr-codec/src/sitting"
    have = sorted(os.listdir(sd)) if os.path.isdir(sd) else []
    if have != ["handback.rs", "mod.rs", "text.rs"]: miss(f"{sd} holds {have}, expected handback.rs mod.rs text.rs")
    # 9. wrap check on root_procedures.in
    import difflib
    pi = "crates/mr-codec/src/root_procedures.in"
    old = sh(["git", "show", f"{base}:{pi}"]).stdout.split("\n")
    new = open(build + "/" + pi, encoding="utf-8").read().split("\n")
    sm = difflib.SequenceMatcher(None, old, new, autojunk=False)
    for tag, i1, i2, j1, j2 in sm.get_opcodes():
        if tag == "equal": continue
        blk = new[j1:j2]
        for k, ln in enumerate(blk):
            words = ln.split()
            if len(ln) > 76 and len(words) > 1: miss(f"{pi} L{j1+k+1}: {len(ln)} columns in a changed hunk")
            if k + 1 < len(blk) and blk[k + 1].strip() and not re.match(r"(\d+\.|-|\([a-z]\)) ", blk[k + 1]):
                nxt = blk[k + 1].split()[0]
                if len(ln) + 1 + len(nxt) <= 76: miss(f"{pi} L{j1+k+1}: not greedy ({nxt!r} fits on the line)")
    # 10. trace-quote-check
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
                miss("manual-mr lint fails or skipped the mr lines: " + " | ".join(fails or ["(no FAIL line; MR_BIN unset?)"]))
print(f"RESULT: {'PASS' if not misses else 'FAIL'} ({len(misses)} misses; {n_rows} coverage rows; {len(p0)} spec rows; {len(plan_rows)} plan rows; {len(filters)} filters; mode {mode})")
sys.exit(1 if misses else 0)
PY

if [ "$FULL" = 1 ]; then
  [ "$MODE" = built ] || { echo "MISS: --full needs --built"; exit 1; }
  L="$GATE_LOG_DIR"
  cd "$BUILD"
  run() { name="$1"; shift; if "$@" > "$L/$name.log" 2>&1; then echo "full $name: ok"; else echo "MISS: full $name failed (see $L/$name.log)"; rc=1; fi; }
  run fmt cargo fmt --check
  run clippy cargo clippy --locked --all-targets -- -D warnings
  run nextest cargo nextest run --locked --workspace
  run doctest cargo test --locked --doc
  RUSTDOCFLAGS="-D warnings" run rustdoc cargo doc --locked --workspace --no-deps --document-private-items --all-features
  run vendor bash ci/repro/vendor-freshness.sh
  grep -E 'Summary|tests run' "$L/nextest.log" | tail -2 || true
fi
[ "$rc" = 0 ] && echo "GATE PASS" || echo "GATE FAIL"
exit "$rc"
