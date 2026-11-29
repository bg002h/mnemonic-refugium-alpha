#!/usr/bin/env bash
# scripts/w14s2-s2-spec-gate.sh -- run the rows that spec section 16 (W-14
# stage 2 S2: unlock order) prints, against a built `mr`.
#
# What it does: reads section 16 of design/SPEC_refugium_mr1.md (from its
# "## 16." heading to the next "## " heading), takes every fenced block whose
# lines start "fixture: NAME = VALUE" or "row: NAME", replaces each fixture
# name in a row's `cmd:` words (whole words, and the KEY after an `@i=`) by
# its value split on spaces (fixtures may name fixtures), runs `mr` with those
# words (no shell, empty stdin) and checks `exit:`, `stderr-has:` /
# `stdout-has:` (a whole line, exact), `stderr-lacks-part:` /
# `stdout-lacks-part:` (no line holds the text); a row's word `{empty}` is
# an empty argument and `{sp}` inside a word is a space. The value of a check is the text after "<key>: " (one space), so
# leading spaces of a line are kept. Printed commands: every `mr current …`
# command a check's expected text prints in backticks with a placeholder
# (MR1_CARD, HEIGHT, TIME, LEAD) must be run by some `current` row, its
# words equal to the row's expanded words with MR1_CARD matching one or more
# `mr1…` words and HEIGHT, TIME and LEAD one word each; a printed command no
# row runs fails the gate in every mode.
#
# Modes:
#   (default)    today's expectation: every `today: red` row must FAIL its
#                checks and every `today: green` row must PASS. Exit 0 iff so.
#   --built      after the build: every row must PASS. Exit 0 iff so.
#   --self-test  plants broken inputs into a copy of the section (one green
#                row's expected line changed, one red row given today's real
#                stderr-lacks instead, one green row's stdout-lacks-part made
#                a text today's stdout holds) and checks the default mode then
#                exits 1 for each plant; exit 0 iff all three are caught.
#
# What it does NOT cover: the typed row (`w14s2s2_current_answer_boundary`,
# a mr-codec test, not an `mr` run); the unrowed points §16 names (item 5's
# warning with no remedy clause, item 4's endings (b) and (c), S16); `member` and
# `export`; the printed-command check has no row to check since W103 dropped
# `--heir-seats` (no row's text prints a `mr current` command with a
# placeholder, so its code is kept but no plant exercises it); a printed
# command with no placeholder, or printed by `mr` but not in a check's text
# (the `mr address --epoch <n>` advice that texts print is run by the rows
# `w14s2s2_boundary_advice_address_runs`, `w14s2s2_current_advice_address_runs`
# and `w14s2s2_boundary_skip_advice_address_runs`, with the epoch typed in by
# hand; the gate does not check that a text's epoch is the one a row runs); whether
# a red row's text is the
# only line added (only presence is checked); stdout/stderr order and
# position, and the order of lines among themselves; that a red row fails
# today for the reason it names (any failing check makes it red); TRACE,
# trace-runs-rows.txt, the toolkit manual and the rest of CI. It does not
# build `mr`: run `cargo build --locked -p mr-cli` first, or set MR.
#
# usage: bash scripts/w14s2-s2-spec-gate.sh [--built|--self-test] [SPEC]
set -euo pipefail
root=$(git -C "$(dirname "$0")" rev-parse --show-toplevel)
mode=today
case "${1:-}" in
  --built) mode=built; shift ;;
  --self-test) mode=self; shift ;;
esac
spec=${1:-$root/design/SPEC_refugium_mr1.md}
mr=${MR:-$root/target/debug/mr}
[ -x "$mr" ] || { echo "gate: no mr binary at $mr (cargo build --locked -p mr-cli)"; exit 2; }
py=$(mktemp -d)
trap 'rm -rf "$py"' EXIT
cat > "$py/gate.py" <<'PY'
import re, subprocess, sys

def section(text):
    m = re.search(r"^## 16\. .*?(?=^## |\Z)", text, re.S | re.M)
    if not m:
        sys.exit("gate: no section 16 in the spec")
    return m.group(0)

def blocks(sec):
    return re.findall(r"^```text\n(.*?)^```", sec, re.S | re.M)

def parse(sec):
    fx, rows = {}, []
    for b in blocks(sec):
        lines = b.splitlines()
        if lines and lines[0].startswith("fixture: "):
            for l in lines:
                k, v = l[len("fixture: "):].split(" = ", 1)
                fx[k] = v
        elif lines and lines[0].startswith("row: "):
            r = {"checks": []}
            for l in lines:
                k, v = l.split(": ", 1)
                if k in ("row", "today", "cmd", "exit"):
                    r[k] = v
                else:
                    r["checks"].append((k, v))
            rows.append(r)
    return fx, rows

def expand(words, fx, depth=0):
    out = []
    for w in words:
        m = re.match(r"^(@\d+=)(.*)$", w)
        pre, name = (m.group(1), m.group(2)) if m else ("", w)
        if name in fx:
            sub = expand(fx[name].split(" "), fx, depth + 1)
            if pre:
                assert len(sub) == 1, w
                out.append(pre + sub[0])
            else:
                out.extend(sub)
        else:
            out.append(w)
    return out

