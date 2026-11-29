#!/usr/bin/env bash
# Gate for design/PLAN_gift_excision.md (excise gift, W23).
# plan:           static checks of the plan, its coverage tsv, the spec and
#                 TRACE quotes, and the pre-build inventory (127 plan rows).
# red:            after P1 (RED commit): compiled counts, then rewritten and
#                 new rows FAIL while controls PASS (the 18 deleted rows are gone in P1).
# implementation: after P2/P3: plan json 110 rows, residue grep, wire check,
#                 full CI commands, every named row PASS, deleted rows absent.
# Usage: bash scripts/plan-gift-excision-gate.sh plan|red|implementation
# Env: CARGO_TARGET_DIR (under /scratch), GATE_LOG_DIR, BASE (default
# merge-base with origin/master), MR_BITCOIN_BIN (regtest), TOOLKIT_REPO (a
# toolkit checkout at the manual PR's head: manual lint, residue and heading).
# Not covered: whether an assertion, advice text or fixture is right, failure
# causes (a RED row may fail for another reason), mutants (the mutation gate is
# separate), the open mode's no---keys form (kits.rs L3288-3296 at fb3fbfcc; no identifier to grep: whole-diff review), toolkit full CI and the manual PR's prose or PDF, the
# archived receipt's proof and mutation evidence (the w14s2-plan-live step runs
# the live checks of gate-w14s2-plan.sh instead, E64), gate-w14s2-plan-spec.sh
# (r3-M2 fails on master), Windows and macOS CI, independent review.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
mode=${1:-}
case "$mode" in plan|red|implementation) ;; *) echo 'usage: plan-gift-excision-gate.sh plan|red|implementation' >&2; exit 2;; esac
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-/scratch/cache/gift-excision-plan-target}"
export GATE_LOG_DIR="${GATE_LOG_DIR:-$CARGO_TARGET_DIR/gate-gift-$(date -u +%Y%m%dT%H%M%SZ)-$mode}"
export CARGO_TERM_COLOR=never
export PATH="$HOME/.cargo/bin:$PATH"
mkdir -p "$GATE_LOG_DIR"
chk=scripts/plan-gift-excision-check.py
fail=0
run() {
    local label=$1; shift
    if "$@" >"$GATE_LOG_DIR/$label.log" 2>&1; then
        echo "PASS $label"
    else
        echo "FAIL $label (log $GATE_LOG_DIR/$label.log)"
        tail -6 "$GATE_LOG_DIR/$label.log" | sed 's/^/    /'
        fail=1
    fi
}
w14s2_live() { # Build impact 8 (E64): the live checks of scripts/gate-w14s2-plan.sh
    local L=$GATE_LOG_DIR f c
    python3 -I scripts/w14s2-plan/inventory.py --require-legs || return 1
    python3 -I scripts/w14s2-plan/test_inventory.py || return 1
    python3 -I scripts/w14s2-plan/test_evidence.py || return 1
    python3 -I scripts/w14s2-plan/check.py --self-test || return 1
    cargo nextest list --locked --workspace --all-targets --all-features --message-format json >"$L/w14s2-full.json" || return 1
    python3 -I scripts/w14s2-plan/inventory.py --preserved-nextest-json "$L/w14s2-full.json" || return 1
    f=$(python3 -I scripts/w14s2-plan/inventory.py --phase implementation --filter) || return 1
    cargo nextest list --locked --workspace --all-targets --all-features --message-format json -E "$f" >"$L/w14s2-sel.json" || return 1
    python3 -I scripts/w14s2-plan/inventory.py --phase implementation --require-legs --nextest-json "$L/w14s2-sel.json" || return 1
    c=0
    cargo nextest run --locked --workspace --all-targets --all-features --no-fail-fast --status-level all --final-status-level all -E "$f" >"$L/w14s2-run.log" 2>&1 || c=$?
    python3 -I scripts/w14s2-plan/inventory.py --phase implementation --require-legs --run-log "$L/w14s2-run.log" --exit-code "$c" || return 1
    python3 -I scripts/w14s2-plan/inventory.py --preserved-run-log "$L/test.log" --preserved-exit-code 0 || return 1
    env GATE_CLIENT_LOG_DIR="$L/w14s2-clients" bash scripts/w14s2-plan/signature.sh runtime
}
nolog() { ! grep -q '^```' design/PLAN_gift_excision.md; }
count() { # KIND N : compiled count
    cargo nextest list --locked --workspace --all-targets --all-features --message-format json \
        -E "$(python3 -I $chk filter "$1")" 2>"$GATE_LOG_DIR/list-$1.err" | python3 -I $chk count "$1" "$2"
}
run plan-no-code-blocks nolog
run coverage python3 -I $chk coverage
run check-selftest python3 -I scripts/test_plan_gift_excision_check.py
run trace-quote python3 -I scripts/trace-quote-check.py
run trace-runs python3 -I scripts/trace-runs-check.py
run fixed-inventory python3 -I scripts/w14s2-fixed-inventory.py
case "$mode" in
plan)
    run plan-inventory-tests python3 -I scripts/w14s2-plan/test_inventory.py
    run plan-inventory python3 -I scripts/w14s2-plan/inventory.py
    run plan-count python3 -I $chk plan-count "${PLAN_ROWS:-127}"
    ;;
red)
    echo 'SKIP plan-inventory (body hashes are recomputed in P2 step 8)'
    run plan-count python3 -I $chk plan-count 127
    run count-delete count delete 0
    run count-control count control 5
    run count-red count red 13
    run count-fixture count fixture 19
    run count-new count new 3
    out="$GATE_LOG_DIR/red.log"
    cargo nextest run --locked --workspace --all-targets --all-features --no-fail-fast \
        -E "$(python3 -I $chk filter red+new+control+fixture)" >"$out" 2>&1 || true
    run red-green python3 -I $chk redgreen "$out" red+new control+fixture
    ;;
