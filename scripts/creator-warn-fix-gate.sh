#!/usr/bin/env bash
# scripts/creator-warn-fix-gate.sh -- gate for design/FIX_creator_cannot_spend_warn.md
# (W-LOUD warns instead of refusing, in `create` and `upgrade`; owner ruling
# 2026-11-05).
#
# Stages (no argument runs b c d e; `pre` and `a` are run by name):
#   pre  the master state: every OLD text the FIX replaces is present, so the
#        FIX's old-text claims are checked against the tree it edits.
#   a    full suite: `cargo nextest run --locked --workspace --all-targets`.
#   b    spec delta: every NEW text is present and every OLD text absent in the
#        spec, the codec API spec, the errata (E69) and TRACE; the refusal code
#        (`creator_refusal`, `CreatorRefusal`, `CreatorCannotSpend`) is gone
#        from crates/ and scripts/api-stub/. The spec's §15 (FIXED excision,
#        W54) is history (FIX §1.5): the old why line is checked absent
#        outside it and present in it.
#   c    the RED rows' CLI half: builds `mr` (`cargo build --locked --bin mr`,
#        or uses $MR) and runs FIX section 5's commands, asserting each row's
#        expected output. On master the warn rows FAIL and the controls PASS.
#   d    CI's trace checks (trace-quote-check, trace-runs-check) and
#        `bash ci/code-docs-check.sh`, and `scripts/w14s2-plan/inventory.py` with
#        `test_inventory.py` (whole-diff s1 I-1).
#   e    the FIX document's own gate-owned claims: this script is exempt-listed
#        and the document names it.
#
# Does NOT cover: the library half of the RED rows (`w14s2_typed_failure_kind`,
# `w14s2_typed_matches_print`; they run in stage a); the toolkit manual change
# (the toolkit's own CI and doc-flag-lint mutation self-test, and the
# ci/toolkit-manual.rev bump after the manual PR merges); clippy, fmt, doc,
# Windows, macOS and regtest CI jobs; the mutation gate; the whole-diff review;
# the wallet side (refugium-wallet's pin bump and Warning D); whether the
# prose of a rustdoc comment is right; the old plan/process scripts
# (prove-fixed-excision.sh, plan-fixed-excision-*), which are hand-run records
# of the retired plan and are not in CI.
#
# Usage: scripts/creator-warn-fix-gate.sh [pre|a|b|c|d|e ...]
#   env MR=/path/to/mr   use this binary for stage c instead of building one.

set -u
cd "$(dirname "$0")/.." || exit 2
export PATH="$HOME/.cargo/bin:$PATH"

stages="${*:-b c d e}"
fail=0
echo "cargo: $(cargo --version)"

has() { case " $stages " in *" $1 "*) return 0;; esac; return 1; }

