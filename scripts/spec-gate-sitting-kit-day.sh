#!/usr/bin/env bash
# scripts/spec-gate-sitting-kit-day.sh -- check what design/SPEC_sitting_kit_day.md
# (spec S3, the mr-sitting kit day and writer) states against the sources it
# cites and against a real picotool.
#
# What it does (one PASS/FAIL line each; exit 0 iff all pass):
#   quotes   every Q-row of K16: the quoted text occurs, whitespace-normalised,
#            in its cite's line range (C: the coordinator, me: mnemonic-engrave,
#            rw: refugium-wallet, bare: this repo; each read with `git show
#            REV:PATH`, so the revisions must be fetched);
#   anchors  each line the spec's errata and cites lean on holds its anchor
#            text (the list ANCHORS in spec_gate_sitting_kit_day.py; `sh` lines
#            are read from SH, the SeedHammer fork, at be00ef885);
#   ids      K11's ids are unique; every ST-SH-nn and ST-KIT-nn named anywhere
#            in the spec is defined in K11;
#   tests    every ms_ name K14 lists exists as `fn <name>` under crates/; no
#            K13 row name exists yet (they are new) and the K13 names are unique;
#            crates/mr-sitting holds 0 `.snap` files (K14 "Goldens");
#   split    K4.2's numbers: 18 SEED titles 252 bytes and 19 265; 16 SEED + 1
#            KEEP 250; + 1 HOT SEED 267; the cap 253; V2-A's key equals
#            PBKDF2-HMAC-SHA256("beef"x6, feed x8, 600000) as K13 says;
#   picotool every argv of K5.2's table (paths replaced by scratch files) run
#            with no board on the fork devshell's picotool (SH, default
#            /scratch/code/shibboleth/seedhammer, `nix develop`): `version`
#            exits 0 and prints `picotool v2.`; every other argv exits 249 with
#            "No accessible RP-series devices"; Q-7's form exits 255 with
#            "unexpected option: -o". SKIP_PICOTOOL=1 prints SKIP instead.
# --red: builds mr-sitting (CARGO_TARGET_DIR, required) and requires
#   `mr-sitting kit-write|kit-wipe|erase-sealed` to exit 2 with "unrecognized
#   subcommand", and the six today-rows K13 names to pass (nextest, 6 passed).
# --self-test: plants, each into a copy of the spec, one quote changed, one
#   anchor line moved, one undefined ST-SH id, one duplicate K11 id, one K14
#   test name that does not exist, one K5.2 argv with its options before the
#   file; each must fail its check. Exit 0 iff all six are caught.
#
# What it does NOT cover: the device (no board: nothing is written, erased or
# read; hardware row H-S3); MNEMBLOB v2 bytes beyond V2-A's key (S1b's
# generator and row ms_kit_blob_vectors, built later); the TUI behaviour of
# K7.6 (going back, erase first) and K7.9 (the escape); practice's steel step
# (K7.8) and the emulator itself (only K18 item 13's cited lines); that
# K13's expected texts are what a build prints (the build writes the tests);
# prose and wording (WORDING_REVIEW); S4's own texts; CI.
#
# usage: bash scripts/spec-gate-sitting-kit-day.sh [--red | --self-test] [SPEC]
set -euo pipefail
root=$(git -C "$(dirname "$0")" rev-parse --show-toplevel)
mode=check
case "${1:-}" in --red|--self-test) mode=${1#--}; shift;; esac
spec=${1:-$root/design/SPEC_sitting_kit_day.md}
export GATE_ROOT=$root
export GATE_C=${C:-/scratch/code/shibboleth/refugium-coordinator/coordinator}
export GATE_ME=${ME:-/scratch/code/shibboleth/mnemonic-engrave}
export GATE_RW=${RW:-/scratch/code/shibboleth/refugium-wallet}
export GATE_SH=${SH:-/scratch/code/shibboleth/seedhammer}
export SKIP_PICOTOOL=${SKIP_PICOTOOL:-0}

check() { python3 -I "$root/scripts/spec_gate_sitting_kit_day.py" "$1"; }

if [ "$mode" = check ]; then
  check "$spec"
  exit $?
fi

if [ "$mode" = red ]; then
  : "${CARGO_TARGET_DIR:?set CARGO_TARGET_DIR to a private target dir}"
  export PATH="$HOME/.cargo/bin:$PATH"
  fail=0
  (cd "$root" && cargo build --locked -p mr-sitting >/dev/null 2>&1) || { echo "FAIL red: build"; exit 1; }
  bin="$CARGO_TARGET_DIR/debug/mr-sitting"
  for s in kit-write kit-wipe erase-sealed; do
    set +e; out=$("$bin" "$s" 2>&1); rc=$?; set -e
    if [ "$rc" = 2 ] && grep -q "unrecognized subcommand '$s'" <<<"$out"; then
      echo "PASS red: mr-sitting $s -> exit 2, unrecognized subcommand"
    else echo "FAIL red: mr-sitting $s -> exit $rc: $out"; fail=1; fi
  done
  log=$(mktemp -p "${TMPDIR:-/scratch/cache}" red-XXXX.log)
  set +e
  (cd "$root" && cargo nextest run --locked -p mr-sitting -p mr-codec -E \
    'test(/(^|::)(ms_payload_one_block|ms_w1t_plates_file_sealed|ms_w1t_plates_digest_line|ms_w1t_plates_sealed_vectors|ms_w1t_line_plates_password|ms_sit_engrave_no_resends)$/)' \
    >"$log" 2>&1)
  set -e
  if grep -q "6 tests run: 6 passed" "$log"; then echo "PASS red: six today-rows pass on today's I3"
  else echo "FAIL red: today-rows: $(grep -E 'Summary|tests run' "$log" | tail -1)"; fail=1; fi
  rm -f -- "$log"
  exit $fail
fi

# --self-test
tmp=$(mktemp -d -p "${TMPDIR:-/scratch/cache}" kitday-self-XXXX)
caught=0
plant() { # name, python replacement program on the copy, check-name expected to FAIL
  local name=$1 prog=$2 want=$3 copy="$tmp/$1.md"
  cp -- "$spec" "$copy"
  python3 -I -c "$prog" "$copy"
  set +e; out=$(check "$copy" 2>&1); set -e
  if grep -q "^FAIL $want" <<<"$out"; then echo "PASS self-test $name: $want fails"; caught=$((caught+1))
  else echo "FAIL self-test $name: $want did not fail"; fi
}
sub='import sys;p=sys.argv[1];s=open(p).read();a,b=A,B;assert a in s,a;open(p,"w").write(s.replace(a,b,1))'
plant quote "$(sed 's/A,B/"always writes the record.","never writes the record."/' <<<"$sub")" quotes
plant anchor "$(sed 's/A,B/"@a62727247:L294 | immediately","@a62727247:L295 | immediately"/' <<<"$sub")" quotes
plant undefined "$(sed 's/A,B/"then ST-SH-08 again.","then ST-SH-99 again."/' <<<"$sub")" ids
plant duplicate "$(sed 's/A,B/"| ST-SH-04 |","| ST-SH-03 |"/' <<<"$sub")" ids
plant testname "$(sed 's/A,B/"`ms_sit_brought_12_yes`","`ms_sit_brought_13_yes`"/' <<<"$sub")" tests
plant argv "$(sed 's/A,B/"`picotool load --verify <file> -t bin -o 0x10D00000`","`picotool load --verify -t bin -o 0x10D00000 <file>`"/' <<<"$sub")" picotool
rm -r -- "$tmp"
echo "self-test: $caught of 6 caught"
[ "$caught" = 6 ]
