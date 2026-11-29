C/I/M/N = 0/1/1/1

# Review r5: build plan for spec PR 76 (fold I readings)

- **From the r4 fold (`1a912a5a`, Opus 5.5, high effort per the dispatch):** 2 of 3 (M-1, N-1). I-1 predates that fold. The fold's new 5.4 makes it worse, as I-1 explains.
- **Head reviewed:** `bf4a4203` on `plan/fold-i-readings` (draft PR #79). Base `master` `69014623`.
- **Reviewer:** Opus 5.5. Effort is whatever the dispatch set; a session cannot read its own effort label, so this is not stated as fact.
- **Question:** can a Sonnet implementer follow the plan literally to draft PRs for items (4), (6), (8), (9) and (11), with no judgement of its own?

## r4 closures

- **r4 I-1: closed.** The fold flow is gone (old 5.3-5.8 were removed, and `grep` finds no `5.5`-`5.8`, `review-brief` or `offer-ok` left in the plan). The only path left where a file can be left behind is in steps 1-4. 5.3 (L610) catches it with `test -z "$(git status --porcelain)"` on both worktrees, `HEAD == origin/<branch>` on both, and `gh pr view` draft plus `headRefOid` on both PRs. Each test sits inside one `&&` chain before `echo branches-clean-and-pushed`, so any failure stops the block. The coordinator's folds are out of scope by ruling.
- **r4 I-2: moot.** No review round runs inside the plan, so no Minors or Nits from one can go unrecorded. Recording them is now the coordinator's job.

## The r4 fold's new text: can each check fail?

- **Step 4, full `make lint` with `MR_BIN` (L548):** real, and it can fail. On toolkit `origin/master`, `docs/manual/Makefile` L52/L294 passes `MR_BIN` to `tests/lint.sh`. There, a set `MR_BIN` adds `mr`'s verbs to the completeness check and runs flag coverage of `45-mr.md` against `$MR_BIN --help` (lint.sh L154-L184). A missing flag or verb FAILs. `test -x $P/target/debug/mr` stops a missing binary from silently skipping the mr lines (empty `MR_BIN` only WARNs). That binary is GREEN's code, because nextest builds it in step 3 and the B edits touch only design files. The direct `markdownlint-cli2`/`cspell`/`lychee` calls earlier in the chain mean lint.sh's "not on PATH; skipping" WARN path cannot pass silently. The new `toolkit` worktree's `target/` and `docs/manual/build/` are ignored, so the lint leaves 5.3's porcelain check clean.
  - Caution for whoever checks this next: the toolkit main checkout at `/scratch/code/shibboleth/mnemonic-toolkit` has a stale working tree with no `MR_BIN`. Read `origin/master`, as step 4's `worktree add … origin/master` does.
- **5.3:** every test can fail. If a URL file is empty, `gh pr view ""` errors and the `test` fails.
- **5.4:** `test -f`, `grep -q '^State: '` and the post-sed `grep -q '^State: ready for review$'` gate the commit. The other five header prefixes exist exactly once each in today's file. `git commit -- $F` commits only that path.

## Important

### I-1: The plan has one fixed branch and worktree, pushes in step 3 and publishes PRs in 4-5, but Brian's confirmed A/B test builds it twice, and the losing arm must stay local and unpushed (pre-existing; worse after the r4 fold)

- **Where:**
  - Plan §1 L40-L45 fixes `build/fold-i-readings`, `/scratch/code/shibboleth/mr-fold-i-readings-build`, `build/mr-fold-i-readings-manual` and `/scratch/code/shibboleth/mt-mr-fold-i-readings-manual`.
  - Step 0 L310 runs `git worktree add -b build/fold-i-readings`. Step 3 L507 runs `git push -u origin build/fold-i-readings`. Step 4 L548 creates and pushes the toolkit branch. 5.1/5.2 open both PRs. 5.4 L622 writes "State: ready for review" into the one shared status file.
  - Against this: `coordinator/status/mr-fold-i-readings-build.md` § "A/B test (Brian 2026-10-11, confirmed "let's run the test")" (coordinator `53a3dd8e`, 15:06, after the plan's first commit at 15:05). Its rule: "build twice from the same base with the same plan and brief: `build/fold-i-readings-sonnet` … worktree ../mr-fold-i-readings-sonnet; `build/fold-i-readings-opus` … ../mr-fold-i-readings-opus … Only the side with fewer r1 C/I … continues to 0/0, the toolkit PR and merge. The other branch stays local and unpushed."
  - The plan never mentions the A/B. The r4 fold record (L61) saw the A/B section and kept it, but changed nothing in the plan for it.
