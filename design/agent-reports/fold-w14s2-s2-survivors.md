**⚠ Blocked: the gate does not pass, so nothing is committed or pushed (3 tests added and passing; gate FAIL on commit-order and network checks; see Step 2)**

# Fold report: W14S2 S2 survivor tests (I-1..I-3)

Brief: `/scratch/code/shibboleth/refugium-coordinator/coordinator/briefs/fold-w14s2-s2-survivors.md`. Worktree `/scratch/cache/w14s2-s2-build`, branch `build/w14s2-s2`.

## Step 1: apply patch and run the three tests

- `git apply /scratch/cache/w14s2-s2-survivor-tests.patch` applied cleanly to `crates/mr-cli/tests/w14s2s2_order.rs`.
- Byte check: each of the three added test functions was extracted from the patch and from `design/agent-reports/survivors-w14s2-s2.md` (I-1, I-2, I-3 code blocks) and compared. All three identical: `w14s2s2_current_tip_at_later_boundary` (I-1), `w14s2s2_boundary_create_line_ending_c_at_e_hi` (I-2), `w14s2s2_boundary_create_line_tip_at_later_boundary` (I-3).
- Toolchain: `cargo 1.85.0`, matches `rust-toolchain` pin.
- Brief's filter run as printed: 3 tests run, 3 passed, 4550 skipped (exit 0). Log: `/tmp/claude-1000/-scratch-code-shibboleth-refugium-coordinator-coordinator/00430d3f-64cd-4226-a6f6-913e7bc764cf/scratchpad/step1b.log`.
- An earlier run with `-p mr-cli` added also gave 3 passed (not used as the result).

## Step 2: gate (FAIL, not committed)

Command run as printed in the brief, output to `/tmp/claude-1000/-scratch-code-shibboleth-refugium-coordinator-coordinator/00430d3f-64cd-4226-a6f6-913e7bc764cf/scratchpad/gate.log` (`gate exit=1`). Last lines:

```
PASS fmt
PASS clippy
PASS test
PASS red-green
PASS doctest
PASS doc
PASS trace-selftests
FAIL vendor-freshness (...)
    ssh: Could not resolve hostname github.com: Temporary failure in name resolution
    fatal: Could not read from remote repository.
    ::error::vendor-freshness: cannot fetch https://github.com/bg002h/descriptor-mnemonic at 6cf6599ab71eb37adef836641095fb3c8756784f
PASS decide-run-decision
PASS decide-shared-ci
PASS decide-code-docs-test
PASS decide-code-docs
PASS decide-pr-merge
PASS manual-lint
PASS toolkit-audit
PASS toolkit-doc-flag-lint-mutation
Not covered: ...
GATE implementation: FAIL
gate exit=1
```

Failures, all in the gate's own output:

1. `check-selftest` FAIL and `re-expected` FAIL: both say "uncommitted test changes (JSON baselines are read at HEAD, subjects from the log): commit first". The gate needs `crates/mr-cli/tests/w14s2s2_order.rs` committed before it can run these checks. The brief's order (gate, then commit with the gate's last lines in the message) cannot satisfy this. Undecided: commit first and then gate (and amend the message with the output), or another order. STOP.
2. `vendor-freshness` FAIL: step 3 of `ci/repro/vendor-freshness.sh` fetches `https://github.com/bg002h/descriptor-mnemonic` and this sandbox has no DNS for github.com. It is an environment failure, not a test failure. Passing it needs network access (sandbox override), which I did not take without a decision.

Result: the brief requires the gate to pass. It does not. Nothing was committed.

## Step 3: FOLLOWUPS (not done)

Held: the `w14s2-s2-survivor-minors` item is not written, because the gate has not passed and the brief orders the FOLLOWUPS commit after the gate's commit.

## Step 4: push (not done)

Not pushed. Branch `build/w14s2-s2` head is still `7efff50d`. The draft (mr#152) was not touched. tk#142 was not touched. The mutation gate was not run.

## Current worktree state

- `crates/mr-cli/tests/w14s2s2_order.rs`: 31 lines added (the three survivor tests), uncommitted.
- `design/agent-reports/fold-w14s2-s2-survivors.md`: this report, uncommitted.
- No other changes.

## Counts

Tests added: 3 · passing: 3 · gate result: FAIL (not passed; blocked on commit order and network) · head SHA: 7efff50d (no new commit)


