# Build report: mr-repair-remedy (item T), Sonnet 5.5 (claude-sonnet-5-5)

Base: origin/master efcfd1247964e712afc22b9db027caef1056ae4f (as the brief; red-commit.diff and fix-commit.diff applied clean).
Branch fix/mr-repair-remedy; commits: RED, fix eccfe9b05b7ce71033e9fa0c2c5051fdb225b278, design e0dac1bc88e2a7de38af0db82656e9553ee8dfcf, then this report.
PRs (draft): mr #184 (bg002h/mnemonic-refugium), toolkit #160 (bg002h/mnemonic-toolkit, branch docs/mr-repair-remedy-manual, head 7a876e59b33b440bf38dbbffc7f6c8c1cdcc6435 on origin/master 09b50500; the brief said 67470572 at brief time, manual.diff still applied clean).

## RED (rows.sh, logs /scratch/cache/mr-repair-remedy-logs/red.txt)
Both ms binaries (ms 0.20.3 installed; ms-wt build): each `3 tests run: 0 passed, 3 failed, 3460 skipped`; `ms repair --ms1` as printed: error: a value is required for '--ms1 <MS1>' (left 64, right 4 / 4 / 2).
## GREEN (green.txt)
Both binaries: `3 tests run: 3 passed, 3460 skipped`. mr-codec suite alone: `1282 tests run: 1282 passed, 1 skipped` (w14s1 corpus pin 413 files, m10a vector replay, corpus_committed).
## Plants (plants.sh, plants.txt): each caught by exactly one named row
A seeds 462 `--ms1 -` -> `--ms1`: jf4_nit_j7n4. B seeds 491 same: jf2_s6_verify. D seeds 491 -> `ms repair -`: jf2_s6_verify. C common.rs -> `--ms1`: jf3_nit_repair. E common.rs -> `--in -`: jf3_nit_repair. F drop the ctrl+d clause at 462: jf4_nit_j7n4. G drop it at 491: jf2_s6_verify. H drop it in common.rs: jf3_nit_repair. (C/E adapted to the new text; F-H added for O1.)
## Tests that changed
mr-cli jf2_items, jf3_items, jf4_items (3 RED rows, run the printed line), helper `ms_repair_as_printed` in jf8_pr64.rs, jf3_nit_mixed_case pin; mr-codec jf2_items, m10a_seeds pins, vector m10a_refuse_ms1_corrupted.json, w14s1 STAGE2 22 -> 23 and 414 -> 413 (hash unchanged by O1: the file is excluded from it); trace-runs allowlist -3.
## Gate (gate.sh, gate-result.txt; one run on head e0dac1bc)
cargo 1.85.0, RUSTFLAGS=-D warnings. nextest --workspace --all-targets --all-features: `4712 tests run: 4712 passed, 34 skipped`. rc=0: decide test, shared-ci hashes, code-docs (+test), pr-merge-check test, w14s2 API inventory (+selftest), doctest, clippy, fmt, doc, vendor-freshness (+test), trace-quote (+test; 0 new, 0 stale), trace-runs (+test; 0 new, 0 stale), rows with both ms binaries (3 passed each).
NOT RUN: regtest (needs Core; no spend path touched), test-windows, test-macos, manual-mr (it checks flags, not printed text; ci/toolkit-manual.rev not bumped: follows toolkit merge).
Toolkit: `make lint` in docs/manual, base and head both rc=2 with the same 226 FAIL lines (the grade's baseline was 11; toolkit master has since moved to the ms 0.20.4 pin and the local ms/mk are older); markdownlint 0 errors, cspell 0 issues. changelog-check.yml fires only on tag pushes: no toolkit CHANGELOG line added.
## Notes (no STOP)
- A first gate attempt was run twice concurrently by my own error (3296 spurious "Permission denied" failures); discarded (gate-bad-concurrent/), rerun once alone.
- FOLLOWUPS entry is the grade's verbatim with the SHA; its Owed line does not mention the ctrl+d clause (the brief said verbatim).
- Toolkit L2101 reads "`mk repair`, `ms repair --ms1 -` (press ctrl+d when finished entering the ms1 string) or `md repair`": the T3 text inserted exactly where the tool string stood.
- The grade's ms master f6b75693 binary is the one in its ms-wt (reported as "ms 0.20.3"); used as the second binary.

Counts: Critical 0, Important 0, Minor 0, Nit 0
