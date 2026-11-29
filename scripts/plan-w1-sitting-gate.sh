#!/usr/bin/env bash
# plan-w1-sitting-gate.sh — machine checks for design/PLAN_w1_sitting.md (W1 phases 1-3:
# `mr-sitting`, `mr_codec::sitting` I1/I3/I8/I9 and `verify_code`, the parity suite, ST-C-02).
#
# Usage (the design checkout holds this script, the spec, the plan and FOLLOWUPS; the tree under
# test is BUILD, default the current directory; at plan time both are the design checkout):
#   bash scripts/plan-w1-sitting-gate.sh            plan mode (the default; at plan time)
#   bash scripts/plan-w1-sitting-gate.sh --built    plan mode plus the post-build checks
#   bash scripts/plan-w1-sitting-gate.sh --built --full   ... plus the repo's full gate to a file
# Env: BUILD (the tree under test; default $PWD), SPEC, PLAN, TSV, FOLLOWUPS (defaults: the
#   design/ files of the checkout that holds this script), BASE (6e93ca316, mr master the plan
#   was written on), CARGO_TARGET_DIR, GATE_LOG_DIR, TOOLKIT_DIR (a toolkit checkout holding the
#   manual change: --built runs the toolkit's lint.sh against the built mr when it is set),
#   RW_REPO (refugium-wallet checkout, for the original of the vector file).
# Exit 0 = every check passed; 1 = a miss (each prints "MISS: <what>").
#
# Checks (plan mode):
#  1. scripts/spec-gate-mr-sitting.sh passes (the spec's own checks are not re-derived here);
#  2. every row of the coverage TSV (quote, section, owner): the quote occurs in the spec
#     (whitespace-normalised); each ms_… name in the owner cell is a row of the spec's §18.2 table
#     or of the plan's rows table; each step Sn names a step the plan defines; each w1-bi-… id is a
#     FOLLOWUPS line;
#  3. inventory: every phase-1-3 row of the spec (every ms_ row but ms_rr_, ms_child_, ms_stop7_) is a
#     row of the plan's rows table and occurs in the TSV owner cells; every plan row occurs in the TSV;
#  4. every FILTER line (package, count at the finished build, count now, nextest expression) is run
#     with `cargo nextest list`: now-count in plan mode, built-count in --built mode; a short or zero
#     count is a miss; a package absent from the workspace counts 0 in plan mode only;
#  5. every CHANGE line (file, line, needle): the needle is on that line of the file at BASE;
#  6. FOLLOWUPS: every OWNED id is `owed-to-build` (plan mode), `owed-to-build` or `resolved <step>`
#     (--built), `resolved <step>` (--built --full); every NOTOWNED id exists; the MINOR ids are
#     exactly the `w1-spec-*` lines of FOLLOWUPS;
#  7. the VECTORS hash: the plan's sha256 equals the refugium-wallet original (when RW_REPO holds it)
#     and, with --built, the copy in the build.
# Checks (--built, at the finished build):
#  8. every non-family row of the plan's table is exactly one test of its package (nextest list);
#     every FILTERLIST count equals the lines of its list file; every row name occurs in
#     design/TRACE_mr_sitting.md;
#  9. the branch's diff against BASE: no .snap, no runs.json outside the two ST-C-02 goldens, `.github/`
#     only workflows/ci.yml and the CHANGE-listed workflows/trace.yml, vendor/ untouched, Cargo.lock adds only
#     the mr-sitting package; crates/
#     mr-codec/src/sitting holds exactly handback, mod, text, plan, payload, closing; mr_cli's lib
#     surface (pub fn parse_cli, card_out_of_variadics, finish, install_panic_hook; root::preamble,
#     root::run_with_input); only the paths the plan allows;
# 10. scripts/trace-quote-check.py passes; with TOOLKIT_DIR the toolkit's lint.sh passes against mr.
# --full: cargo fmt --check, clippy -D warnings, `cargo nextest run --locked --workspace`, doc tests,
#   rustdoc -D warnings, vendor-freshness, code-docs-check, trace-quote-check, trace-runs-check, all
#   to GATE_LOG_DIR/*.log, then grepped.
#
# Does NOT check: that a RED test fails for the stated reason or that a mutant is caught (the build
# shows each RED run; the plan names the mutants); that a test's expected output equals the spec's;
# that the toolkit manual's words equal the spec's (the lint checks flags only); that a coverage
# owner is the best one for its sentence (existence only); the completeness of
# crates/mr-sitting/tests/parity_refusals.list; the order of steps; the mutation gate; CI's other
# jobs (the PR runs them).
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
export PLAN="${PLAN:-$D/design/PLAN_w1_sitting.md}"
export TSV="${TSV:-$D/design/PLAN_w1_sitting-coverage.tsv}"
export FOLLOWUPS="${FOLLOWUPS:-$D/design/FOLLOWUPS.md}"
export BASE="${BASE:-6e93ca316}"
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-/scratch/cache/target-w1sit}"
export TOOLKIT_DIR="${TOOLKIT_DIR:-}"
export RW_REPO="${RW_REPO:-/scratch/code/shibboleth/refugium-wallet}"
GATE_LOG_DIR="${GATE_LOG_DIR:-$(dirname "$CARGO_TARGET_DIR")/plan-w1sit-gate-$$}"
export GATE_LOG_DIR
mkdir -p "$GATE_LOG_DIR"
rc=0

