#!/usr/bin/env bash
# scripts/sweep-1122b-fix-gate.sh -- gate for design/FIX_sweep_1122b.md (mr sweep-1122b:
# addendum heir tests over the live chain C, successor seatless hot parent C, b14-pr71-m1
# option C I, root report hot seat I). Author: Claude Opus 5.5 (claude-opus-5-5).
#
# Stages (no argument runs spec code rows trace; `pre` is run by name, on master):
#   pre    the master state (169074cc): every OLD text the FIX replaces is present
#          (spec, errata, kits.rs, create.rs, rootrun.rs, seating.rs, error.rs), no NEW
#          text, no E96-E99.
#   spec   the spec delta applied: every NEW text present, the OLD ones gone, E96-E99
#          present once, TRACE's sweep-1122b section holds the ten new row names and
#          trace-runs-rows.txt lists the printed one.
#   code   the code delta applied: kits.rs's chain_shapes field (ChainShape), chain_views,
#          chain_held, the every-seat loop and the spend-today loop; create.rs's chain-shape
#          push (live cards only, with each card's own seat letters and hot pair), the
#          successor's seatless chain_hot arm and the hot_parent argument;
#          rootrun.rs's hot_parent parameter and seat insert; seating.rs's line; error.rs's
#          two clauses; the old texts gone.
#   rows   the twelve rows by exact name with nextest (ten new, plus the unchanged
#          sw1122_addendum_hot_parent_unlisted_still_mints and
#          sw1122_addendum_heir_lists_hot_parent_no_hot_seat); fails unless 12 run and 12 pass.
#   trace  python3 scripts/trace-quote-check.py and scripts/trace-runs-check.py.
#   manual-pre | manual-post  (run by name) the toolkit manual's 45-mr.md given in
#          $TOOLKIT_MANUAL: FIX sections 3.7 and 4.4's OLD texts present (pre, toolkit
#          dbac472f) or NEW texts present (post, the lockstep PR's head).
#
# Does NOT cover: the full suite (which holds the tests of FIX 3.6 and the corpus drift
# gates that check F5-vec's regenerated vectors), the doc tests, clippy, fmt, the doc job,
# vendor freshness, the Windows, macOS and regtest CI jobs; the toolkit's own CI for the
# manual change (its doc-flag-lint mutation self-test) and the ci/toolkit-manual.rev bump;
# the mutants named in the FIX rows (run by the builder, FIX section 7); the retired-card
# and second-copy skip of F2 and the no-epoch skip of F1-d beyond their code text (no row);
# the whole-diff review; whether the ruled texts are the right product wording (the
# architect confirms).
#
# Usage: scripts/sweep-1122b-fix-gate.sh [pre|spec|code|rows|trace|manual-pre|manual-post ...]
#   env TOOLKIT_MANUAL=<45-mr.md>   for the manual stages.

set -u
cd "$(dirname "$0")/.." || exit 2
export PATH="$HOME/.cargo/bin:$PATH"
stages="${*:-spec code rows trace}"
fail=0
has() { case " $stages " in *" $1 "*) return 0;; esac; return 1; }

ROWS="sw1122b_addendum_heir_spends_base_today sw1122b_addendum_heir_every_seat_of_base sw1122b_card_addendum_heir_spends_today sw1122b_successor_heir_spends_predecessor_today sw1122b_successor_own_shape_refusal_first sw1122b_successor_replaced_seat_reads_its_own_letters sw1122b_successor_heir_hot_token_every_seat sw1122b_successor_heir_lists_seatless_hot_parent sw1122b_upgrade_unchecked_keyed_seat_line sw1122b_holder_check_names_wrong_card sw1122b_root_report_hot_seat_shape"
PRINTED="sw1122b_holder_check_names_wrong_card"
KEPT="sw1122_addendum_hot_parent_unlisted_still_mints sw1122_addendum_heir_lists_hot_parent_no_hot_seat"

