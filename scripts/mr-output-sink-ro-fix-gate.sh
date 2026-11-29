#!/usr/bin/env bash
# scripts/mr-output-sink-ro-fix-gate.sh -- gate for design/FIX_mr_output_sink_read_only.md
# (mr exits 1 with "mr: cannot write the output: <e>" when stdout cannot be
# written: opened read-only or with access mode 3).
#
# The FIX document marks its executable content with HTML comments, each
# right before a fenced block:
#   <!-- gate:diff tests -->      a ```diff block of the new rows (git apply)
#   <!-- gate:diff code -->       a ```diff block of the code delta and the TRACE row
#   <!-- gate:diff changed -->    a ```diff block of a changed existing row (several,
#                                 applied in order, after the code)
#   <!-- gate:red ID -->          a ```sh block: one RED row's command
#   <!-- gate:expect ID -->       a ```text block: lines the RED run prints
#   <!-- gate:guard ID -->        a ```sh block: a guard row's command; it must
#                                 PASS on the base (tests applied) and after the fix
#   <!-- gate:plant ID ROW -->    a ```diff block applied to the FIXED src/out.rs; ROW
#                                 (a test name) must then FAIL
#   <!-- gate:cases -->           a ```sh block: the case-table script (arg 1: the mr binary)
#   <!-- gate:cases-base -->      a ```text block: its output on the base build
#   <!-- gate:cases-fixed -->     a ```text block: its output on the fixed build
#
# Stages (no argument runs text, red, green, plants, suite, lints):
#   text   the blocks apply, in order, at FIX_BASE (a scratch worktree, GATE_DIR).
#   red    the tests blocks applied; each RED command run as printed must exit
#          non-zero, fail exactly one test and print every expected line; each
#          guard command must pass; the case script's output on this (base)
#          build must equal the cases-base block.
#   green  the code blocks applied too (changed blocks not yet); each RED and
#          guard command must exit 0 with "1 passed"; the case script's output
#          equals the cases-fixed block; the two TRACE checks pass.
#   plants each plant applied to the fixed out.rs, its ROW must fail; the tree is
#          restored after each.
#   suite  the whole mr-cli suite: (a) tests + code, no changed block: exactly the
#          tests section 6 lists as "fails under the code alone" fail; (b) the
#          changed blocks applied: no test fails.
#   lints  the FIX and this script copied into the applied tree: `ci/code-docs-check.sh`,
#          `cargo doc` as CI runs it (RUSTDOCFLAGS=-D warnings), `cargo fmt --all
#          --check`, `cargo clippy --locked --all-targets -- -D warnings`.
#   self-test  runs `red` on a copy of the FIX whose first expected line is
#          altered, and passes only when that run FAILS.
#
# Does NOT cover: macOS, Windows and musl builds (CI on the PR shows them; the
# FIX section 13 lists what each must show); the toolkit manual (no delta; the
# FIX quotes the sentence, it is not rerun here); the other CI jobs (doc-flag
# lint, mutation self-tests, regtest, vendor freshness); `cargo test --doc`;
# the whole-diff review; whether the wording is the right product behaviour
# (ruled by the architect, not decided here); a heads stage (whether the blocks
# apply after later master commits is the builder's merge).
#
# env: FIX (default design/FIX_mr_output_sink_read_only.md), FIX_BASE
#      (e11223395d9302a7e0d79ddd10da53360b10ac3b), GATE_DIR (default
#      /scratch/cache/wt-mr-ro-gate), GATE_LOG_DIR (default
#      /scratch/cache/mr-ro-gate-logs), TARGET_DIR (default GATE_DIR/target),
#      JOBS (8).
# Exit 0 = every stage run passed; 1 = a check failed; 2 = usage.
set -euo pipefail
ROOT="$(git rev-parse --show-toplevel)"
SELF="$ROOT/scripts/mr-output-sink-ro-fix-gate.sh"
FIX="${FIX:-$ROOT/design/FIX_mr_output_sink_read_only.md}"
FIX_BASE="${FIX_BASE:-e11223395d9302a7e0d79ddd10da53360b10ac3b}"
GATE_DIR="${GATE_DIR:-/scratch/cache/wt-mr-ro-gate}"
GATE_LOG_DIR="${GATE_LOG_DIR:-/scratch/cache/mr-ro-gate-logs}"
TARGET_DIR="${TARGET_DIR:-$GATE_DIR/target}"
JOBS="${JOBS:-8}"
export PATH="$HOME/.cargo/bin:$PATH"
mkdir -p "$GATE_LOG_DIR"
EX="$GATE_LOG_DIR/extract"
case "$(cargo --version)" in "cargo 1.85.0 "*) ;; *) echo "FAIL: cargo is not the 1.85.0 pin"; exit 2;; esac

