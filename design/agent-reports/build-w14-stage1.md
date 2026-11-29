# Build report: W-14 stage 1 (`build/w14-stage1`)

Implementer: Sonnet 5.5, xhigh effort. Plan `design/PLAN_build_w14-stage1.md`
(GREEN at `039eb1ef`), brief `briefs/w14-stage1-build.md`. Plan steps 0 to 9
were run in order, every `sh` block whole in a fresh shell, with no stop.

## Commits (refugium, branch `build/w14-stage1`, from `039eb1ef`)

- `273e4b88` RED: W-14 stage 1 (spec §11.1)
- `da496bf0` GREEN W: W-14 stage 1, walk 2b
- `6d269480` GREEN H: W-14 stage 1, the horizon's high bit
- `c018099c` GREEN C: W-14 stage 1, every printed `mr child --check` names `--letters`
- `de89710c` GREEN P: W-14 stage 1, the per-root `--root-letters` and `--grown none`
- `c412d13a` GREEN L: W-14 stage 1, the later-card line on every card of a set with a root, and G31
- `946963a2` W-14 stage 1: bookkeeping and the phase-close gate
- `03a0c7ec` W-14 stage 1: FOLLOWUPS (10) names toolkit PR 117

Step 0 and the gate runs of steps 7.1 and 7.2 make no commit of their own.
Toolkit: branch `build/w14-stage1-manual`, commit `3b7d29b4`
(`manual(mr): W-14 stage 1 in lockstep (mr spec §11.1 Build impact (10))`),
from toolkit `origin/master` `1291015a`.

PRs (both draft): refugium https://github.com/bg002h/mnemonic-refugium/pull/114,
toolkit https://github.com/bg002h/mnemonic-toolkit/pull/117.

## Gate counts

