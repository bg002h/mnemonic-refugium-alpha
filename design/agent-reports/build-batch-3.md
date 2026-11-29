# mr-batch-3 build: final report

Implementer: Sonnet 5.5. Branch `build/batch-3` from `plan/batch-3` at `d5b8920b`
(worktree `/scratch/code/shibboleth/mr-b3-build`). Steps 1 to 5 were built by an earlier
Sonnet 5.5 implementer that stopped at STOP 1; this implementer applied the answer and
built steps 6a to 8. Head before this file: `39679a52`. The gate
(`bash scripts/plan-gate-batch-3.sh`) exits 0 at that head: RESULT: PASS, 4361 tests run:
4361 passed, 34 skipped; 51 of 51 rows PASS at their counts; regtest 31 passed
(`MR_BITCOIN_BIN` unset, the gate's pinned Core 31.1; no run used `/usr/bin` or
`/usr/local/bin`).

## PRs (both draft, base `master`, none offered for merge)

- mr: build PR from `build/batch-3` (URL in the final message; opened after this file).
- toolkit: https://github.com/bg002h/mnemonic-toolkit/pull/119 from `build/batch-3-manual`
  (`7d5e9699`, one commit, `45-mr.md` only).
- Landing (coordinator): spec #118 and plan #120 land in the mr PR's one green merge,
  toolkit PR first, then `ci/toolkit-manual.rev` moves in its own commit. Build impact (8)
  stays `owed-to-build` until then.

## Commits per step

| Step | RED | GREEN | Gate exit after GREEN |
|---|---|---|---|
| 1 (3a, AT5; golden 1 `387f6bfe`) | `393fbdff` | `5138ae48` | 3 |
| 2 (4, AT4) | `e4876bd2` | `8b05791f` | 3 |
| 3 (1, ties) | `fd265978` | `82d287b4` | 3 |
| 4 (5, `upgrade`) | `bfa7e7d4` | `ecaba353` | 3 |
| 5 (6, `verify`) | `871b7c7b` | `692a31af` (stop 1; answer applied in `6a90181b`) | 3 |
| 6a (7, `create`) | `a63afa10` | `34081813` | 3 |
| 6b (7, `address`, `member`, `current`) | `b1bcd113` | `fa266925` | 3 |
| 6c (7, `export` given `--height`) | `e2f22cba` | `1740a29f` | 0 |
| 7 (toolkit manual) | toolkit `7d5e9699` | | |
| 8 (bookkeeping, phase close) | `39679a52` | | 0 |

Each RED's failing lines and each GREEN's gate summary and mutant lines are in its commit
message. The gate at each RED failed only at steps 2 and 3 on the rows and tests the plan
names (RED 6a: 3; RED 6b: 5; RED 6c: 4), and exit 3 became exit 0 at GREEN 6c.

## Rows (all 25 B3 rows of TRACE, each count 1; plus the 26 changed tests and controls)

New rows, by step:
- 1: `b3_at5_unchecked_text`, `b3_at5_unchecked_runs`.
- 2: `b3_at4_kept_record_text`, `b3_at4_kept_record_runs`, `b3_at4_at5_hot_seat_text`.
- 3: `b3_extra_plate_later_card_runs`, `b3_extra_plate_later_card_guards`,
  `b3_extra_plate_later_card_for_spend_runs`, `b3_extra_plate_later_card_export_unchanged`.
- 4: `b3_upgrade_funded_unsearched_key_text`, `b3_upgrade_funded_unsearched_key_runs`,
  `b3_upgrade_funded_unsearched_md1_keys_text`.
- 5: `b3_verify_hot_key_coin_text`, `b3_verify_hot_key_coin_runs`.
- 6a: `b3_rerun_tip_create_text`, `b3_rerun_tip_create_runs`.
- 6b: `b3_rerun_tip_read_text`, `b3_rerun_tip_read_runs`, `b3_rerun_tip_coin_warning_text`,
  `b3_rerun_tip_coin_warning_runs`, `b3_rerun_tip_test_network_forms_text`,
  `b3_rerun_tip_bare_verbs_text`.
- 6c: `b3_rerun_tip_export_runs`, `b3_rerun_tip_export_coin_warning_text`,
  `b3_rerun_tip_export_mixed_text`.

Changed tests and controls (gate rows, count 1 each except `every_test_file_is_listed` 2):
`fj1_add_at5_text`, `fj1_succ_at4_at5`, `fj3_kit_outputs_gain_only_j3_lines`,
`every_test_file_is_listed`, `p13s_at4_text`, `p13s_at4_passphrase_runs`,
`p13s_at4_passphrase_unchecked_runs`, `jf16_upgrade_unsearched_seatings_said`,
`jf16_upgrade_unsearched_bindings_hint_gated`,
`jf8_pr64_14_a_testnet_record_on_a_mainnet_run_is_named_so`,
`jf8_pr64_14_a_mainnet_record_on_a_test_network_run_names_mainnet`,
`jf8_pr64_14_a_path_no_network_uses_keeps_the_plain_text`,
`pr51_check_d_two_records_one_path_refused`,
`jf8_pr64_14_a_record_at_the_other_coin_types_path_is_named_so`, `p13s_hot_key_coin_text`,
`p13s_hot_key_coin_runs`, `jf6_m_ab_n1_create_names_both_remedies_when_the_network_is_in_doubt`,
`jf10_coin_type_warns_not_refuses`, `m10a_seat_set_aside_print`,
`jf10_check_card_network_cases`, `pr35_tlv_handout_vec_partly_keyed_refused`,
`pr35_tlv_handout_vec_fully_keyed_refused`,
`pr35_tlv_handout_vec_fully_keyed_signet_handed_out`,
`jf8_pr63_9a_export_reruns_once_on_stderr_and_keeps_the_tail_on_stdout`,
`jf6_m_ab_n1_verify_names_both_remedies_when_the_network_is_in_doubt`,
`pr54_export_coin_type_warning_tagged_per_card`.

