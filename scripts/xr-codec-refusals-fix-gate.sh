#!/usr/bin/env bash
# scripts/xr-codec-refusals-fix-gate.sh -- gate for design/FIX_xr_codec_refusals.md
# (items A, B and C: an heir's `L#fp` on an unshared letter; a declared
# `00000000` in `lost-or-stolen`'s seat test and the hot/cold guardrail; the
# TLV hand-out refusal on every shape; and the fold of section 11: item D, the
# architect's three c3 answers, blocks D-*; item E, blocks E-*, whole-diff slice 2's two rows;
# and item G, blocks G-*, the architect's c5 answers to the scoped fold review).
#
# It extracts the FIX's blocks (each "**Block `<id>`**" line followed by a
# ```diff fence) and its RED table (section 4), and runs, on a clean tree at
# the FIX's base (the branch that holds the FIX document, before the build):
#   apply  each item's blocks apply alone on the base (`git apply --check`);
#          (the D, E and G blocks are differences from the state after Z, so they are not
#          tried alone); then all blocks applied in document order A, B, C, Z, D, E, G apply, and on
#          that tree: `trace-quote-check.py`, `trace-runs-check.py`,
#          `cargo fmt --all --check`; then reverted.
#   red    the rows-only tests blocks alone (A-, B-, C-, D-, E-, G-tests): every RED
#          table row's printed command is run as printed; a row marked FAIL
#          must fail (its output holds the row's "base output holds" text)
#          and a row marked PASS must pass; each run must match exactly one
#          test. Then reverted.
#   green  every block: every row's printed command passes, one test each.
#          Then reverted.
#   each   per item, that item's code and tests blocks alone: its rows pass.
#   built  on the build branch (blocks already applied): the blocks reverse-apply
#          one after the other, last first (they are differences of successive
#          states), the tree is restored in order, and every row passes.
# No argument runs `apply red green`.
#
# Does NOT cover: the rest of CI (clippy, rustdoc, doc tests, the whole
# nextest suite, vendor freshness, code-docs-check, Windows, macOS, regtest:
# the build's gate runs them); the toolkit manual delta (section 8, another
# repo, applied by its own PR and CI with the doc-flag-lint mutation
# self-test); the mutation gate on the build head; the whole-diff review;
# the refugium-wallet pin bump; whether any prose (spec, rustdoc, manual) is
# right. It reads the RED table's printed commands, not the prose around them.
# The `red` stage runs the base only: a row that passes on the base and is RED
# only on an earlier state of this FIX (rows 15, 16, 17, 39), row 40 under the
# reviewer's plant P2, rows 15, 16, 17 under
# the architect's three plants, and rows 8 and 9 on the state with `lists`
# changed and the `used` check as it was, are not run by it; section 4 of the
# FIX pastes those runs, measured by hand in a scratch copy.
#
# Usage: scripts/xr-codec-refusals-fix-gate.sh [apply|red|green|each|built ...]
#   env XR_GATE_LOG=<dir>  logs and extracted blocks (default
#                          target/xr-codec-refusals-gate, inside the repo)
#   env XR_GATE_BREAK=1    self-test: break row m10a_kit_fp_spelling_wrong_fp_refused's
#                          expected text in the extracted A-tests block; the
#                          `red` and `green` stages must then FAIL.

set -u
cd "$(dirname "$0")/.." || exit 2
export PATH="$HOME/.cargo/bin:$PATH"
FIX=design/FIX_xr_codec_refusals.md
LOG="${XR_GATE_LOG:-target/xr-codec-refusals-gate}"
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
want = ["A-spec", "A-code", "A-tests", "A-trace", "B-spec", "B-code", "B-tests", "B-trace",
        "C-code", "C-tests", "C-trace", "Z-followups",
        "D-spec", "D-code", "D-tests", "D-update", "D-trace", "E-tests", "E-update", "E-trace", "F-followups",
        "G-spec", "G-code", "G-tests", "G-update", "G-trace", "G-followups"]
if ids != want:
    print("FAIL: blocks found", ids, "want", want); sys.exit(1)
for i, body in blocks:
    if brk and i == "A-tests":
        old = "+        \"role bob lists seed H#deadbeef, which no seat"
        # three rows carry the text: row 5 (first in the file), row 8 (the
        # `held` entry) and row 26 (the letter bundle entry); only row 5's is broken
        assert body.count(old) == 3, "break target not found"
        body = body.replace(old, "+        \"role bob lists seed H#deadbeee, which no seat", 1)
        print("XR_GATE_BREAK: A-tests block's wrong-fingerprint text broken")
    open(f"{log}/blocks/{i}.diff", "w").write(body)
# RED table: | n | item | row | `command` | FAIL/PASS | `base output holds` or — | ...
sec = t[t.index("## 4. RED rows"):t.index("## 5. ")]
rows = []
for line in sec.splitlines():
    m = re.match(r"^\| (\d+) \| ([ABCDEG]) \| `([a-z0-9_]+)` \| `([^`]+)` \| (FAIL|PASS) \| (?:`([^`]+)`|—) \|", line)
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
      f"{sum(r['base'] == 'PASS' for r in rows)} PASS)")
