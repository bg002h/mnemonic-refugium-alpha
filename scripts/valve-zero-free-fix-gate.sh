#!/usr/bin/env bash
# scripts/valve-zero-free-fix-gate.sh -- gate for design/FIX_sec-mr-valve-zero-free.md
# (mr-sitting's allocator valve zeroes every block before freeing it and
# resizes by allocate, copy, zero, free).
#
# The FIX document marks its executable content with HTML comments, each
# right before a fenced block:
#   <!-- gate:diff tests -->   a ```diff block: the four unit rows (git apply)
#   <!-- gate:diff code -->    a ```diff block: the valve.rs code delta
#   <!-- gate:diff docs -->    a ```diff block: the spec sentence and TRACE rows
#   <!-- gate:red -->          a ```sh block: the RED command (run from the tree root)
#   <!-- gate:expect -->       a ```text block: lines the RED run prints on the base
#   <!-- gate:green -->        a ```text block: lines the same command prints after the fix
#
# Stages (no argument runs text, red, green, docs, suite, lints, self-test):
#   text   the blocks apply, in order, at FIX_BASE in a scratch worktree (GATE_DIR).
#   red    tests applied: the RED command exits non-zero and prints every expect line.
#   green  code applied too: the RED command exits 0 and prints every green line.
#   docs   docs applied too: scripts/spec-gate-mr-sitting.sh passes.
#   suite  tests + code + docs: `cargo nextest run --locked -p mr-sitting --all-targets
#          --no-fail-fast` has no failing test.
#   lints  `cargo fmt --all --check`, `cargo clippy --locked -p mr-sitting --all-targets
#          -- -D warnings`, `cargo doc --locked -p mr-sitting --no-deps
#          --document-private-items` with RUSTDOCFLAGS=-D warnings.
#   self-test  runs `red` on a copy of the FIX whose first expect line is altered and
#          passes only when that run FAILS.
#
# Does NOT cover: the other crates' suites and the other CI jobs (the builder's full
# CI run covers them); macOS and musl builds; `cargo test --doc`; the heap-residue
# script (scripts/sitting-heap-residue.py, gdb, about 18 s a run: the FIX's build-time
# evidence, run by hand as the FIX prints it); allocations made by C code through
# malloc directly (none in mr-sitting's own code; see the FIX's scope); whether the
# blocks apply after later master commits (the builder's merge).
#
# env: FIX (default design/FIX_sec-mr-valve-zero-free.md), FIX_BASE
#      (dd5bea698b8e484cfb29fb441c8acb28d3a975a6), GATE_DIR (default
#      /scratch/cache/wt-valve-zero-free-gate), GATE_LOG_DIR (default
#      /scratch/cache/valve-zero-free-gate-logs), TARGET_DIR (default
#      /scratch/cache/valve-zero-free-gate-target, outside GATE_DIR so stages share it),
#      JOBS (2).
# Exit 0 = every stage run passed; 1 = a check failed; 2 = usage.
set -euo pipefail
ROOT="$(git rev-parse --show-toplevel)"
SELF="$ROOT/scripts/valve-zero-free-fix-gate.sh"
FIX="${FIX:-$ROOT/design/FIX_sec-mr-valve-zero-free.md}"
FIX_BASE="${FIX_BASE:-dd5bea698b8e484cfb29fb441c8acb28d3a975a6}"
GATE_DIR="${GATE_DIR:-/scratch/cache/wt-valve-zero-free-gate}"
GATE_LOG_DIR="${GATE_LOG_DIR:-/scratch/cache/valve-zero-free-gate-logs}"
TARGET_DIR="${TARGET_DIR:-/scratch/cache/valve-zero-free-gate-target}"
JOBS="${JOBS:-2}"
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_TARGET_DIR="$TARGET_DIR"
mkdir -p "$GATE_LOG_DIR"
EX="$GATE_LOG_DIR/extract"
case "$(cargo --version)" in "cargo 1.85.0 "*) ;; *) echo "FAIL: cargo is not the 1.85.0 pin"; exit 2;; esac

