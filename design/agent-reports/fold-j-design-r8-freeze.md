# Fold J design note: r8 I-1 completion and freeze (author report)

Branch `spec/fold-j`, base `f9af14b0`, head `182f9f9c` (pushed).

## Commits

1. `f5d9aefb` design (touches `design/DESIGN_fold_J.md` only):
   - §2.1 `--hot`/`--hot-on` bullet: audit I-d step 2 applied (the
     carry-over's no-key refusal names @<h>, its signer the hot device).
   - §7.2 conventions: audit I-d step 3 applied (KEY for a kept seat on a
     carry-over is its key at its unchanged path).
   - Status: r8 sentence and the freeze sentence added, run into the
     paragraph with a bold "**Pre-spec review r8**" lead, as the r1-r7
     sentences do.
2. `182f9f9c` FOLLOWUPS (touches `design/FOLLOWUPS.md` only):
   - r4 M-11: reopened (r8 I-1) and marked closed by `f5d9aefb`.
   - New entry `mr-fold-j-design-r8-must-decide` (`owed-to-spec`, owning
     phase J1 spec): I-2 to I-6, M-1 to M-9, N-1, N-2.

## Gate (also in the commit messages)

- Find-strings, whitespace-flexible: I-d step 2 matched once, step 3
  once, Status anchor once, FU r4 M-11 once.
- AT ids by regex `^\| AT[0-9]+ \|`: 88 rows, contiguous AT1-AT88.
- Added lines have no model ids and no email (grep found none).
- The fold commit touches the DESIGN file only. The FU commit touches
  FOLLOWUPS only.
- I-2 to I-6 summaries are r8's section headings verbatim (checked with
  grep -F).

## Notes (transcription choices, not design choices)

- r8's I-1 Fix text and the audit's I-d steps 2 and 3 are identical, so
  nothing differs to note.
- For the FU, I followed the owner's ruling ("reopen, mark closed by this
  commit") over r8's FU text ("keep closed, add corrective sha"). "This
  commit" is read as the DESIGN commit `f5d9aefb`.
- For "r8's one-line summary" of I-2 to I-6, I used each item's section
  heading.
- The new FU's Tier is `v0.1-nice-to-have`, matching every other fold-J
  FU entry.

## Left untouched (would need a ruling; the note is frozen)

- The Status paragraph still opens "DRAFT design note" and lists "Next
  steps: ... the one pre-spec review ...". Neither was changed.
- No §7.2 row was marked "re-approve". I-1 changes the §2.1 bullet and
  the §7.2 conventions prose only, not a table row.

## Stop questions

None.
