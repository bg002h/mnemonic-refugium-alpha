# Build report: xr-held-value-position (mr-10)

Document `design/FIX_xr_held_value_position.md`; branch `fix/xr-held-value-position`.

## Steps
- Merge: `0bc4d99e` is an ancestor of origin/master; plain merge of origin/master (0bc4d99e) was clean (merge commit 35c7e96e). No conflicts.
- Gate before code (`apply red green` on the merged head): GATE PASS, no block needed re-anchoring (log `/scratch/cache/build-xr-held-value-position/gate1.txt`). trace-quote-check 0 new, trace-runs-check 0 new, fmt clean.

## Commits (after the merge)
- 57a5b2cf tests (H-tests, H-update), RED
- d8bc8209 code (H-code), GREEN
- 11547c12 spec (H-spec)
- e9e76c5f trace, wording (H-trace, H-wording)
- 08f4ed78 followups (H-followups)

## RED lines (base code with H-tests and H-update; also in the first commit body)
red row  1 held_position_one_bad_value: ok (fail)
red row  2 held_position_secret_string_not_echoed: ok (fail)
red row  3 held_position_bad_first: ok (fail)
red row  4 held_position_bad_last: ok (fail)
red row  5 held_position_counts_across_flags: ok (fail)
red row  6 held_position_first_bad_of_several: ok (fail)
red row  7 held_position_list_bad_element: ok (fail)
red row  8 held_position_empty_value: ok (fail)
red row  9 held_position_seat_out_of_range_unchanged: ok (pass)
red row 10 held_position_none_with_seats_unchanged: ok (pass)
red row 11 held_position_bad_value_before_none_rule: ok (fail)
red row 12 held_position_card_string_after_held: ok (fail)
red row 13 held_position_item_after_held: ok (fail)
red row 14 fj3_refuse_held_value: ok (fail)
red row 15 fj3_held_takes_item: ok (fail)
red row 16 fj3_refuse_step2_order: ok (fail)
red row 17 fj3_refuse_steps_order: ok (fail)
red row 18 fj3_refuse_remedies_run: ok (fail)
red row 19 fj3_held_hot_seat: ok (fail)

## GREEN lines (all blocks)
green row  1 held_position_one_bad_value: ok (pass)
green row  2 held_position_secret_string_not_echoed: ok (pass)
green row  3 held_position_bad_first: ok (pass)
green row  4 held_position_bad_last: ok (pass)
green row  5 held_position_counts_across_flags: ok (pass)
green row  6 held_position_first_bad_of_several: ok (pass)
green row  7 held_position_list_bad_element: ok (pass)
green row  8 held_position_empty_value: ok (pass)
green row  9 held_position_seat_out_of_range_unchanged: ok (pass)
green row 10 held_position_none_with_seats_unchanged: ok (pass)
green row 11 held_position_bad_value_before_none_rule: ok (pass)
green row 12 held_position_card_string_after_held: ok (pass)
green row 13 held_position_item_after_held: ok (pass)
green row 14 fj3_refuse_held_value: ok (pass)
green row 15 fj3_held_takes_item: ok (pass)
green row 16 fj3_refuse_step2_order: ok (pass)
green row 17 fj3_refuse_steps_order: ok (pass)
green row 18 fj3_refuse_remedies_run: ok (pass)
green row 19 fj3_held_hot_seat: ok (pass)

## Gate on the final head (logs under /scratch/cache/build-xr-held-value-position/)
- nextest -j 6 --locked --workspace --all-targets --all-features --no-fail-fast: Summary [ 653.053s] 4646 tests run: 4646 passed, 34 skipped (no timeout kills; 4635 document rows plus 11 rows from master)
- doc tests: ok (3 passed); fmt: rc 0; clippy -D warnings: rc 0; cargo doc (CI flags): rc 0
- vendor-freshness.sh and .test.sh (24 passed): rc 0
- trace-quote-check, trace-runs-check and their tests: rc 0 (0 new misses)
- ci/run-decision-test, shared-ci sha256, code-docs-check (+test), pr-merge-check test (23 passed): rc 0
- w14s2 API inventory (10 rows): PASS
- gate script `built` stage: GATE PASS (19 rows)
- regtest (Bitcoin Core 31.1 via ci/regtest/get-core.sh, scripts/regtest-spend/run.sh): rc 0
- Not run: Windows and macOS test jobs, the `decide` job's run-decision against GitHub, the `manual-mr` job as CI runs it (pinned toolkit rev checkout); instead `docs/manual/tests/lint.sh` was run with MR_BIN set to this build against the toolkit PR's chapter: OK 7/7. The mutation gate is the coordinator's. The gate's `suite` stage was not run separately (the real-tree nextest above is the suite).

## Toolkit manual
Toolkit PR https://github.com/bg002h/mnemonic-toolkit/pull/153 (draft), branch docs/xr-held-value-position-manual, head d9a251a80be2acb4d2a2cf109bbff8b92a1836db: 45-mr.md Step 2 only. `ci/doc-flag-lint.test.sh` run locally with the installed CLIs: 10 passed, 5 failed, all from the installed mk being 0.14.0 against the chapter's 0.13.0 markers (baseline fails on mk markers unrelated to this change); CI runs it with the pinned CLIs. `ci/toolkit-manual.rev` left unchanged.

## Snapshot or expected-output lines changed outside the document's list
None.

STOPs: none

Counts: 0 Critical, 0 Important, 0 STOPs.
