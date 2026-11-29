C/I/M/N = 0/2/3/2

# Review r4: build plan for spec PR 76 (fold I readings)

- **From the r3 fold (`4775a9b7`, Opus 5.5 at high effort per the dispatch):** 5 of 7 (I-1, I-2, M-3, N-1, N-2). M-1 and M-2 were in the plan before that fold.
- **Head reviewed:** `c1601634` on `plan/fold-i-readings` (draft PR #79). Base `master` `69014623`.
- **Reviewer:** Opus 5.5. Effort is whatever the dispatch set; a session cannot read its own effort, so it is not stated as fact.
- **Question:** can a Sonnet implementer follow the plan literally and build items (4), (6), (8), (9) and (11) with no judgement of its own?

## r3 closures

- **r3 I-1: closed.** The toolkit PR is opened in 5.2 (L599-L613) after the mr PR, from the toolkit worktree with `--repo bg002h/mnemonic-toolkit --head build/mr-fold-i-readings-manual`. 5.1's body carries the placeholder `Toolkit manual PR: (added in step 5.2)`, and 5.2 swaps it and runs `gh pr edit`. Step 4 (L556-L557) defers the PR to 5.2.
- **r3 I-2: closed.** 5.6 (L664-L668) commits, pushes and checks `HEAD = origin/build/fold-i-readings`. 5.8 (L680-L687) refuses the offer unless both PRs are drafts whose `headRefOid` is the local HEAD.
- **r3 I-3: closed.** From round 2 on, 5.3 (L618) appends a paragraph that names the previous report by absolute path and the fold hash, asks for the closure check, the from-fold tags and the from-fold count on line 2. 5.4 (L638-L640) says to pass that count on and never derive one.

## What I measured (real `gh`, read-only)

- `gh pr view <full URL> --repo bg002h/mnemonic-refugium --json isDraft,headRefOid --jq …` on PR 79: exit 0, `true c1601634…`. So the URL argument plus `--repo` form that 5.2, 5.7 and 5.8 use is accepted. `gh pr edit` uses the same PR finder.
- The shell Claude Code's Bash tool runs here is zsh 5.9.2 (`$ZSH_VERSION`), not the session's login fish. `${#X}`, `[ ]`, `case` and `PREV=` all work.
- Each marker (`mr-pr-body`, `manual-pr-body`, `review-brief`) appears on exactly 2 lines.
- The three `--grep` patterns match 0 commits in `69014623..c1601634`, so merging PR 79 adds no false match.
- Toolkit `origin/HEAD` is `master`. The repo is public, and draft PRs are in use (2 found). `markdownlint-cli2`, `cspell` and `lychee` are in `~/.local/bin`. Neither worktree path exists. `build/fold-i-readings` and `build/mr-fold-i-readings-manual` exist in neither repo.

None of the stand-ins hides a real `gh` failure that I could find. The PR number is never parsed out of the output: the URL files hold `gh pr create`'s stdout, which is only the URL when stdout is not a TTY, and the URL is passed back as the selector. The body files are absolute paths or are relative to the block's `cd`. `--head` is the bare same-repo branch form, and both branches are pushed before their `gh pr create` runs (step 3 `-u`, step 4 `-u`). Each stop condition I traced can fire: 5.1 and 5.2 have their `grep -q` checks, 5.3 has `test -f $PREV` inside the `if`, 5.4 has the first-line regex and a no-op commit, 5.6 has the empty commit, 5.7 has the `case`, and 5.8 has the head and draft comparisons.

## Important

### I-1: A fold that touches the toolkit manual, or adds a file, has no command; 5.8 then says `offer-ok` with the fix unpushed (from r3 fold)

- **Where:**
  - 5.5, L643-L656: "Make the fixes with your file-editing tool … `git add -u && git commit -F target/gate/fold-msg.txt && git push origin build/fold-i-readings`", run in the build worktree only.
  - 5.8, L681: the toolkit check is `headRefOid` = `git -C …/mt-mr-fold-i-readings-manual rev-parse HEAD`.
  - The review brief, L712, sends the reviewer to "the toolkit manual PR's texts against the build's". RULES.md says "Any `mr` … printed-text change updates the toolkit manual chapter in lockstep".
- **Failure:**
  - The reviewer is asked to check the manual. One plausible Important is that T6's no-role text or a seats line in `45-mr.md` disagrees with the build. Another is an advice-lens finding that changes a printed text in `rootrun.rs` or `error.rs`, which by RULES.md must also change `45-mr.md`.
  - Case A, a manual-only fix: the implementer edits `/scratch/code/shibboleth/mt-mr-fold-i-readings-manual/docs/manual/src/40-cli-reference/45-mr.md`. 5.5's `git add -u` in the build worktree stages nothing, so `git commit` fails. The block stops and the implementer must choose how to commit and push to the toolkit branch, which the plan never says. That is an "implementer must choose" gap.
  - Case B, code and manual together: the build fold commits and pushes. The toolkit edit stays uncommitted in the toolkit worktree. Its HEAD is unchanged and still equals the toolkit PR's `headRefOid`, so 5.8 prints `offer-ok`. The re-reviewer may read the fixed file from the worktree and pass it. Brian is offered a toolkit PR whose GitHub text disagrees with the build: a false PASS of the offer check, and a wrong manual.
  - The same false `offer-ok` follows a build-side fold that adds a file, such as a new test file, its `tests/all.rs` line, or a snapshot. `git add -u` skips untracked files and step 3's gate passes on the local disk, but the commit lacks the file. 5.8 checks only HEAD against origin, not a clean tree. §1 L46-L48 says there is no new test file and no insta snapshot, but nothing tells the implementer that a fold needing one is a stop.
  - Before the fold, the text had no fold command and no offer check at all. The r3 fold added the `git add -u` block and the 5.8 check, which now reports success in these cases.
- **Fix:**
  1. In 5.5, after `git add -u`, add `&& test -z "$(git status --porcelain)"` before `git commit`. Add the sentence: "An untracked file left by a fix (a new file of any kind): stop and ask."
  2. Add a 5.5b block, run when the fold changed `45-mr.md`:

     ```sh
     cd /scratch/code/shibboleth/mt-mr-fold-i-readings-manual/docs/manual && markdownlint-cli2 src/40-cli-reference/45-mr.md && cspell --no-progress src/40-cli-reference/45-mr.md && lychee --offline --no-progress src/40-cli-reference/45-mr.md && cd ../.. && git add docs/manual/src/40-cli-reference/45-mr.md && test -z "$(git status --porcelain)" && git commit -m "manual: fold whole-diff review round <N> of refugium build/fold-i-readings" && git push origin build/mr-fold-i-readings-manual && test "$(git rev-parse HEAD)" = "$(git rev-parse origin/build/mr-fold-i-readings-manual)" && echo manual-pushed
     ```

     Say that a fold changing any printed text in `crates/` that `45-mr.md` quotes must also change `45-mr.md` and run 5.5b. A fold changing only the manual skips the 5.5 block.
  3. In 5.8, add `test -z "$(git status --porcelain)" && test -z "$(git -C /scratch/code/shibboleth/mt-mr-fold-i-readings-manual status --porcelain)" &&` before `echo offer-ok`.

### I-2: Minors and Nits of every round but the last are never recorded (from r3 fold)

- **Where:** 5.6, L658-L663: "**Minors and Nits** of the last round are not fixed: each goes to `design/FOLLOWUPS.md` … (skip this block when the last round has no Minor and no Nit)". 5.7, L673: the verdict says "its Minors and Nits are `deferred-minor`" for round `N` only. 5.5 folds only "each Critical or Important".
- **Failure:**
  - Round 1 reports, say, 0/1/2/1. 5.5 folds the Important and nothing records the two Minors and the Nit.
  - Round 2's brief (5.3's paragraph) asks only that the earlier "Critical and Important findings" be closed, so the re-reviewer need not repeat round 1's Minors.
  - Round 2 reports 0/0/0/0. 5.6 is skipped as written, and 5.7 writes a verdict claiming deferred-minors.
  - Round 1's three findings reach no FOLLOWUPS line. RULES.md requires "Minors and Nits go to `design/FOLLOWUPS.md` (status `deferred-minor`)". The findings exist only in a persisted report that nothing points to.
  - The pre-fold text said "Minors and Nits are not fixed: each goes to `design/FOLLOWUPS.md`", with no round limit. The fold's "of the last round" and its skip rule narrowed it.
