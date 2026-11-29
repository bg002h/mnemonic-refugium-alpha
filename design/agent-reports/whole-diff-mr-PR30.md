# Whole-diff review: spec PR 30 build (`cca4ed1..b7fc627`)

Verdict: GREEN, 0C / 0I / 0M / 2N

The build is correct. The warning matches the spec quote byte for byte, the two rows fail when the GREEN change is reverted, the `upgrade` row really runs `upgrade`, the TRACE counts and anchors hold, and the gate logs match the claims. Both repos are left clean, with nothing committed or pushed.

## Critical
None.

## Important
None.

## Minor
None.

## Nit
- **N-1. Stale spec anchor on the edited row.** `design/TRACE_mr_v0_1.md:3591`, the row `jf2_12_classic_without_older_warns_repeats`. The build rewrote this row's rule text but kept the anchor `L5220`. On the merged spec, L5220 reads "and 2, batch N1 m1, m2, m5) …". The quoted text "all keep when the template has no `older()`" is now at L5977.
  - This was already wrong before the build, and the sibling row `jf2_12_classic_distinct_rows_no_warning` has the same stale anchor.
  - Failure scenario: a reader who follows the anchor lands on unrelated text. No gate checks it.
  - Fix: change it to L5977 the next time the TRACE is touched.
- **N-2. The gate log comes from `cargo test`, not `cargo nextest`.** `/home/claude/refugium-build/pr30-test.log` is `cargo test` output. Plan §6 asks for `cargo nextest run --locked` and for TRACE rows to be run by exact name with `-E 'test(=…)'`.
  - `cargo-nextest` is not installed on this box (`cargo nextest` gives "no such command"), and CLAUDE.md allows the fallback, so this is not a defect.
  - The 2,184 figure counts the 1 doctest, since `cargo test` runs doctests.
  - Failure scenario: none for correctness. A strict reading of the plan would want the exact-name nextest run done where nextest exists.

## What I checked

1. **Exact text.**
   - The only spec quote is at `design/SPEC_refugium_mr1.md` L5987-5997. Grepping the whole spec for "repeats rows on this template" finds one hit, at L5987.
   - A script joined the quote's lines, mapped each `<…>` placeholder to `{}`, and compared it with the `format!` string in `crates/mr-cli/src/create/policy.rs:293`. They are identical.
   - The test also pins the real printed line, through `starts_with` from "warning: `--preset classic` repeats rows …" through "(the default scan: ", plus the tail from "of which 2 slots are distinct rows); spec §5b …".
2. **Both verbs.**
   - The call site is `crates/mr-cli/src/create.rs:2349`, gated on `preset.trim() == "classic"` and `classic_repeat_warning` returning `Some`. The diff does not change the gating.
   - The warning goes out through `r.warn`, never as an error.
   - Both rows assert exit code 0. Both check that `--preset none` gives no warning: `Up::new` defaults to `--preset none` (`m13b_common/mod.rs:190`).
   - `jf2_12_classic_distinct_rows_no_warning` still passes.
3. **Tests are real.**
   - With policy.rs replaced by its cca4ed1 version, both `pr30_upgrade_classic_warns_repeats_with_reason` and `jf2_12_classic_without_older_warns_repeats` FAIL at `jf2_items.rs:1743`. That is the `starts_with` check, after the warning line was found, so the old warning was printed. File restored with `git checkout`. Log: `pr30-review-revert.txt`.
   - The `Up` harness builds argv `["upgrade", …]` (`m13b_common/mod.rs:587`), so the new row exercises `upgrade`, not `create`.
4. **Output allowlist.**
   - The new text is a fixed literal plus slot ranges and numbers, so no secrets or template text appear.
   - `m13a_fold_r4_single_writer_source_scan`, `m13a_fold_r5_single_writer_source_scan` and `m13a_fold_r5_single_writer_scan_bites` all pass. Log: `pr30-review-scan.txt`.
   - `vocab.rs` is the parser-error word list and does not apply to this warning.
5. **TRACE.**
   - The new row's name matches the test exactly and appears once.
   - Its anchor L5988 holds the quoted text "a repeated slot has, at every epoch, the same spending paths and locks".
   - I parsed cca4ed1 and b7fc627 the same way (8-column rows with a test-name cell, `\|` escaped, RETIRED excluded). The only change is (M13b, W) going from 4 to 5. That gives M13b 182 (W 5) and Total 1,684 (W 74), and the table's row cells add up to 1,684.
   - No new duplicate row name. One duplicate, `jf3_r1_upgrade_remint_line_follows_the_keys_that_prove_plates`, was already there before the build.
6. **FOLLOWUPS.** The `mr-spec-pr25-28-build-residuals` status is accurate:
   - (3) stays open, and (4)'s Build impact (5), (6) and (9) stay open.
   - Build impact (4) is resolved at 5b3aa6a, with RED aa9f9c4, spec 7433a91 and manual 8d953e3. Those SHAs match the git log.
7. **Manual.**
   - In toolkit commit 8d953e3, `45-mr.md` quotes the whole warning, with `<D>` and `<time>` as placeholders and no "warning: " prefix. Apart from those, it matches the printed text.
   - Its claim that `create` and `upgrade` both warn and never refuse is true. So is the `upgrade` section's claim that the warning is among `create`'s prints.
   - 8d953e3 is on branch `claude/project-thread-o0042a`, and the toolkit worktree is clean.
8. **Gate.**
   - All five logs exist: `pr30-test`, `-fmt`, `-clippy`, `-rustdoc` and `-doctest`.
   - The 107 "test result" lines in the test log add up to 2,184 passed, 0 failed, 31 ignored, with no FAILED or panic.
   - The fmt log is empty, and the clippy and rustdoc logs have no warnings or errors. The doctest log shows 1 passed.
   - I reran the jf2_items binary with the required env vars, no `--release` and nothing under /tmp: 102 passed, 0 failed. Log: `pr30-review-jf2.txt`.

All my logs are in `/home/claude/refugium-build/`: `pr30-review-jf2.txt`, `pr30-review-revert.txt`, `pr30-review-scan.txt`, `pr30-review-count-cca4ed1.txt` and `pr30-review-count-b7fc627.txt`.

Disposition (build thread): N-1 folded (anchors L5977 and L5980, checked against the spec text); N-2 needs no change (nextest not installed; CLAUDE.md fallback).
