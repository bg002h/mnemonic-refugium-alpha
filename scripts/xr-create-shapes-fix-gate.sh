#!/usr/bin/env bash
# scripts/xr-create-shapes-fix-gate.sh -- gate for design/FIX_xr_create_shapes.md
# (`create`'s shapes numbering, re-mint sheet, block warning and two printed
# remedies; xhigh review pass 2, s14 C-1, I-1, I-2 and s11 I-1, I-2, with the
# first-card form of C-1 (Q1) and two lines of s11 I-2's class).
#
# The FIX document marks its executable content with HTML comments, each
# right before a fenced block:
#   <!-- gate:diff tests -->   a ```diff block of the new rows (git apply)
#   <!-- gate:diff code -->    a ```diff block of the code delta (git apply)
#   <!-- gate:old FILE -->     a ```text block: an old text of FILE, then
#   <!-- gate:new FILE -->     the ```text new text that replaces it. Pairs
#                              apply in document order, each old found
#                              exactly once in FILE as the earlier pairs
#                              left it. FILE is repo-relative, or
#                              `toolkit:PATH` (the toolkit at MANUAL_REV).
#   <!-- gate:replace FILE N --> a ```text old, then <!-- gate:with FILE -->
#                              a ```text new: every one of exactly N
#                              occurrences replaced (a re-expect).
#   <!-- gate:append FILE -->  a ```text block appended at FILE's end.
#   <!-- gate:red ID -->       a ```sh block: one RED row's command
#   <!-- gate:expect ID -->    a ```text block: lines the RED run prints
#
# Stages (no argument runs text, red, green; the others by name):
#   text   every old text (and replace count) holds at FIX_BASE, applied in
#          document order (the manual's at MANUAL_REV); each new text is left.
#   red    a scratch worktree at FIX_BASE (GATE_DIR, its own target/); the
#          tests blocks applied; each RED command run as printed must exit
#          non-zero and print every expected line.
#   green  the code blocks and the mr text deltas applied too; each RED
#          command must exit 0 with "1 passed"; then
#          `python3 scripts/trace-quote-check.py` and
#          `python3 scripts/trace-runs-check.py` on the applied tree.
#   heads  the tests and code blocks `git apply --check` on FIX_BASE merged
#          with each branch of HEADS, plus the code blocks of
#          `fix/xr-codec-refusals`' FIX (the hunks the builder meets after
#          merging master); merge conflicts outside crates/ are ignored.
#   suite  on the applied tree (run green first): `cargo nextest run --locked
#          --workspace -j JOBS --no-fail-fast`, `cargo fmt --check`, `cargo
#          clippy --locked --all-targets -- -D warnings`, after `cargo clean
#          -p mr-cli` (so the version stamp is this tree's); no test may fail,
#          and every test section 6 names must have run and passed.
#   self-test  runs `red` on a copy of the FIX whose first expected line is
#          altered, and passes only when that run FAILS.
#
# Does NOT cover: the toolkit manual edit itself (only that each old manual
# text exists once at MANUAL_REV and its new text replaces it; the toolkit's
# own CI, its doc-flag-lint mutation self-test and the ci/toolkit-manual.rev
# bump are the build's); the doc, Windows, macOS, regtest and mutation CI
# jobs; `cargo test --doc`, rustdoc and vendor freshness; the whole-diff
# review; refugium-wallet's pin of mr-codec and whether the wallet ever
# writes a `--shapes` file the new refusal meets; whether the expected lines
# and the wordings are the right product behaviour (review's, and the FIX's
# STOP list); that each section 6 test fails WITHOUT its re-expect (the FIX
# pastes that run, it is not rerun here); and the heads stage checks only that the blocks apply, not
# that the merged tree builds or passes.
#
# env: FIX (default design/FIX_xr_create_shapes.md), FIX_BASE (e5f1e816…),
#      GATE_DIR (default /scratch/cache/wt-xr-create-shapes-gate),
#      GATE_LOG_DIR (default /scratch/cache/xr-create-shapes-gate-logs),
#      TOOLKIT_REPO (default /scratch/code/shibboleth/mnemonic-toolkit),
#      MANUAL_REV (3982c148…), HEADS (default origin/master),
#      CODEC_FIX_REF (default origin/fix/xr-codec-refusals), JOBS (6).
# Exit 0 = every stage run passed; 1 = a check failed; 2 = usage.
set -euo pipefail
ROOT="$(git rev-parse --show-toplevel)"
FIX="${FIX:-$ROOT/design/FIX_xr_create_shapes.md}"
FIX_BASE="${FIX_BASE:-e5f1e816c69ce3460037918294f4d2d55fb901ab}"
GATE_DIR="${GATE_DIR:-/scratch/cache/wt-xr-create-shapes-gate}"
GATE_LOG_DIR="${GATE_LOG_DIR:-/scratch/cache/xr-create-shapes-gate-logs}"
TOOLKIT_REPO="${TOOLKIT_REPO:-/scratch/code/shibboleth/mnemonic-toolkit}"
MANUAL_REV="${MANUAL_REV:-3982c148842dc6be3a48be9f6be1e7d6bc432865}"
HEADS="${HEADS:-origin/master}"
CODEC_FIX_REF="${CODEC_FIX_REF:-origin/fix/xr-codec-refusals}"
JOBS="${JOBS:-6}"
export PATH="$HOME/.cargo/bin:$PATH"
mkdir -p "$GATE_LOG_DIR"
EX="$GATE_LOG_DIR/extract"
case "$(cargo --version)" in "cargo 1.85.0 "*) ;; *) echo "FAIL: cargo is not the 1.85.0 pin"; exit 2;; esac

