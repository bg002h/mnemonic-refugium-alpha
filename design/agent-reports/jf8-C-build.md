# JF8 Part C: spec PR 64 build (journeys round 8)

Implementer report. Builds the rest of the Build impact of spec PR 64 (§4
"Journeys round 8: the spec items, the 499' tail, the open scan";
`design/agent-reports/journeys-r8/spec-pr64-build-impact.md`). Committed
locally, not pushed.

## Shas

| Repo / branch | Base | Commits |
|---|---|---|
| mnemonic-refugium `jf8m` | `9b0460ca` | RED `2e702047`, GREEN `0c55ee0c`, docs `3e050823` (TRACE, errata E58 Part C, FOLLOWUPS), test-only fold `8bb3dbff`, this report (next commit) |
| mnemonic-toolkit `claude/project-thread-o0042a` | `6ad8c2b2` | manual `5d06d6cc` |

## Gate and Core

- `mr-gate` once on the final code (head `8bb3dbff`; the report commit
  changes no code): exit 0: fmt 0, nextest **3301 run: 3301 passed, 31 skipped**, doctest 0, clippy 0, rustdoc 0, vendor-freshness 0 (wall 91 s).
- Core rows (`scripts/regtest-spend/run.sh`, bitcoind 31.1): **31 run: 31 passed, 0 skipped** (Summary 50.157 s); the first Core run (at GREEN `0c55ee0c`) was also 31 of 31.
- Earlier gate at GREEN `0c55ee0c`: fmt 0, nextest 3301 run: 3301 passed, 31
  skipped, doctest 0, clippy 0, rustdoc 0, vendor-freshness 0 (a first gate
  run at the GREEN tree failed clippy `format_collect` and rustdoc
  unescaped `<…>`; both fixed before the GREEN commit).
- Toolkit manual `make lint` from `docs/manual` with `MR_BIN` = this
  worktree's `target/debug/mr`: exit 0 (a first run failed markdownlint MD033
  on two bare `<j>`/`<L>`; escaped).
- Tests: 3226 before, 3301 after: 75 new rows (64 CLI in
  `crates/mr-cli/tests/jf8_pr64.rs`, 11 library in
  `crates/mr-codec/tests/jf8_pr64_codec.rs`).

## RED evidence

Run against the base `9b0460ca` in a scratch worktree
(`/scratch/code/shibboleth/scratch-jf8c-red`, its own target dir) with only the
two new files and their `all.rs` lines (the label-signature row,
`jf8_pr64_5_the_labels_value_is_the_seats_seat_check`, does not compile on the
base and was left out; it joins at GREEN): 74 rows run, **61 failed, each for
its own reason; 13 are guard rows that pass on the base by design**. No
mutation proofs beyond this RED run were made (the base run is the proof each
row can fail).

Why the 61 fail on the base, by item (row names under the item's prefix):

- **(2), 10 rows**: the bag label, open note, executor-mode heir's note and
  executor's line print no `THEIR_KIT_SEAT_CHECKS` / `EXECUTOR_KIT_SEAT_CHECKS`
  and no gloss (`bag_label_names_the_sheets_values`,
  `bag_label_passphrase_clause_names_the_value_sources`,
  `open_kit_note_names_its_values`, `executor_lines_name_the_executor_kits_values`,
  `every_recovery_line_carries_a_seat_check_placeholder`, the two
  `..._followed_literally_...` rows at their placeholder assert); the untied
  line has no value clause and no set id (`untied_report_line_names_the_value`,
  `wrong_plate_given_the_sheets_values_is_refused_at_the_key_half`); export's
  nothing-found list has no foreign-plate cause (`nothing_found_names_a_foreign_plate`).
- **(3), 5 rows**: the key half has no "(or this card's on another network)";
  no "is seat @j's seat check, not seat @i's: give it as `@j=`"; the wallet
  half has no "or it was copied wrong" and no bracket.
- **(4), 8 rows**: a matching value confirms no seed (exit 1 where 0 is
  wanted: `values_confirm_the_seed_and_hand_out`,
  `a_value_confirms_every_seed_seat_it_covers`, `a_value_confirms_a_hot_child_filler_too`);
  `SeatsUnconfirmed` and `verify`'s remedies name no value
  (`no_value_still_refused`, `verify_names_the_values_in_its_remedies`); the
  untied refusal is replaced by the seeds' (`a_plate_seat_still_needs_its_own_value`);
  the two wallet-half/key-half rows lack the new texts.
- **(5), 5 rows**: the label carries no `sc:`, the placement line no ending
  (CLI and library), the refusals no "(for an extra plate, the value on its
  label)".
