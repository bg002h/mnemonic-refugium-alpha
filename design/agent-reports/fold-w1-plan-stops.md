Model: Claude Haiku 5.5 (claude-haiku-5-5)

# Fold: W1 plan STOP-1..6 architect rulings

Fold commit: 1f0737ab3f3036542bba2102dd2ca40e0e0d9126 (pushed to plan/w1-sitting, prior head 0788d2694).

Source: /scratch/cache/arch-w1-stops.patch (applied with `git apply`, exit 0, no hand edits).

Files changed:
- design/FOLLOWUPS.md
- design/PLAN_w1_sitting-coverage.tsv
- design/PLAN_w1_sitting.md
- design/SPEC_mr_sitting.md
- scripts/plan-w1-sitting-gate.sh
- scripts/spec-gate-mr-sitting.sh

Gates (logs in /scratch/cache/w1-fold-logs/):
- Spec gate: `bash scripts/spec-gate-mr-sitting.sh` (the plan names it as "the spec gate" without a command). exit 0. `RESULT: PASS (0 misses)`
- Plan gate: `bash scripts/plan-w1-sitting-gate.sh`. exit 0. `RESULT: PASS (0 misses; 856 coverage rows; 112 spec rows; 137 plan rows; 17 filters; mode plan)` and `GATE PASS`

Observation (not edited): design/PLAN_w1_sitting.md line 37 still says the coverage map has "837 rows". The gate counts 856. The text is outside the patch, so I left it for the architect or a later pass.

Findings: no Critical or Important.

Counts: 6 files changed; 2 gate PASS lines; 1 stale-count observation.
