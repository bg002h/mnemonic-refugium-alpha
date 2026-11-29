# JF8-D review r1 fold report

Fold of `design/agent-reports/whole-diff-mr-JF8-D-r1.md` (C=0 I=2 M=5 N=3),
persisted at `17599065`. Worktrees: refugium
`/scratch/code/shibboleth/mnemonic-refugium-jf8d` (branch `jf8d`) and toolkit
`/scratch/code/shibboleth/tk-worktrees/jf8d` (branch `jf8d`). Nothing pushed.

## Shas

| Repo | Commit | Sha |
|---|---|---|
| refugium | RED (9 rows, no code) | `96d337f1` |
| refugium | GREEN (code, re-pins) | `abe5c044` |
| refugium | docs (TRACE, E58, FOLLOWUPS) | `f64de8e9` |
| refugium | this report | the commit that adds this file |
| toolkit | manual `45-mr.md` | `e80cc5aa` |

## Gate and Core

- `mr-gate` on `f64de8e9` (final): fmt 0, nextest 0 (3,256 run, 3,256
  passed, 31 skipped: the `#[ignore]`d Core rows), doctest 0, clippy 0,
  rustdoc 0, vendor 0. (The first GREEN gate found 4 intended M-5 re-pins;
  the second found one test file's formatting; both fixed before
  `abe5c044`.)
- Exact-name rows, `-E 'test(/(^|::)jf8_d_r1_/)'`: 9 run, 9 passed (TRACE:
  9 rows).
- Core rows, `scripts/regtest-spend/run.sh` with bitcoind 31.1: 31 run, 31
  passed, 0 skipped.
- Vectors: `mr vectors --out DIR`, `diff -r` against
  `crates/mr-codec/tests/vectors`: identical (no re-pin).
