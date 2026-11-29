#!/usr/bin/env bash
# scripts/sweep-1122c-fix-gate.sh -- gate for design/FIX_sweep_1122c.md (mr sweep-1122c:
# the heir tests also read every retired card given, errata E100, owner ruling 2026-11-22).
# Author: Claude Opus 5.5 (claude-opus-5-5).
#
# Stages (no argument runs spec code rows trace; `pre` is run by name, on master):
#   pre    the master state (2941f216): every OLD text the FIX replaces is present once
#          (spec S1-1..S1-3, create.rs F1, kits.rs F2 and F3), no NEW text, no E100, no
#          sweep-1122c TRACE section, no CHANGELOG E100 bullet.
#   spec   the spec delta applied: S1-1..S1-3 NEW present once and OLD gone, E100's heading
#          and body once, the CHANGELOG bullet (F4) once, TRACE's sweep-1122c section holding
#          the six row names, each row's Quote in its line.
#   code   F1-F3 applied: create.rs reads live cards then retired ones and skips only a
#          second copy; the old skip and comments gone.
#   rows   crates/mr-cli/tests/sw1122c_items.rs is byte for byte the sidecar
#          design/FIX_sweep_1122c_rows.rs, all.rs lists it, and the seven rows run by exact
#          name with nextest: fails unless 7 run and 7 pass.
#   trace  python3 scripts/trace-quote-check.py and scripts/trace-runs-check.py.
#
# Does NOT cover: the full suite, the doc tests, clippy, fmt, the doc job, vendor freshness,
# the Windows, macOS and regtest CI jobs; the mutants named in FIX section 8 (run by the
# builder); the second-copy skip and the no-epoch skip beyond their unchanged code (no row);
# the toolkit manual (FIX section 7: no change); the whole-diff review; whether the unchanged
# refusal texts are the right product wording (STOP-1).
#
# Usage: scripts/sweep-1122c-fix-gate.sh [pre|spec|code|rows|trace ...]

set -u
cd "$(dirname "$0")/.." || exit 2
export PATH="$HOME/.cargo/bin:$PATH"
stages="${*:-spec code rows trace}"
fail=0
has() { case " $stages " in *" $1 "*) return 0;; esac; return 1; }

ROWS="sw1122c_addendum_heir_spends_retired_today sw1122c_addendum_heir_every_seat_of_retired sw1122c_successor_heir_spends_retired_today sw1122c_retired_addendum_heir_spends_today sw1122c_retired_card_delay_path_admitted sw1122c_live_cards_read_before_retired sw1122c_older_retired_card_read"

