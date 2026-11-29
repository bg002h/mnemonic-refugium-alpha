# Report: W1T slim plan, author (Claude Sonnet 5.5, claude-sonnet-5-5), 2026-11-18

Branch `plan/w1t-tui` (cut from `origin/design/w1t-tui-spec` at c67260527, verified before starting), draft PR #197. Worktree
`/scratch/cache/wt-mr-w1t-plan`. Commit d99aa0d60 holds the plan, the map, the gate and the FOLLOWUPS lines.

## What was written
- `design/PLAN_w1t_tui.md` (11 sections, no code blocks): inputs and base; 38 steps S0-S38 in RED/GREEN pairs (phase A codec and `mr`, S1-S12;
  phase B `mr-sitting`, S13-S35; close-out S36-S38); the rows table (123 rows: the spec's 117 and six plan rows `ms_w1t_x_*` for sentences and
  texts no TRACE row pins: ST-T-20/21/22, ST-T-09/10, ST-BK-03, ST-W-11, ST-END-07 (b), ST-PR-08), each with its step, kind, RED reason and wrong
  implementation; printed RED commands per step and package; three plan legs (L1 ST-PW-04, L3 spaces around the count, L4 check words in the wrong
  order); the tests-that-change section (§T17's names grouped by step and rule); seams; FOLLOWUPS; filters and counts (codec 13, mr-cli 3, mr-sitting
  107; baseline 5024 listed at c67260527, finished build 5024 + 123); the gate's scope; STOPs; the manual lockstep.
- `design/PLAN_w1t_tui-coverage.tsv`: 1777 rows: every spec line outside §T15.1's and §T16's tables (1513), the 147 texts, the 117 rows. Owners
  are row names, steps, FOLLOWUPS ids or "not this plan's: <owner>" (W2 owner for §T19.3 and item 15; "spec record" for the header, the ruled STOP
  paragraphs and §T21). A line that names no row or text id takes its section's default owner (from the rows' Covers cells), so a section-default owner
  is covered only as far as that row pins it.
- `scripts/plan-w1t-tui-gate.sh`: plan mode and `--built` (needs `BUILD_BASE`), `--full`.
- `design/FOLLOWUPS.md`: owed-to-build lines `w1t-bi-01` … `w1t-bi-18`, `w1t-bi-20` (19 lines; items 19 and 21 are the two lines the spec fold
  filed, `w1t-stop-t6-plates-sealed`, `w1t-q3-plates-digest-line`; item 15 is the W2 owner's, `NOTOWNED`). Each names its closing step.

## Gate output (run once to a file, then grepped)
Plan mode on the commit:

    RESULT: PASS (0 misses; 1777 coverage rows; 1513 spec lines; 147 texts; 117 spec rows; 6 plan rows; 21 items; 8 filters; mode plan)
    GATE PASS            (exit 0; the spec gate under it: 147 texts, 117 rows, 21 build items, 7 practice cases, 51/51 required tags; 0 miss(es))

RED once, a planted broken quote (a copy of the map whose line 501 carries text not in the spec, passed as `TSV=`):

    exit 1
    MISS: TSV line 501: quote not in the spec: 'I9 is written before the rename, so a stop while ST-W-10 waits leaves '
    MISS: spec line 619 is in no TSV row: 'I9 is written before the rename, so a stop while ST-W-10 waits leaves '
    RESULT: FAIL (2 misses; ...)   GATE FAIL

`--built` with `BUILD_BASE=HEAD` on this tree (no build yet) exits 1 with 257 misses, all "row X: 0 tests", "not in TRACE_mr_sitting.md", the FILTER
finished counts and the `sitting/` file set: the post-build checks run and can fail.

## Not covered by the gate (for the review brief)
That a RED test fails for the stated reason or that a named wrong implementation is caught; that a test's expected output equals the spec's; that
the toolkit manual's words equal the spec's (the lint checks `mr` verbs and flag-table flags only, nothing of `mr-sitting`); that a coverage owner is
the best one for its sentence (existence only; section defaults); the order of steps beyond "a row's step exists"; that the frame driver can be built as
section 6 says; the mutation gate; CI's other jobs.

## Manual lockstep (brief item 4)
W1T changes `mr` printed text (`--hot-record` letter form, ST-MR-01 … 03, three `--help` lines) and `mr-sitting`'s verbs, keys and texts, so plan
section 11 and S37 name the toolkit PR (`45-mr.md`, `46-mr-sitting.md`), the lint (`docs/manual/tests/lint.sh` with the built `mr`; checks `mr` verbs and
flag-table flags only; `git grep sitting origin/master -- docs/manual/tests` has no hit) and the pin `ci/toolkit-manual.rev`.

## Owed outside this repository (STOP-P6)
Catalog rows in the coordinator repo's `scripts/catalog/mnemonic-refugium.tsv` for `scripts/plan-w1t-tui-gate.sh` ("W1T build plan gate: spec gate,
coverage map (every spec line, text and row), row inventory, FOLLOWUPS items, FILTER counts, CHANGE needles, §T17 test names; `--built` mode with
`BUILD_BASE`; usage `bash scripts/plan-w1t-tui-gate.sh [--built [--full]]`") and, at S35, `scripts/practice-library.sh`. I did not edit the coordinator repo.

## Plan decisions that are not product points (for the reviewer)
Frame, seam and unit rows are `#[cfg(test)]` modules in `crates/mr-sitting/src/w1t_tests/` (STOP-P4); module and file names of the new test files; the
`ms_w1t_x_` prefix for plan rows; the FOLLOWUPS ids `w1t-bi-NN`; S27/S29 split of the waiting-screen rows by what each reads; `CHANGE_BASE` (the spec gate
already reads a `BASE` variable as a file).

## STOPs (questions, none invented)
- STOP-P1 base moved: master has 22 commits the branch lacks (W1b `valve.rs` among them); recommend merging `origin/master` into `plan/w1t-tui` before the build is cut.
- STOP-P2 item 2 (I8 grammar) built at S25 with the wallet check, not in T18's first group; recommend as planned.
- STOP-P3 ST-PR-08's `<dir>` and `<file>` forms are not in the spec; row asserts only the fixed words; recommend the spec decides before S33.
- STOP-P4 frame rows cannot live in `tests/` of a binary crate; recommend `src/` unit modules (not a library target).
- STOP-P5 three unmarked rows (`ms_w1t_wide_check_wrong_seat`, `_record_over_seat`, `_record_over_seat_only_filled`) name the TUI in Expected; recommend frame rows.
- STOP-P6 toolkit PR, `ci/toolkit-manual.rev` and two coordinator catalog rows need authority outside this repo; recommend the build brief authorises the toolkit PR.

Model: Claude Sonnet 5.5 (claude-sonnet-5-5).

Counts: 0 Critical / 0 Important / 0 Minor / 0 Nit; 6 STOPs
