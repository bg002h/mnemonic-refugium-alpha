#!/usr/bin/env bash
# plan-mr-wait-range-gate.sh -- machine checks for design/PLAN_mr_wait_range.md (the mr wait-range build: spec section 17,
# errata E88, and errata E89; design/SPEC_refugium_mr1.md, design/SPEC_mr_codec_api.md section 3.10).
#
# Usage (the checkout holding this script also holds the spec, plan, map, TSV and FOLLOWUPS; the tree under test is BUILD,
# default the current directory; at plan time they are the same):
#   bash scripts/plan-mr-wait-range-gate.sh                 plan mode (the default; at plan time and at S0)
#   bash scripts/plan-mr-wait-range-gate.sh --built         plan mode's checks plus the post-build checks (S8)
#   bash scripts/plan-mr-wait-range-gate.sh --spec-gate     also run scripts/spec-gate-mr-wait-range.sh (slow: it builds a plant)
# Env: BUILD (tree under test; default $PWD), BUILD_BASE (--built only, required: the commit the build branch was cut from),
#   SPEC, API, PLAN, MAP, TSV, FOLLOWUPS (defaults: the files of the checkout holding this script), CARGO_TARGET_DIR.
# Exit 0 = every check passed; 1 = a miss (each prints "MISS: <what>").
#
# Checks (plan mode):
#  1. the coverage map (design/PLAN_mr_wait_range-coverage.tsv): every quote occurs in the spec (section 17 file or API spec,
#     whitespace-normalised); every owner cell is "row: ...", "covered by ..." or "not this plan's: ...", and each token in
#     it resolves: Sn is a plan step, "site n" a SITE line, "ITEM n" an ITEM line, an e88_ name a plan row, file::name a TSV
#     test or the E89 test, a FOLLOWUPS id a FOLLOWUPS line;
#  2. completeness: every unit (sentence, table row, example or vector line) of spec section 17, every sentence of the spec
#     before it that names errata E88 or blocks_wait_text, and every sentence of the API spec that names E89, is a map quote;
#  3. the rows table: the five spec rows of section 17 *Rows* plus the plan's other rows; each has a step, a RED cell and a
#     wrong-implementation cell; every double-quoted text of 6 characters or more in a RED or GREEN cell occurs in the spec;
#  4. mutants: the wrong implementations of item 1 (unit by B, A rounded up, B rounded down, always plural, no commas,
#     unit singular) each differ from the spec's table on at least one row the table pins (the table row can fail);
#  5. every test of design/mr-wait-range-tests.tsv (89) is named in the plan's section 5 (rule P by file line, others by
#     file::name) and counted once in the kinds' totals (71 + 4 + 3 + 7 + 1 + 3);
#  6. SITE lines 1 to 16 each with a step the plan defines and tests that are TSV tests or plan rows; every ITEM 1..8 has a
#     step and a FOLLOWUPS id (status owed-to-build here; resolved under --built); every CLOSE has a step; every `mwr-*`
#     line of FOLLOWUPS has a DISP line;
#  7. every FILTER line (package, count at the finished build, count now, nextest expression; F-89 expands to the 89 TSV
#     names, one regex) is run with `cargo nextest list` in BUILD: the "now" count in plan mode, the finished count in
#     --built mode; a short or zero count is a miss;
#  8. the reference build /scratch/cache/au2-mwr, where present: the e88_ test fns and hot::blocks_wait_text the plan names exist.
# Checks (--built, at the finished build):
#  9. every FILTER at its finished count; TRACE has the section "Block waits (E88)" with the five rows; FOLLOWUPS bi-1..bi-7
#     are resolved; the branch's diff against BUILD_BASE touches no .github file, no vendor/ file, exactly the six corpus
#     vectors, five .snap files and seven golden files section 5 names; each of fj1_guard, fj2_guard, fj3_kits holds
#     g_unstage_e88; w14s1_codec holds the E88 list and BASE b74eb821...; ci/toolkit-manual.rev is one 40-hex line other than
#     the base's; scripts/trace-quote-check.py passes.
#
# Does NOT check: that a RED test fails for the stated reason or that a wrong implementation of the sites or the lock rule
# is caught (the build shows each RED run; only item 1's mutants are run here); that a test's expected output equals the
# spec's (the spec gate checks the TSV against the plant); that the manual's words equal the spec's (the mr-side manual-mr job
# lints verbs and flags only); that a coverage owner is the best one for its sentence (existence only); the order of steps
# beyond "a step exists"; the mutation gate; CI's other jobs (the PR runs them); the plant's code (scratch).
set -euo pipefail
MODE=plan; SPECGATE=0
for a in "$@"; do
  case "$a" in
    --built) MODE=built ;;
    --spec-gate) SPECGATE=1 ;;
    *) echo "usage: $0 [--built] [--spec-gate]" >&2; exit 2 ;;
  esac
