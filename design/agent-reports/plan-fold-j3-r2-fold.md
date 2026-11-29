# J3 build plan review r2 fold: record

Brief: `refugium-coordinator/coordinator/briefs/plan-fold-j3-r2-fold.md`.
Branch `plan/fold-j3`, base master `1ae6382c`. Commits: 1 `b34c671c`
(FOLLOWUPS: the r2 Minors and Nits deferred); WIP `559c7dff`; 2
`16a0fe1e` (`plan: J3 review r2 fold (0 C / 3 I)`). Plan
`design/PLAN_build_fold-j3.md`: 25,037 lines, 276 edit blocks. FJ3 stays
**188**, TRACE Total stays **3,517** (step 1.4's count; no new row, only
legs). Replay: **PASS** (first run).

## Method

As the r1 fold. A dev worktree of the r1 fold's replay head `2dc2f49c`
(`/scratch/code/shibboleth/mr-j3-r2-dev`, now removed) took all three
fixes: `4202 tests run: 4202 passed, 34 skipped`; fmt, clippy (1.85.0) and
rustdoc 0 (`design/plan-fold-j3-parts/r2-fold/dev.diff`). The mutations ran
there against every `fj3_` row (`r2-fold/mut.py`, `mut-results.txt`).
`r2-fold/port.py` ported the changes into the parts: the three rows are
whole functions from the dev tree; H1 and H3 are as the dev tree. The
script asserts that H3's block equals the dev `sweep.rs`.
`r2-fold/planowned_r2.py` does the TRACE and FOLLOWUPS edits. The plan was
re-assembled with `assemble.py`.

## Per Important

- **HK-tail I-1 (folded).**
  - Edits:
    - H3's `at48_line` takes `words(slot, path)` =
      `lost::path_key_words(card, k, slot, path)` at its three calls, and
      no longer reads `shape`, `map` or `root`.
    - H1's `h_path_words` and `h_parts` are deleted.
    - H-D2 is rewritten, along with H1's <path> prose, the
      `fj3_at48_text` row cell, the stop question's name list and
      *Not covered*.
    - `fj3_compute_renumbered_shape` gains the thresh leg:
      `wsh(thresh(2,pk(@0),s:pk(@1),sln:after(1001000)))`, seats B and C,
      `ms1@1 --held @0`. Its one AT48 line is "…Its 1 of {B, C} path opens
      to you at height 1,001,000; then sweep it with `mr member <strings>
      --network testnet --epoch E --slot S --for-spend --compromised
      --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES
      KIT_SEAT_CHECKS`."
    - TRACE's case text is extended to match.
    - A new `mr-fold-j3-build` line is closed by B25 (GH), and §2's table
      gains a row.
  - Mutations, each killed:
    - G's M26 (`k_rest = usize::from(*k)`): this row and
      `fj3_destroyed_at43_path_words` fail.
    - The pre-fold H1 and H3 with the new leg: only this row fails, and
      it prints "2 of {B, C}".
    - M18, restated on G2's `multi` arm: 9 rows fail, among them
      `fj3_compute_renumbered_shape` and `fj3_at48_shortfall`.
- **L-V I-1 (folded).** `fj3_retired_hot_no_line` gains the report's leg:
  HN with its kept-hot-seat successor, `hot --held @0`, exit 0, and no
  "is retired" line. The Kills cells in §4.3 and in V's table now say that
  this leg kills M28. TRACE's case text is extended to match.
  - Mutation, killed: M28 (the guard made `if true`). Only this row fails.
- **L-V I-2 (folded).** `fj3_destroyed_item_lines` (homed G) gains the
  report's leg: HN, `--destroyed hot --held @0` and `hot --held @0,@1`,
  with no "seat @2 (hot): assumed safe, since you did not name it". The
  Kills cells in §4.3 and in G's table are updated, and so is TRACE.
  - Mutation, killed: `Item::Hot => {}`. Only this row fails.

## Decisions beyond the reports (for r3 to check; plan §3.1 D20)

1. HK I-1: `path_key_words` is step G's (edit G2), not step L's as the
   report says. H-D2 and the prose name G2. Consequence: none, because H
   follows G.