- **Failure:**
  - **Both arms follow the plan literally.**
    - The second arm's step 0 `git worktree add` fails because the branch and path exist. Step 0 is newline-separated, not one `&&` chain, so the next line `cd ../mr-fold-i-readings-build` succeeds into the *other arm's* worktree, and the following checks pass there.
    - Only the `worktree add` error line separates this from the expected output. Deferred nit `mr-plan-fir-r2-n3` already records that step 0's "Anything else" leaves out `worktree add`'s own output.
    - The best case is a stop at step 1, when `plan-edits` meets text it has already applied. The worst case is two implementers in one worktree.
  - **Each arm is given its own worktree, as the A/B rules.**
    - The implementer must rewrite about 20 absolute paths and branch names across steps 0-5 by hand. The plan forbids that ("never copied by hand"), and a Sonnet arm has to choose how.
    - A blind replace of `mr-fold-i-readings-build` also rewrites 5.4's `status/mr-fold-i-readings-build.md`. That file then does not exist, and 5.4 stops.
    - Nothing tells an arm to stop before step 3's `git push`, step 4 or step 5. So the losing arm pushes its branch, pushes a toolkit branch and opens two draft PRs on GitHub. That breaks "stays local and unpushed" and "only the [winning] side continues to … the toolkit PR".
    - After the r4 fold, both arms also overwrite the same status header with "ready for review" and their own PR URLs, so the coordinator's record shows whichever arm finished last.
  - The ruling "the plan ENDS at … both branches pushed … draft PRs" (`c70accf7`, 15:53) came after the A/B confirmation and says nothing about it. The two rulings together leave the arms' procedure undecided. That is an "implementer must choose" gap on the first command.
- **Fix:** before the build starts, the coordinator asks Brian one question and the plan records the answer in §1:
  - **(a)** "Does the A/B still run?" If no, add to §1: "**A/B:** withdrawn (Brian <date>); one implementer runs this plan." Then delete the status file's A/B section in the same coordinator commit.
  - **(b)** If yes, add a §1 bullet **"A/B arms"** that writes out, per arm, the four paths and branch names in full. For example, the Sonnet arm: worktree `/scratch/code/shibboleth/mr-fold-i-readings-sonnet`, branch `build/fold-i-readings-sonnet`. The bullet should:
    - give the exact command that makes each arm's copy of steps 0-3. That command replaces only `/scratch/code/shibboleth/mr-fold-i-readings-build`, `../mr-fold-i-readings-build` and `build/fold-i-readings` (not the toolkit branch, and not `status/mr-fold-i-readings-build.md`);
    - say "an arm runs steps 0-3 with step 3's last block ending at `git commit -F target/gate/close-msg.txt` (no `git push`), then stops and reports";
    - say "only the arm the coordinator names the winner runs `git push -u origin <its branch>`, then steps 4 and 5 with `build/fold-i-readings` replaced by its branch in 5.1's `--head`, 5.3 and 5.4".
  - Either way, step 0 should become one `&&` chain, so that a failed `worktree add` cannot fall through to the `cd`.

## Minor

- **M-1 (from r4 fold):** 5.4 (L622) edits and commits in the coordinator's live worktree with no `git pull --ff-only origin coordinator` first, which coordinator CLAUDE.md requires before changing it. If `git push` is then rejected, a local commit is left with no recovery command. `git commit -- $F` also commits any uncommitted coordinator edits to that file. Fix: start the chain with `git pull --ff-only origin coordinator &&` and `git diff --quiet -- $F &&`.

## Nit

- **N-1 (from r4 fold):** The toolkit PR body's **How** line (L647) still names only markdownlint, cspell and lychee on `45-mr.md`. Step 4 now also passes the full `make lint` with the build's `mr`; add "and the full `make -C docs/manual lint` (with `MR_BIN` = the build's `mr`) exits 0".

0 / 1 / 1 / 1