done
D="$(cd "$(dirname "$0")/.." && pwd)"
export MODE D
export BUILD="${BUILD:-$PWD}"
export SPEC="${SPEC:-$D/design/SPEC_refugium_mr1.md}"
export API="${API:-$D/design/SPEC_mr_codec_api.md}"
export PLAN="${PLAN:-$D/design/PLAN_mr_wait_range.md}"
export MAP="${MAP:-$D/design/PLAN_mr_wait_range-coverage.tsv}"
export TSV="${TSV:-$D/design/mr-wait-range-tests.tsv}"
export FOLLOWUPS="${FOLLOWUPS:-$D/design/FOLLOWUPS.md}"
export BUILD_BASE="${BUILD_BASE:-}"
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-/scratch/cache/target-mwr-plan}"
rc=0
if [ "$MODE" = built ] && [ -z "$BUILD_BASE" ]; then echo "MISS: --built needs BUILD_BASE"; exit 1; fi
if [ "$SPECGATE" = 1 ]; then
  (cd "$D" && PLANT_TARGET="${PLANT_TARGET:-$CARGO_TARGET_DIR.plant}" bash scripts/spec-gate-mr-wait-range.sh \
    "${SPEC_PLANT:-/scratch/cache/arch-mwr-plan/plant}") > "$CARGO_TARGET_DIR.spec-gate.log" 2>&1 \
    || { echo "MISS: spec gate failed (see $CARGO_TARGET_DIR.spec-gate.log)"; tail -3 "$CARGO_TARGET_DIR.spec-gate.log"; rc=1; }
fi

python3 -I - <<'PY' || rc=1
import csv, os, re, subprocess, sys
env = os.environ
mode = env["MODE"]; build = env["BUILD"]
rd = lambda p: open(p, encoding="utf-8").read()
spec = rd(env["SPEC"]); api = rd(env["API"]); plan = rd(env["PLAN"]); fu = rd(env["FOLLOWUPS"])
norm = lambda s: re.sub(r"\s+", " ", s).strip()
nspec = norm(spec); napi = norm(api); ncorp = nspec + " " + napi
misses = []
def miss(m): misses.append(m); print("MISS:", m)

# ---- the sentence splitter (the one the map was generated with) ----
def units(lines):
    out = []; para = []; fence = False
    def flush():
        nonlocal para
        if para:
            t = norm(" ".join(para))
            for s in re.split(r"(?:(?<=[.?!])|(?<=[.?!][)\"`]))(?<!\d\.)\s+(?=[A-Z\"(])", t):
                if s.strip(): out.append(s.strip())
        para = []
    for l in lines:
        if l.startswith("```"):
            flush(); fence = not fence; continue
        if fence:
            if l.strip(): out.append(norm(l))
            continue
        if not l.strip() or l.startswith("<!--"): flush(); continue
        if l.startswith("|"): flush(); out.append(norm(l)); continue
        if l.startswith("#"): flush(); continue
        if re.match(r"^(- |\d+\. )", l.strip()): flush()
        para.append(l)
    flush(); return out
