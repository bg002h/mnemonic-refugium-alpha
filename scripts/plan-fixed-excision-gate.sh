#!/usr/bin/env bash
# Gate for design/PLAN_fixed_excision.md (excise FIXED, W54 and W70).
# plan:           static checks of the plan, its coverage tsv, the spec and
#                 TRACE quotes, the ten deferred minors unapplied (minors pre),
#                 and the pre-build inventory (110 plan rows, schema 44).
# red:            after P1 (RED commit): compiled count per kind, then the red
#                 rows FAIL while control, fixture and refix PASS; then the
#                 plant step (one-line W-LOUD plant in a scratch worktree).
# implementation: after P2/P3: plan json 95 rows, residue, wire, revert and
#                 allowlist checks, the deleted-script-name grep, full CI commands,
#                 every named row PASS, the regtest row (required), the minors
#                 post (P3) or pre (P2 head: MINORS_PHASE=pre).
# Usage: bash scripts/plan-fixed-excision-gate.sh plan|red|implementation
# Env: CARGO_TARGET_DIR (under /scratch), GATE_LOG_DIR, BASE (default
# merge-base with origin/master), MR_BITCOIN_BIN (a Core bin dir: required in
# implementation, optional in red), MINORS_PHASE (pre|post, implementation
# only, default post), PLAN_ROWS (plan mode, default 110), TOOLKIT_REPO (a
# toolkit checkout at the manual PR's head: manual lint and manual residue).
# Not covered: whether an assertion, advice text or fixture is right, failure
# causes (a RED row may fail for another reason), mutants (the mutation gate is
# separate), the "override:" word in the manual (no grep: the W-LOUD why may
# quote it; whole-diff review), the manual PDF, toolkit full CI and the
# toolkit's ci/doc-flag-lint.test.sh mutation self-test (the toolkit PR's own
# CI), gate-w14s2-plan.sh (not run, E64; the w14s2-plan-live step runs its live
# checks), the m14 regtest row in red mode when MR_BITCOIN_BIN is unset,
# Windows and macOS CI, independent review.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
mode=${1:-}
case "$mode" in plan|red|implementation) ;; *) echo 'usage: plan-fixed-excision-gate.sh plan|red|implementation' >&2; exit 2;; esac
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-/scratch/cache/mr-fixed-excision-plan/target}"
export GATE_LOG_DIR="${GATE_LOG_DIR:-$CARGO_TARGET_DIR/gate-fixed-$(date -u +%Y%m%dT%H%M%SZ)-$mode}"
export CARGO_TERM_COLOR=never
export PATH="$HOME/.cargo/bin:$PATH"
mkdir -p "$GATE_LOG_DIR"
chk=scripts/plan-fixed-excision-check.py
REGTEST_ROW=m14_regtest_migration_per_member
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
w14s2_live() { # Build impact 7 (E64): the live checks of scripts/gate-w14s2-plan.sh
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
nolog() { ! grep -q '^```' design/PLAN_fixed_excision.md; }
count() { # KIND N : compiled count (an #[ignore]d row is listed too)
    cargo nextest list --locked --workspace --all-targets --all-features --message-format json --run-ignored all \
        -E "$(python3 -I $chk filter "$1")" 2>"$GATE_LOG_DIR/list-$1.err" | python3 -I $chk count "$1" "$2"
}
schema44() { python3 -I scripts/w14s2-plan/inventory.py --require-legs | grep -q '"schema": 44'; }
reg_env() { # run args with the regtest environment when a Core bin dir is given
    if [ -n "${MR_BITCOIN_BIN:-}" ]; then env MR_REQUIRE_BITCOIND=1 "$@"; else "$@"; fi
}
nextest_kinds() { # DIR OUT KINDS : one nextest run of the rows of KINDS in DIR
    local ign=()
    [ -n "${MR_BITCOIN_BIN:-}" ] && ign=(--run-ignored all)
    ( cd "$1" && reg_env cargo nextest run --locked --workspace --all-targets --all-features --no-fail-fast \
        "${ign[@]}" -E "$(cd "$OLDPWD" && python3 -I $chk filter "$3")" ) >"$2" 2>&1 || true
}
skip_regtest() { if [ -n "${MR_BITCOIN_BIN:-}" ]; then echo ""; else echo "$REGTEST_ROW"; fi; }
plant() { # Build impact 10: the one-line W-LOUD plant, in a scratch worktree
    local wt="$CARGO_TARGET_DIR/plant-wt" f=crates/mr-codec/src/kits.rs rc=0
    git worktree remove --force "$wt" 2>/dev/null || true
    git worktree add --detach "$wt" HEAD || return 1
    if [ "$(grep -c -F 'if loud && !card.accept_creator_cannot_spend {' "$wt/$f")" != 1 ]; then
        echo "plant site not found exactly once in $f"; rc=1
    else
        sed -i 's/if loud && !card.accept_creator_cannot_spend {/if loud {/' "$wt/$f"
        git -C "$wt" diff --stat | tail -1
        nextest_kinds "$wt" "$GATE_LOG_DIR/plant-run.log" red+control+fixture+refix
        python3 -I $chk redgreen "$GATE_LOG_DIR/plant-run.log" - control+fixture+refix "$(skip_regtest)" || rc=1
    fi
    git worktree remove --force "$wt"
    return $rc
}
revert_check() { # Build impact 3: the four paths equal d04e90c9
    git diff --quiet d04e90c9 -- crates/mr-codec/src/handout.rs crates/mr-codec/src/fold_j_pages.in \
        crates/mr-cli/tests/snapshots/cli_tests__m11_golden__member_oh_for_spend_slot1.snap \
        crates/mr-cli/tests/snapshots/cli_tests__m11_golden__pinned_constants.snap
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
manual_residue() { # the unknown-block-key quote of `fixed` may stay (Plan section 7)
    local f="$TOOLKIT_REPO/docs/manual/src/40-cli-reference/45-mr.md"
    ! grep -n -E '\bFIXED\b|accept-creator-cannot-spend' "$f" &&
    ! { grep -n -E '`fixed`|is fixed:' "$f" | grep -v 'unknown block key'; }
}

run plan-no-code-blocks nolog
run coverage python3 -I $chk coverage
run check-selftest python3 -I scripts/test_plan_fixed_excision_check.py
run trace-quote python3 -I scripts/trace-quote-check.py
run trace-runs python3 -I scripts/trace-runs-check.py
case "$mode" in
plan)
    run minors-pre python3 -I $chk minors pre
    run plan-inventory-tests python3 -I scripts/w14s2-plan/test_inventory.py
    run plan-inventory python3 -I scripts/w14s2-plan/inventory.py
    run schema-count schema44
    run plan-count python3 -I $chk plan-count "${PLAN_ROWS:-110}"
    ;;
red)
    echo 'SKIP plan-inventory (body hashes are recomputed in P2 step 8)'
    run plan-count python3 -I $chk plan-count 110
    run count-delete count delete 0
    run count-control count control 8
    run count-red count red 49
    run count-fixture count fixture 15
    run count-refix count refix 34
    out="$GATE_LOG_DIR/red.log"
    nextest_kinds "$PWD" "$out" red+control+fixture+refix
    run red-green python3 -I $chk redgreen "$out" red control+fixture+refix "$(skip_regtest)"
    run plant plant
    ;;
