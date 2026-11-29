# Build report: batch 1

## Heads and PRs

- bg002h/mnemonic-refugium `build/batch-1`: head 87339bf4 (RED a86f6468, GREEN 1e2d3bfe, close 36df2ede, record 87339bf4). Draft PR #86.
- bg002h/mnemonic-toolkit `build/mr-batch-1-manual`: head 8692e898 (toolkit origin/master base 1b788d7b). Draft PR #106.
- Nothing reviewed, marked ready, merged or deleted.

## Step 3 gate (toolchain 1.85.0, clippy 0.1.85; logs in target/gate/)

| Run | Measured |
|---|---|
| nextest | exit 0; 3732 tests run: 3732 passed, 31 skipped (N0 3718 + 14, S0 31) |
| doc | exit 0; test result: ok. 1 passed |
| fmt / clippy -D warnings | exit 0 / exit 0 |
| vendor-freshness | exit 0; OK line as expected |
| trace-quote-check | exit 0; 0 new, 189 allowlisted, 0 stale, 0 unparsed (3049 rows quote spec text, +14 vs step 0's 3035); its tests OK |
| rows by exact name | exit 0; 14 tests run: 14 passed; TRACE holds 14 B1 rows (expected 14) |
| regtest (Core v31.1.0) | exit 0; 31 tests run: 31 passed |
| RED run | exit 100; 14 run: 2 passed, 12 failed, reasons as the plan lists, no warning lines |
| toolkit | self-test OK 17 cases; chapter scan exit 0; markdownlint, cspell, lychee exit 0; make -C docs/manual lint exit 0 (7/7); BIP-39 list sha 2f5eed53...dbda, 2048 lines |

## Deviations and rulings

- Step 0 re-check: the `m13a_common` grep printed 4 lines (including `preset_template`) where the plan says three. Stopped and asked; owner ruling (Brian, 2026-10-12, "Yes"): the 4-line count is accepted as correct, a plan miscount (`preset_template` present since 5c671715 on 2026-09-29, before the plan), not moved code.
- Toolkit origin/master had moved from the plan's 4d703bb4 to 1b788d7b; all 14 step T edits applied.
- Step 3's first rows run failed only because of my own broken env-file quoting (empty ROWS); re-run once with the right filter, exit 0, 14 passed. Not a code issue.
- I also ran `make -C docs/manual lint` in the toolkit worktree (with MD_BIN/MK_BIN/MS_BIN set), beyond the plan's list; I added that line to the toolkit commit message.
- Step 0 does not tell me to close FOLLOWUPS mr-spec-batch-1-r2-deferred-minors M1, M2, N4: left untouched.