textcheck() { # $1 = pre | post
python3 -I - "$1" "$ROWS" "$PRINTED" <<'PY'
import re, sys
mode, rows, printed = sys.argv[1], sys.argv[2].split(), sys.argv[3].split()
def norm(s): return re.sub(r"\s+", " ", s)
def read(p): return norm(open(p, encoding="utf-8").read())
spec = read("design/SPEC_refugium_mr1.md")
err = read("design/SPEC_ERRATA_mr_v0_1.md")
trace = read("design/TRACE_mr_v0_1.md")
runs = open("scripts/trace-runs-rows.txt", encoding="utf-8").read()
S11_NEW = "it names `(@1)` (RB review M-4). On a chain card (`create --addendum-to` or `create --supersedes`), whose chain keeps its funds where they are until they are moved (§5d), both tests above also run over every shape of each live card given (the `--addendum-to` or `--supersedes` card, then each live addendum given with `--card`, in the order given, each card's in shape order), after the new card's own shapes. Each such shape is read through its own card's seat letters (the seat that card's hot child fills held by a role that lists that child's parent, and, for the every-seat test only, by a role that lists `hot` when the new card's hot child has that parent) and at its own first receivable epoch for a deposit at the tip. An heir whose kit would hold every seat of one of those shapes, or whose seeds satisfy a path of slot 0 of one of them that is open for a deposit at the tip, is refused with the texts above, with no override (owner rulings 2026-11-22: the no-override heir rule on addenda; successors refuse exactly like base cards and addenda; errata E96). A retired card or a second copy of a card given is not read. A shape of those cards with no receivable epoch at the tip is left out of the spend-today test. The other-rows note below reads the new card's own shapes only. `upgrade` runs the same"
S11_OLD = "it names `(@1)` (RB review M-4). `upgrade` runs the same"
S12_OLD = "a letter a role lists that no seat uses and no bundle entry names); a role naming"
S12_NEW = "a letter a role lists that no seat uses and no bundle entry names; on an addendum or a successor the heir tests also read every shape of each live card given, errata E96); a role naming"
S21_OLD = "(owner ruling 2026-11-22; errata E94). The rest of this paragraph"
S21_NEW = "(owner ruling 2026-11-22; errata E94). On a successor (`create --supersedes`) whose card lists a hot child that fills no seat, the cheap hot wallet carried from its predecessor, `create` refuses the same way, with no override, an heir role that lists that child's parent, with the second reason (owner ruling 2026-11-22, \"Yes, same rule\"; errata E97); a successor whose hot child fills a hot seat refuses it with the first, by its kept hot child or in its hot-child run. The rest of this paragraph"
LINE = "\"seat <i>: the md1 declares fingerprint <c> here and nothing in this run checks its key: its holder's check below is the only check\""
S31_OLD = "day-0 checks*; fold I). - **Kits by role**"
S31_NEW = "day-0 checks*; fold I). In `upgrade`, a seat that gets the \"typed, not checked against a seed\" line above and that the md1 keys (its Pubkeys TLV) and declares a master fingerprint <c> other than `00000000` for (its Fingerprints TLV) gets, immediately above that line and on the same stream, " + LINE + " (<c> in 8 lower-case hex; owner ruling 2026-11-22, b14-pr71-m1 option C: an md1 whose fingerprint at a keyed seat was set by hand to another holder's, upgraded with no seed and no `@<i>=` record for that seat, issues a card that only that holder's check refuses; errata E98). - **Kits by role**"
S32_OLD = "card carries its xpub and <plate k | seed n> derives another: a wrong plate, a wrong seed or a wrong passphrase; drop it or fix it"
S32_NEW = "card carries its xpub and <plate k | seed n> derives another: a wrong plate, a wrong seed or a wrong passphrase (drop it or fix it), or the card's key at this seat is not <plate k | seed n>'s (the card is wrong: deposit nothing to it)"
S33_OLD = "and <plate k | record k> derives another: a wrong plate, a wrong seed or a wrong passphrase; drop it or fix it"
S33_NEW = "and <plate k | record k> derives another: a wrong plate, a wrong seed or a wrong passphrase (drop it or fix it), or the card's key at this seat is not <plate k | record k>'s (the card is wrong: deposit nothing to it)"
S34_OLD = "seat @<i>: seed <n> derives another xpub: a wrong seed or passphrase, or a line copied wrong"
S34_NEW = "seat @<i>: seed <n> derives another xpub: a wrong seed or passphrase, a line copied wrong, or the card's key at this seat is not seed <n>'s (the card is wrong: deposit nothing to it)"
S41_OLD = "\"root <n>'s children alone spend shape <k> at once\" where true;"
S41_NEW = "\"root <n>'s children alone spend shape <k> at once\" where true (here and in the next line, the hot seat counts as made by root <n> when root <n> made its parent, as in AT21; errata E99);"
E = ["## E96 (erratum): a chain card's heir tests read every shape of each live card given (owner rulings 2026-11-22)",
     "## E97 (erratum): a successor refuses an heir that lists a seatless hot child's parent (owner ruling 2026-11-22)",
     "## E98 (erratum): `upgrade` names an unchecked keyed seat, and the holder's check names a wrong card (owner ruling 2026-11-22)",
     "## E99 (erratum): the root report counts the hot seat as made by the root that made its parent"]
TSEC = "## FIX sweep-1122b (errata E96, E97, E98, E99)"
bad = 0
def want(text, s, n, what):
    global bad
    c = text.count(norm(s))
    if c != n:
        print(f"FAIL: {what}: found {c}, want {n}"); bad = 1
    else:
        print(f"ok: {what} ({n})")
PAIRS = [("S1-1", S11_OLD, S11_NEW, 1), ("S1-2", S12_OLD, S12_NEW, 1), ("S2-1", S21_OLD, S21_NEW, 1),
         ("S3-1", S31_OLD, S31_NEW, 1), ("S3-2", S32_OLD, S32_NEW, 1), ("S3-3", S33_OLD, S33_NEW, 1),
         ("S3-4", S34_OLD, S34_NEW, 2), ("S4-1", S41_OLD, S41_NEW, 1)]
if mode == "pre":
    for name, old, new, k in PAIRS:
        want(spec, old, k, f"{name} old"); want(spec, new, 0, f"{name} new absent")
    for h in E: want(err, h, 0, f"{h[:8]} absent")
    want(trace, TSEC, 0, "TRACE section absent")
else:
    for name, old, new, k in PAIRS:
        want(spec, old, 0, f"{name} old gone"); want(spec, new, k, f"{name} new")
    for h in E: want(err, h, 1, h[:8])
    want(trace, TSEC, 1, "TRACE sweep-1122b section")
    if trace.count(TSEC) == 1:
        sec = trace[trace.index(TSEC):]
        nxt = sec.find(" ## ", 1)
        sec = sec[:nxt] if nxt > 0 else sec
        for r in rows:
            want(sec, f"| {r} |", 1, f"TRACE row {r}")
    for r in printed:
        c = runs.count(f'["{r}", "printed"]')
        print(("ok" if c == 1 else "FAIL") + f": trace-runs-rows printed {r} ({c})"); bad |= c != 1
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
root = read("crates/mr-codec/src/app/create/rootrun.rs")
seat = read("crates/mr-codec/src/seating.rs")
err = read("crates/mr-codec/src/error.rs")
bad = 0
def want(text, s, n, what):
    global bad
    c = text.count(norm(s))
    if c != n:
        print(f"FAIL: {what}: found {c}, want {n}"); bad = 1
    else:
        print(f"ok: {what} ({n})")
def present(text, pat, what, want_it):
    global bad
    hit = re.search(pat, text) is not None
    if hit != want_it:
        print(f"FAIL: {what}: {'absent' if want_it else 'present'}"); bad = 1
    else:
        print(f"ok: {what} ({'present' if hit else 'absent'})")
post = mode != "pre"
o, n = (0, 1) if post else (1, 0)
# item 1
present(kits, r"pub\(crate\) chain_shapes: Vec<ChainShape<'a>>,", "kits.rs chain_shapes field", post)
present(kits, r"pub\(crate\) struct ChainShape<'a>", "kits.rs ChainShape struct", post)
present(kits, r"fn chain_held\(&self, e: usize, r: &RoleDecl, hot_token: bool\) -> BTreeSet<u8>", "kits.rs chain_held", post)
present(kits, r"chain_shapes: Vec::new\(\),", "kits.rs constructor", post)
present(kits, r"fn chain_views\(&self\) -> Vec<View<'_>>", "kits.rs chain_views", post)
present(kits, r"v\.seats\(\)\.is_subset\(&card\.chain_held\(e, r, true\)\)", "kits.rs every-seat chain loop (chain_held)", post)
present(kits, r"for \(e, v\) in card\.chain_views\(\)\.iter\(\)\.enumerate\(\)", "kits.rs chain loops (every-seat, spend-today)", post)
want(kits, "let held = card.chain_held(e, r, false);", 1 if post else 0, "kits.rs spend-today chain loop reads chain_held")
want(kits, "|| self.chain_views()", 0, "kits.rs holds_every_seat has no chain leg")
want(kits, "try_first_receivable_epoch(card.ctx.tip, card.ctx.lead)", 3 if post else 2, "kits.rs first-receivable reads (F1-d's no-epoch skip adds one)")
present(cre, r"is_retired\(idx\) \|\| run\.chain\.dup_of\(idx\)\.is_some\(\)", "create.rs live-card filter", post)
present(cre, r"kc\.chain_shapes\.push\(", "create.rs chain-shape push", post)
present(cre, r"letters: cc\.card\.seat_letters\.clone\(\)", "create.rs chain shape carries its card's own letters", post)
present(cre, r"HistoryCard::from_card\(&cc\.card, &\[\]\)", "create.rs chain shape reads its card's hot pair", post)
# item 2
want(cre, "kc.chain_hot = Some(", 2 if post else 1, "create.rs chain_hot set twice (addendum, successor arm)")
present(cre, r"seat: None, parent: e\.parent,", "create.rs successor arm's seatless entry", post)
present(cre, r"HistoryCard::from_card\(&c, &\[\]\)", "create.rs successor reads its own entry", post)
# item 3
LINE = "seat {i}: the md1 declares fingerprint {c} here and nothing in this run checks its key: its holder's check below is the only check"
want(seat, LINE, n, "seating.rs line")
i = seat.find(norm(LINE))
present(seat[max(0, i - 400):i] if i >= 0 else "", r"md1_keyed", "seating.rs line's condition reads md1_keyed (400 chars before it)", post)
present(seat[max(0, i - 400):i] if i >= 0 else "", r"md1_declared", "seating.rs line's condition reads md1_declared (400 chars before it)", post)
K_OLD = "a wrong plate, a wrong seed or a wrong passphrase; drop it or fix it\""
K_NEW = "a wrong plate, a wrong seed or a wrong passphrase (drop it or fix it), or the card's key at this seat is not {input}'s (the card is wrong: deposit nothing to it)\""
L_OLD = "a wrong seed or passphrase, or a line copied wrong ({SEAT_LINE_NO_PASSPHRASE})"
L_NEW = "a wrong seed or passphrase ({SEAT_LINE_NO_PASSPHRASE}), a line copied wrong, or the card's key at this seat is not seed {n}'s (the card is wrong: deposit nothing to it)"
want(err, K_OLD, o, "error.rs (a0) old"); want(err, K_NEW, n, "error.rs (a0) new")
want(err, L_OLD, o, "error.rs seat-lines old"); want(err, L_NEW, n, "error.rs seat-lines new")
# item 4
want(root, "let seats: BTreeSet<u8> = r.made.clone();", o, "rootrun.rs seats old")
present(root, r"hot_seat: Option<u8>, hot_parent: Option<u8>,", "rootrun.rs hot_parent parameter", post)
present(root, r"if r\.made_letters\.contains\(&p\) \{ seats\.insert\(h\);", "rootrun.rs hot seat insert", post)
present(cre, r"hot_seat, hot_run\.as_ref\(\)\.map\(\|h\| h\.plan\.child\.parent\),", "create.rs report_lines hot_parent", post)
sys.exit(bad)
PY
}
if has pre; then echo "== pre"; textcheck pre || fail=1; codecheck pre || fail=1; fi
if has spec; then echo "== spec"; textcheck post || fail=1; fi
if has code; then echo "== code"; codecheck post || fail=1; fi

