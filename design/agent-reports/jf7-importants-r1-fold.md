# JF7 Importants, review r1 fold: implementer report

Review: `design/agent-reports/whole-diff-mr-JF7-importants-r1.md` (C=0 I=0 M=3 N=5), all folded. Branch `jf7-importants`.

## Commits

Refugium (`mnemonic-refugium-jf7i`):
- RED `a21ec646`: 7 `jf7_i_r1_` rows and the test hardening (M3, N3, N4).
- GREEN `a763f8da`: code, two text pins.
- Docs `f6e48e46`: TRACE rows and counts, errata E57 "Review r1 fold".
- This report: the commit that adds this file (see `git log -1 -- design/agent-reports/jf7-importants-r1-fold.md`).

Toolkit (`tk-worktrees/jf7i`): manual `5035ee76` (`docs/manual/src/40-cli-reference/45-mr.md`).

## Gate (GREEN, `mr-gate`, worktree root)

- fmt exit 0
- nextest exit 0: 3043 run, 3043 passed, 31 skipped
- doctest exit 0
- clippy -D warnings exit 0
- rustdoc exit 0
- vendor exit 0

First gate run had 4 failures: text pins of the old M2 wording (`jf3_mf_wrong_fingerprint_plate_names_both`, three `jf6_s50_1_*` rows through the `untied_refusal` helper). Re-pinned, second run green.

- Vectors: `mr vectors --out` vs `crates/mr-codec/tests/vectors`, `diff -r` empty, 437 files. No re-pin.
- Snapshots: none moved, none re-pinned.
- No new `Error` variant (`m9_guard every_error` untouched).
- Code-ban grep over the added `src` lines: clean.
- TRACE counts by script: every row's columns sum to its Rows; rows sum to 2367 = Total; columns 99, 768, 125, 521, 226, 213, 415 = Total.
- Each of the 7 names exists once as a `fn` and once as a TRACE row.

## RED evidence (a21ec646; 7 rows: 4 fail, 3 guards)

- `jf7_i_r1_m1_keyed_shared_path_foreign_record_named_in_member_and_address`: FAIL, `member` exit 0 without "record at m/48'/1'/0'/2': no seat of this card" (the `verify` call before it passes).
- `jf7_i_r1_m2_untied_refusal_names_device_record_route`: FAIL, route text missing from the refusal.
- `jf7_i_r1_m2_fingerprint_remedies_name_device_record_route`: FAIL, route text missing from the remedy.
- `jf7_i_r1_n5_record_conflicting_fingerprint_refusal_has_no_try_seatings`: FAIL, "--try-seatings" present.
- Guards, pass at RED: `jf7_i_r1_m1_keyed_shared_path_right_record_has_no_warning`, `jf7_i_r1_m1_partly_keyed_shared_path_record_confirming_a_seed_has_no_warning`, `jf7_i_r1_m2_device_record_line_is_what_verify_prints_for_a_passphrase_seat`.
- M3, N3, N4 are test hardening, not rows, and pass at RED by nature (behaviour unchanged).

## Finding to change

- **M1**: `seating.rs` step (a0) records the records it leaves alone at a keyed seat's shared path (`skipped_records`) and those it took up (`met_records`). `finish` gives the ones no keyed seat took up and no seed confirms `verify`'s line "record at PATH: no seat of this card". A warning, not a refusal. The guard row on a partly keyed card shows a record that confirms a seed's seat is not named. Manual L65 narrowed to what the binary does.
- **M2**: `plates::compare_text` and `seat::untied_refusal` name "the seat check `mr verify --keys` prints for the holder's device record". Checked in the binary: `verify.rs` prints "record K → seat @I, sc:…" for any key incl. a record (guard row). E57 line on existing kits is spec-thread item 6. The passphrase-card row is the untied refusal row (`pp_card`).
- **M3**: both swapped-binding halves now carry the seat-check values, assert "`@0=`: plate 1 is at" and "`@1=`: plate 2 is at", "not at seat @0's path", and lack "nothing on this card ties".
- **N1**: `guard.rs` doc: "some seat the card does not key".
- **N2**: spec-thread item 2 cites §4 L8343-8356 and §7 `create` L16247-16248, L16660-16662 (the minting check), checked against `SPEC_refugium_mr1.md` at `0dd86e2e`.
- **N3**: `jf7_i_1_create_fingerprinted_kit_notes_give_seat_check_values` scopes with a `kit_block` copy: alice's block has @1 and @2 values and lacks @0's.
- **N4**: `pr34_j7_md1_declared_zero_plate_as_printed` computes `sc1` from `up.xpub(1)`.
- **N5**: `Seating::fingerprint_differs` returns `SeatingRulePlate` (no suffix) for a record, `SeatingRule` for a plate. This also drops the suffix from `verify`'s record text. `SeatingRulePlate`'s doc updated.

## Not done, and why

- `make lint` in the toolkit manual exits 2: 226 FAILs from absent pinned md/mk/ms binaries (ms derive flags, mk markers). None names `45-mr.md` or an mr flag; same with `MR_BIN` set. markdownlint-cli2 (0 errors) and cspell (0 issues) pass on the changed file.
- No decision taken on re-minting old kits (spec-thread item 6): the build ships the comparison only.
