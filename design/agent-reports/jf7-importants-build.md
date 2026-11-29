# JF7 Importants build report (R7-1, R7-3, R7-4, R7-5)

Implementer's report for the journeys round 7 Importants, built on
`jf7-importants` (base `dfd61e7a`) and the toolkit's `jf7-importants`
(base `ab6dcbe4`). Nothing pushed. R7-2 not in scope.

## Commits

Refugium (`/scratch/code/shibboleth/mnemonic-refugium-jf7i`):

| sha | subject |
|---|---|
| `b2947878` | jf7 importants: RED rows for R7-1, R7-3, R7-4, R7-5 (journeys round 7) |
| `d9b5a01f` | jf7 importants: GREEN for R7-1, R7-3, R7-4, R7-5 (errata E57) |
| `41b1b9fa` | jf7 importants: TRACE JF7 section and counts, errata E57 (Importants) |
| (this report) | jf7 importants: build report |

Toolkit (`/scratch/code/shibboleth/tk-worktrees/jf7i`):

| sha | subject |
|---|---|
| `b37ff952` | manual(mr): journeys round 7 Importants (mr errata E57) |

## Items

All four are DONE.

- **R7-1 (a)**, a declared fingerprint confirms a seed, never a plate's or record's xpub:
  - `crates/mr-codec/src/seating.rs:1400` `Seating::retie` no longer skips fingerprinted seats.
  - `seating.rs:709` `untied_possible_seats` keeps every unkeyed seat.
  - What follows: `verify` ends "passed, but … only filled", and `member`/`address`/`--as policy`/`--as md1` refuse without `--seat-check`. These go through the existing PR 50 paths (`crates/mr-cli/src/seat.rs` `untied_refusal`, `verify.rs` `closing_line`).
- **R7-1 (b)**, seat checks for all: no new code.
  - `create` and `upgrade` take the seats from `untied_possible_seats`.
  - So the kit notes, the sealed bag sheet, the checklist step and heir line, and `upgrade`'s sweep `--seat-check` flags now cover every unkeyed seat.
- **R7-1 (c)**, the remedies:
  - `crates/mr-codec/src/plates.rs:1272`: fingerprint mismatch.
  - `plates.rs:1321`: plate without a fingerprint.
  - `plates.rs:1983`: the new helper `compare_text`.
  - `crates/mr-cli/src/seat.rs:451`: `verify`'s plate without a fingerprint.
  - Each names the causes first, then "compare its seat check, sc:…, with the seat holder's (…)", then the re-mint only "if they match".
  - The recovery verbs print "filled by", never "confirmed" (through `retie`).
- **R7-3**:
  - `seating.rs:1363`: the "(fingerprint-disputed: compare this seat check with the seat holder's)" arm of `confirmation_report`.
  - `seating.rs:690`: the new field `Seating::fingerprint_unmatched`.
  - It is set at `seating.rs:2733` (step a) and in `apply_bindings`.
- **R7-4**: `seating.rs:2349`. In step (a0), each confirming record at a keyed seat's path is checked like a plate:
  - another key gives `KeyedSeatMismatch` or `KeyedSeatOtherSeat`;
  - the same key with another fingerprint gives "conflicting fingerprint" (checked by a probe, not by a row).
- **R7-5**:
  - `crates/mr-cli/src/verify.rs:213`: `against_mixed` returns the count of identifying seats.
  - `verify.rs:375`: the qualified line.
  - `verify.rs:687`: where the qualified line is printed.

## Rows and RED evidence

There are 19 CLI rows in `crates/mr-cli/tests/jf7_importants.rs`, prefix `jf7_i_`. No library rows.

At RED (`b2947878`), 15 rows failed, each for its own reason:

| Row | Reason at RED |
|---|---|
| `laundered_plate_is_filled_not_confirmed_by_verify` | "seat @1: confirmed by" |
| `laundered_plate_refused_by_member_address_policy_md1` | exit 0 (want 1) |
| `other_family_plate_with_card_fingerprint_is_untied` | missing the "filled by plate 2, sc:…" line |
| `record_with_card_fingerprint_wrong_xpub_is_untied_in_verify` | "seat @1: confirmed by" |
| `right_plates_with_kit_values_are_tied` | missing "tied by `--seat-check`" |
| `create_fingerprinted_kit_notes_give_seat_check_values` | missing the kit value line |
| `upgrade_fingerprinted_keyless_prints_seat_check_values` | missing the kit value line |
| `create_forged_heir_record_caught_by_checklist` | missing @3's kit value |
| `fingerprint_mismatch_remedy_names_causes_and_comparison` | missing the causes |
| `fingerprintless_plate_remedy_compares_first` | missing the comparison |
| `recovery_verbs_never_say_confirmed_for_a_fingerprint_tie` | missing the "filled by" line in `export` |
| `jf7_i_3_*` (both) | missing the disputed line |
| `jf7_i_4_keyed_card_unbound_wrong_record_refused_in_member_and_address` | exit 0 |
| `jf7_i_5_against_nothing_identifying_compared_qualifies_the_pass` | bare "verify: passed" |

Four guards passed at RED by design:
- `holder_seat_check_refuses_laundered_plate`
- `fingerprinted_seeds_agreeing_with_plates_stay_confirmed`
- `keyed_card_unbound_right_record_still_passes`
- `against_with_fingerprints_on_both_sides_keeps_the_bare_pass`

The required fixtures:
- the remedy-laundered plate (`PP.B3`);
- another family's plate stamped with the card's fingerprint (`W6`);
- the `W10` record;
- the create forged-record chain for an open heir (J8 repro 2), in `jf7_i_1_create_forged_heir_record_caught_by_checklist`.

