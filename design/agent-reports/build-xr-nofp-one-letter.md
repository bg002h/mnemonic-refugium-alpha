# Build report: FIX_xr_nofp_one_letter (mr-9)

Branch `fix/xr-nofp-one-letter`, document `design/FIX_xr_nofp_one_letter.md`. Logs under
`/scratch/cache/build-xr-nofp-one-letter/`.

## Commits (in order)
- ff408178 merge origin/master 0bc4d99e (mr#172 landed); no conflicts.
- 99023296 re-anchor on master 0bc4d99e: block A-trace (hunk now `@@ -6957,6 +6957,30 @@`, same insertion
  point after `fj3_zero_fp_child_on_cold_seat`; rows after it moved) and block Z-followups (hunk now
  `@@ -8244,3 +8244,43 @@`, end of FOLLOWUPS moved). Added lines byte-equal (diffed). A-spec, A-code, A-tests unchanged.
- 1f0dac74 RED (block A-tests).
- de9a5ed5 GREEN (block A-code).
- 7f99548d spec (A-spec); e06a84db TRACE (A-trace); b4593f39 FOLLOWUPS (Z-followups).

## Gate
- `apply`, `red` on the merged head after re-anchor: GATE PASS (apply red). 24 rows: 13 FAIL on the base, 10 PASS,
  1 BUILT, each as the RED table states (per-row lines in the RED commit body).
- `built` on the build head: GATE PASS (built), all 24 rows pass, row 23 included.
- The `green` stage needs the base tree (it applies the blocks itself); its content is covered by `built`.

## Full CI, locally (final head before this report)
- nextest `--workspace --all-targets --all-features --no-fail-fast -j 6`: 4657 tests run: 4657 passed, 34 skipped.
- doc tests: 3 passed. w14s2 inventory: PASS 10 rows (and its self-test). fmt, clippy -D warnings, cargo doc
  (also with RUSTDOCFLAGS -D warnings): clean.
- vendor-freshness + its test (24 passed): ok. trace-quote-check (+tests), trace-runs-check (+tests): ok, 0 new, 0 stale.
- decide-job self-tests (run-decision-test, shared-ci sha256, code-docs-check + test, pr-merge-check test): ok.
- regtest (Core 31.1 from the pinned tarball, scripts/regtest-spend/run.sh): 31 passed.
- Not run: Windows and macOS jobs; `manual-mr` (needs toolkit master and a pin; see below); mutation gate (coordinator).

## Snapshots / expected outputs changed outside the document's list
None.

## Notes
- The document (section 8) has a toolkit manual delta and says the build does not apply it; the brief says no manual
  item for mr-9. Printed text is added (the new refusal), so CLAUDE.md's lockstep rule and the `ci/toolkit-manual.rev`
  bump are still owed: left to the coordinator.

STOPs: none

Counts: 0 Critical, 0 Important, 0 Minor
