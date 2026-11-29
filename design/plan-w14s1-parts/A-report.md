# Section A report: walk 2b and the horizon's high bit

Branch `sec/w14s1-a` on `af5fc21b`. Commits: `bb193118` (tests), `4786205e`
(TRACE and lint lists), this report. Section author A, 2026-10-28.

## (a) Rows

Mutations were each applied alone, the named rows run, every one seen FAIL,
then reverted (`git checkout -- <file>`). Script:
`scratchpad/mut.py`; outputs `/scratch/cache/w14s1-sec-a-gate/mut_*.txt`.
Mutation ids:

- M1 `crates/mr-codec/src/bip85.rs:209: for i in [BIP85_PURPOSE, APP_BIP39, LANGUAGE_ENGLISH, 24] { -> ..., 12] {` (26/26 rows killed)
- M2 `crates/mr-codec/src/bip85.rs:218: for index in base..=last { -> for index in base + 1..=last {`
- M3 `crates/mr-codec/src/bip85.rs:221: if injected == Some(GrownMiss::KeyInvalid) { -> if false {`
- M4 `crates/mr-codec/src/bip85.rs:202: .checked_add(window - 1) -> .checked_add(window)`
- M5 `crates/mr-codec/src/bip85.rs:192: if coin > 1 { -> if coin > 2 {`
- M6 `crates/mr-codec/src/header.rs:757: w.write_bits(u64::from(y >> 5), 1); -> w.write_bits(0, 1);`
- M7 `crates/mr-codec/src/header.rs:1266: let y = low + if high { 32 } else { 0 }; -> let y = low;`
- M8 `crates/mr-codec/src/header.rs:1265: let high = read_bit(r, "horizon")?; -> let high = read_bit(r, "horizon")?; if high { return Err(Error::ReservedFlag("floor")); }`
- M9 `crates/mr-codec/src/app/create.rs:2268: Some(y) if y > 63 => { -> Some(y) if y > 64 => {`
- M10 `crates/mr-cli/src/create.rs:242: (11 … 63; 10 is the default, -> (11 … 64; 10 is the default,`
- M11 `crates/mr-cli/src/child.rs:155: .map(|l| grown(&master, c, l)) -> .map(|l| grown(&master, 1 - c, l))`

