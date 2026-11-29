# Fold of whole-diff s2 into mr#176 (mr-9 nofp one letter): implementer report

Base head 1957e7aa. No STOPs. No file under `crates/*/src` changed (`git diff 1957e7aa..HEAD --stat`: the test file, FIX document, FOLLOWUPS, TRACE only).

## Item 1: row 25 `fj3_nofp_letter_capacity_lever_withheld_real_and_zero`
- Test added to `crates/mr-cli/tests/fj3_nofp_letter.rs` after `fj3_nofp_letter_capacity_lever_withheld`, byte-equal to the s2 block (`cargo fmt` changed nothing).
- FIX document: RED table row 25, a paragraph after the table, coverage-map cell, "Twenty-five" in sections 1.6 and 7, and the A-tests block (hunk header +584 to +602) and A-trace block (+30 to +31) updated so the gate's `built` reverse-apply still holds. TRACE row added after the row for `fj3_nofp_letter_capacity_lever_withheld`; `trace-runs-check.py` asks for no runs-list line.
- Head, as printed: `1 test run: 1 passed, 4691 skipped`.
- Mutant (scratch worktree /scratch/cache/scratch-nofp-s2, `||` for `&&` in `unshown`): `FAIL ... names the flag:`, `1 test run: 0 passed, 1 failed, 4691 skipped`.
- Base (scratch copy of master 0bc4d99e with the test file and its `all.rs` mod line): `FAIL ... names the flag:`, `1 test run: 0 passed, 1 failed`. So row 25 is a RED row on the base (FAIL, `names the flag:`), not a control; the FIX table says so.
- Slip, corrected: my first mutant run was launched in the real worktree (a failed `git worktree add` left the cwd there); I reverted `create.rs` with `git checkout` before any commit and redid the run in the scratch copy. Logs under /scratch/cache/fold-xr-nofp-s2-logs/.
- The scratch worktree /scratch/cache/scratch-nofp-s2 is left in place (no forced removal); the coordinator may `git worktree remove` it.

## Item 2: filings (design/FOLLOWUPS.md, deferred-minor, owner phase "xr follow-ups")
- New: `xr-nofp-one-letter-s2-m2` (two probes quoted), `xr-nofp-one-letter-s2-n1`.
- `xr-nofp-one-letter-upgrade-lever-row`: sentence that plant C8 survived all 4657 tests, as expected.
- `xr-nofp-existing-cards-one-letter`: now says a later card that keeps both seats of the shared letter in its shapes is refused, and an addendum that leaves out both seats still mints (probe h-PB-add12, exit 0).
- FIX section 8: `L4521` to `L4522`.
- The FIX's Z-followups block was updated to carry the same text and the two new entries (the gate's `built` stage reverse-applies it; appended entries otherwise broke it).

## Checks
- `cargo fmt --all --check`: clean.
- `cargo clippy --locked --workspace --all-targets -- -D warnings`: rc 0, `Finished`.
- `trace-quote-check.py`: 0 new (193 pieces, all allowlisted); `trace-runs-check.py`: 0 new, 0 not listed.
- `bash scripts/xr-nofp-one-letter-fix-gate.sh built`: `extracted 5 blocks, 25 RED rows (14 FAIL on the base, 10 PASS, 1 BUILT)`, all five blocks applied, 25 rows ok, `GATE: PASS (built)`. The script needed no change (it counts rows from the table). The `red`/`green`/`apply` stages were not run (they need the pre-build tree).
- Not run: the whole suite (CI does).

Counts: 0 Critical / 0 Important / 0 Minor / 0 Nit
