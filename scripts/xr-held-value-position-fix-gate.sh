#!/usr/bin/env bash
# scripts/xr-held-value-position-fix-gate.sh -- gate for design/FIX_xr_held_value_position.md
# (a `--held` value that is neither `none` nor an `@` list is named by its
# position, "`--held` value <k> (not echoed)", never quoted).
#
# It extracts the FIX's blocks (each "**Block `<id>`**" line followed by a
# ```diff fence) and its RED table (section 4), and runs, on a clean tree at
# the FIX's base (the branch that holds the FIX document, before the build):
#   apply  every block applies alone on the base (`git apply --check`); then all
#          blocks applied in document order, and on that tree:
#          `trace-quote-check.py`, `trace-runs-check.py`, `cargo fmt --all --check`
#          (0 new misses each); then reverted.
#   red    the two test-only blocks (H-tests, H-update) on the base code: every
#          RED table row's printed command is run as printed; a row marked FAIL
#          must fail and its output must hold the row's "base output holds" text;
#          a row marked PASS must pass; each run must match exactly one test.
#          Then reverted.
#   green  every block applied: every row's printed command passes, one test each.
#          Then reverted.
#   suite  every block applied: the whole workspace suite
#          (`cargo nextest run --locked --workspace --all-targets --all-features
#          --no-fail-fast -j 8`) runs once to a file; 0 failed. Then reverted.
#   built  on the build branch (blocks already applied): every row passes.
# No argument runs `apply red green`; `suite` is asked for by name.
#
# Does NOT cover: the rest of CI (clippy, rustdoc, doc tests, vendor freshness,
# code-docs-check, Windows, macOS, regtest: the build's gate runs them); the
# toolkit manual delta (section 8, another repo, applied by its own PR and CI
# with the doc-flag-lint mutation self-test) and the `ci/toolkit-manual.rev`
# bump; the mutation gate on the build head; the whole-diff review; the
# refugium-wallet pin bump; whether any prose (spec, rustdoc, manual) is right.
# It reads the RED table's printed commands, not the prose around them. The
# case table of section 3 is covered only through the rows it names.
#
# Usage: scripts/xr-held-value-position-fix-gate.sh [apply|red|green|suite|built ...]
#   env XR_GATE_LOG=<dir>  logs and extracted blocks (default
#                          target/xr-held-position-gate, inside the repo)
#   env XR_GATE_BREAK=1    self-test: break row held_position_one_bad_value's
#                          expected position in the extracted H-tests block; the
#                          `green` stage must then FAIL.

set -u
cd "$(dirname "$0")/.." || exit 2
export PATH="$HOME/.cargo/bin:$PATH"
FIX=design/FIX_xr_held_value_position.md
LOG="${XR_GATE_LOG:-target/xr-held-position-gate}"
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
blocks = re.findall(r"^\*\*Block `(H-[a-z]+)`\*\*[^\n]*\n\n```diff\n(.*?)^```$", t, re.M | re.S)
ids = [b[0] for b in blocks]
want = ["H-spec", "H-code", "H-tests", "H-update", "H-trace", "H-wording", "H-followups"]
if ids != want:
    print("FAIL: blocks found", ids, "want", want); sys.exit(1)
for i, body in blocks:
    if brk and i == "H-tests":
        old = '    named(&on_n(&["--held", "zq7x"]), 1, &["zq7x"]);'
        assert body.count("+" + old) == 1, "break target not found"
        body = body.replace("+" + old, "+" + old.replace("]), 1,", "]), 9,"), 1)
        print("XR_GATE_BREAK: held_position_one_bad_value expects position 9")
    open(f"{log}/blocks/{i}.diff", "w").write(body)
# RED table: | n | `row` | `command` | FAIL/PASS | "base output holds" or — | PASS |
sec = t[t.index("## 4. RED rows"):t.index("## 5. ")]
rows = []
for line in sec.splitlines():
    m = re.match(r'^\| (\d+) \| `([a-z0-9_]+)` \| `([^`]+)` \| (FAIL|PASS) \| (?:"([^"]+)"|—) \| PASS \|', line)
    if m:
        n, row, cmd, base, holds = m.groups()
        if f"/::{row}$/" not in cmd:
            print("FAIL: row", row, "command does not name it:", cmd); sys.exit(1)
        rows.append(dict(n=int(n), row=row, cmd=cmd, base=base, holds=holds or ""))
if [r["n"] for r in rows] != list(range(1, len(rows) + 1)) or not rows:
    print("FAIL: RED table rows not numbered 1..n:", [r["n"] for r in rows]); sys.exit(1)
