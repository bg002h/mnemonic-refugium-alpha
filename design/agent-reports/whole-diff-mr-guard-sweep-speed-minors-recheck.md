# Re-check of the Minors/Nits fold: phase GS (guard-sweep speed)

**Range:** `453953b..fcd2094` (branch `claude/project-thread-rll0ki`); the fold is `fcd2094`, for `whole-diff-mr-guard-sweep-speed-r1.md`.
**Date:** 2026-10-06.
**Verdict:** **GREEN** (0 Critical / 0 Important).
**Counts:** Critical 0 / Important 0 / Minor 0 / Nit 0.

## Method

Read the whole fold diff and the touched files. Ran the GS rows at head (build env as specified, opt-level 2, never `--release`, nothing under `/tmp`):

- `mr-codec --lib gs_`: 3 of 3 passed.
- `mr-codec --test gs_items`: 6 of 6 passed.
- `mr-cli --test gs_items`: 3 of 3 passed.

Then I mutated the code in a scratch worktree `/home/claude/wt/gs-recheck`, since removed. Both memo mutations (the `Err` recomputed on every call) failed the new assertions:

- **open memo:** `open_somewhere` recomputes an `Err` on every call. It failed `gs_open_somewhere_memo_same_answers` at `tests/gs_items.rs:339`, "errors: an Err is memoised".
- **skeleton:** the skeleton `Err` arm re-enumerates. It failed `gs_skeleton_paths_equal_direct_enumeration` at `paths.rs:2352`.

## Findings: all resolved

- **M-1 (CI `regtest` gate): fixed.**
  - Verified through the GitHub API: run 37444316512 is `completed` / `success`, event `pull_request`, head `1b679eadaef775e7ff383329b9dca759e642f6ba`, branch `claude/project-thread-rll0ki`.
  - Job 112205338766 is "regtest (Bitcoin Core 31.1)" and succeeded.
  - The same run's cargo test (linux, windows), clippy, doc, fmt and vendor jobs are all `success`. The macOS job was `skipped`; neither the TRACE nor FOLLOWUPS claims it.
  - The TRACE and FOLLOWUPS text matches this exactly, including the head sha `1b679ea`.
- **M-2 (an `Err` memo was unpinned): fixed, and the pins bite.**
  - `tests/gs_items.rs`: in the "errors" case, `open_sweeps() == 1` after two calls.
  - `paths.rs`: on the wide fixture, `path_enumerations()` is 0 before, then two `member_paths_as` calls return `TooManyPaths`, then it is 1 and `skeleton_state == SkelState::Refused`.
  - Both counters are per-evaluator (`SlotCaches` atomics), so the rows are not racy under parallel tests.
  - Both mutations above fail them.
- **N-1 (report name): fixed.** FOLLOWUPS and PLAN now cite `whole-diff-mr-guard-sweep-speed-r1.md`, the real file.
- **N-2 (duplicate cases): fixed.** The three duplicate rows are removed and the array length goes from 18 to 15. Every remaining boundary case is intact: `Height` at MIN/4, -1, 0, 1, 2, 499,999,999, and `Time` at 499,999,999, 500,000,000, 500,000,001, and 2,147,483,647. The assertions after the table are unchanged.
- **N-3 (memo asked one slot per evaluator): fixed.** In the "never open" case, slot 0 on the same evaluator is compared with a fresh evaluator's answer, and slot s is asked again. A memo keyed without s would now fail there.
- **N-4 (golden diff hid trailing lines): fixed.** The diff now iterates `0..max(len)` and shows `<none>` for a missing line, so trailing additions or removals are listed. The panic message's line counts are unchanged. The N-4 gate-command point (`--all-features`) was cosmetic, and the fold does not change it. The fold leaves it as is, which is fine since the workspace defines no features.

## Adversarial checks

- **`paths.rs` against 1b679ea.** `git diff 1b679ea fcd2094 -- crates/mr-codec/src/paths.rs` equals the fold's own diff (the 453953b..fcd2094 patch is identical). It is 13 insertions and 4 deletions, all inside `mod tests` (opens at line 2062):
  - the added Err-memo assertions;
  - the table shrinking from 18 to 15.
  
  Nothing from 1b679ea's `paths.rs` was lost, and no non-test line changed.
- **`mr-cli/src`.** No change. `git diff --stat 1b679ea fcd2094 -- crates/mr-cli/src crates/mr-codec/src` shows only `paths.rs` (test module).
- **Code paths.** The fold touches files only in `crates/mr-cli/tests/gs_items.rs`, `crates/mr-codec/tests/gs_items.rs`, `crates/mr-codec/src/paths.rs` (tests), `design/{FOLLOWUPS,PLAN,TRACE}`, plus the r1 report from 453953b. No non-test code path changed.
- **Assertions.** No assertion is weakened or tautological: the changes only add assertions, remove exact duplicates, or widen the diff printer. The golden comparison itself (`got != want`) is untouched.

## Verdict

GREEN. Counts: C 0 / I 0 / M 0 / N 0.