(cd "$D" && bash scripts/spec-gate-mr-sitting.sh "$SPEC") > "$GATE_LOG_DIR/spec-gate.log" 2>&1 \
  || { echo "MISS: spec gate failed (see $GATE_LOG_DIR/spec-gate.log)"; tail -3 "$GATE_LOG_DIR/spec-gate.log"; rc=1; }

python3 -I - <<'PY' || rc=1
import hashlib, os, re, subprocess, sys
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

spec_rows = set(re.findall(r"^\| (ms_[a-z0-9_]+) \|", spec, re.M))
p13 = sorted(r for r in spec_rows if not r.startswith(("ms_rr_", "ms_child_", "ms_stop7_")))
m = re.search(r"<!-- rows:begin -->(.*?)<!-- rows:end -->", plan, re.S)
plan_table = m.group(1) if m else ""
if not m: miss("plan has no rows table (<!-- rows:begin --> ... <!-- rows:end -->)")
# | `row` | kind | package file | step | red | wrong |
trs = re.findall(r"^\| `([a-z0-9_]+)` \| ([^|]+) \| ([^|]+) \| (S\d+) \|", plan_table, re.M)
plan_rows = [t[0] for t in trs]
if len(plan_rows) != len(set(plan_rows)): miss("a plan row name is given twice")
steps = set(re.findall(r"\*\*(S\d+)\.", plan))
fu_ids = set(re.findall(r"^- `([a-z0-9-]+)` \(", fu, re.M))
for r, k, pf, st in trs:
    if st not in steps: miss(f"row {r}: step {st} is not a step of the plan")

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
    for t in re.findall(r"\bms_[a-z0-9_]+", own):
        if t not in spec_rows and t not in plan_rows: miss(f"TSV line {i}: no row named {t}")
    for t in re.findall(r"\bS(\d+)\b", own):
        if f"S{t}" not in steps: miss(f"TSV line {i}: the plan has no step S{t}")
    for t in re.findall(r"\bw1-bi-[0-9a-z]+", own):
        if t not in fu_ids: miss(f"TSV line {i}: FOLLOWUPS has no {t}")
    if not own.strip(): miss(f"TSV line {i}: empty owner")

# 3. inventory
if len(p13) != 112: miss(f"expected 112 phase-1-3 rows in the spec, found {len(p13)}")
for r in p13:
    if r not in plan_rows: miss(f"spec row {r} is not in the plan's rows table")
    if r not in tsv_text: miss(f"spec row {r} is in no TSV owner cell")