# Extract the marked blocks into $EX: diff-tests.patch, diff-code.patch,
# text-NN.{kind,file,old,new[,count]}, red-ID.sh, expect-ID.txt.
extract() {
  rm -rf "$EX"
  mkdir -p "$EX"
  python3 -I - "$FIX" "$EX" <<'PY'
import re, sys, pathlib
fix, out = sys.argv[1], pathlib.Path(sys.argv[2])
lines = pathlib.Path(fix).read_text().split("\n")
i, n, tag = 0, len(lines), None
blocks = {"tests": [], "code": []}
texts = 0
pending = None
def emit(kind, f, old, new, count=None):
    global texts
    texts += 1
    s = out / f"text-{texts:02d}"
    s.with_suffix(".kind").write_text(kind)
    s.with_suffix(".file").write_text(f)
    s.with_suffix(".old").write_text(old)
    s.with_suffix(".new").write_text(new)
    if count is not None:
        s.with_suffix(".count").write_text(str(count))
while i < n:
    m = re.match(r"^<!-- gate:(diff|old|new|replace|with|append|red|expect) (\S+)(?: (\d+))? -->$", lines[i])
    if m:
        tag = (m.group(1), m.group(2), m.group(3))
        i += 1
        continue
    if lines[i].startswith("```") and tag:
        j = i + 1
        while not lines[j].startswith("```"):
            j += 1
        body = "\n".join(lines[i + 1:j])
        kind, arg, num = tag
        if kind == "diff":
            blocks[arg].append(body + "\n")
        elif kind in ("old", "replace"):
            assert pending is None, f"two olds in a row at line {i}"
            pending = (kind, arg, body, num)
        elif kind in ("new", "with"):
            assert pending and pending[1] == arg, f"{kind} without its old: {arg}"
            assert (kind == "new") == (pending[0] == "old"), f"{kind} after {pending[0]}"
            emit(pending[0], arg, pending[2], body, pending[3])
            pending = None
        elif kind == "append":
            emit("append", arg, "", body + "\n")
        elif kind == "red":
            (out / f"red-{arg}.sh").write_text(body + "\n")
        elif kind == "expect":
            (out / f"expect-{arg}.txt").write_text(body + "\n")
        tag = None
        i = j + 1
        continue
    i += 1
assert pending is None, "old without new"
for k, v in blocks.items():
    (out / f"diff-{k}.patch").write_text("".join(v))
reds = sorted(p.stem[4:] for p in out.glob("red-*.sh"))
exps = sorted(p.stem[7:] for p in out.glob("expect-*.txt"))
assert reds == exps, f"RED rows without expected lines: {set(reds) ^ set(exps)}"
print(f"extracted: {texts} text deltas, {len(blocks['tests'])} tests diff blocks, "
      f"{len(blocks['code'])} code diff blocks, {len(reds)} RED rows")
PY
}

