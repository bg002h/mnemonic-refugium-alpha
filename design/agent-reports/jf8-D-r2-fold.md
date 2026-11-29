# JF8 Part D, review r2 fold (of `whole-diff-mr-JF8-D-r2.md`, C=0 I=0 M=2 N=3)

## Shas

- Refugium worktree `jf8d`, base `92926b63`:
  - code and tests `89fbc7b4` (RED then GREEN, one commit);
  - docs `fa1b76be` (TRACE, errata E58, FOLLOWUPS);
  - this report, the commit after `fa1b76be` (`git log -1 -- design/agent-reports/jf8-D-r2-fold.md`).
- Toolkit worktree `jf8d`, base `e80cc5aa`: manual `3de40aa2`.

## Gates

- `mr-gate`: fmt, doctest, clippy, rustdoc, vendor exit 0; nextest 3258 run, 3258 passed, 31 skipped (was 3256; +2 rows).
- Core rows (`scripts/regtest-spend/run.sh`): exit 0, 31 of 31 rows ok (each "1 passed").
- Manual `make lint` (docs/manual, the worktree's debug `mr`): exit 0.
- Vectors: `mr vectors --out DIR` and `diff -r DIR crates/mr-codec/tests/vectors`: identical.
- TRACE by script: every phase row's columns sum to its Rows; the Rows sum to the Total 2,580 (D 99, P 976, W 125, O 524, F 226, V 215, A 415); JF8 108; all 117 `jf8_` fns are TRACE rows, none extra.

## RED evidence

Rows first, code unchanged, `-E 'test(/(^|::)jf8_d_r2_/)'`: 2 run, 0 passed, 2 failed.
- `jf8_d_r2_m1_parentage_way_names_records_a_kit_holds`: failed on `t.contains(PARENTAGE_WAY)` (jf8_d_items.rs, the member lead).
- `jf8_d_r2_m2_seed_not_hot_parent_names_the_record_card_cause_and_check`: failed on the new cause text in `verify`.

## Advice followed

Both rows follow the new text literally on HOTR_wrong (rebuilt with `hotr_wrong()`): `verify CARD --network testnet --seeds A --hot-record A/24/0 --hot-parent-passphrase no --hot-key` plus child 24/0's five records derived from seed A (`hot_keys(child_of(parent, 0), path)`), no mint transcript. Exit 1, "hot child 24/0 of seed A does not match this card and its record", "mint again and engrave again". The `--hot-parent-passphrase no` flag is what the checklist's `…` elides (verify requires it with `--hot-record`). M-2's row runs the same check after asserting the text in `verify` and `address`.

## Finding to change

- **M-1:** `crates/mr-codec/src/error.rs` `hot_parent_check` now says "with the hot child's records (the hot device's, or child 24/0's from seed A's signer; the mint's transcript has them too, where it was kept)"; "mint again" kept. Manual quote updated.
- **M-2:** `Error::SeedNotHotParent` lists "or a card minted from another child's record" and appends `seed_not_hot_parent_check`, which wraps the one `hot_parent_check` text (no copy; `hot_parent_way` uses it too). Manual quote updated.
- **N-1:** recorded, not folded (errata E58, FOLLOWUPS, owning phase none). Not unsound; making the file refuse undoes r1's N-1, making the value accept changes a pinned refusal.
- **N-2:** TRACE "Counts per phase" paragraphs for the r1 fold (97 to 106, 2,569 to 2,578) and this fold (106 to 108, 2,578 to 2,580).
- **N-3:** the manual's own sentence now presents "no kit holds an mk1 plate for it" as the spec's pinned form that §5c's kit rule contradicts; the spec-thread item stands.

## Re-pins (old text pinned verbatim)

`jf8_d_r1_i2_hot_parent_lead_sends_a_record_card_to_the_parentage_check` (way-out text), `jf_verify_hot_parent_named_letter_refused`, `jf_verify_warnings_before_error`, `jf_verify_sibling_same_letter_seed_text` (jf_wrong_seed.rs), `jf_seat_hot_parent_letter_not_exempt` (jf_seating.rs). The first gate run failed exactly these four plus the two new rows (6 failed); after re-pinning, 0.

## Not checked

seating.rs notes that `export` and `member --for-spend` keep a parent-letter seed and warn with the cause; whether that warning reuses `SeedNotHotParent`'s Display, and so carries the new tail, was not checked. The gate is green either way.