for r in plan_rows:
    if r not in spec_rows and r not in tsv_text: miss(f"plan row {r} is in no TSV owner cell")

# 4. FILTER lines
filters = re.findall(r"^FILTER (\S+) (\d+) (\d+) (.+)$", plan, re.M)
if not filters: miss("the plan has no FILTER lines")
env2 = dict(os.environ)
ws = sh(["cargo", "metadata", "--no-deps", "--locked", "--format-version", "1"], env=env2)
import json
have_pkgs = {p["name"] for p in json.loads(ws.stdout)["packages"]} if ws.returncode == 0 else set()
def nextest_list(pkg, expr):
    if pkg not in have_pkgs and mode == "plan": return [], ""
    p = sh(["cargo", "nextest", "list", "--locked", "-p", pkg, "-E", expr, "--message-format", "oneline"], env=env2)
    if p.returncode != 0: return None, p.stderr[-300:]
    return [l for l in p.stdout.splitlines() if l.strip()], ""
for pkg, built, now, expr in filters:
    want = int(built if mode == "built" else now)
    got, err = nextest_list(pkg, expr)
    if got is None: miss(f"FILTER {expr}: nextest list failed: {err}"); continue
    print(f"filter {pkg} [{expr}] -> {len(got)} (want {want})")
    if len(got) != want or (len(got) == 0 and want != 0):
        miss(f"FILTER {pkg} [{expr}]: {len(got)} tests, expected {want}")
# the FILTER built counts agree with the plan's table (non-family rows per package and file)
cnt = {}
for r, k, pf, st in trs:
    if "family" in k: continue
    pkg_, rest = pf.strip().split(" ", 1)
    cnt[(pkg_, rest.split(" ")[0])] = cnt.get((pkg_, rest.split(" ")[0]), 0) + 1
tot = {}
for (p_, f_), c in cnt.items(): tot[p_] = tot.get(p_, 0) + c
for pkg, built, now, expr in filters:
    if pkg == "mr-codec" and "sitting::ms_(" in expr and int(built) != tot.get("mr-codec", 0):
        miss(f"FILTER [{expr}] expects {built} but the table has {tot.get('mr-codec', 0)} codec rows")
ssum = sum(int(b) for pkg, b, n, e in filters if pkg == "mr-sitting" and "ms_parity_(root|child)" not in e)
if ssum != tot.get("mr-sitting", 0): miss(f"the mr-sitting FILTER counts add to {ssum}, the table has {tot.get('mr-sitting', 0)} non-family rows")
csum = sum(int(b) for pkg, b, n, e in filters if pkg == "mr-cli" and "w1p3_texts" in e)
if csum != tot.get("mr-cli", 0): miss(f"the mr-cli FILTER count is {csum}, the table has {tot.get('mr-cli', 0)} rows")

# 5. CHANGE lines
for f, n, needle in re.findall(r"^CHANGE (\S+) (\d+) (.+)$", plan, re.M):
    p = sh(["git", "show", f"{base}:{f}"])
    if p.returncode != 0: miss(f"CHANGE {f}: not in {base}"); continue
    lines = p.stdout.split("\n")
    if int(n) > len(lines) or needle not in lines[int(n) - 1]:
        miss(f"CHANGE {f} L{n}: needle {needle!r} is not on that line at {base}")

# 6. FOLLOWUPS
def fu_line(i):
    return re.search(r"^- `%s` \(([a-z-]+)[^)]*\).*$" % re.escape(i), fu, re.M)
owned_ok = ("owed-to-build",) if mode == "plan" else ("resolved",) if env.get("FULL") == "1" else ("owed-to-build", "resolved")
for i in re.findall(r"^OWNED (\S+)$", plan, re.M):
    mm = fu_line(i)
    if not mm: miss(f"OWNED {i}: not in FOLLOWUPS"); continue
    if mm.group(1) not in owned_ok: miss(f"OWNED {i}: status {mm.group(1)!r}, wanted {' or '.join(owned_ok)}")
