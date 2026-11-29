**⚠** r2: 0C/1I/2M/2N
# Review r2: mr wait-range plan, fold b608aaeec (reviewer Sonnet 5.5, claude-sonnet-5-5)

Scope: `git diff 754e75112..b608aaeec`; worktrees under /scratch/cache/review-mwr-plan-r2/. Logs there.

## Runs (mandatory check 1)
- I-1 cmp loop, as printed (bash): in the base tree prints 18 DIFF lines; run in /scratch/cache/au2-mwr against itself prints
  nothing. All 18 paths exist in both. It can fail.
- I-2: TRACE copy (r1 `tr` plus the plant's two test files, six rows with the fold's Quote/Rule texts) passes
  `trace-quote-check.py` (0 new) and `trace-runs-check.py` (advisory 0 not listed). Plant: put `mr current --lead 1y` in
  the CLI row's Rule cell: UNLISTED [hint], rc 1. It can fail.
- I-4: `PLANT_TARGET=<own> bash scripts/spec-gate-mr-wait-range.sh /scratch/cache/arch-mwr-plan/plant`: every line PASS,
  "91 of 94 passed by exact name", last line `gate: PASS`, rc 0.
- I-3: F-PINNED sim (see below).

## Findings

Also run: F-PINNED sim (mandatory check 2). Base ef5d6b5bc copy (wt2) with the 71 pinned test fns swapped for the plant's
(24 files changed, as section 5 says); F-PINNED built as the gate builds F-89 (`test(/^(file::name|...)$/)`), run per package
as S3 prints: mr-cli 55 run, 0 passed, 55 failed; mr-codec 16 run, 0 passed, 16 failed (stated reason: the unchanged sites
print today's text). 55 + 16 = 71 matches section 5 by package. Step order after I-3 holds: S2 commits rows (codec test
binary does not compile), S3 writes `blocks_wait_text`, then the clean-tree pinned RED compiles and fails as stated.
I-4 negative: `SPEC_PLANT=<non-plant dir> bash scripts/plan-mr-wait-range-gate.sh --spec-gate` prints "MISS: spec gate failed",
"FAIL runs: 0 passed + 3 failed != 94", "gate: FAIL". Snapshots carry no `assertion_line`, so the I-1 cmp loop does not
trip on test-file line numbers.

Verdict on r1: I-1, I-2, I-3, I-4 closed as their fix texts say, no defect found in the text the fold touches
beyond the stale cross-references below.

### I-1 (r2) [not from b608aaeec; merge ef5d6b5bc / FOLLOWUPS 8a02e7bac] The plan's own gate fails at the branch head (scripts/plan-mr-wait-range-gate.sh:190-191)

`bash scripts/plan-mr-wait-range-gate.sh` (the command the plan's section 1 and S0/S8 print as "this plan's gate") run in
a clean worktree at ef5d6b5bc prints, measured:
```
MISS: mwr-* lines without a DISP: ['mwr-p1-m1', ... 'mwr-p1-m8', 'mwr-p1-n1', 'mwr-p1-n2']; DISP without a line: []
MISS: FOLLOWUPS holds 23 mwr-* lines, the plan counts 13
plan-mr-wait-range-gate: 156 map quotes, 11 rows, 16 sites, 89 tests, 2 miss(es)
```
The brief says "0 miss(es)" on ef5d6b5bc; I get 2 (the 10 `mwr-p1-*` Minors/Nits filed by 8a02e7bac arrived with the merge;
b608aaeec's own tree has 13 lines and passes). Failure: the builder's S0 gate run exits 1 on a plan defect, and the only way
out is a judgement call (what to write as each disposition; whether to touch the count). Fix (run in a copy: the gate then
prints "0 miss(es)"; the dispositions are placeholders the controller may reword, each step token is a real step):
```
@@ file design/PLAN_mr_wait_range.md
@@ anchor
- DISP mwr-r3-n1 | not this plan's | §3.10 step-8 lead-in is a spec edit
@@ old
@@ new
- DISP mwr-p1-m1 | S2 | S2 commits six rows (fold b608aaeec); the `--built` gate's TRACE check of the plan row is not this plan's
- DISP mwr-p1-m2 | S6 | S6's `git status` checks are read per directory (`git status --short -- crates/mr-codec/tests/vectors/`), not tree-wide
- DISP mwr-p1-m3 | S0 | S0 runs after PR #200 is merged, so the gate script is on origin/master
- DISP mwr-p1-m4 | S6 | `g_unstage_e88` copies the years formula into the test and builds the days family with `hot::days_text`
- DISP mwr-p1-m5 | S2 | the TRACE section takes the API table header, Kind O for the output row and A for the function rows
- DISP mwr-p1-m6 | S5 | a tie across one key's alternative paths keeps item 2's first-in-text-order rule at both reading sites
- DISP mwr-p1-m7 | S6 | the re-bless runs the three baseline-binary tests with `MR_*_BASELINE_BIN` set to the build's own `mr`
- DISP mwr-p1-m8 | S2 | F-89 and F-PINNED are built from the TSV and section 5 as section 8 defines them (89 names; 71 with a pinned string)
- DISP mwr-p1-n1 | not this plan's | naming the far-lock row's case by its fixture is a wording edit
- DISP mwr-p1-n2 | not this plan's | plan :22's "every section 17 row" wording is an edit
@@ file scripts/plan-mr-wait-range-gate.sh
@@ anchor
if len(mw) != 13: miss(f"FOLLOWUPS holds {len(mw)} mwr-* lines, the plan counts 13")
@@ old
if len(mw) != 13: miss(f"FOLLOWUPS holds {len(mw)} mwr-* lines, the plan counts 13")
@@ new
if len(mw) != 23: miss(f"FOLLOWUPS holds {len(mw)} mwr-* lines, the plan counts 23")
```
(A hard-coded count will break again at the next filing; deriving it from `len(disp)` is the durable fix, but the equality
on the line above already holds the set, so the count line can simply be dropped.) The DISP wording for m1 to m8 is
not mine to rule: if the controller prefers other dispositions, only the step tokens must stay real plan steps.

## Minors and Nits
- M (from b608aaeec): stale cross-reference. design/PLAN_mr_wait_range.md:199 says the pinned strings are "seen RED first at S2
  as an uncommitted patch"; the fold moved it to S3 (:83-88). Coverage map design/PLAN_mr_wait_range-coverage.tsv:94 owner
  "covered by S2, S6" for the pinned strings likewise (S3, S6). Gate only checks tokens exist, so it passes.
- N (from b608aaeec): plan :36-38 the code span "`python3\nscripts/trace-runs-check.py`" breaks across a line with the
  continuation unindented; reads fine rendered, but a line-wrapped command span is copy-hostile.
- N (from b608aaeec): S0 command's `/scratch/cache/<build>-specgate-target` leaves `<build>` for the implementer to name;
  and `--spec-gate`'s default plant lives under /scratch/cache/arch-mwr-plan, outside the repo (fails closed: "MISS: spec
  gate failed"). Say the plant path is a scratch artefact the controller keeps, or commit it.
- M (pre-existing, filed as mwr-p1-m8): F-PINNED is still produced by no tool; I built it with the F-89 recipe over section 5's
  P lists and it selects 55 + 16, so the recipe is deterministic.

Fold accounting: b608aaeec contributed 0 C, 0 I, 1 M, 2 N (the above); the Important is from the merge's FOLLOWUPS filing.
Fold author Haiku (claude-haiku-5-5), transcription of Opus 5.5 (claude-opus-5-5) texts.

0 C / 1 I / 2 M / 2 N (Sonnet 5.5, claude-sonnet-5-5)