extract() {
  mkdir -p "$EX"
  find "$EX" -mindepth 1 -delete
  python3 -I - "$FIX" "$EX" <<'PY'
import re, sys, pathlib
fix, out = sys.argv[1], pathlib.Path(sys.argv[2])
lines = pathlib.Path(fix).read_text().split("\n")
i, n, tag = 0, len(lines), None
diffs = {"tests": [], "code": [], "changed": []}
nplant = 0
while i < n:
    m = re.match(r"^<!-- gate:(diff|red|expect|guard|plant|cases|cases-base|cases-fixed)(?: (\S+))?(?: (\S+))? -->$", lines[i])
    if m:
        tag = m.groups()
        i += 1
        continue
    if lines[i].startswith("```") and tag:
        j = i + 1
        while not lines[j].startswith("```"):
            j += 1
        body = "\n".join(lines[i + 1:j]) + "\n"
        kind, a, b = tag
        if kind == "diff":
            diffs[a].append(body)
        elif kind == "red":
            (out / f"red-{a}.sh").write_text(body)
        elif kind == "guard":
            (out / f"guard-{a}.sh").write_text(body)
        elif kind == "expect":
            (out / f"expect-{a}.txt").write_text(body)
        elif kind == "plant":
            (out / f"plant-{a}.diff").write_text(body)
            (out / f"plant-{a}.row").write_text(b + "\n")
            nplant += 1
        else:
            (out / f"{kind}.txt").write_text(body)
        tag = None
        i = j + 1
        continue
    i += 1
for k, v in diffs.items():
    (out / f"diff-{k}.patch").write_text("".join(v))
    for idx, b in enumerate(v):
        (out / f"diff-{k}-{idx}.patch").write_text(b)
reds = sorted(p.stem[4:] for p in out.glob("red-*.sh"))
exps = sorted(p.stem[7:] for p in out.glob("expect-*.txt"))
assert reds == exps, f"RED rows without expected lines: {set(reds) ^ set(exps)}"
for need in ("cases.txt", "cases-base.txt", "cases-fixed.txt"):
    assert (out / need).exists(), f"no {need}"
print(f"extracted: {len(diffs['tests'])} tests, {len(diffs['code'])} code, {len(diffs['changed'])} changed diff blocks, "
      f"{len(reds)} RED rows, {len(list(out.glob('guard-*.sh')))} guard rows, {nplant} plants")
PY
}

fresh_tree() {
  if [[ -d "$GATE_DIR" ]]; then
    git -C "$GATE_DIR" checkout -q --detach "$FIX_BASE"
    git -C "$GATE_DIR" reset -q --hard "$FIX_BASE"
    git -C "$GATE_DIR" clean -qfd -e target
  else
    git -C "$ROOT" worktree add -q --detach "$GATE_DIR" "$FIX_BASE"
  fi
}

apply_blocks() { # kind...
  local k
  for k in "$@"; do
    [[ -s "$EX/diff-$k.patch" ]] || continue
    local idx=0
    while [[ -f "$EX/diff-$k-$idx.patch" ]]; do
      git -C "$GATE_DIR" apply --whitespace=nowarn "$EX/diff-$k-$idx.patch" || { echo "FAIL: $k block $idx does not apply"; return 1; }
      idx=$((idx + 1))
    done
  done
}

stage_text() {
  echo "== text: the tests, code and changed blocks apply, in order, at the base"
  extract
  fresh_tree
  apply_blocks tests code changed || { echo "text: FAIL"; return 1; }
  echo "text: PASS"
}

build_mr() { (cd "$GATE_DIR" && CARGO_TARGET_DIR="$TARGET_DIR" cargo build --locked -p mr-cli -j "$JOBS") > "$GATE_LOG_DIR/build.log" 2>&1; }

