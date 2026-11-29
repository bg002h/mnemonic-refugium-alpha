# Fold of review r1 into FIX xr lost bound (mr-7)

Branch `fix/xr-lost-bound`, base head 1162743d. One document edited, `design/FIX_xr_lost_bound.md`
(1,107 -> 1,291 lines); the gate script `scripts/xr-lost-bound-fix-gate.sh` is unchanged (nothing in it
is count-specific; it reads the blocks and the RED table). No production code on the branch.
Logs: `/scratch/cache/xr-lost-bound-fold-logs/` (gate1.out, gate2.out, suite.log, plants.out, new/*.diff).
How the blocks were rebuilt: the old blocks applied in order in a scratch worktree, edited, and each
block re-diffed (`git diff --src-prefix=i/ --dst-prefix=w/`), so hunk counts are git's; the doc's eight
blocks equal the gated ones byte for byte.

## Findings, document lines (final numbering)
- I-1: header (lines 23-26) and section 1.1 (the "Not only there" sentence, ~lines 62-66) as the review
  words them; section 1.4 gains the renumbered-row paragraph; block A-tests gains
  `fj3_lost_bound_tie_past_cap_renumbered` after row 3 (rustfmt wrapped its `c.owners` statement); A-trace
  gains its TRACE row on the A-spec sentence; RED row 10; coverage map line AT38 "3, 10"; plant P1 now also
  fails row 10. The review's exact lowest-seats walk is not built.
- I-2: B-code `fewest_with` takes `fewest_walk` (review's text; rustfmt wrapped the call and one line);
  section 2.3 bullet rewritten; section 2.4 names the new rows; B-tests gains
  `fj3_lost_bound_shortfall_sparse_32_seats` right after row 4; B-trace gains its TRACE row (quote "at most
  4,096 such sets are found, in that order"); RED row 11; coverage map lines for AT48; section 10's open
  point replaced by the closed statement with the review's numbers (211 s CPU / 1,839 s wall to 0.62 s;
  28-seat 23.8 s to 0.54 s; verb 0.05 s).
- M-1: the `lost::shortfall` doc sentence is in B-code (a new hunk at lost.rs ~1021); section 2.3 says so.
- M-2: recorded in section 10 (second bullet); the plant `0..MAX_KEY_SETS - 1` passes all 12 rows (run).
- M-3: B-tests gains `fj3_lost_bound_shortfall_held_key` after the sparse row; RED row 12 (PASS on the base,
  with A only and with the FIX); plant P3 line in section 4.
- N-1 and I-1's alternative: filed in section 9 as two `deferred-minor` entries in full (ids
  `xr-lost-bound-at38-exact-lowest-seats`, `xr-lost-bound-letters-tail-counts-seats`), prose line "The
  builder appends these two entries, as printed, at the end of `design/FOLLOWUPS.md` in the build's GREEN
  commit"; not blocks. The gate's does-NOT-cover note says so (comment only). Gate `apply` rerun: PASS.
- Counts and pastes updated: "Four rows" (1.5), "Seven rows" (2.5), "Eleven new rows" (7), 12 rows /
  `matches exactly 12` (9), section 4's measured block and self-test pasted anew, section 6 suite line.
  Section 9's "rows 1-4 and 8-9 now reach `lost::signs_by_tree`" became "rows 1-3 and 10" (item B's
  `fewest_with` no longer calls it: fact from the code, `signs_by_tree` is now called only in
  `smallest_within`). Section 0's overlap check re-run on the new blocks: same eight "ok mine".

## Gate (all stages the script has; `CARGO_BUILD_JOBS=8`, 1.85.0, `--locked`, nextest, no `--release`)
- `bash scripts/xr-lost-bound-fix-gate.sh` (apply red aonly green): `extracted 8 blocks, 12 RED rows (10
  FAIL on the base, 2 PASS)` ... `GATE: PASS (apply red aonly green)`. Pasted in section 4.
- Self-test `XR_GATE_BREAK=1 ... red green`: `FAIL red row 5`, `FAIL green row 5`, `GATE: FAIL`. Pasted.
- RED rows new: row 10 base FAIL [1.4 s] holds `left: Some({0, 21, 22, 23})`, with A only PASS, FIX PASS;
  row 11 base FAIL [61.6 s] `lost::shortfall on a sparse 32-seat card did not answer within 60 s`, with A
  only FAIL [62.7 s], FIX PASS [1.1 s]; row 12 PASS on the base [0.6 s], with A only, with the FIX.
- With every block applied (scratch of the gate, not committed): nextest `--workspace --all-targets
  --all-features --no-fail-fast -j 8`: `Summary [ 833.836s] 4570 tests run: 4570 passed (3 slow), 34
  skipped` (4,558 base + 12). `cargo fmt --all --check` 0, `cargo clippy --locked --all-targets -- -D
  warnings` 0, `RUSTDOCFLAGS="-D warnings" cargo doc ...` 0, `cargo test --locked --doc` 3 passed.
- Plants (by hand, every block applied): P1 rows 3 and 10 FAIL (10 passed, 2 failed); P2 rows 8 and 12
  FAIL (10 passed, 2 failed); P3 row 12 FAILs (11 passed, 1 failed); M-2's cap-minus-one: 12 passed.
- `built` stage not run (no build branch).

## Departures and choices that are not behaviour or wording (for the coordinator to veto)
- RED table numbering: the three new rows are appended as 10, 11, 12 rather than inserted "beside" rows 3
  and 4, which would renumber every reference; the test functions sit beside rows 3 and 4 in the blocks.
- Doc comment of `fewest_walk`: the review's printed text says "until it holds `cap`"; `pruned/` says
  `MAX_KEY_SETS`; I took the printed text.
- Held-key row: no TRACE row was ruled, so none was added (the TRACE checks pass). P3's failure here is the
  `.expect` on `None` (the review saw `left: 84`); the row still goes red.
- The TRACE description texts of the two new rows are mine, built from the review's facts.
- Printed commands keep `-j 6` (the document's own, run as printed by the gate); builds used jobs 8.
- The test body of the renumbered row is the review's, rustfmt-wrapped only; it uses `Command`, which
  B-tests imports (A-tests alone is applied by the gate only to check it applies, and with B-tests in aonly).

## STOPs
none (STOP 1, the FOLLOWUPS entries, ruled by the coordinator and done as above).

C / I / M / N: 0 / 0 / 0 / 0