def decode(w):
    # A row writes an empty word as {empty} and a space inside a word as {sp}.
    return "" if w == "{empty}" else w.replace("{sp}", " ")

def check(mr, r, fx):
    argv = [mr] + [decode(w) for w in expand(r["cmd"].split(" "), fx)]
    p = subprocess.run(argv, input=b"", capture_output=True)
    so = p.stdout.decode().split("\n")
    se = p.stderr.decode().split("\n")
    fails = []
    if str(p.returncode) != r["exit"]:
        fails.append("exit %d, want %s" % (p.returncode, r["exit"]))
    for k, v in r["checks"]:
        if k == "stderr-has" and v not in se: fails.append("stderr lacks: " + v)
        elif k == "stdout-has" and v not in so: fails.append("stdout lacks: " + v)
        elif k == "stderr-lacks-part" and any(v in l for l in se): fails.append("stderr holds: " + v)
        elif k == "stdout-lacks-part" and any(v in l for l in so): fails.append("stdout holds: " + v)
        elif k not in ("stderr-has", "stdout-has", "stderr-lacks-part", "stdout-lacks-part"): fails.append("unknown check " + k)
    return fails

PLACE = ("MR1_CARD", "HEIGHT", "TIME", "LEAD")

def runs(tmpl, argv):
    # tmpl: printed words after "mr"; argv: a row's expanded words.
    if not tmpl:
        return not argv
    w = tmpl[0]
    if w == "MR1_CARD":
        n = 0
        while n < len(argv) and argv[n].startswith("mr1"):
            n += 1
            if runs(tmpl[1:], argv[n:]):
                return True
        return False
    if not argv:
        return False
    if w in PLACE[1:] or w == argv[0]:
        return runs(tmpl[1:], argv[1:])
    return False

def printed(rows, fx):
    bad = 0
    for r in rows:
        for k, v in r["checks"]:
            if not k.endswith("-has"):
                continue
            for c in re.findall(r"`mr (current [^`]*)`", v):
                tmpl = c.split(" ")
                if not any(w in PLACE for w in tmpl):
                    continue
                who = [q["row"] for q in rows if runs(tmpl, expand(q["cmd"].split(" "), fx))]
                ok = bool(who)
                bad += not ok
                print("%s printed by %s: `mr %s` run by %s" % ("OK  " if ok else "FAIL", r["row"], c, ", ".join(who) or "no row"))
    return bad

def main():
    mode, spec, mr = sys.argv[1:4]
    fx, rows = parse(section(open(spec, encoding="utf-8").read()))
    if not rows:
        sys.exit("gate: no rows")
    bad = printed(rows, fx)
    for r in rows:
        fails = check(mr, r, fx)
        want_pass = mode == "built" or r["today"] == "green"
        ok = (not fails) == want_pass
        bad += not ok
        print("%s %s (today %s): %s%s" % ("OK  " if ok else "FAIL", r["row"], r["today"],
              "pass" if not fails else "fails", "" if not fails else " [" + "; ".join(fails) + "]"))
    print("gate: %d rows, %d fixtures, %d not as expected (mode %s)" % (len(rows), len(fx), bad, mode))
    sys.exit(1 if bad else 0)

main()
PY
run() { python3 -I "$py/gate.py" "$1" "$2" "$mr"; }
if [ "$mode" != self ]; then
  run "$mode" "$spec"
  exit $?
fi
# self-test: three plants, each must make the default mode exit 1.
caught=0
p1="$py/plant1.md"
sed 's|^stdout-has:       spending path 1: @0 (alice) alone, 82 days after each deposit$|stdout-has:       spending path 1: @0 (alice) alone, 83 days after each deposit|' "$spec" > "$p1"
cmp -s "$spec" "$p1" && { echo "self-test: plant 1 changed nothing"; exit 1; }
if run today "$p1" > "$py/o1" 2>&1; then echo "self-test: plant 1 (broken green row) NOT caught"; else echo "self-test: plant 1 (broken green row) caught"; caught=$((caught+1)); fi
grep '^FAIL' "$py/o1" || true
p2="$py/plant2.md"
sed '0,/^stderr-has: warning: refuge 0: spending path 4 opens before/s||stderr-lacks-part: warning: refuge 0: spending path 4 opens before|' "$spec" > "$p2"
cmp -s "$spec" "$p2" && { echo "self-test: plant 2 changed nothing"; exit 1; }
if run today "$p2" > "$py/o2" 2>&1; then echo "self-test: plant 2 (red row made to pass today) NOT caught"; else echo "self-test: plant 2 (red row made to pass today) caught"; caught=$((caught+1)); fi
grep '^FAIL' "$py/o2" || true
p3="$py/plant3.md"
sed 's|^stdout-lacks-part: passed its boundary$|stdout-lacks-part: slot 0: epoch 0|' "$spec" > "$p3"
cmp -s "$spec" "$p3" && { echo "self-test: plant 3 changed nothing"; exit 1; }
if run today "$p3" > "$py/o3" 2>&1; then echo "self-test: plant 3 (green stdout-lacks-part made false) NOT caught"; else echo "self-test: plant 3 (green stdout-lacks-part made false) caught"; caught=$((caught+1)); fi
grep '^FAIL' "$py/o3" || true
echo "self-test: $caught of 3 plants caught"
[ "$caught" -eq 3 ]
