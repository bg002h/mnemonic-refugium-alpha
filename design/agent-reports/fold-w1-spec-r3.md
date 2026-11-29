# Fold report: W1 spec r3 FINAL, both loops (transcription)

Model: Claude Haiku 5.5 (claude-haiku-5-5), agent type `folder`. Brief: `briefs/fold-w1-spec-r3.md` (coordinator repo).
Worktree: `/scratch/cache/wt-mr-refugium-os`, branch `design/refugium-os`, head before fold 126c5110f.
Fold commit: 21e95c6eb (spec, gate, FOLLOWUPS). Pushed to `design/refugium-os`.

## Fix texts applied
Each old text was checked to occur exactly once before replacement. Replacements are in-line, so no spec line numbers moved.

1. S I-1, §11.2 step 3: applied at `design/SPEC_mr_sitting.md` L619 (new text from brief line 15).
2. S I-1, row `ms_sit_plate_wrong_passphrase`: applied at L1473, third and fourth cells (brief line 19).
3. S I-1, row `ms_verify_grown_mismatch`: applied at L1493, third and fourth cells (brief line 23).

## FOLLOWUPS lines (15 in all, inserted in `design/FOLLOWUPS.md`)
- `w1-bi-24` (owed-to-build): inserted directly after `w1-bi-23`, text from brief line 27.
- After `w1-spec-r2s-n2` (end of file), one deferred-minor line each:
  - P (review-w1-phase0-r3, phase "W1 phase 0 build review"): `w1-spec-r3p-m1`, `w1-spec-r3p-m2`, `w1-spec-r3p-m3`, `w1-spec-r3p-n1`, `w1-spec-r3p-n2`.
  - S (review-w1-sitting-r3, phase "W1 build review"): `w1-spec-r3s-m1` .. `w1-spec-r3s-m7`, `w1-spec-r3s-n1`, `w1-spec-r3s-n2`.
- P tags stripped (all five P lines had one): "(pre-fold, 2fb215d9a, Opus 5.5 medium)" from M-1, "(pre-fold)" from M-2 and N-1, "(38f63c662 Sonnet 5.5 medium, §14.10 / B49 STOP-8 scope)" from M-3, "(d389a8b1d, Opus)" from N-2. S lines had no tags. No Minor was fixed in the spec.

## Gate
Check 16 was added to `scripts/spec-gate-mr-sitting.sh` directly after check 15, in its style (`trow`, "fold r3: " miss texts, the print line from the brief).

RED first, before any spec edit (check 16 present, spec still old), `bash scripts/spec-gate-mr-sitting.sh`:
```
14:MISS: fold r3: §11.2 step 3 lacks 'a grown key §10 gives none and the phone wallet seed: no passphrase prompt'
15:MISS: fold r3: ms_sit_plate_wrong_passphrase does not name Seed B (alice, creator) without 'D passphrase'
16:MISS: fold r3: ms_verify_grown_mismatch lacks key B passphrase `x`
17:fold r3: §11.2 step 3, ms_sit_plate_wrong_passphrase and ms_verify_grown_mismatch checked
19:RESULT: FAIL (3 misses)
```

RED with fix text 2 reverted in a scratch edit (restored afterwards; restored file compared byte-for-byte and GREEN again):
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
MISS: fold r3: ms_sit_plate_wrong_passphrase does not name Seed B (alice, creator) without 'D passphrase'
fold r3: §11.2 step 3, ms_sit_plate_wrong_passphrase and ms_verify_grown_mismatch checked
vectors: §9.6 equals sitting_vectors.py output
RESULT: FAIL (1 misses)
```

GREEN on the final tree (`bash scripts/spec-gate-mr-sitting.sh`, exit 0):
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
vectors: §9.6 equals sitting_vectors.py output
RESULT: PASS (0 misses)
```

## Notes and STOPs
- No STOP was raised. Every text, anchor, id and phase was taken from the brief; no choice was made.
- Note for the controller: the brief's FOLLOWUPS form is "<text>. Surfaced: ...". Fourteen of the findings already end in a period, so those 14 lines read "...<period>. Surfaced:" (double period). The format was applied literally, not tidied, as the brief requires. Lines affected: all 14 `w1-spec-r3p-*` and `w1-spec-r3s-*` lines whose finding text ends with "." (grep for `\.\. Surfaced`).

Counts: 0 Critical, 0 Important, 1 Minor (the double period above, a format note).
