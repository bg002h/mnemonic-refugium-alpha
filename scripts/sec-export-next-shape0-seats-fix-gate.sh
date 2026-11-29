#!/usr/bin/env bash
# scripts/sec-export-next-shape0-seats-fix-gate.sh -- gate for
# design/FIX_sec_export_next_shape0_seats.md (security sweep unit
# export-next-shape0-seats; FOLLOWUPS xr-s16-u1-addendum-next-descriptors):
# `export` fills a refused `--next` target's descriptors from shape 0's
# mapping, as `member_descs` does.
#
# The rows are the sidecar design/FIX_sec_export_next_shape0_seats_rows.rs,
# which the build copies byte for byte to
# crates/mr-cli/tests/sec_export_shape0.rs (with a
# `#[path = "sec_export_shape0.rs"] mod sec_export_shape0;` pair in
# tests/all.rs).
#
# Stages (no argument runs anchors, red, mutant; `green` is the builder's,
# on its tree):
#   anchors  at FIX_BASE: the OLD call (`.filled_descriptor(card.descriptor(),
#            &seating.letters)?`) occurs once in crates/mr-codec/src/app/export.rs
#            and in no other file under crates/mr-codec/src/app; the TRACE
#            section is free.
#   red      a scratch worktree at FIX_BASE plus the sidecar: the two rows run
#            by exact name, 2 run and 2 FAIL: `..._shape_seeds` at the exit
#            code (`left: Some(1)`) with the seat-@1 refusal on stderr;
#            `..._every_seed` at the key list, card seat 1's fingerprint
#            b5120337 at shape 0's `@1` path `/270028h/1h/3h`.
#   mutant   the same, with the OLD call replaced by the plausible wrong fix
#            `filled_shape_descriptor(.., &(0..card.descriptor().n).collect())`
#            (shape 0's `@j` read as card seat j): 2 run, 2 FAIL, at the
#            same points.
#   green    on this tree (the build): the sidecar and the rows file are
#            byte-identical; the OLD call is gone and the NEW call is there
#            once; the two rows run by exact name, 2 run, 2 pass; the TRACE
#            section holds both row names; the CHANGELOG bullet is there;
#            `trace-quote-check.py` and `trace-runs-check.py` pass.
#   self-test  runs `green` on a fresh FIX_BASE worktree plus the sidecar
#            (no code change) and passes only when that run FAILS.
#
# Does NOT cover: the full suite, fmt, clippy, doc, vendor freshness and the
# other CI jobs (the builder's phase close runs them); a second shape or a
# room successor (shape 0 of a successor never writes a mapping, spec §3
# *Shapes*); mr-gui (refugium-wallet) and its pin; whether the anchors still
# hold after later master commits.
#
# env: FIX_BASE (9956e5923d493232f282e869a71eb7850c9eded3), GATE_DIR (default
#      /scratch/cache/wt-sec-shape0-gate), GATE_LOG_DIR (default
#      /scratch/cache/sec-shape0-gate-logs), TARGET_DIR (default
#      /scratch/cache/sec-shape0-gate-target; each stage builds in its own
#      subdirectory: red, mutant, green, self-test).
# Exit 0 = every stage run passed; 1 = a check failed; 2 = usage.
set -euo pipefail
ROOT="$(git rev-parse --show-toplevel)"
SELF="$ROOT/scripts/sec-export-next-shape0-seats-fix-gate.sh"
FIX_BASE="${FIX_BASE:-9956e5923d493232f282e869a71eb7850c9eded3}"
GATE_DIR="${GATE_DIR:-/scratch/cache/wt-sec-shape0-gate}"
GATE_LOG_DIR="${GATE_LOG_DIR:-/scratch/cache/sec-shape0-gate-logs}"
TARGET_DIR="${TARGET_DIR:-/scratch/cache/sec-shape0-gate-target}"
SIDE="design/FIX_sec_export_next_shape0_seats_rows.rs"
ROWS_FILE="crates/mr-cli/tests/sec_export_shape0.rs"
EXPORT_RS="crates/mr-codec/src/app/export.rs"
ROWS=(sec_export_next_shape0_seats_shape_seeds sec_export_next_shape0_seats_every_seed)
FILTER="test(/^sec_export_shape0::(sec_export_next_shape0_seats_shape_seeds|sec_export_next_shape0_seats_every_seed)\$/)"
TRACE_HEAD='## FIX sec-export-next-shape0-seats'
CHANGELOG_PIECE='`mr export` prints a `--next` member target the row check refuses on an addendum with shape 0'"'"'s keys'
export PATH="$HOME/.cargo/bin:$PATH"
mkdir -p "$GATE_LOG_DIR"
case "$(cargo --version)" in "cargo 1.85.0 "*) ;; *) echo "FAIL: cargo is not the 1.85.0 pin"; exit 2;; esac

