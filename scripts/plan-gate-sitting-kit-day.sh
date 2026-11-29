#!/usr/bin/env bash
# scripts/plan-gate-sitting-kit-day.sh -- check design/PLAN_sitting_kit_day.md against
# design/SPEC_sitting_kit_day.md (spec S3) and, in red/green/final, against the build.
#
# usage: bash scripts/plan-gate-sitting-kit-day.sh plan            (default; exit 0 iff all pass)
#        bash scripts/plan-gate-sitting-kit-day.sh --self-test     (plants 7 defects; each must be caught)
#        bash scripts/plan-gate-sitting-kit-day.sh red   G1..G7    (after the step's RED commit; CARGO_TARGET_DIR required)
#        bash scripts/plan-gate-sitting-kit-day.sh green G1..G7    (after the step's GREEN commit)
#        bash scripts/plan-gate-sitting-kit-day.sh final           (green G7, then CI's commands; CARGO_TARGET_DIR required)
#
# plan: (scripts/plan_gate_sitting_kit_day.py check) no code fence in the plan; every spec K13 row name is in the
#   plan's Rows table with a step and a RED cell; every plan ms_kit_ row names a spec row or the one plan row (and
#   its owed id is in the K18 map); every spec K14 name is in the Tests table with a rule, a step and a RED word, and
#   no other; every K18 item 1..13 is in the map; the coverage tsv lists every K11 id once and each id's rows equal
#   the rows the spec text names it in (or K14, a plan-pinned row, unpinned, withdrawn); every spec section heading
#   has a tsv line whose rows exist; every quoted sentence occurs in the spec (whitespace-normalised) and every row
#   it names exists; plan legs belong to rows; the "Counts" paragraph equals the computed counts. Then the spec gate
#   (default mode; SKIP_PICOTOOL=1 skips its picotool leg).
#   The plan mode is valid only before the build: the spec and plan counts it checks moved with the build (at mr#225's head it fails 10 checks).
# red N: nextest on the new rows of step N and the K14 rewrites marked `fail` for N: each must run and FAIL; every
#   earlier step's rows and rewrites must run and PASS.
# green N: the rows and rewrites of steps up to N each run and PASS (new rows matched once), then the unfiltered
#   `-p mr-codec -p mr-sitting` nextest run exits 0 (a test outside the tables that the step breaks); Group A
#   tests of steps up to N are not run (deleted); N = G4: sealed.rs holds no `pub fn seal`/`open`/`plate_digest`
#   and has pack_public and open_public; N = G7: crates/mr-sitting/tests/fixtures/glossary-entries.txt has 22 lines.
# final: green G7, then `cargo fmt --all --check`, clippy -D warnings, the full workspace nextest, doctests,
#   cargo doc, the parity suite, the trace scripts and their self-tests; with TOOLKIT_REPO set, the toolkit's
#   `make audit` and ci/doc-flag-lint.test.sh (md, ms and mk on PATH must be manual.yml's pinned tags).
#
# What it does NOT cover: that the build's code is right or that a RED row fails for the reason its cell names; that a
# row's step is the earliest it can pass; the wrong-build mutants (not run; the coordinator's mutation gate is the
# step-F run); that TUI/practice expected texts are what a screen prints; the device (no board); the emulator;
# prose and wording; the toolkit's full CI unless TOOLKIT_REPO is set; Windows, macOS, the regtest job; review.
set -euo pipefail
root=$(git -C "$(dirname "$0")" rev-parse --show-toplevel)
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
py() { python3 -I "$root/scripts/plan_gate_sitting_kit_day.py" "$@"; }
mode=${1:-plan}
case "$mode" in
  plan)
    py check
    bash scripts/spec-gate-sitting-kit-day.sh >/dev/null && echo "PASS spec gate (default mode)" || { echo "FAIL spec gate (default mode)"; exit 1; }
    ;;
  --self-test) py selftest ;;
  red|green)
    step=${2:?step G1..G7}
    : "${CARGO_TARGET_DIR:?set CARGO_TARGET_DIR to a private target dir}"
    filter="test(/$(py names "$mode" "$step")/)"
    log=$(mktemp -p "${TMPDIR:-/scratch/cache}" plan-gate-XXXX.log)
    set +e
    cargo nextest run --locked --build-jobs 6 -j 6 --no-fail-fast -p mr-codec -p mr-sitting -E "$filter" >"$log" 2>&1
    set -e
    py judge "$mode" "$step" "$log" || { echo "FAIL $mode $step (log: $log)"; exit 1; }
    if [ "$mode" = green ]; then
      all=$(mktemp -p "${TMPDIR:-/scratch/cache}" plan-gate-all-XXXX.log)
      if cargo nextest run --locked --build-jobs 6 -j 6 --no-fail-fast -p mr-codec -p mr-sitting >"$all" 2>&1; then
        echo "PASS green $step: the unfiltered mr-codec and mr-sitting suite passes"
        rm -f -- "$all"
      else
        echo "FAIL green $step: an mr-codec or mr-sitting test fails (log: $all)"; exit 1
      fi
    fi
    if [ "$mode" = green ]; then
      if [ "$step" = G4 ] || [ "$step" = G5 ] || [ "$step" = G6 ] || [ "$step" = G7 ]; then
        f=crates/mr-codec/src/sitting/sealed.rs
        if grep -Eq 'pub fn (seal|open|plate_digest)\(' "$f" || ! grep -q 'pub fn pack_public' "$f" || ! grep -q 'pub fn open_public' "$f"; then
          echo "FAIL $f: seal/open/plate_digest must be gone and pack_public/open_public present"; exit 1
        fi
        echo "PASS $f: removal check"
      fi
      if [ "$step" = G7 ]; then
        n=$(grep -c '' crates/mr-sitting/tests/fixtures/glossary-entries.txt)
        [ "$n" -eq 22 ] && echo "PASS glossary-entries.txt has 22 lines" || { echo "FAIL glossary-entries.txt has $n lines, not 22"; exit 1; }
      fi
    fi
    rm -f -- "$log"
    echo "PASS $mode $step"
    ;;
  final)
    : "${CARGO_TARGET_DIR:?set CARGO_TARGET_DIR to a private target dir}"
    bash "$root/scripts/plan-gate-sitting-kit-day.sh" green G7
    python3 -I scripts/trace-quote-check.py
    cargo fmt --all --check
    cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
    cargo nextest run --locked --build-jobs 6 -j 6 --workspace --all-targets --all-features --no-fail-fast
    cargo test --locked --workspace --doc --all-features
    cargo doc --locked --workspace --no-deps --document-private-items --all-features
    cargo nextest run --locked -p mr-sitting -E 'test(/^parity::/)'
    python3 -I scripts/trace-runs-check.py
    python3 -I scripts/test_trace_quote_check.py
    python3 -I scripts/test_trace_runs_check.py
    if [ -n "${TOOLKIT_REPO:-}" ]; then
      (cd "$TOOLKIT_REPO" && cargo build --locked --bin mnemonic) && (cd "$TOOLKIT_REPO/docs/manual" && make audit MNEMONIC_BIN="$TOOLKIT_REPO/target/debug/mnemonic" MD_BIN=md MS_BIN=ms MK_BIN=mk FIXTURES_DIR="$TOOLKIT_REPO/crates/mnemonic-toolkit/tests/fixtures/wallet_import")
      (cd "$TOOLKIT_REPO" && cargo build --locked --bin mnemonic && MNEMONIC_BIN="$TOOLKIT_REPO/target/debug/mnemonic" MD_BIN=md MS_BIN=ms MK_BIN=mk bash ci/doc-flag-lint.test.sh)
    else
      echo "SKIP toolkit manual checks (TOOLKIT_REPO not set)"
    fi
    echo "PASS final"
    ;;
  *) echo "usage: $0 plan|--self-test|red N|green N|final" >&2; exit 2 ;;
esac