# ---------------------------------------------------------------- python text checks
textcheck() { # $1 = pre | post
python3 -I - "$1" <<'PY'
import re, sys
mode = sys.argv[1]
def norm(s): return re.sub(r"\s+", " ", s)
def read(p): return norm(open(p, encoding="utf-8").read())
spec = read("design/SPEC_refugium_mr1.md")
api = read("design/SPEC_mr_codec_api.md")
err = read("design/SPEC_ERRATA_mr_v0_1.md")
trace = read("design/TRACE_mr_v0_1.md")
plan = read("design/SPEC_w14_stage2_plan_analysis.md")
# §15 is a history record that stays (FIX §1.5): the why line is OLD outside it, kept in it.
H15 = "## 15. FIXED excision and the creator-cannot-spend refusal (W54, W70)"
H16 = "## 16. W-14 stage 2 S2: unlock order and epoch rules"
if spec.count(H15) != 1 or spec.count(H16) != 1 or spec.index(H15) > spec.index(H16):
    print("spec §15/§16 headings not found once each, in order"); sys.exit(1)
spec15 = spec[spec.index(H15):spec.index(H16)]
spec_live = spec[:spec.index(H15)] + spec[spec.index(H16):]

# (file text, label, old strings that must be gone, new strings that must be present)
OLD = [
 (spec, "spec 5c W-LOUD bullet", "`create` and `upgrade` refuse (exit 1), with no override (W54; §15; errata E67)"),
 (spec_live, "spec 5c why line (outside §15)", "why: there is no legitimate use for a refuge its creator can never spend, so this refusal has no override"),
 (spec, "spec 5c upgrade sentence", "holds no seat of a refuge is refused. The check reads the roles as given"),
 (spec, "spec 5c kit notes", "its W-REGROW text when it has one (*A refuge the creator holds no seat of*, above; W-LOUD refuses the run, §15)."),
 (spec, "spec role-check order", "then the refuges the creator holds no seat of (W-LOUD, above), the last role check."),
 (spec, "spec 7 create", "the last role check is W-14 stage 2's refuges the creator holds no seat of, W-LOUD's refusal and W-REGROW's warning, §5c);"),
 (api, "api 3.7 why", "must read W-LOUD's refusal by its kind, not its text."),
 (api, "api kits", "the W-LOUD refusal returns no kits."),
 (api, "api FailureKind row", "| `FailureKind` | `CreatorCannotSpend { refuges }` |"),
 (api, "api table row 5", "W-LOUD's refusal | `RefugeView::seats`"),
 (api, "api GUI consent", "the W-LOUD refusal, which no consent overrides (mr spec §15)"),
 (trace, "TRACE fixture note", "refused by W-LOUD"),
 (trace, "TRACE typed row", "CreatorCannotSpend"),
 (trace, "TRACE two-refuge row", "take it back (refuges 2 too)"),
 (trace, "TRACE wregrow_addendum row", "exit 1, W-LOUD's refusal (no seat of it is root-made"),
 (trace, "TRACE callback row", "early W-LOUD and invalid-role refusals"),
 (trace, "TRACE matches_print row", "QMS (refused)"),
 (spec, "spec L16154 bare creator", "off `--root` (since W54, only on a later card whose `--root-letters` let the creator regrow a spending path of every refuge it checks), the"),
 (api, "api creator row Never", "`Never` (the run is refused, so no returned view holds it; mr spec §15, errata E67)"),
 (trace, "TRACE wregrow_addendum gina leg", "exit 1, stderr's last two lines W-LOUD's refusal for refuge 0 and its why"),
 (trace, "TRACE wloud_flag row", "QMS: exit 1, W-LOUD's refusal and its why, no override line"),
 (trace, "TRACE wloud_upgrade row", "U1's `upgrade`: exit 1,"),
 (trace, "TRACE matches_print creator source", "`RefugeView::creator` from stderr's W-REGROW line for that refuge"),
 (trace, "TRACE matches_print variants", "`CreatorVerdict` Holds (X), Regrow (RG1, RG2);"),
 (plan, "plan L478 create_typed", "Its CreatorCannotSpend refusal (W-LOUD) has no override, so no consent permits a retry of the same inputs (W54; mr spec §15, errata E67). Other refusals retain their normal gates."),
]
NEW = [
 (spec15, "spec §15 keeps the why line (history)", "why: there is no legitimate use for a refuge its creator can never spend, so this refusal has no override"),
 (spec, "spec 5c W-LOUD bullet", "**W-LOUD**, when no spending path of the refuge has every seat in S(creator): on stderr \"warning: <text>\", and the same text without \"warning: \" in the creator's kit notes, at W-REGROW's place, <text> being \"refuge <k><q> has no seat of creator <c>'s, and no spending path of it has only seeds <c> can regrow from a plate in <c>'s kit: once it is funded, <c> can never spend it or take it back\", <k>, <q> and <c> as above. `create` and `upgrade` go on: the owner's ruling of 2026-11-05, \"a creator can never open refuge shouldn't be categorically excluded, just warned about\" (errata E69, reversing E67 item 3 and item 5's `upgrade` sentence). No flag is taken: `create` and `upgrade` take no `--accept-creator-cannot-spend` and the typed request has no `accept_creator_cannot_spend` field, and a run given it is refused by the argument parser as any unknown flag is, exit 2, \"unexpected argument at position <p> (not echoed)\" (§7, *The argument parser's errors*)."),
 (spec, "spec 5c upgrade sentence", "holds no seat of a refuge prints W-LOUD. The check reads the roles as given"),
 (spec, "spec 5c kit notes", "its W-REGROW or W-LOUD text when it has one (*A refuge the creator holds no seat of*, above)."),
 (spec, "spec role-check order", "order of the roles (*default*, E37), the last role check."),
 (spec, "spec 7 create", "a role refusal prints no card; W-14 stage 2's refuges the creator holds no seat of print W-LOUD's or W-REGROW's warning, §5c);"),
 (err, "errata E69", "## E69 (erratum): W-LOUD warns (owner 2026-11-05)"),
 (trace, "TRACE fixture note", "warned by W-LOUD"),
 (spec, "spec L16154 bare creator", "off `--root`, the"),
 (plan, "plan L478 create_typed", "Actual create_typed runs on fully supplied frozen inputs. Its refusals retain their normal gates."),
 (api, "api creator row Never", "`Never` (W-LOUD: the creator can never spend it; the run warns; mr spec §5c, errata E69)"),
 (api, "api FailureKind first row", "| `FailureKind` | `ShapesLine { line, block }` | a `--shapes` `name` refusal |"),
 (trace, "TRACE matches_print creator source", "`RefugeView::creator` from stderr's W-REGROW or W-LOUD line for that refuge"),
 (trace, "TRACE matches_print variants", "`CreatorVerdict` Holds (X), Regrow (RG1, RG2), Never (QMS);"),
 (err, "errata E69 body", "It reverses E67 item 3 (W-LOUD refuses with no override), item 5's `upgrade` sentence, item 7's `CreatorVerdict::Never` doc and item 9's `FailureKind::CreatorCannotSpend` clause."),
]
bad = 0
if mode == "pre":
    for t, label, s in OLD:
        if s not in t: print("MISSING OLD", label, "->", s[:70]); bad += 1
else:
    for t, label, s in OLD:
        if s in t: print("OLD STILL PRESENT", label, "->", s[:70]); bad += 1
    for t, label, s in NEW:
        if s not in t: print("NEW MISSING", label, "->", s[:70]); bad += 1
print("textcheck", mode, "bad =", bad)
sys.exit(1 if bad else 0)
PY
}