# The OLD call, the NEW call and the mutant, matched with white space
# collapsed.
OLD='let filled = choice .seats .filled_descriptor(card.descriptor(), &seating.letters)?;'
NEW='let filled = choice.seats.filled_shape_descriptor( card.descriptor(), &seating.letters, &card.shape(0)?.seats(), )?;'
MUTANT='let filled = choice.seats.filled_shape_descriptor(card.descriptor(), &seating.letters, &(0..card.descriptor().n).collect::<Vec<u8>>())?;'

count_in() {
  # $1: file, $2: text. Prints how often $2 occurs, white space collapsed.
  python3 -I - "$1" "$2" <<'PY'
import sys, re
t = re.sub(r"\s+", " ", open(sys.argv[1], encoding="utf-8").read())
n = re.sub(r"\s+", " ", sys.argv[2])
print(t.count(n))
PY
}

replace_call() {
  # $1: file, $2: OLD, $3: replacement. Replaces the one OLD (white space
  # collapsed) by $3; fails unless OLD occurs exactly once.
  python3 -I - "$1" "$2" "$3" <<'PY'
import sys, re
p, old, new = sys.argv[1], sys.argv[2], sys.argv[3]
t = open(p, encoding="utf-8").read()
pat = r"\s+".join(re.escape(w) for w in old.split())
pat = pat.replace(r"\(\s+", r"\(\s*").replace(r"\s+\)", r"\s*\)")
ms = list(re.finditer(pat, t))
if len(ms) != 1:
    print(f"replace: {len(ms)} matches"); sys.exit(1)
m = ms[0]
open(p, "w", encoding="utf-8").write(t[:m.start()] + new + t[m.end():])
PY
}

fresh_tree() {
  if [ -d "$GATE_DIR" ]; then
    git -C "$ROOT" worktree remove --force "$GATE_DIR"
  fi
  git -C "$ROOT" worktree add --detach "$GATE_DIR" "$FIX_BASE" >/dev/null 2>&1
}

add_rows() {
  # $1: tree. The sidecar as the rows file, and its `#[path]` pair.
  cp "$ROOT/$SIDE" "$1/$ROWS_FILE"
  printf '#[path = "sec_export_shape0.rs"]\nmod sec_export_shape0;\n' >>"$1/crates/mr-cli/tests/all.rs"
}

need() {
  # $1: label, $2: want, $3: got.
  if [ "$2" != "$3" ]; then echo "  $1: want $2, got $3"; return 1; fi
}

run_rows() {
  # $1: tree, $2: log, $3: the stage's own target subdirectory (one per
  # stage: cargo judges freshness by mtime, so two trees sharing a target
  # dir can run the other tree's build). Prints nextest's exit code.
  local rc=0
  (cd "$1" && CARGO_TARGET_DIR="$TARGET_DIR/$3" cargo nextest run --locked --build-jobs 4 -j 4 -p mr-cli --no-fail-fast -E "$FILTER") >"$2" 2>&1 || rc=$?
  echo "$rc"
}

