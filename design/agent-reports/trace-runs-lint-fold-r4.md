fold r4: closed 2/2; rows 423 -> 502; allowlist 324 -> 397

# Fold r4 of PR #110 (TRACE runs lint): review r2's C-1 and I-1

Author: Opus, xhigh. Branch `tools/trace-runs-lint`. Fold commit `abd68af8` (tree `6c6961a6`, the exact tree gated and probed) on `714c098e`. Inputs: `whole-diff-trace-runs-lint-r2.md`; fold r2's rulings 1-3 and the S3 decision C were not re-decided. Scratch: `/scratch/cache/trace-runs-fold4/` (`head-list.txt`, `fix-list.txt`, `added.txt`, `gate/`, `probes/`, `tools/`). No TRACE row and no test under `crates/` was edited.

## C-1 (closed): definition 1 missed other house phrasings
- **Changed:** review r2's measured text, unchanged (diffed against `probes/x_selE`): `PRINTED_LINE` after `FLAG`; the `elif` after the hint `if` in `select()`; `RUN_NOTE` gains `followed (?:so|with|at)\b`.
- **Header:** the claim "Definition 1 over-selects rather than miss" is replaced. Definition 1 now says it selects by word lists. The run-note and hint text lists the new phrasings. Selection by word list is named as a known limit that can pass a row wrongly.
- **RED, then GREEN:** `PrintedLineTests` holds 12 fixture rows, one per phrasing: reruns, offered, ready, runnable, "`…` line", "run `", "with `mr", "from `mr", the colon-in-span form, and "followed so", "followed with", "followed at". Each row has its own pin-only test.
  - Each row matches exactly one alternative (`tools/alts.py`).
  - On `714c098e`, all 12 subtests fail (not selected). After the fix each is selected by its one signal and missed as "runs nothing printed".
- **Pin:** `row_limit_unphrased_printed_line` ("names one `mr verify …` per seed") stays unselected.
- **Rows:** all 14 rows the review names are now selected, and each is PIN.

## I-1 (closed): RETTYPED missed calls the resolver drops
- **Changed:** review r2's measured text, unchanged (diffed against `fix/trace-runs-check.py`): `UNRESOLVED` after `MESSAGE`, and the loop at the end of `_typed_at`.
- **Header:** the RETTYPED sentence now says that an unresolved `Type::f(…)`, or a method on a call's result or an index, counts when a RETTYPED function has that name and argument count.
- **RED, then GREEN:** three fixtures in `PartialAdviceTests`, all in `test_a_typed_command_from_a_call_the_resolver_leaves_out_is_typed`:
  - `row_rerun_chained_base_printed_flag`: `Cr::new("CARD").with(…).args()`;
  - `row_rerun_path_called_base_printed_flag`: `c13::Cr::args(&c)`;
  - `row_remint_rebuilt_base_printed_record`: L5299's no-op refactor (probe a4), the printed record put in by index.
  
  All 3 subtests fail on `714c098e` (the lint judged them runs) and pass after the fix.
- **Effect on the real rows:** the fix changes no verdict on the 423 rows head selects.

## M-1, M-2, N-1: not fixed
They are filed as FOLLOWUP `trace-runs-lint-r2-deferred-minors` (deferred-minor, owning phase none), which quotes each one-line finding. N-1 is listed as the coordinator's at merge. The PR description should now say: 502 rows, 105 run, 397 entries.

## Allowlist delta (`--write-allowlist`)
- **Counts:** 324 -> 397, with 73 added and 0 removed. Rows go 423 -> 502 (+79: 6 run, 73 PIN, 0 not found). These are exactly the review's measured counts, so there is no difference to explain.
- **Checks** (`tools/cmp.py`, comparing head's `--list` with the fix's):
  - every added entry is a row head did not select (the old `select()` gives nothing for it);
  - every added row is judged PIN;
  - no row head selected was added;
  - no old row changed verdict. 30 old rows only gained a "hint" or "run note" label.
