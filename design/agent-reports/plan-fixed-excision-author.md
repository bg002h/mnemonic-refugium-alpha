# Plan author report: FIXED excision (W54, W70)

Author: slim-plan agent (resume after machine crashes). Plan branch
`plan/fixed-excision`, base `spec/fixed-excision` head 5dfbfcd9, code 5ed5b66f.
Findings are appended as they are found.

## Findings so far

- M (spec label): the spec's "29 text-reverted" and "6 reverted with them"
  groups are not all failing tests. Measured on old production with the
  reverted tests applied (35 rows): 27 FAIL (red) and 8 PASS (control). The 8
  are the 4 `jf15_*`, `jf5_13`, `jf5_q3r1`, `jf6_r6_11_ended` and
  `m11_address_migrating_no_rows_no_commands`. Two of the "6 pass before and
  after" (`jf6_s50r1_i1_*`) in fact fail; four of the "29" (`jf15_*`) pass.
  The plan keys its kinds to the measurement, not the label.
- M (spec gap): two red rows the spec does not name, `m11_golden_member` and
  `m11_golden_pinned_constants`, go red only through the snapshots returning
  to d04e90c9. The plan lists them as red rows of kind snapshot.
- M (spec pathspec): Build impact 9 prints `crates/*/tests`, which does not
  match the repo layout; the plan prints `crates/mr-cli/tests
  crates/mr-codec/tests` (spec r1 M-2).
- Note: the spec head already holds the changed TRACE rows (42), the deleted
  W14S2FIX section and the coverage/legs file changes, so the plan PR writes
  no TRACE rows and no allowlist entries.
- Note: `w14s2_typed_kitview_refuges` is listed as rewritten but its TRACE row
  is unchanged.
- Note: `w14s2_wregrow_addendum` ends on W-LOUD's refusal with an
  `override:` assertion today; the rewrite drops it, so it is a red row.
- M (spec revert target): Build impact 9's reverse diffs (PR 131, 127) do not
  apply cleanly at 5ed5b66f. d04e90c9 is a docs commit on the RED baseline
  0bd7bff2, so its tests are ahead of its src and its src still holds FIXED;
  "are d04e90c9's" and "word for word" hold only for the four files of Build
  impact 3 (the gate's revert-check covers those four). Later commits 2d4e91dc
  and 081d0a2c leave FIXED text elsewhere.
- M (spec path): Build impact 3's `handout.rs` is `crates/mr-codec/src/handout.rs`
  (the plan uses the real path).
- M (spec line ref): Build impact 10 names kits.rs L2439 and L2451 for the plant;
  only L2439 holds the text. The gate matches by text, exactly one match.
- M (spec count): Build impact 14's "six flag rows" are five.
- Note: Build impact 14 (`one_value_flag_before`) is a real production edit that
  no item 1-9 names; step 2 of the plan owns it.
- Note: the plant (38 of the 39 re-fixtured rows fail on old fixtures;
  `w14s2_wloud_flag_unneeded` passes); five of the 39 are red rows by measurement.
- Note: a concern about the W-LOUD remedy text is left to a later spec PR.

## Gate evidence

- `bash scripts/plan-fixed-excision-gate.sh plan`: GATE plan: PASS (the plan
  head; output `/scratch/cache/mr-fixed-excision-plan/out/gate-plan-4.txt`).
- RED once on the unmodified spec head (`PLAN_ROWS=95`), the failing line:
  `plan-count: 110 rows, expected 95` then `GATE plan: FAIL`.
- Self-test `python3 scripts/test_plan_fixed_excision_check.py`: all groups OK.
- The `red` and `implementation` modes need the build; they are syntax-checked
  (`bash -n`) and their checker subcommands are exercised by the self-test only.
  Stacking: plan PR base `spec/fixed-excision`; build PR base `plan/fixed-excision`.

Counts: 0 Critical, 0 Important, 0 STOP, 7 Minor (spec text, filed in plan
section 9), 5 Notes.
