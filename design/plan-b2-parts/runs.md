### 4.4 The runs lint: the owed lines, and the stranded quotes

- **The 29 owed lines** of FOLLOWUPS `mr-batch-2-runs-owed` go at step 1
  (E; §3.1 D3). Sixteen rows are judged a run by `trace-runs-check.py`
  (definition 2): `p13s_move_step2_text`, `p13s_move_step2_cosigner_runs`,
  `p13s_move_step2_helper_runs`, `p13s_seatmap_closed_heir_text`,
  `p13s_seatmap_closed_heir_runs`, `p13s_addition_step2_runs`,
  `p13s_successor_step2_runs`, `p13s_at4_text`, `p13s_at4_seedless_runs`,
  `p13s_at4_passphrase_runs`, `p13s_at4_passphrase_unchecked_runs`,
  `p13s_at53_text`, `p13s_at53_after_move_runs`,
  `p13s_at53_move_marked_lines_runs`, `p13s_at53_after_successor_then_move_runs`
  and `p13s_help_md_network`. The thirteen (P) rows (partial-command
  advice: each test takes the advised words or flags out of the printed
  line and puts them in the row's own command, which definition 2 cannot
  judge) put `["<row>", "runs nothing printed"]` in place of their owed
  line, under a comment as W-14 stage 1 wrote its own:
  `p13s_upgrade_zero_key_text`, `p13s_upgrade_zero_key_runs`,
  `p13s_create_coin_lead_text`, `p13s_create_coin_lead_runs`,
  `p13s_hot_key_coin_text`, `p13s_hot_key_coin_runs`,
  `p13s_hot_key_coin1_text`, `p13s_hot_key_coin1_runs`,
  `p13s_upgrade_witness_right_key_runs`, `p13s_at81_unkeepable_text`,
  `p13s_at81_unkeepable_runs`, `p13s_nofp_note_text`,
  `p13s_nofp_note_remint_chain_runs`. No other line is added (the
  FOLLOWUP's closing check, step 7.2).
- **`scripts/trace-runs-rows.txt`** gains one line,
  `["p13s_upgrade_witness_wrong_key_text", "not printed"]`: its remedy is
  advice with no command (the spec's own class, r3 "prints no command"),
  but the advisory check flags it by its test (the U/W fixture writes an
  `md encode` literal for the in-process model), and an unlisted flagged
  row fails the check.
- **The 4 stranded quotes** (Build impact (14)) are re-quoted at step 1
  (E) and their entries dropped from `scripts/trace-quote-allowlist.txt`:
  `fj1_add_order_commands_run`, `jf8_pr64_11_the_sibling_move_step_2_takes_the_kit_values`
  (S1), `fj1_kit_at53_runs` (S3) and
  `jf8_e_pr69_3_has_no_key_names_the_zero_record_and_followed_issues` (S4).
- **TRACE Rule cells the sections fixed** (each measured; §3.1 D13):
  `p13s_seatmap_closed_heir_text` (X's leg dropped; the three-heir and
  closed-heirs-only legs, E3 and E4), `p13s_seatmap_closed_heir_runs`
  (Carol's command from the closing checklist, review r1 M-3),
  `p13s_at4_passphrase_runs` (CO2's "no seat check printed" is on stderr),
  `p13s_at53_text` (the spec's literal, never `chain_text`'s; the run of
  Bob's fill), `p13s_upgrade_witness_wrong_key_text` (the plate leg),
  `p13s_upgrade_witness_right_key_runs` (its fully keyed leg's fixture),
  `p13s_create_coin_lead_runs` (CL1's "if not" leg, the set ids).

Measured after step 1 (both checks exit 0): `{{QUOTEAFTER}}` and
`{{RUNSAFTER}}`.