extract() {
  mkdir -p "$EX"
  find "$EX" -mindepth 1 -delete
  python3 -I - "$FIX" "$EX" <<'PY'
import sys, pathlib
fix, out = sys.argv[1], pathlib.Path(sys.argv[2])
lines = pathlib.Path(fix).read_text().split("\n")
names = {"diff tests": "tests.diff", "diff code": "code.diff", "diff docs": "docs.diff",
         "red": "red.sh", "expect": "expect.txt", "green": "green.txt"}
seen = {}
i = 0
while i < len(lines):
    s = lines[i].strip()
    if s.startswith("<!-- gate:") and s.endswith("-->"):
        tag = s[len("<!-- gate:"):-3].strip()
        if tag not in names:
            sys.exit("FAIL: unknown gate tag %r at line %d" % (tag, i + 1))
        if tag in seen:
            sys.exit("FAIL: gate tag %r twice" % tag)
        j = i + 1
        while j < len(lines) and not lines[j].startswith("```"):
            j += 1
        k = j + 1
        while k < len(lines) and lines[k] != "```":
            k += 1
        if k >= len(lines):
            sys.exit("FAIL: unclosed block after gate tag %r" % tag)
        seen[tag] = "\n".join(lines[j + 1:k]) + "\n"
        i = k
    i += 1
missing = [t for t in names if t not in seen]
if missing:
    sys.exit("FAIL: missing gate blocks: %s" % ", ".join(missing))
for t, f in names.items():
    (out / f).write_text(seen[t])
PY
}

fresh_tree() {
  if [ -d "$GATE_DIR" ]; then
    git -C "$ROOT" worktree remove --force "$GATE_DIR"
  fi
  git -C "$ROOT" worktree add --detach "$GATE_DIR" "$FIX_BASE" >/dev/null 2>&1
}

apply() { git -C "$GATE_DIR" apply "$EX/$1.diff"; }

run_red() {
  # $1: log file. Prints the command's exit code.
  local rc=0
  (cd "$GATE_DIR" && JOBS="$JOBS" bash "$EX/red.sh") >"$1" 2>&1 || rc=$?
  echo "$rc"
}

want_lines() {
  # $1: lines file, $2: log. Every non-empty line must occur in the log.
  local miss=0 line
  while IFS= read -r line; do
    [ -z "$line" ] && continue
    if ! grep -qF -- "$line" "$2"; then
      echo "  missing: $line"
      miss=1
    fi
  done <"$1"
  return "$miss"
}

stage_text() {
  extract
  fresh_tree
  apply tests && apply code && apply docs
  echo "text: PASS (tests, code, docs apply at $FIX_BASE)"
}

stage_red() {
  extract
  fresh_tree
  apply tests
  local rc
  rc=$(run_red "$GATE_LOG_DIR/red.log")
  if [ "$rc" = 0 ]; then echo "red: FAIL (the RED command passed on the base)"; return 1; fi
  if ! want_lines "$EX/expect.txt" "$GATE_LOG_DIR/red.log"; then echo "red: FAIL (see $GATE_LOG_DIR/red.log)"; return 1; fi
  echo "red: PASS (exit $rc, every expect line printed)"
}

stage_green() {
  extract
  fresh_tree
  apply tests && apply code
  local rc
  rc=$(run_red "$GATE_LOG_DIR/green.log")
  if [ "$rc" != 0 ]; then echo "green: FAIL (exit $rc; see $GATE_LOG_DIR/green.log)"; return 1; fi
  if ! want_lines "$EX/green.txt" "$GATE_LOG_DIR/green.log"; then echo "green: FAIL (see $GATE_LOG_DIR/green.log)"; return 1; fi
  echo "green: PASS"
}

