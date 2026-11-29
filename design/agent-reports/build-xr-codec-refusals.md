# Build report: FIX xr codec refusals (items A, B, C), mr

Branch `fix/xr-codec-refusals`, document `design/FIX_xr_codec_refusals.md`. Code = master e5f1e816.

## Commits
- 2508a087 fold of the scoped re-review (M-1 folded; N-1 not folded, STOP 1)
- 48422576 RED (tests blocks only; 26 rows: 16 fail on the base, 10 pass; failing assertions in its body)
- fd6cf6f3 GREEN (code, spec deltas, TRACE rows, trace-runs list; section 6 line measured)
- 4577c7e5 FOLLOWUPS (block Z-followups verbatim, mr#168-merged branch)
- the last commit: this report

## Step 1 results
- M-1: row `m10a_kit_fp_spelling_wrong_fp_letter_bundle_refused` added to A-tests after row 8 (row 8's text). Its RED-table number is 26 (appended; see STOP 2). On the base it FAILs: `["alice=creator:A,B,H", "bob=heir:H#deadbeef"] accepted`. Plant (bundle clause moved outside `!seated &&`, all blocks applied in the worktree, then reverted), `cargo nextest run --locked -p mr-codec -E 'test(/m10a_kit_fp_spelling_wrong_fp/)'`:
  - PASS m10a_kit_fp_spelling_wrong_fp_refused
  - FAIL m10a_kit_fp_spelling_wrong_fp_letter_bundle_refused
  - PASS m10a_kit_fp_spelling_wrong_fp_held_entry_refused
  - Summary 3 tests run: 2 passed, 1 failed
  The CLI row 9 was not run under the plant.
- Gate: `GATE: PASS (apply red green)`; self-test `XR_GATE_BREAK=1 ... red` ends `GATE: FAIL`. To make the self-test run, its break-target count in `scripts/xr-codec-refusals-fix-gate.sh` went 2 -> 3 (row 26 carries the same text).
- Counts in the document updated: 25 -> 26 rows, 15 -> 16 FAIL on the base, "six rows" -> seven, A-trace "Nine rows" -> ten, coverage line "5, 8, 9, 26", hunk headers.

## RED
Per-row assertions: see the body of 48422576. Gate `red` stage: every row as the table states.

## GREEN and gate (logs in /scratch/cache/xr-codec-refusals-build-logs/)
- nextest (`cargo nextest run --locked --workspace --all-targets --all-features --no-fail-fast -j 8`): `Summary [358.075s] 4584 tests run: 4584 passed, 34 skipped`. No slow test timed out. No existing test or snapshot changed (nothing outside section 6's "none").
- Gate `apply red green`: PASS; `built`: `GATE: PASS (built)`.
- doc tests, `cargo clippy ... -D warnings`, `cargo fmt --all --check`, `cargo doc` (RUSTDOCFLAGS="-D warnings"), `vendor-freshness.sh` and its test, `trace-quote-check.py` and its test, `trace-runs-check.py` and its test, `code-docs-check.sh` and its test, `run-decision-test.sh`, `shared-ci.sha256` check, `pr-merge-check.test.sh`, the W14S2 api inventory (10 rows): all exit 0.
- regtest (Core 31.1 via ci/regtest/get-core.sh, `scripts/regtest-spend/run.sh`): `Summary [140.569s] 31 tests run: 31 passed (2 slow), 0 skipped`.
- Not run: Windows and macOS test jobs; `manual-mr` job as such (it needs the toolkit pin; the same lint ran as part of the toolkit `make audit` with `MR_BIN` set); the mutation gate (the coordinator's).
- The nextest run was on fd6cf6f3; the later commits change only docs (FOLLOWUPS, this report).

## Toolkit manual (PR https://github.com/bg002h/mnemonic-toolkit/pull/152, draft, head 0a5f2b4332b7c90bcec331becd48e32609ab2f0f)
Section 8's four old texts occurred verbatim (master still 3982c148). Checks, with the workflow's pinned md/mk/ms CLIs installed under /scratch/cache/xr-pinned-clis: `make audit` (lint incl. `MR_BIN`, verify-examples, anchor-check) exit 0; `ci/doc-flag-lint.test.sh` 15 passed; `ci/doc-gate-guard.test.sh` 158 passed; `ci/apt-cache.test.sh` ok; `make pdf`, `make html` built. (A first audit with newer md/mk in ~/.cargo/bin failed on mk unreleased-marker pins: environment, not the change.)

## STOPs
1. N-1 not folded. Row 18's `--held none` output prints the rerun line as "runs this again with `--held @0` in place of `--held none`, a...", not the report's "runs this again adding `--held @0`, and B is not gone"; with the report's assertion added, green row 18 fails (`no "runs this again adding `--held @0`, and B is not gone" in:`). Row 18 left as it was. The coordinator decides the assertion (e.g. "runs this again with `--held @0` in place of `--held none`", and `@3`; both lines print) and whether FIX 2.1's "each with its rerun line" stays.
2. Numbering choice, flagged because the brief did not fix it: the new RED-table row is number 26 (appended after row 25), so rows 1-25 and every reference to them keep their numbers. Inserting it as 9 would renumber 9-25 throughout the document.

0 C / 0 I / 0 M / 0 N (2 STOPs)
