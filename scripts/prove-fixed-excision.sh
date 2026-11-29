#!/usr/bin/env bash
# prove-fixed-excision.sh <path-to-mr-binary>
#
# Intended case (spec section 15): FIXED was the second refuge mode, chosen by
# a `fixed` line in a `--shapes` block, and a creator who held no seat of a
# refuge could still make it by passing `--accept-creator-cannot-spend`; now
# every refuge is ETERNAL, a `fixed` line is refused as any unknown block key,
# a refuge its creator can never spend is refused with a why line and no
# override, and the flag is an unknown argument (exit 2) in `create` and
# `upgrade`, so a holder can no longer make a refuge they cannot spend.
#
# It runs the real binary on the fixture Q inputs of the plan (QMS, QMSF, the
# no-creator case) that reached FIXED before, asserts the new behaviour, and
# asserts the controls that must not change. One PASS/FAIL line per case, then
# a total; exit 1 on any FAIL. Against a binary built from the plan base the
# excision cases FAIL and the controls PASS.
set -u
MR=${1:?usage: prove-fixed-excision.sh <mr-binary>}
[ -x "$MR" ] || { echo "not executable: $MR" >&2; exit 2; }
W=$(mktemp -d "${TMPDIR:-/scratch/cache}/prove-fixed.XXXXXX") || exit 2
trap 'rm -rf "$W"' EXIT

A="abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about"
H="legal winner thank year wave sausage worth useful legal winner thank yellow"
K0="@0=[73c5da0a/270028'/1'/0']tpubDCmd3DF5NCwVU66Y91PuGZPQTX2syRoWJ7uKava8bwmUEQii1FbxG3A15or8SqKqRL46RRd2jdy95CkoUNXFZ5e7bqHh4nMQvefXGQ8hC39"
K1="@1=[b8688df1/270028'/1'/1']tpubDDBaBg1mkcLSAHWW7W3VH5hHaXpugFPDdvbYM1hXFgsyxsw8HJsuDWaTGkk8JthcLHojk6CZwxoMWq2KfNRcgsctVFjXeh4BoVv4h3YveNa"
WHY="why: there is no legitimate use for a refuge its creator can never spend, so this refusal has no override; if the aim is cheaper spending for an heir, have the heir sweep the funds to a cheaper wallet when their path unlocks"
HEAD0="mr: refuge 1 \"Bob's\" has no seat of creator alice's, and no spending path of it has only seeds alice can regrow from a plate in alice's kit: once it is funded, alice can never spend it or take it back"
NOCREATOR="mr: no role is the creator: add \`--role NAME=creator:LETTERS\`, or, when \`--root\` or \`--root-letters\` lets the creator regrow a spending path of every refuge, \`--role NAME=creator\`"
FIXEDREFUSAL="mr: \`--shapes\` line 1 (block 0): \`fixed\` is not a block key: template, preset, slots, epochs, delta-blocks, delta-seconds, anchor-height, anchor-time, own-wallet, name"

# QMS: two named blocks (the plan's QMS; block 1 has no seat @0).
printf '%s\n' 'name Family' \
  'template wsh(or_d(pk(@0),and_v(v:pkh(@1),after(1260000))))' \
  'slots none' 'delta-blocks 52560' '' "name Bob's" \
  'template wsh(and_v(v:pk(@1),after(1260000)))' \
  'slots none' 'delta-blocks 52560' >"$W/qms.shapes"
# The same with a `fixed` line, the key the excision removes.
{ echo fixed; cat "$W/qms.shapes"; } >"$W/fixed.shapes"