- **(6), 2 rows**: forged plates pass "by fingerprint only" (exit 0 where 1);
  the no-fingerprints card's own keys are refused "cannot be compared" (exit 1
  where 0).
- **(8), 3 rows**: a partial command is printed beside a seed-filled seat, a
  command with `--from-mk1` on a keyed card, and no plain command on a fully
  keyed one.
- **(10), 3 rows**: the beyond-correction refusal has no length.
- **(11), 9 rows**: the checklist, executor, passphrase-holder, "seat map
  unverified" and move step (2) lines have no `THEIR_KIT_SEAT_CHECKS`, and the
  co-signer line always prints the record.
- **(12), 7 rows**: the kit note says "has no heir path" beside a hot heir;
  `confirm` returns Unconfirmed for a cold seat of the parent's letter (library),
  and `--hot-on` asks the own-card question (exit 1, no answer on stdin).
- **(13), 4 rows**: the untied lines are not printed beside the unconfirmed
  seeds' refusal; the re-mint note names no `--accept-typed-letter` for the
  seats a seed checked; `address` with values is refused.
- **(14), 5 rows**: the pass line reads "with its passphrase" and "add this
  line"; the refusal has no lead; a record at the other coin type's path is
  not named so (CLI and the two library rows).

Guard rows that pass at the base by design: `jf8_pr64_2_new_placeholders_are_named_when_pasted`,
`jf8_pr64_5_placement_has_no_ending_where_the_place_misses_a_seat`,
`jf8_pr64_5_no_ending_where_a_place_misses_a_seat`, `jf8_pr64_5_no_ending_on_a_one_seed_card`,
`jf8_pr64_6_a_seat_the_run_holds_no_key_for_is_still_by_fingerprint_only`,
`jf8_pr64_8_plates_for_every_seat_print_the_from_mk1_command_and_md_runs_it`,
`jf8_pr64_10_a_correctable_string_keeps_its_text_with_no_count`,
`jf8_pr64_12_a_role_that_lists_no_hot_keeps_the_no_heir_path_text`,
`jf8_pr64_12_hot_on_still_asks_where_nothing_confirms_the_parent`,
`jf8_pr64_13_a_card_with_fingerprints_names_no_such_consent`,
`jf8_pr64_13_an_unconfirmed_seed_alone_keeps_the_library_refusal`,
`jf8_pr64_14_a_parent_given_with_a_passphrase_keeps_its_line`,
`jf8_pr64_14_a_path_no_network_uses_keeps_the_plain_text`.

## PR 64 Build impact item → built where