check_cases() { # base|fixed
  local want="$1" out
  build_mr
  out="$GATE_LOG_DIR/cases-$want.out"
  bash "$EX/cases.txt" "$TARGET_DIR/debug/mr" > "$out" 2>&1 || true
  # Trailing blanks are not compared (a line ending in "| " is a code with no stderr line).
  sed -i 's/[ \t]*$//' "$out"
  sed 's/[ \t]*$//' "$EX/cases-$want.txt" > "$EX/cases-$want.cmp"
  if diff -u "$EX/cases-$want.cmp" "$out" > "$GATE_LOG_DIR/cases-$want.diff"; then
    echo "   cases ($want): the case table holds ($(wc -l < "$out") lines)"
  else
    cat "$GATE_LOG_DIR/cases-$want.diff"; echo "FAIL: case table ($want) differs"; return 1
  fi
}

# Run every RED and guard command in $GATE_DIR; $1 = red or green.
run_rows() {
  local want="$1" ok=1 r id log rc kind
  for r in "$EX"/red-*.sh "$EX"/guard-*.sh; do
    id="$(basename "$r" .sh)"; kind="${id%%-*}"; id="${id#*-}"
    log="$GATE_LOG_DIR/$want-$kind-$id.log"
    echo "-- $want $kind $id: $(cat "$r")"
    if (cd "$GATE_DIR" && CARGO_TARGET_DIR="$TARGET_DIR" bash "$r") > "$log" 2>&1; then rc=0; else rc=$?; fi
    grep -E '^\s+Summary' "$log" | sed 's/^/   /' || true
    if [[ $want == red && $kind == red ]]; then
      [[ $rc != 0 ]] || { echo "FAIL $id: exit 0 on the base"; ok=0; continue; }
      grep -q "1 test run: 0 passed, 1 failed" "$log" || { echo "FAIL $id: not one failing test (exit $rc)"; ok=0; continue; }
      while IFS= read -r line; do
        [[ -z "$line" ]] && continue
        if grep -qF -- "$line" "$log"; then echo "   holds: $line"; else echo "FAIL $id: missing: $line"; ok=0; fi
      done < "$EX/expect-$id.txt"
    else
      if [[ $rc == 0 ]] && grep -q "1 test run: 1 passed" "$log"; then :; else echo "FAIL $kind $id: not green (exit $rc)"; ok=0; fi
    fi
  done
  [[ $ok == 1 ]]
}

stage_red() {
  echo "== red: tests blocks applied at the base, each RED row run as printed"
  extract
  fresh_tree
  apply_blocks tests || return 1
  run_rows red || { echo "red: FAIL"; return 1; }
  check_cases base || { echo "red: FAIL"; return 1; }
  echo "red: PASS (every RED row red for its stated reason, every guard row green, the base case table holds)"
}

stage_green() {
  echo "== green: code blocks applied, each row run again"
  [[ -d "$EX" ]] || extract
  apply_blocks code || return 1
  run_rows green || { echo "green: FAIL"; return 1; }
  check_cases fixed || { echo "green: FAIL"; return 1; }
  (cd "$GATE_DIR" && python3 scripts/trace-quote-check.py) > "$GATE_LOG_DIR/quote.log" 2>&1 \
    || { tail -8 "$GATE_LOG_DIR/quote.log"; echo "green: FAIL (trace-quote-check)"; return 1; }
  (cd "$GATE_DIR" && python3 scripts/trace-runs-check.py) > "$GATE_LOG_DIR/runs.log" 2>&1 \
    || { tail -8 "$GATE_LOG_DIR/runs.log"; echo "green: FAIL (trace-runs-check)"; return 1; }
  tail -1 "$GATE_LOG_DIR/quote.log" | cut -c1-200; tail -1 "$GATE_LOG_DIR/runs.log" | cut -c1-200
  echo "green: PASS"
}

