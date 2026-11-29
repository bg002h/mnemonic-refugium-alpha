Claude Sonnet 5.5 (claude-sonnet-5-5), 2026-11-19. Report: mr wait-range slim plan (PR #200, draft).

## What was written

- `design/PLAN_mr_wait_range.md`: inputs/base/tools (reference build `/scratch/cache/au2-mwr`, read only), steps S0-S8
  (E89 first as its own commit, RED rows, function, plain sites, lock-rule sites, one re-expectation commit with the six
  vectors, five snaps, seven goldens, w14s1 `E88` list and BASE, `g_unstage_e88`; toolkit manual PR; pin bump), the RED
  rows table (five new rows, E89's test, w14s1, the three captured bases) with expected output and the wrong implementation
  each catches, a 16-site map, tests that change (all 89 named, rule per kind), ITEM 1-8 to step and FOLLOWUPS
  `mr-wait-range-bi-1..7`, a DISP line for each of the 13 `mwr-*` lines, FILTER counts, STOPs, toolkit manual step. No code blocks.
- `design/PLAN_mr_wait_range-coverage.tsv`: 155 quotes (every unit of §17, every E88 pointer sentence before it, every E89
  sentence of API §3.10) to row, step, site, test or "not this plan's".
- `scripts/plan-mr-wait-range-gate.sh` (plan, `--built`, `--spec-gate`).

## Gate output

Plan mode, exit 0: `plan-mr-wait-range-gate: 155 map quotes, 10 rows, 16 sites, 89 tests, 0 miss(es)`.

RED run (one GREEN quote of the table row changed to "160 blocks (1 to 3 days)", via `PLAN=`): `MISS: row
e88_blocks_wait_text_table: GREEN quote not in the spec: '160 blocks (1 to 3 days)'`, exit 1. A second RED (a FILTER now-count
changed 1 to 2): `MISS: FILTER mr-codec test(/(^|::)api_first_epoch_none$/): 1 tests, expected 2`, exit 1.

Not run: `--built` (no build), `--spec-gate` (slow plant; the spec gate is S0's step).

## Not covered (the script's own line)

That a RED test fails for the stated reason or that a wrong implementation of the sites or the lock rule is caught (only item
1's six mutants are run here); that a test's expected output equals the spec's; that the manual's words equal the spec's;
that a coverage owner is the best one for its sentence (existence only); step order beyond "a step exists"; the mutation gate;
CI's other jobs; the plant's code.

## STOPs (plan section 10; the plan follows the recommendation)

- STOP-P1 (`mwr-r2-m2`): fourth case of `e88_far_lock_time_axis_height_sets` (block `older(v)` over a moved `after(H)`); the
  review's fixture does not obviously make `older` the opening, so no output is fixed. Recommendation: spec fold adds a measured case.
- STOP-P2 (`mwr-r1-m1`): the manual's <W> written as "\<N\> blocks (\<A\> to \<B\> days)" and "a day range under a year too"
  misstates waits under 160 blocks. Recommendation: fold the spec first; the plan follows the spec as it stands.
- STOP-P3 (`mwr-r1-m2`): whether STAGE2's no-card-string guard runs over the new `E88` list. Recommendation: apply it.
- STOP-P4: `blocks_wait_text` below N = 1 (spec states a precondition only). Recommendation: precondition only, no test.

## Notes

- The brief says "the three new §17 rows"; §17 has five (table, opens_soon, current short, tie, far-lock); all five are planned.
- The catalog row for the new script (`scripts/catalog/mnemonic-refugium.tsv`) lives in the coordinator repo; not edited here.
  Row text owed: `plan-mr-wait-range-gate.sh`, "mr wait-range build plan gate: coverage map, rows, sites, ITEM/CLOSE/DISP,
  item 1 mutants, FILTER counts; `--built` with `BUILD_BASE`; `--spec-gate`".
- The TRACE Quote cells of the five new rows are left to the build (a sentence of the §17 Rows bullet, resolved by
  `trace-quote-check.py`); the plan treats that as mechanical, not a product point.
- S6 keeps test-first for the 71 pinned tests by an uncommitted patch (RED seen at S2, saved outside the tree, applied in S6),
  because the spec requires one re-expectation commit.

Counts: 0 Critical, 0 Important, 0 Minor, 0 Nit (author report; 4 STOPs).