| Item | Where |
|---|---|
| (1) R8-1, the plate lead | already built in Part A (`jf8_items.rs`: `jf8_r8_1_*`, `jf8_a_r1_*`, `jf8_a_r2_*`, `jf8_a_r3_*`); not rebuilt |
| (2) recovery lines carry the values | `kits.rs` `bag_label`, `passphrase_clause`, `kit_notes`, `EXECUTOR_KIT_SEAT_CHECKS`; `seating.rs` `confirmation_report`; `export.rs` `nothing_found_lines`; `jf8_pr64_2_*` |
| (3) `--seat-check` texts | `seating.rs` `value_check`, `filler_what`; `jf8_pr64_3_*` |
| (4) a value confirms the seeds | `seating.rs` `Confirmation::SeatCheck`, `ValueCheck::matched`, `apply_seat_checks`, `confirm_by_values`, `SeatingInputs::seat_checks`; `error.rs` `SeatsUnconfirmed`; `verify.rs` remedies; `jf8_pr64_4_*` |
| (5) the extra plate's label and placement | `kits.rs` `ExtraPlate::label`, `placement`, `stored_with_covers_every_seat`; `seat.rs`, `verify.rs`; `jf8_pr64_5_*` |
| (6) `verify --against` by xpub | `verify.rs` `check_against`, `against_mixed`, `seated_keys`; `jf8_pr64_6_*` |
| (7) R8-11, slot 0 past E_0 | already built in Part A (`jf8_r8_11_*`, `jf8_a_r2_open_refusal_past_slot_0_prints_no_migrating_lines`, `jf8_a_r2_current_open_row_past_slot_0_moves_to_a_new_set`); not rebuilt |
| (8) `member --as md1` | `member.rs` `md_lines` (replaces `partial_md_note`), `md_command`; `jf8_pr64_8_*` |
| (9) the bag step's command | already built (Part B advice fold, `jf8_b_advice.rs`, `jf8_pr64_9_*`); not rebuilt |
| (10) the mk1 length | `common.rs` `plate_length_tail`, `keys.rs`; `jf8_pr64_10_*` |
| (11) checklist, "seat map unverified", move step (2) | `guard.rs` `Unengraved::device_record`; `kits.rs` `closing_record_needed`, `kit_gives_values`, `role_letter_sets`; `seating.rs` `LetterInputs::role_letters`; `create/sibling.rs`; `jf8_pr64_11_*` |
| (12) hot heirs, parent confirmation | `kits.rs` `cannot_restore`; `history.rs` `confirm`, `parent_seat_confirms`, the `--hot-on` branch; `jf8_pr64_12_*` (CLI and library) |
| (13) one refusal, the re-mint note | `seating.rs` `deferred_unconfirmed`, `CreateLetters::checked`; `seat.rs` `untied_refusal`; `create.rs`, `kits.rs` `remint_note`; `jf8_pr64_13_*` |
| (14) the parentage texts | `verify/parentage.rs`, `hotrecord.rs` `check_paths`; `jf8_pr64_14_*` |
| (15) the 499' tail | none, as built (`b3n_nits.rs` rows pass in the gate); B3N review r1 N-1 stays not done |
| (16) the open scan | none, as built; FOLLOWUPS `mr-guard-sweep-speed` Status carries the ruling verbatim |

Gaps found re-checking the built items (1), (7), (9) against the spec: none (their
printed texts and the tests the Build impact names for them were compared; the
rows exist).

## Advice texts followed literally

Each was run as printed, with its placeholders filled, and gave the correct
result (the rows are the proof):