implementation)
    run plan-inventory-tests python3 -I scripts/w14s2-plan/test_inventory.py
    run plan-inventory python3 -I scripts/w14s2-plan/inventory.py
    base=${BASE:-$(git merge-base HEAD origin/master)}
    run plan-count python3 -I $chk plan-count 110
    run residue-src python3 -I $chk residue
    run dead-branches bash -c '! grep -rn -w -E "every_seat|no_plate|bag_plates" crates/mr-codec/src crates/mr-cli/src'
    run wire-untouched python3 -I $chk wire "$base"
    run count-delete count delete 0
    run count-control count control 5
    run count-red count red 13
    run count-fixture count fixture 19
    run count-new count new 3
    run fmt cargo fmt --all --check
    run clippy cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
    run test cargo nextest run --locked --workspace --all-targets --all-features --no-fail-fast
    run w14s2-plan-live w14s2_live
    run doctest cargo test --locked --workspace --doc --all-features
    run doc env RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features
    run api-inventory-test python3 -I scripts/test_w14s2_api_inventory.py
    run api-inventory bash -c 'cargo nextest list --locked --workspace --all-targets --all-features --message-format json > "$GATE_LOG_DIR/api-tests.json" && python3 -I scripts/w14s2-api-inventory.py --nextest-json "$GATE_LOG_DIR/api-tests.json"'
    run fixed-inventory-test python3 -I -X utf8 scripts/test_w14s2_fixed_inventory.py
    run fixed-inventory-compiled bash -c 'f=$(python3 -I -X utf8 scripts/w14s2-fixed-inventory.py --filter) && cargo nextest list --locked --workspace --all-targets --all-features --message-format json -E "$f" > "$GATE_LOG_DIR/fixed-tests.json" && python3 -I -X utf8 scripts/w14s2-fixed-inventory.py --nextest-json "$GATE_LOG_DIR/fixed-tests.json"'
    run trace-selftests bash -c 'python3 -I scripts/test_trace_quote_check.py && python3 -I scripts/test_trace_runs_check.py && python3 -I scripts/check-w14s2-fixed-spec.py && python3 -I scripts/test_w14s2_fixed_spec.py && bash -n scripts/gate-w14s2-fixed.sh'
    run vendor-freshness bash ci/repro/vendor-freshness.sh
    run api-stub bash scripts/api-stub-check.sh
    run decide-run-decision bash ci/run-decision-test.sh
    run decide-shared-ci sha256sum --check --strict ci/shared-ci.sha256
    run decide-code-docs-test bash ci/code-docs-check.test.sh
    run decide-code-docs bash ci/code-docs-check.sh
    run decide-pr-merge bash scripts/pr-merge-check.test.sh
    run red-green python3 -I $chk redgreen "$GATE_LOG_DIR/test.log" - red+new+control+fixture
    if [ -n "${MR_BITCOIN_BIN:-}" ]; then
        run regtest bash scripts/regtest-spend/run.sh "$MR_BITCOIN_BIN"
    else
        echo "SKIP regtest (set MR_BITCOIN_BIN; CI regtest job runs it)"
    fi
    if [ -n "${TOOLKIT_REPO:-}" ]; then
        run manual-lint bash -c 'set -euo pipefail; cargo build -q --locked --bin mr; m="$TOOLKIT_REPO/docs/manual"; t=$(mktemp -d "$CARGO_TARGET_DIR/manual-mr-tests.XXXXXX"); cp -R "$m/tests/." "$t/"; grep -E "^mr( |$)" "$m/tests/cli-subcommands.list" > "$t/cli-subcommands.list"; cd "$m"; bash "$m/tests/lint.sh" SRC_DIR="$m/src" TESTS_DIR="$t" MNEMONIC_BIN=true MD_BIN=true MS_BIN=true MK_BIN=true MR_BIN="$CARGO_TARGET_DIR/debug/mr" > "$t/lint.log" 2>&1; ! grep -q "MR_BIN unset" "$t/lint.log"'
        run manual-residue bash -c '! grep -n -i -E "gift|birthday" "$TOOLKIT_REPO/docs/manual/src/40-cli-reference/45-mr.md"'
    else
        echo "SKIP manual-lint, manual-residue (set TOOLKIT_REPO to a toolkit checkout at the manual PR's head)"
    fi
    if [ -n "${TOOLKIT_REPO:-}" ]; then
        run manual-heading bash -c 'f="$TOOLKIT_REPO/docs/manual/src/40-cli-reference/45-mr.md"; [ "$(grep -c -x "### Roles, refuges and timelocks (W-14 stage 2)" "$f")" = 1 ] && ! grep -q -e "refuges and gifts" -e "The gift presets" "$f" && grep -q -F "**The default Δ and the date band.**" "$f"'
    else
        echo "SKIP manual-heading (set TOOLKIT_REPO to a checkout of the manual PR head)"
    fi
    ;;
esac
echo "Not covered: assertion/advice/fixture correctness, failure causes, mutants, the open mode's no-\`--keys\` form (kits.rs L3288-3296 at fb3fbfcc; no identifier to grep: whole-diff review), toolkit full CI and manual prose/PDF, the archived receipt's proof and mutation evidence, gate-w14s2-plan-spec.sh, Windows/macOS CI, independent review."
if [ "$fail" = 0 ]; then echo "GATE $mode: PASS"; else echo "GATE $mode: FAIL"; exit 1; fi
