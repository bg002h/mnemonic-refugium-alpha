#!/usr/bin/env bash
# scripts/xr-lost-bound-fix-gate.sh -- gate for design/FIX_xr_lost_bound.md
# (item A: AT38's smallest signing set without building every subset; item
# B: AT48's <letters> walked lazily, at most 4,096 sets, cut past 9).
#
# It extracts the FIX's blocks (each "**Block `<id>`**" line followed by a
# ```diff fence) and its RED table (section 4), and runs, on a clean tree at
# the FIX's base (the branch that holds the FIX document, before the build):
#   apply  the blocks apply in document order (A-spec, A-code, A-tests,
#          A-trace, B-spec, B-code, B-tests, B-trace), item A's alone on the
#          base; on the tree with every block: `trace-quote-check.py`,
#          `trace-runs-check.py`, `cargo fmt --all --check`; then reverted.
#   red    the tests blocks alone (A-tests, B-tests) on the base code: every
#          RED table row's printed command is run as printed; a row marked
#          FAIL must fail (its output holds the row's "base output holds"
#          text) and a row marked PASS must pass; each run must match
#          exactly one test. Then reverted.
#   aonly  item A's code with both tests blocks (A-spec, A-code, A-tests,
#          B-tests): every row's command is run; a row of item A must pass,
#          a row of item B must give its "with A only" column (PASS, or FAIL
#          holding the base text). Then reverted.
#   green  every block: every row's printed command passes, one test each.
#          Then reverted.
#   built  on the build branch (blocks already applied, no revert): in a
#          scratch copy of HEAD (a temporary index, the working tree is not
#          touched) the eight blocks reverse-apply one at a time in reverse
#          document order (B-trace ... A-spec), each must apply (one `git
#          apply -R` over all eight cannot work: it cannot reverse A-tests,
#          which creates a file, together with B-tests, which edits it); a
#          block that does not is the FAIL, named. Then every row passes.
# No argument runs `apply red aonly green`.
#
# Every row's printed command starts `ulimit -v 6000000;` (the brief's memory
# cap: the base's runaway subset lists must die there, not take the
# machine). The test binary is built first, without the cap (rustc aborts
# under it), by `cargo nextest run --locked -p mr-cli --no-run`.
#
# Does NOT cover: the rest of CI (clippy, rustdoc, doc tests, the whole
# nextest suite, vendor freshness, code-docs-check, Windows, macOS, regtest:
# the build's gate runs them; section 6 of the FIX pastes one whole-suite
# run); the toolkit manual delta (section 8, another repo, applied by its
# own PR and CI with the doc-flag-lint mutation self-test) and the
# `ci/toolkit-manual.rev` bump; the mutation gate on the build head; the
# whole-diff review; whether any prose (spec, rustdoc, manual) is right;
# the applies-after-`fix/xr-codec-refusals` check (section 0 of the FIX
# pastes it, run by hand); the plants of section 4 (run by hand); the two
# FOLLOWUPS entries of section 9 (not blocks, not extracted). It reads
# the RED table's printed commands, not the prose around them. Its 60 s
# rows are wall-clock bounds: on a loaded machine a GREEN row can only get
# slower, so a GREEN under load is a GREEN.
#
# Usage: scripts/xr-lost-bound-fix-gate.sh [apply|red|aonly|green|built ...]
#   env XR_GATE_LOG=<dir>  logs and extracted blocks (default
#                          target/xr-lost-bound-gate, inside the repo)
#   env XR_GATE_BREAK=1    self-test: break row fj3_at48_letters_nine_in_full's
#                          expected text in the extracted B-tests block; the
#                          `red` and `green` stages must then FAIL.

set -u
cd "$(dirname "$0")/.." || exit 2
export PATH="$HOME/.cargo/bin:$PATH"
FIX=design/FIX_xr_lost_bound.md
LOG="${XR_GATE_LOG:-target/xr-lost-bound-gate}"
mkdir -p "$LOG/blocks"
stages="${*:-apply red aonly green}"
fail=0
ORDER="A-spec A-code A-tests A-trace B-spec B-code B-tests B-trace"
echo "cargo: $(cargo --version)"
case "$(cargo --version)" in "cargo 1.85.0 "*) ;; *) echo "FAIL: cargo is not the 1.85.0 pin"; exit 2;; esac
[ -f "$FIX" ] || { echo "FAIL: $FIX not found"; exit 2; }

# ---------------------------------------------------------------- extraction
python3 -I - "$FIX" "$LOG" "${XR_GATE_BREAK:-0}" "$ORDER" <<'PY' || exit 2
import re, sys, json
fix, log, brk, order = sys.argv[1], sys.argv[2], sys.argv[3] == "1", sys.argv[4].split()
t = open(fix, encoding="utf-8").read()
blocks = re.findall(r"^\*\*Block `([A-Z]-[a-z]+)`\*\*[^\n]*\n\n```diff\n(.*?)^```$", t, re.M | re.S)
ids = [b[0] for b in blocks]
if ids != order:
    print("FAIL: blocks found", ids, "want", order); sys.exit(1)
for i, body in blocks:
    if brk and i == "B-tests":
        old = "+        \"you cannot sweep shape 0 now with the seeds you hold. With B or C or D or E or F or G or H or I or J as well"
        assert body.count(old) == 1, "break target not found"
        body = body.replace(old, old.replace("or I or J as well", "or I or K as well"))
        print("XR_GATE_BREAK: B-tests block's nine-set text broken")
    open(f"{log}/blocks/{i}.diff", "w").write(body)