- the open heir's note, `mr verify … --digest D` then `mr export … --keys
  PLATES THEIR_KIT_SEAT_CHECKS`: `verify` passes, `export` ties both plates
  (`jf8_pr64_2_an_open_heirs_note_followed_literally_…`);
- the executor-mode heir's `export` with the executor's plates and values
  (`…_an_executor_heirs_recovery_followed_literally_…`);
- the bag label's values against a wrong plate: refused at the key half
  (`jf8_pr64_2_wrong_plate_given_the_sheets_values_…`);
- the co-signer checklist line on a `--no-fingerprints` card with the record
  left out: "verify: passed" (`jf8_pr64_11_a_cosigners_checklist_line_followed_literally_…`);
- `member --as md1`'s two `md descriptor` commands, run under md-cli 0.20.3
  (exit 0; the plain one renders the descriptor);
- the re-mint note's `--accept-typed-letter @j` flags: a re-mint without seeds
  gives the recorded digest, and without the flags is refused;
- "give it as `@0=`": the same value rerun under `@0=` ties the seat;
- the `--seat-check` values named by the remedies (verify and the member and
  address refusals): given, the runs pass or hand out;
- "type it again" (the parentage lead): the right passphrase passes.

## Spec-thread items (errata E58 "Part C: spec PR 64 build — spec-thread items"; FOLLOWUPS `mr-jf8-c-spec-pr64-thread-items`)

ST-C1 the new placeholders are printed where the kit gives no value (a fully
keyed card); ST-C2 whether the wrong-seat text takes "or leave the value out"
in the recovery verbs (built: yes); ST-C3 the merged refusal's order beyond
untied-lines-first (built: seeds' seat checks and the keep-apart note last);
ST-C4 a seating refusal now comes before an `--against` mismatch; ST-C5 the
`--hot-on` sharing form's print for a card a cold seat confirms (invented), and
confirm-only versus disprove; ST-C6 the plural forms of the hot heirs' note
and the `md descriptor` note; ST-C7 the Build impact's "bob2 … wallet half"
against §5c's key-half-first rule.

## Vectors and snapshots

- `mr vectors --out DIR` + `diff -r` against `crates/mr-codec/tests/vectors`:
  five files differ and were re-pinned; the regenerated corpus is then
  identical: `m10a_c1_vec_same_seed_multi2_not_survivable`,
  `m10a_hot_vec_no_cold_owner_key`, `m10a_kit_vec_heir_older2400_passes` (each
  extra plate's placement line gains the ending where the place holds every
  seat), `m10a_kit_vec_card_length` (the executor lines gain
  `EXECUTOR_KIT_SEAT_CHECKS` and its gloss), `m10a_refuse_seat_unconfirmed`
  ("or your kit notes' `--seat-check` values").
- Snapshots moved: `m12_golden` ×4 (`export_oh_history`, `export_oh_plates`:
  the untied lines name the value and set id, and the nothing-found list gains
  the foreign-plate cause; `export_r21_seeds`, `export_try_seatings`: the cause
  only), `m13a_fold_r5__*` ×10 (`3of5_create`, `block_table_seeds`,
  `decaying_create`, `nums_create`, `oh_create`, `oh_tr_create`,
  `older12_create`, `role_vault`, `stress_create`, `word1_abandon`),
  `gs__create_height31_out`, `pe__create_height8_out`. The moved lines are only:
  (a) the co-signer and open-heir checklist line (its `"THEIR_DEVICE_RECORD"`
  gone on these cards with fingerprints, `THEIR_KIT_SEAT_CHECKS` and its gloss
  added), (b) each "seat map unverified" line (`THEIR_KIT_SEAT_CHECKS` added),
  (c) each extra plate's label (the seat's `sc:` value) and placement line (the
  ending); checked by script, every changed line pair equal after those three
  edits are undone. The snapshots were regenerated from this build's `mr`
  (`MR_R5_BASELINE_BIN`, `MR_GS_BASELINE_BIN`, `MR_PE_BASELINE_BIN`), **not**
  from a baseline built at `85dcdf8b`: that commit predates rounds 6 to 8, so
  its binary would move every earlier round's lines too and revert the text
  those rounds pinned; the GS and PE guarantee (no change of output from the
  sweeps' code) rests on the earlier baselines, and this fold moves only the
  three classes above.

## Docs

TRACE "JF8 Part C" (75 rows, quotes located by script in the spec lines
cited), phase row JF8 76 → 151 (P 151), Total 2,548 → 2,623 (P 944 → 1,019),
re-summed by script (each row's columns sum to its Rows, the columns to the
Total), every `jf8_` test fn a TRACE row (script); the Q31 row marked
superseded by R8-5. Errata E58 "Part C: spec PR 64 build", "— readings"
(13), "— spec-thread items" (7). FOLLOWUPS: `mr-guard-sweep-speed` Status
gains the ruling's sentence verbatim; `mr-r7-spec-thread-items` Progress;
`mr-journeys-rerun-fixlist-r8` Part C bullet; new
`mr-jf8-c-spec-pr64-thread-items`. m13a bans: none of the banned tokens in
the added non-test lines (grep). No new `Error` variant (m9_guard
`every_error` untouched).

## Not done

- No mutation proofs beyond the RED run.
- J2's `repro8.sh` and J8's `repro_new.py` live outside the repository and were
  not available; their cases are covered by the rows above and, for items (1)
  and (7), by Part A's rows.
- R8-27's placeholder test is JF8-D's: only the two new placeholders are pinned
  here (named when pasted into `--keys`); a pasted `--seat-check` placeholder
  value is not.
- Item (15) / B3N review r1 N-1 stays not done, as the Build impact says.

The scratch worktree used for the RED run is left at `/scratch/code/shibboleth/scratch-jf8c-red` (detached at the base, two new test files and two `all.rs` lines uncommitted).
