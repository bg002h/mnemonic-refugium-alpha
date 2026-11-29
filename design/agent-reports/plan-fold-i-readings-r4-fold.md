# Fold of review r4: build plan for spec PR 76 (fold I readings), with the review loop cut

- **Report folded:** `design/agent-reports/plan-fold-i-readings-r4.md`, C/I/M/N = 0/2/3/2 (reviewed `c1601634`, persisted at `63295ed2`). Both Importants came from the r3 rework of steps 4-5.
- **Fold commit:** `1a912a5a` on `plan/fold-i-readings` (draft PR #79). `git diff 63295ed2..1a912a5a` is the fold alone. Normal push.
- **Author:** Opus 5.5, the plan's author. Effort is whatever the dispatch set; it is not stated here as fact.
- **Ruling:** Brian, 2026-10-11, "agree". The scripted review, fold and offer flow is cut from the plan. The coordinator now runs the review loop, the folds, the offer and the merge through its own agents.
- **Plan length:** 1794 lines before, 1730 after.

## What the plan now ends with

The implementer's last steps are:

- **5.1:** open the mr PR (draft, `--repo`, assigned to bg002h).
- **5.2:** open the toolkit PR from the toolkit worktree, then add its link to the mr PR's body with `gh pr edit --repo`.
- **5.3:** a final check. Both worktrees' `git status --porcelain` is empty, `HEAD == origin/<branch>` in both, and both PRs are drafts at that head. It prints `branches-clean-and-pushed`.
- **5.4:** the hand-off. It sets the six header lines of `coordinator/status/mr-fold-i-readings-build.md` (`State: ready for review`), commits only that file, and pushes `coordinator`. It prints `status-pushed`.

One sentence follows: the coordinator runs the whole-diff review on Opus, the folds and the offer, and the implementer stops after 5.4 and waits.

Removed: the old 5.3-5.8 (the brief, the persist, the fold, the FOLLOWUPS recording, the verdict and the offer) and the review-brief marker text.

## Findings and actions

| r4 id | Action |
|---|---|
| I-1 (a fold touching the manual, or adding a file, had no command; `offer-ok` passed with it unpushed) | **Closed** by 5.3's porcelain checks on both worktrees and by removing the fold flow from the plan. |
| I-2 (Minors and Nits of earlier rounds never recorded) | **Moot**: recording review Minors and Nits moves to the coordinator. |
| M-1 (no trailers on step 4's message, the persist commit or the FOLLOWUPS commit) | Still applies to step 4's message. The 5.4 status commit added by this fold has the same gap. Filed `mr-plan-fir-r4-m1`, `open` (tag `deferred-minor`). |
| M-2 (the re-review brief cited only the close commit's gate) | `mr-plan-fir-r4-m2`, `resolved-by-removal`. |
| M-3 (a 5.1/5.2 re-run blanks the URL file) | Still applies. Filed `mr-plan-fir-r4-m3`, `open` (tag `deferred-minor`). |
| N-1 (the counts regex accepted an empty count) | `mr-plan-fir-r4-n1`, `resolved-by-removal`. |
| N-2 (the verdict's deferred-minor wording) | `mr-plan-fir-r4-n2`, `resolved-by-removal`. |

Earlier deferred entries that the cut leaves describing removed text: `mr-plan-fir-r1-m4` (the deferred-minor line template), `mr-plan-fir-r3-m1` and `mr-plan-fir-r3-m2` (the brief's paths and `mr --help`), and `mr-plan-fir-r3-n2` (the round in the persist message). Their statuses are unchanged. Re-marking them is the coordinator's call.

## Toolkit lint correction (coordinator, 2026-10-11)

The 10 `44-mk-cli.md` lint FAILs are not pre-existing on toolkit master. CI's `make lint` is green against the pinned mk-cli-v0.13.0. The local FAILs came from a dev-build `~/.cargo/bin/mk` (source: toolkit `design/agent-reports/mk-cli-lint-pr100-review-round-1.md`). Step 4 now runs the full lint and expects exit 0:

```
make -C docs/manual lint MD_BIN=/scratch/cache/ci-tools/bin/md MK_BIN=/scratch/cache/ci-tools/bin/mk MS_BIN=/scratch/cache/ci-tools/bin/ms MR_BIN=$P/target/debug/mr
```

`MR_BIN` is the build's own `mr`, so the mr lines are checked too. §7 no longer lists the full lint as uncovered. `~/.cargo/bin/mk` was not touched. A dated note in `plan-fold-i-readings-r1-fold.md` corrects its "pre-existing" wording.

## Gate

No code edit changed, so there was no nextest run. All 8 blocks of steps 4-5 were extracted from the plan and run as written with zsh from fresh Bash calls, against stand-ins under `target/standins` (gitignored):

- local bare remotes: refugium master `69014623`, toolkit master `4d703bb4`, and the coordinator branch at `98e2cf9d`;
- clones standing in for the build worktree (with stand-in RED, GREEN and close commits and the GREEN-built `mr`), the toolkit repo and the coordinator worktree.

The four absolute paths were the only substitution. `gh pr create` ran for real with `--dry-run` appended; `gh pr edit` and `gh pr view` were stubbed.

| Run | Result |
|---|---|
| step 4 | message `(refugium GREEN b7d0d85b)`; `plan-edits: applied 5 edit(s) of step T`; markdownlint `Summary: 0 error(s)`; cspell 0 issues; lychee 0 errors; **full `make lint` exit 0** (`[lint] OK`, 0 FAIL, `MR_BIN` set); pushed; `manual-pushed` |
| 5.1 | body with 3 hashes and the gate lines; dry run: draft true, base master, head build/fold-i-readings, assignee bg002h |
| 5.2 | toolkit body with the mr URL; dry run on bg002h/mnemonic-toolkit, head build/mr-fold-i-readings-manual; placeholder replaced; `gh pr edit` |
| 5.3 | `branches-clean-and-pushed` and both URLs. It stopped (exit 1) in each of three cases: an untracked file in the toolkit worktree, a modified file in the build worktree, and an unpushed commit. |
| 5.4 | `status-pushed`. The commit touches only the status file (6 lines; the A/B and lint-note sections stay intact). An unrelated staged change in the coordinator worktree stays staged and is not committed. |
| `python3 scripts/trace-quote-check.py` | exit 0, 192 pieces: 0 new, 192 allowlisted; 0 stale; 0 unparsed |
| `python3 scripts/test_plan_edits.py` | `Ran 3 tests`, `OK` |
| `plan-edits.py --check` | R 15, G 6, B 11 (stand-in hashes) apply |

Stand-ins: `target/standins` in this worktree. They are ignored by git and need no recursive delete outside the worktree.
