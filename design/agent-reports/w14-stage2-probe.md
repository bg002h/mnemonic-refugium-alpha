# W-14 stage 2: probe measurements (tests that change)

Base commit `dd7cf5c7`. Probes: `design/w14-tools/stage2probe.py` (not committed). One scratch clone per probe, `/scratch/cache/w14s2-probe-<p>`, own `CARGO_TARGET_DIR=/scratch/cache/w14s2-probe-target-<p>`; run `cargo nextest run --locked --workspace --no-fail-fast` once each, logs `/scratch/cache/w14s2-run-<p>.log` (base, d, b, k ran as base alone then d, b, k together; t, c, c2 together). The 34 `#[ignore]`d rows stay skipped. Failing names come from `grep -E '^\s+FAIL \[' run.log | sed -E 's/.*\) //; s/^mr-[a-z]*::[a-z_]* //' | sort -u`; each list's length equals the log's own "N failed" count (asserted when this file was generated). Names are `<test file>::<row>`, grouped by test file; no name occurs in both the `mr-cli` and `mr-codec` binaries.

## Totals

| probe | tests run | passed | failed | skipped |
|---|---|---|---|---|
| base | 4336 | 4336 | 0 | 34 |
| d | 4336 | 4313 | 23 | 34 |
| b | 4336 | 4265 | 71 | 34 |
| k | 4336 | 4294 | 42 | 34 |
| t | 4336 | 4256 | 80 | 34 |
| c | 4336 | 4336 | 0 | 34 |
| c2 | 4336 | 4312 | 24 | 34 |
| c3 | 4336 | 4312 | 24 | 34 |
| t2 | 4336 | 4314 | 22 | 34 |

Base: 4336 run, 4336 passed, 0 failed, 34 skipped; no test fails at base.

**Failing counts: d 23, b 71, k 42, t 80, c 0, c2 24, c3 24, t2 22 (union of d, b, k, t2 and c2, not t: 148). Union of d, b, k, t, c2 and c3: 182 distinct names** (c: 0, listed separately; the union of d, b, k, t and c2 alone is 182).

## Probe d (default Δ 52,560 blocks / 31,536,000 s): 23 failing

- `api` (1)
    - `api_create_owner_heir`
- `api_parity` (2)
    - `api_parity_create_hot_child`
    - `api_parity_create_owner_heir`
- `b1_items` (1)
    - `b1_address_shape_summary_member_values`
- `fi1_cards` (2)
    - `fi_card_create_epoch1_chain_moves_by_room`
    - `fi_card_sibling_and_history_one_shape_output_unchanged`
- `fj1_guard` (2)
    - `fj1_first_card_bytes_unchanged`
    - `fj1_first_card_outputs_gain_only_j1_lines`
- `fj2_guard` (1)
    - `fj2_root_outputs_gain_only_j2_lines`
- `gs_items` (1)
    - `gs_create_height31_output_unchanged`
- `jf3_items` (1)
    - `jf3_r1_kit_note_reorder_only_warns_until_it_has_changed_at_the_tip`
- `m13a_create_core` (1)
    - `m13a_create_preset_default_delta`
- `m13a_create_guard` (2)
    - `m13a_create_preset_menu_privacy`
    - `m13a_create_suggest_delta_default`
- `m13a_fold_r5` (4)
    - `m13a_fold_r5_block_table_not_masked`
    - `m13a_fold_r5_golden_create_unchanged`
    - `m13a_fold_r5_role_beside_phrase_word`
    - `m13a_fold_r5_word1_block_line_kept`
- `m15_offline` (1)
    - `m15_offline_presets_and_q13`
- `m1_cli` (1)
    - `corpus_drift_gate`
- `m9_cost` (1)
    - `m9_corpus_committed`
- `m9_guard` (1)
    - `m9_guard_min_delta`
- `pe_items` (1)
    - `pe_create_height_table_output_unchanged`

## Probe b (date band, Δ duration): 71 failing

- `api` (1)
    - `api_export_owner_heir`
- `api_parity` (1)
    - `api_parity_export_restore`
- `fi1_cards` (1)
    - `fi_card_epoch0_addresses_unchanged`
- `fj1_guard` (1)
    - `fj1_first_card_outputs_gain_only_j1_lines`
- `fj2_guard` (1)
    - `fj2_root_outputs_gain_only_j2_lines`
- `fj3_at47` (8)
    - `fj3_at48_older_epoch_once`
    - `fj3_at48_time_and_both_forms`
    - `fj3_od_at43_compromised_older_epoch`
    - `fj3_od_at43_older_epoch_above_e_s`
    - `fj3_od_at43_reads_e_s`
    - `fj3_od_at48_reads_e_s`
    - `fj3_od_e_s_past_slot_end`
    - `fj3_om_at43_not_compromised_older_epoch`
- `fj3_kits` (1)
    - `fj3_kit_outputs_gain_only_j3_lines`
- `fj3_los` (1)
    - `fj3_destroyed_at43_time_forms`
- `fj3_member` (5)
    - `fj3_address_renumbered_guard_texts`
    - `fj3_address_renumbered_member_lines`
    - `fj3_create_addendum_shape0_lines`
    - `fj3_member_renumbered_guard_texts`
    - `fj3_member_renumbered_member_lines`
- `fx_export_epoch_axis` (2)
    - `fx_export_history_advice_names_a_shape_without_axis`
    - `fx_export_mixed_card_default_scan_reaches_later_shape_epochs`
- `gs_items` (2)
    - `gs_create_height31_output_unchanged`
    - `gs_decode_marked_card_output_unchanged`
- `jf3_items` (1)
    - `jf3_nit_far_heights_are_not_dated`
- `m10a_kits` (1)
    - `m10a_kit_vec_hot_branch_after1300000`
- `m10a_seeds` (1)
    - `m10a_corpus_committed`
- `m11_address` (1)
    - `m11_address_compromised_row_paths`
- `m11_decode` (1)
    - `m11_decode_output_fields`
- `m11_golden` (4)
    - `m11_golden_address`
    - `m11_golden_current`
    - `m11_golden_decode_units`
    - `m11_golden_member`
- `m12_golden` (3)
    - `m12_golden_export_oh_history`
    - `m12_golden_export_oh_plates`
    - `m12_golden_export_r21_seeds`
- `m13a_create_core` (2)
    - `m13a_create_flag_delta_blocks`
    - `m13a_create_preset_default_delta`
- `m13a_create_guard` (3)
    - `m13a_create_flag_accept_anchor`
    - `m13a_create_flag_accept_deadline`
    - `m13a_create_flag_far_slot`
- `m13a_fold_r5` (8)
    - `m13a_fold_r5_block_table_not_masked`
    - `m13a_fold_r5_decaying_units_unchanged`
    - `m13a_fold_r5_golden_create_unchanged`
    - `m13a_fold_r5_nums_template_unchanged`
    - `m13a_fold_r5_older12_template_unchanged`
    - `m13a_fold_r5_role_beside_phrase_word`
    - `m13a_fold_r5_stress_template_unchanged`
    - `m13a_fold_r5_word1_block_line_kept`