- **The 6 new rows that run:** L5435, L5439, L5447, L5449, L5465 (run note) and L5944 (hint).
- **How the 73 added tests run:** 62 reach a run that is typed or untainted; 11 reach no run (`tools/added_kind.py`).
- **Added entries:** L295 `m13a_create_print_non_english_plate_check`, L546 `m13a_create_print_role_table`, L766 `m13a_create_print_extra_plate_verify_per_seed`, L1512 `m14_regtest_i1_step1_current_slot_s`, L1616 `m11_member_policy_signer_exact_xpubs`, L1675 `m10a_seat_for_spend_fingerprint_differs_display_only`, L2029 `m13a_create_kitnote_placement_creator_lines`, L2312 `m13a_fold_r4_guard_every_verb`, L2347 `m13a_fold_r5_flag_value_positional_form`, L3293 `jf14_create_records_line_names_verbs`, L3565 `jf2_6_create_seed_no_letter_named`, L3573 `jf2_16_verify_line_for_every_seed`, L3588 `jf2_10_slots_arity_names_file_line`, L3616 `jf2_s2_member_md1_prints_runnable_md_command`, L3699 `jf2_r1m3_recipe_rerun_carries_consent_flags`, L3702 `jf2_r2m1_recipe_rerun_carries_seed_language`, L3803 `jf3_1_mk_grouped_plate_accepted`, L3828 `jf3_4_upgrade_keys_line_passes_verify`, L3856 `jf3_mj_record_not_a_key_remedy_mints_plate`, L3889 `jf3_my_epoch0_invalid_names_lock_value_bound_and_line`, L3944 `jf3_r1_upgrade_remint_line_follows_the_keys_that_prove_plates`, L3993 `jf4_1_spend_line_on_stdout`, L4052 `jf4_22_deadline_refusal_names_mr_current`, L4062 `jf4_nit_j1h_kits_print_an_ms_encode_line_for_the_ms1_plates`, L4151 `jf5_13_open_row_refusal_names_no_current_line`, L4189 `jf5_q3r1_m6_member_open_row_refusal_names_no_current_line`, L4283 `jf6_s50_1_verify_seed_lines_end_with_the_seat_check`, L4326 `jf6_s50_13a_bag_step_for_a_broken_or_lost_bag`, L4327 `jf6_s50_13b_executor_holds_the_only_plate`, L4353 `jf6_s50r1_r3_executor_only_two_seats_one_line_each_then_the_note`, L4382 `jf7_r7_12_a_record_off_every_seat_path_gets_no_mint_line`, L4386 `jf7_r7_16_no_fingerprint_cosigner_kit_names_the_device_record`, L4391 `jf7_r7_r1_8_an_offered_record_is_never_confirmed_by_fingerprint_alone`, L4453 `jf6_r6_11_ended_slot_refusal_names_no_current_line`, L4468 `jf6_n_j4_n1_for_spend_unchecked_seed_gets_the_address_style_warning`, L4756 `jf7_rr_a_m1_missing_seat_mint_line_says_compare_first`, L4760 `jf7_rr2_m1_wrong_seed_refusal_offers_the_mint_line_only_after_the_comparison`, L4912 `jf8_a_r2_seat_map_refusal_names_both_numberings_and_both_causes`, L4914 `jf8_a_r2_remint_note_names_the_digest_check`, L5162 `jf8_c_r1_i1_one_line_for_two_kits_says_when_to_leave_keys_out`, L5215 `jf8_d_r8_8_record_refusal_names_every_verb_and_the_compare_clause`, L5216 `jf8_d_r8_8_record_offer_on_a_no_fingerprints_card_mints_privacy_preserving`, L5217 `jf8_d_r8_8_record_of_a_given_seeds_own_key_says_to_drop_it`, L5229 `jf8_d_r8_23_for_spend_names_its_own_policy_map_run`, L5567 `fh_6c_mixed_fully_keyed_md1_procedure_without_export_issues_on_mainnet`, L5707 `fi_mr_root_destroy_line`, L5763 `fi_shapes_display_id_on_a_one_shape_card`, L5764 `fi_shapes_display_id_beside_every_address_member_and_block`, L5765 `fi_shapes_machine_output_stays_parseable_on_k2`, L5862 `fi_create_root_heir_plate_string_on_stderr`, L5910 `fi_kits_creator_notes_t8_destroy_history_off_wipe_lines`, L5934 `fi_checklist_t20_root_opening_and_set_id`, L5998 `fi_final_first_receivable_line_per_shape`, L6255 `fj1_at11_unused_parent_seat_seed`, L6330 `fj1_succ_explicit_convention_path_round`, L6376 `fj1_verify_seat_check_in_chain_run`, L6589 `fj2_at26_report_line`, L6592 `fj2_root_letters_printed_back`, L6593 `fj2_root_letters_every_kit_line`, L6603 `fj2_at21_no_seat_for_new_root`, L6625 `fj2_t21_at28_addendum`, L6632 `fj2_child_at20_text`, L6633 `fj2_t21_at29_text`, L7021 `fj3_proc_list_and_help`, L7046 `fj3_compute_renumbered_shape`, L7057 `fj3_member_renumbered_member_lines`, L8473 `pr52_create_lock_row_on_sh_multi_refused`, L9753 `pr43_member_compromised_cheap_wallet_only_card`, L10192 `pr39_member_descriptor_written_form`, L10316 `pr37_create_executor_heir_digest_line`, L10718 `pr31_create_default_heir_kit_sealed`, L10729 `m11_verify_flag_seat_lines`, L11135 `m11_member_print_coldcard_line`.
- **Removed entries:** none.

