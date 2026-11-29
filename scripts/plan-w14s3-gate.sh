#!/usr/bin/env bash
# Gate for design/PLAN_w14s3.md (W-14 stage 3, root plates name letters).
# plan:        the plan and its data files: no code fence, helper self-test, rows,
#              steps, coverage, the spec delta and FOLLOWUPS unapplied (edits pre,
#              followups P0), the spec gate (default and --self-test), the trace checks.
# p1:          after the P1 commit: edits post, followups P1, spec gate default.
# red:         after the RED commit (R): compiled counts (new 27, spec81 23, plan 4),
#              every new row FAILS once, the spec gate default mode still passes.
# green STEP:  after the GREEN commit of STEP (G1..G8): counts, every row of steps
#              up to STEP PASSES once, every row of later steps FAILS once, the due
#              spec-gate rows are ok in a --built log, followups STEP.
# final:       after B: edits post, spec gate --built exits 0, every new row passes,
#              oldtexts gone, followups B, then the full CI of the repo: fmt, clippy,
#              nextest, doctest, doc, trace self-tests, vendor-freshness, the decide
#              job's steps, and with TOOLKIT_REPO the manual lint, the toolkit audit
#              and the doc-flag-lint mutation test. The mutation gate
#              (coordinator/scripts/mutation-gate.sh, MUTATION_GATE_JOBS=2 for mr-gui)
#              is the build's gate too and is separate.
# Usage: bash scripts/plan-w14s3-gate.sh plan|p1|red|final   or   ... green G1..G8
#   final with the toolkit steps: TOOLKIT_REPO=DIR MNEMONIC_BIN=FILE PINNED_BIN=DIR
# Env: CARGO_TARGET_DIR (under /scratch), GATE_LOG_DIR, TOOLKIT_REPO, MNEMONIC_BIN,
# PINNED_BIN (a directory holding md, ms, mk at the versions manual.yml pins).
# Not covered: that a test's assertions are right or that a RED row fails for the
# reason it names; that a gate row is mapped to its earliest step; the build's code
# and mutants (the mutation gate is separate); toolkit full CI unless TOOLKIT_REPO is
# set; Windows and macOS CI; the regtest job (no Core); the manual PDF; independent review.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
mode=${1:-}
step=${2:-}
case "$mode" in
plan | p1 | red | final) ;;
green) case "$step" in G[1-8]) ;; *) echo 'usage: plan-w14s3-gate.sh green G1..G8' >&2; exit 2 ;; esac ;;
*) echo 'usage: plan-w14s3-gate.sh plan|p1|red|green STEP|final' >&2; exit 2 ;;
esac
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-/scratch/cache/w14s3-plan-target}"
export GATE_LOG_DIR="${GATE_LOG_DIR:-$CARGO_TARGET_DIR/gate-w14s3-$(date -u +%Y%m%dT%H%M%SZ)-$mode$step}"
export CARGO_TERM_COLOR=never
export PATH="$HOME/.cargo/bin:$PATH"
mkdir -p "$GATE_LOG_DIR"
chk=scripts/plan-w14s3-check.py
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
nolog() { ! grep -q '^```' design/PLAN_w14s3.md; }
build_mr() { cargo build --locked --bin mr; }
spec_gate() { MR="$CARGO_TARGET_DIR/debug/mr" bash scripts/w14s3-spec-gate.sh "$@"; }
spec_built_log() { MR="$CARGO_TARGET_DIR/debug/mr" bash scripts/w14s3-spec-gate.sh --built >"$GATE_LOG_DIR/spec-built.out" 2>&1 || true; }
count() { # SET N : compiled count of the set's tests
    cargo nextest list --locked --workspace --all-targets --all-features --message-format json \
        -E "$(python3 -I $chk filter "$1")" 2>"$GATE_LOG_DIR/list-$1.err" | python3 -I $chk count "$1" "$2"
}
nextest_set() { # OUT SET : one nextest run of a set's tests, failures allowed
    cargo nextest run --locked --workspace --all-targets --all-features --no-fail-fast -j 8 \
        --status-level all --final-status-level all -E "$(python3 -I $chk filter "$2")" >"$1" 2>&1 || true
}
manual_lint() {
    set -euo pipefail
    cargo build -q --locked --bin mr
    local m="$TOOLKIT_REPO/docs/manual" t
    t=$(mktemp -d "$CARGO_TARGET_DIR/manual-mr-tests.XXXXXX")
    cp -R "$m/tests/." "$t/"
    grep -E "^mr( |$)" "$m/tests/cli-subcommands.list" >"$t/cli-subcommands.list"
    cd "$m"
    bash "$m/tests/lint.sh" SRC_DIR="$m/src" TESTS_DIR="$t" MNEMONIC_BIN=true MD_BIN=true MS_BIN=true MK_BIN=true \
        MR_BIN="$CARGO_TARGET_DIR/debug/mr" >"$t/lint.log" 2>&1
    ! grep -q "MR_BIN unset" "$t/lint.log"
}
toolkit_path() {
    local d=${PINNED_BIN:?set PINNED_BIN to the directory of md, ms and mk at the versions manual.yml pins in TOOLKIT_REPO} t
    for t in md ms mk; do [ -x "$d/$t" ] || { echo "PINNED_BIN: no executable $d/$t" >&2; return 1; }; done
    PATH="$d:$PATH"
}
toolkit_bins() { printf 'MNEMONIC_BIN=%s MD_BIN=%s MS_BIN=%s MK_BIN=%s' "${MNEMONIC_BIN:?set MNEMONIC_BIN to the debug mnemonic of the toolkit checkout}" "$(command -v md)" "$(command -v ms)" "$(command -v mk)"; }
toolkit_audit() { ( toolkit_path && cd "$TOOLKIT_REPO/docs/manual" && env $(toolkit_bins) make audit $(toolkit_bins) FIXTURES_DIR="$TOOLKIT_REPO/crates/mnemonic-toolkit/tests/fixtures/wallet_import" ); }
toolkit_mutation() { ( toolkit_path && cd "$TOOLKIT_REPO" && env $(toolkit_bins) bash ci/doc-flag-lint.test.sh ); }

