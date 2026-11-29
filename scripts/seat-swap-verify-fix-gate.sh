#!/usr/bin/env bash
# scripts/seat-swap-verify-fix-gate.sh -- gate for design/FIX_seat_swap_verify_step.md
# (every `create` and `upgrade` run's closing checklist prints the card check,
# owner ruling 2026-11-23, product point P6 option (b); errata E101).
#
# The rows are the sidecar design/FIX_seat_swap_verify_step_rows.rs, which the
# build copies byte for byte to crates/mr-cli/tests/ssv_items.rs (with a
# `#[path = "ssv_items.rs"] mod ssv_items;` pair at the end of tests/all.rs).
#
# Stages (no argument runs anchors, red; `green` is the builder's, on its tree):
#   anchors  at FIX_BASE: each OLD text the FIX replaces occurs exactly once
#            (spec S1, S2; the toolkit manual's T1 at TK_REV), errata E101 is
#            free, and no NEW card-check text is in the spec or the sources.
#   red      a scratch worktree at FIX_BASE plus the sidecar: the four rows run
#            by exact name, 4 run and 4 FAIL, three at the card-check count
#            ("left: 0") and the re-mint row at "a card check in the closing
#            checklist".
#   green    on this tree (the build): the sidecar and tests/ssv_items.rs are
#            byte-identical; the four rows run by exact name, 4 run, 4 pass;
#            the spec holds S1's and S2's NEW anchors once, errata E101 once,
#            the TRACE section with the four row names; `trace-quote-check.py`
#            and `trace-runs-check.py` pass.
#   self-test  runs `green` on a fresh FIX_BASE worktree (no build) and passes
#            only when that run FAILS (the gate can fail).
#
# Does NOT cover: the full suite, fmt, clippy, doc, vendor freshness and the
# other CI jobs (the builder's phase close runs them); the goldens the FIX lists
# as changing (the builder's full suite shows them); mr-gui (refugium-wallet)
# and its pin; the toolkit manual's NEW text (its own PR's CI); whether the
# anchors still hold after later master commits.
#
# env: FIX_BASE (3c13a0ff50544407d0a9fd61a3639d4b775120d6), TK (the
#      mnemonic-toolkit clone, default /scratch/code/shibboleth/mnemonic-toolkit),
#      TK_REV (2ed2f08d61600837889f09de8c6342ca9ffcc42d), GATE_DIR (default /scratch/cache/wt-seat-swap-gate),
#      GATE_LOG_DIR (default /scratch/cache/seat-swap-gate-logs), TARGET_DIR
#      (default /scratch/cache/seat-swap-gate-target).
# Exit 0 = every stage run passed; 1 = a check failed; 2 = usage.
set -euo pipefail
ROOT="$(git rev-parse --show-toplevel)"
SELF="$ROOT/scripts/seat-swap-verify-fix-gate.sh"
FIX_BASE="${FIX_BASE:-3c13a0ff50544407d0a9fd61a3639d4b775120d6}"
TK="${TK:-/scratch/code/shibboleth/mnemonic-toolkit}"
TK_REV="${TK_REV:-2ed2f08d61600837889f09de8c6342ca9ffcc42d}"
GATE_DIR="${GATE_DIR:-/scratch/cache/wt-seat-swap-gate}"
GATE_LOG_DIR="${GATE_LOG_DIR:-/scratch/cache/seat-swap-gate-logs}"
TARGET_DIR="${TARGET_DIR:-/scratch/cache/seat-swap-gate-target}"
SIDE="design/FIX_seat_swap_verify_step_rows.rs"
ROWS=(ssv_card_check_first_create ssv_card_check_runs_on_remint ssv_card_check_root ssv_card_check_upgrade)
FILTER="test(/^ssv_items::(ssv_card_check_first_create|ssv_card_check_runs_on_remint|ssv_card_check_root|ssv_card_check_upgrade)\$/)"
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_TARGET_DIR="$TARGET_DIR"
mkdir -p "$GATE_LOG_DIR"
case "$(cargo --version)" in "cargo 1.85.0 "*) ;; *) echo "FAIL: cargo is not the 1.85.0 pin"; exit 2;; esac

