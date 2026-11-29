**⚠ Important: Q1. Spec Build impact 3 contradicts itself, so the build cannot satisfy both halves; the plan makes it a STOP for the architect.**

# Report: W14S2 S2 slim plan author

Plan: `design/PLAN_w14s2_s2.md`. Draft PR 150 (base `spec/w14s2-s2`, branch `plan/w14s2-s2`). Commits: 06adb8b1 (plan, data files, helper, gate), ea62afb1 (gate fold), then this report.

## What was produced

- Plan with steps P0, P1 (spec delta, 22 text edits T1-T16 in `design/PLAN_w14s2_s2-edits.tsv`), P2 (RED commit with compile stubs), G1-G4, toolkit manual PR with pin bump, final gate; the 17 RED spec rows each with the wrong build they catch (the VX rows catch a build that prints e+1); the 19 GREEN guards; the typed row; six plan rows (5 RED, 1 GREEN) for spec sentences with no row (endings (b) and (c), the no-remedy `current` form, line order in a refuge, S22's place, typed tie/none legs); Build impact 1-9 to step map; the Minors decision; the manual lockstep list; the gate's does-not-cover list.
- Coverage map `design/PLAN_w14s2_s2-coverage.tsv`: 66 lines, every quote resolved against its source; every spec row, the typed row and every plan row is a target.
- Gate `scripts/plan-w14s2-s2-gate.sh plan|red|implementation`, helper `scripts/plan-w14s2-s2-check.py`, self-test `scripts/test_plan_w14s2_s2_check.py` (8 tests, OK).

## Machine results (run, not described)

- `plan` mode on the branch: PASS (no code fence, self-test, rows 36 = 17+19, coverage, edits pre 22 as expected, followups 9 open, trace-quote, trace-runs, spec gate default and `--self-test`).
- Gate shown RED once on the unmodified base (`implementation` mode, a7b27644 tree): FAIL edits-post (T12-T16 unapplied), FAIL followups-closed ("9 items, 9 still owed-to-build"), FAIL spec-gate-built ("36 rows, 38 fixtures, 17 not as expected (mode built)"), FAIL all five count steps (0 listed against 23, 20, 1, 6, 43), FAIL rows-in-tests, base-tests (see Minor 1), allowlist, red-green ("not run" per row). fmt, clippy, the full nextest run, doctests, doc, vendor-freshness and the decide steps passed except `decide-code-docs`, a real fault found by this run and fixed in ea62afb1 (the two plan scripts are exempt in `ci/code-docs-exempt.txt`, as the sibling plan checkers are; `ci/code-docs-check.sh`, its test and `shared-ci.sha256` pass).
- The `red` mode and the manual steps were not run: they need the build's RED commit and a toolkit checkout.

## Findings

**Important**

1. Q1. Build impact 3 says `cargo nextest run --locked` passes with no other test changed, and also that any test whose stderr gains a warning or note, or whose `create`/`upgrade` stdout gains item 4's line, is reported, not re-expected. The preset `3of5-2heirs` has `older(65535)` and `after(1260000)` in separate heir paths, so by item 4 and the time-lock note `create` gains a note and a boundary line; `m13a_fold_r5_golden_create_unchanged` compares stderr and stdout with the `8f00416` snapshot, so it is predicted to fail (derived by reading the snapshot and the spec; not run, the build does not exist). Decision needed: re-bless the snapshots and amend the sentence, or another guard. The plan does not choose; the implementer STOPs at the first red `base-tests`.

**Minor**

1. The gate's default BASE is `git merge-base HEAD origin/master`; with a stale local `origin/master` the first demonstration run compared against the wrong base (base-tests listed old files as changed). P0 now fetches and records BASE; the gate comment says so.
2. S22's `BEYOND_HORIZON`-first leg has no fixture or plan row; the plan leaves it to a build unit test and lists it as not covered.
3. Plan rows for endings (b), (c) and the no-remedy form are inline unit tests of three pure renderers whose names the implementer chooses (not a product point); the RED commit holds compile stubs only.

## Not decided here (for the controller)

PR 150 is stacked on `spec/w14s2-s2`, because PR 148 was still open; retarget when 148 lands.

0 Critical, 1 Important, 3 Minor