run plan-no-code-blocks nolog
run rows python3 -I $chk rows
run steps python3 -I $chk steps
run coverage python3 -I $chk coverage
run trace-quote python3 -I scripts/trace-quote-check.py
run trace-runs python3 -I scripts/trace-runs-check.py
run build-mr build_mr
case "$mode" in
plan)
    run check-selftest python3 -I scripts/test_plan_w14s3_check.py
    run edits-pre python3 -I $chk edits pre
    run followups-p0 python3 -I $chk followups P0
    run spec-gate-default spec_gate
    run spec-gate-selftest spec_gate --self-test
    ;;
p1)
    run edits-post python3 -I $chk edits post
    run followups-p1 python3 -I $chk followups P1
    run spec-gate-default spec_gate
    ;;
red)
    run edits-post python3 -I $chk edits post
    run followups-p1 python3 -I $chk followups P1
    run count-new count new 27
    run count-spec81 count spec81 23
    run count-plan count plan 4
    nextest_set "$GATE_LOG_DIR/red.log" new
    run red-all-fail python3 -I $chk fails "$GATE_LOG_DIR/red.log" new
    run spec-gate-default spec_gate
    ;;
green)
    run count-new count new 27
    nextest_set "$GATE_LOG_DIR/green.log" new
    run due-pass python3 -I $chk passes "$GATE_LOG_DIR/green.log" "upto:$step"
    if [ "$step" != G8 ]; then run later-fail python3 -I $chk fails "$GATE_LOG_DIR/green.log" "after:$step"; fi
    spec_built_log
    run spec-rows-due python3 -I $chk specrows "$GATE_LOG_DIR/spec-built.out" "$step"
    run followups python3 -I $chk followups "$step"
    ;;
final)
    run edits-post python3 -I $chk edits post
    run spec-gate-built spec_gate --built
    run spec-gate-selftest spec_gate --self-test
    run count-new count new 27
    run oldtexts python3 -I $chk oldtexts
    run followups-b python3 -I $chk followups B
    run fmt cargo fmt --all --check
    run clippy cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
    run test cargo nextest run --locked --workspace --all-targets --all-features --no-fail-fast -j 8 --status-level all --final-status-level all
    run new-all-pass python3 -I $chk passes "$GATE_LOG_DIR/test.log" new
    run doctest cargo test --locked --workspace --doc --all-features
    run doc env RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features
    run trace-selftests bash -c 'python3 -I scripts/test_trace_quote_check.py && python3 -I scripts/test_trace_runs_check.py'
    run vendor-freshness bash ci/repro/vendor-freshness.sh
    run decide-run-decision bash ci/run-decision-test.sh
    run decide-shared-ci sha256sum --check --strict ci/shared-ci.sha256
    run decide-code-docs-test bash ci/code-docs-check.test.sh
    run decide-code-docs bash ci/code-docs-check.sh
    run decide-pr-merge bash scripts/pr-merge-check.test.sh
    if [ -n "${TOOLKIT_REPO:-}" ]; then
        run manual-lint bash -c "$(declare -f manual_lint); manual_lint"
        run toolkit-audit toolkit_audit
        run toolkit-doc-flag-lint-mutation toolkit_mutation
    else
        echo "SKIP manual-lint, toolkit-audit, toolkit-doc-flag-lint-mutation (set TOOLKIT_REPO, MNEMONIC_BIN, PINNED_BIN)"
    fi
    ;;
esac
echo "Not covered: assertion correctness, RED failure causes, the earliest step of a gate row, mutants (mutation gate separate), toolkit full CI (unless TOOLKIT_REPO), Windows/macOS CI, the regtest job, the manual PDF, independent review."
if [ "$fail" = 0 ]; then echo "GATE $mode$step: PASS"; else echo "GATE $mode$step: FAIL"; exit 1; fi
