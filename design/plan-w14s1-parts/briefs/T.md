# Section T: the toolkit manual's `mr` chapter in lockstep (spec §11.1 Build impact (10))

You are not a test section: read `common.md`'s "Where things are" and its
toolchain lines only. You write the toolkit manual edits the stage 1
build's toolkit PR makes, as exact old→new pairs a script can apply.

- mr side: the finished stage 1 code is `steps/w14s1` at `af5fc21b` in
  `/scratch/code/shibboleth/mnemonic-refugium`. Build its `mr` in a worktree
  of your own (`git -C /scratch/code/shibboleth/mnemonic-refugium worktree
  add --detach /scratch/code/shibboleth/mr-w14s1-sec-t af5fc21b`;
  `CARGO_TARGET_DIR=/scratch/cache/w14s1-sec-t-target cargo build --locked
  -p mr-cli`, toolchain PATH as in common.md).
- toolkit side: `/scratch/code/shibboleth/mnemonic-toolkit`, `origin/master`
  at `1291015a` (= mr's `ci/toolkit-manual.rev`). Work in a worktree
  `git -C /scratch/code/shibboleth/mnemonic-toolkit worktree add -b
  build/mr-w14-stage1-manual /scratch/code/shibboleth/mt-w14s1-sec-t
  origin/master`. Read that repo's CLAUDE.md and `docs/manual/` CI
  (`.github/workflows/manual.yml`, `docs/manual/tests/lint.sh`, the
  doc-flag-lint and its mutation test).

What changes in `docs/manual/src/40-cli-reference/45-mr.md` (and any other
toolkit file that quotes the same `mr` text or flags, e.g.
`docs/manual/tests/cli-subcommands.list`):
1. Every line that quotes a text of spec §11.1's items 3 to 6: the lines
   `python3 -I design/w14-tools/rootletters.py --list` (run from the mr
   worktree, with the toolkit chapter's path as the script expects; read
   its header) prints for the chapter (36 line numbers at `1291015a`);
   every `mr child --check` quote (it now names `--letters`); the later-card
   line (§5e's new text); review r1 M5: the two item-1 texts the chapter
   quotes that Build impact (10) omits (find them: walk 2b's texts, T3g, the
   chain's wording) — each quote made the spec's stage-1 text.
2. The `--horizon` rows of `create` and `upgrade`: "11 … 63".
3. `create --root-letters` and `mr lost-or-stolen --root-letters`: value
   name `[N:]L,…` exactly as clap prints it in `mr <verb> --help` (no
   backslash escape inside a code span), help text as `--help` prints it.
4. `--grown` on `create` and `lost-or-stolen`: a flag-table row each, value
   name `none` as clap prints it, help as `--help` prints it.
Every printed remedy you write must be runnable: check each flag against
clap's `requires`/`conflicts_with` in the mr source.

Deliverables: commit the edits on your toolkit branch (do not push); run
the toolkit's manual CI jobs locally as its workflow does (lint.sh with
`MR_BIN` = your built mr and the mr lines of cli-subcommands.list, as mr's
`.github/workflows/ci.yml` job `manual-mr` does; the doc-flag-lint and its
mutation test; `make audit` / PDF build if the workflow runs them), each
result line recorded. Write `design/plan-w14s1-parts/T-report.md` in your
MR worktree's... no: write it to
`/scratch/code/shibboleth/mr-plan-w14-stage1/design/plan-w14s1-parts/T-report.md`
(do not commit it there; the lead commits it) holding: the toolkit branch
and commit; every edit as an exact `old`/`new` pair (file, the old text,
the new text) in the order to apply; the CI commands and result lines;
anything you could not decide (a STOP). Return only the branch, commit,
number of edits, STOPs and the report path (at most 6 lines).
