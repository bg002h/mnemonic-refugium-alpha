# mr-codec API build plan, review r1 fold

Folder: Opus, medium effort, 2026-10-19. Brief:
`refugium-coordinator/coordinator/briefs/mr-codec-api-plan-r1-fold.md`.
Input: `plan/mr-codec-api` at `c4f8744f`; reports
`mr-codec-api-plan-r1-{early,move,late}.md` (0 C / 3 I / 11 M / 6 N).
Fold commit: `cb38c29b` (plan, `plan.in.md`, FOLLOWUPS). No checker script
was added; the pin is a line in run block C1-2.

## Findings

- **early I-1 (MD-P1 still "open"): fixed, reviewer's text.** Status now
  reads "§9's one must-decide, MD-P1 (entropy in argv in PAR-5 and PAR-6),
  is ruled (a) (Brian, 2026-10-19); nothing is open."; §9's lead reads "One
  was open, MD-P1, and Brian has ruled it (below); none is open." Both are
  in `plan.in.md`, and so is `8da7efe7`'s "RULED (a)" sentence (the source
  lacked it), and the plan is regenerated from the source.
- **move I-1 (unprinted `pub` passes every check): fixed, reviewer's text,
  one deviation.** C1-2 now runs, after `api-move-check.py HEAD`:
  `T=$(git rev-parse HEAD:crates); echo "$T"; test "$T" = ee9fc6f2bb24656e88777baeffcacd11b0906b70 && echo crates-tree-ok || echo crates-tree-FAIL`.
  Expected adds the hash ("any other value is a STOP: §7") and
  `crates-tree-ok`. Deviation: the reviewer printed only the hash; I also
  print a verdict line, so the check does not rely on someone comparing
  40 hex digits by eye. §4's r1 moves M2 row, §8's bullet, step 11 and F-2
  use the reviewer's text. The `mr-codec-api-spec-r1-deferred-minors`
  owning-phase line, which re-parked "moves M2's residual" to the build
  review, now says the plan fixes it (it mirrored the §4 row). The optional
  B4 and B5 pins were not added: the I does not need them, and this fold
  touches as little as it can.
- **late I-1 (`trace.yml` never runs on the build PR): fixed, reviewer's
  text** (closing item 1 and F-2's first "Not done" line). `trace.yml` has
  `workflow_dispatch` (input `runners`, default `self-hosted`), so
  `gh workflow run trace.yml --ref build/mr-codec-api` needs no input.
- **Minors and Nits:** not fixed; FOLLOWUPS
  `mr-codec-api-plan-r1-deferred-minors` (deferred-minor, owning phase "API
  build"), one line per id: early M-1, M-2, N-1; move M-1, M-2, M-3; late
  M-1 to M-6, N-1 to N-5. Early M-1, late M-1 and late M-3 are covered in
  substance by the I folds above; they are listed so the accounting stays
  one line per id.

## Gate outputs

- Regeneration. `gen-blocks.py . <dir>` (from the replay commits in the
  repo) then `assemble.py <dir>` at `c4f8744f`, before any edit: the only
  diff from the committed plan was the missing "RULED (a)" sentence
  (early M-1 confirmed). After the fold: `assemble: ... 6723 lines; 24 run
  blocks; 220 edit blocks {A 20, H 4, I 76, O 11, R 89, S 6, T 2, V 10,
  Y 2}`, and a second assemble is byte-identical to the committed plan.
- C1-1 and C1-2, run verbatim with `run-block.py` from the folded plan, in
  a scratch worktree at the replay's B5 `57cc0c16` (the folded plan
  committed on top as a scratch commit; P0-2 run first to build
  `scripts/api-items`). C1-1: `clean-tree`, `api-move-apply exit 0`,
  `apply-list-ok`. C1-2:
  ```
  commit exit 0
  0
  api-move-check: ok (23686 lines moved, in order)
  ee9fc6f2bb24656e88777baeffcacd11b0906b70
  crates-tree-ok
  13
  (the 13 expected `+pub use` lines)
  1
  +extern crate self as mr_codec;
  +
  +#[doc(hidden)]
  +pub mod app;
  b8989398 P4 C1: the move
  ```
  This is a third independent C1 with the pinned tree.
- The pin line on the replay's C1 `f41735a6`:
  ```
  ee9fc6f2bb24656e88777baeffcacd11b0906b70
  crates-tree-ok
  ```
- Scratch copy of `f41735a6`, `fn typed_j` made `pub fn typed_j` in
  `app/create.rs`, amended:
  ```
  b34772644077a3febab04bff4f0ed45e33b8c0f0
  crates-tree-FAIL
  api-move-check: ok (23686 lines moved, in order)
  ```
  (the hash equals the reviewer's mutation; the move check alone still
  passes, as the reviewer found).
- `python3 scripts/trace-quote-check.py`: 0 new, 189 allowlisted, 0 stale;
  `test_trace_quote_check.py`: OK.
- late I-1's commands: `gh workflow run --help` has `--ref`;
  `gh run list --help` has `--workflow`, `--branch`, `--limit`;
  `gh run list --workflow trace.yml --branch master --limit 1` prints a
  completed/success row.

Steps run: C1-1, C1-2 (and P0-2 to prepare). No other run block changed;
step 11's edits are inside F-2's echo text and the closing prose, and the
whole plan was not re-replayed.

## STOPs

None.

## Not covered

- `gh workflow run trace.yml --ref build/mr-codec-api` was not run: the
  branch does not exist yet, and dispatching on another branch would start
  a CI run nobody asked for. F-2 as a whole is still not replayed.
- The pin is valid only for base `94757414` (§8 says so); a later base
  needs a new value.
- GATE-1/2/3 at C1 were not re-run; C1's tree is the replay's, whose gate
  printed `step-ok`.
