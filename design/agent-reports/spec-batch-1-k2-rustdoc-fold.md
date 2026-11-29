# Spec PR 89: rustdoc fold (author addendum to spec-batch-1-k2-m1-fold.md)

Branch `spec/batch-1-k2-summary`: `306bc7b0` to `b85a84d6`, one fold commit,
pushed. The commit was pushed first as `d156404e`, without the §9.7 bullet
(an index slip on my side). I amended it and force-pushed with a lease
pinned to `d156404e` within the same minute. PR 89 is still a draft.

This fold follows the controller's 2026-10-13 ruling on my rustdoc question.

**Correction to the M-1 report.** That report said the base `fada29c5` has 9
rustdoc errors. It has **7**. I miscounted from the log: 14 errors after Q
minus 7 that Q adds. Re-measured here before step D, the 7 are:

- six unclosed HTML tags in `shape_summary_line`'s doc: `k`, `x`, `e`, `s`,
  and `path` twice;
- one private intra-doc link in `shape_summary_paths`'s doc.

## What changed (design/PLAN_build_batch-1.md only)

1. **Q's doc comments.**
   - Edit Q2: `A "<k> of" list` becomes ``A `"<k> of"` list``.
   - Edit Q3: the same change in `Within`'s doc and in `grouped`'s doc
     (those two lines are re-wrapped). In `list_words`'s doc, `"<k> of"`
     and `"<k> of {<m>, <m>, …}"` go in backticks.
   - This is the 3e9e2be7 style: the quoted placeholder string inside
     backticks.
2. **J3 gets CI's exact command:**
   `RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features`,
   logged to `target/gate/k2-rustdoc.log` and checked by
   `grep -cE '^(warning|error)'`.
   - Its table row reads: exit 0 and `0` warning/error lines.
   - The close message gains a `rustdoc …: exit 0` line.
3. **New step J0a, between J0 and J1**, so it lands on PR 86 before RED.
   - **Edits D1 and D2** (a new edit letter, unused elsewhere in the plan)
     are placed at the head of §9.5. Both are comment-only, with exact
     find and replace text.
   - **D1** rewrites `shape_summary_line`'s doc. The placeholder string
     becomes
     `` `"shape <k> (id <x>) spending paths at (<e>, <s>): <path>; <path>; …"` ``
     on its own line, and the paragraph is re-wrapped with its words
     unchanged.
   - **D2** changes ``([`summary_simplify`], batch 1 build review r1 I-1)``
     to ``(`summary_simplify`, batch 1 build review r1 I-1)``. The item is
     named but no longer linked.
   - **The step's own commands:** apply D, `cargo fmt --check`, rustdoc
     (exit 0, `0` lines), `git status` (exactly `M  handout.rs`), then a
     commit with its message written out in full.
   - **Supporting changes:**
     - J0 adds `--step D --check` and expects `all 2 edit(s) of step D
       apply`.
     - J5 now hands back five hashes.
     - §9.3 (8) records the decision.
     - §9.6 adds a stop-and-ask: J0a's rustdoc does not exit 0 or prints
       a warning/error line.
     - §9.7 records this re-run.

## Gate

The scratch worktree was `/scratch/code/shibboleth/mr-spec-batch-1-k2-docgate`
(removed after). It is a fresh merge into `fada29c5`, run with toolchain
1.85.0 and clippy 0.1.85. The `sh` blocks of J0, J0a, J1, J2, J3 and W ran in
order, with stand-in commits. V was `--check`ed only, against the toolkit
worktree at `0e458541`.

- **J0:**
  - markers `1 1 1 0`;
  - every `--check` applies: D 2, P 27, Q 4, U 3, W 1, V 1;
  - the quote check's one expected miss, `b1_address_shape_summary_open_thresh`.
- **J0a:**
  - CI's `cargo doc` before D: **exit 101, 7 errors**;
  - after D: **exit 0, 0 warning/error lines**, fmt clean, only `handout.rs`
    modified.
- **J1:**
  - P applied 27;
  - fmt clean;
  - quote check `0 new`, `0 stale`;
  - TRACE `20`;
  - RED `10 tests run: 0 passed, 10 failed`;
  - the 36 `row`/`left:`/`right:` lines equal J1's list (36/36,
    machine-compared).
- **J2:** Q applied 4; fmt clean.
- **J3 (after U):**
  - nextest: `3738 tests run: 3738 passed, 31 skipped`
  - rows by exact name: `20 tests run: 20 passed, 3749 skipped`, 20 of 20
    B1 rows in TRACE
  - doc tests: ok
  - fmt: clean
  - clippy `-D warnings`: clean
  - **rustdoc: exit 0, 0 warning/error lines**
  - vendor-freshness: OK
  - quote check:
    `3676 rows … 3055 quote spec text … 0 new, 189 allowlisted; 0 stale … 0 unparsed`
  - `test_trace_quote_check.py`: OK
  - `test_plan_edits.py`: OK
  - regtest (Core v31.1.0, the plan's nix path; `/scratch/cache` has no
    bitcoind): `31 tests run: 31 passed, 0 skipped`
- **W:** applied 1; quote check unchanged.
- **Branch alone:** quote check `3656 rows … 0 new … 0 stale`. Step D's
  `--check` does not apply here, as expected: D targets `build/batch-1`'s
  code.
- **The tree tested** (WIP `b20ab9dc`) equals `b85a84d6` apart from §9.7's
  new 19-line bullet, which is prose with no edit block.

## Not covered

- Step V was not applied. It is the toolkit's real worktree, not mine; its
  `--check` passes.
- The real J0 merge of master after PR 89 merges.

C / I / M / N: n/a (author fold report, not a review)