gone() { # code that must no longer name the refusal
  local hits
  hits=$(grep -rn -E 'creator_refusal|CreatorRefusal|CreatorCannotSpend' crates/ scripts/api-stub/ || true)
  if [ -n "$hits" ]; then printf '%s\n' "$hits"; return 1; fi
  return 0
}

if has pre; then
  echo "== (pre) OLD texts present"
  if textcheck pre; then echo "PASS (pre)"; else echo "FAIL (pre)"; fail=1; fi
fi

if has a; then
  echo "== (a) cargo nextest run --locked --workspace --all-targets"
  if cargo nextest run --locked --workspace --all-targets; then echo "PASS (a)"; else echo "FAIL (a)"; fail=1; fi
fi

if has b; then
  echo "== (b) spec delta and code removal"
  ok=1
  textcheck post || ok=0
  gone || { echo "code still names the refusal"; ok=0; }
  if [ $ok -eq 1 ]; then echo "PASS (b)"; else echo "FAIL (b)"; fail=1; fi
fi

# ---------------------------------------------------------------- stage c
if has c; then
  echo "== (c) RED rows, CLI half"
  if [ -z "${MR:-}" ]; then
    cargo build --locked --bin mr >/dev/null 2>&1 || { echo "FAIL (c): build"; exit 1; }
    MR="${CARGO_TARGET_DIR:-$PWD/target}/debug/mr"
  fi
  [ -x "$MR" ] || { echo "FAIL (c): no binary $MR"; exit 1; }
  T=$(mktemp -d "${TMPDIR:-/scratch/cache}/creator-warn.XXXXXX") || exit 2
  trap 'rm -f "$T"/* 2>/dev/null; rmdir "$T" 2>/dev/null' EXIT

  A="abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about"
  H="legal winner thank year wave sausage worth useful legal winner thank yellow"
  K0="@0=[73c5da0a/270028'/1'/0']tpubDCmd3DF5NCwVU66Y91PuGZPQTX2syRoWJ7uKava8bwmUEQii1FbxG3A15or8SqKqRL46RRd2jdy95CkoUNXFZ5e7bqHh4nMQvefXGQ8hC39"
  K1="@1=[b8688df1/270028'/1'/1']tpubDDBaBg1mkcLSAHWW7W3VH5hHaXpugFPDdvbYM1hXFgsyxsw8HJsuDWaTGkk8JthcLHojk6CZwxoMWq2KfNRcgsctVFjXeh4BoVv4h3YveNa"
  KD="@1=[fef1645d/270028'/1'/1']tpubDC6dDj85nGwmN9agYt8kWTn5nXp59M1UEXJjT5VcsYys4XSnmxZS3YD3ygHsXLWuGh48yS34DJHg3GCcyVg146Xdddzyc2KN6rzbwxjB6VH"
  KG="@2=[726e9201/270028'/1'/2']tpubDDDpwkC6qnqbDtZTfXPJjUemWixSErXBbeBE6eT68avbJWf8uExPASj4ZLecx48bboNbTc1sjsNgMrrAwxm4ajaihkF2SMEdFqFWr62DTAX"
  RN="mr1q2qyqggqpz06hkvsyppqqxpxpgnxjacqqqe4gqhsjecmvvmlautyt5he0cl8ja2ql29"
  U1A="md1f55hmpqpqztvywz2sqrqjv62dsqyeeuq95qxey5x6z4q3s3krkdna72cynnmjxtyqxejl"
  U1B="md1f55hmpqt33dhsd3la8n8zvlm6wzrdsjuu5a5fhnycdy3rrelqvpvnaechsmqkr743e06k"
  U1C="md1f55hmpqk8n5s2u2v86xny78upgqv829783l4kcl30hk0nl007t2szq9hueuyag5kh2m"
  QF=(--network regtest --height 973352 --time 1793000000)

  printf 'name Family\ntemplate wsh(or_d(pk(@0),and_v(v:pkh(@1),after(1260000))))\nslots none\ndelta-blocks 52560\n\nname Bob'"'"'s\ntemplate wsh(and_v(v:pk(@1),after(1260000)))\nslots none\ndelta-blocks 52560\n' > "$T/qms.shapes"
  { cat "$T/qms.shapes"; printf '\ntemplate wsh(and_v(v:pk(@1),after(1312560)))\nslots none\ndelta-blocks 52560\n'; } > "$T/qms3.shapes"
  printf 'template wsh(and_v(v:pk(@1),after(1260000)))\nslots none\ndelta-blocks 52560\n' > "$T/rg3.shapes"
  printf 'template wsh(and_v(v:pk(@2),after(1260000)))\nslots none\ndelta-blocks 52560\n\ntemplate wsh(and_v(v:pk(@1),after(1260000)))\nslots none\ndelta-blocks 52560\n\ntemplate wsh(and_v(v:pk(@2),after(1312560)))\nslots none\ndelta-blocks 52560\n' > "$T/rgm.shapes"
  printf 'template wsh(and_v(v:pk(@1),and_v(v:pk(@2),after(1260000))))\nslots none\ndelta-blocks 52560\n' > "$T/gina.shapes"

  qms()  { "$MR" create --shapes "$1" "${QF[@]}" --no-other-cards-on-these-paths --accept-12-word 1 --accept-12-word 2 --keys "$K0" "$K1" --seeds "$A,$H" --role alice=creator:A --role bob=cosigner:H "${@:2}"; }
  qsg()  { "$MR" create 'wsh(and_v(v:pk(@0),after(1260000)))' --delta-blocks 52560 "${QF[@]}" --preset none --no-other-cards-on-these-paths --accept-12-word 1 --keys "$K0" --seeds "$A" --role alice=creator --role dana=cosigner:A "$@"; }
  u1()   { "$MR" upgrade "$U1A" "$U1B" "$U1C" --network signet --height 323000 --time 1793000000 --no-other-cards-on-these-paths --preset none --delta-blocks 52560 --seat-map H --role alice=creator --role dana=cosigner:H "$@"; }
  rg3()  { "$MR" create --network testnet --addendum-to "$RN" --no-other-addenda --shapes "$1" --keys "$KD" "${@:2}" --no-other-cards-on-these-paths --height 1000000 --time 1900000000; }
  order() { "$MR" create 'wsh(pk(@0/**))' "${QF[@]}" --preset none --no-other-cards-on-these-paths --accept-12-word 1 --keys "$K0" --seeds "$A" --role alice=creator --role dana=heir:A; }

  go() { # name, then the command; saves rc, out, err
    local n=$1; shift
    "$@" >"$T/$n.out" 2>"$T/$n.err" </dev/null
    echo $? >"$T/$n.rc"
  }
  rc() { cat "$T/$1.rc"; }
  W() { # the warning line: $1 = "<k><q>"
    printf 'refuge %s has no seat of creator alice'"'"'s, and no spending path of it has only seeds alice can regrow from a plate in alice'"'"'s kit: once it is funded, alice can never spend it or take it back' "$1"
  }
  once_err() { [ "$(grep -cxF -- "warning: $(W "$2")" "$T/$1.err")" -eq 1 ]; }
  once_out() { [ "$(grep -cxF -- "    $(W "$2")" "$T/$1.out")" -eq 1 ]; }
  clean() { ! grep -q '^why:' "$T/$1.err" && ! grep -q '^mr: refuge' "$T/$1.err" && ! grep -q 'too)' "$T/$1.err"; }
  row() { # label, then the test condition as a command
    local l=$1; shift
    if "$@"; then echo "  ok   $l"; else echo "  FAIL $l"; cfail=1; fi
  }
  cfail=0

  go qms qms "$T/qms.shapes"
  go qms3 qms "$T/qms3.shapes"
  go qsg qsg
  go qmsflag qms "$T/qms.shapes" --accept-creator-cannot-spend
  go u1 u1
  go u1flag u1 --accept-creator-cannot-spend
  go rgm rg3 "$T/rgm.shapes" "$KG" --role alice=creator:B --role bob=cosigner:D --role gina=cosigner:G --root-letters B,D --word1 @2=grief
  go rg3n rg3 "$T/rg3.shapes" --role alice=creator:B --role bob=cosigner:D
  go gina rg3 "$T/gina.shapes" "$KG" --role alice=creator:B --role bob=cosigner:D --role gina=cosigner:G --root-letters B,D --word1 @2=grief
  go rg3 rg3 "$T/rg3.shapes" --role alice=creator:B --role bob=cosigner:D --root-letters B,D
  go order order

  # w14s2_wloud_refused
  row "w14s2_wloud_refused QMS exit 0"                  test "$(rc qms)" = 0
  row "w14s2_wloud_refused QMS warning once on stderr"  once_err qms '1 "Bob'"'"'s"'
  row "w14s2_wloud_refused QMS kit-notes line once"     once_out qms '1 "Bob'"'"'s"'
  row "w14s2_wloud_refused QMS no why/mr:/too line"     clean qms
  row "w14s2_wloud_refused QMS card on stdout"          grep -q '^card (2 chunks):' "$T/qms.out"
  row "w14s2_wloud_refused QMS3 exit 0"                 test "$(rc qms3)" = 0
  row "w14s2_wloud_refused QMS3 refuge 1 once"          once_err qms3 '1 "Bob'"'"'s"'
  row "w14s2_wloud_refused QMS3 refuge 2 once"          once_err qms3 2
  row "w14s2_wloud_refused QMS3 no why/mr:/too line"    clean qms3
  row "w14s2_wloud_refused QSG exit 0"                  test "$(rc qsg)" = 0
  row "w14s2_wloud_refused QSG refuge 0 once"           once_err qsg 0
  # w14s2_wloud_flag, w14s2_wloud_flag_two_refuges
  row "w14s2_wloud_flag QMS+flag exit 2 (control)"      test "$(rc qmsflag)" = 2
  row "w14s2_wloud_flag QMS+flag parser line (control)" test "$(head -n1 "$T/qmsflag.err")" = "error: unexpected argument at position 24 (not echoed)"
  row "w14s2_wloud_flag QMS no override line"           test "$(grep -c -i 'override' "$T/qms.err")" = 0
  row "w14s2_wloud_flag_two_refuges refuge 1 line before refuge 2 line" \
      test "$(grep -nxF -- "warning: $(W '1 "Bob'"'"'s"')" "$T/qms3.err" | cut -d: -f1)" -lt "$(grep -nxF -- "warning: $(W 2)" "$T/qms3.err" | cut -d: -f1)"
  # w14s2_wloud_upgrade
  row "w14s2_wloud_upgrade U1 exit 0"                   test "$(rc u1)" = 0
  row "w14s2_wloud_upgrade U1 warning once on stderr"   once_err u1 0
  row "w14s2_wloud_upgrade U1 kit-notes line once"      once_out u1 0
  row "w14s2_wloud_upgrade U1 no why/mr: line"          clean u1
  row "w14s2_wloud_upgrade U1+flag exit 2 (control)"    test "$(rc u1flag)" = 2
  row "w14s2_wloud_upgrade U1+flag parser line (control)" test "$(head -n1 "$T/u1flag.err")" = "error: unexpected argument at position 22 (not echoed)"
  # w14s2_wloud_wregrow_mixed_order
  row "w14s2_wloud_wregrow_mixed_order RGM exit 0"      test "$(rc rgm)" = 0
  row "w14s2_wloud_wregrow_mixed_order RGM three adjacent lines, refuge order" \
      bash -c 'f=$1; n=$(grep -n "^warning: refuge 0 has no seat" "$f" | cut -d: -f1); [ -n "$n" ] && sed -n "$((n+1))p" "$f" | grep -q "^warning: refuge 1 has no seat of creator alice.s: alice cannot spend it with a seed of their own" && [ "$(sed -n "$((n+2))p" "$f" | cut -c1-29)" = "warning: refuge 2 has no seat" ]' _ "$T/rgm.err"
  row "w14s2_wloud_wregrow_mixed_order RGM W-LOUD 0 once" once_err rgm 0
  row "w14s2_wloud_wregrow_mixed_order RGM W-LOUD 2 once" once_err rgm 2
  row "w14s2_wloud_wregrow_mixed_order RGM no why/mr: line" clean rgm
  # w14s2_wregrow_addendum
  row "w14s2_wregrow_addendum RG3 exit 0 (control)"     test "$(rc rg3)" = 0
  row "w14s2_wregrow_addendum RG3 W-REGROW refuge 0 (control)" grep -q '^warning: refuge 0 has no seat of creator alice.s: alice cannot spend it with a seed of their own' "$T/rg3.err"
  row "w14s2_wregrow_addendum RG3 no --root-letters exit 0" test "$(rc rg3n)" = 0
  row "w14s2_wregrow_addendum RG3 no --root-letters W-LOUD once" once_err rg3n 0
  row "w14s2_wregrow_addendum RG3 no --root-letters kit-notes line once" once_out rg3n 0
  row "w14s2_wregrow_addendum gina leg exit 0"          test "$(rc gina)" = 0
  row "w14s2_wregrow_addendum gina leg W-LOUD once"     once_err gina 0
  row "w14s2_wregrow_addendum gina leg no W-REGROW text" bash -c '! grep -q "alice cannot spend it with a seed of their own" "$1"' _ "$T/gina.err"
  # w14s2_wloud_order (control)
  row "w14s2_wloud_order exit 1 (control)"              test "$(rc order)" = 1
  row "w14s2_wloud_order last line (control)"           test "$(tail -n1 "$T/order.err")" = "mr: heir dana's kit would hold every seat: the heir never holds every seed"
  row "w14s2_wloud_order no W-LOUD line (control)"      bash -c '! grep -q "can never spend it" "$1"' _ "$T/order.err"

  if [ $cfail -eq 0 ]; then echo "PASS (c)"; else echo "FAIL (c)"; fail=1; fi
