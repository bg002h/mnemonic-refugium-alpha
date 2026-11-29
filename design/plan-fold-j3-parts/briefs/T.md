# Section T: the toolkit manual's `mr` chapter (Build impact (11))

Read `briefs/common.md`, then `briefs/wave2-common.md`; both bind. You
write the plan's **toolkit step** (letter **T**; plan step 12, after the
bookkeeping step; J2's was its step 9, `grep -n '^### Step 9:'
design/PLAN_build_fold-j2.md`, and its author's region
`/scratch/code/shibboleth/mr-j2-parts/T-green.md`: copy its shape, its
run block, its message and its checks). Files: `T-green.md`,
`T-progress.md`, `T-summary.md` in `/scratch/code/shibboleth/mr-j3-parts/`.
Worktrees: the refugium base `c54b294f` (as every wave-2 section, at
`/scratch/code/shibboleth/mr-j3-sec-T`, for the build's `mr`) and a
scratch toolkit worktree at bg002h/mnemonic-toolkit's `origin/master`
(`git -C /scratch/code/shibboleth/mnemonic-toolkit fetch origin`, then
`git -C /scratch/code/shibboleth/mnemonic-toolkit worktree add --detach
/scratch/code/shibboleth/mt-j3-sec-T origin/master`; never push; never
touch another toolkit worktree).

## Items

- **Build impact (11)** of spec "Fold J, slice J3" with its FOLLOWUPS
  line: the `mr lost-or-stolen` reference entry (synopsis and §5f's
  lines: its flags as clap prints them, `mr lost-or-stolen --help` at
  your base, which section V built), J3's seven pages, AT57's four
  entries ("I lost my root plate", "I lost a seed plate", "I lost a
  signer", "A plate or signer may have been tampered with"), AT66 in the
  root-mode chapter and "A forgotten passphrase", §7a's recipe per shape
  (r2 I-1: AT57, AT66 and §7a name the live card as the card), the
  texts J3 retires (MAN:1128, MAN:1196, MAN:1383, MAN:1391 at
  `1b788d7b`: re-resolve each at `origin/master` in a table as J2's T
  did), and the later-card text's "Rotation, replacement and loss"
  sentence (MAN:3516 at `1b788d7b`), which J2 kept. The manual's
  procedure copies equal what `mr procedure` prints after step P: take
  each page's body from the spec's §5f by the same reading section P's
  `scripts/fold-i-clean-procedures.py` extension uses (P authors it in
  parallel; read §5f's quoted bodies, the spec's lines joined, `\"`
  read as `"`, Q3's decided procedure 7 text included); the lead's
  replay diffs your copies against `mr procedure`'s output.
- The J2 build's deferred toolkit items (FOLLOWUPS
  `mr-fold-j2-build-r1-deferred-minors`, owned by this step): s4 M1
  (`create`'s flag table: `--root-letters <letters>` against clap's
  `<L,…>`: write clap's), s4 M2 (the later-card line's `--root-letters
  \<list\>` inside a code span, where the backslashes print), s4 N2
  (AT28's and the rehearsal line's manual triggers omit "other than
  `@<h>`"), s4 N3 (two manual prose texts differ from the build: find
  and fix them). Lesson (d): value names exactly as clap prints them,
  and no backslash escapes inside code spans.
- `tests/cli-subcommands.list` (J3 adds a verb): add it if the toolkit
  lists `mr`'s verbs there (J2's T says "Not edited: … (J2 adds no
  verb)").

## Run what you can

Apply your T blocks to your toolkit worktree; run the flag check of
J2's T for every `mr` verb with your base's `mr` (`lost-or-stolen`
included), `ci/doc-gate-guard.test.sh`, `make audit` with your base's
`mr`, `ci/doc-flag-lint.test.sh` and `make pdf MERMAID_FILTER=skip`.
Texts the manual quotes from wave 2's output (O, G, S, H) are spec
text: copy them from the spec, never from a build. Say in "Not
covered" which checks need the assembled build (the lead runs them).