def hits(text, lo, hi, pat):
    res = []; para = []
    def fl():
        nonlocal para
        for u in units(para):
            if re.search(pat, u): res.append(u)
        para = []
    for l in text.split("\n")[lo:hi]:
        if not l.strip(): fl()
        else: para.append(l)
    fl(); return res
SL = spec.split("\n")
l17 = next(i for i, l in enumerate(SL) if l.startswith("## 17. Block waits"))
need = set(units(SL[l17:]))
need |= set(hits(spec, 0, l17, r"errata E88|blocks_wait_text"))
need |= set(hits(api, 0, len(api.split("\n")), r"E89"))

# ---- tests TSV ----
rows = list(csv.reader(open(env["TSV"], encoding="utf-8"), delimiter="\t"))
tsv_tests = []
for r in rows[1:]:
    if r and r[0] not in tsv_tests: tsv_tests.append(r[0])
if len(tsv_tests) != 89: miss(f"tests TSV has {len(tsv_tests)} distinct tests, not 89")
E89T = "api_first_epoch::api_first_epoch_none"

# ---- plan structure ----
steps = set(re.findall(r"^\*\*(S\d+)\.\*\*", plan, re.M))
if len(steps) != 9: miss(f"plan defines {len(steps)} steps (S0..S8 expected 9)")
m = re.search(r"<!-- rows:begin -->(.*?)<!-- rows:end -->", plan, re.S)
if not m: miss("plan has no rows table"); table = ""
else: table = m.group(1)
prow = []   # (name, pkg, step cell, red, green, wrong)
for l in table.split("\n"):
    c = [x.strip() for x in l.strip().strip("|").split(" | ")] if l.startswith("| `") else None
    if c and len(c) == 6: prow.append((c[0].strip("`"),) + tuple(c[1:]))
    elif c: miss(f"rows table line has {len(c)} cells, not 6: {l[:60]}")
names = [r[0] for r in prow]
if len(set(names)) != len(names): miss("a row name is given twice")
base_names = {n.split("::")[-1] for n in names}
spec_rows = re.findall(r"^- `(e88_[a-z0-9_]+)`", "\n".join(SL[l17:]), re.M)
if len(spec_rows) != 5: miss(f"spec section 17 names {len(spec_rows)} e88_ rows, not 5")
for r in spec_rows:
    if r not in names: miss(f"spec row {r} is not in the plan's rows table")
for n, pk, st, red, green, wrong in prow:
    for s in re.findall(r"S\d+", st):
        if s not in steps: miss(f"row {n}: step {s} is not a plan step")
    if not red or not wrong or not green: miss(f"row {n}: empty RED, GREEN or wrong-implementation cell")
    if "::" in n and n not in tsv_tests and n != E89T: miss(f"row {n}: not a TSV test or the E89 test")
    for cell, nm in ((red, "RED"), (green, "GREEN")):
        for q in re.findall(r'"([^"]{6,})"', cell):
            if norm(q) not in ncorp: miss(f"row {n}: {nm} quote not in the spec: {q[:60]!r}")

# ---- 3b. SITE lines, ITEM / CLOSE / DISP lines ----
sites = {}
for mm in re.finditer(r"^- SITE (\d+) \| (S\d+) \| [^|]+ \| (.+)$", plan, re.M):
    sites[int(mm.group(1))] = (mm.group(2), [t.strip(" `") for t in mm.group(3).split(",")])
if sorted(sites) != list(range(1, 17)): miss(f"SITE lines are {sorted(sites)}, not 1..16")
for k, (st, ts) in sites.items():
    if st not in steps: miss(f"SITE {k}: step {st} is not a plan step")
    for t in ts:
        if t not in tsv_tests and t.split("::")[-1] not in base_names: miss(f"SITE {k}: test {t} is no TSV test or plan row")