- `m13b_upgrade_guard` (2)
    - `m13b_upgrade_flag_accept_anchor`
    - `m13b_upgrade_flag_delta`
- `m1_cli` (1)
    - `corpus_drift_gate`
- `m9_cost` (1)
    - `m9_corpus_committed`
- `m9_guard` (13)
    - `m9_guard_dates_9min`
    - `m9_guard_delta_duration`
    - `m9_guard_far_lock_prints`
    - `m9_guard_lockup`
    - `m9_guard_min_delta`
    - `m9_guard_open_verdict_every_row`
    - `m9_guard_ownwallet_open_refused`
    - `m9_guard_readings_prints`
    - `m9_guard_reorder`
    - `m9_guard_set_end`
    - `m9_guard_set_end_override_print`
    - `m9_guard_set_end_warn`
    - `m9_guard_vec_ownwallet_narrow_interval`
- `pe_items` (1)
    - `pe_create_height_table_output_unchanged`
- `pr32_guard_horizon` (3)
    - `pr32_create_capped_line_and_range`
    - `pr32_guard_capped_sweep_line_and_range`
    - `pr32_guard_marked_open_full_range`
- `pr49_build` (1)
    - `pr49_far_lock_refusal_leads_with_far_path`

## Probe k (refuges block and tables lines): 42 failing

- `fj1_guard` (1)
    - `fj1_first_card_outputs_gain_only_j1_lines`
- `fj2_guard` (1)
    - `fj2_root_outputs_gain_only_j2_lines`
- `fj2_t21` (4)
    - `fj2_t21_at28_privacy_only`
    - `fj2_t21_rehearsal_line_successor`
    - `fj2_t21_two_roots`
    - `fj2_t21_unused_root_plate`
- `fj3_kits` (9)
    - `fj3_kit_at52_at73`
    - `fj3_kit_at52_creator_named`
    - `fj3_kit_at52_heir_list`
    - `fj3_kit_at52_no_heir`
    - `fj3_kit_at72`
    - `fj3_kit_at72_later_card_room0`
    - `fj3_kit_at72_upgrade`
    - `fj3_kit_at73_every_kit`
    - `fj3_kit_outputs_gain_only_j3_lines`
- `gs_items` (1)
    - `gs_create_height31_output_unchanged`
- `m10a_kits` (13)
    - `m10a_c1_vec_creator_ABH`
    - `m10a_c1_vec_creator_only_2of3`
    - `m10a_c1_vec_partial_keyed`
    - `m10a_hot_vec_no_cold_owner_key`
    - `m10a_hot_vec_parent_own_letter`
    - `m10a_kit_vec_card_length`
    - `m10a_kit_vec_heir_older2400_passes`
    - `m10a_kit_vec_hot_branch_after1300000`
    - `m10a_kit_vec_or_i_older5000`
    - `m10a_kit_vec_owner_heir_hot_every_seat`
    - `m10a_kit_vec_r21i3_hot_kit`
    - `m10a_kit_vec_roles_basic`
    - `m10a_kitnote_placement_order`
- `m10a_seeds` (1)
    - `m10a_corpus_committed`
- `m13a_create_kits` (1)
    - `m13a_create_kitnote_placement_creator_lines`
- `m13a_fold_r5` (8)
    - `m13a_fold_r5_block_table_not_masked`
    - `m13a_fold_r5_decaying_units_unchanged`
    - `m13a_fold_r5_golden_create_unchanged`
    - `m13a_fold_r5_nums_template_unchanged`
    - `m13a_fold_r5_older12_template_unchanged`
    - `m13a_fold_r5_role_beside_phrase_word`
    - `m13a_fold_r5_stress_template_unchanged`
    - `m13a_fold_r5_word1_block_line_kept`
- `m1_cli` (1)
    - `corpus_drift_gate`
- `pe_items` (1)
    - `pe_create_height_table_output_unchanged`
- `w14s1_cli` (1)
    - `w14s1_successor_rehearsal_line_per_root`

## Probe t (changed texts): 80 failing

- `fi7_kits` (2)
    - `fi_kits_named_lines_identical_with_and_without_passphrase`
    - `fi_kits_root_rehearsal_line`
- `fi8_checklist` (1)
    - `fi_checklist_non_root_lines_unchanged`
- `fj1_guard` (1)
    - `fj1_first_card_outputs_gain_only_j1_lines`
- `fj2_guard` (1)
    - `fj2_root_outputs_gain_only_j2_lines`
- `fj2_root` (12)
    - `fj2_at21_cosigner_seat_ordinary`
    - `fj2_at21_eight_shapes`
    - `fj2_at21_hot_parent_root_made`
    - `fj2_at21_no_live_root_seat`
    - `fj2_at21_no_room_slots`
    - `fj2_at21_option1_runs`
    - `fj2_at21_text`
    - `fj2_at21_without_root_letters`
    - `fj2_at22_privacy_replacement_runs`
    - `fj2_flag_root_letters_values`
    - `fj2_flag_root_with_later_card`
    - `fj2_root_letters_no_seat`
- `fj2_t21` (8)
    - `fj2_t21_at28_addendum`
    - `fj2_t21_at28_privacy_only`
    - `fj2_t21_at28_successor_runs`
    - `fj2_t21_at29_privacy_replacement`
    - `fj2_t21_at29_text`
    - `fj2_t21_rehearsal_line_successor`
    - `fj2_t21_two_roots`
    - `fj2_t21_unused_root_plate`
- `fj3_at47` (1)
    - `fj3_at47_part1b_without_root`
- `fj3_kits` (8)
    - `fj3_kit_at52_at73`
    - `fj3_kit_at52_creator_named`
    - `fj3_kit_at52_heir_list`
    - `fj3_kit_at52_no_heir`
    - `fj3_kit_at72`
    - `fj3_kit_at72_upgrade`
    - `fj3_kit_at73_every_kit`
    - `fj3_kit_outputs_gain_only_j3_lines`
- `gs_items` (1)
    - `gs_create_height31_output_unchanged`
- `jf6_items` (1)
    - `jf6_r1_m3_nofp_create_gate_accepts_reads`
- `jf8_pr64` (4)
    - `jf8_pr64_11_a_cosigners_checklist_line_followed_literally_passes_with_the_values`
    - `jf8_pr64_11_checklist_line_on_a_card_with_fingerprints_has_no_record`
    - `jf8_pr64_11_checklist_line_on_a_no_fingerprints_card_with_kit_values_has_no_record`
    - `jf8_pr64_11_checklist_line_prints_the_record_where_nothing_else_confirms`
- `jf_items` (1)
    - `jf9_unengraved_verify_lines_name_card`
- `m10a_kits` (8)
    - `m10a_hot_vec_no_cold_owner_key`
    - `m10a_kit_cosigner_letters_mandatory`
    - `m10a_kit_creator_letters_mandatory`
    - `m10a_kit_no_creator_refused`
    - `m10a_kit_role_grammar`
    - `m10a_kit_vec_card_length`
    - `m10a_kitnote_placement_order`
    - `m10a_kits_refusal_vectors_replay`