# Apply every text delta in document order to the files under $1 (mr) and
# $2 (the toolkit's, or "" to skip them); each old must hold as stated.
apply_texts() {
  python3 -I - "$EX" "$1" "${2:-}" <<'PY'
import sys, pathlib
ex, tree, tk = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2]), sys.argv[3]
bad = 0
for k in sorted(ex.glob("text-*.kind")):
    stem = k.with_suffix("")
    kind, target = k.read_text(), stem.with_suffix(".file").read_text()
    old, new = stem.with_suffix(".old").read_text(), stem.with_suffix(".new").read_text()
    if target.startswith("toolkit:"):
        if not tk:
            continue
        p = pathlib.Path(tk) / target[len("toolkit:"):]
    else:
        p = tree / target
    s = p.read_text()
    if kind == "append":
        s = s + new if s.endswith("\n") else s + "\n" + new
    else:
        want = int(stem.with_suffix(".count").read_text()) if kind == "replace" else 1
        c = s.count(old)
        if c != want:
            print(f"FAIL {stem.name}: old text found {c} times in {target}, want {want}"); bad = 1; continue
        s = s.replace(old, new)
        if new not in s:
            print(f"FAIL {stem.name}: new text not left in {target}"); bad = 1; continue
    p.write_text(s)
    print(f"ok   {stem.name}: {kind} {target}")
sys.exit(bad)
PY
}

