**⚠ fold r3: I-5 of review-w14s3-plan-r3 is not folded (by brief); it stays open and Important**

# W-14 s3 plan fold r3 (fold of design/agent-reports/review-w14s3-plan-r3.md, commit 4b2e2fee)

Worktree /scratch/cache/w14s3-plan, branch plan/w14-stage3 (PR mr#159). Input head 4b2e2fee.

## Commits (pushed to origin plan/w14-stage3)

- 8eec9697 `plan W-14 s3 r3 fold: I-1..I-4 (owed-to-build)`: the four fixes and four owed-to-build FOLLOWUPS entries. Gate output is in the commit message.
- 8fea7746 `FOLLOWUPS: W-14 s3 plan r3 Minors M-1..M-3 (deferred-minor)`: three deferred-minor entries.

## Per finding

- **I-1 (folded).** Fix text applied at design/PLAN_w14s3.md step R (TRACE bullet) and at FOLLOWUPS `w14s3-build-impact` item (23). Each new text was checked as present in the report (whitespace-normalised). RED: the test row does not exist before the R commit. The report's probe run is the RED: listed "printed" without the allowlist line, `NEW: TRACE … runs nothing printed`, exit 1. Not reproduced here.
- **I-2 (folded).** Test line inserted into scripts/test_plan_w14s3_check.py first. RED: self-test exit 1, `self-test: FAILED: ["passes upto:G1 when nextest's final summary repeats each line"]`. Then the `parse_log` body was replaced (scripts/plan-w14s3-check.py). GREEN: self-test exit 0, `self-test: all plants caught`. Doubled PASS line parses to `{'w14s2s2_bound_equal_after_dates': ['PASS']}`.
- **I-3 (folded).** Applied at design/PLAN_w14s3.md G8. RED not re-run: the capture tests rewrite the base runs.json files, so I did not run them even in a copy. The reviewer's run is the RED (fj1 rewrites 101 lines, fj2 panics `j1: the base run exits 0`).
- **I-4 (folded).** `check-selftest` moved from top level to the first line of the `plan)` case in scripts/plan-w14s3-gate.sh. RED not reproduced: it needs P1 applied to a copy, which the fold does not do. The reviewer's P1 copy run is the RED.

## Deviation from the brief's file list (reverted)

The I-1 fix text says "In this commit, append ... scripts/trace-runs-allowlist.txt". I first appended the two lines in the fold. The brief does not name that file, and "this commit" is the build's RED commit, where the test is written. With the line in, the trace-runs check exited 1 (`0 misses … 1 stale allowlist entries`) and the plan gate would have failed. I reverted it with `git checkout`, and trace-runs exits 0 again. The allowlist line is owed to the build (in I-1's owed-to-build entry).

## Owed-to-build entries

FOLLOWUPS entries `w14s3-r3-I1` to `w14s3-r3-I4` (status `owed-to-build`, owning phase W-14 stage 3 build). Each has a **RED row** field, because each fix touches a printed command, expected output or test. The entries use the heading-plus-bullets format of the earlier rounds, not a single line.

## Gate and self-test (run once each, after the fold edits)

- `bash scripts/plan-w14s3-gate.sh plan` > log, exit 0. Last line: `GATE plan: PASS` (12 PASS lines, including check-selftest).
- `python3 -I scripts/test_plan_w14s3_check.py`, exit 0. Last line: `self-test: all plants caught`.
- Before the fold, the same two commands also passed (baseline, exit 0 each).
- trace-runs (plan mode) exit 0 with the allowlist untouched.

## Not done

- I-5 is not folded (brief). It stays Important; the report's I-5 fix text is not applied.
- The Minors are filed but not folded.
- Full CI, toolkit steps and build gates were not run; this is a plan fold.

C / I / M / N: 0 / 0 / 0 / 0 new in this fold (I-5 of the r3 report remains open, Important)
