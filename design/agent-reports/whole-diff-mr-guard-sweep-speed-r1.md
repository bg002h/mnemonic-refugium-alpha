# Whole-diff adversarial review r1: phase GS (guard-sweep speed)

**Range:** `a18bc66..1b679ea` (branch `claude/project-thread-rll0ki`; `a18bc66` = `origin/master`). Code commits: RED `98b22d2`, GREEN `07587e8`, docs `b8351aa`, phase close `1b679ea`.
**Date:** 2026-10-06.
**Reviewer:** the mandatory independent whole-diff review (post-implementation). Read-only on code. The mutations below ran in a scratch worktree `/home/claude/wt/gs-review`, which was removed afterwards.
**Verdict:** **GREEN**.
**Counts:** Critical 0 / Important 0 / Minor 2 / Nit 4.

## What I read

- `CLAUDE.md`, `design/PLAN_mr_guard_sweep_speed.md` (revision 2), and `agent-reports/R0-mr-guard-sweep-speed{,-r2}.md`.
- The whole diff:
  - `crates/mr-codec/src/{eval.rs,guard.rs,paths.rs}`;
  - `crates/mr-codec/tests/gs_items.rs` and `crates/mr-cli/tests/gs_items.rs`;
  - the six `gs__*` snapshots;
  - the TRACE GS section, the counts table and the build log;
  - FOLLOWUPS.
- The code around the change, at head and at base:
  - the old `member_paths_as`;
  - `Walker`, `Partial::merge`, `thresh` and `enumerate`;
  - `Evaluator::build` and its only constructor (`eval.rs:602`);
  - `open_test`, `unneeded_consent_warning` and `par.rs`;
  - every `open_somewhere` and `for_each_ordered` call site.

## What I ran

The build env was `CARGO_TARGET_DIR=/home/claude/cargo-target CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 TMPDIR=/home/claude/tmpdir`, at opt-level 2 and never `--release`.

1. **The 12 GS rows by exact name, at head:** 3 + 6 + 3 = 12 ran, 12 passed.
2. **The snapshots are really the base's.** I re-ran `mr-cli --test gs_items` with `MR_GS_BASELINE_BIN=/home/claude/tmpdir/mr-9df167e`, so the base binary rewrote all six snapshots. Afterwards `git status` was clean, so the committed bytes are what `9df167e` prints. `git diff 9df167e a18bc66 -- crates Cargo.toml Cargo.lock` is empty, so the base binary also stands for `a18bc66`.
3. **The goldens really compare.** I changed `open: yes` to `open: no` in `gs__decode_marked_out.txt` and appended a byte to `gs__create_height31_err.txt`. Both rows then FAILED, with "differs from 9df167e"; verify stayed ok.
4. **Code mutations**, one at a time, each running the 12 rows:

| Mutation | Rows that fail |
|---|---|
| open memo keyed on slot 0 for every in-table s (`guard.rs:1427`) | 4, 8, 11, 12 |
| one skeleton cell for both forms (`cells[0]`) | 1, 3, 4 |
| `Skeleton::at` does not re-value `unclamped` | 1 |
| `afters.dedup_by_key((path, kind, val))`: an equal-valued second lock on one path is not re-valued | 1 |
| the open memo stores only `Ok` (an `Err` is recomputed on every call) | **none** (see M-2) |

5. **TRACE counts, checked by script.** Every row of "Counts per phase" sums its D…A columns to its Rows. The column sums equal the Total row: 2353 / 99 / 751 / 125 / 524 / 226 / 213 / 415.
6. **TRACE row names.** Each of the 12 GS row names occurs as exactly one `fn <name>(` in `crates/`, and the GS table has exactly 12 rows.
7. **The bench claims.** For `bench-final-{1,2,3}` and `bench-gs-head-1`, the 20 scripted files per run are byte-identical (`cmp`) to `bench-base`. The only files that differ are the base directory's two ad hoc extra decodes (`h31-all.dec.*`, `h31-d16k-all.dec.*`), which the scripted runs never produce.
8. **The gate logs** (`/home/claude/gs-gate/`, run on `b8351aa`; `1b679ea` changes only TRACE):
   - 3,030 passed, 0 failed, 31 ignored, with no `FAILED` or `panicked` line;
   - fmt, clippy and doc all exit 0.

## Equivalence: what I checked and found exact

