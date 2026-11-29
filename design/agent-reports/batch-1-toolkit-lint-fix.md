# Batch 1 toolkit PR 106: manual workflow mutation-test failure

## Root cause
`ci/doc-flag-lint.test.sh` line 59 (`step4()`) sliced the lint output with the
literal `sed -n '/=== 4\/6 flag-coverage ===/,/=== 5\/6/p'`. Batch 1 (plan
decision 6) renumbered `docs/manual/tests/lint.sh` headers from `n/6` to `n/7`
(`=== 4/7 flag-coverage ===`). The slice became empty, so every mutation case
found no expected message and reported FAIL (`rc=0` is the rc of the `sed`, not
the lint). The baseline case passed vacuously: an empty slice contains no
`[lint] FAIL`, and `flag exemption(s)` is matched on the whole output.
The only other `/6` references in ci/, docs/manual/tests, Makefile, .github: none.

## Reproduction
CI's exact command, locally (MD/MS/MK from /scratch/cache/ci-tools/bin,
mnemonic from the worktree's target/debug): 1 passed, 11 failed at 4eda581a.
Merge-base 1b788d7b (separate worktree, removed): 12 passed, 0 failed.

## Fix
Commit 54242eb7 on build/mr-batch-1-manual (pushed), file ci/doc-flag-lint.test.sh
only; no .github/ change. Slice now matches `4\/[0-9][0-9]*` and `5\/[0-9]`;
baseline now FAILs if the slice is empty (checked by restoring the old literal:
"FAIL baseline: step 4 (flag-coverage) header not found ..."). RED was the
existing 1/11 result. After: 12 passed, 0 failed.

## Rest of the manual workflow, run locally
doc-gate-guard.test.sh 88 passed; docs-only.test.sh rc 0; guard relevant=true;
`make audit` rc 0 (lint 7/7 OK, verify-examples 62 transcripts pass, anchor-check
OK); `make pdf` and `make html` rc 0, both files present; root-shaped-test.sh
17 cases OK; root-shaped.sh on 45-mr.md exit 0.

## Why the gate missed it
PLAN_build_batch-1.md step 4 ran only `make -C docs/manual lint` (and the
scanner's own tests) and stated "the rest of make lint ... is unaffected". The
mutation test is a separate script, `ci/doc-flag-lint.test.sh`, run only as its
own CI step in the `manual` workflow (needs the pinned md/ms/mk and a debug
mnemonic); the plan's gate never ran it, and `make lint` does not call it. The
plan renumbered the step headers (decision 6) without grepping for consumers of
those header strings. The baseline case also could not fail on an empty slice
until this fix.

## Notes
FOLLOWUP candidate (not filed): add `bash ci/doc-flag-lint.test.sh` to the toolkit
PR gate checklist for any change to docs/manual/tests/lint.sh.
