#!/usr/bin/env bash
# scripts/xr-current-chain-fix-gate.sh -- gate for design/FIX_xr_current_chain.md
# (printed `mr current` commands carry the set's other cards; xhigh review
# s5 I-1 + s6 I-3, with s6 M-2).
#
# The FIX document marks its executable content with HTML comments, each
# right before a fenced block:
#   <!-- gate:diff tests -->  a ```diff block of the new rows (git apply)
#   <!-- gate:diff code -->   a ```diff block of the code delta (git apply)
#   <!-- gate:old FILE -->    a ```text block: an old text of FILE, found
#   <!-- gate:new FILE -->    exactly once at the base, then the ```text new
#                             text that replaces it. FILE is repo-relative,
#                             or `toolkit:PATH` for the toolkit at MANUAL_REV.
#   <!-- gate:red ID -->      a ```sh block: one RED row's command
#   <!-- gate:expect ID -->   a ```text block: lines the RED run prints
#
# Stages (no argument runs text, red, green; `suite` and `self-test` by name):
#   text   every old text is found exactly once in its file at FIX_BASE (the
#          manual at MANUAL_REV); each replacement leaves its new text once.
#   red    a scratch worktree at FIX_BASE (GATE_DIR, its own target/); the
#          tests blocks applied; each RED command run as printed must exit
#          non-zero and print every expected line.
#   green  the code blocks and the mr text deltas applied too; each RED
#          command must exit 0 with "1 passed"; then
#          `python3 scripts/trace-quote-check.py` and
#          `python3 scripts/trace-runs-check.py` on the applied tree.
#   suite  on the applied tree: `cargo nextest run --locked --workspace -j 8
#          --no-fail-fast`, `cargo fmt --check`, `cargo clippy --locked
#          --all-targets -- -D warnings`; the failing tests must be exactly
#          the FIX's "Tests that change" list (none, at fe4e09b8).
#   self-test  runs `red` on a copy of the FIX whose first expected line is
#          altered, and passes only when that run FAILS.
#
# Does NOT cover: the toolkit manual edit itself (only that each old manual
# text exists at MANUAL_REV; the toolkit's own CI, its doc-flag-lint mutation
# self-test and the ci/toolkit-manual.rev bump are the build's); option B of
# STOP P-1 (the FIX's text is option A); the doc, Windows, macOS, regtest and
# mutation CI jobs; the whole-diff review; refugium-wallet's pin of mr-codec;
# whether the expected lines are the right product behaviour (review's).
#
# env: FIX (default design/FIX_xr_current_chain.md), FIX_BASE (fe4e09b8…),
#      GATE_DIR (default /scratch/cache/wt-xr4-gate), GATE_LOG_DIR (default
#      /scratch/cache/xr4-gate-logs), TOOLKIT_REPO (default
#      /scratch/code/shibboleth/mnemonic-toolkit), MANUAL_REV (3982c148…).
# Exit 0 = every stage run passed; 1 = a check failed; 2 = usage.
set -euo pipefail
ROOT="$(git rev-parse --show-toplevel)"
FIX="${FIX:-$ROOT/design/FIX_xr_current_chain.md}"
FIX_BASE="${FIX_BASE:-fe4e09b8fb08da7f902b0bb88944c34a12882e0b}"
GATE_DIR="${GATE_DIR:-/scratch/cache/wt-xr4-gate}"
GATE_LOG_DIR="${GATE_LOG_DIR:-/scratch/cache/xr4-gate-logs}"
TOOLKIT_REPO="${TOOLKIT_REPO:-/scratch/code/shibboleth/mnemonic-toolkit}"
MANUAL_REV="${MANUAL_REV:-3982c148842dc6be3a48be9f6be1e7d6bc432865}"
export PATH="$HOME/.cargo/bin:$PATH"
mkdir -p "$GATE_LOG_DIR"
EX="$GATE_LOG_DIR/extract"