- `m10a_seeds` (1)
    - `m10a_corpus_committed`
- `m13a_create_close` (1)
    - `m13a_create_print_closing_checklist`
- `m13a_create_kits` (1)
    - `m13a_create_flag_role`
- `m13a_fold_r5` (8)
    - `m13a_fold_r5_block_table_not_masked`
    - `m13a_fold_r5_decaying_units_unchanged`
    - `m13a_fold_r5_golden_create_unchanged`
    - `m13a_fold_r5_nums_template_unchanged`
    - `m13a_fold_r5_older12_template_unchanged`
    - `m13a_fold_r5_role_beside_phrase_word`
    - `m13a_fold_r5_stress_template_unchanged`
    - `m13a_fold_r5_word1_block_line_kept`
- `m1_cli` (1)
    - `corpus_drift_gate`
- `m9_guard` (1)
    - `m9_guard_unengraved_text`
- `pe_items` (1)
    - `pe_create_height_table_output_unchanged`
- `pr31_heir_cards` (3)
    - `pr31_create_checklist_heir_lines`
    - `pr31_create_default_heir_kit_sealed`
    - `pr31_create_executor_heir_kit`
- `pr31_seatkey` (1)
    - `pr31_kits_heir_card_modes_order`
- `pr34_journeys_r4` (1)
    - `pr34_remint_note_upgrade_variant`
- `pr41_build` (1)
    - `pr41_placeholder_unengraved_cosigner`
- `pr43_journeys_r5` (5)
    - `pr43_bag_label_export_step`
    - `pr43_executor_line_export`
    - `pr43_remint_heir_card_modes`
    - `pr43_seat_lines_placeholder_quoted`
    - `pr43_upgrade_bag_label_names_md1`
- `w14s1_cli` (6)
    - `w14s1_at21_per_value`
    - `w14s1_at28_per_root`
    - `w14s1_at28_root_off_card_not_named`
    - `w14s1_at47_line10_root_letters`
    - `w14s1_root_rehearsal_line_names_letters`
    - `w14s1_successor_rehearsal_line_per_root`

## Probe c (creator-free refuge: warned): 0 failing

(none)

## Probe c2 (creator-free refuge: refused): 24 failing

- `fj1_add` (5)
    - `fj1_add_eight_shapes_refused`
    - `fj1_add_hot_and_bundle_flags_usage`
    - `fj1_add_makes_addendum`
    - `fj1_add_parent_is_addendum_then_runs`
    - `fj1_add_sibling_exemption`
- `fj1_kits` (2)
    - `fj1_kit_addendum_check_line_names_parent`
    - `fj1_kit_at53_sheet_values_confirm_without_fingerprints`
- `fj1_read` (10)
    - `fj1_at11_unused_parent_seat_seed`
    - `fj1_chain_contiguity_gap_refused_then_runs`
    - `fj1_chain_contiguity_overlap_refused`
    - `fj1_chain_contiguity_warned_in_recovery_verbs`
    - `fj1_chain_room_is_the_chains`
    - `fj1_child_check_chain_checks_first`
    - `fj1_child_flag_card`
    - `fj1_decode_link_line_addendum`
    - `fj1_stub_at10_card_not_parent`
    - `fj1_x2_unused_parent_seats_need_no_key`
- `fj1_succ` (2)
    - `fj1_succ_contiguity_by_kind`
    - `fj1_succ_overlap_with_new_seats_refused`
- `fj3_at47` (1)
    - `fj3_at47_check3_form`
- `fj3_los` (3)
    - `fj3_chain_warnings`
    - `fj3_flag_card_one_value`
    - `fj3_refuse_steps_order`
- `p13s_items` (1)
    - `p13s_at53_after_move_runs`

## Union of d, b, k, t, c2 and c3 (182 distinct)

- `api` (2)
    - `api_create_owner_heir`
    - `api_export_owner_heir`
- `api_parity` (3)
    - `api_parity_create_hot_child`
    - `api_parity_create_owner_heir`
    - `api_parity_export_restore`
- `b1_items` (1)
    - `b1_address_shape_summary_member_values`
- `fi1_cards` (3)
    - `fi_card_create_epoch1_chain_moves_by_room`
    - `fi_card_epoch0_addresses_unchanged`
    - `fi_card_sibling_and_history_one_shape_output_unchanged`
- `fi7_kits` (2)
    - `fi_kits_named_lines_identical_with_and_without_passphrase`
    - `fi_kits_root_rehearsal_line`
- `fi8_checklist` (1)
    - `fi_checklist_non_root_lines_unchanged`
- `fj1_add` (5)
    - `fj1_add_eight_shapes_refused`
    - `fj1_add_hot_and_bundle_flags_usage`
    - `fj1_add_makes_addendum`
    - `fj1_add_parent_is_addendum_then_runs`
    - `fj1_add_sibling_exemption`
- `fj1_guard` (2)
    - `fj1_first_card_bytes_unchanged`
    - `fj1_first_card_outputs_gain_only_j1_lines`
- `fj1_kits` (2)
    - `fj1_kit_addendum_check_line_names_parent`
    - `fj1_kit_at53_sheet_values_confirm_without_fingerprints`
- `fj1_read` (10)
    - `fj1_at11_unused_parent_seat_seed`
    - `fj1_chain_contiguity_gap_refused_then_runs`
    - `fj1_chain_contiguity_overlap_refused`
    - `fj1_chain_contiguity_warned_in_recovery_verbs`
    - `fj1_chain_room_is_the_chains`
    - `fj1_child_check_chain_checks_first`
    - `fj1_child_flag_card`
    - `fj1_decode_link_line_addendum`
    - `fj1_stub_at10_card_not_parent`
    - `fj1_x2_unused_parent_seats_need_no_key`
- `fj1_succ` (2)
    - `fj1_succ_contiguity_by_kind`
    - `fj1_succ_overlap_with_new_seats_refused`
- `fj2_guard` (1)
    - `fj2_root_outputs_gain_only_j2_lines`
- `fj2_root` (12)
    - `fj2_at21_cosigner_seat_ordinary`
    - `fj2_at21_eight_shapes`
    - `fj2_at21_hot_parent_root_made`
    - `fj2_at21_no_live_root_seat`
    - `fj2_at21_no_room_slots`
    - `fj2_at21_option1_runs`
    - `fj2_at21_text`
    - `fj2_at21_without_root_letters`
    - `fj2_at22_privacy_replacement_runs`
    - `fj2_flag_root_letters_values`
    - `fj2_flag_root_with_later_card`
    - `fj2_root_letters_no_seat`
- `fj2_t21` (8)
    - `fj2_t21_at28_addendum`
    - `fj2_t21_at28_privacy_only`
    - `fj2_t21_at28_successor_runs`
    - `fj2_t21_at29_privacy_replacement`
    - `fj2_t21_at29_text`
    - `fj2_t21_rehearsal_line_successor`
    - `fj2_t21_two_roots`
    - `fj2_t21_unused_root_plate`
