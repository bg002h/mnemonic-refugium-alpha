#!/usr/bin/env bash
# scripts/thief-ever-urgent-fix-gate.sh -- gate for design/FIX_thief_ever_urgent.md (mr
# thief-ever-urgent: any opening of the thief's keys makes lost-or-stolen's verdict urgent,
# errata E103, owner ruling 2026-11-24).
# Author: Claude Opus 5.5 (claude-opus-5-5).
#
# Stages (no argument runs spec code rows changed trace; `pre` and `manual` run by name):
#   pre      the base state (mr#229 head 57e221a65, or master after it merges): every OLD text
#            the FIX replaces is present once (spec S1, S2; lost_text.rs C1; verdict.rs C2, C3),
#            no NEW text (also fold_j_pages.in C5, spec S3, S4, C6), no E103, no thief-ever-urgent TRACE section, no CHANGELOG bullet.
#   spec     S1, S2 NEW present once and OLD gone; E103's heading and body once; the CHANGELOG
#            bullet once; TRACE's section holding the six row names, each row's Quote in its
#            line and in the spec; fj3_verdict_opening_forms's new Rule cell once, old gone.
#   code     C1-C3, C5, C6 applied (C5: fold_j_pages.in's procedure page line; C6: the journal line): lost_text.rs has at38_later's text and no at39_until; verdict.rs
#            calls at38_later and prints the later shapes' lines after it.
#   rows     crates/mr-cli/tests/teu_verdict.rs is byte for byte the sidecar
#            design/FIX_thief_ever_urgent_rows.rs, all.rs lists it, and the six rows run by
#            exact name with nextest: fails unless 6 run and 6 pass.
#   changed  the tests that change (FIX section 6) run by exact name: fails unless 6 run
#            and 6 pass.
#   trace    python3 scripts/trace-quote-check.py and scripts/trace-runs-check.py.
#   manual   TOOLKIT=<toolkit worktree>: its docs/manual/src/40-cli-reference/45-mr.md holds
#            M1's (journal line included) and M2's NEW texts once and no OLD text.
#   mutants  (by name, on the GREEN tree) each of FIX section 5's mutants MU1-MU5 is applied to
#            crates/mr-cli/src/lost_or_stolen/verdict.rs in turn, the six rows run, and the
#            stage fails unless the row the FIX names for it fails; the file is restored after
#            each (and on exit), and the stage fails if it differs from its starting bytes.
#
# Does NOT cover: the full suite, the doc tests, clippy, fmt, the doc job, vendor freshness,
# the Windows, macOS and regtest CI jobs, the toolkit's own CI and the manual-mr pin job
# (ci/toolkit-manual.rev); mutants outside verdict.rs (lost_text.rs's text is pinned by the
# rows' exact lines); whether the new verdict words read well to a holder (WORDING_REVIEW,
# after merge); the whole-diff review.
#
# Usage: scripts/thief-ever-urgent-fix-gate.sh [pre|spec|code|rows|changed|trace|manual|mutants|all ...]

set -u
cd "$(dirname "$0")/.." || exit 2
export PATH="$HOME/.cargo/bin:$PATH"
stages="${*:-spec code rows changed trace}"
# `all` = every stage that runs on the GREEN tree (pre is the base state; manual needs TOOLKIT).
case " $stages " in *" all "*) stages="spec code rows changed trace mutants";; esac
for s in $stages; do
  case "$s" in pre|spec|code|rows|changed|trace|manual|mutants) ;;
    *) echo "FAIL: unknown stage '$s' (pre|spec|code|rows|changed|trace|manual|mutants|all)"; exit 2;; esac
done
fail=0
has() { case " $stages " in *" $1 "*) return 0;; esac; return 1; }