- Base (step 0): `4229 tests run: 4217 passed, 12 failed, 34 skipped`, exactly the 12 of plan §1.
- RED (step 1): `4301 tests run: 4125 passed, 176 failed, 34 skipped`; table rows 178, failing 176; failing tests the table does not hold: none; rows passing at RED: `fj2_t21_hot_seat_only_kept`, `w14s1_hdr_cards_unchanged_at_31_or_less`.
- GREEN W: `4301 tests run: 4158 passed, 143 failed, 34 skipped` (step-ok, later rows failing 143).
- GREEN H: `4301 tests run: 4173 passed, 128 failed, 34 skipped` (step-ok, 128).
- GREEN C: `4301 tests run: 4194 passed, 107 failed, 34 skipped` (step-ok, 107).
- GREEN P: `4301 tests run: 4278 passed, 23 failed, 34 skipped` (step-ok, 23; `fold_j_pages.in` SHA-256 `9c5b2bd5...a0e0f9f` as the plan pins).
- GREEN L: `4301 tests run: 4301 passed, 34 skipped` (step-ok, 0 later rows failing).
- Step 7.2 (each exit as the plan's table): nextest `4301 tests run: 4301 passed, 34 skipped`; W14S1 rows by exact name `74 tests run: 74 passed, 4261 skipped`; the 12 by exact name `12 tests run: 12 passed, 4323 skipped`; regtest Core v31.1 `31 tests run: 31 passed, 0 skipped`; doc tests `3 passed`; fmt, clippy, rustdoc, vendor-freshness, TRACE checks and tests, runs checks and tests, plan-edits tests, both identity scripts, the `decide` job's five checks: exit 0; `api-stub exit 101` with `0` for `mr-codec` and `46 error[E0034]`, `15 error[E0592]` (the cli stub's base failure, plan D16); `w14s1-runs-owed` closing check `0` plus the nine (P) rows.
- Step 8 (toolkit): `plan-edits ... 38 edit(s) of step T`; `flags-checked` with no `<` line; `pages: 26 checked, 0 differ`; `manual-mr exit 0`, `0`, `[lint] OK`; `guard-test exit 0`; `mnemonic-build exit 0`; `audit exit 0` with `[lint] OK`, `[verify-examples] OK (62 transcripts pass)`, `OK anchor-check: 9 danglers in current run match baseline (no new, no shrunk)`; `flag-lint-test exit 0`, `15 passed, 0 failed`; `pdf exit 0`; `html exit 0`; `git status --short` listed only the two expected files.

## The W14S1 rows (74) passing by exact name

All 74 below are PASS in `target/gate/rows.log` (checked by script against TRACE's W14S1 rows before this file was written).

- `w14s1_grown_bip85_test_xprv_every_letter`
- `w14s1_grown_abandon_art_every_letter`
- `w14s1_grown_every_letter_starts_at_base`
- `w14s1_grown_misses_spend_index`
- `w14s1_grown_t3g_window_exhausted`
- `w14s1_grown_g18_coin_refused`
- `w14s1_mask_reading_bd_walk2b`
- `w14s1_mask_reading_b_to_h_walk2b`
- `w14s1_mask_reading_b_to_p_walk2b`
- `w14s1_root_source_coins_walk2b`
- `w14s1_root_source_dice_walk2b`
- `w14s1_root_source_pills_walk2b`
- `w14s1_root_passphrase_trezor_walk2b`
- `w14s1_hdr_horizon_six_bits`
- `w14s1_hdr_horizon_too_small_after_high_bit`
- `w14s1_hdr_no_floor_refusal`
- `w14s1_hdr_horizon_vectors`
- `w14s1_hdr_cards_unchanged_at_31_or_less`
- `w14s1_create_horizon_range`
- `w14s1_flag_horizon_help`
- `w14s1_child_walk2b_indexes`
- `w14s1_child_letters_d_alone_same_d`
- `w14s1_t8_line_names_letters`
- `w14s1_t8_letters_rule`
- `w14s1_root_rehearsal_line_names_letters`
- `w14s1_has_no_key_root_tail_letters`
- `w14s1_proc_first_sitting_step_3`
- `w14s1_proc_first_sitting_step_7`
- `w14s1_proc_refuses_root_step_2_2`
- `w14s1_proc_restoring_two_root_plates`
- `w14s1_proc_restoring_own_letters_only`
- `w14s1_proc_restoring_later_cards`
- `w14s1_proc_rehearsing_root_step_1`
- `w14s1_flag_root_letters_values`
- `w14s1_root_letters_value_refused`
- `w14s1_root_letters_n_fifteen_taken`
- `w14s1_root_letters_none_refused`
- `w14s1_root_letters_bare_and_per_root_refused`
- `w14s1_root_letters_root_twice_refused`
- `w14s1_root_letters_letter_in_two_roots_refused`
- `w14s1_root_letters_skipped_root_refused`
- `w14s1_root_letters_refusal_order`
- `w14s1_root_letters_union`
- `w14s1_at87c_text`
- `w14s1_flag_root_letters_help`
- `w14s1_root_letters_needed_text`
- `w14s1_at26b_values`
- `w14s1_g31_printed_back`
- `w14s1_later_card_line_root_run`
- `w14s1_later_card_line_later_card`
- `w14s1_at28_per_root`
- `w14s1_at28_root_off_card_not_named`
- `w14s1_successor_rehearsal_line_per_root`
- `w14s1_part1b_per_value`
- `w14s1_part1b_value_order`
- `w14s1_at21_per_value`
- `w14s1_lost_root_letters_values`
- `w14s1_lost_root_letters_refusal_order`
- `w14s1_at34_text`
- `w14s1_at87_text`
- `w14s1_gone_seat_why_root_letters`
- `w14s1_at47_line10_root_letters`
- `w14s1_at47_root_line_last_value`
- `w14s1_page_adding_a_person_step_3`
- `w14s1_page_replacing_a_seat_flags`
- `w14s1_page_first_steps_root_letters`
- `w14s1_page_root_plate_stolen_step_1`
- `w14s1_page_kept_as_lost_root_letters`
- `w14s1_page_journal_setup_flags`
- `w14s1_flag_grown_none_create`
- `w14s1_grown_value_refused`
- `w14s1_grown_twice_refused`
- `w14s1_grown_twice_after_root_letters_needed`
- `w14s1_flag_grown_none_lost`

## The 12 spec-reading tests passing by exact name

All 12 below are PASS in `target/gate/twelve.log`.

- `fh_1_help_prints_the_procedure_word_for_word`
- `fi_help_prints_the_thirteen_procedures_word_for_word`
- `fj2_proc_list_and_help`
- `fj2_proc_page_adding_a_person`
- `fj2_proc_page_replacing_a_seat`
- `fj3_proc_first_steps_live_card`
- `fj3_proc_list_and_help`
- `fj3_proc_page_first_steps`
- `fj3_proc_page_journal_first`
- `fj3_proc_page_kept_as_lost`
- `fj3_proc_page_root_stolen`
- `fj3_proc_rpi_restoring_when`

## Stops

None. No stop file was written.

## `pre-<n>` relied on

- pre-1: every plan-edits per-edit `<ID> <path>: OK (replace)` line; git's `Preparing worktree`, `branch ... set up to track`, `HEAD is now at` (refugium `039eb1ef`, toolkit `1291015a`), push and `remote:` lines.
- pre-2: the toolkit branch is `build/w14-stage1-manual`.
- pre-3: the step checker is `design/w14-tools/stage1steps.py`, run as every block prints it.
- pre-4: step 5's 23 later rows failing at GREEN P.

## CHOICES (things the plan did not fix word for word)

- Status file: the brief names `status/mr-w14-stage1-build.md`; plan step 9's last block would write `status/mr-w14s1-build.md`. I updated the brief's file at every step (and at the end) and did not run that printf block, so the coordinator branch holds one status file and nothing else changed there.
- Pushes: the branch was created tracking `origin/plan/w14-stage1` (step 0's `git worktree add`), so after each step I pushed with the explicit refspec `git push origin build/w14-stage1:build/w14-stage1`; the first push set the upstream to `origin/build/w14-stage1`. Nothing was pushed to `plan/w14-stage1` or `spec/w14-stage1`.
- Step 1.4: I piped `plan-edits ... --step R` through `tail -3`, so its per-edit lines were not kept; its last line `plan-edits: applied 209 edit(s) of step R to 33 file(s)` was seen. Every other block ran verbatim.
- Step 1.3: the `grep -hE '^ +Summary'` line order differed from the plan's listing (this shell's `grep` is a multithreaded ugrep wrapper, so the order of files varies from run to run). The three lines are exactly the plan's; I confirmed per file that fj1 is `2791 skipped`, fj2 `2874`, fj3 `3063`. The same applies to the multi-file `grep` lines of step 7.1 and 7.2 (all values matched).
- Step 7.2: `code-docs check: ok (411 files scanned, 1150 docs files)`; the plan's measured 1142 is stated to move with each file the plan branch adds, so I took it as expected.
- Commit and PR texts: the placeholders were filled with the Summary lines as the logs print them (timing included); the attribution lines are the session's. The refugium PR body's "close commit's gate lines" are the five gate lines of the close commit's message; the toolkit PR body is the toolkit commit message, the plan's lockstep line and the PR attribution lines.