TOTAL=0 FAILS=0 OUT="" ERR="" RC=0
# create <shapes> <alice-role> [extra args...]: runs the QMS command line.
create() {
  local shapes=$1 alice=$2; shift 2
  CREATE_ARGS=(create --shapes "$shapes" --network regtest --height 973352
    --time 1793000000 --no-other-cards-on-these-paths
    --accept-12-word 1 --accept-12-word 2 --keys "$K0" "$K1"
    --seeds "$A,$H" --role "$alice" --role bob=cosigner:H "$@")
  OUT=$("$MR" "${CREATE_ARGS[@]}" 2>"$W/err" </dev/null); RC=$?
  ERR=$(cat "$W/err")
}
last() { printf '%s\n' "$1" | tail -n "${2:-1}"; }
check() { # name, condition result (0 = holds)
  TOTAL=$((TOTAL + 1))
  if [ "$2" -eq 0 ]; then echo "PASS $1"; else echo "FAIL $1"; FAILS=$((FAILS + 1)); fi
}
nocard() { ! printf '%s\n' "$OUT" | grep -q mr1; }
eq() { [ "$1" = "$2" ]; }

# 1. W-LOUD: creator alice holds no seat of refuge 1 -> exit 1, main line then
#    the why line last, no card on stdout.
create "$W/qms.shapes" alice=creator:A
eq "$RC" 1 && eq "$(last "$ERR" 2)" "$HEAD0
$WHY" && nocard; check "wloud-refused-with-why-last" $?

# 2. ... and offers no override: the only stderr line mentioning "override" is
#    the why line itself.
n=$(printf '%s\n' "$ERR" | grep -c override)
[ "$n" -eq 1 ] && eq "$(printf '%s\n' "$ERR" | grep override)" "$WHY"; check "wloud-offers-no-override" $?

# 3. The flag is an unknown argument (exit 2), also when it would have made 1 pass.
create "$W/qms.shapes" alice=creator:A --accept-creator-cannot-spend
pos=${#CREATE_ARGS[@]}   # mr is position 0, create 1: the last arg sits at ${#}
eq "$RC" 2 && eq "$(printf '%s\n' "$ERR" | head -n1)" "error: unexpected argument at position $pos (not echoed)" && nocard; check "create-flag-is-unknown-argument" $?

# 4. mr create / mr upgrade --help no longer mention the flag.
"$MR" create --help 2>&1 | grep -q accept-creator-cannot-spend; check "create-help-lacks-flag" $((1 - $?))
"$MR" upgrade --help 2>&1 | grep -q accept-creator-cannot-spend; check "upgrade-help-lacks-flag" $((1 - $?))
"$MR" upgrade --accept-creator-cannot-spend </dev/null >/dev/null 2>"$W/err"; rc=$?
eq "$rc" 2 && head -n1 "$W/err" | grep -q '^error: unexpected argument at position 2 (not echoed)$'; check "upgrade-flag-is-unknown-argument" $?

# 5. A `fixed` line is refused as any unknown block key, exit 1, nothing on stdout.
create "$W/fixed.shapes" alice=creator:A,H
eq "$RC" 1 && eq "$(last "$ERR")" "$FIXEDREFUSAL" && nocard; check "shapes-fixed-line-refused" $?

# 6. The bare-creator remedy names the roots (no role is the creator).
create "$W/qms.shapes" alice=cosigner:A
eq "$RC" 1 && eq "$(last "$ERR")" "$NOCREATOR"; check "no-creator-remedy-names-roots" $?

# Controls (must be unchanged by the excision).
# 7. QMSF: alice holds a seat of every refuge -> exit 0, the pinned set id.
create "$W/qms.shapes" alice=creator:A,H
eq "$RC" 0 && printf '%s\n' "$OUT" | grep -qx 'set id: 85a1f858a1609aec'; check "control-qmsf-makes-card-set-id-85a1f858a1609aec" $?
# 8. The refuge names are not stored on the card: the same run with the name
#    lines removed gives the same set id.
grep -v '^name ' "$W/qms.shapes" >"$W/plain.shapes"
create "$W/plain.shapes" alice=creator:A,H
eq "$RC" 0 && printf '%s\n' "$OUT" | grep -qx 'set id: 85a1f858a1609aec'; check "control-names-not-on-card" $?
# 9. Plain help still works and lists the roles flag.
"$MR" create --help 2>&1 | grep -q -- '--role'; check "control-create-help-has-role" $?

echo "TOTAL: $((TOTAL - FAILS)) PASS, $FAILS FAIL of $TOTAL"
[ "$FAILS" -eq 0 ]
