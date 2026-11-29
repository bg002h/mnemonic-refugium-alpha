# Fold of the mr-7 mutation survivors, mr#177 (lost bound): kill rows I-2 and I-3

Branch `fix/xr-lost-bound`, from head 50c14f34. Scope: tests and documents only
(`git diff 50c14f34..HEAD --stat`: the test file, FIX document, TRACE; no path under
`crates/*/src`). Rows byte-equal to the s2 report's blocks (`cargo fmt --all --check` clean, no re-wrap).

## Rows

- `fj3_lost_bound_walk_later_combination` and `fj3_lost_bound_internal_key_gone`, in
  `crates/mr-cli/tests/fj3_lost_bound.rs` directly after `fj3_lost_bound_tie_past_cap_fewest`
  (before `..._renumbered`, as the brief said); their two TRACE rows after the `..._renumbered` row.
- `trace-runs-check.py` asked for no runs-list line (`0 not listed`, rows not "printed"): none added.
- FIX document: A-tests block (hunk `+1,240`), A-trace block (hunk `+6928,14`), RED table rows 14 and 15,
  section 1.4 paragraph, coverage map (row 14 joins the AT38 "on a path of more than 4,096 signing sets,
  past 4,096 ..." sentence, whose words the TRACE quote contains; row 15 gets a new line for spec section 6
  "A `tr()` key path is a lockless path of its internal key"), section 6 (rows 13 to 15 not in the suite run),
  section 7 (Fourteen new TRACE rows: `grep -c '| XRLB |'` gives 14), section 9 (15 rows).

## Measured through the gate (scratch base tree `/scratch/cache/wt-mr-fix-lost-bound-base`, overlay commit with this FIX document)

`bash scripts/xr-lost-bound-fix-gate.sh` (`apply red aonly green`): `GATE: PASS`,
`extracted 8 blocks, 15 RED rows (10 FAIL on the base, 5 PASS)`:
- `ok   red row 14 A fj3_lost_bound_walk_later_combination: PASS [7.286s] (want PASS)`
- `ok   red row 15 A fj3_lost_bound_internal_key_gone: PASS [0.488s] (want PASS)`
- `ok   aonly row 14 ... PASS [1.706s]`, `ok   aonly row 15 ... PASS [0.291s]`
- `ok   green row 14 ... PASS [0.449s]`, `ok   green row 15 ... PASS [0.125s]`

DEVIATION from the s2 report's expectation (base column "FAIL or timeout"): row 14 is not a RED. The base
builds every subset of 30 seats and answers {0, 21, 22, 23} (a first manual run: PASS 0.816s). Both rows are
kill rows like row 13: columns `PASS | — | PASS | PASS`; the paragraph in section 1.4 says so.

## Rows on the head, and on their mutants

Head (`ulimit -v 6000000; cargo nextest run --locked -p mr-cli -j 6 -E 'test(/::<row>$/)'`):
- `PASS [1.382s] ... fj3_lost_bound_walk_later_combination`, `Summary 1 test run: 1 passed, 3399 skipped`
- `PASS [0.197s] ... fj3_lost_bound_internal_key_gone`, `Summary 1 test run: 1 passed, 3399 skipped`

Mutants (scratch copy `/scratch/cache/wt-mr-fix-lost-bound-plant`, crates synced from the head, then one edit; same commands):
- `lost.rs:1335` `idx[i] += 1` -> `idx[i] *= 1` (the only edit in the tree): `FAIL [0.956s] ... fj3_lost_bound_walk_later_combination`,
  `left: Some({1, 2, 3, 4})`, `right: Some({0, 21, 22, 23})`, `0 passed, 1 failed`.
- `paths.rs:1362` first `&&` -> `||` (run with the first mutant also in the tree; the walk row fails the same
  with the first mutant alone, above): `FAIL [0.171s] ... fj3_lost_bound_internal_key_gone`,
  `left: Some(1)`, `right: None`, `0 passed, 1 failed`.

## Checks

- `cargo fmt --all --check`: clean.
- `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`: exit 0.
- `trace-quote-check.py`: `0 new, 193 allowlisted; 0 stale; 0 unparsed`.
- `trace-runs-check.py`: `630 misses: 0 new, 630 allowlisted; 0 stale ...; 0 not listed; 0 unparsed`.
- `built` on the head (9d9f3816): `GATE: PASS (built)`, 15 `ok   built row` lines.
- `XR_GATE_BREAK=1 ... red green` on the base tree: `FAIL red row 5 ... (want PASS)`, `FAIL green row 5 ...`, `GATE: FAIL`.
- `git diff 50c14f34..HEAD --stat`: no path under `crates/*/src`.
- Not run: the whole suite (CI does).

Logs: `/scratch/cache/fold-logs/` (`gate-base.out`, `gate-built.out`, `gate-break.out`, `surv-*.log`).
The scratch trees `wt-mr-fix-lost-bound-base` (overlay commit ov4) and `wt-mr-fix-lost-bound-plant` (mutant edit left in `lost.rs`) are scratch; do not commit there.

Criticals 0, Importants 0, Minors 0 (STOPs 0).
