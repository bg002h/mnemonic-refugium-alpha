#!/usr/bin/env bash
# scripts/xr-capacity-lever-fix-gate.sh -- gate for design/FIX_xr_capacity_lever.md
# (the capacity refusal names `--no-fingerprints` only where the flag run would
# pass the letter checks and, in `upgrade`, §4's seating rule; mr-11).
#
# The FIX document marks its executable content with HTML comments, each
# right before a fenced block:
#   <!-- gate:diff tests -->   a ```diff block of the new rows (git apply)
#   <!-- gate:diff code -->    a ```diff block of the code delta, the spec
#                              sentence and the TRACE row (git apply)
#   <!-- gate:red ID -->       a ```sh block: one RED row's command
#   <!-- gate:expect ID -->    a ```text block: lines the RED run prints
#   <!-- gate:guard ID -->     a ```sh block: a guard row's command; it must
#                              PASS on the base (tests applied) and after the fix
#
# Stages (no argument runs text, red, green; the others by name):
#   text   the tests and code blocks apply, in order, at FIX_BASE.
#   red    a scratch worktree at FIX_BASE (GATE_DIR, its own target/ unless
#          TARGET_DIR is set); the tests blocks applied; each RED command run
#          as printed must exit non-zero, fail exactly one test and print
#          every expected line; each guard command must pass.
#   green  the code blocks applied too; each RED and guard command must exit
#          0 with "1 passed"; then `python3 scripts/trace-quote-check.py`
#          and `python3 scripts/trace-runs-check.py` on the applied tree.
#   suite  on the applied tree (run green first): `cargo nextest run --locked
#          --workspace -j JOBS --no-fail-fast`, `cargo fmt --check`, `cargo
#          clippy --locked --all-targets -- -D warnings`, after `cargo clean
#          -p mr-cli`; no test may fail, and every test section 6 names as
#          changed must have run and passed.
#   self-test  runs `red` on a copy of the FIX whose first expected line is
#          altered, and passes only when that run FAILS.
#
# Does NOT cover: the toolkit manual (this FIX has no manual delta; the
# document shows the grep, it is not rerun here); the doc, Windows, macOS,
# regtest and mutation CI jobs; `cargo test --doc`, rustdoc and vendor
# freshness; the whole-diff review; refugium-wallet's pin of mr-codec; whether
# the wordings are the right product behaviour (review's); the planted-fault
# table of section 7 (the architect's eight plants are pasted from its logs, not
# rerun here); a heads stage (the base is master at the time of writing, so
# whether the blocks apply after later master commits is the builder's merge).
#
# env: FIX (default design/FIX_xr_capacity_lever.md), FIX_BASE (d83ec24c...),
#      GATE_DIR (default /scratch/cache/wt-xr-capacity-lever-gate),
#      GATE_LOG_DIR (default /scratch/cache/xr-capacity-lever-gate-logs),
#      TARGET_DIR (default GATE_DIR/target), JOBS (6).
# Exit 0 = every stage run passed; 1 = a check failed; 2 = usage.
set -euo pipefail
ROOT="$(git rev-parse --show-toplevel)"
FIX="${FIX:-$ROOT/design/FIX_xr_capacity_lever.md}"
FIX_BASE="${FIX_BASE:-d83ec24cd256a23e2faf711d36a1a348ea6425d2}"
GATE_DIR="${GATE_DIR:-/scratch/cache/wt-xr-capacity-lever-gate}"
GATE_LOG_DIR="${GATE_LOG_DIR:-/scratch/cache/xr-capacity-lever-gate-logs}"
TARGET_DIR="${TARGET_DIR:-$GATE_DIR/target}"
JOBS="${JOBS:-6}"
export PATH="$HOME/.cargo/bin:$PATH"
mkdir -p "$GATE_LOG_DIR"
EX="$GATE_LOG_DIR/extract"
case "$(cargo --version)" in "cargo 1.85.0 "*) ;; *) echo "FAIL: cargo is not the 1.85.0 pin"; exit 2;; esac