PY

has() { case " $stages " in *" $1 "*) return 0;; esac; return 1; }
blk() { echo "$LOG/blocks/$1.diff"; }
item_blocks() { for k in spec code tests trace; do [ -f "$(blk "$1-$k")" ] && echo "$1-$k"; done; }
# `git apply -C1`: on a branch that has merged master, master's own appends to FOLLOWUPS.md
# and trace-runs-rows.txt follow the Z-followups and C-trace hunks, so their last context line
# differs; every other hunk still applies at its line with one line of context.
GA=-C1
# Every block in application order; TESTS are the rows-only blocks the `red` stage applies to the
# base code (D-update, E-update and G-update, which change existing tests for the new code, are applied from `green` on).
ORDER=(A-spec A-code A-tests A-trace B-spec B-code B-tests B-trace C-code C-tests C-trace Z-followups
       D-spec D-code D-tests D-update D-trace E-tests E-update E-trace F-followups
       G-spec G-code G-tests G-update G-trace G-followups)
TESTS=(A-tests B-tests C-tests D-tests E-tests G-tests)
applied=()
undone=()
apply_blk() { git apply $GA "$(blk "$1")" && applied+=("$1"); }
revert_all() {
  local i
  [ "${#applied[@]}" -eq 0 ] && return 0
  for ((i=${#applied[@]}-1; i>=0; i--)); do
    git apply $GA -R "$(blk "${applied[$i]}")" || { echo "FAIL: could not revert ${applied[$i]}"; exit 2; }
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
for r in rows:
    if only and r["item"] != only:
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
  echo "== apply: each item alone on the base"
  for it in A B C Z; do
    for b in $(item_blocks $it) $( [ $it = Z ] && echo Z-followups ); do
      git apply $GA --check "$(blk "$b")" && echo "ok   $b applies alone" || { echo "FAIL $b does not apply alone"; fail=1; }
    done
  done
  echo "== apply: in document order"
  for b in "${ORDER[@]}"; do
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
  for b in "${TESTS[@]}"; do apply_blk "$b" || { echo "FAIL $b"; fail=1; }; done
  cargo nextest run --locked --workspace --no-run > "$LOG/red-build.log" 2>&1 || { echo "FAIL build (see $LOG/red-build.log)"; fail=1; }
  run_rows red base || fail=1
  revert_all
fi

if has green; then
  need_clean green
  echo "== green: every block"
  for b in "${ORDER[@]}"; do
    apply_blk "$b" || { echo "FAIL $b"; fail=1; }
  done
  cargo nextest run --locked --workspace --no-run > "$LOG/green-build.log" 2>&1 || { echo "FAIL build (see $LOG/green-build.log)"; fail=1; }
  run_rows green pass || fail=1
  revert_all
fi

if has each; then
  for it in A B C; do
    need_clean each
    echo "== each: item $it's code and tests blocks alone"
    apply_blk "$it-code" && apply_blk "$it-tests" || { echo "FAIL item $it's blocks"; fail=1; }
    cargo nextest run --locked --workspace --no-run > "$LOG/each-$it-build.log" 2>&1 || { echo "FAIL build (see $LOG/each-$it-build.log)"; fail=1; }
    run_rows "each-$it" pass "$it" || fail=1
    revert_all
  done
fi

if has built; then
  echo "== built: the blocks are in the tree"
  # The blocks are differences of successive states, so they reverse-apply one after the other,
  # last first (not each alone on the final tree); the tree is then restored in order and must
  # equal what it was (`-C1`: master's own appends to FOLLOWUPS.md and trace-runs-rows.txt
  # follow Z-followups and C-trace on a merged branch, so their last context line differs).
  before=$( { git diff HEAD; git status --porcelain; } | sha256sum)
  for ((k=${#ORDER[@]}-1; k>=0; k--)); do
    b=${ORDER[$k]}
    if git apply $GA -R "$(blk "$b")"; then echo "ok   $b is applied"; undone+=("$b"); else echo "FAIL $b is not in the tree as written"; fail=1; break; fi
  done
  for ((k=${#undone[@]}-1; k>=0; k--)); do
    git apply $GA "$(blk "${undone[$k]}")" || { echo "FAIL could not restore ${undone[$k]}"; fail=1; break; }
  done
  undone=()
  after=$( { git diff HEAD; git status --porcelain; } | sha256sum)
  [ "$before" = "$after" ] && echo "ok   the tree is as it was after the reverse and the restore" || { echo "FAIL the tree differs after the reverse and the restore"; fail=1; }
  run_rows built pass || fail=1
fi

trap - EXIT
revert_all
if [ "$fail" -ne 0 ]; then echo "GATE: FAIL"; exit 1; fi
echo "GATE: PASS ($stages)"
