#!/usr/bin/env bash
# scripts/xr-nofp-one-letter-fix-gate.sh -- gate for design/FIX_xr_nofp_one_letter.md
# (architect xr-codec-refusals c3 C-A: `create` of a card without the
# Fingerprints TLV refuses two seats of one letter it cannot show are one
# seed).
#
# It extracts the FIX's blocks (each "**Block `<id>`**" line followed by a
# ```diff fence) and its RED table (section 4), and runs, on a clean tree at
# the FIX's base (the branch that holds the FIX document, before the build):
#   apply  each block applies alone on the base (`git apply --check`); then
#          all blocks applied in document order apply, and on that tree:
#          `trace-quote-check.py`, `trace-runs-check.py`,
#          `cargo fmt --all --check`; then reverted.
#   red    the tests block alone (A-tests): every RED table row's printed
#          command is run as printed; a row marked FAIL must fail (its
#          output holds the row's "base output holds" text) and a row
#          marked PASS must pass; each run must match exactly one test.
#          A row marked BUILT is not run here but is named by a printed
#          "skip" line (it needs mr#172's fold of `lost-or-stolen`, which
#          the base lacks), and this stage fails unless exactly one row is
#          marked BUILT. Then reverted.
#   green  every block: every row's printed command passes, one test each
#          (a BUILT row is not run: the base lacks mr#172's fold).
#          Then reverted.
#   built  on the build branch (blocks already applied, no revert): every
#          block reverse-applies (`git apply -R --check`) and every row
#          passes, the BUILT rows too.
# No argument runs `apply red green`.
#
# Does NOT cover: the rest of CI (clippy, rustdoc, doc tests, the whole
# nextest suite, vendor freshness, code-docs-check, Windows, macOS, regtest:
# the build's gate runs them); the toolkit manual delta (section 8, another
# repo, applied by its own PR and CI with the doc-flag-lint mutation
# self-test); the mutation gate on the build head; the whole-diff review;
# the refugium-wallet pin bump; the merge of master into the build branch
# (the FIX's base is mr#172's head, not master); the
# case table's cells (section 2; run by the author's shell probes, not by
# this script); whether any prose (spec, rustdoc, manual) is right. It reads
# the RED table's printed commands, not the prose around them.
#
# Usage: scripts/xr-nofp-one-letter-fix-gate.sh [apply|red|green|built ...]
#   env XR_GATE_LOG=<dir>  logs and extracted blocks (default
#                          target/xr-nofp-one-letter-gate, inside the repo)
#   env XR_GATE_BREAK=1    self-test: break row
#                          fj3_nofp_letter_real_fps_differ_unchanged's expected
#                          text in the extracted A-tests block; the `red` and
#                          `green` stages must then FAIL.

set -u
cd "$(dirname "$0")/.." || exit 2
export PATH="$HOME/.cargo/bin:$PATH"
FIX=design/FIX_xr_nofp_one_letter.md
LOG="${XR_GATE_LOG:-target/xr-nofp-one-letter-gate}"
mkdir -p "$LOG/blocks"
stages="${*:-apply red green}"
fail=0
echo "cargo: $(cargo --version)"
case "$(cargo --version)" in "cargo 1.85.0 "*) ;; *) echo "FAIL: cargo is not the 1.85.0 pin"; exit 2;; esac
[ -f "$FIX" ] || { echo "FAIL: $FIX not found"; exit 2; }

# ---------------------------------------------------------------- extraction
python3 -I - "$FIX" "$LOG" "${XR_GATE_BREAK:-0}" <<'PY' || exit 2
import re, sys, json
fix, log, brk = sys.argv[1], sys.argv[2], sys.argv[3] == "1"
t = open(fix, encoding="utf-8").read()
blocks = re.findall(r"^\*\*Block `([A-Z]-[a-z]+)`\*\*[^\n]*\n\n```diff\n(.*?)^```$", t, re.M | re.S)
ids = [b[0] for b in blocks]
want = ["A-spec", "A-code", "A-tests", "A-trace", "Z-followups"]
if ids != want:
    print("FAIL: blocks found", ids, "want", want); sys.exit(1)
for i, body in blocks:
    if brk and i == "A-tests":
        old = "two different seeds with letter B: make a new seed"
        assert body.count(old) == 1, "break target not found"
        body = body.replace(old, "two different seeds with letter C: make a new seed")
        print("XR_GATE_BREAK: A-tests block's unchanged-refusal text broken")
    open(f"{log}/blocks/{i}.diff", "w").write(body)
# RED table: | n | item | row | `command` | FAIL/PASS | `base output holds` or — | ...
sec = t[t.index("## 4. RED rows"):t.index("## 5. ")]
rows = []
for line in sec.splitlines():
    m = re.match(r"^\| (\d+) \| ([AB]) \| `([a-z0-9_]+)` \| `([^`]+)` \| (FAIL|PASS|BUILT) \| (?:`([^`]+)`|—) \|", line)
    if m:
        n, item, row, cmd, base, holds = m.groups()
        if f"/::{row}$/" not in cmd:
            print("FAIL: row", row, "command does not name it:", cmd); sys.exit(1)
        rows.append(dict(n=int(n), item=item, row=row, cmd=cmd, base=base, holds=holds or ""))
if [r["n"] for r in rows] != list(range(1, len(rows) + 1)) or not rows:
    print("FAIL: RED table rows not numbered 1..n:", [r["n"] for r in rows]); sys.exit(1)
json.dump(rows, open(f"{log}/rows.json", "w"))
print(f"extracted {len(blocks)} blocks, {len(rows)} RED rows "
      f"({sum(r['base'] == 'FAIL' for r in rows)} FAIL on the base, "
      f"{sum(r['base'] == 'PASS' for r in rows)} PASS, "
      f"{sum(r['base'] == 'BUILT' for r in rows)} BUILT)")
