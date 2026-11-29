# Build report: FIX xr create shapes (mr-6), branch fix/xr-create-shapes

Document: `design/FIX_xr_create_shapes.md`. STOPs: none.

## Commits (in order)
- Merge of origin/master (0bc4d99e, mr PR 172, is an ancestor) into the branch: a plain merge, no conflicts.
- `3292e9e2` re-anchor on master 0bc4d99e: one block, the tests diff block for `crates/mr-cli/tests/fj1_succ.rs`. Master appended a test after `fj1_create_flag_card`, so the hunk's three context lines and its header (-1465,3 to -1480,3) moved to the new end of file; every added line is byte-equal. Nothing else moved (the other blocks, the code blocks and all 54 text deltas applied as they were).
- `2db7b42b` RED: R1-R10 (the tests blocks), each run by its exact name and failing.
- `dc3a816b` GREEN: code (sections 3.1-3.7), section 6's re-expects and snapshots, FOLLOWUPS entries of section 11.
- spec, TRACE commit: sections 2 and 8 (S1-S7, ten XRCS rows, three runs-list lines).
- This report, then the push.
- Toolkit manual PR (draft): https://github.com/bg002h/mnemonic-toolkit/pull/155 (branch `docs/xr-create-shapes-manual`, head c671775ebc377ca96b0708e5fc08c370810efc29), M1-M4 only.

## Gate before code (merged head 4878bc76, `FIX_BASE=<merged head>`)
`text`: PASS (54 text deltas). `red`: the tests patch did not apply (fj1_succ.rs context, fixed by the re-anchor); after it, every row RED for its stated reason. `green`: PASS, R1-R9 "1 test run: 1 passed, 3393 skipped", R10 "1 test run: 1 passed, 1282 skipped"; trace-quote-check 0 new misses; trace-runs-check 0 new misses. (A first merged-head run collided with a second one in the same scratch dir and reported a spurious text-10 FAIL; rerun alone: PASS.)

## RED lines (real tree)
Each: R1-R9 "1 test run: 0 passed, 1 failed, 3393 skipped" (R3-R9 on the merged tree's own count), R10 "1 test run: 0 passed, 1 failed, 1282 skipped" (full list in the RED commit body; log `/scratch/cache/build-xr-create-shapes/red-real.log`).

## Gate (logs under /scratch/cache/build-xr-create-shapes/)
- gate `suite` stage in the real tree: `4643 tests run: 4643 passed (1 slow), 34 skipped`; failing: 0; section 6 lists 27, of which passed: 27; fmt and clippy clean.
- CI nextest (`--workspace --all-targets --all-features --no-fail-fast -j 6`): `4643 tests run: 4643 passed (6 slow), 34 skipped`.
- doc tests: ok (rc 0). fmt `--all --check`: rc 0. clippy `--workspace --all-targets --all-features -D warnings`: rc 0. rustdoc `-D warnings`: rc 0.
- vendor-freshness: (4/4) OK; its test: 24 passed, 0 failed.
- trace-quote-check: 4544 rows, 0 new, 0 stale; its test OK. trace-runs-check: 0 new, 0 stale; its test OK.
- ci/run-decision-test.sh 52 passed; shared-ci hashes OK; code-docs-check 41 passed and the check OK; pr-merge-check 23 passed; w14s2 API inventory test OK and 10 rows.
- regtest job (Core 31.1 via get-core.sh, run.sh): `31 tests run: 31 passed (3 slow), 0 skipped`.
- toolkit manual lint in the `manual-mr` job's shape (MR_BIN = this tree's mr, toolkit master plus M1-M4): rc 0, 7/7 steps OK. `ci/toolkit-manual.rev` unchanged.

## Not run / caveats
- Mutation gate (the coordinator's). The gate script's `self-test` and `heads` stages (not CI jobs). Windows and macOS test jobs; the `decide`/`manual-mr` jobs' checkout of the pinned toolkit commit (the equivalent lint ran on toolkit master plus the edit).
- Toolkit side: with the locally installed md/ms/mk, `lint.sh` step 4 and `ci/doc-flag-lint.test.sh` baseline fail on mk-cli "(unreleased: mk-cli after 0.13.0" markers against an installed mk 0.14 (environment, not 45-mr.md; no failure names 45-mr.md); the mutation test's mr cases G0/G1/G3 pass; `make audit` and the PDF build not run. Toolkit CI is the arbiter.
- The FOLLOWUPS entry `xr-create-shapes-fix` was appended as the document states (status `owed-to-build`); the toolkit PR merge and the `ci/toolkit-manual.rev` bump remain.

## Snapshot / expected-output lines changed outside the document's own list
None.

Counts: Critical 0, Important 0, Minor 0.
