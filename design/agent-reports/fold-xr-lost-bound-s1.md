# Fold of whole-diff s1 into mr#177 (mr-7 lost bound): report

Implementer. No production code changed; no STOP.

## Item 1 (commit 16c0f787; toolkit 31f9b387)
The nine words "on a path of more than 4,096 signing sets, " inserted before "past 4,096
candidate" at: spec AT38 (the three wrapped lines became four, re-wrapped); the FIX
document's A-spec diff block (added lines byte-equal to the spec's; hunk header
`-24290,7 +24290,10`), section 1.2's quoted sentence, the section 5 coverage row, section 8
hunk 1's "New:" text; the toolkit manual chapter `45-mr.md` (one site). `design/TRACE_mr_v0_1.md`
and `crates/` untouched. A whitespace-normalised search for the old clause
("seat numbers; past 4,096") finds 0 hits in the spec, the FIX document and the manual chapter.
(The two TRACE rows inside the FIX document's B-trace/A-trace blocks quote the unchanged
substring "past 4,096 candidate sets of the fewest size ...", as the brief says.)

## Item 2 (commit 3cb1e587)
`built` stage: a scratch index of HEAD (`GIT_INDEX_FILE` + `git read-tree HEAD`; the working
tree is not touched) takes `git apply -R --cached` of the eight blocks one at a time, B-trace
... A-spec; a block that does not apply is a named FAIL. The rest of the stage (build, 12
rows) is kept. Header comment and the FIX document's section 1 sentence updated (the gate
section 9 did not describe the old check).

Final head, `bash scripts/xr-lost-bound-fix-gate.sh built` (PASS):
```
== built: the blocks are in the tree
ok   B-trace reverse-applies on HEAD  ... (B-tests, B-code, B-spec, A-trace, A-tests, A-code)
ok   A-spec reverse-applies on HEAD
ok   built row 1 ... ok built row 12 (all PASS)
GATE: PASS (built)
```
Scratch copy of the head with `let f = alternatives.len();` in `lost_text.rs` changed to
`... + 0;` (committed in a scratch worktree), same stage:
```
ok   B-trace reverse-applies on HEAD
ok   B-tests reverse-applies on HEAD
FAIL B-code does not reverse-apply on HEAD: the block is not in the tree as written (...)
ok   B-spec reverse-applies on HEAD
ok   A-trace reverse-applies on HEAD
ok   A-tests reverse-applies on HEAD
FAIL A-code does not reverse-apply on HEAD: the block is not in the tree as written (...)
ok   A-spec reverse-applies on HEAD
GATE: FAIL
```
Note: A-code also fails there because B-code, which edits the same file, could not be
reversed first (cascade); the first FAIL names the block with the changed line.

## Checks
- `apply red aonly green` on the document's base (scratch worktree at d0eb4ec7 with this
  FIX and script overlaid and committed): `extracted 8 blocks, 12 RED rows (10 FAIL on the
  base, 2 PASS)`; red rows 1-4, 6-11 FAIL as wanted, 5 and 12 PASS; aonly and green rows ok;
  `GATE: PASS (apply red aonly green)`.
- `trace-quote-check.py`: 0 new, 193 allowlisted; 0 stale allowlist entries; 0 unparsed.
- `trace-runs-check.py`: 630 misses: 0 new, 630 allowlisted; 0 stale; 0 not listed; 0 unparsed.
- `git diff 1fc1aa55..HEAD --stat` (before this report): FIX_xr_lost_bound.md, SPEC_refugium_mr1.md,
  xr-lost-bound-fix-gate.sh only.
- Toolkit `make -C docs/manual lint`: ten `mk-cli after 0.13.0` FAIL lines of `44-mk-cli.md`
  plus the `[lint] FAILED` summary; no other FAIL.
- Pushes: mr `fix/xr-lost-bound`, toolkit `docs/xr-lost-bound-manual` (31f9b387).

Scratch worktrees left (not removed, no forced removal): /scratch/cache/wt-fold-s1-base,
/scratch/cache/wt-fold-s1-mut, targets /scratch/cache/wt-fold-s1-target; logs in
/scratch/cache/wt-fold-s1-*.out.

Counts: 0 Critical, 0 Important.
