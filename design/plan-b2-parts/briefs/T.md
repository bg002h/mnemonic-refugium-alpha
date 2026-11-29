# Section T: the toolkit manual's `mr` chapter in lockstep (spec §12 Build impact (13))

You are not a test section: read `common.md`'s "Where things are" and its
toolchain lines only. You write the toolkit manual edits the mr-batch-2
build's toolkit PR makes, committed on a local toolkit branch, from which
the plan's author generates edit blocks.

- mr side: the finished code is `lead/b2` at `e005fd1a` (GREEN C) in
  `/scratch/code/shibboleth/mnemonic-refugium`. Build its `mr` in a
  worktree of your own: `git -C /scratch/code/shibboleth/mnemonic-refugium
  worktree add --detach /scratch/code/shibboleth/mr-b2-sec-t e005fd1a`;
  `CARGO_TARGET_DIR=/scratch/cache/batch2-sec-t-target cargo build --locked
  -p mr-cli` (toolchain PATH as in common.md). The base's `mr` (for the
  old texts) is the same at `53b68195` (D).
- toolkit side: `/scratch/code/shibboleth/mnemonic-toolkit`, `origin/master`
  at `c6563779` (= mr's `ci/toolkit-manual.rev`). Work in a worktree:
  `git -C /scratch/code/shibboleth/mnemonic-toolkit worktree add -b
  author/mr-batch-2-manual /scratch/code/shibboleth/mt-b2-sec-t c6563779`.
  Read that repo's CLAUDE.md and the manual's CI (`.github/workflows/`,
  `docs/manual/tests/lint.sh`, the doc-flag-lint and its mutation test),
  and how the W-14 stage 1 plan's step 8 ran them
  (`/scratch/code/shibboleth/mr-plan-batch-2/design/PLAN_build_w14-stage1.md`,
  "### Step 8", its run block: copy its checks).

What changes in `docs/manual/src/40-cli-reference/45-mr.md` (spec §12
Build impact (13), each now the batch-2 text the GREEN `mr` prints, word
for word, as the chapter quotes it): "If a seat's key is in doubt" step 3
(item 6); `mr create`'s seat-map text, the "seat map unverified" line
(item 2); `mr create`'s order of a move, step (2) (item 1); its coin-type
paragraph, "every key is at its seat's path …" (item 8, and the
`--hot-key` record text if the chapter quotes it); `mr upgrade`'s KEY at a
`00000000` seat (item 7) and its witness remedies (item 9); `mr
procedure`'s "For a co-signer" page (item 5, equal to `mr procedure
for-a-co-signer`); "Later cards (fold J, slice J1)", AT4 (item 4, with the
plan-owned r3 I-1 text) and the orders' step 2 (item 3) if quoted; AT53
(item 5) if quoted; the NOFP note in `mr create` *Heir card modes* (item
12); AT81 (item 11) if quoted; and any other line that quotes a text §12
changes: find each by grepping the chapter for every OLD text (take the
old texts from the D binary or `git diff 53b68195 e005fd1a -- crates/*/src`).
No flag changes (batch 2 adds none). Value names exactly as clap prints
them; no backslash escapes inside code spans (the chapter's convention for
`<…>` outside code spans is `\<…\>`: keep it). Every printed remedy you
write must pass clap's `conflicts_with` and early usage checks.

Deliverables: one commit on `author/mr-batch-2-manual` (do not push);
run the manual's CI checks as W-14's step 8 ran them (every page equal to
`mr procedure <name>`; `lint.sh` with `MR_BIN` = your built mr and the mr
lines of `cli-subcommands.list`, as mr's `ci.yml` job `manual-mr` does;
the doc-flag-lint mutation test; `make audit` with the pinned CLIs if you
can build them as W-14 did, `/scratch/cache/w14s1-sec-t-clis/bin` may
still hold them), each result line recorded. Write
`/scratch/code/shibboleth/mr-plan-batch-2/design/plan-b2-parts/T-report.md`
(do not commit it; the plan's author does): the toolkit branch and commit;
each changed chapter passage (old text → new text, by section); the
CI commands and their result lines; anything you could not decide (a
STOP). Return only the branch, commit, number of passages changed, STOPs
and the report path (at most 6 lines).