- `fj3_at47` (10)
    - `fj3_at47_check3_form`
    - `fj3_at47_part1b_without_root`
    - `fj3_at48_older_epoch_once`
    - `fj3_at48_time_and_both_forms`
    - `fj3_od_at43_compromised_older_epoch`
    - `fj3_od_at43_older_epoch_above_e_s`
    - `fj3_od_at43_reads_e_s`
    - `fj3_od_at48_reads_e_s`
    - `fj3_od_e_s_past_slot_end`
    - `fj3_om_at43_not_compromised_older_epoch`
- `fj3_kits` (9)
    - `fj3_kit_at52_at73`
    - `fj3_kit_at52_creator_named`
    - `fj3_kit_at52_heir_list`
    - `fj3_kit_at52_no_heir`
    - `fj3_kit_at72`
    - `fj3_kit_at72_later_card_room0`
    - `fj3_kit_at72_upgrade`
    - `fj3_kit_at73_every_kit`
    - `fj3_kit_outputs_gain_only_j3_lines`
- `fj3_los` (4)
    - `fj3_chain_warnings`
    - `fj3_destroyed_at43_time_forms`
    - `fj3_flag_card_one_value`
    - `fj3_refuse_steps_order`
- `fj3_member` (5)
    - `fj3_address_renumbered_guard_texts`
    - `fj3_address_renumbered_member_lines`
    - `fj3_create_addendum_shape0_lines`
    - `fj3_member_renumbered_guard_texts`
    - `fj3_member_renumbered_member_lines`
- `fx_export_epoch_axis` (2)
    - `fx_export_history_advice_names_a_shape_without_axis`
    - `fx_export_mixed_card_default_scan_reaches_later_shape_epochs`
- `gs_items` (2)
    - `gs_create_height31_output_unchanged`
    - `gs_decode_marked_card_output_unchanged`
- `jf3_items` (2)
    - `jf3_nit_far_heights_are_not_dated`
    - `jf3_r1_kit_note_reorder_only_warns_until_it_has_changed_at_the_tip`
- `jf6_items` (1)
    - `jf6_r1_m3_nofp_create_gate_accepts_reads`
- `jf8_pr64` (4)
    - `jf8_pr64_11_a_cosigners_checklist_line_followed_literally_passes_with_the_values`
    - `jf8_pr64_11_checklist_line_on_a_card_with_fingerprints_has_no_record`
    - `jf8_pr64_11_checklist_line_on_a_no_fingerprints_card_with_kit_values_has_no_record`
    - `jf8_pr64_11_checklist_line_prints_the_record_where_nothing_else_confirms`
- `jf_items` (1)
    - `jf9_unengraved_verify_lines_name_card`
- `m10a_kits` (18)
    - `m10a_c1_vec_creator_ABH`
    - `m10a_c1_vec_creator_only_2of3`
    - `m10a_c1_vec_partial_keyed`
    - `m10a_hot_vec_no_cold_owner_key`
    - `m10a_hot_vec_parent_own_letter`
    - `m10a_kit_cosigner_letters_mandatory`
    - `m10a_kit_creator_letters_mandatory`
    - `m10a_kit_no_creator_refused`
    - `m10a_kit_role_grammar`
    - `m10a_kit_vec_card_length`
    - `m10a_kit_vec_heir_older2400_passes`
    - `m10a_kit_vec_hot_branch_after1300000`
    - `m10a_kit_vec_or_i_older5000`
    - `m10a_kit_vec_owner_heir_hot_every_seat`
    - `m10a_kit_vec_r21i3_hot_kit`
    - `m10a_kit_vec_roles_basic`
    - `m10a_kitnote_placement_order`
    - `m10a_kits_refusal_vectors_replay`
- `m10a_seeds` (1)
    - `m10a_corpus_committed`
- `m11_address` (1)
    - `m11_address_compromised_row_paths`
- `m11_decode` (1)
    - `m11_decode_output_fields`
- `m11_golden` (4)
    - `m11_golden_address`
    - `m11_golden_current`
    - `m11_golden_decode_units`
    - `m11_golden_member`
- `m12_golden` (3)
    - `m12_golden_export_oh_history`
    - `m12_golden_export_oh_plates`
    - `m12_golden_export_r21_seeds`
- `m13a_create_close` (1)
    - `m13a_create_print_closing_checklist`
- `m13a_create_core` (2)
    - `m13a_create_flag_delta_blocks`
    - `m13a_create_preset_default_delta`
- `m13a_create_guard` (5)
    - `m13a_create_flag_accept_anchor`
    - `m13a_create_flag_accept_deadline`
    - `m13a_create_flag_far_slot`
    - `m13a_create_preset_menu_privacy`
    - `m13a_create_suggest_delta_default`
- `m13a_create_kits` (2)
    - `m13a_create_flag_role`
    - `m13a_create_kitnote_placement_creator_lines`
- `m13a_fold_r5` (8)
    - `m13a_fold_r5_block_table_not_masked`
    - `m13a_fold_r5_decaying_units_unchanged`
    - `m13a_fold_r5_golden_create_unchanged`
    - `m13a_fold_r5_nums_template_unchanged`
    - `m13a_fold_r5_older12_template_unchanged`
    - `m13a_fold_r5_role_beside_phrase_word`
    - `m13a_fold_r5_stress_template_unchanged`
    - `m13a_fold_r5_word1_block_line_kept`
- `m13b_upgrade_guard` (2)
    - `m13b_upgrade_flag_accept_anchor`
    - `m13b_upgrade_flag_delta`
- `m15_offline` (1)
    - `m15_offline_presets_and_q13`
- `m1_cli` (1)
    - `corpus_drift_gate`
- `m9_cost` (1)
    - `m9_corpus_committed`
- `m9_guard` (14)
    - `m9_guard_dates_9min`
    - `m9_guard_delta_duration`
    - `m9_guard_far_lock_prints`
    - `m9_guard_lockup`
    - `m9_guard_min_delta`
    - `m9_guard_open_verdict_every_row`
    - `m9_guard_ownwallet_open_refused`
    - `m9_guard_readings_prints`
    - `m9_guard_reorder`
    - `m9_guard_set_end`
    - `m9_guard_set_end_override_print`
    - `m9_guard_set_end_warn`
    - `m9_guard_unengraved_text`
    - `m9_guard_vec_ownwallet_narrow_interval`
- `p13s_items` (1)
    - `p13s_at53_after_move_runs`
- `pe_items` (1)
    - `pe_create_height_table_output_unchanged`
- `pr31_heir_cards` (3)
    - `pr31_create_checklist_heir_lines`
    - `pr31_create_default_heir_kit_sealed`
    - `pr31_create_executor_heir_kit`
- `pr31_seatkey` (1)
    - `pr31_kits_heir_card_modes_order`