stage_docs() {
  extract
  fresh_tree
  apply tests && apply code && apply docs
  if ! (cd "$GATE_DIR" && bash scripts/spec-gate-mr-sitting.sh) >"$GATE_LOG_DIR/spec-gate.log" 2>&1; then
    echo "docs: FAIL (see $GATE_LOG_DIR/spec-gate.log)"; return 1
  fi
  echo "docs: PASS (spec-gate-mr-sitting.sh)"
}

stage_suite() {
  extract
  fresh_tree
  apply tests && apply code && apply docs
  local rc=0
  (cd "$GATE_DIR" && cargo nextest run --locked -p mr-sitting --all-targets --no-fail-fast \
    --build-jobs "$JOBS" -j "$JOBS") >"$GATE_LOG_DIR/suite.log" 2>&1 || rc=$?
  grep -E '^ +Summary' "$GATE_LOG_DIR/suite.log" || true
  if [ "$rc" != 0 ]; then
    grep -E '^ +FAIL ' "$GATE_LOG_DIR/suite.log" | sort -u || true
    echo "suite: FAIL (exit $rc; see $GATE_LOG_DIR/suite.log)"; return 1
  fi
  echo "suite: PASS"
}

stage_lints() {
  extract
  fresh_tree
  apply tests && apply code && apply docs
  (cd "$GATE_DIR" && cargo fmt --all --check) >"$GATE_LOG_DIR/fmt.log" 2>&1 || { echo "lints: FAIL fmt"; return 1; }
  (cd "$GATE_DIR" && cargo clippy --locked -p mr-sitting --all-targets -j "$JOBS" -- -D warnings) \
    >"$GATE_LOG_DIR/clippy.log" 2>&1 || { echo "lints: FAIL clippy (see $GATE_LOG_DIR/clippy.log)"; return 1; }
  (cd "$GATE_DIR" && RUSTDOCFLAGS="-D warnings" cargo doc --locked -p mr-sitting --no-deps \
    --document-private-items -j "$JOBS") >"$GATE_LOG_DIR/doc.log" 2>&1 || { echo "lints: FAIL doc (see $GATE_LOG_DIR/doc.log)"; return 1; }
  echo "lints: PASS (fmt, clippy, doc)"
}

stage_self_test() {
  local alt="$GATE_LOG_DIR/FIX-altered.md"
  python3 -I - "$FIX" "$alt" <<'PY'
import sys, pathlib
src, dst = sys.argv[1], sys.argv[2]
lines = pathlib.Path(src).read_text().split("\n")
i = lines.index("<!-- gate:expect -->")
j = i + 1
while not lines[j].startswith("```"):
    j += 1
lines[j + 1] = lines[j + 1] + " ALTERED-BY-SELF-TEST"
pathlib.Path(dst).write_text("\n".join(lines))
PY
  if FIX="$alt" GATE_LOG_DIR="$GATE_LOG_DIR/self" bash "$SELF" red >"$GATE_LOG_DIR/self-test.log" 2>&1; then
    echo "self-test: FAIL (red passed with an altered expect line)"; return 1
  fi
  echo "self-test: PASS (red fails with an altered expect line)"
}

stages=("$@")
if [ ${#stages[@]} -eq 0 ]; then stages=(text red green docs suite lints self-test); fi
fail=0
for s in "${stages[@]}"; do
  case "$s" in
    text) stage_text || fail=1 ;;
    red) stage_red || fail=1 ;;
    green) stage_green || fail=1 ;;
    docs) stage_docs || fail=1 ;;
    suite) stage_suite || fail=1 ;;
    lints) stage_lints || fail=1 ;;
    self-test) stage_self_test || fail=1 ;;
    *) echo "usage: $0 [text|red|green|docs|suite|lints|self-test]..."; exit 2 ;;
  esac
done
if [ -d "$GATE_DIR" ] && [ "${KEEP_GATE_DIR:-0}" != 1 ]; then
  git -C "$ROOT" worktree remove --force "$GATE_DIR"
fi
[ "$fail" = 0 ] && echo "RESULT: PASS" || echo "RESULT: FAIL"
exit "$fail"