items = {}
for mm in re.finditer(r"^- ITEM (\d) \| ([^|]+) \| (.+)$", plan, re.M):
    items[int(mm.group(1))] = (re.findall(r"S\d+", mm.group(2)), mm.group(3).strip())
if sorted(items) != list(range(1, 9)): miss(f"ITEM lines are {sorted(items)}, not 1..8")
fu_status = dict(re.findall(r"^- `([a-z0-9-]+)` \((owed-to-build|resolved)", fu, re.M))
for k, (sts, fid) in items.items():
    for s in sts:
        if s not in steps: miss(f"ITEM {k}: step {s} is not a plan step")
    if fid.startswith("none"): continue
    if fid not in fu_status: miss(f"ITEM {k}: FOLLOWUPS has no line {fid}")
    else:
        want = ("owed-to-build",) if mode == "plan" else ("resolved",)
        if fu_status[fid] not in want: miss(f"{fid}: status {fu_status[fid]}, expected {want}")
closes = dict(re.findall(r"^- CLOSE ([a-z0-9-]+) \| (S\d+)", plan, re.M))
bis = [f for f in fu_status if f.startswith("mr-wait-range-bi-") or f == "mwr-p3-i1"]
if sorted(bis) != [f"mr-wait-range-bi-{i}" for i in range(1, 8)] + ["mwr-p3-i1"]: miss(f"FOLLOWUPS bi lines are {sorted(bis)}")
for f in bis:
    if f not in closes: miss(f"no CLOSE line for {f}")
    elif closes[f] not in steps: miss(f"CLOSE {f}: step {closes[f]} is not a plan step")
mw = set(re.findall(r"^### `(mwr-[a-z0-9-]+)`", fu, re.M))
disp = set(re.findall(r"^- DISP (mwr-[a-z0-9-]+) \|", plan, re.M))
if mw != disp: miss(f"mwr-* lines without a DISP: {sorted(mw-disp)}; DISP without a line: {sorted(disp-mw)}")
if len(mw) != 31: miss(f"FOLLOWUPS holds {len(mw)} mwr-* lines, the plan counts 31")

# ---- 5. TSV tests named in section 5, kinds' totals ----
s5 = plan[plan.index("## 5. Tests that change"):plan.index("## 6. Test seams")]
pin_lines = {}
for l in s5.split("\n"):
    mm = re.match(r"^- ([a-z0-9_]+): (`.+`)$", l)
    if mm: pin_lines[mm.group(1)] = re.findall(r"`([^`]+)`", mm.group(2))
npin = sum(len(v) for v in pin_lines.values())
special = [t for t in tsv_tests if re.search(r"`" + re.escape(t) + r"`", s5)]
pin_named = [f"{f}::{n}" for f, ns in pin_lines.items() for n in ns]
for t in tsv_tests:
    if t not in pin_named and t not in special:
        # the m13a goldens and the kit/vector/golden lines may be written file::name or as `file::name`
        miss(f"TSV test {t} is not named in plan section 5")
if len(set(pin_named)) != len(pin_named): miss("a pinned test is listed twice in section 5")
if npin != 71: miss(f"section 5 lists {npin} pinned tests, not 71")
if len(special) != 18: miss(f"section 5 names {len(special)} non-pinned TSV tests as `file::name`, not 18")
if set(pin_named) - set(tsv_tests): miss(f"section 5 pinned tests not in the TSV: {sorted(set(pin_named)-set(tsv_tests))[:3]}")

