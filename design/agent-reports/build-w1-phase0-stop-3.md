# Build W1 phase 0: STOP 3 (Claude Sonnet 5.5, claude-sonnet-5-5), 2026-11-16

## The STOP
`TOOLKIT_DIR=/scratch/cache/wt-tk-w1p0 bash scripts/plan-w1-phase0-gate.sh --built --full` (log /scratch/cache/w1p0-full.log):
`RESULT: FAIL (3 misses; ...)`, `GATE FAIL`. The three misses are exactly
`OWNED w1-bi-16 / w1-bi-19 / w1-bi-20: not resolved as a line of W1 phase 0`.
Cause: the gate's `--full` mode requires those three FOLLOWUPS lines to read `(resolved ...)`. The plan makes C11 the
step that sets them to `(resolved C11)` (with the toolkit pin), and the brief forbids C11 (the toolkit PR must merge
first). So `--built --full` cannot pass before C11. Everything else in `--full` is ok: fmt, clippy, nextest
(4752 run, 4752 passed, 34 skipped), doctest, rustdoc, vendor; `--built` alone with TOOLKIT_DIR (manual-mr lint):
`RESULT: PASS (0 misses ...)`, `GATE PASS` (/scratch/cache/w1p0-built3.log).

The brief says to open the draft mr PR "on GATE PASS". I did not open it. Question for the coordinator: open the draft
mr PR now with the three-miss `--full` result stated in its description, or mark the three lines resolved early
(false until C11), or run `--full` after C11? I chose none.

## Also to confirm
- Brief says GREEN C8 `Closes:` per FOLLOWUPS `w1-bi-20`; plan C8 and C11 say `Part-of: w1-bi-20` (code part; C11 closes
  it). I wrote `Part-of` and left the FOLLOWUPS line unchanged. The GREEN C8 commit is `--allow-empty`: the production
  texts are "C8 WIP" and the tests RED C8; nothing was left to change.
- C4 had edited the `--root-label-set-id` help doc comment ("or `--root-record`"); spec §14.1 says it changes
  neither it nor its manual row (FOLLOWUPS `w1-spec-r1p-m3` stays deferred). I restored the shipped text in its own
  commit (0f20286c8) so the manual row stays true. Say if the edit was wanted.
- Manual wording I wrote (prose, no spec text): the `mr child` "A grown seed's own passphrase" paragraph, the
  "Needs one of `--root` and `--root-record`." sentence in the two flag rows, the heading "A child's words end" for ST-C-01,
  and the bold names of the new `create --root-record` texts subsection. The reviewer reads these.
