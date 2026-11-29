# Fold: W1 spec r2 transcription (Claude Haiku 5.5, claude-haiku-5-5)

Brief: `briefs/fold-w1-spec-r2.md` (coordinator commit efcf4e5bc). Worktree `/scratch/cache/wt-mr-refugium-os`, branch `design/refugium-os`, from 62bd8f0ee. Fold commit `ebe8f6875`, pushed to `design/refugium-os` with `git push origin HEAD:refs/heads/design/refugium-os` (62bd8f0ee..ebe8f6875).

## Fix texts (each old text occurred exactly once before its edit; texts extracted from the brief by script)

1. P I-1, row `ms_rr_hot_search_refused`: applied at `design/SPEC_mr_sitting.md` line 1535, third cell.
2. S I-1, §2.1: applied at line 57 (the paragraph under the `### 2.1 Crates` heading at line 47). The brief says L58; the old text matched once and is in §2.1, so the difference is only the line number. Not a STOP.
3. S I-1, row `ms_root_dice_hand_letters_none_mixed`: applied at line 1503, last cell.

## Gate

Check 15 added to `scripts/spec-gate-mr-sitting.sh` (block at line 462 onward, after check 14). Checks 11, 13 and 14 keep their needles.

RED first, before any fix text was applied (gate run to file, grepped):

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
MISS: fold r2: mr_cli::finish not in the spec
MISS: fold r2: mr_cli::install_panic_hook not in the spec
MISS: fold r2: ms_root_dice_hand_letters_none_mixed does not give `mr: `--letters none`` with exit 2
fold r2: mr_cli::finish, mr_cli::install_panic_hook and row ms_root_dice_hand_letters_none_mixed checked
vectors: §9.6 equals sitting_vectors.py output
RESULT: FAIL (3 misses)
exit=1
```

GREEN on the final tree (`bash scripts/spec-gate-mr-sitting.sh`):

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
vectors: §9.6 equals sitting_vectors.py output
RESULT: PASS (0 misses)
exit=0
```

RED with fix text 3 reverted in a scratch edit (the spec was saved first, the edit reverted, the gate run, then the spec restored; `cmp` confirmed the restore):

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
MISS: fold r2: ms_root_dice_hand_letters_none_mixed does not give `mr: `--letters none`` with exit 2
fold r2: mr_cli::finish, mr_cli::install_panic_hook and row ms_root_dice_hand_letters_none_mixed checked
vectors: §9.6 equals sitting_vectors.py output
RESULT: FAIL (1 misses)
exit=1
```

## FOLLOWUPS (14 lines, after `w1-spec-r1a-m1`, leading tags stripped, not fixed in the spec)

- w1-spec-r2p-m1
- w1-spec-r2p-m2
- w1-spec-r2p-m3
- w1-spec-r2p-m4
- w1-spec-r2p-n1
- w1-spec-r2s-m1
- w1-spec-r2s-m2
- w1-spec-r2s-m3
- w1-spec-r2s-m4
- w1-spec-r2s-m5
- w1-spec-r2s-m6
- w1-spec-r2s-m7
- w1-spec-r2s-n1
- w1-spec-r2s-n2

## STOPs

None. The brief's two faults from the previous folder (14 lines, not 16; tags stripped) are applied as the brief now states.

## Observations (not filed, no action taken)

- `scripts/spec-gate-mr-sitting.sh` has no row in the coordinator catalogs (`scripts/catalog/*.tsv`); the agent rules say a changed script updates its catalog row, but the brief names no catalog change, so none was made. The row is missing before this fold as well.
- A first `cat` with no input redirect hung in the shell and is still running as background task `b0gh3nyss`. It only ran `cat` and wrote nothing to the repo.

Counts: 0 Critical, 0 Important, 1 Minor (observation above, not filed)
