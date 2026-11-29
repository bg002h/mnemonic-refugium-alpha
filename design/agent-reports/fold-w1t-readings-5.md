Model: Haiku 5.5 (claude-haiku-5-5)

# Fold: W1T readings 5 fix texts (20)

Brief: /scratch/code/shibboleth/refugium-coordinator/coordinator/briefs/fold-w1t-readings-5.md
Fix texts: /scratch/cache/arch-w1t-readings-5/fixtexts.txt (20 fixes, base 512e8c464 at fold time)

## Fold commit

- Fold commit: e402573fc (`fold: W1T readings 5 fix texts (20)`), on build/w1t-tui, parent 512e8c464.
- Start state: HEAD 512e8c464, branch build/w1t-tui, tree clean. All 20 anchors found exactly once.
- A first fold commit (dd08d0241) was made and reset before any push. The applier I wrote
  spliced pure insertions from the anchor's start rather than the end of its line, which
  removed the anchor line in the TSV. fold-check caught it (extra-hunk, PLAN_w1t_tui-coverage.tsv).
  The commit was discarded with `git reset --hard 512e8c464`, the applier was corrected, and the
  fold was re-applied from the fix file. The pushed fold is the corrected one.

## Fixes applied (file, changed line ranges in the fold commit)

- crates/mr-sitting/src/w1t_tests/steps.rs: +391 (13 lines, after ms_w1t_hard_on_start); +605..+758 (154 lines, after ms_w1t_x_plate_state_by_words). 2 fixes.
- design/PLAN_w1t_tui-coverage.tsv: 5 fixes. Insertion of 6 TSV rows at 201 (T5.2, ms_w1t_x_no_skip_past_stale); replacements at 225-226 (T6 rows, add ms_w1t_x_no_skip_past_stale); 243-244 (T7.1 rows, add ms_w1t_x_plate_state_by_words).
- design/PLAN_w1t_tui.md: 11 fixes. Changed lines at 39, 120-121 (+2), 156, 164, 192, 256-257 (+2), 349-359 (+11), 381-383 (+3), 553, 559, 566.
- design/SPEC_w1t_mr_sitting_tui.md: 2 fixes. Insertion of 6 lines at 245; change at 1299.

Total: 20 fixes, 4 files, 212 insertions, 15 deletions.

## fold-check output tail

    fold-check: output dir /scratch/cache/fold-check.5T2zpq
    fold-check: gate ok (/scratch/cache/fold-check.5T2zpq/gate.txt)
    fold-check: red-1 ok (/scratch/cache/fold-check.5T2zpq/red-1.txt)
    fold-check: red-2 ok (/scratch/cache/fold-check.5T2zpq/red-2.txt)
    fold-check: red-3 ok (/scratch/cache/fold-check.5T2zpq/red-3.txt)
    fold-check: red-4 ok (/scratch/cache/fold-check.5T2zpq/red-4.txt)
    fold-check: PASS (20 fixes, 4 files changed, 5 commands)

Exit 0. red-2 (ms_w1t_x_no_skip_past_stale fails on the fold head at leg 1, "red-as-ruled") passed as the brief expects.

## STOPs

None. No anchor, old text or format question came up on the corrected fold.

Counts: Critical 0, Important 0, Minor 0, Nit 0
