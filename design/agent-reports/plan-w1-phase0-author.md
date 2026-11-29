**⚠ 5 STOPs (undecided points; none changes the step order). Details in plan section 10.**

# Report: W1 phase 0 slim plan author
Model: Claude Sonnet 5.5 (claude-sonnet-5-5), agent type implementer, 2026-11-15.
Commits: plan `a0af2d05f` on design/refugium-os (pushed); catalog `d709ecbe6` on coordinator (pushed).

## What was written
- `design/PLAN_w1_phase0.md`: steps C0-C11 (RED/GREEN pairs: codec C1/C2, create C3/C4, child C5/C6, stop7 C7/C8; C9
  goldens = none; C10 toolkit manual; C11 pin), 40 rows (32 spec rows of §18.2 + 8 plan rows), 7 plan legs, the
  tests-that-change list with machine-checked CHANGE needles, FOLLOWUPS ownership, filters, class B stated.
- `design/PLAN_w1_phase0-coverage.tsv`: 184 rows (quote, section, row or owner).
- `scripts/plan-w1-phase0-gate.sh`: see its header. Plan mode PASS; `--built` and `--full` modes exist.
- Catalog: row for the new gate in `scripts/catalog/mnemonic-refugium.tsv`; INDEX.md/README.md regenerated.
  The brief's "missing row for spec-gate-mr-sitting.sh" was already present (commit 6a4021647): nothing added.

## Gate output (paste)
Plan mode: `RESULT: PASS (0 misses; 184 coverage rows; 32 spec rows; 40 plan rows; 5 filters; mode plan)`; the five
filters show now-counts 0, 0, 0, 0, 1. Spec gate: PASS (0 misses).
Shown RED (1): a coverage quote edited -> exit 1, `MISS: TSV line 3: quote not in the spec: 'it was never built, ...'`.
Shown RED (2): `--built` on this unbuilt tree -> exit 1, `MISS: FILTER mr-cli [test(/^w1p0_root_record::/)]: 0 tests,
expected 22` (45 misses: 4 filters, 40 rows, the `sitting/` directory).
Baseline measured: `cargo nextest run --locked --workspace` on 4e927cc7-equal tree: 4712 run, 4712 passed, 34 skipped.

## Rulings vs spec
No ruling was applied; no spec, frozen note or erratum was edited.

## FOLLOWUPS decision
Owned (closed by a named GREEN commit): `w1-bi-01a` (C2), `-16` (C4; manual C10, pin C11), `-19` (C6), `-20` (C8), `-21` (C4);
`w1-spec-r1p-m4` (owner says "W1 phase 0 build"; C10/C11). `-12` not owned (ST-C-02/K16/goldens are the sitting build's;
phase 0 needs only ST-C-01, moved to `-19`); `-22` not owned (sit/verify). 20 other `w1-bi-*` lines listed NOTOWNED.
21 `w1-spec-r*p-*` deferred-minors listed (MINOR lines, gate-checked against FOLLOWUPS), not planned.

## STOPs (question, options, recommendation)
1. Manual `mr create` synopsis: §21 item 16 says "synopsis line Q30's form of E84"; the manual's synopsis is
   `mr create [OPTIONS] [template]` (toolkit 9069ad83 L2784), no Q30 line. (a) no change, (b) write the Q30 form. Rec (a).
2. ST-FILE-09 `<rule>` wording for I2 values is undecided (§15 has I1 examples only). (a) spec fixes one sentence per I2 key
   (erratum), (b) the build writes them. Rec (a).
3. Where the manual lists the ST-RR texts (`w1-spec-r1p-m4`; L7566, L7693, L7726, L7756, L7760): (a) new subsection listing
   ST-RR-01 … ST-RR-19, (b) a second line under each shipped text. Rec (a).
4. Build branch base: brief says cut from master 4e927cc7, but spec, plan, gate and the `w1-bi-*` FOLLOWUPS lines exist only on
   design/refugium-os. (a) cut from design/refugium-os (crates diff is empty), (b) cut from master, coordinator closes lines. Rec (a).
5. ST-C-04's `<i>` "the first seat of `<L>` that fails" with two seats (bare-walk failure vs re-check failure):
   (a) first seat failing the re-check, (b) first failing the bare walk. Rec (a). One plan row asserts `<i>` only after ruling.

## Notes for the reviewer (judgements inside the plan, not product points)
- Plan rows added for spec sentences no §18.2 row covers: `ms_rr_handback_strict`, `ms_rr_usage_checks_as_root_run`,
  `ms_rr_same_refusals_as_root_run`, `ms_rr_two_roots_in_order`, `ms_rr_letters_none_root`, `ms_rr_help_text`,
  `ms_child_pass_both_letters_own`, `ms_child_pass_two_seats_one_differs`. Names are the plan's.
- TRACE file columns: "Rule cell" of the template is read as §18.2's Expected cell (the TRACE_mr_sitting.md rows are §18.2's four columns).
- The C1 skeleton (compiling `unimplemented!()` bodies) is the one production-code item allowed in a RED commit.
- `ms_stop7_first_card_unchanged` compares every line but the passphrase line (ST-C-02): at phase 0 that line is K16, unchanged.
- The wrap check of `root_procedures.in` is gate-level (greedy 76 columns inside changed hunks), not a TRACE row.

## Not covered (the gate's own "does NOT check")
That a RED test fails for the stated reason or a named mutant is caught; that a test's expected output equals the spec's;
that the manual's words equal the spec's (lint checks flags only); the start of a wrapped hunk; whether the step order is best;
the toolkit PR's CI. The gate was run at plan time only: `--built --full` and `TOOLKIT_DIR` modes are untested against a real build.

Counts: Critical 0, Important 0, STOP 5, Minor 0