| row | file | new/rewritten/deleted | mutation killed | runs lint |
|---|---|---|---|---|
| w14s1_grown_bip85_test_xprv_every_letter | mr-codec/tests/w14s1_codec.rs | new | M1, M2 | not listed |
| w14s1_grown_abandon_art_every_letter | w14s1_codec.rs | new | M1, M2 | not listed |
| w14s1_grown_every_letter_starts_at_base | w14s1_codec.rs | new | M2 | not listed |
| w14s1_grown_misses_spend_index | w14s1_codec.rs | new | M3 | not listed |
| w14s1_grown_t3g_window_exhausted | w14s1_codec.rs | new | M4 | not listed |
| w14s1_grown_g18_coin_refused | w14s1_codec.rs | new | M5 | not listed |
| w14s1_mask_reading_bd_walk2b | w14s1_codec.rs | new | M1 | not listed |
| w14s1_mask_reading_b_to_h_walk2b | w14s1_codec.rs | new | M1 | not listed |
| w14s1_mask_reading_b_to_p_walk2b | w14s1_codec.rs | new | M1 | not listed |
| w14s1_root_source_coins_walk2b | w14s1_codec.rs | new | M1 | not listed |
| w14s1_root_source_dice_walk2b | w14s1_codec.rs | new | M1 | not listed |
| w14s1_root_source_pills_walk2b | w14s1_codec.rs | new | M1 | not listed |
| w14s1_root_passphrase_trezor_walk2b | w14s1_codec.rs | new | M1 | not listed |
| w14s1_hdr_horizon_six_bits | w14s1_codec.rs | new | M6 | not listed |
| w14s1_hdr_horizon_too_small_after_high_bit | w14s1_codec.rs | new | M7 | not listed |
| w14s1_hdr_no_floor_refusal | w14s1_codec.rs | new | M7, M8 | not listed |
| w14s1_hdr_horizon_vectors | w14s1_codec.rs | new | M7 | not listed |
| w14s1_hdr_cards_unchanged_at_31_or_less | w14s1_codec.rs | new | no src mutation (it reads committed files; see below) | not listed |
| w14s1_child_walk2b_indexes | mr-cli/tests/w14s1_cli.rs | new | M1, M11 | "not printed" |
| w14s1_child_letters_d_alone_same_d | w14s1_cli.rs | new | M1, M11 | not listed |
| w14s1_create_horizon_range | w14s1_cli.rs | new | M9 | "not printed" |
| w14s1_flag_horizon_help | w14s1_cli.rs | new | M10 | not listed |
| fi_chain_bip85_test_xprv_full_mask_mainnet_signet | mr-codec/tests/fi2_root.rs | rewritten | M1 | not listed |
| fi_chain_abandon_art_full_mask_base_inclusive | fi2_root.rs | rewritten | M1, M2 | not listed |
| fi_chain_two_miss_rules_count_toward_window | fi2_root.rs | rewritten | M3 | not listed |
| fi_chain_t3_window_exhausted | fi2_root.rs | rewritten | M4 | not listed |
| fi_mask_reading_bd_vector | fi2_root.rs | rewritten | M1 | not listed |
| fi_mask_reading_b_to_h_vector | fi2_root.rs | rewritten | M1 | not listed |
| fi_mask_reading_b_to_p_vector | fi2_root.rs | rewritten | M1 | not listed |
| fi_root_source_coins_vector | fi2_root.rs | rewritten | M1 | not listed |
| fi_root_source_dice_vector | fi2_root.rs | rewritten (API only; values unchanged) | M1 | not listed |
| fi_root_source_pills_vector_and_letters_b_to_h | fi2_root.rs | rewritten | M1 | not listed |
| fi_root_passphrase_trezor_vector | fi2_root.rs | rewritten | M1 | not listed |
| fi_chain_letters_filter_d_at_b_successor_index | fi2_root.rs | deleted (RETIRED) | n/a | n/a |
| fi_mr_child_letters_filter_d_at_b_successor_index | mr-cli/tests/fi3_root_child.rs | deleted (RETIRED) | n/a | n/a |
| fi_verify_one_shape_card_output_byte_unchanged | mr-cli/tests/fi4_shapes.rs | rewritten | M1 | not listed |
| fx_export_history_advice_names_a_shape_without_axis | mr-cli/tests/fx_export_epoch_axis.rs | rewritten | M1 | not listed |
| fx_export_later_shape_past_shape_0_last_epoch | fx_export_epoch_axis.rs | rewritten | M1 | not listed |
| fx_export_mixed_card_default_scan_reaches_later_shape_epochs | fx_export_epoch_axis.rs | rewritten | M1 | not listed |
| fx_export_mixed_card_epochs_and_exhaustive_per_shape | fx_export_epoch_axis.rs | rewritten | M1 | not listed |
| fx_export_shape_capped_at_own_last_epoch | fx_export_epoch_axis.rs | rewritten | M1 | not listed |
| m4_hdr_horizon_field | mr-codec/tests/m4_header.rs | rewritten (11 … 63) | M6 | not listed |
| m4_hdr_reserved_floor_flag | m4_header.rs | rewritten (decodes 52) | M7 | not listed |
| m4_hdr_corpus_family (corpus test) | m4_header.rs | rewritten | M7 | not listed |
| m4_hdr_corpus_refusal_kinds (corpus test) | m4_header.rs | rewritten | M8 | not listed |
| fi_card_canon_1_successor_addendum_floor_refused | mr-codec/tests/fi1_layout.rs | rewritten (link-flag cases kept) | M8 | not listed |
| fj1_hdr_floor_flag_still_refused | mr-codec/tests/fj1_wire.rs | rewritten | M7, M8 | not listed |
| m13a_create_horizon_lt11_refused | mr-cli/tests/m13a_create_core.rs | rewritten (32 taken, 64 refused) | M9 | not listed |