## Mutants (each applied, run by exact name, shown FAIL, reverted)

Steps 1 to 5 are in their GREEN messages (`5138ae48`, `8b05791f`, `82d287b4`, `ecaba353`,
`692a31af`); every named mutant failed its row. Steps 6a to 6c, failing lines in full in
`34081813`, `fa266925`, `1740a29f`:

- `b3_rerun_tip_create_text`: `create` passes Bare for the second remedy -> `left == right`
  failed (no "a mainnet tip in ...").
- `b3_rerun_tip_create_runs`: the second remedy names `--height` only -> "the rerun names no
  tip" (`left: Some(["--height", "--network"])`).
- `b3_rerun_tip_read_text`: Bare for `ForSpend` -> `left: 2 right: 1` (rerun named twice).
- `b3_rerun_tip_read_runs`: `member` dropped from the tip verbs -> `left: ["--network main"]`.
- `b3_rerun_tip_coin_warning_text` and `_runs`: `current` dropped -> "no line ...
  rerun with `--network main` and a mainnet tip" and the same `left`.
- `b3_rerun_tip_test_network_forms_text`: test-network form copied from the mainnet one ->
  "no line ... and that network's tip in `--height` and `--time`".
- `b3_rerun_tip_bare_verbs_text`: tip form chosen by `--height` given, in every verb, and in
  `decode` alone -> "no line ... rerun with `--network main`".
- `b3_rerun_tip_export_runs`: `export` always bare -> "no line ... a mainnet tip" in (i);
  always tip -> "no line ... rerun with `--network main`" in (ii).
- `b3_rerun_tip_export_coin_warning_text`: `read_card` passes Bare -> "no line ... a mainnet
  tip in `--height` and `--time`".
- `b3_rerun_tip_export_mixed_text`: `seating.rs`'s `coin_rerun_alternative` site passes Bare
  -> `left == right` failed (stderr count short of 5).

## Stops

- STOP 1 (`design/agent-reports/build-batch-3-stop-1.md`, `998fc3df`): plan step 5's TRACE
  edit removes a clause whose end the plan quotes in «...», so gate step 12 failed from RED 5
  on. Answer (architect batch3-build-stop1, provisional, owed to Brian as FYI): option A's
  rewording, committed on the build branch. Applied exactly in `6a90181b` (4 lines of
  `design/PLAN_build_batch-3.md`, step 5, RED 5; no gate, TRACE or allowlist change); its
  commit shows step 12 reading "21 TRACE B3 rows, all in the gate's 51 rows; 86 «...»
  quotes, 86 found" and still failing on a broken quote ("keeps" to "holds": exit 1, one BAD
  line). That commit is the build diff's one plan-text change; the build PR description
  names it. No other stop.

## CHOICES (code-level, mine)

- `plates::Rerun { Bare, Tip }` is the form of a rerun; `coin_remedy`,
  `coin_rerun_alternative`, `network_note` (and `no_seat_line`, `Warning::CoinType { rerun }`,
  `check_card_network`) take it. The form reaches them from a parser-set `OnceLock`
  (`app::common::RERUN_NAMES_TIP`, `rerun_form()`, Bare when unset) set in `mr-cli/main.rs`
  beside `NETWORK_GIVEN`: true for `create`, `upgrade`, `address`, `member`, `current`, and
  `export` when `--height` was typed. `SeatingCard` gains `rerun` (Bare from `of`).
  `create` passes `Tip` explicitly.
- `plates::seat_keys_in(.., rerun)` is new and `seat_keys` delegates with Bare, so the 21
  tests that call `seat_keys` are untouched.
- D3: the four tests that call a changed signature pass `Rerun::Bare`. The plan lists three
  (`jf10_coin_type_warns_not_refuses`, `m10a_seat_set_aside_print`,
  `jf10_check_card_network_cases`); a fourth, `pr35_card_network_not_given_reads_mainnet`
  (`crates/mr-codec/tests/pr35_purpose_number.rs`), also calls `check_card_network` and moved
  the same way (signature only, expected value unchanged).
- Helpers made `pub(crate)` beyond the plan's four (`s5_x_args`, `s5_x_keys`,
  `s5_coin_paths`, `s5_run`): `s5_x_seeds`, `s5_set_id`, `s5_err_line`, `s5_spans`,
  `s5_rerun`, `S5_SIGNET_TIP`, `S5_CL_MAIN_TIP`, `S5_POINTER` (`p13s_items.rs`);
  `pr54_build.rs` gets `coin_card(template, coin, network)` (COIN1, `coin0` calls it).
- `without_rerun` strips the tip form first (the bare form is its prefix).
- The test-network (d) rerun in `b3_rerun_tip_test_network_forms_text` is followed from
  the first flag of the printed line (`--network signet`).

## For the reviewer

- Unchanged by design: `verify`, `lost-or-stolen`, `decode`, `export` without `--height`
  (bare forms); the TLV refusal; no `mr --help` text. `is_rerun_note` already matches the
  tip form of (c).
- Machine-checked by the gate (not re-reviewable): every quote, coverage-map entry, B3 row
  name, allowlist line, the runs-owed closing check (0 owed lines; 14 added lines, all
  "runs nothing printed" for (P) items).
- Not covered by the gate: that each row's test asserts its TRACE Rule cell; CI's Windows
  and macOS jobs; the toolkit's own CI on PR 119.
- Papercut logged: a mutation `sed` that does not match after `cargo fmt` wraps the line
  looks like a surviving mutant; check `git diff --stat` after applying one.