## Gate (final tree, each run once, `gate/`)
- `python3 -I scripts/test_trace_runs_check.py`: exit 0, Ran 49 tests, OK (45 + 4 new).
- `python3 -I scripts/test_trace_quote_check.py`: exit 0, Ran 22 tests, OK.
- `python3 -I scripts/trace-quote-check.py`: exit 0, "4145 rows with a Quote column: … 0 new, 189 allowlisted); 0 stale allowlist entries; 0 unparsed".
- `python3 -I scripts/trace-runs-check.py`: exit 0, "502 printed-command rows (130 by their quote, 166 by a run note, 349 by a hint): 105 run a printed command, 396 run nothing printed, 1 name a test not found; 397 misses: 0 new, 397 allowlisted; 0 stale allowlist entries; 0 unparsed".

## Review r2 section-1 probes, on fresh copies of tree `6c6961a6`
How the probes were ported (`tools/probes.sh`): r2's mutated `crates/`/`design/` files were overlaid (r2's base equals this tree outside `scripts/`), and r2's allowlist line edits were applied to the new list.

| probe | exit | output |
|---|---|---|
| a1, a2, a3 | 1 | NEW L11139 runs nothing printed |
| b1, b2 | 1 | NEW L11139 test not found |
| c1, c2 | 1 | stale entry |
| d3, f1, f2 | 1 | NEW L11147 |
| f2b | 1 | NEW L1281 and L11147 |
| d1', d2 | 1 | UNPARSED L11138 and L11147, plus the stale entry |
| d4 | 1 | UNPARSED L1472 and L11147 |
| e1, e2 | 2 | the verbs differ |
| e3 | 0 | r1 M1, a deferred known limit recorded in §1 |
| a4b, a5b | 1 | NEW L5299 runs nothing printed (I-1 fixed) |
| p_rt | 1 | M-1, deferred |
| **a4, a5** | **0** | 0 new, 0 stale |

**Gate note on a4 and a5.** They exit 0, not 1, and §1 lists no known limit for them. This is by construction. Their exit 1 in §1 was I-1's symptom: the no-op refactor was misread as a genuine run, and the L5299 entry was reported stale. With the fix the refactor is judged as L5299 is, so the entry still holds. That is the outcome I-1 asks for. It is not a STOP; the coordinator should confirm it.

## New known limit, pinned (not a STOP)
- **The shape:** a method on a `?` result (`make_cr("CARD")?.args()`). `_calls` drops it, since its receiver is not an identifier, and `UNRESOLVED` needs a `)` or `]` before the `.`. A typed base built this way passes.
- **Where it is recorded:** named in the header's Known limits and pinned by `row_limit_base_through_try` / `test_known_limit_a_typed_command_from_a_method_on_a_try_result`.
- **On master** (`tools/try_shape.py`): there are 12 `?.f(` calls in `crates/*/tests`, and none calls a RETTYPED method (`args`, `create_args`).
- **For the coordinator:** neither new limit (this one, and the unphrased-row limit) has a FOLLOWUP line, since the brief allowed only the r2 entry. Both could join `trace-runs-lint-known-limit-shapes`.

## STOPs
None.