for i in re.findall(r"^NOTOWNED (\S+)$", plan, re.M):
    if not fu_line(i): miss(f"NOTOWNED {i}: not in FOLLOWUPS")
minor_plan = set(re.findall(r"^MINOR (\S+)$", plan, re.M))
minor_fu = set(re.findall(r"^- `(w1-spec-[a-z0-9-]+)` \(", fu, re.M))
if minor_plan != minor_fu:
    miss(f"MINOR ids differ from FOLLOWUPS: plan-only {sorted(minor_plan - minor_fu)}, FOLLOWUPS-only {sorted(minor_fu - minor_plan)}")
owned = set(re.findall(r"^OWNED (\S+)$", plan, re.M)); notowned = set(re.findall(r"^NOTOWNED (\S+)$", plan, re.M))
open_bi = {i for i in fu_ids if i.startswith("w1-bi-")}
if (owned | notowned) != open_bi: miss(f"w1-bi ids not classified OWNED/NOTOWNED: {sorted(open_bi - owned - notowned)}; unknown: {sorted((owned | notowned) - open_bi)}")

# 7. vectors
for path, want in re.findall(r"^VECTORS (\S+) ([0-9a-f]{64})$", plan, re.M):
    rw = os.path.join(env["RW_REPO"], "design/fixtures/w2-hot-vectors.txt")
    orig = sh(["git", "show", "origin/main:design/fixtures/w2-hot-vectors.txt"], cwd=env["RW_REPO"]) if os.path.isdir(env["RW_REPO"]) else None
    if orig is not None and orig.returncode == 0:
        if hashlib.sha256(orig.stdout.encode()).hexdigest() != want: miss("VECTORS: the refugium-wallet original's sha256 is not the plan's")
    elif mode == "plan": print("note: refugium-wallet original not readable; VECTORS not compared")
    if mode == "built":
        fp = os.path.join(build, path)
        if not os.path.exists(fp): miss(f"VECTORS: {path} is missing")
        elif hashlib.sha256(open(fp, "rb").read()).hexdigest() != want: miss(f"VECTORS: {path} differs from the plan's sha256")