- **Fix:** In 5.6, replace "Minors and Nits of the last round" with "the Minors and Nits of every round, 1 to N (each persisted report), one line each, naming its round and id". Replace "skip this block when the last round has no Minor and no Nit" with "skip it only when no round has a Minor or a Nit". In 5.7's `Review:` text, replace "its Minors and Nits are" with "the Minors and Nits of every round are".

## Minor

- **M-1 (pre-existing):** The step 4 `manual-msg.txt`, the 5.4 persist commit and the 5.6 FOLLOWUPS commit carry no attribution trailers. RED (L376-L377) and the fold (L650) do. Fix: add the system reminder's trailers to each, as 5.5 does.
- **M-2 (pre-existing):** On a re-review, the brief (L712) still calls "the gate results in the close commit's message" settled, but the latest gate run is in the fold commit's message. Fix: "in the close commit's message and in each later `fold:` commit's message".
- **M-3 (from r3 fold):** In 5.1 and 5.2, `> target/gate/{mr,manual}-pr-url.txt` empties the file before `gh` runs. A re-run after a partial failure blanks the URL of a PR that exists, and the plan gives no recovery command. Fix: name the recovery, `gh pr view build/fold-i-readings --repo bg002h/mnemonic-refugium --json url --jq .url > target/gate/mr-pr-url.txt`, with the toolkit equivalent.

## Nit

- **N-1 (from r3 fold):** The counts regex in 5.4 and 5.7, `[0-9]*/[0-9]*/…`, accepts an empty count (`C/I/M/N = ///`). Use `[0-9]\{1,\}`.
- **N-2 (from r3 fold):** 5.7's verdict says the Minors and Nits are `deferred-minor` even when there were none and 5.6 was skipped.

0 / 2 / 3 / 2
