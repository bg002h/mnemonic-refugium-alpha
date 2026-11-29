Model: Haiku 5.5 (claude-haiku-5-5)

# Fold: mr wait-range plan review r1, I-1..I-4 fix texts (7)

Brief: /scratch/code/shibboleth/refugium-coordinator/coordinator/briefs/fold-mwr-plan-r1.md
Fix texts: /scratch/cache/fold-mwr-plan-r1/fixtexts.txt (extracted from review-mwr-plan-r1 by the coordinator)
Base: 754e75112 (HEAD checked before the fold; tree clean)
Fold commit: b608aaecd8b443369b665c50fa2c21898dffc6e (`fold: mr wait-range plan r1 I-1..I-4 fix texts (7)`)

## Fixes applied (file:line in the fold commit)

1. design/PLAN_mr_wait_range.md:116-125. Pure insertion after line 115 (anchor "set to the build's own `mr`; exactly the seven files change;"). Six lines, starting "   then check the 18 regenerated files".
2. design/PLAN_mr_wait_range.md:69-73. Replaces the one-line "`scripts/trace-quote-check.py` resolves it) ..." line with the five-line text (CLI row Quote and Rule cells, "No Quote or Rule cell names an `mr` verb...").
3. design/PLAN_mr_wait_range.md:37-38. Replaces the "warnings`, the rustdoc job ..." line with the two-line text adding `python3 scripts/trace-runs-check.py` (CI's `trace` workflow runs both).
4. design/PLAN_mr_wait_range.md:75-76. Replaces the five-line S6 span (from "`blocks_wait_text` does not exist). Then, without committing, apply ..." to "...S3).") with "`blocks_wait_text` does not exist). Commit the six rows and the TRACE section (a RED commit; ...)".
5. design/PLAN_mr_wait_range.md:83-87. Pure insertion after the line "codec rows now compile and are seen to FAIL on today's text (section 3, RED column)...". Five lines (the pinned-string patch step with F-PINNED per package, 55 and 16 tests, `git diff > <scratchpad>/s6-pinned.patch`, `git checkout -- crates/`).
6. design/PLAN_mr_wait_range.md:41-44. Replaces the two-line "- Spec gate ... runs it only / with `--spec-gate`." with the four-line spec-gate text (PLANT_TARGET, /scratch/cache/arch-mwr-plan/plant).
7. scripts/plan-mr-wait-range-gate.sh:70-71. Replaces line 70 (the spec-gate subshell command) with the two-line form that passes `PLANT_TARGET` and `"${SPEC_PLANT:-/scratch/cache/arch-mwr-plan/plant}"`.

Method: each block applied by a parser script run with `python3 -I` over the base text from `git show 754e75112:<file>`. Every anchor and old text had a count of exactly 1 in the base file, or the script would have stopped. No STOP occurred. Text was copied from the fixtexts file, not retyped. Note that the fixes' texts were not checked for correctness (fold-check does not check that).

## fold-check

Command: `bash /scratch/code/shibboleth/refugium-coordinator/coordinator/scripts/fold-check.sh /scratch/cache/wt-mr-wait-range-plan 754e75112 /scratch/cache/fold-mwr-plan-r1/fixtexts.txt`
Output saved at /scratch/cache/fold-mwr-plan-r1/fold-check.out. Exit code 0.

```
fold-check: output dir /scratch/cache/fold-check.iVYSTG
fold-check: gate ok (/scratch/cache/fold-check.iVYSTG/gate.txt)
fold-check: red-1 ok (/scratch/cache/fold-check.iVYSTG/red-1.txt)
fold-check: PASS (7 fixes, 2 files changed, 2 commands)
```

Gate output (last line): `plan-mr-wait-range-gate: 156 map quotes, 11 rows, 16 sites, 89 tests, 0 miss(es)`
RED check (red-1, expect "0 new"): `0 new`

## STOPs

None. No fix text, anchor or old text was missing or repeated, and the tree was clean before the fold.

## Push

Pushed `HEAD:refs/heads/plan/mr-wait-range` after this report's commit (see the report commit for its sha).

Critical: 0. Important: 0. Minor: 0. Nit: 0. STOPs: 0.
