# Review: mnemonic-toolkit 54242eb7 (flag-lint mutation test slice fix), PR 106

Reviewer: independent adversarial, read-only. Worktree
`/scratch/code/shibboleth/mt-mr-batch-1-manual`, branch
`build/mr-batch-1-manual`, HEAD 54242eb7. Scope: the 6+/2- change to
`ci/doc-flag-lint.test.sh` only; the rest of batch 1 is out of scope.

## Verdict

The fixed test cannot pass vacuously in any case I could construct. Every way
of breaking the slice that I tried fails loudly, at the baseline or in the
mutation cases. No live code anywhere else matches lint.sh's `n/6` headers.
One prose reference to "six checks" was left stale by the batch-1 renumber (M-1).

## What I ran (CI's exact command, pinned md/mk/ms from /scratch/cache/ci-tools/bin, mnemonic from target/debug)

- Fixed test on HEAD: **12 passed, 0 failed**, rc 0 (matches the author).
- I captured one real lint output and ran the new `step4()` against rewritten
  copies of it:

| case | slice | baseline outcome |
| --- | --- | --- |
| as-is `n/7` | 16 lines, ends at `5/7` | pass (correct) |
| renumber `n/8` | 16 lines | pass (correct) |
| renumber `n/10` (end `5/10`) | 16 lines | pass (correct) |
| old `n/6` | 16 lines | pass (correct) |
| flag-coverage moved to `5/8`, a new step 4 inserted | empty | loud FAIL ("header not found") |
| header gains a suffix (`4/7 flag-coverage (fwd+rev) ===`) | empty | loud FAIL |
| header in another form (`4 of 7`) | empty | loud FAIL |
| `14/17 flag-coverage` (step 14, not 4) | empty, because `=== 4` does not match `=== 14` | loud FAIL |
| step 5 header absent | runs to EOF, takes in `[lint] FAILED` | loud FAIL, but the message is wrong (M-2) |
| flag-coverage is the last step | runs to EOF, takes in `[lint] FAILED` | loud FAIL, but the message is wrong (M-2) |
| empty lint output | empty | loud FAIL |

- I also ran three end-to-end checks: each copied `tests/lint.sh` with an edit,
  pointed `TESTS` at the copy, and ran the test's baseline plus R1.
  - `n/8` renumber: 2 passed, 0 failed.
  - flag-coverage moved to `5/8`: baseline FAIL "step 4 (flag-coverage) header
    not found…" and R1 FAIL. rc 1.
  - step 5 header removed: baseline FAIL "unmutated manual fails
    flag-coverage", R1 ok. rc 1.
- Why the mutation cases cannot pass vacuously: each one needs its expected,
  flag-coverage-specific substring inside the slice. An empty slice or a wrong
  slice therefore makes them FAIL, never pass. Only the baseline could pass
  vacuously, and two guards now cover it:
  - the new `[ -z ]` check;
  - the existing `flag exemption(s)` check, which is printed only when the
    `if [ -f "$LIST" ]` body of step 4 runs to the end. A step 4 that skips
    after printing its header (missing list) or dies under `set -e` part-way
    therefore still fails the baseline.
- Grep for stranded `n/6` matchers covered `.github/`, `ci/`, `scripts/`,
  `docs/manual/{Makefile,tests}` and the whole repo for `=== [0-9]` and
  `[0-9]/6`. The only matcher is the fixed `step4()`. Every other `6/6` hit is
  historical text in CHANGELOG, design docs or agent reports, which should not
  change. The manual-gui and quickstart lint.sh files keep their own
  numbering, and nothing in CI slices them.

All scratch copies were made under the worktree's `target/` and have been
deleted. `git status` is clean.

## Critical

None.

## Important

None.

## Minor

- **M-1** (stranded by batch-1 commit 8692e898, not by the fix):
  `docs/manual/AUTHORING.md:169-172` still says "Six checks: … CI runs all
  six". lint.sh now has 7 steps (7/7 root-shaped). Fix: "Seven checks: …,
  index bidirectional, root-shaped (tests/root-shaped.sh on 45-mr.md) … CI
  runs all seven". This is prose only; nothing matches on it.
- **M-2** (from the fix commit, but the line it inherits predates it):
  `ci/doc-flag-lint.test.sh:61` ends the slice only at `=== 5/N`. If step 5's
  header disappears or flag-coverage becomes the last step, the slice runs to
  EOF. It then picks up lint.sh's final `[lint] FAILED` line, which the copied
  src/ always produces because cspell and lychee fail there. The baseline
  then reports "unmutated manual fails flag-coverage" and prints `[lint]
  FAILED` as the evidence. The result is loud but points at the wrong cause.
  Fix: end the range at the next step header of any number,
  `/=== 4\/[0-9][0-9]* flag-coverage ===/,/\[lint\] === [0-9]/`, and filter
  the final summary out with `grep -v '^\[lint\] FAILED$'` before judging.

## Nit

- N-1 `ci/doc-flag-lint.test.sh:60`: the comment says an empty slice "makes
  every mutation look rejected-by-nothing". The observed failure is the
  reverse: every mutation case FAILs and the baseline passes vacuously. A
  clearer wording: "an empty slice fails every mutation case and lets the
  baseline pass vacuously".

Out of scope, recorded only, not counted: the test passes no `MR_BIN`, so
lint.sh skips the `mr` lines of cli-subcommands.list with a WARN, and no
mutation case touches 45-mr.md. That is a batch-1 design point, and batch 1
was already reviewed.

Fold accounting: this is a first review of 54242eb7. M-2 and N-1 are in the
fix commit's own lines (Sonnet, high effort, per the commit trailer). M-1
comes from batch-1 commit 8692e898.

0 / 0 / 2 / 1
