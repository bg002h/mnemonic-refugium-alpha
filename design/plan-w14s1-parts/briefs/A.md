# Section A: walk 2b and the horizon's high bit (codec and CLI rows)

Read `common.md` (same folder) first; <X> = A.

**New codec rows** — create `crates/mr-codec/tests/w14s1_codec.rs` and add
its `#[path] mod` line to `crates/mr-codec/tests/all.rs` (sorted, as the
others): `w14s1_grown_bip85_test_xprv_every_letter`,
`w14s1_grown_abandon_art_every_letter`,
`w14s1_grown_every_letter_starts_at_base`, `w14s1_grown_misses_spend_index`,
`w14s1_grown_t3g_window_exhausted`, `w14s1_grown_g18_coin_refused`,
`w14s1_mask_reading_bd_walk2b`, `w14s1_mask_reading_b_to_h_walk2b`,
`w14s1_mask_reading_b_to_p_walk2b`, `w14s1_root_source_coins_walk2b`,
`w14s1_root_source_dice_walk2b`, `w14s1_root_source_pills_walk2b`,
`w14s1_root_passphrase_trezor_walk2b`, `w14s1_hdr_horizon_six_bits`,
`w14s1_hdr_horizon_too_small_after_high_bit`, `w14s1_hdr_no_floor_refusal`,
`w14s1_hdr_horizon_vectors`, `w14s1_hdr_cards_unchanged_at_31_or_less`.
Every vector value from spec §5c as printed (independently computed by
`design/w14-tools/stage1vectors.py`; you may run it). Roots built from
their published entropy or words, never typed as a 24-word literal the
repo's letter-A scan (`crates/mr-cli/tests/fi2_scan.rs`) would flag (see
how `fi2_root.rs` builds them).

Decided for you (plan decisions):
- `w14s1_hdr_cards_unchanged_at_31_or_less` (review r1 M6): the test holds
  one SHA-256, measured at the base `96fcc847`, over every file of
  `crates/mr-codec/tests/vectors/` except the four horizon vector files
  (`m4_hdr_vec_horizon_52_high_bit.json`, `m4_hdr_vec_horizon_42_high_bit.json`,
  `m4_hdr_vec_horizon_63.json`, `m4_hdr_vec_horizon_10_refused.json`),
  `m4_hdr_vec_floor_flag_refused.json`, `manifest.json`,
  `fold_i_identity.json` and `fold_j1_identity.json`: the files sorted by
  name, hashed as `name + "\n" + bytes` each in turn; it asserts the same
  hash over today's files and that the four horizon files exist and the
  floor-flag file does not. Measure the hash with a short script at the
  base (`git show 96fcc847:<path>`), and pin it with that comment.
- `grown`/`grown_probe` with a letter outside 1 … 15 or a window of 0
  (review r1 N4): `Error::Bip85("a grown letter is B to P (1 to 15), and a
  window at least one index")`, as built; give it a leg in
  `w14s1_grown_g18_coin_refused` (letters 0 and 16, window 0) and its
  Rule text.
- Row 14 (`w14s1_create_horizon_range`, review r4 S1 N1): the 64 refusal
  is checked with `contains`.
- The corpus vector files (the three new ones, `horizon_10`'s new text,
  the manifest; the floor-flag file removed) are already on the branch
  (step H's output): your tests read them.

**New CLI rows** (`w14s1_cli.rs`, section A block): `w14s1_child_walk2b_indexes`,
`w14s1_child_letters_d_alone_same_d`, `w14s1_create_horizon_range`,
`w14s1_flag_horizon_help`.

**Existing tests to rewrite** (pin walk 2b's values and the 6-bit
horizon; the file must compile against the final API: no `bip85::chain`,
`chain_probe`, `ChainMiss`, `ROOT_CHAIN_BASE`, `ROOT_WINDOW`,
`RootChainExhausted`): in `crates/mr-codec/tests/fi2_root.rs` every test
that uses those (at least `fi_chain_bip85_test_xprv_full_mask_mainnet_signet`,
`fi_chain_abandon_art_full_mask_base_inclusive`,
`fi_chain_two_miss_rules_count_toward_window`, `fi_chain_t3_window_exhausted`,
`fi_mask_reading_bd_vector`, `fi_mask_reading_b_to_h_vector`,
`fi_mask_reading_b_to_p_vector`, `fi_root_passphrase_trezor_vector`,
`fi_root_source_coins_vector`, `fi_root_source_pills_vector_and_letters_b_to_h`,
and any other, e.g. the dice vector's); `fi4_shapes::fi_verify_one_shape_card_output_byte_unchanged`;
the five `fx_export_epoch_axis` tests of §11.1; `m4_header::{m4_hdr_reserved_floor_flag,
m4_hdr_corpus_family, m4_hdr_corpus_refusal_kinds}` and any m4 test
naming the floor vector; `fi1_layout::fi_card_canon_1_successor_addendum_floor_refused`
(keeps its link-flag cases); `fj1_wire::fj1_hdr_floor_flag_still_refused`;
`m13a_create_core::m13a_create_horizon_lt11_refused` (it takes `--horizon
32` as refused; 32 is now valid and 64 is not). Each floor-flag refusal
case becomes a decoded high bit.

**Delete** (rows RETIRED by W-14 stage 1): the tests
`fi2_root::fi_chain_letters_filter_d_at_b_successor_index` and
`fi3_root_child::fi_mr_child_letters_filter_d_at_b_successor_index` (and
any helper only they use). In TRACE, mark both rows: Line `—`, Quote
`(walk 2b, W-14 stage 1)`, Rule `**RETIRED by W-14 stage 1** (walk 2b
shares no counter between letters; replaced by
`w14s1_child_letters_d_alone_same_d`); was: <the old Rule text>`; drop
their two quote-allowlist entries.

**Stranded quotes to re-quote** (rule 8): `fi_chain_abandon_art_full_mask_base_inclusive`,
`fi_chain_bip85_test_xprv_full_mask_mainnet_signet`, `fi_chain_t3_window_exhausted`,
`fi_chain_two_miss_rules_count_toward_window`, `fi_root_source_coins_vector`,
`fj1_hdr_floor_flag_still_refused`, `m4_hdr_horizon_field`, `m4_hdr_reserved_floor_flag`.

Do not touch the fold J guards (`fj1_guard.rs`, `fj2_guard.rs`,
`fj3_kits.rs`) or their base files: section G owns them.