json.dump(rows, open(f"{log}/rows.json", "w"))
print(f"extracted {len(blocks)} blocks, {len(rows)} RED rows "
      f"({sum(r['base'] == 'FAIL' for r in rows)} FAIL on the base, "
      f"{sum(r['base'] == 'PASS' for r in rows)} PASS)")
PY

has() { case " $stages " in *" $1 "*) return 0;; esac; return 1; }
blk() { echo "$LOG/blocks/$1.diff"; }
GA=-C1
ORDER=(H-spec H-code H-tests H-update H-trace H-wording H-followups)
TESTS=(H-tests H-update)
applied=()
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

# run_rows <stage> <mode: base|pass>
run_rows() {
  local stage=$1 mode=$2
  python3 -I - "$LOG" "$stage" "$mode" <<'PY'
import json, subprocess, sys
log, stage, mode = sys.argv[1:4]
rows = json.load(open(f"{log}/rows.json"))
bad = 0
for r in rows:
    p = subprocess.run(["bash", "-c", r["cmd"]], capture_output=True, text=True)
    text = p.stdout + p.stderr
    open(f"{log}/{stage}-row{r['n']}.log", "w").write(text)
    ran = "1 test run:" in text
    want_pass = (mode == "pass") or r["base"] == "PASS"
    ok = ran and ((p.returncode == 0) == want_pass)
    why = ""
    if not ran:
        why = "did not match exactly one test"
    elif not want_pass and r["holds"] and r["holds"] not in text:
        ok = False
        why = f"failed, but not for the stated reason (output lacks {r['holds']!r})"
    elif not ok:
        why = "passed" if p.returncode == 0 else "failed"
        why += " but was expected to " + ("pass" if want_pass else "fail")
    print(f"{stage} row {r['n']:>2} {r['row']}: {'ok' if ok else 'BAD: ' + why}"
          f" ({'pass' if p.returncode == 0 else 'fail'})")
    bad += not ok
sys.exit(1 if bad else 0)
PY
}

if has apply; then
  need_clean apply
  for b in "${ORDER[@]}"; do
    git apply $GA --check "$(blk "$b")" && echo "apply: $b applies alone" || { echo "FAIL apply: $b"; fail=1; }
  done
  for b in "${ORDER[@]}"; do apply_blk "$b" || { echo "FAIL apply: $b in order"; fail=1; break; }; done
  python3 scripts/trace-quote-check.py 2>&1 | tail -1 | tee "$LOG/quote.log"
  grep -q "0 new" "$LOG/quote.log" || { echo "FAIL: trace-quote-check"; fail=1; }
  python3 scripts/trace-runs-check.py 2>&1 | tail -3 | tee "$LOG/runs.log" | cut -c1-200
  grep -q "misses: 0 new" "$LOG/runs.log" || { echo "FAIL: trace-runs-check"; fail=1; }
  cargo fmt --all --check > "$LOG/fmt.log" 2>&1 && echo "apply: cargo fmt clean" || { echo "FAIL: cargo fmt"; head -20 "$LOG/fmt.log"; fail=1; }
  revert_all
fi

if has red; then
  need_clean red
  for b in "${TESTS[@]}"; do apply_blk "$b" || { echo "FAIL red: $b"; fail=1; }; done
  run_rows red base || fail=1
  revert_all
fi

if has green; then
  need_clean green
  for b in "${ORDER[@]}"; do apply_blk "$b" || { echo "FAIL green: $b"; fail=1; }; done
  run_rows green pass || fail=1
  revert_all
fi

if has suite; then
  need_clean suite
  for b in "${ORDER[@]}"; do apply_blk "$b" || { echo "FAIL suite: $b"; fail=1; }; done
  cargo nextest run --locked --workspace --all-targets --all-features --no-fail-fast -j 8 > "$LOG/suite.log" 2>&1
  grep -E "^ +Summary" "$LOG/suite.log"
  if grep -E "^ +Summary" "$LOG/suite.log" | grep -q " passed" && ! grep -E "^ +Summary" "$LOG/suite.log" | grep -q " failed" && ! grep -qE "^ +FAIL " "$LOG/suite.log"; then
    echo "suite: no test failed"
  else
    echo "FAIL: suite"; grep -E "^ +FAIL " "$LOG/suite.log" | sort -u | head; fail=1
  fi
  revert_all
fi

if has built; then
  need_clean_built() { :; }
  run_rows built pass || fail=1
fi

if [ "$fail" -eq 0 ]; then echo "GATE: PASS ($stages)"; else echo "GATE: FAIL ($stages)"; fi
exit "$fail"