ROWS="teu_verdict_time_lock_one_second_ahead teu_verdict_height_lock_tip_plus_one teu_verdict_far_future_height_lock teu_verdict_both_locks_opening teu_verdict_further_shapes_open_later teu_verdict_no_thief_path_stays_calm"
CHANGED="fj3_verdict_opening_forms fj3_verdict_at38_two_items fj3_verdict_letters_tie fj3_verdict_relative_before_absolute fj3_verdict_sweep_order_now_first fj3_compute_renumbered_shape"

texts() { # $1 = pre | post | manual ; $2 = manual file (manual only)
python3 -I - "$@" <<'PY'
import re, sys
mode = sys.argv[1]
def norm(s): return re.sub(r"\s+", " ", s)
def read(p): return norm(open(p, encoding="utf-8").read())
bad = 0
def want(text, s, n, what):
    global bad
    c = text.count(norm(s))
    if c != n:
        print(f"FAIL: {what}: found {c}, want {n}"); bad = 1
    else:
        print(f"ok: {what} ({n})")

AT39_UNTIL = "Not an emergency today. Whoever holds <what> cannot spend any shape alone until <until> (<shape>)."
P1_OLD = "keys spend it now (EMERGENCY) or when they will, and a relative lock"
P1_NEW = "keys spend it now or when they will (EMERGENCY either way), and a relative lock"
JOURNAL = "If you do not sweep today, write in your journal why, and when you will."
LATER = "EMERGENCY. Whoever holds <what> can spend <shape> <opening> without anyone else: <letters> together meet its threshold. Sweep <shape> now, before it opens to them."

if mode == "manual":
    man = read(sys.argv[2])
    M1_OLD = "Otherwise **AT39**, for the sweep order's first shape (\\<until\\> its opening without \"at \"), or when the thief's keys have no opening on any shape:"
    M1_NEW_A = "When the thief's keys have an opening on some compromised shape but none of wait 0, at any height or time however far away (owner ruling 2026-11-24), **AT38**'s later form instead: the first line for the sweep order's first shape (\\<opening\\> as above; one letter: \"\\<L\\> alone meets its threshold\"), then the third line for each other compromised shape the thief's keys have an opening on:"
    M1_NEW_B = "Otherwise, when the thief's keys have no opening on any shape, **AT39**:"
    want(man, M1_OLD, 0, "manual M1 old sentence gone")
    want(man, AT39_UNTIL, 0, "manual AT39 until form gone")
    want(man, M1_NEW_A, 1, "manual M1 later-form sentence")
    want(man, LATER, 1, "manual M1 later-form text block")
    want(man, M1_NEW_B, 1, "manual M1 AT39 sentence")
    want(man, "Not an emergency today. Whoever holds <what> cannot spend any shape alone.", 1, "manual AT39 text kept")
    want(man, JOURNAL, 1, "manual M1 journal line block")
    want(man, "Each of those two EMERGENCY lines (AT38's first line and its later form) is followed directly by a line of its own:", 1, "manual M1 journal paragraph")
    want(man, P1_OLD, 0, "manual M2 procedure page old line gone")
    want(man, P1_NEW, 1, "manual M2 procedure page new line")
    sys.exit(bad)

spec = read("design/SPEC_refugium_mr1.md")
err = read("design/SPEC_ERRATA_mr_v0_1.md")
trace = read("design/TRACE_mr_v0_1.md")
chlog = read("CHANGELOG.md")
S1_OLD = "- When `T_c` has an opening of wait 0 on some compromised shape of some card (**AT38**; J3-OPEN Q3, option D): for the first such shape in the sweep order,"
S1_NEW = "- When `T_c` has an opening of wait 0 on some compromised shape of some card (**AT38**; J3-OPEN Q3, option D; any opening of `T_c` is urgent, owner ruling 2026-11-24, errata E103): for the first such shape in the sweep order,"
S4_OLD = "place of \"<letters> together meet its threshold\"; for each further shape on which `T_c`'s opening has wait 0, in the sweep order,"
S4_NEW = "place of \"<letters> together meet its threshold\"; directly after that line, on a line of its own, \"If you do not sweep today, write in your journal why, and when you will.\" (errata E103); for each further shape on which `T_c`'s opening has wait 0, in the sweep order,"
S2_OLD = "- Otherwise (**AT39**): \"Not an emergency today. Whoever holds <what> cannot spend any shape alone until <until> (<shape>).\" for the first compromised shape on which `T_c` has an opening (the sweep order's first), <until> that opening's until form (here always with an absolute part: \"height <h>\" or \"height <h>, and <n> blocks after each deposit\", or their time-axis forms); or, when `T_c` has no opening on any shape, \"Not an emergency today. Whoever holds <what> cannot spend any shape alone.\""
S2_NEW = "- When `T_c` has an opening on some compromised shape of some card and none of wait 0 (**AT38**, its later form; owner ruling 2026-11-24, \"If a thief could ever at any time spend the coins, moving those coins is urgent\"; errata E103): for the first compromised shape on which `T_c` has an opening (the sweep order's first), \"EMERGENCY. Whoever holds <what> can spend <shape> <opening> without anyone else: <letters> together meet its threshold. Sweep <shape> now, before it opens to them.\", <opening> that opening (here always with an absolute part: \"at height <h>\" or \"at height <h>, and <n> blocks after each deposit\", or their time-axis forms), one letter \"<L> alone meets its threshold\" in place of \"<letters> together meet its threshold\", <letters> as above; directly after that line, on a line of its own, \"If you do not sweep today, write in your journal why, and when you will.\"; then, for each other compromised shape on which `T_c` has an opening, in the sweep order, \"<Shape> opens to them <opening>.\" as above. This form prints however far away the opening is: no wait is long enough to leave the coins where they are. - Otherwise, when `T_c` has no opening on any shape (**AT39**): \"Not an emergency today. Whoever holds <what> cannot spend any shape alone.\""
E_HEAD = "## E103 (erratum): any opening of the thief's keys makes the verdict urgent (owner ruling 2026-11-24)"
E_BODY = "§5f *The triage*, item 4, the verdict. When the thief's keys `T_c` had an opening on a compromised shape that was not open at the tip, the verdict printed AT39's \"Not an emergency today. Whoever holds <what> cannot spend any shape alone until <until> (<shape>).\", however near the opening was: one second before a time lock (mr#229 head e05485740, OT at tip time 1,899,999,999, lock 1,900,000,000; review-mr229-s1 M-1), one block before a height lock, or years before. Owner ruling 2026-11-24: \"If a thief could ever at any time spend the coins, moving those coins is urgent. There is no reason to let time pass: once a vulnerability is discovered, it should be fixed as soon as reasonably possible and waiting requires justification/acknowledgement\"; no time window applies. Such a run now prints AT38's later form, \"EMERGENCY. Whoever holds <what> can spend <shape> <opening> without anyone else: <letters> together meet its threshold. Sweep <shape> now, before it opens to them.\", then, on a line of its own, \"If you do not sweep today, write in your journal why, and when you will.\", then \"<Shape> opens to them <opening>.\" for each other compromised shape the thief's keys have an opening on. AT39 keeps only its form for no opening on any shape. AT38's open-now form is followed by the same journal line, on a line of its own after \"Sweep <shape> first.\". That line is the holder's acknowledgement for waiting (owner ruling 2026-11-24); no flag or state is added. The procedure page \"A seed plate or signer is stolen\", step 2, now reads \"whether the stolen keys spend it now or when they will (EMERGENCY either way)\". The exit code (0), the flags, the sweep order and every other line are unchanged."
CH = "- `mr lost-or-stolen` prints \"EMERGENCY. Whoever holds <what> can spend <shape> <opening> without anyone else: … Sweep <shape> now, before it opens to them.\" when the thief's keys can spend a shape at any later height or time, however far away; it printed \"Not an emergency today. … until <until> (<shape>).\" Every EMERGENCY verdict line is now followed by a line of its own, \"If you do not sweep today, write in your journal why, and when you will.\" (erratum E103)."
TSEC = "## FIX thief-ever-urgent (errata E103)"
Q = {"teu_verdict_time_lock_one_second_ahead": "Sweep <shape> now, before it opens to them.",
     "teu_verdict_height_lock_tip_plus_one": "This form prints however far away the opening is",
     "teu_verdict_far_future_height_lock": "no wait is long enough to leave the coins where they are",
     "teu_verdict_both_locks_opening": "<opening> that opening (here always with an absolute part",
     "teu_verdict_further_shapes_open_later": "then, for each other compromised shape on which `T_c` has an opening, in the sweep order,",
     "teu_verdict_no_thief_path_stays_calm": "Otherwise, when `T_c` has no opening on any shape (**AT39**)"}
OF_OLD = "NB, \"Not an emergency today. Whoever holds the signer holding C cannot spend any shape alone until height 1,001,000 (shape 0).\""
OF_NEW = "NB, \"EMERGENCY. Whoever holds the signer holding C can spend shape 0 at height 1,001,000 without anyone else: C alone meets its threshold. Sweep shape 0 now, before it opens to them.\"; BO, the same with \"at height 1,001,000, and 52,560 blocks (328 to 402 days) after each deposit\" in place of \"at height 1,001,000\"; NT, the same with \"at time 1,950,000,000 (≈ 2031-10-17)\" (errata E103);"
post = mode != "pre"
for name, old, new in [("S1", S1_OLD, S1_NEW), ("S2", S2_OLD, S2_NEW)]:
    want(spec, old, 0 if post else 1, f"{name} old {'gone' if post else 'present'}")
    want(spec, new, 1 if post else 0, f"{name} new {'present' if post else 'absent'}")
want(spec, S4_OLD, 0 if post else 1, "S4 old " + ("gone" if post else "present"))
want(spec, S4_NEW, 1 if post else 0, "S4 new " + ("present" if post else "absent"))
want(spec, JOURNAL, 2 if post else 0, "spec journal line (open-now and later forms)")
want(spec, AT39_UNTIL, 0 if post else 1, "spec AT39 until form " + ("gone" if post else "present"))
want(spec, P1_OLD, 0 if post else 1, "spec S3 procedure page old line " + ("gone" if post else "present"))
want(spec, P1_NEW, 1 if post else 0, "spec S3 procedure page new line " + ("present" if post else "absent"))
want(err, E_HEAD, 1 if post else 0, "E103 heading")
want(err, E_BODY, 1 if post else 0, "E103 body")
want(err, "## E103 ", 1 if post else 0, "E103 once")
want(chlog, CH, 1 if post else 0, "CHANGELOG E103 bullet")
want(trace, TSEC, 1 if post else 0, "TRACE thief-ever-urgent section")
want(trace, OF_OLD, 0 if post else 1, "TRACE fj3_verdict_opening_forms old Rule " + ("gone" if post else "present"))
want(trace, OF_NEW, 1 if post else 0, "TRACE fj3_verdict_opening_forms new Rule")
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
lt = read("crates/mr-codec/src/lost_text.rs")
vd = read("crates/mr-cli/src/lost_or_stolen/verdict.rs")
fj = read("crates/mr-codec/src/fold_j_pages.in")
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
C1_OLD = "pub fn at39_until(what: &str, until: &str, shape: &str) -> String {"
C1_OLD_T = "\"Not an emergency today. Whoever holds {what} cannot spend any shape alone until {until} ({shape}).\""
C1_NEW = "pub fn at38_later(what: &str, shape: &str, opening: &str, threshold: &str) -> String {"
C1_NEW_T = "\"EMERGENCY. Whoever holds {what} can spend {shape} {opening} without anyone else: {threshold}. Sweep {shape} now, before it opens to them.\""
want(lt, C1_OLD, o, "lost_text.rs C1 at39_until fn"); want(lt, C1_OLD_T, o, "lost_text.rs C1 at39_until text")
want(lt, C1_NEW, n, "lost_text.rs C1 at38_later fn"); want(lt, C1_NEW_T, n, "lost_text.rs C1 at38_later text")
want(lt, "\"Not an emergency today. Whoever holds {what} cannot spend any shape alone.\"", 1, "lost_text.rs AT39 kept")
C6_FN = "pub fn at38_journal() -> String {"
C6_T = "\"If you do not sweep today, write in your journal why, and when you will.\".to_owned()"
want(lt, C6_FN, n, "lost_text.rs C6 at38_journal fn"); want(lt, C6_T, n, "lost_text.rs C6 journal text")
want(vd, "out.push(lost_text::at38_journal());", 2 * n, "verdict.rs C6 journal pushes (both EMERGENCY arms)")
C2_OLD = "lost_text::at39_until("
C2_NEW = "lost_text::at38_later("
want(vd, C2_OLD, o, "verdict.rs C2 at39_until call"); want(vd, C2_NEW, n, "verdict.rs C2 at38_later call")
C3_NEW = "for &(c, k, o) in &open[1..] {"
want(vd, C3_NEW, n, "verdict.rs C3 later shapes' lines after the first")
P1_OLD = "keys spend it now (EMERGENCY) or when they will, and a relative lock"
P1_NEW = "keys spend it now or when they will (EMERGENCY either way), and a relative lock"
want(fj, P1_OLD, o, "fold_j_pages.in C5 procedure page old line"); want(fj, P1_NEW, n, "fold_j_pages.in C5 procedure page new line")
sys.exit(bad)
PY
}