- `pr32_guard_horizon` (3)
    - `pr32_create_capped_line_and_range`
    - `pr32_guard_capped_sweep_line_and_range`
    - `pr32_guard_marked_open_full_range`
- `pr34_journeys_r4` (1)
    - `pr34_remint_note_upgrade_variant`
- `pr41_build` (1)
    - `pr41_placeholder_unengraved_cosigner`
- `pr43_journeys_r5` (5)
    - `pr43_bag_label_export_step`
    - `pr43_executor_line_export`
    - `pr43_remint_heir_card_modes`
    - `pr43_seat_lines_placeholder_quoted`
    - `pr43_upgrade_bag_label_names_md1`
- `pr49_build` (1)
    - `pr49_far_lock_refusal_leads_with_far_path`
- `w14s1_cli` (6)
    - `w14s1_at21_per_value`
    - `w14s1_at28_per_root`
    - `w14s1_at28_root_off_card_not_named`
    - `w14s1_at47_line10_root_letters`
    - `w14s1_root_rehearsal_line_names_letters`
    - `w14s1_successor_rehearsal_line_per_root`

## c alone (0)

(none)

## Probe c3 (full rule, refused)

Totals: 4336 run, 4312 passed, 24 failed, 34 skipped. Rule (as briefed): for each shape none of whose seats the creator role holds, S(creator) = the creator-held seats plus every root-made seat that is not the hot seat; the shape's slot-0 paths at its first receivable epoch (epoch 0 when none) are `ev.member_paths(e, 0)` mapped to card seats; no path with every key in S(creator) prints `mr: W14S2 creator-free refuge <k>` and exits 1.

- `fj1_add` (5)
    - `fj1_add_eight_shapes_refused`
    - `fj1_add_hot_and_bundle_flags_usage`
    - `fj1_add_makes_addendum`
    - `fj1_add_parent_is_addendum_then_runs`
    - `fj1_add_sibling_exemption`
- `fj1_kits` (2)
    - `fj1_kit_addendum_check_line_names_parent`
    - `fj1_kit_at53_sheet_values_confirm_without_fingerprints`
- `fj1_read` (10)
    - `fj1_at11_unused_parent_seat_seed`
    - `fj1_chain_contiguity_gap_refused_then_runs`
    - `fj1_chain_contiguity_overlap_refused`
    - `fj1_chain_contiguity_warned_in_recovery_verbs`
    - `fj1_chain_room_is_the_chains`
    - `fj1_child_check_chain_checks_first`
    - `fj1_child_flag_card`
    - `fj1_decode_link_line_addendum`
    - `fj1_stub_at10_card_not_parent`
    - `fj1_x2_unused_parent_seats_need_no_key`
- `fj1_succ` (2)
    - `fj1_succ_contiguity_by_kind`
    - `fj1_succ_overlap_with_new_seats_refused`
- `fj3_at47` (1)
    - `fj3_at47_check3_form`
- `fj3_los` (3)
    - `fj3_chain_warnings`
    - `fj3_flag_card_one_value`
    - `fj3_refuse_steps_order`
- `p13s_items` (1)
    - `p13s_at53_after_move_runs`

In c3 but not in c2 (0):

(none)

In c2 but not in c3 (0):

(none)

## Probe t2 (stage 2's changed texts only)

Totals: 4336 run, 4314 passed, 22 failed, 34 skipped. Sites: the brief's eleven items (the unknown-role reason in both forms; RoleLettersMandatory for `creator` only; NoCreator; the no-role refusal; the duplicate `--role` refusal; the `--role`, `--heir-card`, `--template-preset` and `--shapes` help of `create` and the first two of `upgrade`; the three `heir_card_modes` refusals; the re-mint item; a move's step (2) "(an executor's or a helper's)"; T6's no-role form in `error.rs:444`; the `--shapes` block-key list). Not marked: the closing checklist, the bag label, the executor note, AT52, AT28, the rehearsal lines, AT29, AT21, the helper trailing-colon text, and `chain_text.rs:1912` (AT21's own "a root makes only the creator's and the heirs' seeds").

- `fi6_create_root` (1)
    - `fi_create_root_t6_no_role_form`
- `fj1_guard` (1)
    - `fj1_first_card_outputs_gain_only_j1_lines`
- `fj2_guard` (1)
    - `fj2_root_outputs_gain_only_j2_lines`
- `fj3_kits` (2)
    - `fj3_kit_at72`
    - `fj3_kit_outputs_gain_only_j3_lines`
- `jf8_pr64` (1)
    - `jf8_pr64_11_the_sibling_move_step_2_takes_the_kit_values`
- `jf_items` (1)
    - `jf9_verify_commands_name_card`
- `m10a_kits` (4)
    - `m10a_kit_creator_letters_mandatory`
    - `m10a_kit_no_creator_refused`
    - `m10a_kit_role_grammar`
    - `m10a_kits_refusal_vectors_replay`
- `m10a_seeds` (1)
    - `m10a_corpus_committed`
- `m13a_create_kits` (1)
    - `m13a_create_flag_role`
- `m13a_create_sibling` (2)
    - `m13a_create_print_order_of_move`
    - `pr42_sibling_order_step2_bare`
- `m1_cli` (1)
    - `corpus_drift_gate`
- `p13s_items` (3)
    - `p13s_move_step2_cosigner_runs`
    - `p13s_move_step2_helper_runs`
    - `p13s_move_step2_text`
- `pr31_seatkey` (1)
    - `pr31_kits_heir_card_modes_order`
- `pr34_journeys_r4` (1)
    - `pr34_remint_note_upgrade_variant`
- `pr43_journeys_r5` (1)
    - `pr43_remint_heir_card_modes`

t but not t2 (66):

- `fi7_kits` (2)
    - `fi_kits_named_lines_identical_with_and_without_passphrase`
    - `fi_kits_root_rehearsal_line`
- `fi8_checklist` (1)
    - `fi_checklist_non_root_lines_unchanged`
- `fj2_root` (12)
    - `fj2_at21_cosigner_seat_ordinary`
    - `fj2_at21_eight_shapes`
    - `fj2_at21_hot_parent_root_made`
    - `fj2_at21_no_live_root_seat`
    - `fj2_at21_no_room_slots`
    - `fj2_at21_option1_runs`
    - `fj2_at21_text`
    - `fj2_at21_without_root_letters`
    - `fj2_at22_privacy_replacement_runs`
    - `fj2_flag_root_letters_values`
    - `fj2_flag_root_with_later_card`
    - `fj2_root_letters_no_seat`
- `fj2_t21` (8)
    - `fj2_t21_at28_addendum`
    - `fj2_t21_at28_privacy_only`
    - `fj2_t21_at28_successor_runs`
    - `fj2_t21_at29_privacy_replacement`
    - `fj2_t21_at29_text`
    - `fj2_t21_rehearsal_line_successor`
    - `fj2_t21_two_roots`
    - `fj2_t21_unused_root_plate`
- `fj3_at47` (1)
    - `fj3_at47_part1b_without_root`
