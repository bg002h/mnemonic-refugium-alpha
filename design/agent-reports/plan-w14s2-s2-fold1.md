# plan-w14s2-s2-fold1

Fold 1 of the S2 plan, applying the architect's Q1 ruling (commit 2df20045, pushed to `plan/w14s2-s2`, draft).

## Edits applied
- Spec delta rows T17a, T17b (SPEC) and T17c (FOLLOWUPS) appended to `design/PLAN_w14s2_s2-edits.tsv`, with the ruling's exact old and new text. `edits pre` reads 25 edits as expected.
- Plan: step 6a inserted; step 7 reworded; *Tests that change* third bullet replaced; Q1 deleted (the section now reads "None."); Build impact map item 3 now reads "step 6a, step 7"; the gate bullet says `re-expected BASE`. Both Minors are covered: the wrong Q1 cause is gone with the paragraph, and the `m13a_fold_r5.rs` module-doc sentence is in step 6a.
- Coverage tsv: row 64's quote now ends at "passes", which holds both before and after the T17a edit (checked against the edited spec); all `gate: base-tests` mentions now say `re-expected BASE`.
- Gate and helper: `base-tests` is now `re-expected BASE` (`cmd_re_expected`, pure function `re_expected_problems`) with these checks:
  - FAIL on a deleted or renamed existing test file.
  - FAIL on a change to an existing file, other than the two `all.rs`, from a commit whose subject does not start `re-expect: `.
  - FAIL on a snapshot `-` line, or on a `+` line matching none of the five patterns.
  - List every changed file, flag `.rs` files "reviewed, not machine-checked", then print the count.
  - The does-not-cover line gains the `.rs` caveat in the header and the final echo.
- Patterns re-derived against spec §16 (item 2 text and note, item 3 height and time texts, item 4 line, item 5 warning). The spec's `<q>` form is ` "<name>"`. All five accept the spec's own example lines (tested).

## Gate output
- `plan` mode: GATE plan: PASS.
- Self-test `test_plan_w14s2_s2_check.py`: Ran 16 tests, OK.
- `implementation` mode on unmodified BASE (BASE = c9f18f62): `GATE implementation: FAIL`, as before. `re-expected` PASSes (0 files). The fails are edits-post, followups-closed, spec-gate-built, 5 counts, rows-in-tests, allowlist and red-green; fmt, clippy, tests, doctests, doc and the decide steps pass. Manual-lint, toolkit-audit and the mutation test are SKIPped (no TOOLKIT_REPO).
- Deviation to note: the gate's default BASE (merge-base with origin/master) resolved to 5ed5b66, which is not the build start (53 crate files differ). The `re-expected` step then listed many files. I ran with BASE=c9f18f62 (this branch's head before the fold). Implementers must set BASE explicitly. I did not change the default, since the brief does not name it.

## Self-test cases added
Eight cases: clean (added line matches); added line matching no pattern; removed line; change outside a `re-expect:` commit (snapshot and `.rs`); deleted or renamed (D, R100); `.rs` listed but not checked; one match per remaining pattern; `cmd_re_expected` on BASE=HEAD returns 0.

edits applied 3 (T17a-c) + plan edits 5 + 2 Minors; gate checks added 4 (plus the listing); self-test cases 8; STOPs 0.
