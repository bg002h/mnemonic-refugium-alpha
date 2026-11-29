# Build report: mr read-only stdout fix (design/FIX_mr_output_sink_read_only.md)

Branch `fix/mr-output-sink-read-only`; READY head 1274ae4b; base and origin/master e1122339 (did not move at fetch).

## Commits
- 2e92772d `test(RED):` the tests block (output_errors.rs, all.rs)
- fda72d74 `fix:` the code block, TRACE row, both changed blocks (m13a_fold_r5.rs). Short sha in FOLLOWUPS: fda72d7
- 0d2edb68 `design:` FOLLOWUPS: entry `mr-output-sink-read-only-stdout` added after the last crash-sweep entry (Status resolved fda72d7), plus eight deferred-minor entries `mr-output-sink-ro-r1-m1..m4`, `-n1..n4`. Nothing fixed.

## Step 1 (gate text, red, green; one run, rc 0)
- text: PASS (1 tests, 1 code, 2 changed diff blocks, 2 RED rows, 1 guard row, 3 plants)
- red: PASS (every RED row red for its stated reason, every guard row green, the base case table holds)
- green: PASS (rows `1 test run: 1 passed, 4745 skipped`; cases fixed table holds; both TRACE checks)

## RED (as printed, on the base with tests applied)
- read_only_stdout_exits_1_with_the_line: output_errors.rs:34:9 left: Some(0) right: Some(1); `1 test run: 0 passed, 1 failed, 4745 skipped`
- no_access_mode_stdout_exits_1_with_the_line: output_errors.rs:64:5 left: Some(0) right: Some(1); `1 test run: 0 passed, 1 failed, 4745 skipped`
- guard read_write_stdout_keeps_the_output_and_exits_0: `1 test run: 1 passed, 4745 skipped`

## GREEN
`5 tests run: 5 passed, 4741 skipped` (three new rows plus m13a_fold_r5_single_writer_source_scan and m13a_fold_r5_single_writer_scan_bites).

## Gate commands (logs and rc.txt under /scratch/cache/build-mr-output-sink-ro/), on the final code head
- gate script, all stages: rc 0 (text, red, green, plants, suite, lints all PASS)
- gate script self-test: rc 0 (PASS)
- `cargo nextest run --locked -j 6 --workspace --all-targets --all-features --no-fail-fast` (MR_REQUIRE_SHELLS=fish,zsh): rc 0, 4712 tests run: 4712 passed, 34 skipped
- `cargo test --locked --workspace --doc --all-features`: rc 0 (mr_codec 3 passed)
- cargo fmt --all --check: rc 0; cargo clippy --workspace --all-targets --all-features -D warnings: rc 0
- cargo doc (RUSTDOCFLAGS=-D warnings, --document-private-items): rc 0
- ci/repro/vendor-freshness.sh and .test.sh: rc 0
- test_trace_quote_check.py, trace-quote-check.py, test_trace_runs_check.py, trace-runs-check.py: rc 0
- ci/run-decision-test.sh, shared-ci sha256 check, ci/code-docs-check.test.sh, ci/code-docs-check.sh, scripts/pr-merge-check.test.sh: rc 0
- test_w14s2_api_inventory.py and w14s2-api-inventory.py (nextest json): rc 0
- manual-mr job (toolkit pin 7c3c640e, local clone, debug mr): rc 0, 0 markdownlint errors, cspell 43 files 0 issues, lychee 0 errors, root-shaped OK. A first attempt with the clone outside the cwd had cspell check 0 files (rc 1); rerun with the clone under the worktree as CI lays it out passed.
- regtest job (Core 31.1 via ci/regtest/get-core.sh, scripts/regtest-spend/run.sh): rc 0, 31 tests run: 31 passed
- No test was killed by timeout. The mutation gate was not run (brief).

## Left to CI
- cargo test (macos) (runs only when MAC_RUNNER is true; probe compiles; output_errors.rs is compiled out there)
- cargo test (windows), advisory (the non-unix branch of unwritable() compiles under -D warnings; no local Windows)
- Linux musl: no CI leg
- the decide job's run-decision.sh itself (needs the GitHub API), hosted-runner legs, and the mutation gate

## STOPs
STOPs: none

0 Critical, 0 Important, 0 Minor, 0 Nit