runrows() { # $1 = label, $2 = expected count, $3.. = names
  local label="$1" want="$2"; shift 2
  local alt; alt=$(printf '%s|' "$@"); alt="${alt%|}"
  local log; log=$(mktemp "${TMPDIR:-/tmp}/teu-gate.XXXXXX")
  cargo nextest run --locked -p mr-cli --no-fail-fast -E "test(/(^|::)($alt)\$/)" >"$log" 2>&1
  local rc=$?
  local summary; summary=$(grep -E '^\s*Summary' "$log" | tail -1)
  echo "$label: $summary"
  local run passed
  run=$(printf '%s' "$summary" | sed -nE 's/.* ([0-9]+) tests? run.*/\1/p')
  passed=$(printf '%s' "$summary" | sed -nE 's/.*: ([0-9]+) passed.*/\1/p')
  if [ "$rc" -ne 0 ] || [ "${run:-0}" != "$want" ] || [ "${passed:-0}" != "$want" ]; then
    grep -E '^\s+FAIL' "$log" | sort -u
    echo "FAIL: $label: want $want run and $want passed (exit $rc; log $log)"; return 1
  fi
  echo "ok: $label: $want run, $want passed"; rm -f "$log"
}

if has pre; then echo "== pre"; texts pre || fail=1; codecheck pre || fail=1; fi
if has spec; then echo "== spec"; texts post || fail=1; fi
if has code; then echo "== code"; codecheck post || fail=1; fi

