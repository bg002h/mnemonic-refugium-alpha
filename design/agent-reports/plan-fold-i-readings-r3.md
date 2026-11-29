C/I/M/N = 0/3/2/2

# Review r3: build plan for spec PR 76 (fold I readings)

- **From the r2 fold (`379a2cea`, Opus 5.5 at high effort per the dispatch):** 4 of 7 (I-3, M-1, N-1, N-2). The rest (I-1, I-2, M-2) were in the plan before that fold.
- **Head reviewed:** `8994716f` on `plan/fold-i-readings` (draft PR #79). Base `master` `69014623`.
- **Reviewer:** Opus 5.5. Effort is whatever the dispatch set (the `reviewer` agent definition says high). A session cannot read its own effort, so this is not stated as fact.
- **Question:** can a Sonnet implementer follow the plan literally and build items (4), (6), (8), (9) and (11) with no judgement of its own?

## r2 I-1: closed for what it named

- 5.1 is now a fenced block that starts with `cd /scratch/code/shibboleth/mr-fold-i-readings-build &&`. It is `&&`-chained, gated by `test -s`, and gives `--base master --head build/fold-i-readings`. The branch already exists on the remote, because step 3 pushed it with `-u`.
- The brief no longer has the `<base>..<head>` placeholders. It uses `git diff origin/master...build/fold-i-readings` in the build worktree. The three-dot form diffs against the merge-base, so it stays right if master moves (for example, batch 1 PR 81 merging first). The plan and the report are now named by absolute path.
- 5.3's persist step is a fenced `test -f … && git add … && git commit … && git push origin build/fold-i-readings`. A missing report stops the run.
- What I measured: the build and toolkit worktree paths do not exist yet (`ls`), so step 0 and step 4 are not blocked. Both origins resolve to `bg002h/…` (`git remote -v`). In gh 2.102.0, `gh pr create` takes `-R/--repo`, `-H/--head` and `-F/--body-file`, and `gh pr edit [<number>|<url>|<branch>]` takes `-F` and `-R`.
- What is left over is the same class of defect in commands r2 did not name: step 4's toolkit PR and the mr PR body edits. That is I-1 below, so it is not a reopening of r2 I-1.

## Important

### I-1: The toolkit PR and the mr PR each need the other's link first, and neither the toolkit PR nor either body edit has a command (pre-existing)

- **Where:**
  - §4 step 4, L567-L571: "Then open it as a DRAFT PR, after the mr PR (step 5) exists … its body … with the mr PR's link … Add the toolkit PR's link to the mr PR's body."
  - Step 5.1, L581-L582 and L601-L603: "First write the body below … then run". The body's **How** includes "the toolkit PR's link; the review verdict once in."
- **Failure:**
  - Step 5.1 says to write the whole body file, with the toolkit PR's link, before `gh pr create`. Step 4 says the toolkit PR opens only after the mr PR exists. Followed literally, the implementer has no link to write.
  - It has to choose one of three things. It can write a placeholder, which the plan never names. It can leave the link out. Or it can open the toolkit PR first, against step 4's order.
  - Opening the toolkit PR has no command at all. There is no `--repo`, no `--head`, no `--base` and no working directory. Step 5's new preamble says "Every command of this step runs from the build worktree", so a literal reader who opens it there gets a PR on `bg002h/mnemonic-refugium`. With no `--head`, gh picks the current branch `build/fold-i-readings`, which already has a PR, so gh errors. With `--head build/mr-fold-i-readings-manual`, the branch is missing from that repo, so the API errors.
  - Run from the subagent's default directory (the coordinator worktree, a mnemonic-refugium checkout on `coordinator`), it opens a PR from `coordinator` into master. That is r2 I-1's failure, moved to step 4.
  - "Add the toolkit PR's link to the mr PR's body" and "the review verdict once in" are both edits to a PR that already exists. Neither has a command (`gh pr edit`) or a working directory.
- **Fix:** move the toolkit PR into step 5 as a new 5.2 and renumber the rest.
  - In step 4, replace L567-L571 with: "Its PR is opened in step 5.2."
  - In 5.1, change the body's **How** item to say that the body file holds the literal line `Toolkit manual PR: (added in step 5.2)`.
  - New 5.2, first: write `/scratch/code/shibboleth/mr-fold-i-readings-build/target/gate/manual-pr-body.md`. It holds Before / After / How, the mr PR's URL from 5.1, and the attribution lines. Then run as one Bash call:

    ```sh
    cd /scratch/code/shibboleth/mt-mr-fold-i-readings-manual && test -s /scratch/code/shibboleth/mr-fold-i-readings-build/target/gate/manual-pr-body.md && gh pr create --repo bg002h/mnemonic-toolkit --draft --base master --head build/mr-fold-i-readings-manual --assignee bg002h --title "manual: mr chapter, build readings of fold I (refugium spec PR 76)" --body-file /scratch/code/shibboleth/mr-fold-i-readings-build/target/gate/manual-pr-body.md
    ```

    Expected: the toolkit PR's URL. Anything else: stop and ask.
  - New 5.2, second: replace the placeholder line in `pr-body.md` with that URL, then run:

    ```sh
    cd /scratch/code/shibboleth/mr-fold-i-readings-build && test -s target/gate/pr-body.md && ! grep -q '(added in step 5.2)' target/gate/pr-body.md && gh pr edit build/fold-i-readings --repo bg002h/mnemonic-refugium --body-file target/gate/pr-body.md
    ```

    Expected: the mr PR's URL.
  - Name the same `gh pr edit` block as the way to add "the review verdict" before step 5.4's offer.

### I-2: The final Minors/Nits FOLLOWUPS commit is never pushed before the PR is offered (pre-existing)

- **Where:** step 5.3, L649-L652: "Minors and Nits are not fixed: each goes to `design/FOLLOWUPS.md` as `deferred-minor` … in its own commit." Then 5.4, L653-L655: "Then offer the PR to Brian. Never add a commit after offering it".
- **Failure:**
  - The only push in the review loop is at the end of the persist block. A fold commit gets pushed by the next round's persist block, but the last round has no next round.
  - The last round reaches 0 C / 0 I with Minors or Nits. Its report is persisted and pushed. The implementer then makes the FOLLOWUPS commit, which no command pushes, and offers the PR.
  - Brian reviews and merges the PR as GitHub shows it, without that commit. The step 5.4 rule then forbids pushing it afterwards.
  - The deferred-minor records, which RULES.md requires instead of fixes, never reach master. They exist only on a local branch. Otherwise the implementer has to decide on its own to push, which the plan does not say.
  - That commit also has no fenced block. A fresh Bash call starts in the coordinator worktree, which has its own `design/FOLLOWUPS.md`. Only the preamble sentence keeps the commit off the `coordinator` branch.
- **Fix:** give 5.3's last sentence a fenced block, run before 5.4:

  ```sh
  cd /scratch/code/shibboleth/mr-fold-i-readings-build && git add design/FOLLOWUPS.md && git commit -m "FOLLOWUPS: fold I readings build review Minors and Nits (deferred-minor)" && git push origin build/fold-i-readings && test "$(git rev-parse HEAD)" = "$(git rev-parse origin/build/fold-i-readings)" && echo pushed
  ```

  Then add to 5.4: "Offer only after `pushed`."

### I-3: The re-review brief says nothing about the previous round, so the closure check and the fold accounting fall to the implementer (from r2 fold)

- **Where:** step 5.3, L643-L649. The r2 fold's new text says the re-review report is "given in the brief in place of the first path". So the re-review brief is the first brief, verbatim, with one path changed. The same paragraph then says: "say how many of its C/I/M/N came from the previous fold's commit and which model and effort wrote it."
- **Failure:**
  - The re-reviewer gets no previous report path and no fold commit hash. Nothing tells it that this is a re-review.
  - It cannot check that each previous Critical or Important is closed. Nor can it tag findings "from fold", which the `reviewer` agent definition does only "for a re-review".
  - That leaves the implementer, who wrote the fold, to decide which new findings its own fold caused, with no method given. That is an "implementer must choose" gap. It is also the responder acting as scribe for the fold accounting that RULES.md requires.
  - A literal re-review can also miss an unfixed Important that a fresh pass does not hit again.
  - Before the fold the brief for the re-review was unspecified. The fold's text now pins it to the first brief, which is why this is tagged "from r2 fold".
- **Fix:** replace "given in the brief in place of the first path" with: "given in the brief in place of the first path, and with this sentence added at the brief's end: "This is re-review r<N>. The previous report is `/scratch/code/shibboleth/mr-fold-i-readings-build/design/agent-reports/<previous report file>`, and its fold is commit `<fold hash>` (`git show <fold hash>` in the build worktree). First check that each of that report's Critical and Important findings is closed. Then tag every finding 'from fold <fold hash>' or 'pre-existing', and head the report with the fold-caused count."" Also say that the implementer copies that count into its report to Brian and does not derive one of its own.

## Minor

- **M-1 (from r2 fold):** The brief now says the reviewer "starts elsewhere, so its brief gives absolute paths", but it still names the spec, RULES.md and "the toolkit manual PR's texts" with no path. The coordinator worktree's spec lags master once batch 1 merges, because its merge-base is `3e8edd0a`. Fix: name `/scratch/code/shibboleth/mr-fold-i-readings-build/design/SPEC_refugium_mr1.md`, `/scratch/code/shibboleth/refugium-coordinator/coordinator/RULES.md` and `/scratch/code/shibboleth/mt-mr-fold-i-readings-manual/docs/manual/src/40-cli-reference/45-mr.md`.
- **M-2 (pre-existing):** The advice lens follows "When create refuses a root" in `mr --help` but names no binary. The installed `mr` may be an older build. Fix: "the build's own `mr --help` (`cargo run --locked -q -p mr-cli -- --help` in the build worktree)".

## Nit

- **N-1 (from r2 fold):** Only the `…-r2.md` report name is given. A third round's name (`-r3.md`) is left to the implementer to extrapolate.
- **N-2 (from r2 fold):** Every round's persist commit message differs only in its counts. Add the round, for example `(r2, 0/0/1/2)`.

0 / 3 / 2 / 2
