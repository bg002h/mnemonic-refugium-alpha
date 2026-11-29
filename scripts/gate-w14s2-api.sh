#!/usr/bin/env bash
# W-14 typed API gate: spec mode validates the plan/TRACE inventory, signature
# stub and static checkers; implementation adds compiled selection, the ten
# exact rows, and the existing full Linux build/regtest/manual gates.
# Does not judge assertions, fixture completeness, mutation discrimination,
# Windows/macOS CI, or independent review. Spec PASS is not a product PASS.
# Usage: bash scripts/gate-w14s2-api.sh spec|implementation
# CARGO_TARGET_DIR must be a production target, never the stub/mutant target.
# GATE_LOG_DIR, TOOLKIT_REPO and MR_BITCOIN_BIN may override the existing gate's
# defaults. Logs are retained once per command, not rerun to obtain counts.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
mode=${1:-}
case "$mode" in spec|implementation) ;; *) echo 'usage: gate-w14s2-api.sh spec|implementation' >&2; exit 2;; esac
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-/scratch/cache/w14-stage2-typed-target}"
export GATE_LOG_DIR="${GATE_LOG_DIR:-$CARGO_TARGET_DIR/gate-w14s2-api}"
export CARGO_TERM_COLOR=never
mkdir -p "$GATE_LOG_DIR"
run() {
    local label=$1; shift
    if "$@" >"$GATE_LOG_DIR/$label.log" 2>&1; then
        echo "PASS $label"
    else
        local result=$?
        echo "FAIL $label (exit $result): $GATE_LOG_DIR/$label.log" >&2
        tail -20 "$GATE_LOG_DIR/$label.log" >&2
        return "$result"
    fi
}
run inventory-tests python3 -I scripts/test_w14s2_api_inventory.py
run inventory python3 -I scripts/w14s2-api-inventory.py
run stub bash scripts/api-stub-check.sh
run quote-tests python3 -I scripts/test_trace_quote_check.py
run quotes python3 -I scripts/trace-quote-check.py
run runs-tests python3 -I scripts/test_trace_runs_check.py
run runs python3 -I scripts/trace-runs-check.py
run code-docs bash ci/code-docs-check.sh
run whitespace git diff HEAD --check
if [ "$mode" = implementation ]; then
    export PATH="$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH"
    filter=$(python3 -I scripts/w14s2-api-inventory.py --filter)
    cargo nextest list --locked --workspace --all-targets --all-features \
        --message-format json -E "$filter" >"$GATE_LOG_DIR/compiled.json" 2>"$GATE_LOG_DIR/compiled-build.log"
    run compiled python3 -I scripts/w14s2-api-inventory.py --nextest-json "$GATE_LOG_DIR/compiled.json"
    run exact cargo nextest run --locked --workspace --all-targets --all-features --no-fail-fast -E "$filter"
    # The older phase's test inventory and obsolete plan-time probes do not
    # apply to this API phase. Reuse only its full runtime/CI gate commands.
    run full env GATE_LOG_DIR="$GATE_LOG_DIR/full" GATE_STEPS=1,2,4,5,6,7,8,9,13,14,15 bash scripts/plan-gate-w14-stage2.sh
fi
echo "PASS W14S2API $mode; logs: $GATE_LOG_DIR"
echo 'Not covered: assertion/fixture correctness, mutants, Windows/macOS CI, independent review.'