`w14s1_hdr_cards_unchanged_at_31_or_less`: no `crates/*/src` mutation can
fail it, by design, because it hashes the committed vector files and does
not regenerate them. It is live against a file edit (F1: an added space in
`m9_ehi_vec_horizon_blocks.json` FAILs it). Measured hash at `96fcc847`, at
`af5fc21b` and at `0e99b034` over the same 435 files:
`1cf99298a4d45e3d769c4802db383509488255c52ac04f18676ebfb04d23aadb`.

Values the spec does not print, each measured on the stage 1 code and
commented as such in the test: the fx_export shape ids (`9691750c`→`4106fefc`,
`7f0a0b98`→`543232c7`, `3b0fe7d7`→`118cb4b1`) and card ids
(`384934d3`→`da91efef`, `19236d1b`→`7f7b2c28`); fi4's policy id
`cdffad4f9361bc75c24d33a1bf7a1b22` and seat checks `ae90-…-8a29`,
`9714-…-edfc`.

`m1_cli::corpus_drift_gate` already passed on `af5fc21b` (step H's corpus),
so it is unchanged here and no section's brief names it.

## (b) STOPs

None. Every spec text and §5c vector value the rows pin matches the program.

## (c) TRACE row-text changes (commit `4786205e`)

- Retired: `fi_chain_letters_filter_d_at_b_successor_index` and
  `fi_mr_child_letters_filter_d_at_b_successor_index`: Line `—`, Quote
  `(walk 2b, W-14 stage 1)`, Rule `**RETIRED by W-14 stage 1** (…; replaced
  by `w14s1_child_letters_d_alone_same_d`); was: <old Rule>`, as the brief
  gives. Both quote-allowlist entries dropped.
- Stranded quotes re-quoted. Line, Quote and Rule each changed, because the
  old Rule named fold I's chain values:
  - `fi_chain_abandon_art_full_mask_base_inclusive`: "abandon ×23 art (fp 5436d724; its mask is 0, so T4m refuses it as a root: walk 2b only), every letter: mainnet B 270028 df53676e (the base itself)".
  - `fi_chain_bip85_test_xprv_full_mask_mainnet_signet`: "the BIP-85 test xprv (master fp 627ef3a6; not a letter-A seed: walk 2b only), every letter: mainnet B 270052 0060911c".
  - `fi_chain_t3_window_exhausted`: "root <n>'s grown window passes index <b+4095> without letter <L>". Its Rule is now P at 270041: window 14 passes, 13 refused at 270040.
  - `fi_chain_two_miss_rules_count_toward_window`: "a miss spends its index".
  - `fi_root_source_coins_vector`: "fp 67db4865; mainnet B 270060 40e06d27, D 270032 42c7e1c0".
  - `fj1_hdr_floor_flag_still_refused`: "was fold I's reserved floor flag, which had to be 0; since W-14 stage 1 it is the horizon's high bit". Its Rule is now: N gets the payload's no-epoch-axis refusal with the bit set exactly as with it clear; S and A decode as 52.
  - `m4_hdr_horizon_field`: "horizon 6 bits: 5, then the high bit iff horizon flag".
  - `m4_hdr_reserved_floor_flag`: "The bit after the horizon's 5 low bits (present only when the horizon flag is set, so a port does not look for it on a card with no horizon)". Its Rule is now: decodes as 52, and the writer writes those bits.
- Rule cells updated because their values or behaviour changed:
  `fi_mask_reading_bd_vector`, `fi_mask_reading_b_to_h_vector`,
  `fi_mask_reading_b_to_p_vector`, `fi_root_passphrase_trezor_vector`,
  `fi_root_source_pills_vector_and_letters_b_to_h` (walk 2b values);
  `fi_card_canon_1_successor_addendum_floor_refused` (the floor case
  becomes "refused by no rule; this first card gets the payload's horizon
  refusal with it set as with it clear"); `m13a_create_horizon_lt11_refused`
  ("11 and 32 print the heir scan; 64 refused …"); and
  `fi_verify_one_shape_card_output_byte_unchanged` (the policy id and seat
  checks are now measured values).
- My w14s1 rows, edited to what the tests check (rule 4):
  - `w14s1_hdr_no_floor_refusal`. Why: N is a first card with no epoch
    axis, so a horizon card of N does not decode at all, with or without
    the bit (`HorizonNoEpochAxis`). The test therefore decodes S and A
    (successor and addendum), pins N's refusal as identical bit set or
    clear, and compares the set id and digest on S. Full cell: "5 low bits
    20 with the bit after them set decodes as horizon 52 (formerly
    `Error::ReservedFlag("floor")`); canonical rule 1 refuses only both link
    flags: the bit set on S and A decodes as horizon 52, on N (a first card,
    no epoch axis) N gets the payload's no-epoch-axis refusal exactly as
    with the bit clear, and S with the addendum flag and the bit set is
    refused "malformed: the successor and addendum flags are both set"; S's
    card with horizon 52 has the set id of the same card with horizon 20
    (the field is outside the preimage) and another digest".
  - `w14s1_hdr_cards_unchanged_at_31_or_less`. Why: the plan decision (the
    hash at `96fcc847`) replaces the old "byte-identical at `0e99b034` /
    drift gate" wording. Full cell: "every file of
    `crates/mr-codec/tests/vectors/` but the four horizon vectors above,
    `m4_hdr_vec_floor_flag_refused.json`, `manifest.json`,
    `fold_i_identity.json` and `fold_j1_identity.json` is byte-identical to
    its file at the base `96fcc847`: one SHA-256 over those 435 files,
    sorted by name, each hashed as name + "\n" + bytes in turn, measured at
    the base (`git show 96fcc847:<path>`) and pinned, equals today's; the
    four horizon vector files exist and the floor-flag file does not (plan
    decision, review r1 M6)".
  - `w14s1_grown_g18_coin_refused`. Appended: "; `grown` and `grown_probe`
    with letter 0 or 16, and `grown_probe` with a window of 0:
    `Error::Bip85("a grown letter is B to P (1 to 15), and a window at least
    one index")` (plan decision, review r1 N4)".
  - `w14s1_child_letters_d_alone_same_d`. Appended: "; D's words are FX1's
    BIP-85 24-word child at 274131, its first index from BASE(1) with letter
    D, found by a scan with `bip85::bip39_entropy` (not `grown`)". Why: the
    D-alone equality also held under fold I's filter, so this tie to walk
    2b's index is what lets the row fail on a non-walk-2b D.
  - `w14s1_child_walk2b_indexes`. Appended: "; each index also the first
    from BASE(1) with its letter, by a scan with `bip85::bip39_entropy` (not
    `grown`)".
- `w14s1_create_horizon_range` is as written (64 checked with `contains`).
  Two of its texts are not spec text: the `--horizon 10` text (TRACE's
  "today's text", pinned as `m13a_create_horizon_lt11_refused`'s substring)
  and "mr: `--horizon`: this card has no epoch axis, so no e_hi to move
  (§3)" (TRACE's own quote). Both are pinned as TRACE gives them. The
  upgrade leg also runs `--horizon 12` first (exit 0) to show the run is
  `m13b_upgrade_flag_horizon`'s.

## (d) Added rows

None. No rule in scope had an uncovered input, stated order or disagreeing
leg. Neither the spec nor TRACE states an order between G18 and the letter
check, or between the `--horizon` range refusal and the no-axis refusal.

## (e) FOLLOWUPS deferred minors naming my rows or texts

- r1 M6 (`w14s1_hdr_cards_unchanged_at_31_or_less`'s mechanism): built
  here, with row `w14s1_hdr_cards_unchanged_at_31_or_less` (the plan's hash).
- r1 N1 (§3: a pre-stage-1 build refuses horizon ≥ 32): stays Minor. It is
  spec prose about old builds, and no stage 1 test can run one.
- r1 N2 ("a valid card of horizon 52" is a header vector with no epoch
  axis): stays Minor. `w14s1_hdr_horizon_vectors` decodes it at the header
  level, which applies no epoch-axis rule, so no wrong result follows.
- r1 N3 (`mr child` reads the mask's letters for the fingerprint fact):
  stays Minor. `child.rs` grows every mask letter; `w14s1_child_walk2b_indexes`
  exercises it.
- r1 N4 (`grown` letter or window out of range): built here, with row
  `w14s1_grown_g18_coin_refused` (letters 0 and 16, window 0).
- r2 N1 (Build impact (1) omits `fi3_root_child.rs`): built here. The
  retired fi3 test is deleted, and the file compiles against the final API.
- r2 N3 (`w14s1_hdr_no_floor_refusal`'s "rule 1 refuses only both link
  flags"): built here, with row `w14s1_hdr_no_floor_refusal` (S and A decode
  52; S+A refused; Rule cell rewritten, (c)).
- r3 M1 (the new vectors' `trace_rows`/`note`): built (step H wrote them;
  `m4_hdr_corpus_family` now admits `w14s1_hdr_` trace rows, and
  `w14s1_hdr_horizon_vectors` reads them).
- r3 N1 (doc comments naming the floor flag): src, not a test row. It stays
  with the lead's step H, and `header.rs` already names the high bit.
- r4 S1 N1 (the 64 text is a tail): built. `w14s1_create_horizon_range`
  uses `contains`; `w14s1_hdr_horizon_six_bits` pins
  `Error::HeaderEncode("horizon 64 does not fit 6 bits")` and `contains`.
- r4 S1 N3 (row 4's "a miss at B's index leaves D at 270045" is vacuous):
  stays Minor. It is kept as TRACE writes it. With a one-letter probe, D
  (270045) is found before 270081, so that leg cannot fail. The row's other
  legs carry its rule.
- r4 S3 M1, S3 N1, S3 N4 (spec prose: §4 Admission, §9, "the chain;"):
  stay Minor. They are spec text, no row of mine pins them, and they cause
  no wrong result.

## (f) Allowlisted "runs nothing printed" rows

None of my rows holds such a line (`fx_export_mixed_card_needs_tip` holds
one, but I did not change its test). No owed `test not found` line is mine:
`w14s1_child_walk2b_indexes` and `w14s1_create_horizon_range` are listed
"not printed".

## (g) Commands and results

All runs used the brief's env (toolchain 1.85.0,
`CARGO_TARGET_DIR=/scratch/cache/w14s1-sec-a-target`, `MR_REQUIRE_TOOLS=1`).

- Section rows, `cargo nextest run --locked --workspace -E 'test(/^w14s1_(codec|cli)::w14s1_(grown|mask|root|hdr|child_walk2b|child_letters_d|create_horizon|flag_horizon)/)'`:
  `22 tests run: 22 passed` (18 codec + 4 CLI).
- Every touched test, `cargo nextest run --locked --workspace --no-fail-fast -E 'package(mr-codec) | test(/^(fi3_root_child|fi4_shapes|fx_export_epoch_axis|m13a_create_core|fi2_scan)::/) | <the 4 CLI rows>'`:
  `1339 tests run: 1339 passed`. The whole mr-codec suite is included.
- `python3 scripts/trace-quote-check.py`: `4215 rows with a Quote column: … (204 pieces: 0 new, 204 allowlisted); 0 stale allowlist entries; 0 unparsed`.
- `python3 scripts/trace-runs-check.py`: `762 printed-command rows … 634 misses: 0 new, 634 allowlisted; 0 stale allowlist entries; … 0 stale rows entries; … 0 not listed; 0 unparsed`.
- `cargo fmt --check`: exit 0. `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
- Mutations M1–M11 and F1: every targeted row FAIL (summary
  `/scratch/cache/w14s1-sec-a-gate/mut_summary.txt`). `git status` showed
  no `src` change after each revert.