implementation)
    base=${BASE:-$(git merge-base HEAD origin/master)}
    run plan-inventory-tests python3 -I scripts/w14s2-plan/test_inventory.py
    run plan-inventory python3 -I scripts/w14s2-plan/inventory.py
    run schema-count schema44
    run plan-count python3 -I $chk plan-count 95
    run residue-src python3 -I $chk residue
    run fixed-grep python3 -I $chk fixed-grep
    run wire-untouched python3 -I $chk wire "$base"
    run revert-check revert_check
    run allowlists git diff --quiet 5ed5b66f -- scripts/trace-runs-allowlist.txt scripts/trace-quote-allowlist.txt
    if [ "${MINORS_PHASE:-post}" = pre ]; then
        run minors-pre python3 -I $chk minors pre
    else
        run minors-post python3 -I $chk minors post
    fi
    run count-delete count delete 0
    run count-control count control 8
    run count-red count red 49
    run count-fixture count fixture 15
    run count-refix count refix 34
    run fmt cargo fmt --all --check
    run clippy cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
    run test cargo nextest run --locked --workspace --all-targets --all-features --no-fail-fast
    run w14s2-plan-live w14s2_live
    run doctest cargo test --locked --workspace --doc --all-features
    run doc env RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features
    run api-inventory-test python3 -I scripts/test_w14s2_api_inventory.py
    run api-inventory bash -c 'cargo nextest list --locked --workspace --all-targets --all-features --message-format json > "$GATE_LOG_DIR/api-tests.json" && python3 -I scripts/w14s2-api-inventory.py --nextest-json "$GATE_LOG_DIR/api-tests.json"'
    run trace-selftests bash -c 'python3 -I scripts/test_trace_quote_check.py && python3 -I scripts/test_trace_runs_check.py'
    run vendor-freshness bash ci/repro/vendor-freshness.sh
    run api-stub bash scripts/api-stub-check.sh
    run decide-run-decision bash ci/run-decision-test.sh
    run decide-shared-ci sha256sum --check --strict ci/shared-ci.sha256
    run decide-code-docs-test bash ci/code-docs-check.test.sh
    run decide-code-docs bash ci/code-docs-check.sh
    run decide-pr-merge bash scripts/pr-merge-check.test.sh
    run red-green python3 -I $chk redgreen "$GATE_LOG_DIR/test.log" - red+control+fixture+refix "$REGTEST_ROW"
    if [ -n "${MR_BITCOIN_BIN:-}" ]; then
        run regtest bash -c 'bash scripts/regtest-spend/run.sh "$MR_BITCOIN_BIN" > "$GATE_LOG_DIR/regtest-run.log" 2>&1; c=$?; cat "$GATE_LOG_DIR/regtest-run.log"; [ $c = 0 ] && grep -E "PASS .*'"$REGTEST_ROW"'" "$GATE_LOG_DIR/regtest-run.log"'
    else
        echo "FAIL regtest (set MR_BITCOIN_BIN to a Core bin dir: a skipped row is not a pass; Build impact 11)"
        fail=1
    fi
    if [ -n "${TOOLKIT_REPO:-}" ]; then
        run manual-lint bash -c "$(declare -f manual_lint); manual_lint"
        run manual-residue bash -c "$(declare -f manual_residue); manual_residue"
    else
        echo "SKIP manual-lint, manual-residue (set TOOLKIT_REPO to a toolkit checkout at the manual PR's head)"
    fi
    ;;
esac
echo "Not covered: assertion/advice/fixture correctness, failure causes, mutants, the word \"override:\" in the manual, the manual PDF, toolkit full CI and the toolkit's ci/doc-flag-lint.test.sh mutation self-test, gate-w14s2-plan.sh (not run, E64), the m14 regtest row in red mode when MR_BITCOIN_BIN is unset, Windows/macOS CI, independent review."
if [ "$fail" = 0 ]; then echo "GATE $mode: PASS"; else echo "GATE $mode: FAIL"; exit 1; fi