stage_text() {
  echo "== text: every text delta holds in order at the base (the manual's at MANUAL_REV)"
  extract
  local scratch="$GATE_LOG_DIR/text-tree" f
  rm -rf "$scratch"; mkdir -p "$scratch/mr" "$scratch/tk"
  for t in "$EX"/text-*.file; do
    f="$(cat "$t")"
    if [[ "$f" == toolkit:* ]]; then
      mkdir -p "$scratch/tk/$(dirname "${f#toolkit:}")"
      git -C "$TOOLKIT_REPO" show "$MANUAL_REV:${f#toolkit:}" > "$scratch/tk/${f#toolkit:}"
    else
      mkdir -p "$scratch/mr/$(dirname "$f")"
      git -C "$ROOT" show "$FIX_BASE:$f" > "$scratch/mr/$f"
    fi
  done
  apply_texts "$scratch/mr" "$scratch/tk" || { echo "text: FAIL"; return 1; }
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
  local want="$1" ok=1 r id log rc
  for r in "$EX"/red-*.sh; do
    id="$(basename "$r" .sh)"; id="${id#red-}"
    log="$GATE_LOG_DIR/$want-$id.log"
    echo "-- $want $id: $(cat "$r")"
    if (cd "$GATE_DIR" && CARGO_TARGET_DIR="$GATE_DIR/target" bash "$r") > "$log" 2>&1; then
      rc=0
    else
      rc=$?
    fi
    grep -E '^\s+Summary' "$log" | sed 's/^/   /' || true
    if [[ $want == red ]]; then
      [[ $rc != 0 ]] || { echo "FAIL $id: exit 0 on the base"; ok=0; continue; }
      grep -q "1 test run: 0 passed, 1 failed" "$log" || { echo "FAIL $id: not one failing test (exit $rc)"; ok=0; continue; }
      while IFS= read -r line; do
        [[ -z "$line" ]] && continue
        grep -qF -- "$line" "$log" && echo "   holds: $line" || { echo "FAIL $id: missing: $line"; ok=0; }
      done < "$EX/expect-$id.txt"
    else
      [[ $rc == 0 ]] && grep -q "1 test run: 1 passed" "$log" || { echo "FAIL $id: not green (exit $rc)"; ok=0; continue; }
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
  apply_texts "$GATE_DIR" "" || { echo "green: FAIL (text deltas)"; return 1; }
  run_rows green || { echo "green: FAIL"; return 1; }
  (cd "$GATE_DIR" && python3 scripts/trace-quote-check.py) > "$GATE_LOG_DIR/quote.log" 2>&1 \
    || { tail -8 "$GATE_LOG_DIR/quote.log"; echo "green: FAIL (trace-quote-check)"; return 1; }
  (cd "$GATE_DIR" && python3 scripts/trace-runs-check.py) > "$GATE_LOG_DIR/runs.log" 2>&1 \
    || { tail -8 "$GATE_LOG_DIR/runs.log"; echo "green: FAIL (trace-runs-check)"; return 1; }
  tail -1 "$GATE_LOG_DIR/quote.log"; tail -1 "$GATE_LOG_DIR/runs.log"
  echo "green: PASS"
}

stage_heads() {
  echo "== heads: the blocks apply on FIX_BASE merged with $HEADS and $CODEC_FIX_REF's code blocks"
  extract
  local d="$GATE_LOG_DIR/heads-tree" ok=1 h
  if [[ -d "$d" ]]; then
    git -C "$d" merge --abort 2>/dev/null || true
    git -C "$d" reset -q --hard "$FIX_BASE"; git -C "$d" clean -qfd
  else
    git -C "$ROOT" worktree add -q --detach "$d" "$FIX_BASE"
  fi
  for h in $HEADS; do
    git -C "$d" rev-parse --verify -q "$h^{commit}" > /dev/null || { echo "FAIL: no ref $h"; ok=0; continue; }
    git -C "$d" -c user.name=gate -c user.email=gate@localhost merge -q --no-edit "$h" > /dev/null 2>&1 || true
    if git -C "$d" diff --name-only --diff-filter=U | grep -q '^crates/'; then
      echo "FAIL: merging $h conflicts in crates/"; ok=0
    fi
  done
  git -C "$ROOT" show "$CODEC_FIX_REF:design/FIX_xr_codec_refusals.md" > "$GATE_LOG_DIR/codec-fix.md"
  python3 -I - "$GATE_LOG_DIR/codec-fix.md" "$GATE_LOG_DIR/codec-code.patch" <<'PY'
import re, sys
t = open(sys.argv[1]).read()
b = re.findall(r"^\*\*Block `([A-Z]-code)`\*\*[^\n]*\n\n```diff\n(.*?)^```$", t, re.M | re.S)
open(sys.argv[2], "w").write("".join(x[1] for x in b))
print(f"codec-refusals code blocks: {[x[0] for x in b]}")
PY
  git -C "$d" apply --whitespace=nowarn "$GATE_LOG_DIR/codec-code.patch" || { echo "FAIL: codec-refusals code blocks"; ok=0; }
  git -C "$d" apply --check --whitespace=nowarn "$EX/diff-code.patch" && echo "ok   code blocks apply" || { echo "FAIL: code blocks"; ok=0; }
  git -C "$d" apply --check --whitespace=nowarn "$EX/diff-tests.patch" && echo "ok   tests blocks apply" || { echo "FAIL: tests blocks"; ok=0; }
  [[ $ok == 1 ]] || { echo "heads: FAIL"; return 1; }
  echo "heads: PASS"
}

stage_suite() {
  echo "== suite: full workspace on the applied tree"
  local log="$GATE_LOG_DIR/suite.log"
  (cd "$GATE_DIR" && CARGO_TARGET_DIR="$GATE_DIR/target" cargo clean -p mr-cli) > /dev/null 2>&1
  (cd "$GATE_DIR" && CARGO_TARGET_DIR="$GATE_DIR/target" cargo nextest run --locked --workspace -j "$JOBS" --no-fail-fast) > "$log" 2>&1 || true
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
  (cd "$GATE_DIR" && CARGO_TARGET_DIR="$GATE_DIR/target" cargo clippy --locked --all-targets -- -D warnings) > "$GATE_LOG_DIR/clippy.log" 2>&1 \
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
    heads) stage_heads || rc=1 ;;
    suite) stage_suite || rc=1 ;;
    self-test) stage_self_test || rc=1 ;;
    *) echo "usage: $0 [text|red|green|heads|suite|self-test ...]" >&2; exit 2 ;;
  esac
  [[ $rc == 0 ]] || break
done
exit $rc
