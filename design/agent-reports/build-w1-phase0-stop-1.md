# STOP 1: C8's texts break tests outside plan section 5

Author: Claude Sonnet 5.5 (claude-sonnet-5-5). Branch `build/w1-phase0`, head at the commit "C8 WIP" (pushed).

## What happened
C0..C7 are done and pushed (C7 RED: 215 run, 24 fail for the stated reason, the REG row passes). C8 (ST-C-05..19 in `chain_text.rs`, `kits/refuges.rs`, `root_procedures.in`, re-wrapped greedily) was applied. The 6 `ms_stop7_*` rows, `fi10_pointer`'s loop and every §5 test now pass, but the full run
(`/scratch/cache/w1p0-c8-full.txt`, `cargo nextest run --locked --workspace --no-fail-fast`) is `4752 tests run: 4741 passed, 11 failed` and 10 of the 11 are tests plan section 5 does not list (the 11th was my own row's bug, fixed: `ms_stop7_refuge_regrow_text` lacked the `warning: ` prefix; 6/6 pass). Plan text: "Unchanged by construction ... a failure there is a STOP". Spec §19's claim "No golden `runs.json` holds ... a procedure line (grep)" is false: the first-card kit notes carry the "Recovery without mr" sheet (K86, ST-C-16) and other procedure text.

## The 10 tests, with the reason each fails (none edited)
1. `fj1_guard::fj1_first_card_outputs_gain_only_j1_lines`: golden `fj1_base/runs.json` `j1/create` stdout holds K86's old line `signer, with no passphrase.` (first diff: base `signer, with no passphrase.`, head ST-C-16's text).
2. `fj2_guard::fj2_root_outputs_gain_only_j2_lines`: same, golden `fj2_base/runs.json`.
3. `fj3_kits::fj3_kit_outputs_gain_only_j3_lines`: SHA-256 golden of run `rn` differs (same K86 line in the kit notes); the file is frozen (`--built` fails if `fj3_kits.rs` is in the diff).
4. `fj3_pages::fj3_proc_rpi_restoring_when`: holds "Restoring from the root plate" text (ST-C-13/14); the plan says `fj3_pages.rs` is unchanged by construction.
5. `fh_items::fh_1_help_prints_the_procedure_word_for_word`: `mr --help` against the spec's text, in `fh_items.rs`.
6. `w14s1_cli::w14s1_proc_rehearsing_root_step_1` (`w14s1_cli.rs` L722): holds K87's old step 1 (ST-C-17); only L1385 and L1407 of `w14s1_cli.rs` are listed.
7. `fi10_pointer::fi_help_prints_the_thirteen_procedures_word_for_word` (L313..): `mr --help` against the spec's block word for word; only the L395 loop is listed.
8. `fi10_pointer::fi_no_mr_sheet_word_for_word_in_the_creator_kit_only` (L1099): the creator kit's "Recovery without mr" sheet against the spec's section 9 (ST-C-16).
9. `fj2_t21::fj2_t21_at28_addendum_runs` and 10. `fj2_t21::fj2_child_at27_addendum`: `k_child_commands` (`w14s1_cli.rs`, a parser of AT28's text) returns `["child"]` for the new AT28: the parser relied on the shipped wording around `typing that plate at its prompt: `. Its fix is a parser change in a helper outside the listed lines (L1385, L1407).

## Undecided point (for the architect)
Which of these tests change, and how (each is an expected-text constant or a golden that holds a changed text, or a parser): in particular whether the goldens `fj1_base`/`fj2_base`/`fj3_kits` (hash) are re-blessed or their line is mapped like `fj1_guard.rs`'s `was()`, and whether `fj3_kits.rs` (frozen) and `fj3_pages.rs` may change. I did not choose.

## State
C8 production edits are committed as "C8 WIP" so they are not lost: ST-C-05, 06, 07 in `chain_text.rs` (3 lines), ST-C-08 in `kits/refuges.rs`, ST-C-09..19 in `root_procedures.in` (12 spans, greedy 76-column re-wrap by script, the gate's wrap check not yet run). Not a GREEN commit: no FOLLOWUPS line closed, no PR opened, C10/final gate not run.
