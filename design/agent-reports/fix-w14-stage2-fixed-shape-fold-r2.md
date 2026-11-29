# FIX fold r2 (transcription fold) report

Author: Haiku 5.5 at high (transcription-fold TRIAL). Brief: `coordinator/briefs/w14-stage2-fixed-shape-fix-fold-r2.md`.
Worktree: `/scratch/code/shibboleth/mr-w14s2-fixed-shape-fix`, branch `fix/w14-stage2-fixed-shape`, base `7d1b4918`.
Commit: `495e42db` (fold only; not pushed).

## Edits (line numbers after the fold, `design/FIX_w14_stage2_fixed_shape.md`)

1. Lines 525-526 (r2 I-1 item 1): `member … --as descriptor` line now carries `--seat-check SEATCHECK_1`; the wrapped continuation line is re-flowed as the brief gives it.
2. Lines 527-528 (r2 I-1 item 2): `--shape 1` line now carries `(the \`member\` command keeps its \`--seat-check SEATCHECK_1\`)` and wraps to a 3-space continuation line.
3. FOLLOWUPS: new entry `w14-stage2-fixed-shape-fix-r2-deferred-minors` at line 765, inside the `~~~markdown` block (closing fence follows it). Fields as in the brief (Surfaced, Items, Owning phase, Status) plus `Tier: v0.1-nice-to-have` copied from the r1 entry's field list, as the brief instructs.

## Check outputs

1. `grep -c -- '--as descriptor --seat-check SEATCHECK_1'` -> 1
2. `grep -c 'the \`member\` command keeps its \`--seat-check SEATCHECK_1\`'` -> 1
3. Six quoted strings from the r2 report, each counted in `design/agent-reports/fix-w14-stage2-fixed-shape-r2-scoped.md` -> 1 each (python substring count, equivalent to `grep -cF` for single-line strings)
4. `git diff --stat`: 1 file changed, 20 insertions, 3 deletions. `git diff --check`: clean.

## STOPs

None. Brief texts applied verbatim; the only structural choice was copying the `Tier` field, which the brief itself directs.
