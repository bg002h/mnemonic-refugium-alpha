All in the scratch toolkit worktree `/scratch/code/shibboleth/mt-j3-sec-T`
(detached at `origin/master` `16ba5bbf`), with the wave-2 base's `mr`
(`/scratch/code/shibboleth/mr-j3-sec-T`, `c54b294f`) unless a line says
otherwise; logs in `/scratch/code/shibboleth/mr-j3-sec-T/target/gate/T-*.log`.

- Before the edits, `make audit MR_BIN=<base mr> …`: `audit exit 2`, one
  `[lint] FAIL`: "`mr lost-or-stolen` is a subcommand of the pinned
  binary but is missing from cli-subcommands.list" (T-audit-base.log).
- `python3 scripts/plan-edits.py <these blocks> --step T --root .`:
  `plan-edits: applied 19 edit(s) of step T to 2 file(s)`; `git diff
  --stat`: `2 files changed, 1165 insertions(+), 19 deletions(-)`.
- The flag loop (the run's, every verb): no line beginning `<`, then
  `flags-checked`.
- The replay with the base's `mr`: `pages: 19 checked, 3 differ`, the
  three being `restoring-from-the-root-plate`, `a-forgotten-passphrase`
  and `replacing-a-seat`, each diff exactly J3's rewording (the base
  prints the old text; the seven J3 pages are not in its list). With
  `mr` built from the base plus section P's scratch page sources
  (`error.rs`, `fold_j_pages.in`, `root_procedures.in` at P's scratch
  commit `43f2248d`): `mr procedure` prints 27 lines, and the replay
  prints `pages: 26 checked, 0 differ` (T-replay-P.log); the audit, flag-lint, guard
  and pdf lines below were re-run with that `mr` (the spec texts from `cea58b14` plus
  `planowned.py`, all parts).
- `DOC_GATE_TEST_TMP=… bash ci/doc-gate-guard.test.sh`: `guard-test exit
  0`, `88 passed, 0 failed`.
- `make audit MR_BIN=<base mr> MNEMONIC_BIN=<this worktree's mnemonic>
  MK_BIN, MS_BIN, MD_BIN=/scratch/cache/ci-tools/bin/…`: `audit exit 0`;
  markdownlint `Summary: 0 error(s)`; cspell `Issues found: 0 in 0
  files`; `[verify-examples] OK (62 transcripts pass)`; `OK
  anchor-check: 9 danglers in current run match baseline (no new, no
  shrunk)`; no `FAIL` line.
- `bash ci/doc-flag-lint.test.sh` (the same binaries): `flag-lint-test
  exit 0`, `12 passed, 0 failed`.
- `make -C docs/manual pdf MERMAID_FILTER=skip`: `pdf exit 0`.
- `git status --short`: ` M docs/manual/src/40-cli-reference/45-mr.md`,
  ` M docs/manual/tests/cli-subcommands.list`, nothing else.
- Every quoted text: `T-tools/gen.py` expanded 110 markers in the
  reference entry, 11 in the loss section and 18 in the step's blocks,
  each quote found once (a FIRST that opens two quotes is an error; two
  are picked by number, AT48's first form and the "then make a
  successor" line, each the first, §5f's own text, not its J3-OPEN
  record). Six step-2 refusals checked against the base's `mr` output:
  each equal (`--held foo`, `--held none @0`, no `mr1`, `bogus`,
  `--destroyed @2`, no item).
- The extraction of the pages (`fold-i-clean-procedures.py --fold-j`
  with §5f's seven pages added, scratch): the manual's six J1 and J2
  pages measured equal to it before the edits; after them, the seven J3
  pages equal it, and "Replacing a seat" equals section P's scratch page
  (the J3 clause's joined text equals §5f *What J3 changes* item 2's).
  The thirteen root-mode procedures equal §5c's procedure block (indent
  removed) and section P's scratch RPI (13 of 13).
- The seven list lines: each name equals §5d's rule applied to its
  title and §5f's own list of names (7 of 7).
- The Flags table: `T-tools/flags_table.py` on `mr lost-or-stolen --help`
  (it reproduces the manual's `mr child` table from `mr child --help` but
  for that table's dropped "[possible values: …]").
- No code span in the new text holds a backslash escape (scan of the
  added lines: 0).
