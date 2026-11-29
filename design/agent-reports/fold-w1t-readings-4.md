Authoring model: Claude Haiku 5.5 (claude-haiku-5-5)

# Fold report: W1T build readings 4 fix texts (11)

**Brief:** `coordinator/briefs/fold-w1t-readings-4.md`
**Fix file:** `/scratch/cache/arch-w1t-readings-4/fixtexts.txt` (architect Claude Opus 5.5, claude-opus-5-5)
**Worktree:** `/scratch/cache/wt-mr-w1t-build`, branch `build/w1t-tui` (PR mr#199 draft)
**Fold base (HEAD before fold):** `5ebbaabd6`
**Fold commit:** `fe114d0a2` `fold: W1T readings 4 fix texts (11)`, pushed to `build/w1t-tui` (`9b00beec0..fe114d0a2`)

## Method

- Preconditions: HEAD was `5ebbaabd6` and the tree was clean. `$HOME/.cargo/bin` was first in PATH.
- The 11 fixes were applied with the architect's applier `/scratch/cache/arch-w1t-readings-4/tools/apply.py`
  (run as `python3 -I`). Every anchor was found in the file by the applier. fold-check then verified
  each anchor occurs exactly once at the base.
- No edit or choice of my own was made. The text was not retyped or reflowed.

## Fixes (line numbers in HEAD after the fold)

| # | fixtexts line | File | HEAD lines (hunk) | Kind |
|---|---|---|---|---|
| 1 | 17 | `design/SPEC_w1t_mr_sitting_tui.md` | 231-233 | insertion after anchor line 230 |
| 2 | 27 | `design/PLAN_w1t_tui-coverage.tsv` | 190-192 | insertion after anchor line 189 |
| 3 | 37 | `design/SPEC_w1t_mr_sitting_tui.md` | 1120 | replacement (`ST-T-20` row) |
| 4 | 46 | `design/PLAN_w1t_tui.md` | 333-335 | replacement |
| 5 | 58 | `crates/mr-sitting/src/w1t_tests/steps.rs` | 447-450 | insertion |
| 6 | 72 | `crates/mr-sitting/src/w1t_tests/steps.rs` | 460 | replacement |
| 7 | 81 | `crates/mr-sitting/src/w1t_tests/steps.rs` | 468 | insertion |
| 8 | 91 | `crates/mr-sitting/src/w1t_tests/steps.rs` | 485-521 (deletion hunk at 543) | replacement |
| 9 | 204 | `design/SPEC_w1t_mr_sitting_tui.md` | 320-323 | insertion after anchor line 319 |
| 10 | 215 | `design/PLAN_w1t_tui-coverage.tsv` | 258-261 | insertion after anchor line 257 |
| 11 | 226 | `design/PLAN_w1t_tui.md` | 340-344 | replacement |

The "HEAD lines" column comes from the `git diff -U0` hunk headers of `5ebbaabd6..fe114d0a2`. The row-to-hunk mapping was
done by matching each anchor text to its hunk, so a row that is off by a few lines is a reporting slip, not a text slip.
The fold-check run is the authority on text.

## fold-check output (tail)

```
fold-check: gate ok (/scratch/cache/fold-check.jv4DMJ/gate.txt)
fold-check: red-1 ok (/scratch/cache/fold-check.jv4DMJ/red-1.txt)
fold-check: red-2 ok (/scratch/cache/fold-check.jv4DMJ/red-2.txt)
fold-check: red-3 ok (/scratch/cache/fold-check.jv4DMJ/red-3.txt)
fold-check: PASS (11 fixes, 4 files changed, 4 commands)
exit=0
```

Command outputs (each checked against its `expect:` line):
- gate: `spec-gate-w1t: 148 texts, 118 rows, 21 build items, 7 practice cases, 51/51 required tags; 0 miss(es)`
- red-1: `tsv-misses=0`
- red-2 (`ms_w1t_x_step_labels` fails at plan-k.txt as ruled): `red-as-ruled`
- red-3 (`cargo fmt --check` and `cargo clippy -D warnings`): `Finished`

Full output directory: `/scratch/cache/fold-check.jv4DMJ`; the run log is `/scratch/cache/arch-w1t-readings-4/fold-check-out.txt`.

## STOPs

None. Every old text was found exactly once. fold-check passed on the first run.

## Notes

- The brief says to push only `HEAD:refs/heads/build/w1t-tui`. This report is on that branch as its own commit. The
  Brian 2026-11-18 rule sends new agent reports direct to the default branch through `direct-push.sh`. That conflicts with this
  brief, so I followed the brief and pushed only to the build branch. The coordinator should decide whether the report also
  belongs on master.
- The applier does not check anchor uniqueness itself. fold-check did, and it passed.

Counts: 11 fixes, 0 Critical, 0 Important, 0 Minor (no findings, only STOPs listed above: none)