mancheck() { # $1 = pre | post
python3 -I - "$1" "${TOOLKIT_MANUAL:-}" <<'PY'
import re, sys
mode, path = sys.argv[1], sys.argv[2]
if not path:
    print("FAIL: set TOOLKIT_MANUAL to the toolkit's docs/manual/src/40-cli-reference/45-mr.md"); sys.exit(1)
n = lambda s: re.sub(r"\s+", " ", s)
m = n(open(path, encoding="utf-8").read())
LINE = "``seat <i>: the md1 declares fingerprint <c> here and nothing in this run checks its key: its holder's check below is the only check``"
M33_NEW = "@<i> may be the wrong one; see \"If a seat's key is in doubt\" in `mr --help` ``. In `upgrade`, a seat the md1 keys and declares a master fingerprint other than `00000000` for, which no given seed and no record checks, prints, immediately above its ``seat <i>: letter <L> typed, not checked against a seed …`` line, " + LINE + ": that holder's check refuses a card whose key at the seat is not their seed's. In `upgrade`, once the"
OLD = [("derives another: a wrong plate, a wrong seed or a wrong passphrase; drop it or fix it``", 1),
       ("``seat @<i>: seed <n> derives another xpub: a wrong seed or passphrase, or a line copied wrong (`verify` takes no passphrase: if your seed has one, compare the xpub your signer shows at the line's origin path with the line)``", 1),
       ("@<i> may be the wrong one; see \"If a seat's key is in doubt\" in `mr --help` ``. In `upgrade`, once the", 1),
       ("spends shape 0's <path>`` where true;", 1)]
NEW = [("derives another: a wrong plate, a wrong seed or a wrong passphrase (drop it or fix it), or the card's key at this seat is not <plate k \\| record k>'s (the card is wrong: deposit nothing to it)``", 1),
       ("``seat @<i>: seed <n> derives another xpub: a wrong seed or passphrase (`verify` takes no passphrase: if your seed has one, compare the xpub your signer shows at the line's origin path with the line), a line copied wrong, or the card's key at this seat is not seed <n>'s (the card is wrong: deposit nothing to it)``", 1),
       (M33_NEW, 1),
       ("spends shape 0's <path>`` where true (the hot seat counts as made by root 1 when root 1 made its parent);", 1)]
bad = 0
for q, k in (OLD if mode == "pre" else NEW):
    c = m.count(n(q))
    print(("ok" if c == k else "FAIL") + f": manual {mode} {q[:60]!r} ({c}, want {k})"); bad |= c != k
sys.exit(bad)
PY
}
if has manual-pre; then echo "== manual-pre"; mancheck pre || fail=1; fi
if has manual-post; then echo "== manual-post"; mancheck post || fail=1; fi