- `fj3_kits` (6)
    - `fj3_kit_at52_at73`
    - `fj3_kit_at52_creator_named`
    - `fj3_kit_at52_heir_list`
    - `fj3_kit_at52_no_heir`
    - `fj3_kit_at72_upgrade`
    - `fj3_kit_at73_every_kit`
- `gs_items` (1)
    - `gs_create_height31_output_unchanged`
- `jf6_items` (1)
    - `jf6_r1_m3_nofp_create_gate_accepts_reads`
- `jf8_pr64` (4)
    - `jf8_pr64_11_a_cosigners_checklist_line_followed_literally_passes_with_the_values`
    - `jf8_pr64_11_checklist_line_on_a_card_with_fingerprints_has_no_record`
    - `jf8_pr64_11_checklist_line_on_a_no_fingerprints_card_with_kit_values_has_no_record`
    - `jf8_pr64_11_checklist_line_prints_the_record_where_nothing_else_confirms`
- `jf_items` (1)
    - `jf9_unengraved_verify_lines_name_card`
- `m10a_kits` (4)
    - `m10a_hot_vec_no_cold_owner_key`
    - `m10a_kit_cosigner_letters_mandatory`
    - `m10a_kit_vec_card_length`
    - `m10a_kitnote_placement_order`
- `m13a_create_close` (1)
    - `m13a_create_print_closing_checklist`
- `m13a_fold_r5` (8)
    - `m13a_fold_r5_block_table_not_masked`
    - `m13a_fold_r5_decaying_units_unchanged`
    - `m13a_fold_r5_golden_create_unchanged`
    - `m13a_fold_r5_nums_template_unchanged`
    - `m13a_fold_r5_older12_template_unchanged`
    - `m13a_fold_r5_role_beside_phrase_word`
    - `m13a_fold_r5_stress_template_unchanged`
    - `m13a_fold_r5_word1_block_line_kept`
- `m9_guard` (1)
    - `m9_guard_unengraved_text`
- `pe_items` (1)
    - `pe_create_height_table_output_unchanged`
- `pr31_heir_cards` (3)
    - `pr31_create_checklist_heir_lines`
    - `pr31_create_default_heir_kit_sealed`
    - `pr31_create_executor_heir_kit`
- `pr41_build` (1)
    - `pr41_placeholder_unengraved_cosigner`
- `pr43_journeys_r5` (4)
    - `pr43_bag_label_export_step`
    - `pr43_executor_line_export`
    - `pr43_seat_lines_placeholder_quoted`
    - `pr43_upgrade_bag_label_names_md1`
- `w14s1_cli` (6)
    - `w14s1_at21_per_value`
    - `w14s1_at28_per_root`
    - `w14s1_at28_root_off_card_not_named`
    - `w14s1_at47_line10_root_letters`
    - `w14s1_root_rehearsal_line_names_letters`
    - `w14s1_successor_rehearsal_line_per_root`

t2 but not t (8):

- `fi6_create_root` (1)
    - `fi_create_root_t6_no_role_form`
- `jf8_pr64` (1)
    - `jf8_pr64_11_the_sibling_move_step_2_takes_the_kit_values`
- `jf_items` (1)
    - `jf9_verify_commands_name_card`
- `m13a_create_sibling` (2)
    - `m13a_create_print_order_of_move`
    - `pr42_sibling_order_step2_bare`
- `p13s_items` (3)
    - `p13s_move_step2_cosigner_runs`
    - `p13s_move_step2_helper_runs`
    - `p13s_move_step2_text`

### Union of d, b, k, t2 and c2 (not t): 148 distinct

- `api` (2)
    - `api_create_owner_heir`
    - `api_export_owner_heir`
- `api_parity` (3)
    - `api_parity_create_hot_child`
    - `api_parity_create_owner_heir`
    - `api_parity_export_restore`
- `b1_items` (1)
    - `b1_address_shape_summary_member_values`
- `fi1_cards` (3)
    - `fi_card_create_epoch1_chain_moves_by_room`
    - `fi_card_epoch0_addresses_unchanged`
    - `fi_card_sibling_and_history_one_shape_output_unchanged`
- `fi6_create_root` (1)
    - `fi_create_root_t6_no_role_form`
- `fj1_add` (5)
    - `fj1_add_eight_shapes_refused`
    - `fj1_add_hot_and_bundle_flags_usage`
    - `fj1_add_makes_addendum`
    - `fj1_add_parent_is_addendum_then_runs`
    - `fj1_add_sibling_exemption`
- `fj1_guard` (2)
    - `fj1_first_card_bytes_unchanged`
    - `fj1_first_card_outputs_gain_only_j1_lines`
- `fj1_kits` (2)
    - `fj1_kit_addendum_check_line_names_parent`
    - `fj1_kit_at53_sheet_values_confirm_without_fingerprints`
- `fj1_read` (10)
    - `fj1_at11_unused_parent_seat_seed`
    - `fj1_chain_contiguity_gap_refused_then_runs`
    - `fj1_chain_contiguity_overlap_refused`
    - `fj1_chain_contiguity_warned_in_recovery_verbs`
    - `fj1_chain_room_is_the_chains`
    - `fj1_child_check_chain_checks_first`
    - `fj1_child_flag_card`
    - `fj1_decode_link_line_addendum`
    - `fj1_stub_at10_card_not_parent`
    - `fj1_x2_unused_parent_seats_need_no_key`
- `fj1_succ` (2)
    - `fj1_succ_contiguity_by_kind`
    - `fj1_succ_overlap_with_new_seats_refused`
- `fj2_guard` (1)
    - `fj2_root_outputs_gain_only_j2_lines`
- `fj2_t21` (4)
    - `fj2_t21_at28_privacy_only`
    - `fj2_t21_rehearsal_line_successor`
    - `fj2_t21_two_roots`
    - `fj2_t21_unused_root_plate`
- `fj3_at47` (9)
    - `fj3_at47_check3_form`
    - `fj3_at48_older_epoch_once`
    - `fj3_at48_time_and_both_forms`
    - `fj3_od_at43_compromised_older_epoch`
    - `fj3_od_at43_older_epoch_above_e_s`
    - `fj3_od_at43_reads_e_s`
    - `fj3_od_at48_reads_e_s`
    - `fj3_od_e_s_past_slot_end`
    - `fj3_om_at43_not_compromised_older_epoch`
- `fj3_kits` (9)
    - `fj3_kit_at52_at73`
    - `fj3_kit_at52_creator_named`
    - `fj3_kit_at52_heir_list`
    - `fj3_kit_at52_no_heir`
    - `fj3_kit_at72`
    - `fj3_kit_at72_later_card_room0`
    - `fj3_kit_at72_upgrade`
    - `fj3_kit_at73_every_kit`
    - `fj3_kit_outputs_gain_only_j3_lines`
- `fj3_los` (4)
    - `fj3_chain_warnings`
    - `fj3_destroyed_at43_time_forms`
    - `fj3_flag_card_one_value`
    - `fj3_refuse_steps_order`
