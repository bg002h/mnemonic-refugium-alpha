# A/B build: build readings of fold I (spec PR 76)

Owner's test (2026-10-11, "let's run the test"): the same plan
(`design/PLAN_build_fold-i-readings.md`) and the same brief, built twice from
base `4c3c412c`, steps 0-3, by two implementers at high effort. Usage figures
are the agents' own (task notifications).

| | Arm S (Sonnet) | Arm O (Opus) |
|---|---|---|
| branch | `build/fold-i-readings-sonnet` | `build/fold-i-readings-opus` (local, unpushed) |
| head after step 3 | `0e62e440` | `054daa65` |
| stop-and-ask | none | none |
| gate | all pass (nextest 3717 passed, 31 skipped; rows 9/9; regtest 31/31) | identical |
| tokens | 102,523 | 98,538 |
| tool calls | 30 | 24 |
| minutes | 15.3 | 15.4 |

**Result: the two diffs against `4c3c412c` are identical** apart from each
arm's own RED/GREEN shas cited in the bookkeeping and the toolkit branch's
`-sonnet`/`-opus` suffix (coordinator diff of the two). The r1 reviewer also
re-applied the plan's edits with `scripts/plan-edits.py` and found the staged
files byte-identical to the plan's.

**Review r1:** one blind Opus review covers both arms, since their content is
the same (a second would measure only reviewer variance): base plus the diff,
arm masked, report `whole-diff-mr-fold-i-readings-r1.md`. **0C / 0I / 2M / 3N**;
167,821 tokens, 48 tool calls, 5.8 minutes.

**Winner: arm S.** r1 C/I tie by construction; the owner ruled 2026-10-12 "S
wins because it's cheaper" (by cost per token, not raw token count).

**Reading:** with a plan that leaves no implementer judgement, the
implementing model made no difference to the output on this build.