- Toolkit `make lint` from `docs/manual` with the given binaries (`MR_BIN`
  this tree's GREEN `mr`): exit 0.
- TRACE by script: every phase row's columns sum to its Rows; column sums
  equal the Total (2,578; P 974); JF8 106; all 115 `jf8_` fns in the tree
  are TRACE rows, none extra.
- Code bans over the added non-test lines: none.

## RED evidence

`96d337f1`, 9 rows, run before any code: 9 run, 0 passed, each on its own
item's assertion:

| Row | Failed on |
|---|---|
| `jf8_d_r1_i1_mistyped_parent_passphrase_warns_the_hot_child` | no "passphrase given is wrong" warning; exit 0 with only the letter-collision line |
| `jf8_d_r1_i2_hot_parent_lead_sends_a_record_card_to_the_parentage_check` | the tail was "give the hot child's own words with `--seeds`; no kit holds an mk1 plate for it" |
| `jf8_d_r1_n3_hot_parent_causes_name_another_seed_of_the_letter` | the cause list lacked "another seed of letter A" |
| `jf8_d_r1_m1_seat_line_wrong_letter_says_card_or_copy_and_both_followed` | the old "the card gives seat @2 the wrong letter D … the creator mints" |
| `jf8_d_r1_m2_record_of_another_letters_seed_is_not_said_to_fill_a_seat` | "record 2 is seat @1's key, which seed 1 already fills" for a letter-C seed |
| `jf8_d_r1_m3_chunk_clause_holds_for_strings_in_any_order` | "compare it with chunk 0's length" for chunk 1 typed first |
| `jf8_d_r1_m4_a_real_file_with_a_placeholder_like_name_is_read` | "`JF8D_BOB_PLATES` is a placeholder" for a real file |
| `jf8_d_r1_m5_seed_plate_refusal_keeps_the_pinned_text_whole` | the parenthesis split "a wrong passphrase … ; drop one or fix it" |
| `jf8_d_r1_n1_keys_file_stray_group_and_short_plate_read_as_values_do` | "give the whole plate, in quotes" on a file line |

The N-3 row first ran `member` without `--for-spend`, which reaches
`SeedNotHotParent`, not the lead; corrected before the RED commit.

## Advice followed literally

- **I-1:** "rerun with the right passphrase": the rerun mints, exit 0, with no
  warning and no letter line for seed 1 (row).
- **I-2 (on J8 N3's HOTR_wrong, rebuilt in the row):** `create --hot-record
  A/24/0=<child 24/0's word 1> --hot-key <child 24/1's five records>
  --hot-parent-passphrase no --hot-parent-fp <seed A> --seeds <seed B>`
  mints, exit 0. `member --for-spend` with seed A gives the new tail. The
  row then takes the checklist's printed parentage command from `create`'s
  own output and runs it as printed, filling MR1_CARD (the card),
  SEEDS_YOU_HOLD (seed A) and KEY_1 (seat @1's record, alice's one key;
  KEY_2 dropped). It exits 1 with "hot child 24/0 of seed A does not match
  this card and its record: its master fingerprint differs: … mint again and
  engrave again". That is a determination (the card is wrong, mint again),
  with no loop.
- **M-1, both ways (row):**
  - A mis-copied line: `mr decode` gives `C = @2`, so the copy is wrong, and
    the kit's line passes.
  - A card minted with `--seat-map A,B,D --role bob=heir:D
    --accept-typed-letter @2`: `decode` gives D. Re-minted with seat map
    A,B,C and `--role bob=heir:C`, the new kit's line passes `verify
    --seat-lines`, exit 0.
- **N-1:** "give the whole plate, its groups joined on one line": a file of
  the joined plates reads, exit 0 (row).
- **M-3:** a pointer, no command. There was nothing to run.
- **M-2, M-4, M-5:** no new advice text. M-2 falls back to `RecordNotAKey`,
  whose offer R8-8 already followed.

## Each finding and the change made

- **I-1, R8-15(a):** built.
  - `create/sibling.rs` `hot_parent_lead` holds both hot-child leads in one
    place: the R5-7 no-passphrase text, unchanged, and the new with-passphrase
    warning, which follows FIXLIST R8-15(a)'s Expected. It prints before the
    spec's letter line, the run goes on with exit 0, and the passphrase is
    never echoed.
  - E58's item table now reads "R8-14, R8-15(b): covered, PR 64 (14)" and
    "R8-15(a): built (review r1 fold)". FOLLOWUPS is corrected to match. The
    wording is a spec-thread item in both.
- **I-2:** `error.rs` `hot_parent_way`.
  - The given-parent tail adds the parentage check of the creator's closing
    checklist beside the child's words.
  - It drops "no kit holds an mk1 plate for it" from this branch. That claim
    is false: §5c puts the hot seat's mk1 plate in every kit that does not
    list the parent (HOTR_wrong's kit bob holds one).
  - The pinned no-parent form keeps the claim. It is recorded as a
    spec-thread item in E58 and FOLLOWUPS.
- **M-1:** the text now says "the card, or this copy of its line". It points
  to `mr decode MR1_CARD`, which reads the seat map with no seeds or plates,
  for telling the two apart, and names the `--role` change. The R8-9 row's
  false "advice followed" leg is dropped (it is now in the M-1 row).
- **M-2:** `RecordSeedFills` now applies only to a seat at the record's path
  whose letter is the seed's, or (with fingerprints) whose fingerprint is the
  seed's, searching every seat at that path. Otherwise it is
  `RecordNotAKey`.
- **M-3:** the chunk clause says the strings are taken in any order, and that
  string i is chunk i only when typed in the card's order. This is the choice
  PR 64 (10) made for R8-19.
- **M-4:** the placeholder refusal fires only when no such file exists
  (`keys.rs`, `verify.rs`).
- **M-5:** the parenthesis now comes after "…; drop one or fix it", so the
  pinned text stays whole and R8-20 stays "built" (E58 row annotated).
  Re-pinned: `jf_seat_plate_seat_wrong_seed_refused`,
  `jf_seat_wrong_passphrase_refused`, `jf_seat_record_disagree_names_record`
  and `jf2_7_read_verbs_say_no_passphrase`.
- **N-1:** `plates.rs` gives a `--keys-file` line "its groups joined on one
  line" in place of "in quotes". `keys.rs` `split_plates` cuts a file key
  whose strings all verify and span chunk sets, so a short plate reads as the
  values do.
- **N-2:** the manual's early `--hot-on` sentence now also names a card with
  no child entry, refused without `--hot`.
- **N-3:** the cause list now leads with "another seed of letter A in seed
  1's place".

Other re-pins: the R8-9 and R8-29 rows, for the M-1 and M-3 texts.

## Not done / notes

- No mutation proofs were run. RED at `96d337f1` shows each row fails
  without its fix.
- The new texts are spec-thread items, listed in E58 "Part D: review r1 fold"
  and FOLLOWUPS.
- E58's new subsection uses example values, not bare angle placeholders.
