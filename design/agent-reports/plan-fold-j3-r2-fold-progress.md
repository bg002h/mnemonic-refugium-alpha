# J3 plan review r2 fold: progress (resume file)

Brief: `refugium-coordinator/coordinator/briefs/plan-fold-j3-r2-fold.md`.
Branch `plan/fold-j3` (start head `6bd65e6e`), base master `1ae6382c`.

## Approach
As the r1 fold: edit the parts in `/scratch/code/shibboleth/mr-j3-parts/`
(backup `mr-j3-parts.pre-r2-fold`), scripts in `mr-j3-parts/r2-fold/`,
re-assemble with `assemble.py`, replay in
`/scratch/code/shibboleth/mr-j3-r2fold-replay` (toolkit twin
`mt-j3-r2fold-replay`). Code and rows measured first in the dev worktree
`/scratch/code/shibboleth/mr-j3-r2-dev` (the r1 replay head `2dc2f49c`).

## Status
- [x] Commit 1 `b34c671c`: FOLLOWUPS deferral (4 entries, 12 items, `r2-fold/defer_minors.py`).
- [x] Dev: all three fixes applied at `2dc2f49c`: `4202 tests run: 4202 passed, 34 skipped`;
  fmt, clippy, rustdoc 0 (`r2-fold/dev.diff`). Mutations (`r2-fold/mut.py`, `mut-results.txt`):
  G M26 (`k_rest` = k): thresh leg fails (+ `fj3_destroyed_at43_path_words`); M28: only
  `fj3_retired_hot_no_line`; `Item::Hot => {}`: only `fj3_destroyed_item_lines`; M18 restated
  on G2: 9 rows fail incl. the two H rows. Pre-fold H1/H3 with the new leg: only
  `fj3_compute_renumbered_shape` fails ("2 of {B, C}").
- [x] HK-tail I-1, L-V I-1, L-V I-2 ported (`r2-fold/port.py`), plan-owned TRACE and FOLLOWUPS
  (`r2-fold/planowned_r2.py`); quote check 0 new / 0 stale; plan re-assembled (25,026 lines).
- [x] Replay 1 (`r2-fold/replay1.log`, per-step logs `r2-fold/replay-gate/`), fresh worktree
  `/scratch/code/shibboleth/mr-j3-r2fold-replay` (KEPT for r3), toolkit `mt-j3-r2fold-replay` (KEPT):
  every step `step-ok`; step 11 nextest 4202/4202, rows 188/188, `14 188`, regtest 31/31, quote
  0 new / 0 stale, B 25; step 12 T 19, pages 26/0, guard/audit 0, flag-lint 12/0, pdf 0. §2 `14 True`.
- [x] Counts refreshed (`r2-fold/refresh_counts.py`), §7 (`r2-fold/port_s7.py`); `blocks_equal.py`:
  276 edit / 48 sh blocks equal.
- [ ] Commit 2, report (commit 3), remove dev worktree and r1 replays.

## Decisions made (plan §3.1 D20)
- HK I-1 (a) the walk is step G's G2, not L's; (b) leg's card built inline (`two_seats` private);
  (c) M18 restated on G2; (d) stop question and *Not covered* follow.
- Only HK I-1 is a behaviour change: one `mr-fold-j3-build` line, B25 (GH).

## Next command
Commit 2 (`plan: J3 review r2 fold (0 C / 3 I)`), then write `plan-fold-j3-r2-fold.md` (commit 3).
