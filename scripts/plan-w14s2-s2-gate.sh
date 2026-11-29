#!/usr/bin/env bash
# Gate for design/PLAN_w14s2_s2.md (W14S2 S2, spec section 16).
# plan:           the plan and its data files: no code fence, helper self-test,
#                 coverage, the spec delta unapplied (edits pre), the spec gate
#                 (default mode and --self-test) and the 36 rows (17 red, 19 green),
#                 trace-quote-check, trace-runs-check.
# red:            after the RED commit (P2): the plan checks minus edits pre,
#                 compiled counts (RED set 23, GREEN set 20, typed 1, plan 6,
#                 all 43), every RED row FAILS once, every GREEN row PASSES once,
#                 the allowlist step (14 printed rows and lines), re-expected BASE.
# implementation: after the last GREEN commit: edits post, the spec gate
#                 --built (all 36 PASS), counts, rows-in-tests, re-expected BASE,
#                 allowlist, followups closed, then CI: fmt, clippy, nextest,
#                 doctests, doc, vendor-freshness, the decide job's steps, the
#                 trace self-tests, and with TOOLKIT_REPO the manual-mr lint and
#                 the toolkit's make audit and ci/doc-flag-lint.test.sh mutation test.
# Usage: bash scripts/plan-w14s2-s2-gate.sh plan|red|implementation
#   with the toolkit steps: TOOLKIT_REPO=DIR MNEMONIC_BIN=FILE PINNED_BIN=DIR bash scripts/plan-w14s2-s2-gate.sh implementation
# Env: CARGO_TARGET_DIR (under /scratch), GATE_LOG_DIR, BASE (the commit the
# build started from; default merge-base with origin/master, so fetch first; red and
# implementation), TOOLKIT_REPO (a mnemonic-toolkit checkout at the manual PR's
# head; implementation), MNEMONIC_BIN (that checkout's debug `mnemonic`, built with
# `cargo build --bin mnemonic`; with TOOLKIT_REPO), and PINNED_BIN (with TOOLKIT_REPO:
# a directory holding `md`, `ms` and `mk` at the versions the toolkit's manual.yml
# pins, put first on PATH for the toolkit-audit and toolkit-doc-flag-lint-mutation
# steps only, since the gate puts $HOME/.cargo/bin first).
# Not covered: that a re-expected .rs assertion change only adds section 16's
# lines (the step lists those files); that a test's assertions are right or that a RED row fails for
# the reason it names; the BEYOND_HORIZON-first leg of S22; the build's code
# and mutants (the mutation gate is separate); toolkit full CI and its
# doc-flag-lint mutation test unless TOOLKIT_REPO is set; Windows and macOS CI;
# the regtest job (no Core); the manual PDF; independent review.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
mode=${1:-}
case "$mode" in plan|red|implementation) ;; *) echo 'usage: plan-w14s2-s2-gate.sh plan|red|implementation' >&2; exit 2;; esac
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-/scratch/cache/w14s2-s2-plan/target}"
export GATE_LOG_DIR="${GATE_LOG_DIR:-$CARGO_TARGET_DIR/gate-w14s2s2-$(date -u +%Y%m%dT%H%M%SZ)-$mode}"
export CARGO_TERM_COLOR=never
export PATH="$HOME/.cargo/bin:$PATH"
mkdir -p "$GATE_LOG_DIR"
chk=scripts/plan-w14s2-s2-check.py
base=${BASE:-$(git merge-base HEAD origin/master)}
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
nolog() { ! grep -q '^```' design/PLAN_w14s2_s2.md; }
build_mr() { cargo build --locked --bin mr; }
spec_gate() { MR="$CARGO_TARGET_DIR/debug/mr" bash scripts/w14s2-s2-spec-gate.sh "$@"; }
count() { # SET N : compiled count of the set's tests
    cargo nextest list --locked --workspace --all-targets --all-features --message-format json \
        -E "$(python3 -I $chk filter "$1")" 2>"$GATE_LOG_DIR/list-$1.err" | python3 -I $chk count "$1" "$2"
}
nextest_set() { # OUT SET : one nextest run of a set's tests, failures allowed
    cargo nextest run --locked --workspace --all-targets --all-features --no-fail-fast \
        --status-level all --final-status-level all -E "$(python3 -I $chk filter "$2")" >"$1" 2>&1 || true
}
manual_lint() {
    set -euo pipefail
    cargo build -q --locked --bin mr
    local m="$TOOLKIT_REPO/docs/manual" t
    t=$(mktemp -d "$CARGO_TARGET_DIR/manual-mr-tests.XXXXXX")
    cp -R "$m/tests/." "$t/"
    grep -E "^mr( |$)" "$m/tests/cli-subcommands.list" > "$t/cli-subcommands.list"
    cd "$m"
    bash "$m/tests/lint.sh" SRC_DIR="$m/src" TESTS_DIR="$t" MNEMONIC_BIN=true MD_BIN=true MS_BIN=true MK_BIN=true \
        MR_BIN="$CARGO_TARGET_DIR/debug/mr" > "$t/lint.log" 2>&1
    ! grep -q "MR_BIN unset" "$t/lint.log"
}
toolkit_path() { # put PINNED_BIN first on PATH (call in a subshell)
    local d=${PINNED_BIN:?set PINNED_BIN to the directory of md, ms and mk at the versions manual.yml pins in TOOLKIT_REPO} t
    for t in md ms mk; do [ -x "$d/$t" ] || { echo "PINNED_BIN: no executable $d/$t" >&2; return 1; }; done
    PATH="$d:$PATH"
}
toolkit_bins() { printf 'MNEMONIC_BIN=%s MD_BIN=%s MS_BIN=%s MK_BIN=%s' "${MNEMONIC_BIN:?set MNEMONIC_BIN to the debug mnemonic of the toolkit checkout}" "$(command -v md)" "$(command -v ms)" "$(command -v mk)"; }
toolkit_audit() { ( toolkit_path && cd "$TOOLKIT_REPO/docs/manual" && env $(toolkit_bins) make audit $(toolkit_bins) FIXTURES_DIR="$TOOLKIT_REPO/crates/mnemonic-toolkit/tests/fixtures/wallet_import" ); }
toolkit_mutation() { ( toolkit_path && cd "$TOOLKIT_REPO" && env $(toolkit_bins) bash ci/doc-flag-lint.test.sh ); }