textcheck() { # $1 = pre | post
python3 -I - "$1" <<'PY'
import re, sys
mode = sys.argv[1]
def norm(s): return re.sub(r"\s+", " ", s)
def read(p): return norm(open(p, encoding="utf-8").read())
spec = read("design/SPEC_refugium_mr1.md")
err = read("design/SPEC_ERRATA_mr_v0_1.md")
trace = read("design/TRACE_mr_v0_1.md")
chlog = read("CHANGELOG.md")
S11_OLD = "refuse exactly like base cards and addenda; errata E96). A retired card or a second copy of a card given is not read. A shape of those cards"
S11_NEW = "refuse exactly like base cards and addenda; errata E96). The same two tests then also run over every shape of each retired card given with `--card` (§5d *Live and retired*: each card the live base card replaced, directly or through other successors, and each addendum of those), in the order given, each card's in shape order, after every live card given, read as those are, with the same texts and no override: a retired card counts whether or not its funds have been swept, which `mr` cannot see, and a late deposit can still reach it (owner ruling 2026-11-22, \"if you can or could have held a key to spend a coin, it counts\"; errata E100). A second copy of a card given is not read. A shape of those cards"
S12_OLD = "on an addendum or a successor the heir tests also read every shape of each live card given, errata E96); a role naming"
S12_NEW = "on an addendum or a successor the heir tests also read every shape of each live card given, errata E96, and of each retired card given, errata E100); a role naming"
S13_OLD = "and each addendum of those are retired, and *Fresh letters* and *Changed seats and rounds* read them)"
S13_NEW = "and each addendum of those are retired, and *Fresh letters*, *Changed seats and rounds* and §5c's heir tests (errata E100) read them)"
E_HEAD = "## E100 (erratum): a chain card's heir tests also read every retired card given (owner ruling 2026-11-22)"
E_BODY = "§5c, the heir tests on a chain card (errata E96). E96 read every shape of each live card given and left out a retired card given with `--card`. An addendum or a successor made after a successor, before the retired card's funds were swept, so admitted at exit 0 an heir whose seed alone spends the retired card today, its kit listing that seed's ms1 plate and a copy of the retired card (sweep 1122c, FIX run 2026-11-22, signet, master 2941f216). Owner ruling 2026-11-22: \"if you can or could have held a key to spend a coin, it counts.\" Both tests now also read every shape of each retired card given, after every live card given, in the order given, as the live cards are read, whether or not its funds have been swept: `mr` cannot see a sweep, and a late deposit can still reach a retired card. The texts and the exit code are unchanged, with no override."
F4 = "- `mr create --addendum-to` and `--supersedes` also run the two no-override heir tests over every shape of each retired card given with `--card`, after the live cards, whether or not its funds have been swept: a seed that alone spends a retired card is refused as an heir's, with the same texts (erratum E100)."
TSEC = "## FIX sweep-1122c (errata E100)"
Q = {"sw1122c_addendum_heir_spends_retired_today": "also run over every shape of each retired card given with `--card`",
     "sw1122c_addendum_heir_every_seat_of_retired": "also run over every shape of each retired card given with `--card`",
     "sw1122c_successor_heir_spends_retired_today": "also run over every shape of each retired card given with `--card`",
     "sw1122c_retired_addendum_heir_spends_today": "each card the live base card replaced, directly or through other successors, and each addendum of those",
     "sw1122c_retired_card_delay_path_admitted": "read as those are, with the same texts and no override",
     "sw1122c_live_cards_read_before_retired": "after every live card given",
     "sw1122c_older_retired_card_read": "each card the live base card replaced, directly or through other successors, and each addendum of those"}
bad = 0
def want(text, s, n, what):
    global bad
    c = text.count(norm(s))
    if c != n:
        print(f"FAIL: {what}: found {c}, want {n}"); bad = 1
    else:
        print(f"ok: {what} ({n})")
PAIRS = [("S1-1", S11_OLD, S11_NEW), ("S1-2", S12_OLD, S12_NEW), ("S1-3", S13_OLD, S13_NEW)]
post = mode != "pre"
for name, old, new in PAIRS:
    want(spec, old, 0 if post else 1, f"{name} old {'gone' if post else 'present'}")
    want(spec, new, 1 if post else 0, f"{name} new {'present' if post else 'absent'}")
want(err, E_HEAD, 1 if post else 0, "E100 heading")
want(err, E_BODY, 1 if post else 0, "E100 body")
want(err, "## E100 ", 1 if post else 0, "E100 once")
want(chlog, F4, 1 if post else 0, "CHANGELOG E100 bullet")
want(trace, TSEC, 1 if post else 0, "TRACE sweep-1122c section")
if post and trace.count(TSEC) == 1:
    sec = trace[trace.index(TSEC):]
    nxt = sec.find(" ## ", 1)
    sec = sec[:nxt] if nxt > 0 else sec
    for r, q in Q.items():
        m = re.search(r"\|[^|]*\|[^|]*\|\s*\"([^|]*)\"\s*\|[^|]*\|[^|]*\|[^|]*\|\s*" + re.escape(r) + r"\s*\|", sec)
        if not m:
            print(f"FAIL: TRACE row {r} absent"); bad = 1; continue
        ok = norm(m.group(1)) == norm(q)
        print(("ok" if ok else "FAIL") + f": TRACE row {r} quote"); bad |= not ok
        want(spec, q, 1, f"quote of {r} in the spec")
sys.exit(bad)
PY
}

