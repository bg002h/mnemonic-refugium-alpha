# Fold: W1T readings 7 fix texts (3)

Model: Haiku 5.5, claude-haiku-5-5

Brief: briefs/fold-w1t-readings-7.md (coordinator). Fix texts: /scratch/cache/arch-w1t-readings-7/fixtexts.txt (architect, Claude Opus 5.5, claude-opus-5-5).

Pre-checks: HEAD was 516b2162b, tree clean, `$HOME/.cargo/bin` first in PATH.

Fold commit: 7e01d5bfe `fold: W1T readings 7 fix texts (3)`

Note: `scripts/fold-check.sh` verifies a diff and does not apply fixes. The three fixes were applied by a small helper (scratchpad `apply-fixes.py`) that required each anchor to occur exactly once and each old text to occur exactly once, with the anchor inside old for replacements; it applied all three without a miss. Only the two files named in the fixtexts were touched. The code files (m5-code.diff, hot-fixes.diff, probe-tests.diff, plan-hotq2.txt) were not applied.

## Fixes applied

1. `design/SPEC_w1t_mr_sitting_tui.md` lines 354-361: pure insertion after the line holding `are the \`random bits\` change; until those are complete the kept method and draws stay.` (blank line, then the `Phone wallet` paragraph ending `(build readings 7, ruled by the architect 2026-11-19).`).
2. `design/SPEC_w1t_mr_sitting_tui.md` line 1316: replacement of the `ms_w1t_back_hot_words_kept` row (§T7.1, §T7.3 (I-4)) with the build-readings-7 frame and expectation text.
3. `design/PLAN_w1t_tui-coverage.tsv` lines 287-294: insertion of eight T7.3 rows after the `random bits` row, each `covered by ms_w1t_back_hot_words_kept`.

## fold-check

Command: `FOLD_CHECK_OUT=/scratch/cache/fold-check-w1t-readings-7 bash scripts/fold-check.sh /scratch/cache/wt-mr-w1t-build 516b2162b /scratch/cache/arch-w1t-readings-7/fixtexts.txt`
Log: /scratch/cache/fold-check-w1t-readings-7.log

Output tail:
```
fold-check: red-1 ok (/scratch/cache/fold-check-w1t-readings-7/red-1.txt)
fold-check: red-2 ok (/scratch/cache/fold-check-w1t-readings-7/red-2.txt)
fold-check: red-3 ok (/scratch/cache/fold-check-w1t-readings-7/red-3.txt)
fold-check: PASS (3 fixes, 2 files changed, 4 commands)
```
Gate (spec-gate-w1t): `148 texts, 118 rows, 21 build items, 7 practice cases, 51/51 required tags; 0 miss(es)`.
red-1: `plan-misses=0`. red-2: `design/SPEC_w1t_mr_sitting_tui.md:2 design/PLAN_w1t_tui-coverage.tsv:1`. red-3: `1`.

## STOPs

None.

Counts: Critical 0, Important 0, Minor 0, Nit 0