run plan-no-code-blocks nolog
run check-selftest python3 -I scripts/test_plan_w14s2_s2_check.py
run rows python3 -I $chk rows
run coverage python3 -I $chk coverage
run trace-quote python3 -I scripts/trace-quote-check.py
run trace-runs python3 -I scripts/trace-runs-check.py
run build-mr build_mr
case "$mode" in
plan)
    run edits-pre python3 -I $chk edits pre
    run followups-open python3 -I $chk followups open
    run spec-gate-default spec_gate
    run spec-gate-selftest spec_gate --self-test
    ;;
red)
    run edits-post python3 -I $chk edits post
    run count-redall count redall 23
    run count-greenall count greenall 20
    run count-typed count typed 1
    run count-plan count plan 6
    run count-all count all 43
    out="$GATE_LOG_DIR/red.log"
    nextest_set "$out" all
    run red-green python3 -I $chk redgreen "$out" redall greenall
    run re-expected python3 -I $chk re-expected "$base"
    run allowlist python3 -I $chk allowlist "$base"
    run spec-gate-default spec_gate
    run rows-in-tests python3 -I $chk rows-in-tests
    ;;
implementation)
    run edits-post python3 -I $chk edits post
    run followups-closed python3 -I $chk followups closed
    run spec-gate-built spec_gate --built
    run spec-gate-selftest spec_gate --self-test
    run count-redall count redall 23
    run count-greenall count greenall 20
    run count-typed count typed 1
    run count-plan count plan 6
    run count-all count all 43
    run rows-in-tests python3 -I $chk rows-in-tests
    run re-expected python3 -I $chk re-expected "$base"
    run allowlist python3 -I $chk allowlist "$base"
    run fmt cargo fmt --all --check
    run clippy cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
    run test cargo nextest run --locked --workspace --all-targets --all-features --no-fail-fast --status-level all --final-status-level all
    run red-green python3 -I $chk redgreen "$GATE_LOG_DIR/test.log" - all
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
        echo "SKIP manual-lint, toolkit-audit, toolkit-doc-flag-lint-mutation (set TOOLKIT_REPO to the toolkit checkout at the manual PR's head, with MNEMONIC_BIN and PINNED_BIN)"
    fi
    ;;
esac
echo "Not covered: that a re-expected .rs assertion change only adds section 16's lines, assertion correctness, RED failure causes, the BEYOND_HORIZON-first leg of S22, mutants, toolkit full CI (unless TOOLKIT_REPO), Windows/macOS CI, the regtest job, the manual PDF, independent review."
if [ "$fail" = 0 ]; then echo "GATE $mode: PASS"; else echo "GATE $mode: FAIL"; exit 1; fi