# ----- built-mode checks
if mode == "built":
    listing = {}
    for pkg in ("mr-cli", "mr-codec", "mr-sitting"):
        got, err = nextest_list(pkg, "all()")
        if got is None: miss(f"nextest list {pkg}: {err}"); got = []
        listing[pkg] = got
    trace = open(os.path.join(build, "design/TRACE_mr_sitting.md"), encoding="utf-8").read() if os.path.exists(os.path.join(build, "design/TRACE_mr_sitting.md")) else ""
    for r, k, pf, st in trs:
        pkg_ = pf.strip().split(" ", 1)[0]
        if r not in trace: miss(f"row {r}: not in design/TRACE_mr_sitting.md")
        if "family" in k: continue
        hits = [l for l in listing[pkg_] if re.search(r"(^|\s|::)" + re.escape(r) + r"$", l)]
        print(f"row {r}: {len(hits)} test(s) in {pkg_}")
        if len(hits) != 1: miss(f"row {r}: {len(hits)} tests in {pkg_}, expected exactly 1")
    for pkg, lf, expr in re.findall(r"^FILTERLIST (\S+) (\S+) (.+)$", plan, re.M):
        fp = os.path.join(build, lf)
        if not os.path.exists(fp): miss(f"FILTERLIST: {lf} is missing"); continue
        names = [l.split("#")[0].strip() for l in open(fp, encoding="utf-8") if l.split("#")[0].strip()]
        got, err = nextest_list(pkg, expr)
        if got is None or len(got) != len(names) or not names: miss(f"FILTERLIST {expr}: {0 if got is None else len(got)} tests, list file has {len(names)}")
        tr = open(os.path.join(build, "design/TRACE_mr_v0_1.md"), encoding="utf-8").read()
        for n in names:
            if n not in tr and n not in open(os.path.join(build, "crates/mr-cli/tests/fi3_root_child.rs"), encoding="utf-8").read(): miss(f"FILTERLIST: {n} is in neither TRACE nor fi3_root_child.rs")
    # 9. the diff
    d = sh(["git", "diff", "--name-only", f"{base}...HEAD"]).stdout.split()
    changed_ok = set(f for f, _n, _x in re.findall(r"^CHANGE (\S+) (\d+) (.+)$", plan, re.M))
    allowed = [r"^crates/mr-codec/src/sitting/", r"^crates/mr-codec/src/error\.rs$", r"^crates/mr-codec/tests/(all|sitting|sitting_s2)\.rs$",
               r"^crates/mr-cli/src/", r"^crates/mr-cli/Cargo\.toml$", r"^crates/mr-cli/tests/(all\.rs|w1p3_texts\.rs)$",
               r"^crates/mr-sitting/", r"^Cargo\.(toml|lock)$", r"^\.gitattributes$", r"^design/", r"^scripts/", r"^ci/toolkit-manual\.rev$", r"^ci/code-docs-exempt\.txt$",
               r"^\.github/workflows/ci\.yml$"]
    for f in d:
        if f in changed_ok or any(re.search(a, f) for a in allowed): pass
        else: miss(f"the diff touches {f}, which the plan does not allow (a test outside the list is a STOP)")
        if f.endswith(".snap"): miss(f"the diff touches {f}: no golden is re-blessed but the two runs.json")
        if f.endswith("runs.json") and f not in changed_ok: miss(f"the diff touches {f}: only the ST-C-02 goldens may change")
        if f.startswith("vendor/"): miss(f"the diff touches {f}: no crate enters the tree")
    lk = sh(["git", "diff", f"{base}...HEAD", "--", "Cargo.lock"]).stdout
    added = [l for l in lk.split("\n") if l.startswith("+name = ")]
    if added != ['+name = "mr-sitting"']: miss(f"Cargo.lock adds {added}, expected only mr-sitting")
    sd = build + "/crates/mr-codec/src/sitting"
    have = sorted(os.listdir(sd)) if os.path.isdir(sd) else []
    if have != ["closing.rs", "handback.rs", "mod.rs", "payload.rs", "plan.rs", "text.rs"]: miss(f"{sd} holds {have}")
    lib = open(build + "/crates/mr-cli/src/lib.rs", encoding="utf-8").read() if os.path.exists(build + "/crates/mr-cli/src/lib.rs") else ""
    for sym in ("pub fn parse_cli", "pub fn card_out_of_variadics", "pub fn finish", "pub fn install_panic_hook"):
        if sym not in lib: miss(f"crates/mr-cli/src/lib.rs lacks {sym!r}")
    rt = open(build + "/crates/mr-cli/src/root.rs", encoding="utf-8").read()
    for sym in ("pub fn preamble", "pub fn run_with_input"):
        if sym not in rt: miss(f"crates/mr-cli/src/root.rs lacks {sym!r}")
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
                miss("manual lint fails or skipped the mr lines: " + " | ".join(fails or ["(no FAIL line; MR_BIN unset?)"]))
print(f"RESULT: {'PASS' if not misses else 'FAIL'} ({len(misses)} misses; {n_rows} coverage rows; {len(p13)} spec rows; {len(plan_rows)} plan rows; {len(filters)} filters; mode {mode})")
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
  run traceruns python3 scripts/trace-runs-check.py
  grep -E 'Summary|tests run' "$L/nextest.log" | tail -2 || true
fi
[ "$rc" = 0 ] && echo "GATE PASS" || echo "GATE FAIL"
exit "$rc"
