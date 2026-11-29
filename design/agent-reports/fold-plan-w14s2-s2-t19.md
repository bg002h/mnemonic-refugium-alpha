# Fold: architect ruling T19 (S2 plan printed row)

Brief: `briefs/fold-plan-w14s2-s2-t19.md` (coordinator). Ruling:
`design/agent-reports/architect-s2-plan-printed-row.md` (answer (a)). Worktree
`/scratch/cache/w14s2-s2-plan`, branch `plan/w14s2-s2`, head before this fold
`71d2e0dc`.

## Applied

1. `design/PLAN_w14s2_s2-edits.tsv`: appended row T19 (SPEC, replace). Old and
   new text taken from the ruling's `old:` and `new:` lines by script, not
   retyped. Old text occurs once in the spec (normalised). The row has five
   fields.
2. `design/PLAN_w14s2_s2.md` L38: `(T1 to T18;` -> `(T1 to T19;`. Plan step 2:
   after `that makes 14 lines in each file.` the ruling's sentence ` T19 records
   the same row in spec Build impact 4.` was inserted. The ruling gives the exact
   text, so it is applied.
3. Minor (plan step 1 ids not in "Minors decision", which lists only T1-T16):
   not fixed. One clause appended to the What line of FOLLOWUPS
   `w14s2-s2-plan-r1-minors`.

Nothing else changed. The spec file is not touched (the edits tsv applies it at
P1).

## Gate

`export CARGO_TARGET_DIR=/scratch/cache/w14s2s2-plan-fold-target`

- `bash scripts/plan-w14s2-s2-gate.sh plan` > `/scratch/cache/w14s2s2-plan-fold-target/gate-plan.out`: rc 0,
  all steps PASS, including `edits-pre`, `spec-gate-default`, `spec-gate-selftest`.
- `python3 -I scripts/test_plan_w14s2_s2_check.py`
  (`/scratch/cache/w14s2s2-plan-fold-target/selftest.out`): 23 tests OK, rc 0.
- `edits pre`: `edits pre: 27 edits as expected`, rc 0.
- `edits post` (in memory, the tsv applied to a copy of the spec and FOLLOWUPS,
  no repo file written): `edits post: 27 edits as expected`, rc 0.

## Not done (out of scope, per brief)

- The ruling's Minor fix (adding T17a-c, T18, T19 meanings to "Minors decision").
- The ruling's note that the row's test runs no `mr address` (recorded in the
  ruling, not changed here).

## Counts

Head before fold 71d2e0dc (the fold commit SHA is in the return message, not here).
Counts: 0 Critical, 0 Important, 0 Minor new; edits applied 4 (1 tsv row T19, 2 plan lines, 1 FOLLOWUPS clause); gate rc 0; self-test rc 0; edits pre 27, post 27.
