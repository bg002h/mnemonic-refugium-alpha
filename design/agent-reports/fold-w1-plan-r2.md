Haiku 5.5 (claude-haiku-5-5) — fold of W1 plan r2

- Patch: /scratch/cache/arch-w1-r2.patch (applied with `git apply`, exit 0, clean)
- Fold commit: ba5a63001223501b97b34a6d1197c454fdac4af8 (branch plan/w1-sitting, parent fbadd3b86)
- Gate: `bash scripts/plan-w1-sitting-gate.sh` (log: /scratch/cache/logs/w1-plan-gate-r2fold.log), rc=0
  - RESULT: PASS (0 misses; 859 coverage rows; 112 spec rows; 141 plan rows; 17 filters; mode plan)
  - GATE PASS
- `git diff --stat` of the fold commit:
  ```
   design/FOLLOWUPS.md       | 14 ++++++++++++++
   design/PLAN_w1_sitting.md | 35 +++++++++++++++++++++++----------
   2 files changed, 39 insertions(+), 10 deletions(-)
  ```

Critical 0 · Important 0 · Minor 0 · Nit 0 · STOP 0
