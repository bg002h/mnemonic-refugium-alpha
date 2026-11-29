# Batch 1 review r1 I-1 code fold: build report

Plan: `design/PLAN_build_batch-1.md` section 8 (from origin/master, spec PR 88
at 50e6d9c1). Branch `build/batch-1` (PR 86), worktree
`/scratch/code/shibboleth/mr-batch-1-build`; toolkit branch
`build/mr-batch-1-manual` (PR 106). Toolchain 1.85.0, `clippy 0.1.85
(4d91de4e48 2025-02-17)`. Gate logs: `target/gate/i1-*.log` (not committed).

Outcome: every step ran with the plan's expected output. No stop, no
deviation, no permission refusal. Review r1 M-1 and all Minors/Nits untouched.

## Steps and commits

| Step | Result | Commit |
|---|---|---|
| I0 base | Worktree clean; HEAD = origin/build/batch-1 (c749b94d); merge of origin/master clean (merge commit, not listed below); markers `1`,`1`,`1`,`0`; base `3732 tests run: 3732 passed, 31 skipped`; `--check` of E (6), F (4), H (3), L (1), K (1) all apply; quote check `0 new`, `0 stale` | (merge) |
| I1 RED (E1-E6) | fmt clean; 17 B1 rows in TRACE; `Starting 3 tests across 5 binaries`, `3 tests run: 0 passed, 3 failed`; the ten `row N` lines and four `left:`/`right:` lines match section 8.4 exactly; no warning; quote check 3673 rows, 3052 quote spec text, 0 new, 0 stale | 3744f231 |
| I2 GREEN (F1-F4) | fmt clean; `Starting 17 tests`, `17 tests run: 17 passed, 3749 skipped` | b025acbf |
| I3 close (H1-H3) | gate below; pushed | c96682c4 |
| I4 toolkit (K1) | clean tree, hashes equal at 8692e898; chapter scan exit 0; markdownlint 0 errors, cspell 0 issues, lychee 0 errors; pushed | 0e458541 (toolkit) |
| I4 FOLLOWUPS (L1) | `applied 1 edit(s)`; quote check as at I3; pushed | 8435d3f9 |

## Phase-close gate (step I3), counts from the captured files

| Run | Result |
|---|---|
| nextest (`i1-nextest.log`) | exit 0, `3735 tests run: 3735 passed, 31 skipped` |
| doc (`i1-doc.log`) | exit 0, `test result: ok. 1 passed; 0 failed` |
| fmt, clippy -D warnings | exit 0, exit 0 |
| vendor-freshness | exit 0, `vendor-freshness: OK -- vendor/ satisfies Cargo.lock and both git sources are grounded.` |
| trace-quote-check | exit 0, `3673 rows ... 3052 quote spec text ... 0 new, 189 allowlisted); 0 stale allowlist entries; 0 unparsed` |
| its tests | exit 0, `OK` |
| TRACE rows by exact name (`i1-rows.log`) | exit 0, `17 tests run: 17 passed, 3749 skipped`; TRACE holds 17 B1 rows (match) |
| regtest, Core v31.1 (`i1-regtest.log`) | exit 0, `31 tests run: 31 passed, 0 skipped` |

## Notes

- Section 8.4 writes "Starting 3 tests" and "Starting 17 tests"; nextest prints
  `Starting N tests across 5 binaries (M tests skipped)`. The counts match.
- Commit trailers are the session's own (Co-Authored-By / Claude-Session).
- PR 86 and PR 106 stay draft; no ready, merge, body edit, branch deletion or
  `.github/` change. `/scratch/code/shibboleth/mr-spec-batch-1-gate` not touched.
- Next (coordinator): review r2 of the whole diff.
