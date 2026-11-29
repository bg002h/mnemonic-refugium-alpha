# Fold report: W1 phase-0 plan STOPs 1-5 (Claude Haiku 5.5, claude-haiku-5-5)

Brief: `briefs/fold-w1-phase0-plan-stops.md` (coordinator). Source: `design/agent-reports/architect-w1-phase0-plan-stops.md`
(fold base d3d57eeff). Fix texts: `handoffs/fixtexts-w1-phase0-plan-stops.txt`, copied by script, not retyped.

Fold commit: 392df9a2c (pushed to `origin design/refugium-os`).

## Texts applied

Each old text was counted once in its file before the replace (count 1 for all five). Line numbers are in the
file after the fold.

1. `design/SPEC_mr_sitting.md` line 1659: §21 item 16, ST-RR-14 synopsis sentence ("with ST-RR-14 (its synopsis, clap's ...").
2. `design/SPEC_mr_sitting.md` line 369: §5 value rules, new bullet ("`<index>` (`child`) and `<i>` (`hot`): decimal 0 … 2^31-1, ..."), inserted before the `record` bullet, which moves to line 370.
3. `design/SPEC_mr_sitting.md` line 964: §11.2 step 3, `<i>` text ("the first checked seat of `<L>`, in card order, ...").
4. `design/PLAN_w1_phase0.md` line 186: STOP-2 row, bad `network` value text ("`network mainnet`: ST-FILE-09 at line 2 ...").
5. `design/PLAN_w1_phase0.md` line 218: ST-C-04 `<i>` text ("with `@<a>` < `@<b>` the first and second D seats ...").

Nothing else in the two plan/spec files changed.

## Gate

Check 17 (`plan-stops`) was added to `scripts/spec-gate-mr-sitting.sh` after check 16 (gate file line 483 onward). It
checks the three spec strings, each its own miss with a `plan-stops: ` prefix.

RED before the fold (check 17 added, texts not yet applied), spec gate:

```
MISS: plan-stops: spec lacks "clap's `mr create [OPTIONS] [template]`"
MISS: plan-stops: spec lacks 'decimal 0 … 2^31-1, no leading zero'
MISS: plan-stops: spec lacks 'the first checked seat of `<L>`, in card order'
plan-stops: §21 item 16, §5 value rules and ST-C-04 <i> checked
RESULT: FAIL (3 misses)
exit=1
```

GREEN on the final tree, `bash scripts/spec-gate-mr-sitting.sh && bash scripts/plan-w1-phase0-gate.sh` (cargo 1.85.0):

```
cites checked: 140
quotes checked: 36
symbols checked: 89
text ids: 177 defined; not named outside the table (warning only): none
TRACE rows: 140
phase 0: 19 ST-RR texts, 18 ms_rr rows, §14.6 rows 17, I2 fields read 8, not read 8, hot block 4, §5 fields 18
B48: 8 rows, 5 changed spans checked
B49: 15 texts, 17 changed spans, 6 rows checked
fold r1 (phase-0 loop): ST-RR-19, tie rule, G_RS_REHEARSAL_BASE sentence, re-mint row checked
B51: §8.4, §8.5, §10, §5, §11.2, §12.3, ST-PP-05, row ms_sit_grown_passphrase, STOP-10/11, §14.4 checked
fold r1 (sitting loop): I-1 … I-10 texts, ST-PLAN-27/ST-V-07/ST-CL-01/02, rows, shipped facts checked
B52: mr_cli::root::preamble and ms_root_dice_hand_letters_none_mixed checked
fold r2: mr_cli::finish, mr_cli::install_panic_hook and row ms_root_dice_hand_letters_none_mixed checked
fold r3: §11.2 step 3, ms_sit_plate_wrong_passphrase and ms_verify_grown_mismatch checked
plan-stops: §21 item 16, §5 value rules and ST-C-04 <i> checked
vectors: §9.6 equals sitting_vectors.py output
RESULT: PASS (0 misses)
filter mr-codec [test(/^sitting::ms_rr_/)] -> 0 (want 0)
filter mr-cli [test(/^w1p0_root_record::/)] -> 0 (want 0)
filter mr-cli [test(/^w1p0_child_pass::/)] -> 0 (want 0)
filter mr-cli [test(/^w1p0_stop7_texts::/)] -> 0 (want 0)
filter mr-cli [test(/(^|::)fj2_flag_root_first_card_needs_root$/)] -> 1 (want 1)
RESULT: PASS (0 misses; 184 coverage rows; 32 spec rows; 40 plan rows; 5 filters; mode plan)
GATE PASS
exit=0
```

RED on the spec gate, third spec text (the `<i>` text) reverted in a scratch copy under `/scratch/cache/foldred.*`
with the red command from the fixtexts header (the worktree was not edited):

```
MISS: plan-stops: spec lacks 'the first checked seat of `<L>`, in card order'
plan-stops: §21 item 16, §5 value rules and ST-C-04 <i> checked
RESULT: FAIL (1 misses)
exit=1
```

## STOPs

None. Every text had count 1 and matched its anchor; the gate was GREEN on the first run after the fold.

## Notes (no action taken)

- The plan gate ran in plan mode only (no `--built`), as the brief names.
- Check 17 prints its success line even when it misses, the same as check 16's style.

Model: Claude Haiku 5.5 (claude-haiku-5-5).

Counts: Critical 0; Important 0; Minor 0; STOPs 0; texts applied 5 of 5; gate misses 0 (GREEN); RED misses 3 and 1.
