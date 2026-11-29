#!/usr/bin/env bash
# scripts/sweep-1122-fix-gate.sh -- gate for design/FIX_sweep_1122.md (mr sweep-1122:
# verify-only-filled C, b14-j2 C, xr-s2-m2 I). Author: Claude Opus 5.5 (claude-opus-5-5).
#
# Stages (no argument runs spec code rows trace; `pre` is run by name, on master):
#   pre    the master state (2c67cebf): every OLD text the FIX replaces is present once
#          (spec, errata, root_procedures.in, verify.rs, kits.rs, create.rs), no NEW
#          text, no E93-E95.
#   spec   the spec delta applied: every NEW text present once, the OLD ones gone,
#          E93, E94 and E95 present once, TRACE's sweep-1122 section holds the six new
#          row names and trace-runs-rows.txt lists the three printed ones.
#   code   the code delta applied: verify.rs holds both clauses once, kits.rs reads
#          `card.hot.or(card.chain_hot)` at the heir-lists-parent check, create.rs
#          sets chain_hot from `base.child` alone, root_procedures.in holds the new
#          paragraph, the old ones gone.
#   rows   the seven rows by exact name with nextest (six new, plus the unchanged
#          p13s_at4_passphrase_unchecked_runs); fails unless 7 run and 7 pass.
#   trace  python3 scripts/trace-quote-check.py and scripts/trace-runs-check.py.
#   manual-pre | manual-post  (run by name) the toolkit manual's 45-mr.md given in
#          $TOOLKIT_MANUAL: FIX section 1.6 and 4.6's OLD texts present once (pre,
#          toolkit 3f47a416) or NEW texts present once (post, the lockstep PR's head).
#
# Does NOT cover: the full suite, the doc tests, clippy, fmt, the doc job, vendor
# freshness, the Windows, macOS and regtest CI jobs; the toolkit's own CI for the
# manual change (its doc-flag-lint mutation self-test) and the ci/toolkit-manual.rev
# bump; the mutants named in the FIX rows (run by the builder, FIX section 6); the
# whole-diff review; whether the PROPOSED texts are the right product wording (the
# architect confirms); the out-of-scope finding of FIX section 8.
#
# Usage: scripts/sweep-1122-fix-gate.sh [pre|spec|code|rows|trace|manual-pre|manual-post ...]
#   env TOOLKIT_MANUAL=<45-mr.md>   for the manual stages.

set -u
cd "$(dirname "$0")/.." || exit 2
export PATH="$HOME/.cargo/bin:$PATH"
stages="${*:-spec code rows trace}"
fail=0
has() { case " $stages " in *" $1 "*) return 0;; esac; return 1; }

ROWS="sw1122_verify_only_filled_kept_record_text sw1122_verify_only_filled_kept_record_runs sw1122_addendum_heir_lists_hot_parent_hot_seat sw1122_addendum_heir_lists_hot_parent_no_hot_seat sw1122_addendum_names_seatless_hot_parent fj3_at66_runs_as_printed"
PRINTED="sw1122_verify_only_filled_kept_record_text sw1122_verify_only_filled_kept_record_runs fj3_at66_runs_as_printed"
KEPT="p13s_at4_passphrase_unchecked_runs"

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
CL1 = "(where this card declares no master fingerprint for that seat, only the device record this kit keeps for it, never a new export: nothing checks a new export's passphrase there, and a wrong one gives another key that its own value ties)"
CL2 = CL1.replace("for that seat,", "for a seat,")
S11_OLD = "seed prints on its seed line, or on its device record's line; for a sealed"
S11_NEW = "seed prints on its seed line, or on its device record's line " + CL1 + "; for a sealed"
S12_OLD = "prints on their seed lines, or on their device records' lines; for a sealed"
S12_NEW = "prints on their seed lines, or on their device records' lines " + CL2 + "; for a sealed"
S13_NEW = "The parenthesis after \"device record's line\" (and \"device records' lines\") names the kept record"
S21_NEW = "On an addendum (`create --addendum-to`) the hot child is the chain's, whose hot entry is the live base card's (§5d *An addendum's bundle list and hot flags*), and `create` refuses the same way, with no override, an heir role that lists its parent: with the first reason when that card's hot child fills a hot seat, with the second when it does not (owner ruling 2026-11-22; errata E94)."
AT66_OLD = "If it is forgotten, run `mr lost-or-stolen` with every card in your kit (the live card as the card, each other with `--card`) and `--destroyed root`: a root without its passphrase backs nothing, like a burned one"
AT66_NEW = "If it is forgotten, run `mr lost-or-stolen MR1_CARD --destroyed root --root-letters LETTERS --card OTHER_CARD --held SEATS --network NET --height H --time T`, with every card in your kit (the live card as MR1_CARD, each other with `--card OTHER_CARD`), `--root-letters LETTERS` being the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed, the rest as `mr procedure something-is-lost-or-stolen-first-steps` says: a root without its passphrase backs nothing, like a burned one"
E = ["## E93 (erratum): `verify`'s only-filled line names the kept device record",
     "## E94 (erratum): an addendum refuses an heir that lists the hot child's parent (owner ruling 2026-11-22)",
     "## E95 (erratum): the forgotten-passphrase page prints its whole `mr lost-or-stolen` command"]