if has rows; then
  echo "== rows"
  if cmp -s design/FIX_thief_ever_urgent_rows.rs crates/mr-cli/tests/teu_verdict.rs; then
    echo "ok: teu_verdict.rs is the sidecar byte for byte"
  else
    echo "FAIL: crates/mr-cli/tests/teu_verdict.rs differs from design/FIX_thief_ever_urgent_rows.rs"; fail=1
  fi
  if grep -q '^mod teu_verdict;$' crates/mr-cli/tests/all.rs; then
    echo "ok: all.rs lists teu_verdict"
  else
    echo "FAIL: all.rs does not list teu_verdict"; fail=1
  fi
  # shellcheck disable=SC2086
  runrows rows 6 $ROWS || fail=1
fi

if has changed; then
  echo "== changed"
  # shellcheck disable=SC2086
  runrows changed 6 $CHANGED || fail=1
fi

if has trace; then
  echo "== trace"
  python3 scripts/trace-quote-check.py || { echo "FAIL: trace-quote-check"; fail=1; }
  python3 scripts/trace-runs-check.py || { echo "FAIL: trace-runs-check"; fail=1; }
fi

if has manual; then
  echo "== manual"
  if [ -z "${TOOLKIT:-}" ]; then
    echo "FAIL: manual: set TOOLKIT to a mnemonic-toolkit worktree"; fail=1
  else
    texts manual "$TOOLKIT/docs/manual/src/40-cli-reference/45-mr.md" || fail=1
  fi