# Extract the marked blocks into $EX: diff-tests.patch, diff-code.patch,
# red-ID.sh, expect-ID.txt, guard-ID.sh.
extract() {
  mkdir -p "$EX"
  find "$EX" -mindepth 1 -delete
  python3 -I - "$FIX" "$EX" <<'PY'
import re, sys, pathlib
fix, out = sys.argv[1], pathlib.Path(sys.argv[2])
lines = pathlib.Path(fix).read_text().split("\n")
i, n, tag = 0, len(lines), None
blocks = {"tests": [], "code": []}
while i < n:
    m = re.match(r"^<!-- gate:(diff|red|expect|guard) (\S+) -->$", lines[i])
    if m:
        tag = (m.group(1), m.group(2))
        i += 1
        continue
    if lines[i].startswith("```") and tag:
        j = i + 1
        while not lines[j].startswith("```"):
            j += 1
        body = "\n".join(lines[i + 1:j])
        kind, arg = tag
        if kind == "diff":
            blocks[arg].append(body + "\n")
        elif kind == "red":
            (out / f"red-{arg}.sh").write_text(body + "\n")
        elif kind == "guard":
            (out / f"guard-{arg}.sh").write_text(body + "\n")
        elif kind == "expect":
            (out / f"expect-{arg}.txt").write_text(body + "\n")
        tag = None
        i = j + 1
        continue
    i += 1
for k, v in blocks.items():
    (out / f"diff-{k}.patch").write_text("".join(v))
reds = sorted(p.stem[4:] for p in out.glob("red-*.sh"))
exps = sorted(p.stem[7:] for p in out.glob("expect-*.txt"))
guards = sorted(p.stem[6:] for p in out.glob("guard-*.sh"))
assert reds == exps, f"RED rows without expected lines: {set(reds) ^ set(exps)}"
print(f"extracted: {len(blocks['tests'])} tests diff blocks, "
      f"{len(blocks['code'])} code diff blocks, {len(reds)} RED rows, {len(guards)} guard rows")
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

stage_text() {
  echo "== text: the tests and code blocks apply, in order, at the base"
  extract
  fresh_tree
  git -C "$GATE_DIR" apply --whitespace=nowarn "$EX/diff-tests.patch" || { echo "text: FAIL (tests blocks)"; return 1; }
  git -C "$GATE_DIR" apply --whitespace=nowarn "$EX/diff-code.patch" || { echo "text: FAIL (code blocks)"; return 1; }
  echo "text: PASS"
}

# Run every RED and guard command in $GATE_DIR; $1 = red (RED rows must
# fail one test and print the expected lines; guard rows must pass) or green
# (all must pass, "1 passed").
run_rows() {
  local want="$1" ok=1 r id log rc kind
  for r in "$EX"/red-*.sh "$EX"/guard-*.sh; do
    id="$(basename "$r" .sh)"; kind="${id%%-*}"; id="${id#*-}"
    log="$GATE_LOG_DIR/$want-$kind-$id.log"
    echo "-- $want $kind $id: $(cat "$r")"
    if (cd "$GATE_DIR" && CARGO_TARGET_DIR="$TARGET_DIR" bash "$r") > "$log" 2>&1; then
      rc=0
    else
      rc=$?
    fi
    grep -E '^\s+Summary' "$log" | sed 's/^/   /' || true
    if [[ $want == red && $kind == red ]]; then
      [[ $rc != 0 ]] || { echo "FAIL $id: exit 0 on the base"; ok=0; continue; }
      grep -q "1 test run: 0 passed, 1 failed" "$log" || { echo "FAIL $id: not one failing test (exit $rc)"; ok=0; continue; }
      while IFS= read -r line; do
        [[ -z "$line" ]] && continue
        grep -qF -- "$line" "$log" && echo "   holds: $line" || { echo "FAIL $id: missing: $line"; ok=0; }
      done < "$EX/expect-$id.txt"
    else
      [[ $rc == 0 ]] && grep -q "1 test run: 1 passed" "$log" || { echo "FAIL $kind $id: not green (exit $rc)"; ok=0; continue; }
    fi
  done
  [[ $ok == 1 ]]
}

stage_red() {
  echo "== red: tests blocks applied at FIX_BASE, each RED row run as printed"
  extract
  fresh_tree
  git -C "$GATE_DIR" apply --whitespace=nowarn "$EX/diff-tests.patch"
  run_rows red || { echo "red: FAIL"; return 1; }
  echo "red: PASS (every RED row red for its stated reason, every guard row green)"
}

stage_green() {
  echo "== green: code blocks applied, each row run again"
  git -C "$GATE_DIR" apply --whitespace=nowarn "$EX/diff-code.patch"
  run_rows green || { echo "green: FAIL"; return 1; }
  (cd "$GATE_DIR" && python3 scripts/trace-quote-check.py) > "$GATE_LOG_DIR/quote.log" 2>&1 \
    || { tail -8 "$GATE_LOG_DIR/quote.log"; echo "green: FAIL (trace-quote-check)"; return 1; }
  (cd "$GATE_DIR" && python3 scripts/trace-runs-check.py) > "$GATE_LOG_DIR/runs.log" 2>&1 \
    || { tail -8 "$GATE_LOG_DIR/runs.log"; echo "green: FAIL (trace-runs-check)"; return 1; }
  tail -1 "$GATE_LOG_DIR/quote.log"; tail -1 "$GATE_LOG_DIR/runs.log"
  echo "green: PASS"
}

stage_suite() {
  echo "== suite: full workspace on the applied tree"
  local log="$GATE_LOG_DIR/suite.log"
  (cd "$GATE_DIR" && CARGO_TARGET_DIR="$TARGET_DIR" cargo clean -p mr-cli) > /dev/null 2>&1
  (cd "$GATE_DIR" && CARGO_TARGET_DIR="$TARGET_DIR" cargo nextest run --locked --workspace -j "$JOBS" --no-fail-fast) > "$log" 2>&1 || true
  grep -E '^\s+Summary' "$log"
  python3 -I - "$FIX" "$log" <<'PY' || { echo "suite: FAIL"; return 1; }
import re, sys
doc = open(sys.argv[1]).read()
sec = doc.split("## 6. Tests that change", 1)[1].split("\n## ", 1)[0]
listed = set(re.findall(r"`([a-z0-9_]+::[a-z0-9_]+)` fails", sec))
log = open(sys.argv[2]).read()
fails = set(re.findall(r"^\s+FAIL \[.*?\) \S+ (\S+)$", log, re.M))
passed = set(re.findall(r"^\s+PASS \[.*?\) \S+ (\S+)$", log, re.M))
print(f"failing: {len(fails)}; section 6 lists {len(listed)}, of which passed: {len(listed & passed)}")
for t in sorted(fails): print(f"FAIL failing test: {t}")
for t in sorted(listed - passed): print(f"FAIL listed test did not run and pass: {t}")
if not re.search(r"^\s+Summary .* tests run: \d+ passed", log, re.M): print("FAIL no summary line"); sys.exit(1)
sys.exit(1 if fails or (listed - passed) else 0)
PY
  (cd "$GATE_DIR" && cargo fmt --check) > "$GATE_LOG_DIR/fmt.log" 2>&1 || { echo "suite: FAIL (fmt)"; return 1; }
  (cd "$GATE_DIR" && CARGO_TARGET_DIR="$TARGET_DIR" cargo clippy --locked --all-targets -- -D warnings) > "$GATE_LOG_DIR/clippy.log" 2>&1 \
    || { tail -20 "$GATE_LOG_DIR/clippy.log"; echo "suite: FAIL (clippy)"; return 1; }
  echo "suite: PASS"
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
for s in ${*:-text red green}; do
  case "$s" in
    text) stage_text || rc=1 ;;
    red) stage_red || rc=1 ;;
    green) [[ -d "$EX" ]] || extract; stage_green || rc=1 ;;
    suite) stage_suite || rc=1 ;;
    self-test) stage_self_test || rc=1 ;;
    *) echo "usage: $0 [text|red|green|suite|self-test ...]" >&2; exit 2 ;;
  esac
  [[ $rc == 0 ]] || break
done
exit $rc
