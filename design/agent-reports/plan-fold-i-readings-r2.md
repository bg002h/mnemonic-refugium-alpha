C/I/M/N = 0/1/3/3

# Review r2: build plan for spec PR 76 (fold I readings)

- **From the r1 fold:** 5 of the 7 findings (M-1, M-2, M-3, N-1, N-2). The other 2 (I-1, N-3) were already in the plan before the fold. The fold commits `9e05752e` and `b907c4c9` were written by Opus 5.5 at high effort, according to the dispatch.
- **Head reviewed:** `450b1864` on `plan/fold-i-readings` (draft PR #79). Base: `master` `69014623`, which `git ls-remote` shows is still `origin/master`.
- **Reviewer:** Opus 5.5. My effort level is whatever the dispatch set; the `reviewer` agent definition says high. A session cannot read its own effort, so this is not stated as fact.
- **Question:** can a Sonnet implementer follow the plan literally and correctly build items (4), (6), (8), (9) and (11), with no judgement of its own?

## What I measured

- On the branch head's files, `plan-edits.py --check` for R, G and B (with stand-in hashes) gave 15, 6 and 11 edits, all applying.
- `grep -c -e '<RED>' -e '<GREEN>' design/FOLLOWUPS.md` gives 0. So the fold's new deferred-minor entries leave no stray placeholder for step 3's grep to catch.
- I ran step 3's apply block on scratch copies of the three files, in the Bash tool's shell (zsh 5.9.2), with hashes `1a2b3c4d` and `5e6f7a8b`.
  - It printed `hashes-ok`, then eleven `Bn …: OK (…)` lines, then `plan-edits: applied 11 edit(s) of step B to 3 file(s)`.
  - The placeholder grep printed nothing. The counts were `2`, `4` and `1`, as the plan expects.
- With the plan's PATH, `cargo clippy --version` prints `clippy 0.1.85 (4d91de4e48 2025-02-17)`. `cargo-nextest` comes from `~/.cargo/bin`, and `cargo-fmt` from the 1.85.0 toolchain.
- In this shell a failed `cd` stops only its own `&&` chain. The next line of the same call still runs, in the old directory: `(eval):cd:1: no such file or directory`, then `after-failed-cd pwd=…`.
- `/scratch/code/shibboleth/refugium-coordinator` is a worktree of `bg002h/mnemonic-refugium` on branch `coordinator`, and it has its own `design/agent-reports/`.

## r1 Importants: are they closed?

- **I-1 (B9 fails on master): closed.**
  - B9's find block is now master's Status line. The replacement no longer has the FI-12 clause.
  - §1 "Base commit" and step 0's `git diff --stat` name `69014623`.
  - B applies on head (measured). Item (11)'s three texts are not counted by `resolved $GREEN`. But global `--subst` and the placeholder grep together guarantee that B9's `<GREEN>` is filled.
- **I-2 (PATH and cwd do not persist between calls): closed for steps 0-3, which is what r1 asked.**
  - Every fenced block of steps 1-3, and step 0's second block, starts with the setup line.
  - §4 says to run each block as one call.
  - The gate writes `clippy-version.txt`, and the close message pastes it.
  - Step 4 uses absolute paths and `git -C`.
  - Step 5 is not covered: see I-1 below, a different defect of the same kind.
- **I-3 (empty `--subst` gives a false PASS): closed.**
  - The script refuses an empty VALUE with exit 2, and `test_plan_edits.py` pins this, including with `--check`.
  - In step 3, `hashes-ok` gates the apply in one `&&` chain.
  - After the apply, the counts 2/4/1 catch three cases: a skipped apply (0/0/0), swapped hashes (4/2/…), and a missed substitution.
  - The fold's change from r1's pattern is right. The B edits write `` `resolved <GREEN>` `` with the backtick before "resolved", so r1's ``resolved \`$GREEN\` `` would always count 0. `resolved $GREEN` counts B2, B3, B4 and B8, and B6's `` `resolved` (RED … `` is not counted.

## Important

### I-1: Step 5 names no directory, and the reviewer brief's report path is relative (pre-existing)

- **Where:** plan §4 step 5, items 1-3 (L577 `gh pr create --draft --assignee bg002h …`; the verbatim brief at L597-L616, "`git diff <base>..<head>`" and "write it to `design/agent-reports/whole-diff-mr-fold-i-readings.md`"; L618 "Persist the report verbatim in its own commit … push").
- **Failure:**
  - The implementer creates the build worktree in step 0, so no session or subagent can have started there. Its primary directory is somewhere else, most likely the coordinator worktree `/scratch/code/shibboleth/refugium-coordinator/coordinator`. That is a mnemonic-refugium worktree on branch `coordinator` (measured).
  - A reviewer subagent starts in that primary directory, and agent threads reset their cwd on every call. Given the brief "verbatim", it writes `design/agent-reports/whole-diff-mr-fold-i-readings.md` relative to that directory, not into `/scratch/code/shibboleth/mr-fold-i-readings-build`.
  - Step 5.3's "persist the report verbatim in its own commit, push" then finds no report in the build worktree. The implementer has to choose: copy it across, or commit it where it landed. Committing where it landed puts the report on, and pushes, the `coordinator` branch.
  - Step 5 has no fenced block and no `cd`. So `git add`, `git commit` and `git push` (5.3) and `gh pr create` (5.1) run in whatever directory the call starts in.
  - `gh pr create` with no `--head`, run from the coordinator worktree, offers the `coordinator` branch.
  - The brief is also to be passed "verbatim", yet it holds `<base>` and `<head>`, which the implementer has to fill.
  - The fold excluded step 5 from I-2 because "neither runs cargo". But r1's I-2 failure also named `git add` and `git commit` running in the starting directory.
- **Fix:**
  - Give step 5's commands as fenced blocks. Each starts with `cd /scratch/code/shibboleth/mr-fold-i-readings-build &&` and uses `gh pr create --draft --base master --head build/fold-i-readings --assignee bg002h --title "build: spec PR 76, build readings of fold I" --body-file target/gate/pr-body.md`.
  - In the brief, replace `git diff <base>..<head>` with "in `/scratch/code/shibboleth/mr-fold-i-readings-build`, `git diff origin/master...build/fold-i-readings`".
  - Replace the report path with `/scratch/code/shibboleth/mr-fold-i-readings-build/design/agent-reports/whole-diff-mr-fold-i-readings.md`. Do the same for the `…-r2.md` re-review path.
  - Change 5.3 to "commit that file from the build worktree; if it is not there: stop and ask".

## Minor

- **M-1 (from r1 fold):** L456 "Any other output: stop and ask" contradicts the eleven `Bn …: OK (…)` lines that `plan-edits.py` prints before "applied 11" (measured). A literal reader halts after B has already been written. Fix: say "then eleven `B<n> …: OK` lines and `plan-edits: applied 11 …`".
- **M-2 (from r1 fold):** the setup line gates nothing after it. A failed `cd`, or a clippy line other than 0.1.85, still lets the block's next lines run: R/G edits, commits, `git push` (measured: a failed `cd` continues in the old directory). Fix: chain the block with `&&`, or open it with `set -e` and a `test "$(cargo clippy --version)" = "clippy 0.1.85 (4d91de4e48 2025-02-17)"`.
- **M-3 (from r1 fold):** `hashes-ok` checks only that the hashes are 8 characters long, not that HEAD~1 and HEAD are the RED and GREEN commits. If GREEN's `git commit -F` failed (the deferred r1 M-1 path), HEAD is RED, and step 3 still prints `hashes-ok` and 2/4/1. Only eyeballing `git log --oneline -2` catches it. Fix: add `git log -1 --format=%s HEAD | grep -q '^GREEN: build readings of fold I' && git log -1 --format=%s HEAD~1 | grep -q '^RED: build readings of fold I' &&` to the chain.

## Nit

- **N-1 (from r1 fold):** §1 L57 says "every shell block of steps 0 to 3" starts with the setup line, but step 0's first block does not. §4 L299 has it right ("step 0's second").
- **N-2 (from r1 fold):** no gate step and no CI job runs `scripts/test_plan_edits.py`. The I-3 refusal it pins is checked only when someone remembers to run it.
- **N-3 (pre-existing):** step 0's "Anything else: stop and ask" (L324) leaves out the output of `git fetch` and `git worktree add` ("Preparing worktree …", "HEAD is now at …"). A literal reader stops at step 0.

0 / 1 / 3 / 3