- `fj3_member` (5)
    - `fj3_address_renumbered_guard_texts`
    - `fj3_address_renumbered_member_lines`
    - `fj3_create_addendum_shape0_lines`
    - `fj3_member_renumbered_guard_texts`
    - `fj3_member_renumbered_member_lines`
- `fx_export_epoch_axis` (2)
    - `fx_export_history_advice_names_a_shape_without_axis`
    - `fx_export_mixed_card_default_scan_reaches_later_shape_epochs`
- `gs_items` (2)
    - `gs_create_height31_output_unchanged`
    - `gs_decode_marked_card_output_unchanged`
- `jf3_items` (2)
    - `jf3_nit_far_heights_are_not_dated`
    - `jf3_r1_kit_note_reorder_only_warns_until_it_has_changed_at_the_tip`
- `jf8_pr64` (1)
    - `jf8_pr64_11_the_sibling_move_step_2_takes_the_kit_values`
- `jf_items` (1)
    - `jf9_verify_commands_name_card`
- `m10a_kits` (17)
    - `m10a_c1_vec_creator_ABH`
    - `m10a_c1_vec_creator_only_2of3`
    - `m10a_c1_vec_partial_keyed`
    - `m10a_hot_vec_no_cold_owner_key`
    - `m10a_hot_vec_parent_own_letter`
    - `m10a_kit_creator_letters_mandatory`
    - `m10a_kit_no_creator_refused`
    - `m10a_kit_role_grammar`
    - `m10a_kit_vec_card_length`
    - `m10a_kit_vec_heir_older2400_passes`
    - `m10a_kit_vec_hot_branch_after1300000`
    - `m10a_kit_vec_or_i_older5000`
    - `m10a_kit_vec_owner_heir_hot_every_seat`
    - `m10a_kit_vec_r21i3_hot_kit`
    - `m10a_kit_vec_roles_basic`
    - `m10a_kitnote_placement_order`
    - `m10a_kits_refusal_vectors_replay`
- `m10a_seeds` (1)
    - `m10a_corpus_committed`
- `m11_address` (1)
    - `m11_address_compromised_row_paths`
- `m11_decode` (1)
    - `m11_decode_output_fields`
- `m11_golden` (4)
    - `m11_golden_address`
    - `m11_golden_current`
    - `m11_golden_decode_units`
    - `m11_golden_member`
- `m12_golden` (3)
    - `m12_golden_export_oh_history`
    - `m12_golden_export_oh_plates`
    - `m12_golden_export_r21_seeds`
- `m13a_create_core` (2)
    - `m13a_create_flag_delta_blocks`
    - `m13a_create_preset_default_delta`
- `m13a_create_guard` (5)
    - `m13a_create_flag_accept_anchor`
    - `m13a_create_flag_accept_deadline`
    - `m13a_create_flag_far_slot`
    - `m13a_create_preset_menu_privacy`
    - `m13a_create_suggest_delta_default`
- `m13a_create_kits` (2)
    - `m13a_create_flag_role`
    - `m13a_create_kitnote_placement_creator_lines`
- `m13a_create_sibling` (2)
    - `m13a_create_print_order_of_move`
    - `pr42_sibling_order_step2_bare`
- `m13a_fold_r5` (8)
    - `m13a_fold_r5_block_table_not_masked`
    - `m13a_fold_r5_decaying_units_unchanged`
    - `m13a_fold_r5_golden_create_unchanged`
    - `m13a_fold_r5_nums_template_unchanged`
    - `m13a_fold_r5_older12_template_unchanged`
    - `m13a_fold_r5_role_beside_phrase_word`
    - `m13a_fold_r5_stress_template_unchanged`
    - `m13a_fold_r5_word1_block_line_kept`
- `m13b_upgrade_guard` (2)
    - `m13b_upgrade_flag_accept_anchor`
    - `m13b_upgrade_flag_delta`
- `m15_offline` (1)
    - `m15_offline_presets_and_q13`
- `m1_cli` (1)
    - `corpus_drift_gate`
- `m9_cost` (1)
    - `m9_corpus_committed`
- `m9_guard` (13)
    - `m9_guard_dates_9min`
    - `m9_guard_delta_duration`
    - `m9_guard_far_lock_prints`
    - `m9_guard_lockup`
    - `m9_guard_min_delta`
    - `m9_guard_open_verdict_every_row`
    - `m9_guard_ownwallet_open_refused`
    - `m9_guard_readings_prints`
    - `m9_guard_reorder`
    - `m9_guard_set_end`
    - `m9_guard_set_end_override_print`
    - `m9_guard_set_end_warn`
    - `m9_guard_vec_ownwallet_narrow_interval`
- `p13s_items` (4)
    - `p13s_at53_after_move_runs`
    - `p13s_move_step2_cosigner_runs`
    - `p13s_move_step2_helper_runs`
    - `p13s_move_step2_text`
- `pe_items` (1)
    - `pe_create_height_table_output_unchanged`
- `pr31_seatkey` (1)
    - `pr31_kits_heir_card_modes_order`
- `pr32_guard_horizon` (3)
    - `pr32_create_capped_line_and_range`
    - `pr32_guard_capped_sweep_line_and_range`
    - `pr32_guard_marked_open_full_range`
- `pr34_journeys_r4` (1)
    - `pr34_remint_note_upgrade_variant`
- `pr43_journeys_r5` (1)
    - `pr43_remint_heir_card_modes`
- `pr49_build` (1)
    - `pr49_far_lock_refusal_leads_with_far_path`
- `w14s1_cli` (1)
    - `w14s1_successor_rehearsal_line_per_root`

## Probe b: inventory of marked sites