# The anchors, matched with white space collapsed.
S1_OLD='and in a re-mint `mr verify --digest` with the digest the kit notes give (§7 kit notes). `member'
S1_NEW='and in a re-mint `mr verify --digest` with the digest the kit notes give (§7 kit notes); a `--role` that swaps two letters changes the kits, not the card, so the digest never shows it; and since `mr` cannot tell a first run from a re-mint, every `create` and `upgrade` run prints both checks as its closing checklist'"'"'s card check (§6 *Unengraved sets*; owner ruling 2026-11-23, errata E101). `member'
S2_OLD='§7a "Rehearse before mainnet"); record the set id and the **card digest**'
S2_NEW='just before the record item, the **card check**'
T1_OLD='signer notes and, last, a closing checklist (the `mr verify` steps, the'
NEW_TEXT='cannot tell which seat a holder belongs at: a wrong plan or seat map mints a card'

count_in() {
  # $1: file, $2: text. Prints how often $2 occurs, white space collapsed.
  python3 -I - "$1" "$2" <<'PY'
import sys, re
t = re.sub(r"\s+", " ", open(sys.argv[1], encoding="utf-8").read())
n = re.sub(r"\s+", " ", sys.argv[2])
print(t.count(n))
PY
}

fresh_tree() {
  if [ -d "$GATE_DIR" ]; then
    git -C "$ROOT" worktree remove --force "$GATE_DIR"
  fi
  git -C "$ROOT" worktree add --detach "$GATE_DIR" "$FIX_BASE" >/dev/null 2>&1
}

need() {
  # $1: label, $2: want, $3: got.
  if [ "$2" != "$3" ]; then echo "  $1: want $2, got $3"; return 1; fi
}

stage_anchors() {
  fresh_tree
  local spec="$GATE_DIR/design/SPEC_refugium_mr1.md" bad=0 man="$GATE_LOG_DIR/45-mr.md"
  git -C "$TK" show "$TK_REV:docs/manual/src/40-cli-reference/45-mr.md" >"$man"
  need "S1 OLD in the spec" 1 "$(count_in "$spec" "$S1_OLD")" || bad=1
  need "S2 OLD in the spec" 1 "$(count_in "$spec" "$S2_OLD")" || bad=1
  need "T1 OLD in the manual" 1 "$(count_in "$man" "$T1_OLD")" || bad=1
  need "E101 in the errata" 0 "$(grep -c '^## E101 ' "$GATE_DIR/design/SPEC_ERRATA_mr_v0_1.md" || true)" || bad=1
  need "NEW text in the spec" 0 "$(count_in "$spec" "$NEW_TEXT")" || bad=1
  need "NEW text in the sources" 0 "$(git -C "$GATE_DIR" grep -c -F "$NEW_TEXT" -- 'crates/*/src' | wc -l)" || bad=1
  if [ "$bad" != 0 ]; then echo "anchors: FAIL"; return 1; fi
  echo "anchors: PASS (S1, S2, T1 once; E101 free; no NEW text at $FIX_BASE)"
}

run_rows() {
  # $1: tree, $2: log. Prints nextest's exit code.
  local rc=0
  (cd "$1" && cargo nextest run --locked -p mr-cli --no-fail-fast -E "$FILTER") >"$2" 2>&1 || rc=$?
  echo "$rc"
}