stage_plants() {
  echo "== plants: each planted fault must fail its row"
  extract
  fresh_tree
  apply_blocks tests code || return 1
  local ok=1 p id row log rc fixed="$GATE_LOG_DIR/out.fixed.rs"
  cp "$GATE_DIR/crates/mr-cli/src/out.rs" "$fixed"
  for p in "$EX"/plant-*.diff; do
    id="$(basename "$p" .diff)"; id="${id#plant-}"; row="$(cat "$EX/plant-$id.row")"
    cp "$fixed" "$GATE_DIR/crates/mr-cli/src/out.rs"
    git -C "$GATE_DIR" apply --whitespace=nowarn "$p" || { echo "FAIL plant $id does not apply"; ok=0; continue; }
    log="$GATE_LOG_DIR/plant-$id.log"
    if (cd "$GATE_DIR" && CARGO_TARGET_DIR="$TARGET_DIR" cargo nextest run --locked -j "$JOBS" -E "test(/(^|::)$row\$/)") > "$log" 2>&1; then rc=0; else rc=$?; fi
    if [[ $rc != 0 ]] && grep -q "1 test run: 0 passed, 1 failed" "$log"; then
      echo "   plant $id: $row FAILS ($(grep -E 'left:|right:' "$log" | head -2 | tr -s ' ' | tr '\n' ' '))"
    else
      echo "FAIL plant $id: $row did not fail (exit $rc)"; ok=0
    fi
  done
  cp "$fixed" "$GATE_DIR/crates/mr-cli/src/out.rs"
  [[ $ok == 1 ]] && echo "plants: PASS" || { echo "plants: FAIL"; return 1; }
}

failing_set() { grep -E '^\s+FAIL \[' "$1" | sed -E 's/^.*\) +//; s/^[^ ]+ +//' | sort -u; }

stage_suite() {
  echo "== suite: the whole mr-cli suite on the applied tree"
  extract
  fresh_tree
  apply_blocks tests code || return 1
  local log="$GATE_LOG_DIR/suite-a.log" want got
  (cd "$GATE_DIR" && CARGO_TARGET_DIR="$TARGET_DIR" cargo nextest run --locked -p mr-cli -j "$JOBS" --no-fail-fast) > "$log" 2>&1 || true
  grep -E '^\s+Summary' "$log"
  # Section 6 lists, as "`NAME` fails under the code alone", the rows that fail here.
  want="$(python3 -I - "$FIX" <<'PY'
import re, sys
doc = open(sys.argv[1]).read()
sec = doc.split("## 6. Tests that change", 1)[1].split("\n## ", 1)[0]
for t in sorted(set(re.findall(r"`([a-z0-9_]+::[a-z0-9_]+)` fails under the code alone", sec))): print(t)
PY
)"
  got="$(failing_set "$log")"
  if [[ "$want" == "$got" && -n "$want" ]]; then echo "   suite (a): exactly the listed rows fail: $(echo $want)"; else
    echo "FAIL suite (a): listed [$(echo $want)] vs failing [$(echo $got)]"; return 1; fi
  # The first changed block alone (the scan lets out.rs name libc): its
  # self-check row then fails, which the second changed block fixes.
  git -C "$GATE_DIR" apply --whitespace=nowarn "$EX/diff-changed-0.patch" || { echo "FAIL: changed block 0 does not apply"; return 1; }
  log="$GATE_LOG_DIR/suite-m.log"
  (cd "$GATE_DIR" && CARGO_TARGET_DIR="$TARGET_DIR" cargo nextest run --locked -p mr-cli -j "$JOBS" --no-fail-fast -E 'test(/m13a_fold_r5::/)') > "$log" 2>&1 || true
  got="$(failing_set "$log")"
  [[ "$got" == "m13a_fold_r5::m13a_fold_r5_single_writer_scan_bites" ]] \
    || { echo "FAIL suite (m): after changed block 0 alone, failing [$(echo $got)]"; return 1; }
  echo "   suite (m): after the first changed block alone only m13a_fold_r5_single_writer_scan_bites fails"
  git -C "$GATE_DIR" apply --whitespace=nowarn "$EX/diff-changed-1.patch" || { echo "FAIL: changed block 1 does not apply"; return 1; }
  log="$GATE_LOG_DIR/suite-b.log"
  (cd "$GATE_DIR" && CARGO_TARGET_DIR="$TARGET_DIR" cargo nextest run --locked -p mr-cli -j "$JOBS" --no-fail-fast) > "$log" 2>&1 || true
  grep -E '^\s+Summary' "$log"
  got="$(failing_set "$log")"
  [[ -z "$got" ]] || { echo "FAIL suite (b): failing: $(echo $got)"; return 1; }
  grep -qE '^\s+Summary .* tests run: [0-9]+ passed, 0 failed' "$log" || grep -qE '^\s+Summary .* tests run: [0-9]+ passed,' "$log" \
    || { echo "FAIL suite (b): no summary"; return 1; }
  echo "suite: PASS"
}