TSEC = "## FIX sweep-1122 (errata E93, E94, E95)"
bad = 0
def want(text, s, n, what):
    global bad
    c = text.count(norm(s))
    if c != n:
        print(f"FAIL: {what}: found {c}, want {n}"); bad = 1
    else:
        print(f"ok: {what} ({n})")
if mode == "pre":
    want(spec, S11_OLD, 1, "S1-1 old"); want(spec, S11_NEW, 0, "S1-1 new absent")
    want(spec, S12_OLD, 1, "S1-2 old"); want(spec, S12_NEW, 0, "S1-2 new absent")
    want(spec, S13_NEW, 0, "S1-3 new absent"); want(spec, S21_NEW, 0, "S2-1 new absent")
    want(spec, AT66_OLD, 2, "AT66 old (S3-1 page, S3-2 quote)"); want(spec, AT66_NEW, 0, "AT66 new absent")
    for h in E: want(err, h, 0, f"{h[:8]} absent")
    want(trace, TSEC, 0, "TRACE section absent")
else:
    want(spec, S11_OLD, 0, "S1-1 old gone"); want(spec, S11_NEW, 1, "S1-1 new")
    want(spec, S12_OLD, 0, "S1-2 old gone"); want(spec, S12_NEW, 1, "S1-2 new")
    want(spec, S13_NEW, 1, "S1-3 new"); want(spec, S21_NEW, 1, "S2-1 new")
    want(spec, AT66_OLD, 0, "AT66 old gone"); want(spec, AT66_NEW, 2, "AT66 new (S3-1 page, S3-2 quote)")
    for h in E: want(err, h, 1, h[:8])
    want(trace, TSEC, 1, "TRACE sweep-1122 section")
    if trace.count(TSEC) == 1:
        sec = trace[trace.index(TSEC):]
        nxt = sec.find(" ## ", 1)
        sec = sec[:nxt] if nxt > 0 else sec
        for r in rows:
            want(sec, f"| {r} |", 1, f"TRACE row {r}")
    want(trace, "| fj3_at66_completed_by_refusals |", 0, "old row name gone from TRACE")
    for r in printed:
        c = runs.count(f'["{r}", "printed"]')
        print(("ok" if c == 1 else "FAIL") + f": trace-runs-rows printed {r} ({c})"); bad |= c != 1
    c = runs.count('"fj3_at66_completed_by_refusals"')
    print(("ok" if c == 0 else "FAIL") + f": old row gone from trace-runs-rows ({c})"); bad |= c != 0
sys.exit(bad)
PY
}