check_fails() {
  # $1: log, $2: stage. Both rows fail, each at its expected point.
  local log="$1" bad=0
  need "$2 rows run" "2 tests run: 0 passed, 2 failed" \
    "$(grep -oE '[0-9]+ tests? run: [0-9]+ passed, [0-9]+ failed' "$log" | tail -1)" || bad=1
  need "$2 shape_seeds fails at the exit code" 1 \
    "$(grep -c "thread 'sec_export_shape0::sec_export_next_shape0_seats_shape_seeds' panicked at $ROWS_FILE:189:5:" "$log")" || bad=1
  need "$2 shape_seeds refusal" 1 \
    "$(grep -c "^    mr: seat @1, letter C: no seed and no plate given" "$log")" || bad=1
  need "$2 every_seed fails at the key list" 1 \
    "$(grep -c "thread 'sec_export_shape0::sec_export_next_shape0_seats_every_seed' panicked at $ROWS_FILE:210:9:" "$log")" || bad=1
  need "$2 every_seed: card seat 1's key at @1's path" 1 \
    "$(grep -c '^      left: \["\[8d8cd58a/270028h/1h/0h\]tpub[^"]*", "\[b5120337/270028h/1h/3h\]tpub' "$log")" || bad=1
  return "$bad"
}

stage_anchors() {
  fresh_tree
  local bad=0
  need "OLD call in export.rs" 1 "$(count_in "$GATE_DIR/$EXPORT_RS" "$OLD")" || bad=1
  need "filled_descriptor( callers under app/" 1 \
    "$(git -C "$GATE_DIR" grep -c -F '.filled_descriptor(' -- 'crates/mr-codec/src/app' | wc -l)" || bad=1
  need "TRACE section free" 0 "$(grep -c "^$TRACE_HEAD\$" "$GATE_DIR/design/TRACE_mr_v0_1.md" || true)" || bad=1
  need "rows file free" 0 "$([ -e "$GATE_DIR/$ROWS_FILE" ] && echo 1 || echo 0)" || bad=1
  if [ "$bad" != 0 ]; then echo "anchors: FAIL"; return 1; fi
  echo "anchors: PASS (OLD call once, the only app/ caller; TRACE section and rows file free at $FIX_BASE)"
}

stage_red() {
  fresh_tree
  add_rows "$GATE_DIR"
  local log="$GATE_LOG_DIR/red.log" rc bad=0
  rc=$(run_rows "$GATE_DIR" "$log" red)
  need "red exit non-zero" 1 "$([ "$rc" != 0 ] && echo 1 || echo 0)" || bad=1
  check_fails "$log" red || bad=1
  if [ "$bad" != 0 ]; then echo "red: FAIL (see $log)"; return 1; fi
  echo "red: PASS (2 run, 2 fail at $FIX_BASE, each at its expected point)"
}

stage_mutant() {
  fresh_tree
  add_rows "$GATE_DIR"
  replace_call "$GATE_DIR/$EXPORT_RS" "$OLD" "$MUTANT"
  local log="$GATE_LOG_DIR/mutant.log" rc bad=0
  rc=$(run_rows "$GATE_DIR" "$log" mutant)
  need "mutant exit non-zero" 1 "$([ "$rc" != 0 ] && echo 1 || echo 0)" || bad=1
  need "mutant compiled" 1 "$(grep -c 'tests run:' "$log")" || bad=1
  check_fails "$log" mutant || bad=1
  if [ "$bad" != 0 ]; then echo "mutant: FAIL (see $log)"; return 1; fi
  echo "mutant: PASS (identity seats over shape 0's n: 2 run, 2 fail)"
}

stage_green() {
  local tree="${1:-$ROOT}" bad=0 log="$GATE_LOG_DIR/green.log" rc
  if ! cmp -s "$ROOT/$SIDE" "$tree/$ROWS_FILE"; then
    echo "  the rows file differs from the sidecar (or is missing)"; bad=1
  fi
  need "OLD call gone" 0 "$(count_in "$tree/$EXPORT_RS" "$OLD")" || bad=1
  need "NEW call once" 1 "$(count_in "$tree/$EXPORT_RS" "$NEW")" || bad=1
  rc=$(run_rows "$tree" "$log" "${GREEN_TARGET:-green}")
  need "rows exit" 0 "$rc" || bad=1
  need "rows run" "2 tests run: 2 passed" \
    "$(grep -oE '[0-9]+ tests? run: [0-9]+ passed' "$log" | tail -1)" || bad=1
  need "TRACE section" 1 "$(grep -c "^$TRACE_HEAD\$" "$tree/design/TRACE_mr_v0_1.md" || true)" || bad=1
  for r in "${ROWS[@]}"; do
    need "TRACE row $r" 1 "$(grep -c "| $r | GREEN |\$" "$tree/design/TRACE_mr_v0_1.md" || true)" || bad=1
  done
  need "CHANGELOG bullet" 1 "$(count_in "$tree/CHANGELOG.md" "$CHANGELOG_PIECE")" || bad=1
  (cd "$tree" && python3 scripts/trace-quote-check.py) >"$GATE_LOG_DIR/quote.log" 2>&1 || { echo "  trace-quote-check failed"; bad=1; }
  (cd "$tree" && python3 scripts/trace-runs-check.py) >"$GATE_LOG_DIR/runs.log" 2>&1 || { echo "  trace-runs-check failed"; bad=1; }
  if [ "$bad" != 0 ]; then echo "green: FAIL (see $GATE_LOG_DIR)"; return 1; fi
  echo "green: PASS (2 run, 2 pass; NEW call; TRACE, CHANGELOG; quote and runs checks)"
}

stage_self_test() {
  fresh_tree
  add_rows "$GATE_DIR"
  if (GATE_LOG_DIR="$GATE_LOG_DIR/self-test" GREEN_TARGET=self-test bash "$SELF" green-at "$GATE_DIR") >"$GATE_LOG_DIR/self-test.log" 2>&1; then
    echo "self-test: FAIL (green passed on the unbuilt base)"; return 1
  fi
  echo "self-test: PASS (green fails on the unbuilt base: $(grep -c '^  ' "$GATE_LOG_DIR/self-test.log") failed checks)"
}

case "${1:-}" in
  "") stage_anchors && stage_red && stage_mutant ;;
  anchors) stage_anchors ;;
  red) stage_red ;;
  mutant) stage_mutant ;;
  green) stage_green ;;
  green-at) mkdir -p "$GATE_LOG_DIR"; stage_green "$2" ;;
  self-test) stage_self_test ;;
  *) echo "usage: $0 [anchors|red|mutant|green|self-test]"; exit 2 ;;
esac