# Extract the marked blocks into $EX: diff-tests.patch, diff-code.patch,
# text-N.{file,old,new}, red-ID.sh, expect-ID.txt.
extract() {
  rm -rf "$EX"
  mkdir -p "$EX"
  python3 -I - "$FIX" "$EX" <<'PY'
import re, sys, pathlib
fix, out = sys.argv[1], pathlib.Path(sys.argv[2])
lines = pathlib.Path(fix).read_text().split("\n")
i, n, tag, texts = 0, len(lines), None, 0
blocks = {"tests": [], "code": []}
pending_old = None
while i < n:
    m = re.match(r"^<!-- gate:(diff|old|new|red|expect) (\S+) -->$", lines[i])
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
        elif kind == "old":
            pending_old = (arg, body)
        elif kind == "new":
            assert pending_old and pending_old[0] == arg, f"new without old: {arg}"
            texts += 1
            (out / f"text-{texts:02d}.file").write_text(arg)
            (out / f"text-{texts:02d}.old").write_text(pending_old[1])
            (out / f"text-{texts:02d}.new").write_text(body)
            pending_old = None
        elif kind == "red":
            (out / f"red-{arg}.sh").write_text(body + "\n")
        elif kind == "expect":
            (out / f"expect-{arg}.txt").write_text(body + "\n")
        tag = None
        i = j + 1
        continue
    i += 1
assert pending_old is None, "old without new"
for k, v in blocks.items():
    (out / f"diff-{k}.patch").write_text("".join(v))
print(f"extracted: {texts} text pairs, {len(blocks['tests'])} tests diff blocks, "
      f"{len(blocks['code'])} code diff blocks, "
      f"{len(list(out.glob('red-*.sh')))} RED rows")
PY
}

# Replace each old text by its new one, in the tree at $1 (mr files only),
# checking each old is found exactly once and each new is left.
apply_texts() {
  python3 -I - "$EX" "$1" <<'PY'
import sys, pathlib
ex, tree = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
bad = 0
for f in sorted(ex.glob("text-*.file")):
    stem = f.with_suffix("")
    target = f.read_text()
    if target.startswith("toolkit:"):
        continue
    old = stem.with_suffix(".old").read_text()
    new = stem.with_suffix(".new").read_text()
    p = tree / target
    s = p.read_text()
    if s.count(old) != 1:
        print(f"FAIL {stem.name}: old text found {s.count(old)} times in {target}"); bad = 1; continue
    s = s.replace(old, new)
    p.write_text(s)
    print(f"ok   {stem.name}: {target}")
sys.exit(bad)
PY
}

