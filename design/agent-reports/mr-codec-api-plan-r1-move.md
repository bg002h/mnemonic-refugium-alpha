r1-move: 0C/1I/3M/0N

# mr-codec API build plan, review r1, slice "move" (B4, B5, C1, provenance hand-off)

Reviewer: Opus, medium. Read-only on `plan/mr-codec-api` @ 8da7efe7 (base
94757414). Probes ran in a scratch detached worktree
`/scratch/code/shibboleth/review-apiplan-r1-move-target` (at replay C1
f41735a6), removed at the end. No cargo build was needed.

## What was machine-checked (passes)

- Replay trees: `git diff --stat` on `crates/` is empty for spec-replay vs
  plan-replay at B3 (c7dc9319/84273521), B4 (a755717d/c1a86428), B5
  (9cde38fd/57cc0c16) and C1 (4562e504/f41735a6).
- B4's diff (84273521..c1a86428) against spec §5.4 B4 and the stub
  (`scripts/api-stub/lib_stub.rs` L84-L129) and spec §4.3's `ReportWrite`:
  `Stream`, `Printed`, `Report::printed` right after `impl Report` (stub
  text, rustfmt-wrapped), `fn write` and its doc removed, `ReportWrite`
  after `impl std::fmt::Debug for Report`, `main.rs`'s `use` line. 11 O
  edits, 2 files, as B4-1 expects.
- B5-1's `uniq -c` expected block reproduced byte-for-byte from
  c1a86428..57cc0c16 (`cat -A`); the four sites match spec §5.4 B5.
- C1-1's expected apply list equals spec §5.5 (8 R-VIS, 4 R-DOC, 1 R-LINT,
  25 R-USE: clap::Args 7, Sink 2, KeyArgs 4, SeedArgs 4, CardString 3, the
  five singles). The comparison is list (not set) equality, so the two
  identical `common.rs` R-DOC lines are both required.
- C1-2's printed checks on f41735a6: `api-move-check: ok (23686 lines
  moved, in order)`; 13 `pub use` lines; lib.rs diff is exactly the four
  expected lines (`cat -A`); commit message names R-LINT, R-VIS, R-DOC
  (spec §5.5 step 2).
- api-move-check can fail: mutation `fn typed_j(...) -> Option<u32>` to
  `Option<u64>` in `app/create.rs`, amended into C1, gives
  `api-move-check: FAIL (2 problems)`.
- History: `git log --follow` on `app/keys.rs`, `vocab.rs`, `request.rs`,
  `io.rs`, `create/hotrun.rs`, `verify/parentage.rs` reaches the pre-move
  log. Step 11 and F-2 carry spec §6.4's brief requirement (Appendix P,
  moves.tsv rows, §6.4) and `git blame -C -C`.
- `crates/` tree is identical at f8f8b786, 94757414, origin/master and
  8da7efe7 (`2ad2b7b1…`), so the replay's per-step `crates/` trees are
  valid expected values for the build (used in I-1's fix).

## Important

### I-1 [pre-existing] The unprinted-`pub` residual is routed to a check that cannot find it

**Location.** Plan §4 row "r1 moves M2" ("residual (an unprinted `pub`) →
build review, `git diff -w HEAD^ HEAD` on C1"); §8 bullet 2; step 11 hand-off
and F-2 body ("the 8 R-VIS lines with git diff -w <C1>^ <C1>").

**Failure.** `api-move-check.py`'s `norm()` drops a leading `pub`/
`pub(crate)`/`pub(super)` on both sides, and C1-1 only compares the
script's own printed R-VIS list, so a `pub` added to a moved item that the
script did not print passes every C1 check. Mutation run: `fn typed_j` to
`pub fn typed_j` in `app/create.rs`, amended into C1:
`api-move-check: ok (23686 lines moved, in order)` (exit 0); the item still
compiles, so the gate passes too. The named route cannot catch it:
`git diff -w C1^ C1 -- crates/mr-codec/src/app | grep -cE '^\+\s*pub '`
prints **648**, because every moved line is an added line in the new
files; a reviewer "reading the 8 R-VIS lines" reads the 8 it already
knows of. The FOLLOWUPS disposition records the residual as covered, and it
is not. The same gap covers plan §8's "which side of the move a `use` path
may leave".

**Fix (exact text).** The build's `crates/` trees are deterministic (two
independent replays gave byte-identical trees; the base `crates/` tree is
unchanged since f8f8b786), so pin them. In run block C1-2, after
`python3 scripts/api-move-check.py HEAD`, add:

```
git rev-parse HEAD:crates
```

and in C1-2's Expected, after `api-move-check: ok (23686 lines moved, in
order)`, add: "`ee9fc6f2bb24656e88777baeffcacd11b0906b70` (C1's `crates/`
tree, equal to both replays' C1; any other value is a STOP: §7)". The
mutation above gives `b34772644077a3febab04bff4f0ed45e33b8c0f0`, so the pin
fails. Change §4's r1 moves M2 row to "fixed: C1-1 compares the printed
R-VIS list exactly (D7) and C1-2 pins C1's `crates/` tree to the replay's
(an unprinted `pub` or a `use` path on the wrong side changes it)"; drop
§8's bullet 2's "and an unprinted `pub`" clause or replace it with "(both
pinned at the base by C1-2's tree hash; a later base needs a new value)";
and in step 11 and F-2 replace "reads the 8 R-VIS lines with `git diff -w
<C1>^ <C1>`" with "confirms C1's `crates/` tree is
`ee9fc6f2bb24656e88777baeffcacd11b0906b70`". Optional, same mechanism: B4
`8a2b57603c78fd73ce1a321243797b064748db02`, B5
`4def2ba3c6358df4895f8df1c5692ef915be9a73` after each COMMIT.

## Minor

- M-1 [pre-existing] Step 11 / F-2 blame rule ("moved lines that R-PATH,
  R-VIS and R-DOC did not touch ... each must name a pre-move commit")
  fails as printed for 29 lines at f41735a6: 10 `mod` lines (R-MOD), 4
  `use` lines (R-USE), and 15 untouched lines that blame's minimum-match
  length credits to C1 beside an R-PATH line (e.g. `app/keys.rs` L698-L703,
  `app/export.rs` L229-L230, `app/verify.rs` L847-L848, `app/address.rs`
  L19). A reviewer's sample can raise a false alarm (fails closed). Fix:
  also exclude R-USE and R-MOD lines, and say a line next to an R-PATH line
  that blames to C1 is checked against the origin at `<C1>^` instead.
- M-2 [pre-existing] GATE-1 with `L=C1` runs
  `rm -f "$G/$L"-*.log`, which deletes `target/gate/C1-apply.log`; its
  R-USE lines survive nowhere (the commit message keeps only R-VIS, R-DOC,
  R-LINT and the count). Fix: write the apply log as
  `$G/C1apply.log` (C1-1 and C1-2).
- M-3 [pre-existing] C1-1 runs `api-move-apply.py` even when the tree is
  not clean (`test -z ... && echo clean-tree` does not stop the block), so
  a missing `clean-tree` line is noticed only after the apply has rewritten
  the tree. Fix: `test -z "$(git status --porcelain)" && echo clean-tree ||
  exit 1`.
