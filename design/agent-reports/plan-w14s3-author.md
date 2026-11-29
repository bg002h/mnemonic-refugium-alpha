**⚠ STOP: two product points the spec does not decide (Q1, Q2 below). The plan builds the stated default of each unless told otherwise.**

# Plan author report: W-14 stage 3 (root plates name letters)

Branch `plan/w14-stage3` (spec merged to master as 6e0e0672, PR #158; origin/master merged in cleanly).
Files: `design/PLAN_w14s3.md`, `design/PLAN_w14s3-coverage.tsv` (217 lines), `design/PLAN_w14s3-edits.tsv`,
`scripts/plan-w14s3-gate.sh`, `scripts/plan-w14s3-check.py`, `scripts/test_plan_w14s3_check.py`,
three lines in `ci/code-docs-exempt.txt`. `bash ci/code-docs-check.sh`: ok.

## Findings

- **STOP Q1** `--accept-grown-cosigner` without `--root` (FOLLOWUP w14s3-spec-r1-m3). Options: (a) literal G11 text,
  exit 2; (b) clap `requires = "root"`. Recommendation (a), no new row. Plan builds (a).
- **STOP Q2** empty walked set (FOLLOWUP w14s3-spec-r1-m6): all seats letter A or hot seat, no `--letters`: spec 4.2
  prints no line, exit 1. Options: (a) leave; (b) add a one-line text. Recommendation (b), as a spec decision before
  the build. Plan builds (a).
- **Note on Q1/Q2 provenance:** the original wording of the questions was lost in a context compaction; I redefined
  both from FOLLOWUPS r1-m3 and r1-m6. Check these are the points you meant.
- Plan row-to-step mapping for the 25 gate rows is by assumption (earliest step that can satisfy a row); the gate does
  not verify earliest step. An implementer may move a row's step by a table edit.
- `w14s3_plan_tail_condition` is a plan row (CLI) reusing the fixture of `fi_create_root_has_no_key_tail`, because the
  tail condition lives in `create.rs`.
- FOLLOWUPS dispositions (24): applied r1-m1 (G4), r1-m4 and r1-n1 (P1), r3-i1, r3-i2 (G7), r3-i3, r3-n1 (G8); parked
  to the wording pass: spec-1, spec-2, r1-m2, r1-m5, r1-n2, r2-m1, r2-m2, r3-m1..m4; parked: spec-4, r1-m7 (own-root
  form stage), spec-3 (Fold J), r1-m3 (Q1), r1-m6 (Q2).
- Two spec text edits are in the plan (P1, `PLAN_w14s3-edits.tsv`): T1 in the spec ("in section 4.2's per-letter
  block"), T2 in the errata (E77 "step 4's sentence").

## Gate evidence

- `plan` mode on the plan branch: PASS (12 checks: no code fence, helper self-test with all plants caught, rows,
  steps, coverage, trace-quote, trace-runs, build, edits pre, followups P0, spec gate default and --self-test).
- `red` mode on the plan branch (stage-3 tests not yet written, i.e. unmodified-master behaviour): **GATE red: FAIL**.
  Failing checks: edits-post, followups-p1, count-new, count-spec81, count-plan, red-all-fail; the rest pass.
- Helper self-test (`scripts/test_plan_w14s3_check.py`): plants a wrong step, undefined step, wrong quote, missing
  FOLLOWUPS disposition, uncovered spec unit, failed row, failed spec-gate row: all caught.
- Catalog: three mr rows appended to the coordinator `scripts/catalog/mnemonic-refugium.tsv` (in the coordinator
  worktree, uncommitted: the controller commits them).

## What the gate does not cover

Assertion correctness; that a RED row fails for the reason it names; the earliest step of a gate row; mutants (the
mutation gate is separate: coordinator `mutation-gate.sh`, `MUTATION_GATE_JOBS=2` for mr-gui); toolkit full CI unless
`TOOLKIT_REPO` is set; Windows and macOS CI; the regtest job; the manual PDF; independent review. `final` mode (full CI)
was not run here: it needs the build.

Counts: Critical 0, Important 0, STOP 2, Minor 0, Nit 0.
