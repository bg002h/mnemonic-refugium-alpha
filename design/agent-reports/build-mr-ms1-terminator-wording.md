# build-mr-ms1-terminator-wording: Sonnet 5.5 (claude-sonnet-5-5)

Base: mr#184 NOT landed (origin/master efcfd124), so base = 7bc9a976 (mr#184 head; PR base master). Toolkit: toolkit#160 NOT landed, base = 7a876e59.
Branches: mr fix/mr-ms1-terminator-wording; toolkit docs/mr-ms1-terminator-wording. Logs /scratch/cache/mr-terminator-wording-logs.

## RED (red.txt, red-codec.txt)
Both ms binaries (0.20.4 installed, 0.20.3 ms-wt): `3 tests run: 0 passed, 3 failed, 3460 skipped` (jf2_s6_verify_mistyped_ms1_next_step, jf3_nit_repair_points_to_the_sibling_tools, jf4_nit_j7n4_an_ms1_with_a_character_missing_is_named). mr-codec: `305 tests run: 303 passed, 2 failed` (jf2_s6_mistyped_ms1_checksum_names_next_step, m10a_seeds_ms1_bip93_refused).
## GREEN (green.txt, green-codec.txt)
Both binaries: `3 tests run: 3 passed, 3460 skipped`. mr-codec: `1282 tests run: 1282 passed, 1 skipped`.
## Tests that changed
mr-cli jf2_items, jf3_items (two pins), jf4_items; mr-codec jf2_items, m10a_seeds; vector m10a_refuse_ms1_corrupted.json (fix commit). The corpus pin (w14s1 hash/count) is unchanged: the vector is in STAGE2, outside the hash. CHANGELOG and FOLLOWUPS per the brief. cargo fmt changed nothing further.
## Gate (head before this report; gate-result.txt, cargo 1.85.0, RUSTFLAGS=-D warnings)
nextest --workspace: `4712 tests run: 4712 passed, 34 skipped`. rc=0: doctest (3 passed), fmt, clippy, doc, vendor-freshness, trace-quote (0 new, 0 stale), trace-runs (0 new, 0 stale), trace-tests, code-docs, rows with both ms binaries (3 passed each).
NOT RUN: regtest (needs Core; no spend path touched), test-windows, test-macos (CI legs), manual-mr (flags only; ci/toolkit-manual.rev not bumped, follows toolkit merge), mutation gate (string-literal change only, no mutants; coordinator step). Plants not run (not asked).
Toolkit: `make lint` in docs/manual rc=2 with 226 FAIL lines, the same count as item T's base and head (local ms/mk older than the pin); manual-lint.log. Both lines (L80, L2101) quote the new mr text exactly.
## STOPs
None.

Counts: Critical 0, Important 0, Minor 0, Nit 0
