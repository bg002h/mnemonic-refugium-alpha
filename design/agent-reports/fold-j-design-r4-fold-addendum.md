# Fold J design r4 fold: addendum (stop-question texts)

Branch `spec/fold-j`. Base `ce4e5863`, commit `ecab0ccc` (pushed). Owner
ruling 2026-10-13, "Accept both", on the two stop questions in
`fold-j-design-r4-fold.md`. Both texts were folded exactly as proposed there.

## Changes (`design/DESIGN_fold_J.md` only)

1. **N-2, AT15.** Added after the existing form: "Or, printed when
   `--hot-child` names a used letter and the hot parent fills no seat:
   "seed letter <L>, the hot child's new parent's, is already used by card
   <d> of this set's chain: …" followed by AT16's list form". Source column:
   "review r4 N-2 (owner 2026-10-13)". Marked "Changed by fold r4
   (2026-10-13): re-approve".
2. **AT77 parent-replaced form.** After "…a child of seat @<p>'s new seed"":
   "; for a parent that fills no seat, the form ends "a child of the new
   parent seed"". AT77 was already marked for r4.
3. **Status paragraph.** Removed "N-2 ruled to fold, held for its text (see
   the r4 fold report);".

## Points for the owner (no content choice made)

- The Status paragraph now lists neither N-2 nor the AT77 ending among the
  r4 items folded. This is the literal removal that was asked for. The
  commit message records both changes.
- AT77's source column does not cite the re-walk finding; it was left
  unchanged under the "touch nothing else" rule.

## Machine check

- AT ids by regex: 86 rows, 86 distinct, contiguous 1..86.
- Model ids and email in the note: 0 hits.
- "held for" note remaining: 0. r4 marks on AT15 and AT77: 2.
- Diff: `design/DESIGN_fold_J.md` only, 3 insertions, 4 deletions.

C / I / M / N: n/a (author addendum)