File:line are in the unpatched tree at `dd7cf5c7`. "Marked" = `~band` appended to the date (or to Δ's day figure). The examples are printed lines of the unpatched suite (a snapshot or a test string).

| file:line | what it prints / form before | example of a printed line (where) |
|---|---|---|
| `crates/mr-codec/src/tip.rs:334` `height_date` | `YYYY-MM-DD` (or `after the year 9999`) of a height at 9 min/block from the tip. Every `height_date` caller takes it: `height_when` (`describe.rs`, `current.rs:383,443`), `handout.rs:357,1329`, `kits.rs:4478,4918`, `upgrade.rs:773` (`sweep_00`), `guard.rs:2433,2530,2591` | `deadline height 1,260,000 (≈ 2034-08-28)` (`crates/mr-cli/tests/snapshots/cli_tests__m11_golden__member_oh_policy.snap`); `path 2: B after 2034-08-28` (`crates/mr-cli/tests/m11_address.rs:316`) |
| `crates/mr-codec/src/guard.rs:3310` `axis_date`, `Axis::Height` branch | date of a point on a height axis; callers `axis_value` (`guard.rs:3318`), `guard.rs:1761,2175,3780,3814`, `handout.rs:460,578`. The `Axis::Time` branch is not marked | `slot 0: the @0 path opens at height 1,001,000 (≈ 2030-03-23) for a deposit at the tip: each UTXO's confirmation + 1,000 blocks` (`crates/mr-cli/tests/snapshots/m13a_fold_r5__older12_create.txt:16`) |
| `crates/mr-codec/src/guard.rs:1102-1107` `earliest_deadline_date` | the date in "(slot 0's earliest deadline there about <date>)"; marked only when the earliest deadline is a height | `...checked each row to epoch 18 (slot 0's earliest deadline there about 2044-06-02); ...` (`crates/mr-codec/tests/pr32_guard_horizon.rs:68`) |
| `crates/mr-codec/src/guard.rs:2662` `delta_duration`, the `delta_height` figure | `1 epoch ≈ N.n days` (the `delta_time` figure is not marked) | `1 epoch ≈ 328.5 days` (`crates/mr-cli/tests/snapshots/cli_tests__m11_golden__decode_oh_shift.snap:10`) |
| `crates/mr-codec/src/kits.rs:2700,2719-2720` (hot-child kit note) | "at slot 0 from <date> for a deposit at tip …": the date of the latest absolute lock, marked only when it came from a height (`abs_h == Some(a)`) | `this kit's hot child spends the hot path at slot 0 from <date> for a deposit at tip 1,250,000 (every deposit to this epoch's slot 0 from then), and the cheap hot wallet today` (`crates/mr-codec/tests/m10a_kits.rs:2533`; `<date>` is `height_date(1_260_000, tip)` there) |
| `crates/mr-codec/src/app/create.rs:3958` | the preset's Δ line, `~band` after "from the preset" (its duration also goes through `delta_duration`, so the line carries two markers) | `Δ = 65,536 blocks ≈ 409.6 days at 9 minutes per block, from the preset` (`crates/mr-cli/tests/snapshots/m13a_fold_r5__3of5_create.txt:9`) |

Searched and NOT marked, by the brief's rule: every `tip::format_date` / `format_date_i128` whose argument is a unix time (time locks: `describe.rs:575,623`, `export.rs:952`, `guard.rs:2238,2450,2467,2474,2541,2600`, `handout.rs:1741`, `lost_text.rs:257,532,833`, `current.rs:384,444`, `upgrade.rs:779`, `kits.rs:4482,4919`, `app/export.rs:1869`), the tip's own date (`tip.rs:96 tip_line`, `tip.rs:243,251` anchor lines, `error.rs:4297-4298`, `lost_or_stolen/verdict.rs:310`), and durations that are not Δ's (`days_text` of a block count at `handout.rs:589,1333`, `describe.rs:585`, `current.rs:218,502`, `guard.rs:3352 wait_text`, `years_text`).

## Probe d: lines holding 65,536 left unchanged

`grep -rn '65,536\|65536\|65_536' crates/*/src` on the patched d clone (all that remain):

- `crates/mr-codec/src/corpus_m5.rs:291,292,297,451,453,455,465,467,469`: the vector generator's own `to-wait`/`to-deadline` arguments (a payload operand of 65,536, not Δ).
- `crates/mr-codec/src/corpus_m6.rs:666`: `set_older(&keyless(OLDER_HEIR), 65_536 + 144)`, a generator input.
- `crates/mr-codec/src/corpus_m10a.rs:3227`: `c.delta_height = Some(65_536)`, a generator input (the card it builds carries 65,536 whatever the suggestion is).
- `crates/mr-codec/src/guard.rs:65` and `crates/mr-codec/src/app/create/policy.rs:238`: doc comments quoting the spec ("suggest 65,536 blocks"); they print nothing.

Changed by d (`git diff --stat`: 5 files, 6 lines): `guard.rs` (both constants), `app/create/policy.rs:241`, `crates/mr-cli/src/create.rs:119` and `crates/mr-codec/src/app/request.rs:68` (`--delta-blocks` help), `app/create.rs:1291` (`PRESET_PRIVACY`). `crates/mr-cli/src/upgrade.rs:44-46` has no default in its `--delta-blocks` help, so nothing to change. Every preset takes its Δ from `guard::SUGGESTED_DELTA_BLOCKS` (`app/create.rs:2208`, `app/create/chainrun.rs:465`, the "from the preset" line `app/create.rs:3959-3961`), so a preset run without `--delta-blocks` makes a card with Δ = 52,560. `older(65535)` in `PRESET_PRIVACY` (heir 1's lock) is a different number and stays. Neither `39_321_600` nor `39,321,600` appears outside `guard.rs:68-69` and `policy.rs:238,241`.

## Reading the failures

- Three corpus rows (`m1_cli::corpus_drift_gate`, `m9_cost::m9_corpus_committed`, `m10a_seeds::m10a_corpus_committed`) regenerate vectors and compare them with the committed corpus (the first panics "corpus file m9_guard_vec_separator_fixtures.json drifted; rerun `mr vectors --out`" under d); they fail for any probe that changes a text or constant a vector carries (d: gate and m9; b: all three; k and t: gate and m10a; c2: none), so they are real pins, not artefacts. A stage 2 build re-derives the corpus (`mr vectors --out`).
- Probe c fails no test: no existing test compares a run's whole stderr or warning list, so the added warning is invisible to the suite. Probe c2 shows the condition does fire (24 runs in the fold J chain tests), all by `exit(&o, 0)` on a `create` whose new addendum or successor shape no creator seat and no root covers.
- c2 refuses in 24 tests; because it is c's condition narrowed, c fires in at least those runs and in more (a creator-free shape that some root made), none of which a test pins.

## Not covered

A marker probe sees only a test that pins the marked text or value. It cannot see: (1) a test whose expected string is built by calling the marked function (`m10a_kits.rs:1684`, `hot_branch_date`, and the `jf3_items.rs` `height_date` rows compare against the same function or a literal; a probe that changes the function changes both sides of the first kind, so that kind passes; only literal pins fail); (2) a test that changes only once the real refuge block, the real tables, the real band form or the real warning exist: k and c place a marker at a stand-in position and build no content, so a row that counts or orders lines of the real block, or reads the block's own wording, is not in any list; (3) behaviour: probe c's condition is the brief's rule (shapes by `mapping`, creator seats by listed letter or the hot seat via its parent or `hot`, root-made by mask or `--root-letters`), not the spec's final rule, and probe c2's exit has no stage 2 text; (4) a band that changes a computed value or a date's length (a test that parses the date, sorts by it, or checks a column width is blind to a suffix marker but not to the real change); (5) durations other than Δ's, time-lock dates and the tip's date, deliberately unmarked; (6) a text printed in a place the code does not reach in any test (the marker is then inert, which is correct for the list but means the text is unpinned); (7) the `#[ignore]`d rows (34 skipped, the regtest rows included: `scripts/regtest-spend/run.sh` was not run); (8) test data files (`crates/mr-cli/tests/synopses.txt`, committed vectors, snapshots) which a stage 2 build must edit but a probe cannot change; (9) interactions between probes: each ran alone, so a test failing only under two changes together is in neither list. Probe t's help-text markers on `request.rs` print nothing (a struct doc comment) and so cannot fail a test.