Fixture or assertion changes after RED:
- `fingerprint_mismatch_remedy_names_causes_and_comparison`: `lacks("--origin-fingerprint")` was narrowed to the bare form when owner choice 2 kept the conditional re-mint. Its RED reason (no causes) stands.
- A `format!` the linter flagged was removed (clippy `useless_format`). No change in meaning.

TRACE: the section "Journeys round 7 fix log (phase JF7, errata E57)", subsection "Importants".
- Counts: a JF7 row (19, P 19), and the Total goes from 2,341 to 2,360 (P 742 to 761).
- A script checked that each row's columns sum to its Rows and that the columns sum to the Total: ok.
- By exact name (`-E 'test(=…)|…'`), 19 of the 19 TRACE rows were run and passed.

## Re-pins and vectors

- **Inputs, 36 rows.** These rows gained the kit notes' `--seat-check` values; the list is in E57 "Re-pins". A helper `Fx::seat_check` was added in `m11_common`, and the `Card` of `m15_offline` gives its own values.
- **Texts, 12 rows:**
  - `jf9_printed_commands_capital_placeholders`
  - the 3 `upgrade` sweep rows
  - `jf3_mf_wrong_fingerprint_plate_names_both`
  - `jf4_10_fingerprintless_plates_agree_across_verbs`
  - `jf6_r1_m1_zero_fingerprint_seat_is_not_confirmed`
  - `jf6_s50_1_zero_fingerprint_seat_is_filled`
  - `jf6_s50_1_kit_notes_value_at_zero_fingerprint_seat`
  - `pr31_create_default_heir_kit_sealed`
  - `jf6_s50r2_m1_undecided_seat_check_has_no_compare_tail_without_plate_lines`
  - `jf6_s50_1_fingerprinted_card_has_no_seat_check_step`, renamed `…_has_the_seat_check_step` (its JF6 TRACE row is amended).
- **Snapshots, 13 files.** Re-pinned with `MR_R5_BASELINE_BIN`, `MR_PE_BASELINE_BIN` or `INSTA_UPDATE=always` set to the new `mr`. Each diff was reviewed:
  - `m13a_fold_r5__{3of5_create, block_table_seeds, decaying_create, nums_create, oh_create, oh_tr_create, older12_create, role_vault, stress_create, word1_abandon}` and `pe__create_height8_out`: +1 line each, the checklist's seat-check step.
  - `m12_golden__export_oh_{plates,history}.snap`: "confirmed by plate k" became "filled by plate k, sc:… (…)".
- **Vectors.** `mr vectors --out` followed by `diff -r` against `crates/mr-codec/tests/vectors` is empty (437 files). Nothing was copied in.
- **Error variants.** No new `Error` variant, so `every_error` is unchanged.

## Gate

- **Final `mr-gate`** (after the docs commit, exit 0):

  | Step | Exit | Time |
  |---|---|---|
  | fmt | 0 | |
  | nextest | 0 | 136 s |
  | doctest | 0 | |
  | clippy | 0 | |
  | rustdoc | 0 | |
  | vendor | 0 | |

  Nextest: 3036 tests run, 3036 passed, 31 skipped.
- **Earlier run.** The first `mr-gate` exited 1 on clippy (`format_collect` and `useless_format` in test helpers). Both were fixed before the GREEN commit.
- **Baseline before the work:** 3017 passed, 31 skipped.
- **Core rows.** `bash scripts/regtest-spend/run.sh /nix/store/h014588m81wq2q1pw5s81b8hv610ziy3-bitcoind-31.1/bin` ran on Core v31.1.0: 31 tests run, 31 passed, exit 0.
- **Manual.** For the toolkit's `45-mr.md`, `markdownlint-cli2` reports 0 errors and `cspell` reports 0 issues. One pre-existing `seed <n>` was escaped, because a corrected code span had exposed it.

## Owner choices (errata E57, Importants)

1. **A kit never holds its own seat's value.** It gets values only for the seats it holds no seed for, as before. The forged-record chain is caught by the checklist comparison, and by the heir's runs once they are given the other kits' value. An open heir's kit alone holds nothing that disagrees with a forged key at their own seat (spec-thread item 4).
2. **The re-mint comes after a matching comparison** ("only if they match, re-mint it with the card's fingerprint for this seat (`mk encode --origin-fingerprint F`)"), never bare. The FIXLIST allows this form.
3. **The R7-3 line appears only on an untied seat.** A disputed seat that a seed agrees with keeps "confirmed by".
4. **An agreeing unbound record adds nothing** to the report at a keyed seat. A record with the same key but another fingerprint is refused as "conflicting fingerprint", which no row pins.
5. **The untied closing line wins** over R7-5's line. The parentage form is unchanged.
6. **The undecided warning's arm without plate lines is kept.** No input reaches it now.

## Spec-thread items (E57)

1. The untied-seat definition, spec §5c L11321-11340 and PR 50 L4966, should read "any unkeyed seat". With that, L11387-11391 and §7 `create` L16442 hold for every card.
2. The remedy texts, §4 L8251 and `verify`'s minting check.
3. R7-4 at §7 L14500, and R7-5's line at §7 `verify` L17157.
4. Should an open heir's kit carry its own seat's value?
5. R7-2 stands as listed.

## Not done

- **R7-2:** out of scope.
- **No row for R7-4's same-key, other-fingerprint arm.** It was checked by an ad hoc probe only (owner choice 4).
- **Not checked against the parentage form:** `--against` with `--hot-record` was left unchanged.
- **No whole-diff review.** None was dispatched; that is the controller's call.
