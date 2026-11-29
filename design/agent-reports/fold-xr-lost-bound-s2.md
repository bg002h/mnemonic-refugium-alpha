# Fold of whole-diff s2, mr#177 (lost bound): kill row and filings

Branch `fix/xr-lost-bound`, from head e8f68fc0. Scope: tests and documents only; nothing under
`crates/*/src` changed (`git diff e8f68fc0..HEAD --stat`: the test file, FIX document, FOLLOWUPS,
TRACE).

## I-1: row `fj3_lost_bound_tie_past_cap_fewest`

Added after `fj3_lost_bound_tie_past_cap` (text from the s2 report; `cargo fmt --all --check`
clean, no re-wrap), its TRACE row (Phase XRLB, beside the tie_past_cap row), the A-tests and
A-trace blocks of `design/FIX_xr_lost_bound.md` (hunk counts updated), RED table row 13, the
coverage map (rows 3, 10, 13), and the counts (section 7 "Twelve new rows", section 9 "13 rows ...
exactly 13"; section 6 notes the thirteenth row is not in its suite run). The gate script states no
row count (it computes them); it is unchanged.

Measured through the gate on a scratch base tree (detached, the parent of the RED commit, with
this head's FIX document and script overlaid): `apply` passed; `red aonly green` and then the
whole default run: `GATE: PASS (apply red aonly green)`, `extracted 8 blocks, 13 RED rows (10 FAIL
on the base, 3 PASS)`:
- `ok   red row 13 A fj3_lost_bound_tie_past_cap_fewest: PASS [5.835s] (want PASS)`
- `ok   aonly row 13 ... PASS [0.867s]`, `ok   green row 13 ... PASS [9.349s]`.

DEVIATION from the s2 report's expectation: row 13 is NOT a 60 s timeout FAIL on the base. A first
run with the column written as FAIL gave `FAIL red row 13 ... PASS [1.489s] (want FAIL) -- passed`.
The base builds every subset and answers {29, 30, 31} quickly, so the row is a kill row for the
greedy fallback, not a RED on the base (like row 12). The table says `PASS | — | PASS | PASS`;
the TRACE row, the A-trace block and a paragraph in section 1.4 say so.

Row on the head (`ulimit -v 6000000; cargo nextest run --locked -p mr-cli -j 6 -E
'test(/::fj3_lost_bound_tie_past_cap_fewest$/)'`):
`PASS [1.036s] (1/1) mr-cli::cli_tests fj3_lost_bound::fj3_lost_bound_tie_past_cap_fewest`,
`Summary [1.039s] 1 test run: 1 passed, 3397 skipped`.

Row on the reviewer's plant (scratch copy `/scratch/cache/wt-mr-fix-lost-bound-plant`, `lost.rs`
L1319 `== Some(m)` -> `.is_some()`, L1324 `(x.len() == m).then_some(x)` -> `Some(x)`; same command):
`FAIL [4.064s] ... fj3_lost_bound_tie_past_cap_fewest`,
`left: Some({0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15})`,
`Summary [4.073s] 1 test run: 0 passed, 1 failed, 3397 skipped`.

## M-1, M-2, M-3

Filed in `design/FOLLOWUPS.md`: `xr-lost-bound-s2-m1`, `-m2`, `-m3`, each `deferred-minor`, owner
phase "xr follow-ups", unfixed.

## Checks

- `cargo fmt --all --check`: clean.
- `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` (CI's form): exit 0.
- `trace-quote-check.py`: `0 new, 193 allowlisted; 0 stale; 0 unparsed`.
- `trace-runs-check.py`: `630 misses: 0 new, 630 allowlisted; 0 stale ...; 0 not listed; 0 unparsed`
  (its "1 name a test not found" is in the allowlist's count, not new).
- `built` on the head: all eight blocks `reverse-applies on HEAD`, 13 rows `ok   built row`,
  `GATE: PASS (built)`.
- `XR_GATE_BREAK=1 ... red green` on the base tree: `FAIL red row 5 ... (want PASS)`,
  `FAIL green row 5 ...`, `GATE: FAIL`.
- `git diff e8f68fc0..HEAD --stat`: no path under `crates/*/src`.

Logs: `/scratch/cache/fold-logs/`. Scratch trees left: `wt-mr-fix-lost-bound-base`,
`wt-mr-fix-lost-bound-plant` (a copy, do not commit there), and this fold worktree
`/scratch/cache/wt-mr-fix-lost-bound-fold`.

Criticals 0, Importants 0, Minors 0 (STOPs 0).