if has rows; then
  echo "== rows"
  alt=$(echo "$ROWS $KEPT" | tr ' ' '|')
  mkdir -p target; out=$(mktemp -p target sw1122b-rows.XXXXXX)
  cargo nextest run --locked --no-fail-fast -E "test(/(^|::)($alt)\$/)" >"$out" 2>&1
  want=$(echo "$ROWS $KEPT" | wc -w)
  line=$(grep -E '^ *Summary' "$out" | tail -1)
  echo "$line"
  run=$(echo "$line" | sed -nE 's/.* ([0-9]+) tests? run: ([0-9]+) passed.*/\1/p')
  passed=$(echo "$line" | sed -nE 's/.* ([0-9]+) tests? run: ([0-9]+) passed.*/\2/p')
  if [ "${run:-0}" = "$want" ] && [ "${passed:-0}" = "$want" ]; then echo "ok: rows $passed/$want"; else echo "FAIL: rows run=${run:-0} passed=${passed:-0} want=$want (log $out)"; fail=1; fi
fi

if has trace; then
  echo "== trace"
  python3 scripts/trace-quote-check.py || { echo "FAIL: trace-quote-check"; fail=1; }
  python3 scripts/trace-runs-check.py || { echo "FAIL: trace-runs-check"; fail=1; }
fi

[ "$fail" = 0 ] && echo "GATE: PASS ($stages)" || echo "GATE: FAIL ($stages)"
exit "$fail"