PY

has() { case " $stages " in *" $1 "*) return 0;; esac; return 1; }
blk() { echo "$LOG/blocks/$1.diff"; }
applied=()
apply_blk() { git apply "$(blk "$1")" && applied+=("$1"); }
revert_all() {
  local i
  [ "${#applied[@]}" -eq 0 ] && return 0
  for ((i=${#applied[@]}-1; i>=0; i--)); do
    git apply -R "$(blk "${applied[$i]}")" || { echo "FAIL: could not revert ${applied[$i]}"; exit 2; }
  done
  applied=()
  [ -z "$(git status --porcelain --untracked-files=all)" ] || { echo "FAIL: tree not clean after revert"; git status --short; exit 2; }
}
trap 'revert_all' EXIT
need_clean() {
  [ -z "$(git status --porcelain --untracked-files=all)" ] || { echo "FAIL: stage $1 needs a clean tree"; git status --short; exit 2; }
}

# run_rows <stage> <expect-mode: base|pass> [item filter]
run_rows() {
  local stage=$1 mode=$2 only=${3:-}
  python3 -I - "$LOG" "$stage" "$mode" "$only" <<'PY'
import json, subprocess, sys, re
log, stage, mode, only = sys.argv[1:5]
rows = json.load(open(f"{log}/rows.json"))
bad = 0
nbuilt = sum(r["base"] == "BUILT" for r in rows)
if stage == "red" and nbuilt != 1:
    print(f"FAIL red: {nbuilt} BUILT rows in the RED table, want exactly 1")
    sys.exit(1)
for r in rows:
    if only and r["item"] != only:
        continue
    if r["base"] == "BUILT" and stage != "built":
        print(f"skip {stage} row {r['n']} (BUILT: run by the built stage only)")
        continue
    p = subprocess.run(["bash", "-c", r["cmd"]], capture_output=True, text=True)
    out = p.stdout + p.stderr
    open(f"{log}/{stage}-{r['row']}.log", "w").write(out)
    m = re.search(r"Summary \[[^\]]*\] (\d+) tests? run: (\d+) passed", out)
    ran = int(m.group(1)) if m else -1
    passed = p.returncode == 0
    want = "PASS" if mode == "pass" else r["base"]
    why = ""
    if ran != 1:
        why = f"matched {ran} tests, not 1"
    elif want == "PASS" and not passed:
        why = "failed"
    elif want == "FAIL" and passed:
        why = "passed (RED row must fail on the base)"
    elif want == "FAIL" and r["holds"] not in out:
        why = f"failed, but its output lacks {r['holds']!r}"
    print(f"{'ok  ' if not why else 'FAIL'} {stage} row {r['n']:2} {r['item']} {r['row']}: "
          f"{'FAIL' if not passed else 'PASS'} (want {want}){' -- ' + why if why else ''}")
    bad += bool(why)
sys.exit(1 if bad else 0)
PY
}

if has apply; then
  need_clean apply
  echo "== apply: each block alone on the base"
  for b in A-spec A-code A-tests A-trace Z-followups; do
    git apply --check "$(blk "$b")" && echo "ok   $b applies alone" || { echo "FAIL $b does not apply alone"; fail=1; }
  done
  echo "== apply: in document order"
  for b in A-spec A-code A-tests A-trace Z-followups; do
    apply_blk "$b" && echo "ok   $b applied" || { echo "FAIL $b does not apply in order"; fail=1; }
  done
  python3 scripts/trace-quote-check.py > "$LOG/apply-tqc.log" 2>&1 && echo "ok   trace-quote-check" || { echo "FAIL trace-quote-check (see $LOG/apply-tqc.log)"; fail=1; }
  python3 scripts/trace-runs-check.py > "$LOG/apply-trc.log" 2>&1 && echo "ok   trace-runs-check" || { echo "FAIL trace-runs-check (see $LOG/apply-trc.log)"; fail=1; }
  cargo fmt --all --check > "$LOG/apply-fmt.log" 2>&1 && echo "ok   cargo fmt --all --check" || { echo "FAIL cargo fmt (see $LOG/apply-fmt.log)"; fail=1; }
  revert_all
fi

if has red; then
  need_clean red
  echo "== red: the tests blocks on the base code"
  for b in A-tests; do apply_blk "$b" || { echo "FAIL $b"; fail=1; }; done
  cargo nextest run --locked --workspace --no-run > "$LOG/red-build.log" 2>&1 || { echo "FAIL build (see $LOG/red-build.log)"; fail=1; }
  run_rows red base || fail=1
  revert_all
fi

if has green; then
  need_clean green
  echo "== green: every block"
  for b in A-spec A-code A-tests A-trace Z-followups; do
    apply_blk "$b" || { echo "FAIL $b"; fail=1; }
  done
  cargo nextest run --locked --workspace --no-run > "$LOG/green-build.log" 2>&1 || { echo "FAIL build (see $LOG/green-build.log)"; fail=1; }
  run_rows green pass || fail=1
  revert_all
fi

if has built; then
  echo "== built: the blocks are in the tree"
  for b in A-spec A-code A-tests A-trace Z-followups; do
    git apply -R --check "$(blk "$b")" && echo "ok   $b is applied" || { echo "FAIL $b is not in the tree as written"; fail=1; }
  done
  run_rows built pass || fail=1
fi

trap - EXIT
revert_all
if [ "$fail" -ne 0 ]; then echo "GATE: FAIL"; exit 1; fi
echo "GATE: PASS ($stages)"
