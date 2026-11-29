# Fold: W1T plan review r1 (I-1..I-11)

Model: Claude Sonnet 5.5 (claude-sonnet-5-5). Worktree /scratch/cache/wt-mr-w1t-plan, branch plan/w1t-tui. Commits: the fold, the FOLLOWUPS Minors (with the plan's MINOR lines the gate requires), this report.

## Per Important (file:line at the fold commit)
- I-1: design/PLAN_w1t_tui.md S1 paragraph (the "Skeleton in this commit" sentence replaced verbatim).
- I-2: new paragraph in PLAN section 2 after the "Every RED commit ..." paragraph (the review's "after PLAN:54" is mid-sentence, so I put it after that paragraph); `ms_w1t_practice_coverage_complete` reason in the section 3 table now "`practice::tags` is a skeleton (`unimplemented!()`)".
- I-3: PLAN S33-S35 paragraph (S34 commits `cases.in` and empty files; S35 overwrites). The old S35 text listed `cases.in` as a S35 output; S34 now commits it, so I dropped it from S35's list (contradiction otherwise). I also added the review's "builder runs both RED commands of S33 after each".
- I-4: gate scripts/plan-w1t-tui-gate.sh check 7 (`withdrawn` set, built-mode skip/forbid); PLAN section 1 count sentence ("baseline + 124 - 3 ..."); PLAN section 8 "expect baseline + 121 listed".
- I-5: PLAN section 3 kinds paragraph (RED-MUT definition) and the `ms_w1t_line_skip_during_pass` row (kind and reason cells). FOLLOWUPS `w1t-i4-line-skip-red` still says "passes on today's spec"; left (not in the fix text).
- I-6: spec §T12.7 generator line (SPEC:950-951) and its TSV row; PLAN S35 names the command (in the S35 sentence).
- I-7: gate built mode, after the `for c in cases` loop (cases.in against the spec block); TSV row for spec line "and `cases.txt` (from this section's block..." owner gains ", plan gate (built)".
- I-8 (b): PLAN section 1 (New dependencies bullet), section 9 (diff-allow-list sentence and the "does NOT check" list), gate header check 9.
- I-9: PLAN section 3 REG definition, `ms_w1t_plates_password_no_ram` row (REG).
- I-10: PLAN S0, S36, S38.
- I-11: spec §T17 line "`ms_exit_codes_pinned`: unchanged (...)", its TSV row (owner now "covered by section 5 (the unchanged group)"); PLAN S33 sentence, section 5 S34 group deleted, `ms_exit_codes_pinned` joins the unchanged group (Tests (2)).
- Plan MINOR lines `w1t-plan-r1-m1..n4` added after `MINOR w1t-t8-fold-nit-w6-pending` (the gate checks FOLLOWUPS w1t- ids against the plan's lists).

## Commands run
- I-4 harness (scratch copy /scratch/cache/w1t-fold-harness2, own git repo, the three fns renamed `zz_...`): `BUILD_BASE=<head> bash scripts/plan-w1t-tui-gate.sh --built` exit 1 (274 lines of MISS, all other pre-build misses and the scratch repo's missing base spec); `grep -c 'is no `fn`\|withdrawn'` = 0, so check 7 gave 0 misses with the three deleted. Plan mode with the three present: the main-tree plan gate PASS. Negative: one fn (`ms_walk_start08_paths`) restored in the scratch copy: built mode prints `MISS: ms_walk_start08_paths is withdrawn (§T17) but still a fn` (272 misses total).
- I-6: `cargo nextest list --locked -p mr-sitting -E 'test(/(^|::)ms_closing_i8_parse$/)'` lists `mr-sitting::bin/mr-sitting closing::tests::ms_closing_i8_parse` (1 test); `cargo nextest run --locked -p mr-sitting -E 'test(/(^|::)ms_w1t_practice_library_current$/)'` prints "0 tests run: 0 passed, 228 skipped; error: no tests to run" (expected: the row is written at S33); the old `test(=ms_closing_i8_parse)` form lists nothing.
- I-7: python extraction on the spec: block found, 38 lines, last `  key C: drawn, method 3, passphrase no, check right`.
- Gate (plan mode) on the final head: `RESULT: PASS (0 misses; 1781 coverage rows; 1515 spec lines; 147 texts; 118 spec rows; 6 plan rows; 21 items; 8 filters; mode plan)`, GATE PASS. Planted bad quote in a TSV copy (`TSV=...`): exit 1, 3 MISS lines. (The fold commit alone has no FOLLOWUPS change, so it passed before the Minors; with the Minors in FOLLOWUPS but not yet in the plan's MINOR list the gate missed once, fixed in the same commit.)
- Minors/Nits: 10 deferred-minor entries `w1t-plan-r1-m1..m6, n1..n4` after `w1t-t8-fold-nit-w6-pending` in design/FOLLOWUPS.md.

## STOPs
None. Two judgement-free placements noted above (I-2 insert point, I-3 `cases.in` dropped from S35's list).

0 Critical / 0 Important / 0 Minor (nothing new found; 11 Important folded, 10 Minor/Nit filed)
