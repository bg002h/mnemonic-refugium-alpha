#!/usr/bin/env bash
# Public-plan gates: plan | baseline | implementation [evidence/receipt.json].
# Static accounting and archived receipts do not establish assertion quality,
# proof validity, mutant cause, GUI behavior or independent review acceptance.
# Plan mode deliberately rejects missing compiled tests; no runtime claim.
# Baseline requires 19 real assertion failures; implementation requires 22 PASS.
# Logs and the production target stay in this worktree, separate from mutants.
set -euo pipefail
root=$(git rev-parse --show-toplevel)
cd "$root"
mode=${1:-}
case "$mode" in plan|baseline|implementation) ;; *) echo 'usage: gate-w14s2-plan.sh plan|baseline|implementation [receipt.json]' >&2; exit 2;; esac
if [ "$mode" = implementation ] && [ "$#" -ne 2 ]; then
    echo 'implementation requires archived RED/proof/mutation receipt' >&2; exit 2
fi
out=${GATE_LOG_DIR:-$root/target/w14s2-plan-gate-$mode-$(date -u +%Y%m%dT%H%M%SZ)}
[ ! -e "$out" ] || { echo "log destination already exists: $out" >&2; exit 1; }
mkdir -p "$out"
out=$(cd "$out" && pwd)
pinned="$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin"
[ -x "$pinned/cargo" ] || { echo 'Rust1.85 missing' >&2; exit 1; }
export PATH="$pinned:$HOME/.cargo/bin:$PATH"
export CARGO_TARGET_DIR="$root/target/w14s2-plan-runtime"
export CARGO_TERM_COLOR=never
export MR_REQUIRE_TOOLS=1 MR_REQUIRE_SHELLS=fish,zsh
run() {
    local label=$1 code=0
    shift
    "$@" > "$out/$label.log" 2>&1 || code=$?
    printf '%s\t%s\n' "$label" "$code" >> "$out/status.tsv"
    if [ "$code" -ne 0 ]; then
        echo "FAIL: $label (exit $code), $out/$label.log" >&2
        tail -20 "$out/$label.log" >&2
        return "$code"
    fi
    echo "PASS: $label"
}
run toolchain rustc --version
run inventory python3 -I scripts/w14s2-plan/inventory.py
run inventory-selftests python3 -I scripts/w14s2-plan/test_inventory.py
run evidence-selftests python3 -I scripts/w14s2-plan/test_evidence.py
if [ "$mode" = plan ]; then
    run spec bash scripts/gate-w14s2-plan-spec.sh
    run signature env GATE_CLIENT_LOG_DIR="$out/clients" bash scripts/w14s2-plan/signature.sh stub
else
    # Historical spec gate insists crates/ is unchanged; use its manual static
    # binding checker here instead. It is deliberately not a CI import.
    run spec-bindings python3 -I scripts/w14s2-plan/check.py --self-test
    run trace-legs python3 -I scripts/w14s2-plan/inventory.py --require-legs
fi
phase=implementation
if [ "$mode" = baseline ]; then phase=baseline; fi
filter=$(python3 -I scripts/w14s2-plan/inventory.py --phase "$phase" --filter)
# Full discovery is used once for preserved owners; the new-name selection
# below remains a separate real nextest listing, never synthesized metadata.
code=0
cargo nextest list --locked --workspace --all-targets --all-features --message-format json > "$out/full-discovery.json" 2> "$out/full-discovery.log" || code=$?
printf 'discovery\t%s\n' "$code" >> "$out/status.tsv"
[ "$code" -eq 0 ] || { echo "FAIL: compiled discovery (exit $code): $out/full-discovery.log" >&2; exit "$code"; }
run preserved-compiled python3 -I scripts/w14s2-plan/inventory.py --preserved-nextest-json "$out/full-discovery.json"
if [ "$mode" = plan ]; then
    code=0
    python3 -I scripts/w14s2-plan/inventory.py --nextest-json "$out/full-discovery.json" > "$out/missing-test.log" 2>&1 || code=$?
    printf 'expected-missing-test\t%s\n' "$code" >> "$out/status.tsv"
    [ "$code" -eq 1 ]
    rg -F -q 'w14s2_plan_catalogue: expected 1 compiled test, got 0' "$out/missing-test.log"
    run absent python3 -I scripts/w14s2-plan/inventory.py --nextest-json "$out/full-discovery.json" --expect-absent
else
    code=0
    cargo nextest list --locked --workspace --all-targets --all-features --message-format json -E "$filter" > "$out/discovery.json" 2> "$out/discovery.log" || code=$?
    printf 'selected-discovery\t%s\n' "$code" >> "$out/status.tsv"
    [ "$code" -eq 0 ] || { echo "FAIL: selected discovery (exit $code): $out/discovery.log" >&2; exit "$code"; }
    run compiled python3 -I scripts/w14s2-plan/inventory.py --phase "$phase" --require-legs --nextest-json "$out/discovery.json"
    code=0
    cargo nextest run --locked --workspace --all-targets --all-features --no-fail-fast --status-level all --final-status-level all -E "$filter" > "$out/runtime.log" 2>&1 || code=$?
    printf 'runtime\t%s\n' "$code" >> "$out/status.tsv"
    extra=()
    if [ "$mode" = baseline ]; then extra=(--assertions-output "$out/assertions.json"); fi
    run outcomes python3 -I scripts/w14s2-plan/inventory.py --phase "$phase" --require-legs --run-log "$out/runtime.log" --exit-code "$code" "${extra[@]}"
    if [ "$mode" = baseline ]; then
        echo "PASS:19 individually asserting compiled RED outcomes; read every failure cause before proceeding. Logs: $out"
        exit 0
    fi
    run signature env GATE_CLIENT_LOG_DIR="$out/clients" bash scripts/w14s2-plan/signature.sh runtime
    run evidence python3 -I scripts/w14s2-plan/evidence.py "$2"
fi
run full-linux env GATE_LOG_DIR="$out/full-linux" GATE_STEPS=1,2,4,5,6,7,8,9,13,14,15 bash scripts/plan-gate-w14-stage2.sh
run preserved-outcomes python3 -I scripts/w14s2-plan/inventory.py --preserved-run-log "$out/full-linux/nextest.log" --preserved-exit-code 0
run whitespace git diff --check
echo "PASS: $mode gate. Logs: $out"
echo 'Not covered: independent review, proof validity, mutant cause, remote platform CI or later GUI behavior.'