codecheck() { # $1 = pre | post
python3 -I - "$1" <<'PY'
import re, sys
mode = sys.argv[1]
def norm(s): return re.sub(r"\s+", " ", s)
def read(p): return norm(open(p, encoding="utf-8").read())
kits = read("crates/mr-codec/src/kits.rs")
cre = read("crates/mr-codec/src/app/create.rs")
bad = 0
def want(text, s, n, what):
    global bad
    c = text.count(norm(s))
    if c != n:
        print(f"FAIL: {what}: found {c}, want {n}"); bad = 1
    else:
        print(f"ok: {what} ({n})")
post = mode != "pre"
o, n = (0, 1) if post else (1, 0)
F1_OLD_C = "// The heir tests also read every shape of each live card given, on every // chain run (spec §5c, errata E96); a retired card and a second copy are left out."
F1_NEW_C = "// The heir tests also read every shape of each card given, on every chain // run: the live cards, then the retired ones, each in the order given // (spec §5c, errata E96, E100); a second copy is left out."
F1_OLD = "for (idx, cc) in run.cards.iter().enumerate() { if run.chain.is_retired(idx) || run.chain.dup_of(idx).is_some() { continue; }"
F1_LIVE = ".filter(|&i| !run.chain.is_retired(i))"
F1_RET = ".chain((0..n).filter(|&i| run.chain.is_retired(i)))"
F1_LOOP = "let cc = &run.cards[idx]; if run.chain.dup_of(idx).is_some() { continue; }"
want(cre, F1_OLD_C, o, "create.rs F1 old comment"); want(cre, F1_NEW_C, n, "create.rs F1 new comment")
want(cre, F1_OLD, o, "create.rs F1 old loop (retired skipped)")
want(cre, F1_LIVE, n, "create.rs F1 live cards first"); want(cre, F1_RET, n, "create.rs F1 retired cards after")
want(cre, F1_LOOP, n, "create.rs F1 skips a second copy only")
F2_OLD = "/// addendum, in the order given; retired cards and second copies left /// out), with its card's seat letters and hot seat: the heir tests run /// over them after the card's own shapes (spec §5c, errata E96). Empty on /// a first card."
F2_NEW = "/// addendum, in the order given), then of each retired `--card` card, in /// the order given (second copies left out), with its card's seat letters /// and hot seat: the heir tests run over them after the card's own shapes /// (spec §5c, errata E96, E100). Empty on a first card."
want(kits, F2_OLD, o, "kits.rs F2 old doc"); want(kits, F2_NEW, n, "kits.rs F2 new doc")
F3_OLD = "// The live cards given (spec §5c, errata E96): each shape read through"
F3_NEW = "// The cards given, live then retired (spec §5c, errata E96, E100): each // shape read through its own card's seats"
want(kits, F3_OLD, o, "kits.rs F3 old comment"); want(kits, F3_NEW, n, "kits.rs F3 new comment")
sys.exit(bad)
PY
}

if has pre; then echo "== pre"; textcheck pre || fail=1; codecheck pre || fail=1; fi
if has spec; then echo "== spec"; textcheck post || fail=1; fi
if has code; then echo "== code"; codecheck post || fail=1; fi

if has rows; then
  echo "== rows"
  if cmp -s design/FIX_sweep_1122c_rows.rs crates/mr-cli/tests/sw1122c_items.rs; then
    echo "ok: sw1122c_items.rs is the sidecar byte for byte"
  else
    echo "FAIL: crates/mr-cli/tests/sw1122c_items.rs differs from design/FIX_sweep_1122c_rows.rs"; fail=1
  fi
  if grep -q '^mod sw1122c_items;$' crates/mr-cli/tests/all.rs; then
    echo "ok: all.rs lists sw1122c_items"
  else
    echo "FAIL: all.rs does not list sw1122c_items"; fail=1
  fi
  alt=$(echo $ROWS | tr ' ' '|')
  log=$(mktemp "${TMPDIR:-/tmp}/sw1122c-rows.XXXXXX")
  cargo nextest run --locked --no-fail-fast -E "test(/^sw1122c_items::($alt)\$/)" >"$log" 2>&1
  summary=$(grep -E 'Summary .* tests? run' "$log" | tail -1)
  echo "$summary"
  if echo "$summary" | grep -qE ' 7 tests run: 7 passed'; then
    echo "ok: rows 7 run, 7 passed"
  else
    echo "FAIL: rows: want 7 run, 7 passed (log $log)"; fail=1
  fi
fi

if has trace; then
  echo "== trace"
  python3 scripts/trace-quote-check.py >/dev/null 2>&1 && echo "ok: trace-quote-check" || { echo "FAIL: trace-quote-check"; fail=1; }
  python3 scripts/trace-runs-check.py >/dev/null 2>&1 && echo "ok: trace-runs-check" || { echo "FAIL: trace-runs-check"; fail=1; }
fi

if [ "$fail" -ne 0 ]; then echo "GATE: FAIL"; exit 1; fi
echo "GATE: PASS"