codecheck() { # $1 = pre | post
python3 -I - "$1" <<'PY'
import re, sys
mode = sys.argv[1]
def norm(s): return re.sub(r"\s+", " ", s)
def read(p): return norm(open(p, encoding="utf-8").read())
ver = read("crates/mr-codec/src/app/verify.rs")
kits = read("crates/mr-codec/src/kits.rs")
cre = read("crates/mr-codec/src/app/create.rs")
proc = open("crates/mr-codec/src/root_procedures.in", encoding="utf-8").read()
CL1 = "(where this card declares no master fingerprint for that seat, only the device record this kit keeps for it, never a new export: nothing checks a new export's passphrase there, and a wrong one gives another key that its own value ties)"
CL2 = CL1.replace("for that seat,", "for a seat,")
V1_OLD = "or on its device record's line; {HEIR_FALLBACK}"
V2_OLD = "or on their device records' lines; {HEIR_FALLBACK}"
V1_NEW = "or on its device record's line " + CL1 + "; {HEIR_FALLBACK}"
V2_NEW = "or on their device records' lines " + CL2 + "; {HEIR_FALLBACK}"
K_OLD = "if let Some(h) = card.hot { if let Some(r) = roles .iter() .find(|r| r.role.is_heir_kind() && r.lists_letter(h.parent))"
K_NEW = "if let Some(h) = card.hot.or(card.chain_hot) { if let Some(r) = roles .iter() .find(|r| r.role.is_heir_kind() && r.lists_letter(h.parent))"
C_OLD = "if let (Some(e), Some(h)) = (base.child, base.hot_seat()) { kc.chain_hot = Some(mr_codec::kits::KitHot { seat: Some(h),"
C_NEW = "if let Some(e) = base.child { kc.chain_hot = Some(mr_codec::kits::KitHot { seat: base.hot_seat(),"
P_OLD = """spend. If it is forgotten, run `mr lost-or-stolen` with every card in
your kit (the live card as the card, each other with `--card`) and
`--destroyed root`: a root without its passphrase backs nothing, like a
burned one."""
P_NEW = """spend. If it is forgotten, run `mr lost-or-stolen MR1_CARD --destroyed
root --root-letters LETTERS --card OTHER_CARD --held SEATS --network NET
--height H --time T`, with every card in your kit (the live card as
MR1_CARD, each other with `--card OTHER_CARD`), `--root-letters LETTERS`
being the `--root-letters` values of the line "later cards …" in the kit
notes of this set's newest card, as printed, the rest as `mr procedure
something-is-lost-or-stolen-first-steps` says: a root without its
passphrase backs nothing, like a burned one."""
bad = 0
def want(text, s, n, what, raw=False):
    global bad
    c = text.count(s if raw else norm(s))
    if c != n:
        print(f"FAIL: {what}: found {c}, want {n}"); bad = 1
    else:
        print(f"ok: {what} ({n})")
o, n = (1, 0) if mode == "pre" else (0, 1)
want(ver, V1_OLD, o, "verify.rs singular old"); want(ver, V1_NEW, n, "verify.rs singular new")
want(ver, V2_OLD, o, "verify.rs plural old"); want(ver, V2_NEW, n, "verify.rs plural new")
want(kits, K_OLD, o, "kits.rs heir check old"); want(kits, K_NEW, n, "kits.rs heir check new")
want(cre, C_OLD, o, "create.rs chain_hot old"); want(cre, C_NEW, n, "create.rs chain_hot new")
want(proc, P_OLD, o, "root_procedures.in AT66 old (exact lines)", raw=True)
want(proc, P_NEW, n, "root_procedures.in AT66 new (exact lines)", raw=True)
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
CL1 = "(where this card declares no master fingerprint for that seat, only the device record this kit keeps for it, never a new export: nothing checks a new export's passphrase there, and a wrong one gives another key that its own value ties)"
CL2 = CL1.replace("for that seat,", "for a seat,")
OLD = [("verify` with that seat's seed prints on its seed line, or on its device record's line; for a sealed", 1),
       ("their seed lines, or on their device records' lines; …)``). A seat whose", 1),
       ("If it is forgotten, run `mr lost-or-stolen` with every card in your kit (the live card as the card, each other with `--card`) and `--destroyed root`: a root without its passphrase backs nothing, like a burned one", 2)]
NEW = [("verify` with that seat's seed prints on its seed line, or on its device record's line " + CL1 + "; for a sealed", 1),
       ("their seed lines, or on their device records' lines " + CL2 + "; …)``). A seat whose", 1),
       ("If it is forgotten, run `mr lost-or-stolen MR1_CARD --destroyed root --root-letters LETTERS --card OTHER_CARD --held SEATS --network NET --height H --time T`, with every card in your kit (the live card as MR1_CARD, each other with `--card OTHER_CARD`), `--root-letters LETTERS` being the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed, the rest as `mr procedure something-is-lost-or-stolen-first-steps` says: a root without its passphrase backs nothing, like a burned one", 2)]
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
  mkdir -p target; out=$(mktemp -p target sw1122-rows.XXXXXX)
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