fi

if has mutants; then
  echo "== mutants"
  VD=crates/mr-cli/src/lost_or_stolen/verdict.rs
  BK=$(mktemp "${TMPDIR:-/tmp}/teu-verdict.XXXXXX")
  cp "$VD" "$BK"
  trap 'cp "$BK" "$VD"' EXIT
  alt=$(printf '%s|' $ROWS); alt="${alt%|}"
  # mutant: name~old~new~the row that must fail ("\n" in old/new is a newline)
  while IFS='~' read -r mu old new row; do
    [ -z "$mu" ] && continue
    if ! python3 -I - "$VD" "$old" "$new" <<'PY'
import sys
p, old, new = sys.argv[1], sys.argv[2].replace("\\n", "\n"), sys.argv[3].replace("\\n", "\n")
s = open(p, encoding="utf-8").read()
if s.count(old) != 1:
    print(f"FAIL: mutant text found {s.count(old)} times, want 1: {old!r}"); sys.exit(1)
open(p, "w", encoding="utf-8").write(s.replace(old, new))
PY
    then fail=1; cp "$BK" "$VD"; continue; fi
    log=$(mktemp "${TMPDIR:-/tmp}/teu-mut.XXXXXX")
    cargo nextest run --locked -p mr-cli --no-fail-fast -E "test(/(^|::)($alt)\$/)" >"$log" 2>&1 </dev/null
    if grep -qE "^\s+FAIL .*teu_verdict::$row\$" "$log"; then
      echo "ok: $mu killed by $row ($(grep -E '^\s+FAIL .*teu_verdict::' "$log" | sed -E 's/.*teu_verdict::/teu_verdict::/' | sort -u | wc -l) of 6 rows fail)"
      rm -f "$log"
    else
      echo "FAIL: $mu not killed by $row (log $log)"; fail=1
    fi
    cp "$BK" "$VD"
  done <<'MU'