# RED table: | n | item | `row` | `command` | base | `holds` or — | with A only | with the FIX |
sec = t[t.index("## 4. RED rows"):t.index("## 5. ")]
rows = []
for line in sec.splitlines():
    m = re.match(r"^\| (\d+) \| ([AB]) \| `([a-z0-9_]+)` \| `([^`]+)` \| (FAIL|PASS) \| (?:`([^`]+)`|—) \| (FAIL|PASS) \| PASS \|", line)
    if m:
        n, item, row, cmd, base, holds, aonly = m.groups()
        if f"/::{row}$/" not in cmd or not cmd.startswith("ulimit -v 6000000; "):
            print("FAIL: row", row, "command does not name it under the cap:", cmd); sys.exit(1)
        rows.append(dict(n=int(n), item=item, row=row, cmd=cmd, base=base, holds=holds or "", aonly=aonly))
if [r["n"] for r in rows] != list(range(1, len(rows) + 1)) or not rows:
    print("FAIL: RED table rows not numbered 1..n:", [r["n"] for r in rows]); sys.exit(1)
json.dump(rows, open(f"{log}/rows.json", "w"))
print(f"extracted {len(blocks)} blocks, {len(rows)} RED rows "
      f"({sum(r['base'] == 'FAIL' for r in rows)} FAIL on the base, "
      f"{sum(r['base'] == 'PASS' for r in rows)} PASS)")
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
build() {
  cargo nextest run --locked -p mr-cli --no-run > "$LOG/$1-build.log" 2>&1 || { echo "FAIL build (see $LOG/$1-build.log)"; fail=1; }
}

# run_rows <stage> <mode: base|aonly|pass>
run_rows() {
  python3 -I - "$LOG" "$1" "$2" <<'PY'
import json, subprocess, sys, re
log, stage, mode = sys.argv[1:4]
rows = json.load(open(f"{log}/rows.json"))
bad = 0
for r in rows:
    p = subprocess.run(["bash", "-c", r["cmd"]], capture_output=True, text=True)
    out = p.stdout + p.stderr
    open(f"{log}/{stage}-{r['row']}.log", "w").write(out)
    m = re.search(r"Summary \[[^\]]*\] (\d+) tests? run: (\d+) passed", out)
    ran = int(m.group(1)) if m else -1
    passed = p.returncode == 0
    want = {"pass": "PASS", "base": r["base"], "aonly": r["aonly"]}[mode]
    why = ""
    if ran != 1:
        why = f"matched {ran} tests, not 1"
    elif want == "PASS" and not passed:
        why = "failed"
    elif want == "FAIL" and passed:
        why = "passed (this row must fail here)"
    elif want == "FAIL" and r["holds"] not in out:
        why = f"failed, but its output lacks {r['holds']!r}"
    t = re.search(r"(?:PASS|FAIL|SIGABRT|SIGKILL|ABORT)[^\[]*\[ *([0-9.]+)s\]", out)
    print(f"{'ok  ' if not why else 'FAIL'} {stage} row {r['n']} {r['item']} {r['row']}: "
          f"{'FAIL' if not passed else 'PASS'} [{t.group(1) if t else '?'}s] (want {want}){' -- ' + why if why else ''}")
    bad += bool(why)
sys.exit(1 if bad else 0)
PY
}

if has apply; then
  need_clean apply
  echo "== apply: item A's blocks alone on the base"
  for b in A-spec A-code A-tests A-trace; do
    git apply --check "$(blk "$b")" && echo "ok   $b applies alone" || { echo "FAIL $b does not apply alone"; fail=1; }
  done
  echo "== apply: in document order"
  for b in $ORDER; do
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
  for b in A-tests B-tests; do apply_blk "$b" || { echo "FAIL $b"; fail=1; }; done
  build red
  run_rows red base || fail=1
  revert_all
fi

if has aonly; then
  need_clean aonly
  echo "== aonly: item A's code with both tests blocks"
  for b in A-spec A-code A-tests B-tests; do apply_blk "$b" || { echo "FAIL $b"; fail=1; }; done
  build aonly
  run_rows aonly aonly || fail=1
  revert_all
fi

if has green; then
  need_clean green
  echo "== green: every block"
  for b in $ORDER; do apply_blk "$b" || { echo "FAIL $b"; fail=1; }; done
  build green
  run_rows green pass || fail=1
  revert_all
fi

if has built; then
  echo "== built: the blocks are in the tree"
  idx="$LOG/built-index"
  rm -f "$idx"
  if GIT_INDEX_FILE="$idx" git read-tree HEAD; then
    rev=""
    for b in $ORDER; do rev="$b $rev"; done
    for b in $rev; do
      if GIT_INDEX_FILE="$idx" git apply -R --cached "$(blk "$b")" 2> "$LOG/built-$b.err"; then
        echo "ok   $b reverse-applies on HEAD"
      else
        echo "FAIL $b does not reverse-apply on HEAD: the block is not in the tree as written (see $LOG/built-$b.err)"; fail=1
      fi
    done
  else
    echo "FAIL could not read HEAD into a scratch index"; fail=1
  fi
  rm -f "$idx"
  build built
  run_rows built pass || fail=1
fi

trap - EXIT
revert_all
if [ "$fail" -ne 0 ]; then echo "GATE: FAIL"; exit 1; fi
echo "GATE: PASS ($stages)"