2. HK I-1: the leg builds its card inline from `two_seats`' arguments,
   because `two_seats` is private to `fj3_common`. Consequence: no edit to
   `fj3_common`.
3. HK I-1: M18 is restated on G2, since H1's walk is gone. It is still
   killed by both H rows that named it.
4. HK I-1: H's stop question drops `h_path_words` and `h_parts`, and its
   *Not covered* now names G2's walk and the thresh leg.
5. Only HK I-1 changes what the build prints, so only it gets a FOLLOWUPS
   `owed-to-build` line (B25). L-V I-1 and I-2 add legs to rows whose
   lines are already owed.

## Minors and Nits

All 12 are filed `deferred-minor` in commit 1, in four entries
(`mr-fold-j3-plan-r2-<slice>-deferred-minors`).

## Gate

The replay ran on a fresh worktree of `1ae6382c` with this PR's five design
files committed (`fc604a2b`), in `/scratch/code/shibboleth/mr-j3-r2fold-replay`,
**kept for r3**. Every step's `sh` blocks ran verbatim. The log is
`r2-fold/replay1.log`, with per-step logs in `r2-fold/replay-gate/`.

- **Step 0:** `9` ANSWERED. Base `4012 tests run: 4012 passed, 35 skipped`.
  Quote check 0 new / 0 stale.
- **Step 1:**
  - D 14, R 92, E 19 applied.
  - Total 3,329 → 3,517, `FJ3: 188 [0, 47, 3, 125, 9, 1, 3]`.
  - 189 `fn fj3_`.
  - RED `4200 tests run: 3999 passed, 201 failed, 36 skipped`.
- **Steps 2 to 10:** each `step-ok`. Passed counts: M 4014, L 4015,
  V 4053, O 4083, G 4114, S 4146, H 4164, K 4181, P 4202.
- **Step 11:**
  - B 25 edits applied.
  - nextest `4202 tests run: 4202 passed, 34 skipped`; doc tests ok.
  - fmt, clippy (the 1.85.0 PATH) and rustdoc all exit 0.
  - Quote check `… (189 pieces: 0 new, 189 allowlisted); 0 stale`; its
    tests OK. The `plan-edits` tests are OK.
  - vendor-freshness OK; both identities match.
  - `14 188`; the J3 rows give `188 tests run: 188 passed`.
  - Regtest (bitcoind 31.1) `31 tests run: 31 passed`.
- **Step 12 (toolkit `16ba5bbf`):**
  - T 19 edits applied; `flags-checked`.
  - `pages: 26 checked, 0 differ`.
  - Guard 0, `make audit` 0.
  - doc-flag-lint `12 passed, 0 failed`.
  - pdf 0.
- **Step 13:** not run (it opens PRs).
- **Other checks:**
  - The §2 check gives `14 True`.
  - `blocks_equal.py`: the committed plan's 276 edit blocks and 48 `sh`
    blocks equal the replayed file's.
  - §7 is updated (`r2-fold/refresh_counts.py`, `port_s7.py`).

**The replay's commits (kept for r3):**

| Step | Commit |
|---|---|
| 0 | `fc604a2b` (base + design files) |
| 1 | `83693c7b` |
| 2 | `48bead17` |
| 3 | `1980ba0c` |
| 4 | `e2637faa` |
| 5 | `086262a8` |
| 6 | `46eb62fb` |
| 7 | `7eee655e` |
| 8 | `7038c9a8` |
| 9 | `344102f1` |
| 10 | `8558d941` |
| 11 | `137b7896` |
| 12 | toolkit `/scratch/code/shibboleth/mt-j3-r2fold-replay` `552895f5` |

The built binary is `/scratch/code/shibboleth/mr-j3-r2fold-replay/target/debug/mr`
(`mr 0.1.0-dev (8558d941-dirty)`), built during step 11.

## Not covered

- AT48 <path> for a `thresh` of sub-policies or a `tr()` key path: no row
  reaches either.
- Prose and the manual's prose are not checked.
- CI's macOS job.
- No independent review of this fold has run.

No new Critical or Important found.
