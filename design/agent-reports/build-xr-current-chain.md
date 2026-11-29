# Build report: FIX xr current chain (mr, branch `fix/xr-current-chain`)

No Critical, no Important found. STOPs: none.

## Commits (on 91ab51ff, code base fe4e09b8)
- b97156bd fold review r1 M-1 (row R6) and N-1 into `design/FIX_xr_current_chain.md`
- 78293773 RED: rows R1-R6 (`tests/all.rs`, `current_chain_address.rs`, `current_chain_current.rs`)
- c84d7dc9 GREEN: spec S1-S4, erratum E78, the nine code files, TRACE rows, runs list
- b13311c7 FOLLOWUPS `xr-current-chain-fix` (section 11 verbatim)
- 39b23f2e fmt: R6 helper line formatted as rustfmt prints it (test file and FIX block)
- d06409c6 FIX sections 6 and 10 numbers after R6
- this report: the last commit

Toolkit: PR https://github.com/bg002h/mnemonic-toolkit/pull/151, branch `docs/xr-current-chain-manual`, head d2aa84441817aaa42c0f3cd9ab26dee17335b57d (toolkit origin/master was still 3982c148; the four old texts of section 9 found once each; `ci/toolkit-manual.rev` unchanged).

## Step 1: M-1 / N-1 fold
Done as the brief says: R6 test + helper `address_open_row_on_set` in section 4 (hunk count 144 -> 195, later 197 after fmt), RED row R6 in section 5, section 7 rows ("R1 and R6 (`address`)" for S1; "R6 (`address`), R4 (`current`)" for S2), TRACE row and runs line in section 8, "at rw `940fe33`" in section 11. The gate reads its rows from the document, so the script needed no edit. Gate result on the fold: text PASS, red PASS, green PASS; `self-test` PASS (`FAIL R1: missing: THIS LINE IS NOT PRINTED`).

## Step 2: RED (against unchanged production code, each by exact name)
- R1 left "shape 0: slot 0: epoch 23" / right "shape 0: slot 0: epoch 34"
- R2 left "slot 0: epoch 12" / right "slot 0: epoch 17"
- R3 left "shape 0: slot 0: epoch 23" / right "shape 0: slot 0: epoch 34"
- R4 left "shape 0: slot 2: epoch 18" / right "shape 0: slot 2: epoch 29"
- R5 left "shape 0: slot 2: epoch 0" / right "shape 0: slot 2: epoch 1"
- R6 left "shape 0: slot 2: epoch 18" / right "shape 0: slot 2: epoch 29" (the base fails on the same assertion as the review's plant)

## Step 3: GREEN
R1-R6 each "1 test run: 1 passed". M-1 plant (scratch, reverted, not committed): `chain: &[]` at address.rs line 156 (the open-row `CardCall`) turns R6 red:
`left: "shape 0: slot 2: epoch 18"`, `right: "shape 0: slot 2: epoch 29"`, "1 test run: 0 passed, 1 failed".

## Step 5: toolkit manual (PR 151)
- `make lint` in the toolkit worktree with `MR_BIN` the built mr: markdownlint 0 errors, lychee 0 errors, flag-coverage, glossary, index, root-shaped OK. FAILs: only the mk-marker lines of `44-mk-cli.md` (my installed `mk` is 0.14.0, the manual pins 0.13.0): environmental, nothing in `45-mr.md`.
- `make anchor-check`: OK (9 danglers match baseline). `verify-examples`: 62 transcripts, the 8 drifts are all mk transcripts (same mk 0.14 vs 0.13).
- `ci/doc-gate-guard.test.sh`, `ci/doc-flag-lint.test.sh`: pass. PDF/HTML build: not run.
- mr's own `manual-mr` job replicated against the toolkit worktree (its pin is unchanged): markdownlint, lychee, flag-coverage, glossary, index, root-shaped pass; cspell "Files checked: 0" there (the copied-tests layout under my log folder; the in-tree `make lint` ran cspell without a FAIL). Not a result about the change.

## Step 6: gate on the head (logs in /scratch/cache/xr-current-chain-build-logs/)
- decide-job scripts (run-decision test, shared-ci sha, code-docs-check test and check, pr-merge-check test): pass
- fmt: first run FAILED (R6 helper line); fixed in 39b23f2e (test file and the FIX block); `cargo fmt --all --check` then clean
- trace: `test_trace_quote_check.py`, `trace-quote-check.py`, `test_trace_runs_check.py`, `trace-runs-check.py`: pass
- vendor freshness and its test: pass
- nextest (`--workspace --all-targets --all-features --no-fail-fast -j 8`): `Summary [ 253.398s] 4555 tests run: 4554 passed, 1 failed, 34 skipped`. The one failure, `version_stamp::audit_a_version_line_matches_this_checkout`, compared the binary's stamp (b13311c7, built before I committed the fmt fix) with HEAD (39b23f2e): my own commit during the run. Rerun alone after rebuild at d06409c6: `version_stamp::` 3 tests run: 3 passed. Not a timeout.
- w14s2 API inventory: PASS (10 rows). Doc tests: pass. clippy `-D warnings`: pass. `cargo doc`: pass.
- regtest (`scripts/regtest-spend/run.sh` on Bitcoin Core 31.1 fetched by `ci/regtest/get-core.sh`, SHA-pinned): pass (every row ok). Own tmp datadirs; `bitcoin.service` and `~/.bitcoin` untouched.
- the document's gate: `all` (text, red, green) PASS on the final doc; `suite`: `Summary [ 225.114s] 4555 tests run: 4555 passed, 34 skipped`, failing 0 listed 0, fmt and clippy PASS; `self-test` PASS.
- Not run: Windows and macOS jobs, `decide` job's remote run-decision, mutation gate (the coordinator's), PDF/HTML build of the manual.

## Snapshots / expected output changed outside section 6's list
None (section 6 lists none; the whole suite passed with no existing row changed).

## Notes (no decision taken)
- Section 6/10 prose numbers moved by R6 (4554 -> 4555 tests; 4455 -> 4456 TRACE rows; 850 -> 851 printed-command rows; advisory 886 -> 887); updated in d06409c6, they are pasted from the runs.
- Not folded (review M-2 / N-2 / N-3 / N-4): the brief names only M-1 and N-1. M-2 is a FOLLOWUPS candidate (`create-receiving-line-min-lead`) the brief does not ask for; left to the coordinator.

0 Critical / 0 Important / 0 Minor / 4 Nit(left as the review has them)
