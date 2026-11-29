#!/bin/bash
# W-14 design r3/r4, §4.4 and §4.8 (builder r2 row 6.1, builder r3 rows
# 6.4-6.6): runs `mr child` on real root-mode first cards from
# crates/mr-cli/tests/fj2_base/runs.json, with the roots of
# crates/mr-cli/tests/root_fixtures/mod.rs typed at the prompt (no
# passphrase), on testnet:
#   j1  : one root, FX1 (letters B, D), card in 1 string
#   j3b : two roots, FX3 (root 1: B, C, D, G, H) and FX4 (root 2: E, F),
#         card in 4 chunks
# Usage, from the repository root:
#   bash design/w14-tools/childcheck.sh [MR]              # the demo runs below
#   bash design/w14-tools/childcheck.sh MR RUN ROOT ARGS…  # one run
#   bash design/w14-tools/childcheck.sh card RUN           # print RUN's card strings
# RUN `-` gives no card (r4: the no-card form of "The first sitting" step 3).
# MR defaults to `mr`. Prints the command (cards as MR1_CARD), stdout,
# stderr lines other than the prompts, and the exit status.
# What it does not cover: any `(proposed)` form (it runs today's `mr`
# only); passphrases; later cards (both fixtures are first cards).
MR=${1:-mr}
card() {
  python3 -I - "$1" <<'PY'
import json, re, sys
s = json.load(open('crates/mr-cli/tests/fj2_base/runs.json'))[sys.argv[1]]['stdout']
print(' '.join(re.findall(r'^  (mr1[0-9a-z]+)$', s, re.M)))
PY
}
words() {
  sed -n "/^pub const $1: FixtureRoot/,/^};/p" crates/mr-cli/tests/root_fixtures/mod.rs |
    sed -n 's/^ *words: "\(.*\)",$/\1/p'
}
run() {
  local run=$1 root=$2; shift 2
  local err; err=$(mktemp)
  local cards=() tag=" MR1_CARD"
  if [ "$run" = - ]; then tag=""; else read -r -a cards <<<"$(card "$run")"; fi
  echo "\$ mr child $*$tag      # card: $run, plate: $root"
  printf '%s\n\n\n\n' "$(words "$root")" | "$MR" child "$@" "${cards[@]}" 2>"$err"
  local rc=$?
  grep -v "passphrase (empty\|passphrase again\|type its 24 words\|do not wipe the offline\|after this check on its own" "$err" | sed 's/^/  stderr: /'
  rm -f "$err"
  echo "(exit $rc)"
}
if [ "$1" = card ]; then card "$2"; exit; fi
if [ $# -ge 3 ]; then shift; run "$@"; exit; fi
run j1 FX1 --check --network testnet
run j1 FX1 --check --network testnet --letters B,D
run j3b FX3 --check --network testnet
run j3b FX3 --check --network testnet --letters B,C,D,G,H
run j3b FX4 --check --network testnet --letters E,F
run j3b FX3 --check --network testnet --letters B,C,D,E,F,G,H