stage_lints() {
  echo "== lints: the cheap CI jobs on the applied tree (FIX and gate copied in)"
  extract
  fresh_tree
  apply_blocks tests code changed || return 1
  mkdir -p "$GATE_DIR/design" "$GATE_DIR/scripts"
  cp "$FIX" "$GATE_DIR/design/FIX_mr_output_sink_read_only.md"
  cp "$SELF" "$GATE_DIR/scripts/mr-output-sink-ro-fix-gate.sh"
  cp "$ROOT/ci/code-docs-exempt.txt" "$GATE_DIR/ci/code-docs-exempt.txt"
  git -C "$GATE_DIR" add -A -- design scripts ci crates > /dev/null 2>&1
  (cd "$GATE_DIR" && bash ci/code-docs-check.sh) > "$GATE_LOG_DIR/code-docs.log" 2>&1 \
    || { tail -8 "$GATE_LOG_DIR/code-docs.log"; echo "lints: FAIL (code-docs-check)"; return 1; }
  tail -1 "$GATE_LOG_DIR/code-docs.log"
  (cd "$GATE_DIR" && RUSTDOCFLAGS="-D warnings" CARGO_TARGET_DIR="$TARGET_DIR" cargo doc --locked --workspace --no-deps --document-private-items --all-features) > "$GATE_LOG_DIR/doc.log" 2>&1 \
    || { tail -12 "$GATE_LOG_DIR/doc.log"; echo "lints: FAIL (cargo doc)"; return 1; }
  echo "   cargo doc (-D warnings): ok"
  (cd "$GATE_DIR" && cargo fmt --all --check) > "$GATE_LOG_DIR/fmt.log" 2>&1 || { head -20 "$GATE_LOG_DIR/fmt.log"; echo "lints: FAIL (fmt)"; return 1; }
  echo "   cargo fmt --all --check: ok"
  (cd "$GATE_DIR" && CARGO_TARGET_DIR="$TARGET_DIR" cargo clippy --locked --all-targets -- -D warnings) > "$GATE_LOG_DIR/clippy.log" 2>&1 \
    || { tail -20 "$GATE_LOG_DIR/clippy.log"; echo "lints: FAIL (clippy)"; return 1; }
  echo "   cargo clippy -D warnings: ok"
  echo "lints: PASS"
}

stage_self_test() {
  echo "== self-test: a broken expected line must turn the red stage FAIL"
  local copy="$GATE_LOG_DIR/FIX-broken.md"
  python3 -I - "$FIX" "$copy" <<'PY'
import re, sys
s = open(sys.argv[1]).read()
m = re.search(r"<!-- gate:expect \S+ -->\n```text\n", s)
assert m, "no expect block"
s = s[:m.end()] + "THIS LINE IS NOT PRINTED " + s[m.end():]
open(sys.argv[2], "w").write(s)
PY
  if FIX="$copy" GATE_LOG_DIR="$GATE_LOG_DIR/self" bash "$0" red > "$GATE_LOG_DIR/self-test.log" 2>&1; then
    echo "self-test: FAIL (the broken row passed)"; return 1
  fi
  grep -E "FAIL .*missing: THIS LINE IS NOT PRINTED" "$GATE_LOG_DIR/self-test.log"
  echo "self-test: PASS (the gate went red on the broken row)"
}

rc=0
for s in ${*:-text red green plants suite lints}; do
  case "$s" in
    text) stage_text || rc=1 ;;
    red) stage_red || rc=1 ;;
    green) stage_green || rc=1 ;;
    plants) stage_plants || rc=1 ;;
    suite) stage_suite || rc=1 ;;
    lints) stage_lints || rc=1 ;;
    self-test) stage_self_test || rc=1 ;;
    *) echo "usage: $0 [text|red|green|plants|suite|lints|self-test ...]" >&2; exit 2 ;;
  esac
  [[ $rc == 0 ]] || break
done
exit $rc