MU1 (a 30-day window)~} else if let Some(&(c, k, o)) = open.first() {~} else if let Some(&(c, k, o)) = open.first().filter(|(_, _, o)| o.wait <= 4320) {~teu_verdict_far_future_height_lock
MU2 (C3 dropped)~for &(c, k, o) in &open[1..] {~for &(c, k, o) in &open[..0] {~teu_verdict_further_shapes_open_later
MU3 (the first shape twice)~for &(c, k, o) in &open[1..] {~for &(c, k, o) in &open[..] {~teu_verdict_further_shapes_open_later
MU4 (until form, no "at ")~            &lost_text::opening_text(&o.form),\n            &t,~            &lost_text::until_text(&o.form),\n            &t,~teu_verdict_both_locks_opening
MU5 (every run urgent)~out.push(lost_text::at39(&what));~out.push(lost_text::at38_later(&what, "shape 0", "now", "C alone meets its threshold"));~teu_verdict_no_thief_path_stays_calm
MU
  cp "$BK" "$VD"; trap - EXIT
  if cmp -s "$BK" "$VD"; then echo "ok: verdict.rs restored"; rm -f "$BK"; else echo "FAIL: verdict.rs not restored (backup $BK)"; fail=1; fi
fi

if [ "$fail" -ne 0 ]; then echo "GATE: FAIL"; exit 1; fi
echo "GATE: PASS ($stages)"
