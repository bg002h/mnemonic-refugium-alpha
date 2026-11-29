fold r5: closed 2/2; rows 502 -> 750; allowlist 397 -> 622

# Fold r5 of PR #110 (TRACE runs lint): review r3's C-1, I-1 and N-1, and L1053

Architect and fold author: Opus 5.5, xhigh. Branch `tools/trace-runs-lint`. Two fold commits on `f9fc0bd4`: `e0e21f2b` and `13d3b312`. Part 2 was found after part 1 was pushed (see below). Inputs: `whole-diff-trace-runs-lint-r3.md`. Fold r2's rulings 1-3, decision C and architect r1's B3 rule bind and were not re-decided. Scratch: `/scratch/cache/trace-runs-fold5/` (`logs/`, `tools/`, `gate2/`, `probes2/`, `mut/`). No TRACE row and no test under `crates/` was edited.

**Measured beyond the brief: C-1's class was 183 real rows, not 17.** With review r3's fix applied, 183 more unselected rows had a test that positively pins a printed command, ran nothing, and had no entry, so under B3 each passed wrongly. L1053 is one of them. This fold selects all 183.

## Architect decision: close L1053 with a test signal, not a force-select list
- **Decided.** Definition 1 gains a fourth signal, `test`. A row is selected when a test its Test cell names, or any test-crate function that test reaches through calls, holds a printed command (PINNED) in a string literal or in a `const` text. Two forms count:
  - a backticked command with an argument (`` `mr verify MR1_CARD …` ``);
  - a command that starts the text or a line and either stands alone (`"mr member "`, a prefix that finds a printed line) or comes before an argument that is not a lowercase word (`mr export SAME_ARGUMENTS --next 2`).

  Text does not count when it is a message argument (an assert's message, `panic!`, `expect`), when it is read by a negated `contains`/`starts_with`/`ends_with`, or when it is a program path (`Command::new("bitcoin-cli")`).
- **Why not a force-select list.**
  - L1053 is not one row. The test-side tools (`tools/litpins.py`, `bare_lines.py`, `classify.py`) found 207 unselected rows whose tests pin a printed command. A list would need about 200 hand-judged entries, and it would miss every future row, as the word lists did in r1, r2 and r3.
  - The signal is mechanical, so the header's "no judgement" claim holds.
  - It reads the evidence that RULES' "run what you print" and B3's C/I test name: a test that pins a printed command.
  - It is the smallest checkable mechanism that closes every real row. Each of 14 mutations of its code turns a test red (`logs/mutations-final.txt`).
- **Measured on the head.**
  - Golden files: no insta snapshot, `.txt` golden or JSON baseline backs an unselected row about a printed command. The 27 unselected live rows that name such tests are E47 secrecy rows (L2112, L2339-L2359) and output-invariance guards (L4435, L4806-L4808, L6208, L6389, L6659).
  - Constants: 25 rows pin through a constant, and constants are read. No such constant is a raw string or a `concat!`.
  - Mid-line: an unticked command in mid-line occurs once, in clap's usage synopsis (L4484).
- **Over-selection (fails closed).** 24 rows get an entry they do not owe:
  - 18 absence checks (a `lacks(…)` call, or a loop over words checked absent);
  - 6 test-typed commands (`format!("mk encode …")`, `md inspect …`), which the test runs.

  They are named in the header's Known limits and pinned by fixtures, and FOLLOWUP `trace-runs-lint-known-limit-shapes` (5) lists them by test name.
- **Not built.** The TRACE marker column (review r3 L231) is the right end state. It is filed as the new FOLLOWUP `trace-runs-lint-marker-column`.

**Part 2 (`13d3b312`).**
- **What happened.** Part 1 read the test and its direct callees only, and named "two calls down" a known limit. After the push, a check at any depth found real rows through that shape: 34 export rows whose tests inspect the printed `bitcoin-cli` scan calls via `m12_common::call_blocks`. Under B3 those are C/I, so part 2 closes the limit: the test signal now reads through every call.
- **Program paths.** Part 2 also stops counting a program path as printed text. Without that rule, reading every call would select the m14 regtest rows only because `cli_raw` starts `bin.join("bitcoin-cli")`.
- **Correction.** `e0e21f2b`'s message says "23 RED subtests failed on f9fc0bd4". The measured figure is 14 (`logs/red-final-on-head.txt`).

## C-1 (closed)
- **Changed:** review r3's three `PRINTED_LINE` alternatives, verbatim, and their phrasings added to the header.
- **RED, then GREEN:** `row_phr_runs_span`, `row_phr_names_span` and `row_phr_placeholder_span` in `PrintedLineTests`. Each matches exactly one new alternative and no HINT word, and each fails on f9fc0bd4.
- **Measured:** step 1 alone gives rows 502 -> 521 and allowlist 397 -> 415, the reviewer's figures exactly.

## L1053 (closed by the test signal)
- **RED, then GREEN:** `PinTests` has 20 fixture rows.
  - **Selected:** a literal, a callee, two calls down, a constant, a line start, a newline start and a prefix.
  - **Selected and runs:** a test that pins the command and runs it.
  - **Guards, not selected:** a message, a negated `contains`, a program path, a heading and a bare verb.
  - **Limits, not selected:** a golden file, built text, mid-line (after a continuation too) and a lowercase first argument.
  - **Limits, selected and failing closed:** `.find().is_none()`, `lacks(…)` and a typed command.

  The final test file fails 15 tests on f9fc0bd4's script (11 failures, 4 errors) and 2 on `e0e21f2b`'s.
- **Result:** L1053 (`m13a_create_print_closing_checklist`) is selected, judged PIN, and allowlisted.

## I-1 (closed), with a measured refinement of the reviewer's text
- **Changed:** a `let` closure shadows a function of its name only from the end of its `let` statement to the end of its block. The reviewer's text shadows from the `let`'s start to the end of the function. `_sinks` takes the closure's calls in the same span.
- **Why the refinement:** this is how Rust scopes the name, and the head has both shapes. `zero` and `base` call the function they shadow inside their own body. `hex` and `build` are called again after their block ends.
- **RED, then GREEN:** `ShadowTests` has three fixtures:
  - sh1's shape: red on f9fc0bd4;
  - a call in the closure's own body;
  - a call after the closure's block.

  The last two turn red under the reviewer's exact text (mutation m11d).
- **No verdict changes** on any row with I-1 reverted (`logs/noI1-list.txt`). Probe sh1 exits 1.

## N-1 (closed)
`trace-runs-lint-known-limit-shapes` gains three items:
- (3) the `?` method;
- (4) the unphrased row, narrowed to rows whose test pins the command where the signal does not read;
- (5) the over-selections.

The new FOLLOWUP is `trace-runs-lint-marker-column`.

## Allowlist delta: 397 -> 622 (+225, -0)
Every added entry is a row the head did not select, whose test runs nothing printed (`logs/added-step1.txt`, `added-step2.txt`, `added-step2b.txt`). No verdict changed on any of the head's 502 rows.
- **Step 1 (18):** `jfm_msg_deadline_refusal_names_for_spend`, `jf4_18_create_compromised_names_the_cheap_hot_wallet`, `jf6_s50_1_checklist_step_heir_line_signer_last`, `jf6_s50_7_open_heir_kit_names_verify_then_export`, `jf6_n_j4_n2_seat_lines_file_without_a_line_says_why`, `jf8_d_r1_m1_seat_line_wrong_letter_says_card_or_copy_and_both_followed`, `fj1_proc_help_appends_pages`, `fj2_t21_hot_seat_only_kept`, `fj3_out_at42_forms`, `fj3_out_privacy_only`, `fj3_out_privacy_forms`, `fj3_destroyed_signer_only`, `fj3_at50_source_root_plate`, `fj3_at47_hk_text`, `fj3_at47_hn_text`, `pr43_bag_label_export_step`, `pr41_placeholder_passphrase_holder`, `pr31_create_checklist_heir_lines`.
- **Test signal, genuine (183).** These pin whole command lines, prefixes that locate one, export's printed scan calls, or flag-form references such as `` `ms repair --ms1` ``. All are taken by design. `m10a_seeds_ms1_bip93_refused`, `m10a_record_confirms_only_in_member_address`, `m10a_seat_rule_failure_named`, `m13a_create_print_mint_with_fingerprint`, `m13a_create_print_order_of_move`, `m10a_letter_typed_nofp_refused`, `m13b_upgrade_mints_extra_plates`, `m10a_seat_vec_a0_keyed_card`, `m10a_seat_member_address_all_confirmed`, `m13b_upgrade_print_00_deadlines_sweep`, `m13a_create_print_closing_checklist`, `m9_tip_refusal_anchor_age`, `m13a_create_print_closing_list`, `m13b_upgrade_flag_height`, `m12_export_flag_next`, `m12_export_discovery_hit_print`, `m12_export_tip_group_rule`, `m12_export_history_gap20`, `m12_export_next_target`, `m9_guard_separators_error_display`, `m12_export_history_next_keeps_target`, `m12_export_next_repeated_one_k`, `m12_fold_usage_error_closed_list`, `m13a_fold_zero_fingerprint_warned`, `jf2_create_mk_encode_kit_plate_typed_column`, `jfm_msg_missing_tip_usage_exit_2`, `jf2_s6_mistyped_ms1_checksum_names_next_step`, `jf2_s6_verify_mistyped_ms1_next_step`, `jf2_m3r1_m4_partial_md_command_says_so`, `jf2_r1i1_sendall_line_never_lacks_inputs`, `jf3_3_spend_recipe_destination_texts`, `jf3_ms_tip_source_is_named`, `jf3_mw_tip_gap_beyond_release_age_says_check_flags`, `jf3_nit_mixed_case_ms1_names_the_next_step`, `jf3_nit_repair_points_to_the_sibling_tools`, `jf4_1_spend_line_in_heir_file`, `jf4_1_spend_line_fish_safe`, `jf4_1n1_accept_seed_language_printed_once`, `jf4_18_for_spend_compromised_runbook_names_the_cheap_hot_wallet`, `jf4_nit_j1d_single_key_line_says_seat_on_a_tr_policy`, `jf4_nit_j7n4_an_ms1_with_a_character_missing_is_named`, `jf4_r1_m5_hot_child_ms1_plate_line_names_the_child`, `jf5_8b_remint_note_omits_seed_tied_consents`, `jf5_n_spend_line_seeds_are_in_given_order`, `jf5_q3_seed_given_twice_names_one_given_seed`, `jf6_s50_1_verify_foreign_plate_is_filled_and_passes_but`, `jf6_s50_1_verify_one_untied_seat_closing_singular`, `jf6_s50_1_address_refuses_untied_seat`, `jf6_s50_1_member_refuses_then_passes`, `jf6_s50_1_verify_foreign_record_line_and_note`, `jf6_s50_1_policy_stub_plate_at_unkeyed_seat_is_filled`, `jf6_s50_1_zero_fingerprint_seat_is_filled`, `jf6_s50_1_untied_refusal_prints_seed_lines_and_note`, `jf6_s50_1_vec_r21_i1`, `jf6_s50_1_vec_stranger_seed`, `jf6_s50_1_extra_plate_rehearsal_passes_but`, `jf6_s50_1_fingerprinted_card_has_the_seat_check_step`, `jf4_export_exhaustive_history_imports_1000`, `jf7_i_1_laundered_plate_is_filled_not_confirmed_by_verify`, `jf7_i_1_other_family_plate_with_card_fingerprint_is_untied`, `jf7_i_1_record_with_card_fingerprint_wrong_xpub_is_untied_in_verify`, `jf7_i_1_create_fingerprinted_kit_notes_give_seat_check_values`, `jf7_i_1_upgrade_fingerprinted_keyless_prints_seat_check_values`, `jf7_i_1_create_forged_heir_record_caught_by_checklist`, `jf7_r72_untied_refusal_names_reprint_and_own_seed`, `jf7_r72_checklist_and_verify_ending_give_every_seat_key`, `jf7_n_j1n1_export_spend_line_carries_the_seat_check_values`, `jf7_n_j1n6_tr_single_key_line_names_where_the_map_is`, `jf7_rr_b_i1_sealed_heir_kit_never_sends_the_heir_into_the_bag`, `jf7_rr_b_i1_executor_heir_kit_names_no_plates_it_lacks`, `jf8_pr63_4a_bag_step_route_with_fingerprints`, `jf8_pr63_4a_bag_step_route_without_fingerprints`, `jf8_pr63_9b_recipe_names_the_seeds_as_export_does`, `jf8_pr63_10c_record_run_says_where_the_letter_comes_from`, `jf8_pr64_9_nofp_card_prints_privacy_preserving_at_every_keyed_seat`, `jf8_pr64_9_fps_added_card_takes_the_cards_fingerprints`, `jf8_pr64_2_bag_label_names_the_sheets_values`, `jf8_pr64_2_open_kit_note_names_its_values`, `jf8_pr64_2_executor_lines_name_the_executor_kits_values`, `jf8_pr64_11_checklist_line_on_a_card_with_fingerprints_has_no_record`, `jf8_pr64_11_checklist_line_on_a_no_fingerprints_card_with_kit_values_has_no_record`, `jf8_pr64_11_checklist_line_prints_the_record_where_nothing_else_confirms`, `jf8_pr64_11_passphrase_holders_line_takes_the_kit_values`, `jf8_pr64_11_seat_map_unverified_line_with_fingerprints`, `jf8_pr64_11_the_sibling_move_step_2_takes_the_kit_values`, `jf8_e_pr69_2_zero_seat_line_names_the_record_the_card_declares`, `fi_mr_root_draws_over_three_lines_then_empty_line`, `fi_mr_child_letter_outside_mask_usage`, `fi_mr_child_nothing_to_check_without_fingerprints`, `fi_create_root_has_no_key_tail`, `fi_create_root_zero_replaced_names_root_child`, `fi_create_root_t22_root_form`, `fi_create_root_order_of_the_run`, `fi_kits_j11_line_own_letters_only`, `fi_kits_named_lines_identical_with_and_without_passphrase`, `fi_kits_remint_child_source_and_other_kits_mk1`, `fi_checklist_t20_seeds_placeholder_names_other_seeds`, `fi_checklist_t20_never_leave_a_seed_out`, `fi_checklist_non_root_lines_unchanged`, `fi_checklist_words_prefix_before_typing_lines`, `fi_seed_rehearsal_line_by_kit_mode`, `fi_seed_rehearsal_line_absent_with_only_a_root_plate`, `fi_seed_rehearsal_line_identical_with_and_without_passphrase`, `fj1_add_no_room_refused`, `fj1_add_eight_shapes_refused`, `fj1_add_no_free_letter_refused`, `fj1_hot_no_free_letter_for_new_parent`, `fj1_hot_at80_seatless_no_free_letter`, `fj1_hot_at17_new_child_seated_parent`, `fj1_kit_room_line_at53_at54`, `fj1_kit_upgrade_room_lines`, `fj2_t25_root_without_first_card`, `fj2_t25_two_roots_text`, `fj2_flag_root_letters_values`, `fj2_root_letters_no_seat`, `fj2_at21_without_root_letters`, `fj2_at21_no_fresh_letter`, `fj2_at80_new_root_lacks_hot_parent`, `fj2_proc_later_cards_text`, `fj3_refuse_step2_order`, `fj3_at47_check3_form`, `fx_export_mixed_card_needs_tip`, `pr48_export_p2sh_skip_line_and_heads`, `pr48_export_q10_range_rowcheck_refused`, `pr45_record_prints_and_checklist`, `pr44_export_skip_line_stdout_stderr`, `pr44_export_skip_line_once_with_seatings`, `pr44_export_heir_file_short_skip_line`, `pr43_seat_lines_placeholder_quoted`, `pr43_executor_heir_note_export`, `pr43_executor_line_export`, `pr43_create_compromised_hot_seat_form`, `pr43_create_compromised_cheap_wallet_form`, `pr41_placeholder_unengraved_cosigner`, `pr41_placeholder_typed_letter_device_record`, `pr42_their_kit_plates_bare`, `pr42_accept_unconfirmed_warning_text`, `pr42_sibling_order_step2_bare`, `pr38_create_ms1_restore_note`, `pr38_upgrade_ms1_restore_note`, `pr37_create_order_of_move_kit_lines`, `pr38_create_ms1_restore_note_cosigner_kit`, `pr38_create_ms1_restore_note_hot_child_only_kit`, `pr34_remint_note_upgrade_variant`, `pr34_j7_zero_record_replaced_by_seed`, `pr34_j7_md1_declared_zero_kept`, `pr31_create_executor_heir_kit`, `pr31_create_checklist_passphrase_clause`, `m13a_create_print_coldcard_first_match`, `m12_export_explicit_bindings_accepted`, `m12_export_vec_epochless_cards`, `m12_export_vec_a0_keyed_card`, `m12_export_vec_r21i3_child_seating`, `m12_export_vec_r26m1_seat4_missing`, `m12_export_flag_history`, `m12_export_flag_try_seatings`, `m12_export_discovery_not_in_history`, `m12_export_no_setid_dedupe`, `m12_export_vec_r18m3_old_new_rounds`, `m12_export_main_calls`, `m12_export_probe_calls`, `m12_export_explicit_range`, `m12_export_history_core_import`, `m12_export_heir_file`, `m12_export_vec_exhaustive_counts`, `m12_export_liana_c_ge2`, `m12_export_vec_epoch21_slot0_only`, `m12_export_vec_two_seat_letter_plate_vs_seed`, `m12_export_seatings_property_plates_kept`, `m12_export_heir_file_history_quick_calls`, `m12_export_next_k_bound`, `m12_export_vec_time_axis_card`, `m12_export_entry_target_no_bound`, `m12_export_vec_seed_fills_letter_beside_plate`, `m12_export_count_line_emittable_descriptors`, `m12_export_seatings_property_seed_fill_kept`, `m12_export_vec_tlv_stray_fill_beside_fp_candidate`, `m12_export_try_seatings_seed_in_group_emitted`, `jf3_export_unscanned_card_exit_1`, `fj1_export_at75_and_inactive`, `pr44_export_rowcheck_members_in_no_call`, `pr44_export_target_descriptor_lines`, `pr44_export_skipped_target_beside_account_target`.
- **Test signal, over-selected (24):** listed in FOLLOWUP (5).

## Sample: 24 unselected rows with a backticked `mr ` span (final state, seed 51027, of a pool of 132)
None pins a printed command (`logs/sample24-final.txt`).
- **Text that names a verb bare, or refusal and warning text:** L1096, L1262, L3815, L3817, L4466, L4477, L4686, L4885, L4886, L5658, L6229, L6233, L6257, L6265, L6304 and L10052.
- **Commands the test types itself:** L5729 and L6250; L6277, L6390 and L6883 (clap and flag rows); L6315 (seat-check values); L7079 (export's range lines).
- **Partial advice followed on a typed command:** L6232. Deciding whether such rows are in scope is FOLLOWUP `trace-runs-lint-partial-advice-exact` (1).

## Gate (tree `13d3b312`, each run once, `gate2/`)
- `python3 -I scripts/test_trace_runs_check.py`: exit 0, Ran 57 tests, OK.
- `python3 -I scripts/test_trace_quote_check.py`: exit 0, Ran 22 tests, OK.
- `python3 -I scripts/trace-quote-check.py`: exit 0, "4145 rows with a Quote column: … (189 pieces: 0 new, 189 allowlisted); 0 stale allowlist entries; 0 unparsed".
- `python3 -I scripts/trace-runs-check.py`: exit 0, "750 printed-command rows (130 by their quote, 166 by a run note, 383 by a hint, 464 by their test): 128 run a printed command, 621 run nothing printed, 1 name a test not found; 622 misses: 0 new, 622 allowlisted; 0 stale allowlist entries; 0 unparsed".

## Review r3's probes, on fresh copies of tree `13d3b312` (`tools/port2.sh`, `logs/probe-runs2.txt`)
All 57 probes ran; `tools/expect2.py` reports 0 mismatches.
- **dgap1, dgap2, sh1: exit 1**, as required. They print `NEW: TRACE L11147 m11_verify_wrong_network_hint: runs nothing printed` and `NEW: TRACE L11139 m11_address_migrating_current_canonical_strings: runs nothing printed`.
- **Exit 1, as r3 recorded:** r1/r2 a1-a3, b1-b2, c1-c2, d1', d2-d4, f1-f2; r2 f2b, a4b, a5b, p_rt; p3 a1, a2, b1, b2, c1, c2, d1, d2, sh_ctl, sh_fix and sh_fix2.
- **Exit 2:** e1 and e2.
- **Exit 0, as r3 recorded:** e3, r2 a4, a5, and p3 shadow, shadow_ctl, shadow_fixed.

## STOPs
None.