# ---- 1. + 2. the coverage map ----
tl = rd(env["MAP"]).split("\n")
if tl[0] != "quote\tsection\trow or owner": miss("map header is not 'quote<TAB>section<TAB>row or owner'")
quotes = set()
for i, l in enumerate(tl[1:], 2):
    if not l.strip(): continue
    p = l.split("\t")
    if len(p) != 3: miss(f"map line {i}: {len(p)} cells, not 3"); continue
    q, sec, own = p
    quotes.add(norm(q))
    if norm(q) not in ncorp: miss(f"map line {i}: quote not in the spec: {q[:70]!r}")
    if not re.match(r"^(row: |covered by |not this plan's: |site |S\d)", own): miss(f"map line {i}: owner cell has no form: {own[:50]!r}")
    if own.startswith("not this plan's: "): continue
    for t in re.findall(r"\bS\d+\b", own):
        if t not in steps: miss(f"map line {i}: step {t} is not a plan step")
    for t in re.findall(r"\bsite (\d+)\b", own):
        if int(t) not in sites: miss(f"map line {i}: site {t} has no SITE line")
    for t in re.findall(r"\bITEM (\d)\b", own):
        if int(t) not in items: miss(f"map line {i}: ITEM {t} has no ITEM line")
    for t in re.findall(r"\b[a-z0-9_]+::[a-z0-9_]+\b", own):
        if t not in tsv_tests and t != E89T and t.split("::")[-1] not in base_names:
            miss(f"map line {i}: {t} is no TSV test, plan row or the E89 test")
    for t in re.findall(r"\be88_[a-z0-9_]+\b", own):
        if t not in base_names: miss(f"map line {i}: {t} is no plan row")
    for t in re.findall(r"\b(?:mr-wait-range-bi-\d|mwr-[a-z0-9-]+)\b", own):
        if t not in fu_status and t not in mw: miss(f"map line {i}: {t} is no FOLLOWUPS line")
    if not re.search(r"\b(S\d|site \d+|ITEM \d|e88_|::|FOLLOWUPS|section 7)", own) and not own.startswith("covered by the plan"):
        miss(f"map line {i}: owner names nothing the plan holds: {own[:50]!r}")
for u in sorted(need):
    if u not in quotes: miss(f"spec sentence has no map line: {u[:80]!r}")

