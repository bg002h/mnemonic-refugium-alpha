| `fj3_flag_verb_listed` | the variant after `Procedure` (ran, M1) |
| `fj3_flag_height_time_required` | `default_value = "0"` on `--height` (ran, M3) |
| `fj3_flag_destroyed_one_value` | O's privacy form and G's AT44 |
| `fj3_flag_no_accept_tip` | flattening `handout::TipArgs` in place of `height`/`time` (not run: a two-field change; clap would then accept the flag) |
| `fj3_flag_tip_line_no_check` | `tip::check_tip(…, TipMode::Refuse)?` before the triage (ran, M4) |
| `fj3_flag_root_letters_values` | `--root-letters` as a bare `Option<String>` (not run: a type change; B,Q would pass the parser) |
| `fj3_refuse_no_card` | the no-card test `if false` (ran, M6) |
| `fj3_refuse_bad_item` | the not-an-item test `&& false` (ran, M7) |
| `fj3_refuse_at35` | the `@<i>` arm deleted (ran, M8) |
| `fj3_refuse_both_forms` | O prints AT41 and AT45 (each counted once: kills an item list not made once, `once` removed, M27c, which nothing at V can see: `Report::warn` already prints a repeated warning once) |
| `fj3_refuse_no_item` | the no-item test `if false` (ran, M9) |
| `fj3_refuse_held_value` | `held_value` taking any part (ran, M10) |
| `fj3_held_values` | M-O38 (AT39's no-opening form dropped) |
| `fj3_held_takes_item` | the value shown as typed (ran, M11); `lost-or-stolen` in `card_prefix` and `--held` in `VARIADIC` (ran, M33) |
| `fj3_held_none_alone` | `a.held.len() > 2` (ran, M12) |
| `fj3_held_repeated_merges` | `ArgAction::Set` (ran, M13) |
| `fj3_refuse_at33` | the hot seat printed as a cold seat (ran, M14) |
| `fj3_refuse_at34` | the step-5 test `&& false` (ran, M15) |
| `fj3_refuse_not_linked` | `Chain::read_all` in place of `chain_checks` (ran, M16) |
| `fj3_chain_warnings` | `ChainUse::Refuse` (ran, M17) |
| `fj3_refuse_seat_out_of_range` | the `--held` range test `&& false` (ran, M18); the `Item::Mk1` arm dropped (ran in the answers' fold: only this row fails) |
| `fj3_refuse_at79` | `Item::Hot if h.is_none() && false` (ran, M19) |
| `fj3_addendum_needs_base` | O's AT41, AT45 and AT40, S's AT47 addendum form; a retired addendum kept in the live chain (`!is_retired(i)` dropped) (J3 plan review r1 L I-2's leg; ran in the r1 fold: only this row fails) |
| `fj3_refuse_hot_seat_item` | the `Some(*i) == h` test `if false` (ran, M21) |
| `fj3_refuse_at86` | the cold-seat test never true (ran, M22); the hot-parent arm deleted (ran, M22b) |
| `fj3_refuse_at87` | the AT87 test `&& false` (ran, M38) |
| `fj3_compute_openings_epoch0` | (M1) `form_of`'s `(None, Some(r)) => Form::Relative(r)` → `Form::Now` (the {@1} leg); (M2) `smallest_within`'s `x.is_subset(seats)` → `seats.is_subset(x)` (the shape 0 {@2} leg); (M3) `openings` taking a path the set does not sign (`unwrap_or_default()` for the `let … else continue`) (the {@1} leg: the B path would win); (M4) `At::Zero` reading members (1, s) (both `Some` legs: N has no epoch axis, so no member (1, s) is valid). All four run; each fails the row (*Machine checks*). Not killed here: (M5) dropping `key_sets_to_card` (N's shapes number their seats as the card does): H's `fj3_compute_renumbered_shape` codec leg kills it (RV's shape 1). |
| `fj3_compute_same_seed_across_cards` | M-O14 (the sweep order line joined by ", " only); also M-O15 |
| `fj3_held_binds_by_seed` | M17 |
| `fj3_compute_hot_child_match` | M-O2 (`threshold`'s one-letter arm reads "<L> together meet its threshold"); also M-O15, M-O44 |
| `fj3_verdict_at39_no_opening` | M-O38 (AT39's no-opening form dropped) |
| `fj3_verdict_at38_one_letter` | M-O2 (`threshold`'s one-letter arm reads "<L> together meet its threshold"); also M-O14, M-O44 |
| `fj3_verdict_at38_two_items` | M-O1 (`verdict`'s <what> joined by `and_list`, not `or_join`); also M-O2, M-O3, M-O4, M-O14 |
| `fj3_verdict_relative_clause` | M-O2 (`threshold`'s one-letter arm reads "<L> together meet its threshold"); also M-O3, M-O4, M-O14, M-O44 |
| `fj3_verdict_relative_before_absolute` | M-O2 (`threshold`'s one-letter arm reads "<L> together meet its threshold"); also M-O3, M-O4, M-O5, M-O6, M-O14, M-O44 |
| `fj3_verdict_sweep_order_now_first` | M-O1 (`verdict`'s <what> joined by `and_list`, not `or_join`); also M-O2, M-O3, M-O4, M-O14, M-O44 |
| `fj3_verdict_at40` | M-O2 (`threshold`'s one-letter arm reads "<L> together meet its threshold"); also M-O11, M-O12, M-O13, M-O14, M-O44 |
| `fj3_verdict_root` | M-O2 (`threshold`'s one-letter arm reads "<L> together meet its threshold") |
| `fj3_out_at36` | `room() >= 0` (ran, M24) |
| `fj3_out_at37` | `Held::None` printed as `at37("none")` (ran, M25) |
| `fj3_out_at41_at42` | M-O22 (AT42's `@<i>`/`ms1@<i>` given the `signer@` form) |
| `fj3_out_at42_forms` | M-O39 (AT42's `root` form replaced by "nothing moves"); also M-O40, M-O43 |
| `fj3_out_privacy_only` | M-O18 (the privacy form's <seats> never `None`); also M-O29, M-O30, M-O42 |
| `fj3_out_at45_at46` | M-O34 (AT45's <date> from `--height`) |
| `fj3_out_at49_at50_at51` | M25; M14 (O's row; measured with step O's draft: *Machine checks*) |
| `fj3_destroyed_at43` | G's legs: the counted-as-gone line or the successor line dropped (G-green M8 class); S's leg: AT47 skipped when <R> holds only AT43's seats (S-green M2, `at43_seats` left out of <R>) |
| `fj3_destroyed_never` | M8 `let held_none = false;` |
| `fj3_destroyed_plate_only` | M1 (`NO_SEAT_GONE` not pushed); M17 (`if seed.held` → `if false`) |
| `fj3_destroyed_root` | M1; M17; a named `ms1@` not counted as a plate of a root-made seed (`ms1_plate = !root_made`, Q4 D) (J3 plan review r1 L I-2's leg; ran in the r1 fold: only this row fails) |
| `fj3_destroyed_signer_only` | M30 (the ", or its own ms1 plate …" clause dropped); M31 (`at50_source_ms1` → the root plate) |
| `fj3_destroyed_root_signer_gone` | G's legs: <why>'s root form replaced by the ms1 form (G-green, the gone-why mutation); S's leg: AT47 skipped when <R> holds only AT43's seats (S-green M2) |
| `fj3_destroyed_rerun_adding_held` | M1 |
| `fj3_destroyed_root_letters_clause` | M8 |
| `fj3_destroyed_held_is_carrier` | M1; M17 |
| `fj3_carriers_held_signer` | M1; M8; M17 |
| `fj3_at50_source_root_plate` | M19 (`if own_destroyed` → `if false`); M25 |
| `fj3_destroyed_item_lines` | M10 (`Item::Card` line dropped); `named` without `hot` (L1's `Item::Hot => {}`; J3 plan review r2 L-V I-2; ran in the r2 fold: only this row fails) |
| `fj3_destroyed_hot_parent_compromised` | M9 (`a.replaced.contains(&h.seat)` → `false`) |
| `fj3_at47_text_carry_over` | the consent clause J2's `CONSENT_CLAUSE` (ran, M29: also killed by 9 other rows); its AT46 leg pins V's frame order (step O prints AT46) |
| `fj3_at47_runs_carry_over` | <R> read as `at43_seats` (ran, M2) |
| `fj3_at47_hk_text` | `retire_index: None` (ran, M21); the hot path at round 0 (ran, M37); `@<h>` kept in part 4 (ran, M36) |
| `fj3_at47_hk_runs` | M21, M36, M40 (ran) |
| `fj3_at47_hs_text` | the H-S test never true (ran, M5); <P'> the pool's last letter (ran, M42) |
| `fj3_at47_hs_runs` | M5, M42 (ran) |
| `fj3_at47_hn_text` | (its AT40 leg fails at S: counted on `fj3_at47_hn_runs`) |
| `fj3_at47_hn_runs` | the seatless fate by `no_carrier_left` only (ran, M7); <P'> one letter late (ran, M24) |
| `fj3_at47_root_line` | line 10 always (ran, M13) |
| `fj3_at47_root_line_runs` | M2 (ran) |
| `fj3_at47_part1b_without_root` | M13, M25 (A always skipped) (ran) |
| `fj3_at47_room_successor` | no line 2 (ran, M14); line 6 only per <R> (ran, M15); no <file> clause (ran, M30); a kept seat's AT76 without its letter (ran, M35) |
| `fj3_at47_letters_short` | M2 (ran) |
| `fj3_at47_at7_form` | `run.at7` never read (ran, M3) |
| `fj3_at47_check3_form` | `run.check3` never read (ran, M4) |
| `fj3_at48_text` | M2 (first form never: `first = false`); M9 (`could_change` always true: an older-epoch line where HN has no other epoch); M16 (`--shape` never); M22 (`shortfall_at` without its `Form::Now` filter: the relative D path counted); M1b (now to old deposits read as now) |
| `fj3_at48_member_runs` | M34 (the first form's command without `--compromised`: `member` prints "migrate on spend" and no destination rule) |
| `fj3_at48_shortfall` | M4 (draw keeps `T_c`); M20 ("all of it" on the second form); M3 (<U> ignored); M18 (`multi` read as its letters) |
| `fj3_at48_no_path` | M19 (alternatives joined " and "); M33 ("E and S" without a command) |
| `fj3_at48_r_empty` | M17 (`h_shape` never names the card) |
| `fj3_retired_hot_warning` | S's AT47 hot line; an addendum's hot entry read from its live base card, in `lost::hot_of` or in the verb's `hot_card` (its AH leg; J3 plan review r1 L I-1; each ran in the r1 fold: only this row fails) |
| `fj3_at48_not_gone` | M5 (draw keeps gone seats: "With C as well") |
| `fj3_at48_member_no_plates` | M2; M1b |
| `fj3_held_hot_seat` | M3 (<U> ignored: lines print); `--held @<h>` counted on every card (`h.same_child` dropped) (J3 plan review r1 L I-2's leg; ran in the r1 fold: only this row fails) |
| `fj3_held_hot_seat_not_parent` | M1; M15 (lowest seat → highest) |
| `fj3_carriers_held_hot_seat` | M1 |
| `fj3_at42_hot_successor_child` | M-O23 (AT42's `hot` form without the compromised input); also M-O24, M-O43 |
| `fj3_addendum_alone_gone_seat` | G's legs: the addendum alone's gone seats left empty (L's J3-OPEN-R1 Q2 rule); S's leg: the addendum-alone AT47 form replaced by a full command (S-green, `fj3_at47_addendum_form`'s mutation) |
| `fj3_od_at48_reads_e_s` | M7b (older-epoch line without `--compromised`); M8 (`could_change` never); M12 ("E and S" before the older-epoch line); M15 (`--shape` on a one-shape card); M21 (`AT48_NO_PATH` after an opening); M35 (the second form's command without `--compromised`) |
| `fj3_od_at43_reads_e_s` | M7a (always `--compromised`); M15 |
| `fj3_od_at43_compromised_older_epoch` | M7b; M11 ("E and S" every time) |
| `fj3_om_at43_not_compromised_older_epoch` | M7a; M16 |
| `fj3_od_e_s_past_slot_end` | no step-H mutation (the row pins step G's "could change" being false and `member`'s last-epoch refusal); a G mutation that calls `older_epoch` there fails it |
| `fj3_hot_counted_as_gone_line` | M2 (every shape printed); M8 |
| `fj3_destroyed_root_letters_rerun` | M19 |
| `fj3_proc_list_and_help` | swap two §5f pairs in `FOLD_J_PAGES` (M1) |
| `fj3_proc_page_first_steps` | drop each §5f page's last paragraph in `fold_j` (M3) |
| `fj3_proc_page_seed_stolen` | M3 |
| `fj3_proc_page_root_stolen` | M3 |
| `fj3_proc_page_copy` | M3 |
| `fj3_proc_page_kept_as_lost` | M3 |
| `fj3_proc_page_heir_chain` | M3; and, read: a `member` that refuses the H-plate (the E800 leg) or accepts RV's @0 plate |
| `fj3_proc_page_journal_first` | M3 |
| `fj3_proc_replacing_a_seat_clause` | skip P7's rewording (`if title == J3_REWORDED and False`) (M2) |
| `fj3_at66_completed_by_refusals` | drop P13's AT66 paragraph (M6); V's AT34 reading only plain items, not `--destroyed root` (M8) |
| `fj3_proc_rpi_restoring_when` | keep the old **When** pointer (M4) |
| `fj3_proc_rpi_forgotten_and_later_cards` | keep "Loss and theft …" (M5); M6 |
| `fj3_kit_at52_at73` | †M3 AT52 in every kit but the creator's; †M9 AT73 skipped in a closed kit; †M10 J3's lines before the block table |
| `fj3_kit_at72` | †M2 AT72 without its AT53 condition; †M10 |
| `fj3_kit_outputs_gain_only_j3_lines` | †M1, †M2, †M3, †M8, †M9, †M10 (every K2 mutation run; not M4 to M7, AT52's list, which it checks by AT52's first words only: the rows below kill those) |
| `fj3_destination_rule_lines` | †M11 (b)'s parenthetical reworded; †M12 (c) without "on a fresh seed made from nothing you hold"; the header's or (a)'s seed-theft words, or (b)'s erratum clause, reverted (J3-PLAN-OPEN Q9; each ran in the answers' fold: only this row fails) |
| `fj3_recipe_hot_command` | M21, M29, M36, M37, M40 (ran) |
| `fj3_compute_renumbered_shape` | M18 (`multi` as letters: "B and F", on G2's `path_key_words` since J3 plan review r2); M3; its thresh leg (J3 plan review r2 HK-tail I-1): G's M26 (`k_rest` = k) and AT48's <path> by H1's old walk, each ran in the r2 fold |
| `fj3_member_renumbered_shape_paths` | `spend_path_lines` printing `local` (B leg); its quorum left own (B: "the rest: @1"); `single_key_lines_of` printing `j` (C, F legs) or filtering by `j` (C leg); `heir_shape` unmapped (heir legs) |
| `fj3_flag_time_required` | `default_value = "0"` on `--time` (ran, M3b) |
| `fj3_flag_held_destroyed_need_value` | `--held` with `num_args = 0..` (ran, M34) |
| `fj3_flag_card_one_value` | `ChainUse::Refuse` (ran, M17, kills its exit-0 leg); a `--card` with `num_args = 1..` (not run: `ChainArgs` is shared) |
| `fj3_flag_sibling_values` | `--sibling` without its `value_parser` (`foo` exits 1, not 2); the "sibling <k>: " prefix dropped (both ran in the answers' fold: only this row fails); `--sibling` taking an md1 card (`CardString { mr1_only: false, md1: true }`; its md1 leg, J3 plan review r1 `front` I-1; ran in the r1 fold: only this row fails) |
| `fj3_refuse_step2_order` | the no-card test moved first (ran, M41); also M6, M7, M8, M10, M12 |
| `fj3_refuse_steps_order` | `retired_warnings` after step 7 (ran, M42); also M10, M15, M16, M17 |
| `fj3_refuse_step7_order` | `--destroyed` items before plain (ran, M30); the addendum bullet naming the last such item (ran, M43); also M18, M19 |
| `fj3_retired_seat_warning` | `mine != now` always true (ran, M27a); the `--held` loop never prints (ran, M27b) |
| `fj3_retired_hot_no_line` | the children always "differ" (M28: its HN kept-hot-seat successor leg, J3 plan review r2 L-V I-1; ran in the r2 fold: only this row fails); also M19, M27a (its AH leg moved to `fj3_retired_hot_warning` by J3 plan review r1 L I-1; M20, `hot_card` ignoring the addendum's base, is killed by that row, `fj3_refuse_at33_addendum` and `fj3_addendum_needs_base`, ran in the r1 fold) |
| `fj3_refuse_remedies_run` | M6, M8, M10, M19, M21, M22 (ran); any reworded remedy |
| `fj3_out_at37_ascending_once` | the seats printed descending (ran, M39) |
| `fj3_item_letter_either_case` | `Item::parse`'s letter test without `to_ascii_uppercase` (ran on the lead's `lost.rs`, M40); M22b |
| `fj3_refuse_at87_every_card` | the letters of `cards[..1]` only (ran, M23) |
| `fj3_refuse_at33_addendum` | the addendum's base never read (ran, M44) |
| `fj3_member_renumbered_recipe_lines` | the recipe printing `local` (B leg); its verdict over the own quorum (C leg's order) |
| `fj3_member_renumbered_single_key_line` | `single_key_lines_of` printing `j` |
| `fj3_member_renumbered_cost_lines` | `member`'s cost paths left own |
| `fj3_member_renumbered_guard_texts` | `member`'s refusal unmapped (legs 1, 3, 4, 5); its warnings unmapped (legs 2, 6) |
| `fj3_member_renumbered_member_lines` | `member_lines` unmapped (leg 1); the `script:` line left unmapped (leg 1, J3-PLAN-OPEN Q3; ran in the answers' fold); deadline lines (leg 2), far-lock lines (leg 3) or unlocked-here line (leg 4) unmapped |
| `fj3_address_renumbered_single_key_line` | `address` calling `single_key_lines` with no shape map |
| `fj3_address_renumbered_guard_texts` | `address`'s refusals, migrating lines or warnings unmapped |
| `fj3_address_renumbered_member_lines` | `address`'s far-lock or unlocked-here lines unmapped |
| `fj3_decode_renumbered_shape_lines` | `decode`'s slot lines or deadline lines unmapped |
| `fj3_decode_addendum_seat_lines` | `decode`'s card-seat branch only for K ≥ 2; `decode`'s one-shape origin-path branch still taken on an addendum (M37 reverted; J3 plan review r1 M I-2; ran in the r1 fold: only this row fails) |
| `fj3_current_renumbered_lines` | `current`'s answer lines, warnings or migrating lines unmapped |
| `fj3_export_renumbered_member_labels` | `member_unlocks` unmapped |
| `fj3_create_addendum_shape0_lines` | `role_table`'s shape 0 with map `None`; shape 0's `policy::guards` lines or cost lines unmapped; shape 0's slot table or row echo unmapped (leg 4, fixture ADD0; J3 plan review r1 M I-1; each ran in the r1 fold: only this row fails) |
| `fj1_first_card_outputs_gain_only_j1_lines` | `decode`'s deadline lines unmapped (its `j3/decode` run) |
| `fj3_proc_ms_encode_runs` | drop "(`ms encode --phrase -`)" from P14's route (a) (M7) |
| `fj3_proc_first_steps_live_card` | M3 |
| `fj1_proc_list` | M1 |
| `fj1_proc_help_appends_pages` | M1 |
| `fj2_proc_list_and_help` | M2 |
| `fj2_proc_page_replacing_a_seat` | M2 |
| `fj2_proc_later_cards_text` | M5 |
| `fj3_at48_time_and_both_forms` | M2; M7b; M8; M9; M11; M24 ("E and S" text cut); M26 (the relative part of a both-parts opening dropped); M27 (units for days); M29 (the search skips e > e_s) |
| `fj3_at48_chain_cards_order` | M13 (the positional card left out); M14 (card `c` itself included); M17; M25 (lines in card, then shape, order); a card given twice printing its AT48 line twice (`copy` all false; J3 plan review r1 L I-2, row 4's AT48 half; ran in the r1 fold) |
| `fj3_at48_older_epoch_once` | M8; M12; M10c (both "once" guards dropped: a second older-epoch line after shape 1's); M28 (the search skips e < e_s) |
| `fj3_at48_r_empty_destroyed_rerun` | none of step H's code: a "run what you print" row for step V's warning, homed here with `fj3_at48_r_empty` |
| `fj3_at48_letters_alternatives` | the joiner " or " changed (ran in the answers' fold: this row and `fj3_at48_no_path` fail); a set joined other than by `seeds::and_list`; `member`'s "any 2 of" form |
| `fj3_verdict_letters_tie` | M-O1 (`verdict`'s <what> joined by `and_list`, not `or_join`); also M-O2 |
| `fj3_verdict_opening_forms` | M-O2 (`threshold`'s one-letter arm reads "<L> together meet its threshold"); also M-O3, M-O4, M-O5, M-O6, M-O7, M-O8, M-O9, M-O10, M-O44 |
| `fj3_verdict_sweep_order_ties` | M-O2 (`threshold`'s one-letter arm reads "<L> together meet its threshold"); also M-O14, M-O15 |
| `fj3_verdict_at40_forms` | M-O2 (`threshold`'s one-letter arm reads "<L> together meet its threshold"); also M-O11, M-O13, M-O14, M-O36; AT40's plain-`root` clause dropped (`|| (plain root && parent root-made)`) (J3 plan review r1 L I-2's leg; ran in the r1 fold: only this row fails) |
| `fj3_out_list_joins` | M-O45 (AT46's <what> joined by " or "); also M-O46, M-O47 |
| `fj3_out_two_compromised_seats` | M-O26 (AT45's lines descending); also M-O27, M-O34, M-O45, M-O47 |
| `fj3_out_privacy_forms` | M-O17 (the Pubkeys test dropped (`pubkeys = false`)); also M-O25, M-O42 |
| `fj3_out_at45_two_cards` | M-O20 (<ids> not deduplicated); also M-O21, M-O27, M-O28, M-O34, M-O47 |
| `fj3_out_at46_clauses` | M-O19 (AT41's empty-<list> form never taken); also M-O21, M-O29, M-O30 |
| `fj3_out_at42_root_rerun` | M-O33 (`verdict` without its plain-item guard); also M-O39 |
| `fj3_out_at42_item_kinds` | M-O16 (the privacy form when any (not every) plain item is privacy); also M-O22, M-O25, M-O40 |
| `fj3_out_o_order` | M-O11 (AT40's parent trigger dropped); also M-O26 |
| `fj3_out_plain_and_destroyed_words` | M-O31 (AT49 without a plain item too); also M-O32, M-O33, M-O35, M-O38, M-O46 |
| `fj3_destroyed_at43_time_forms` | M3 (`Form::Now` → `wait == 0` for the sweep line); M21 (days → units); M22 (`Both` printed as `frozen`); M23 (time as height); M24 (`At::Es` → `At::Zero`) |
| `fj3_destroyed_gone_why_forms` | M6 (`root_made && !ms1_named` → `root_made`); M7 (clause keyed on `!root_made`) |
| `fj3_hot_gone_three_conditions` | M16 (the no-carrier guard dropped); `--destroyed hot` making the hot seat gone on every card (`h.same_child` dropped) (J3 plan review r1 L I-2's leg; ran in the r1 fold: only this row fails) |
| `fj3_at50_hot_seat_below_parent` | AT50 taking a seed's lowest seat with the hot seat counted (`s.fills.first().and_then(|f| f.first())`, the filter before J3 plan review r1 OG I-1; ran in the r1 fold: only this row fails) |
| `fj3_at50_forms_order` | M14 (the `pos.thief.contains(&i)` test dropped); M15; M18 (`root_made && !ms1_named` → `root_made`) |
| `fj3_destroyed_at44_at46_forms` | M11 (hot seat kept in <list>); M12 (gone clause dropped); M13 (`&& !s.no_carrier_left` dropped); M29 (`mk1@<i>` line dropped) |
| `fj3_at46_both_kinds_order` | (needs step O's line; *Machine checks*) |
| `fj3_destroyed_lines_order` | M9; M12; M13 |
| `fj3_destroyed_at43_several_cards` | M20 (`run.cards.len() > 1` → `false`) |
| `fj3_destroyed_remedies_run` | M25 (`!a.named.contains(&i)` → `false`) |
| `fj3_destroyed_at43_path_words` | M26 (k′ = k); M27 (no "k′ of" list); M28 (`and` read as `or`); M2 |
| `fj3_destroyed_successor_line_empty` | M4 (`!a.at43_seats.is_empty()` → `true`); M20 |
| `fj3_at47_r_sources` | <R> read as `live_compromised` (ran, M1) or `at43_seats` (ran, M2) |
| `fj3_at47_fate_triggers` | seatless fate by `compromised` only (ran, M6); `parent_fills_seat: true` (ran, M22); M5; line 5 not after line 4 alone (ran, M16); `if a.replaced.is_empty()` dropped (ran, M41) |
| `fj3_at47_root_line_conditions` | `skip_a = conditions` (ran, M9); (ii) dropped (ran, M10); (i) dropped (ran, M11); line 9 without (iii) (ran, M12); <map> without kept seats' letters (ran, M32) |
| `fj3_at47_chain_flags` | `run.strings[0]` (ran, M18); others by `c != 0` (ran, M19); `--no-other-addenda` always (ran, M20); copies printed (ran, M38); a card given twice read twice in the sweep order (`copy` all false; J3 plan review r1 L I-2's leg; ran in the r1 fold: this row and `fj3_at48_chain_cards_order` fail) |
| `fj3_at47_hk_runs_retire_child` | M21 (ran) |
| `fj3_at47_letters_short_hot_child` | `need` without the successor's new hot child, and <what> without "the hot seat's new child" (J3 plan review r1 S I-1; each ran in the r1 fold) |
| `fj3_at47_letters_short_new_parent` | bundle letters dropped (ran, M26); the short test without H-N (ran, M27); <what> without "the hot seat's new parent seed" (ran, M28); <what> without "the hot seat's new child" (J3 plan review r1 S I-1; ran in the r1 fold) |
| `fj3_at47_addendum_form` | the addendum line not printed (ran, M34); M41 |
| `fj3_at47_root_line_hot_parent` | `hot_parent = None` (ran, M33); `hot` dropped from <map> (ran, M39) |
| `fj3_at47_sibling_letter` | `used` from the chain's cards alone (`.chain(run.siblings.iter())` removed): letter A, and `create` refuses the printed command with AT15 (ran in the answers' fold: only this row fails) |
| `fj3_at47_sibling_hint` | line 2a's condition `true` (printed with `--sibling` and on HN `hot`), or never, or after line 5; `s_is_at47_line` without line 2a's start (each ran in the answers' fold; the last three also fail the eleven AT47 block rows) |
| `fj3_kit_at52_heir_list` | †M4 "and" in place of "or"; †M5 every item joined by " or "; †M6 the heirs sorted; †M10 |
| `fj3_kit_at52_no_heir` | †M7 the second sentence printed with no heir; †M10 |
| `fj3_kit_at52_creator_named` | †M8 `roles.first()` for the creator; †M3, †M9, †M10 |
| `fj3_kit_at72_upgrade` | †M2; †M3, †M9, †M10 |
| `fj3_kit_at72_later_card_room0` | †M1 `card.room_line.is_some()` for `card.newer_card_notes`; †M10 |
| `fj3_kit_at73_every_kit` | †M3, †M9; †M4, †M5, †M10 |
| `fj2_t21_at28_privacy_only` | †M10 (not M2 or M9: these creators' kits print AT53 and are never closed) |
| `fj2_t21_rehearsal_line_successor` | †M10 (not M2 or M9: these creators' kits print AT53 and are never closed) |
| `fj2_t21_two_roots` | †M10 (not M2 or M9: these creators' kits print AT53 and are never closed) |
| `fj2_t21_unused_root_plate` | †M10 (not M2 or M9: these creators' kits print AT53 and are never closed) |
| `m11_member_compromised_dest_order_text` | (b)'s old line kept (it finds (b) by its new opening; †M11, which keeps that opening, passes it) |
| `m13a_create_kitnote_placement_creator_lines` | †M3, †M9, †M10 |
| `m10a_kitnote_placement_order` | †M2, †M3, †M10 |