- **The skeleton equals the direct enumeration.**
  - In the walk, `value` is read only in `Walker::lock`'s `After` arm, now `after_fields`.
  - `origin`, `node` and `kind` come from the node, not the value.
  - `cross` and `check_count` count partials.
  - `thresh` keys on lock node ids and leaves.
  - `merge` keys on node ids.
  - The final sort is on `(keys, leaves)`.
  - So the path set, the order and `TooManyPaths`/`Md(...)` do not depend on the epoch. `Skeleton::at` re-values exactly the three epoch fields, with the same `after_unclamped` and `after_fields`.
- **Error order.** `member_paths_checks` is the old prefix verbatim: range, `NoEpochAxis`, epoch gone, `shape_tree`, `InvalidMember`. The cell is read only after it, so a cached `Err` (`Refused`) is returned only where the direct code would reach the same enumeration error.
  - Slot 0 and other slots share one code path.
  - `skeletons.get(s)` returning `None` is unreachable once the range check has passed, because `SlotCaches::new(shapes.len())` and `slot_count` agree.
- **Clamp flips, time against height, equal-valued afters, and the `Open`/`Added`/`Deadline` origins** are all covered by the oracle row (row 1), and the mutations above show it catches a missed re-value.
- **The duplicate-id fallback.** `after_nodes` records every node's id, so any repeat gives `Ok(None)`, and the direct code then runs on every call. Row 3 pins this, and mutating it fails (the implementer's own check).
- **Memo keys.**
  - The skeleton's inputs are `shape_tree(s)`, `template_id_limit`, `opened_ids(s)` and `collapse`. All are fixed by `build` or by the cell index.
  - `open_somewhere` takes no tip, lead, verb, horizon or `--check-all-epochs`. It reads only the evaluator and s.
  - Every verb builds its own `Evaluator`, so `create`, `upgrade`, `decode` and `verify` cannot share an entry.
  - No `&mut self` method or `&mut Evaluator` exists, and `Evaluator { … }` is constructed once (`eval.rs:602`). So no clone can see a stale entry.
  - During `build`, before the final `Arc` exists, the cache is an empty `Arc::default()`. The lookups then miss and fall back to the direct code, harmlessly.
- **Concurrency.** `par` spawns scoped threads per sweep (no pool), so a blocked `get_or_init` cannot starve a pool.
  - An open cell's initialiser reaches only skeleton cells, through `open_test` → `member_paths`.
  - A skeleton initialiser reaches nothing.
  - So there is no re-entrancy and no lock cycle; the reorder memo's `Mutex` is never taken inside a cell initialiser.
  - Panics leave the `OnceLock` empty, and `par` re-raises them in order.
- **Hooks and secrets.**
  - Non-test builds gain only two `#[doc(hidden)] pub` readers and two Relaxed `fetch_add`s, as the plan sanctions.
  - `member_paths_direct`, `skeleton_state` and `SkelState` (including the new `Refused` state) are `#[cfg(test)]`.
  - `Debug for Evaluator` is unchanged (`finish_non_exhaustive`), and row 7 pins it.
  - No key material is cached.
- **Printed text.** There is no change under `crates/mr-cli/src`, no new `Error` variant and no new message, so no manual mirror is needed.
- **Wall clock and CRLF.**
  - `crates/*/src` has no clock read (no `SystemTime`, `Instant::now` or `UNIX_EPOCH`).
  - The create golden passes `--height 1000000 --time 1900000000` (`m13a_common::Cr`), and its dates derive from those values.
  - decode and verify run on testnet, where heights are not dated.
  - The snapshots are `text eol=lf` (`git ls-files --eol`: `i/lf w/lf`), and both sides are `\r\n`-normalised.
  - Neither `<rows>` nor `<scratch>` occurs in any output, so no path leaks into a golden.

## Findings

### Critical

None.

### Important

None.

### Minor