stage_text() {
  echo "== text: every old text once at the base, the manual's at MANUAL_REV"
  extract
  local ok=1 t f old
  for t in "$EX"/text-*.file; do
    f="$(cat "$t")"; old="${t%.file}.old"
    if [[ "$f" == toolkit:* ]]; then
      git -C "$TOOLKIT_REPO" show "$MANUAL_REV:${f#toolkit:}" > "$GATE_LOG_DIR/manual.md"
      python3 -I -c 'import sys; s=open(sys.argv[1]).read(); o=open(sys.argv[2]).read(); c=s.count(o); print(("ok  " if c==1 else "FAIL")+" "+sys.argv[3]+": "+str(c)); sys.exit(c!=1)' \
        "$GATE_LOG_DIR/manual.md" "$old" "$(basename "${t%.file}") $f" || ok=0
    else
      git -C "$ROOT" show "$FIX_BASE:$f" > "$GATE_LOG_DIR/base-file"
      python3 -I -c 'import sys; s=open(sys.argv[1]).read(); o=open(sys.argv[2]).read(); c=s.count(o); print(("ok  " if c==1 else "FAIL")+" "+sys.argv[3]+": "+str(c)); sys.exit(c!=1)' \
        "$GATE_LOG_DIR/base-file" "$old" "$(basename "${t%.file}") $f" || ok=0
    fi
  done
  [[ $ok == 1 ]] || { echo "text: FAIL"; return 1; }
  echo "text: PASS"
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

# Run every RED command in $GATE_DIR; $1 = red (must fail, print expected)
# or green (must pass, "1 passed").
run_rows() {
  local want="$1" ok=1 r id log
  for r in "$EX"/red-*.sh; do
    id="$(basename "$r" .sh)"; id="${id#red-}"
    log="$GATE_LOG_DIR/$want-$id.log"
    echo "-- $want $id: $(cat "$r")"
    if (cd "$GATE_DIR" && CARGO_TARGET_DIR="$GATE_DIR/target" bash "$r") > "$log" 2>&1; then
      rc=0
    else
      rc=$?
    fi
    if [[ $want == red ]]; then
      [[ $rc != 0 ]] || { echo "FAIL $id: exit 0 on the base"; ok=0; continue; }
      while IFS= read -r line; do
        [[ -z "$line" ]] && continue
        grep -qF -- "$line" "$log" || { echo "FAIL $id: missing: $line"; ok=0; }
      done < "$EX/expect-$id.txt"
      grep -E '^\s+(left|right):' "$log" | sed 's/^/   /' || true
    else
      [[ $rc == 0 ]] && grep -q "1 passed" "$log" || { echo "FAIL $id: not green (exit $rc)"; ok=0; continue; }
      grep -E '^\s+PASS' "$log" | sed 's/^/   /'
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
  echo "red: PASS (every row RED for its stated reason)"
}

stage_green() {
  echo "== green: code blocks and mr text deltas applied, each row run again"
  git -C "$GATE_DIR" apply --whitespace=nowarn "$EX/diff-code.patch"
  apply_texts "$GATE_DIR"
  run_rows green || { echo "green: FAIL"; return 1; }
  (cd "$GATE_DIR" && python3 scripts/trace-quote-check.py) > "$GATE_LOG_DIR/quote.log" 2>&1 \
    || { tail -5 "$GATE_LOG_DIR/quote.log"; echo "green: FAIL (trace-quote-check)"; return 1; }
  (cd "$GATE_DIR" && python3 scripts/trace-runs-check.py) > "$GATE_LOG_DIR/runs.log" 2>&1 \
    || { tail -5 "$GATE_LOG_DIR/runs.log"; echo "green: FAIL (trace-runs-check)"; return 1; }
  tail -1 "$GATE_LOG_DIR/quote.log"; tail -1 "$GATE_LOG_DIR/runs.log"
  echo "green: PASS"
}

stage_suite() {
  echo "== suite: full workspace on the applied tree"
  local log="$GATE_LOG_DIR/suite.log"
  (cd "$GATE_DIR" && CARGO_TARGET_DIR="$GATE_DIR/target" cargo nextest run --locked --workspace -j 8 --no-fail-fast) > "$log" 2>&1 || true
  grep -E '^\s+Summary' "$log"
  grep -E '^\s+FAIL' "$log" | sed -E 's/.*\) //' | sort -u > "$GATE_LOG_DIR/suite-fails.txt" || true
  python3 -I - "$FIX" "$GATE_LOG_DIR/suite-fails.txt" <<'PY' || return 1
import re, sys
doc = open(sys.argv[1]).read()
sec = doc.split("## 6. Tests that change", 1)[1].split("\n## ", 1)[0]
listed = set(re.findall(r"`([a-z0-9_]+::[a-z0-9_]+)`", sec))
fails = {l.split()[-1] for l in open(sys.argv[2]).read().split("\n") if l.strip()}
print(f"failing: {len(fails)}, listed: {len(listed)}")
for t in sorted(fails - listed): print(f"FAIL unlisted failure: {t}")
for t in sorted(listed - fails): print(f"FAIL listed but passing: {t}")
sys.exit(1 if fails != listed else 0)
PY
  (cd "$GATE_DIR" && cargo fmt --check) > "$GATE_LOG_DIR/fmt.log" 2>&1 || { echo "suite: FAIL (fmt)"; return 1; }
  (cd "$GATE_DIR" && CARGO_TARGET_DIR="$GATE_DIR/target" cargo clippy --locked --all-targets -- -D warnings) > "$GATE_LOG_DIR/clippy.log" 2>&1 \
    || { tail -20 "$GATE_LOG_DIR/clippy.log"; echo "suite: FAIL (clippy)"; return 1; }
  echo "suite: PASS"
}

stage_self_test() {
  echo "== self-test: a broken expected line must turn red stage FAIL"
  local copy="$GATE_LOG_DIR/FIX-broken.md"
  python3 -I - "$FIX" "$copy" <<'PY'
import re, sys
s = open(sys.argv[1]).read()
m = re.search(r"<!-- gate:expect \S+ -->\n```text\n", s)
assert m, "no expect block"
s = s[:m.end()] + "THIS LINE IS NOT PRINTED " + s[m.end():]
open(sys.argv[2], "w").write(s)
PY
  if FIX="$copy" bash "$0" red > "$GATE_LOG_DIR/self-test.log" 2>&1; then
    echo "self-test: FAIL (the broken row passed)"; return 1
  fi
  grep -E "FAIL .*missing: THIS LINE IS NOT PRINTED" "$GATE_LOG_DIR/self-test.log"
  echo "self-test: PASS (the gate went red on the broken row)"
}

case "${1:-all}" in
  all) stage_text; stage_red; stage_green ;;
  text) stage_text ;;
  red) stage_red ;;
  green) extract; stage_green ;;
  suite) stage_suite ;;
  self-test) stage_self_test ;;
  *) echo "usage: $0 [all|text|red|green|suite|self-test]" >&2; exit 2 ;;
esac