fi

if has d; then
  echo "== (d) CI trace checks and code-docs check"
  ok=1
  python3 scripts/trace-quote-check.py > /dev/null 2>&1 || { echo "trace-quote-check failed"; ok=0; }
  python3 scripts/trace-runs-check.py > /dev/null 2>&1 || { echo "trace-runs-check failed"; ok=0; }
  bash ci/code-docs-check.sh > /dev/null 2>&1 || { echo "code-docs-check failed"; ok=0; }
  python3 -I scripts/w14s2-plan/inventory.py > /dev/null 2>&1 || { echo "w14s2-plan inventory failed"; ok=0; }
  python3 -I scripts/w14s2-plan/test_inventory.py > /dev/null 2>&1 || { echo "w14s2-plan test_inventory failed"; ok=0; }
  if [ $ok -eq 1 ]; then echo "PASS (d)"; else echo "FAIL (d)"; fail=1; fi
fi

if has e; then
  echo "== (e) the FIX document names this script and the script is exempt-listed"
  ok=1
  grep -q 'scripts/creator-warn-fix-gate.sh' design/FIX_creator_cannot_spend_warn.md || { echo "FIX does not name the gate"; ok=0; }
  grep -q '^\^scripts/creator-warn-fix-gate\\\.sh\$$' ci/code-docs-exempt.txt || { echo "no exempt line"; ok=0; }
  if [ $ok -eq 1 ]; then echo "PASS (e)"; else echo "FAIL (e)"; fail=1; fi
fi

if [ $fail -eq 0 ]; then echo "GATE: PASS"; else echo "GATE: FAIL"; fi
exit $fail