# ---- 4. item 1 mutants ----
def fmt(n): return f"{n:,}"
def model(N, unitB=False, aup=False, bdown=False, plural=False, nocomma=False, unit1=False):
    lo, hi = N * 540, N * 660
    key = hi if unitB else lo
    unit, per = ("days", 86400) if key >= 86400 else ("hours", 3600) if key >= 3600 else ("minutes", 60)
    a = -(-lo // per) if aup else lo // per
    b = hi // per if bdown else -(-hi // per)
    f = (lambda n: str(n)) if nocomma else fmt
    u = unit[:-1] if unit1 else unit
    head = "1 block" if (N == 1 and not plural) else f"{f(N)} blocks"
    return f"{head} ({f(a)} to {f(b)} {u})"
tab = re.findall(r"^\| (\d+) \| ([^|]+) \|$", "\n".join(SL[l17:]), re.M)
tab = [(int(n), t.strip()) for n, t in tab if int(n) in (1, 6, 7, 144, 159, 160, 2016, 52560, 65535, 160000)]
if len(tab) != 10: miss(f"spec table has {len(tab)} rows, not 10")
for n, t in tab:
    if model(n) != t: miss(f"item 1 model differs from the spec at N={n}: {model(n)!r} vs {t!r}")
for mut in ("unitB", "aup", "bdown", "plural", "nocomma", "unit1"):
    if all(model(n, **{mut: True}) == t for n, t in tab): miss(f"mutant {mut} survives the table (no row fails)")

# ---- 8. the reference build, where present ----
ref = "/scratch/cache/au2-mwr/crates"
if os.path.isdir(ref):
    hot = rd(ref + "/mr-codec/src/hot.rs")
    if "pub fn blocks_wait_text(blocks: i128) -> String" not in hot: miss("reference build: blocks_wait_text signature not found")
    allt = rd(ref + "/mr-codec/tests/m9_guard.rs") + rd(ref + "/mr-cli/tests/m11_current.rs")
    for n in spec_rows:
        if f"fn {n}(" not in allt: miss(f"reference build: fn {n} not found")

# ---- 7. FILTER lines ----
f89 = "test(/^(" + "|".join(re.escape(t) for t in sorted(tsv_tests)) + ")$/)"
flt = re.findall(r"^FILTER: (mr-[a-z]+) \| finished (\d+) \| now (\d+) \| (.+)$", plan, re.M)
if len(flt) != 8: miss(f"plan has {len(flt)} FILTER lines, not 8")
for pk, fin, now, ex in flt:
    ex = f89 if ex == "F-89" else ex
    r = subprocess.run(["cargo", "nextest", "list", "--locked", "-p", pk, "-E", ex], cwd=build, capture_output=True, text=True)
    n = sum(1 for l in r.stdout.split("\n") if re.match(re.escape(pk) + r"[: ]", l))
    want = int(fin if mode == "built" else now)
    if r.returncode != 0: miss(f"FILTER {pk} {ex[:50]}: nextest list failed: {r.stderr[-200:]}")
    elif n != want or (n == 0 and want > 0): miss(f"FILTER {pk} {ex[:50]}: {n} tests, expected {want}")

# ---- 9. built ----
if mode == "built":
    sh = lambda c: subprocess.run(c, cwd=build, capture_output=True, text=True)
    base = env["BUILD_BASE"]
    trace = rd(build + "/design/TRACE_mr_v0_1.md")
    if "Block waits (E88)" not in trace: miss("TRACE has no section 'Block waits (E88)'")
    for r in spec_rows:
        if len(re.findall(r"\| " + r + r" \|", trace)) != 1: miss(f"TRACE does not hold row {r} exactly once")
    names_changed = sh(["git", "diff", "--name-only", f"{base}...HEAD"]).stdout.split("\n")
    if any(n.startswith(".github/") or n.startswith("vendor/") for n in names_changed): miss("the diff touches .github/ or vendor/")
    vec = sorted(n.split("/")[-1] for n in names_changed if n.startswith("crates/mr-codec/tests/vectors/"))
    want_vec = sorted(re.findall(r"`(m10a_(?:hotcold|kit)_vec_[a-z0-9_]+\.json)`", s5))
    if vec != sorted(set(want_vec)) or len(vec) != 6: miss(f"changed vectors {vec} are not the six of section 5")
    snaps = [n for n in names_changed if n.endswith(".snap")]
    if len(snaps) != 5: miss(f"{len(snaps)} .snap files changed, not 5")
    gold = [n for n in names_changed if n.startswith("crates/mr-cli/tests/snapshots/") and n.endswith(".txt")]
    if len(gold) != 7: miss(f"{len(gold)} golden .txt files changed, not 7")
    for f in ("fj1_guard", "fj2_guard", "fj3_kits"):
        if "g_unstage_e88" not in rd(f"{build}/crates/mr-cli/tests/{f}.rs"): miss(f"{f}.rs has no g_unstage_e88")
    w14 = rd(build + "/crates/mr-codec/tests/w14s1_codec.rs")
    if "b74eb821923c1e78b8ef6f6604ffb97410890e9421f77472aa7296e1acc1e2ae" not in w14 or "E88" not in w14: miss("w14s1_codec lacks BASE b74eb821... or the E88 list")
    pin = [l for l in rd(build + "/ci/toolkit-manual.rev").split("\n") if l.strip() and not l.startswith("#")]
    old = [l for l in sh(["git", "show", f"{base}:ci/toolkit-manual.rev"]).stdout.split("\n") if l.strip() and not l.startswith("#")]
    if len(pin) != 1 or not re.fullmatch(r"[0-9a-f]{40}", pin[0]) or pin == old: miss("ci/toolkit-manual.rev is not one new 40-hex line")
    if sh(["python3", "scripts/trace-quote-check.py"]).returncode != 0: miss("scripts/trace-quote-check.py fails")

print(f"plan-mr-wait-range-gate: {len(quotes)} map quotes, {len(prow)} rows, {len(sites)} sites, {len(tsv_tests)} tests, {len(misses)} miss(es)")
sys.exit(1 if misses else 0)
PY
exit $rc
