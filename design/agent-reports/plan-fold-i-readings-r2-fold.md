# Fold of review r2: build plan for spec PR 76 (fold I readings)

- **Report folded:** `design/agent-reports/plan-fold-i-readings-r2.md`, C/I/M/N = 0/1/3/3 (reviewed `450b1864`, persisted at `ac326844`).
- **Fold commit:** `379a2cea` on `plan/fold-i-readings` (draft PR #79); `git diff ac326844..379a2cea` is the fold alone. Normal push.
- **Author:** Opus 5.5, the plan's author. Effort is whatever the dispatch set; it is not stated here as fact.

## Findings and actions

| r2 id | Verified? | Action |
|---|---|---|
| I-1 | Yes, at `ac326844`. Step 5 had no fenced block and no `cd`. `gh pr create --draft --assignee bg002h …` gave no `--head`, and `gh pr create --help` (gh 2.102.0) says `--head` defaults to the current branch. The brief, given "verbatim", named the report and the plan by relative path and held `<base>..<head>`. | Step 5 now opens by saying that every command runs from the build worktree and every block starts with `cd /scratch/code/shibboleth/mr-fold-i-readings-build &&`. 5.1 is a fenced block: `test -s target/gate/pr-body.md && gh pr create --draft --base master --head build/fold-i-readings --assignee bg002h --title "…" --body-file target/gate/pr-body.md`, with the body written to that file first. The brief now reads `git diff origin/master...build/fold-i-readings`, run in the build worktree, and gives the plan and the report by absolute path. 5.3 is a fenced block: `test -f <report> && git add && git commit && git push origin build/fold-i-readings`. If the report is missing, the implementer stops and asks, and never commits it from another worktree or branch. The re-review's `…-r2.md` is also named by absolute path. |
| M-1, M-2, M-3, N-1, N-2, N-3 | Not checked (not folded). | One FOLLOWUPS entry each, listed below. |

## Gate

No code edit changed, so there was no nextest run. Each edited command was taken verbatim from the plan and run in a fresh zsh started in the coordinator worktree, against a stand-in at the exact build-worktree path. The stand-in was a throwaway clone (no branch in the real repo) on `build/fold-i-readings` at `69014623`, with its push URL disabled.

| Run | Result |
|---|---|
| 5.1, no body file | exit 1; `gh` not run |
| 5.1 with a body, `--dry-run` appended (the only change) | exit 0, "Would have created a Pull Request with: title: build: spec PR 76, build readings of fold I / draft: true / base: master / head: build/fold-i-readings / assignees: bg002h" |
| 5.3, no report | exit 1; no commit |
| 5.3, report at the absolute path | committed on `build/fold-i-readings` in the build worktree; `git push origin build/fold-i-readings` stopped by the disabled URL (exit 128); `git ls-remote origin build/fold-i-readings` is empty |
| `python3 scripts/trace-quote-check.py` | exit 0, `3649 rows … 192 pieces: 0 new, 192 allowlisted); 0 stale allowlist entries; 0 unparsed` |
| `python3 scripts/test_plan_edits.py` | `Ran 3 tests`, `OK` |
| `plan-edits.py --check` | R 15, G 6, B 11 (stand-in hashes) apply |
| `<RED>`/`<GREEN>` in FOLLOWUPS | 0 |

**Left for the controller:** the repo's rm hook blocked deleting the stand-in clone. It was moved off the build-worktree path, so step 0's `git worktree add` is not blocked, to `/scratch/code/shibboleth/zz-standin-mr-fold-i-readings-build-DELETE-ME`. It is safe to delete: a clone with no pushed state.

## FOLLOWUPS entries added (status `open` (tag `deferred-minor`), companion `mr-fold-i-readings`, owning phase none)

| Entry | r2 id |
|---|---|
| `mr-plan-fir-r2-m1` | M-1 step 3's "Any other output" leaves out the eleven `B<n> …: OK` lines |
| `mr-plan-fir-r2-m2` | M-2 the setup line gates nothing after it |
| `mr-plan-fir-r2-m3` | M-3 `hashes-ok` does not check that HEAD~1 and HEAD are RED and GREEN |
| `mr-plan-fir-r2-n1` | N-1 §1 says steps 0 to 3, but step 0's first block has no setup line |
| `mr-plan-fir-r2-n2` | N-2 nothing runs `test_plan_edits.py` |
| `mr-plan-fir-r2-n3` | N-3 step 0's expected output leaves out the `git fetch`/`worktree add` lines |