**M-1. Gate step 8 (the `#[ignore]`d Bitcoin Core rows) is not satisfied at phase close.** `design/TRACE_mr_v0_1.md:5244`, adjustment 8.
- **What is wrong.** Plan gate step 8 (R0 M-4) requires the phase-close commit to cite a green CI `regtest` job on the branch head, or Brian's `scripts/regtest-spend/run.sh` result, and says "Unaffected" is not enough. `1b679ea` cites neither. It defers the step to "the PR's CI or Brian's run", because `ci.yml` does not run on this branch.
- **Why it is only Minor.** The deferral is stated openly, the cloud cannot fetch Core, and the bench and the goldens show byte-identical output.
- **But.** Repo `CLAUDE.md` makes this a phase-close gate from M14 on.
- **Fix.** Before merge, run the PR's CI `regtest` job, or Brian's run, on the head that merges. Then append its run id or URL to "GS phase close" in TRACE, and to the FOLLOWUPS `mr-guard-sweep-speed` Status, before the owner closes the entry.

**M-2. No row pins that an `Err` is memoised.** `crates/mr-codec/src/guard.rs:1427` and `crates/mr-codec/src/paths.rs:796`; the rows are at `crates/mr-codec/tests/gs_items.rs:319-341`.
- **The evidence.** I mutated `open_somewhere` to store only `Ok` and recompute every `Err`. All 12 rows still passed.
- **Why.** The `Err` case of `gs_open_somewhere_memo_same_answers` compares values only, and `gs_open_somewhere_sweeps_once_per_slot` uses fixtures that never err.
- **The same gap for skeletons.** No row counts enumerations on the `TooManyPaths` (`Refused`) skeleton, so a cell that recomputed its `Err` would also go unnoticed.
- **Impact.** The behaviour is unaffected, because the recomputed `Err` is equal. But D2's stated performance property ("Errors are memoised too") is unpinned and could regress silently.
- **Fix:**
  - in the memo row's `"errors"` case, assert `e.open_sweeps() == 1` after `first` and `second`;
  - in the oracle row (or a small library row), after two `member_leaf_paths`/`member_paths_as(…, false)` calls on the wide-thresh fixture, assert `path_enumerations() == 1` and `skeleton_state(0, false) == SkelState::Refused`.

### Nit

**N-1. The whole-diff report name the docs cite does not match the file.** `design/FOLLOWUPS.md:1070` and `design/PLAN_mr_guard_sweep_speed.md:795` cite `agent-reports/whole-diff-mr-guard-sweep-speed.md`, but this report is `whole-diff-mr-guard-sweep-speed-r1.md`. **Fix:** cite the `-r1` name (or "`whole-diff-mr-guard-sweep-speed*.md`") in the FOLLOWUPS Status when this review is folded.

**N-2. `gs_after_fields_matches_inline_formula` repeats three cases.** `crates/mr-codec/src/paths.rs:2412-2431`: the 18-entry table has `(Height, 0)` at :2415-2416, and `(Time, 499_999_999)` and `(Time, 500_000_000)` twice (:2425/:2428 and the next lines). Every boundary point the plan lists is still covered, so this is only padding. **Fix:** drop the three duplicates and make the array 15 entries long.

**N-3. `gs_open_somewhere_memo_same_answers` asks only one slot per evaluator.** `crates/mr-codec/tests/gs_items.rs:329-341`. So a memo keyed without s passes this row; it is caught only by rows 4 and 8 and the decode/verify goldens (mutation 1 above). **Fix:** in the `"never open"` or `"open, then errors"` case, also ask slot 0 on the same evaluator, before and after slot 1, and compare each with a fresh evaluator.

**N-4. The gate deviates from the plan in two cosmetic ways.**
- **The commands.** The phase close ran `cargo clippy` and `cargo doc` without the plan's `--all-features` (plan :771-772). The workspace defines no features, so the result is the same; name the deviation in the log, or use the plan's command.
- **The snapshot diff message.** The golden helper's diff (`crates/mr-cli/tests/gs_items.rs:99-104`) zips the two outputs line by line. So a change that only adds or removes trailing lines fails with the line counts but lists no line. Lines past the shorter side could be listed too, for example with `zip_longest` or a pad with `""`.

## Summary

- **Code.** The GREEN code is exact. The skeleton re-values precisely the three fields that depend on the epoch, behind the unchanged checks and in the unchanged order. The open memo wraps a pure function of (evaluator, s). The caches are shared only by clones with identical inputs. There is no deadlock or re-entrancy path.
- **Evidence.** The goldens really compare against bytes the base binary still reproduces. The TRACE table sums and the row names check out. No printed text changed.
- **What remains.** Two Minors: a deferred process gate, and an unpinned performance property. Neither is a correctness defect.