stage_red() {
  fresh_tree
  cp "$ROOT/$SIDE" "$GATE_DIR/crates/mr-cli/tests/ssv_items.rs"
  printf '#[path = "ssv_items.rs"]\nmod ssv_items;\n' >>"$GATE_DIR/crates/mr-cli/tests/all.rs"
  local log="$GATE_LOG_DIR/red.log" rc bad=0
  rc=$(run_rows "$GATE_DIR" "$log")
  need "red exit non-zero" 1 "$([ "$rc" != 0 ] && echo 1 || echo 0)" || bad=1
  need "rows run" "4 tests run: 0 passed, 4 failed" \
    "$(grep -oE '[0-9]+ tests? run: [0-9]+ passed, [0-9]+ failed' "$log" | tail -1)" || bad=1
  for r in ssv_card_check_first_create ssv_card_check_root ssv_card_check_upgrade; do
    need "$r fails at the count" 1 \
      "$(grep -c "thread 'ssv_items::$r' panicked at crates/mr-cli/tests/ssv_items.rs:75:5:" "$log")" || bad=1
  done
  need "re-mint row fails at the missing card check" 1 \
    "$(grep -c "^    a card check in the closing checklist$" "$log")" || bad=1
  if [ "$bad" != 0 ]; then echo "red: FAIL (see $log)"; return 1; fi
  echo "red: PASS (4 run, 4 fail at $FIX_BASE, each at its expected point)"
}

stage_green() {
  local tree="${1:-$ROOT}" bad=0 log="$GATE_LOG_DIR/green.log" rc
  local spec="$tree/design/SPEC_refugium_mr1.md"
  if ! cmp -s "$ROOT/$SIDE" "$tree/crates/mr-cli/tests/ssv_items.rs"; then
    echo "  the rows file differs from the sidecar (or is missing)"; bad=1
  fi
  rc=$(run_rows "$tree" "$log")
  need "rows exit" 0 "$rc" || bad=1
  need "rows run" "4 tests run: 4 passed" \
    "$(grep -oE '[0-9]+ tests? run: [0-9]+ passed' "$log" | tail -1)" || bad=1
  need "S1 NEW in the spec" 1 "$(count_in "$spec" "$S1_NEW")" || bad=1
  need "S2 NEW in the spec" 1 "$(count_in "$spec" "$S2_NEW")" || bad=1
  need "S1 OLD gone" 0 "$(count_in "$spec" "$S1_OLD")" || bad=1
  need "E101 in the errata" 1 "$(grep -c '^## E101 ' "$tree/design/SPEC_ERRATA_mr_v0_1.md" || true)" || bad=1
  need "TRACE section" 1 "$(grep -c '^## FIX seat-swap-verify (errata E101)$' "$tree/design/TRACE_mr_v0_1.md" || true)" || bad=1
  for r in "${ROWS[@]}"; do
    need "TRACE row $r" 1 "$(grep -c "| $r | GREEN |\$" "$tree/design/TRACE_mr_v0_1.md" || true)" || bad=1
  done
  (cd "$tree" && python3 scripts/trace-quote-check.py) >"$GATE_LOG_DIR/quote.log" 2>&1 || { echo "  trace-quote-check failed"; bad=1; }
  (cd "$tree" && python3 scripts/trace-runs-check.py) >"$GATE_LOG_DIR/runs.log" 2>&1 || { echo "  trace-runs-check failed"; bad=1; }
  if [ "$bad" != 0 ]; then echo "green: FAIL (see $GATE_LOG_DIR)"; return 1; fi
  echo "green: PASS (4 run, 4 pass; S1, S2, E101, TRACE; quote and runs checks)"
}

stage_self_test() {
  fresh_tree
  if (GATE_LOG_DIR="$GATE_LOG_DIR/self-test" bash "$SELF" green-at "$GATE_DIR") >"$GATE_LOG_DIR/self-test.log" 2>&1; then
    echo "self-test: FAIL (green passed on the unbuilt base)"; return 1
  fi
  echo "self-test: PASS (green fails on the unbuilt base: $(grep -c '^  ' "$GATE_LOG_DIR/self-test.log") failed checks)"
}

case "${1:-}" in
  "") stage_anchors && stage_red ;;
  anchors) stage_anchors ;;
  red) stage_red ;;
  green) stage_green ;;
  green-at) mkdir -p "$GATE_LOG_DIR"; stage_green "$2" ;;
  self-test) stage_self_test ;;
  *) echo "usage: $0 [anchors|red|green|self-test]"; exit 2 ;;
esac
