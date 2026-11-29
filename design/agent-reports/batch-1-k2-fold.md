# Batch 1 review r2 K-2 code fold: build report

Plan: `design/PLAN_build_batch-1.md` section 9 (from origin/master, spec PR 89
at 7413ac72). Branch `build/batch-1` (PR 86), worktree
`/scratch/code/shibboleth/mr-batch-1-build`; toolkit branch
`build/mr-batch-1-manual` (PR 106). Toolchain 1.85.0, `clippy 0.1.85
(4d91de4e48 2025-02-17)`. Gate logs: `target/gate/k2-*.log` (not committed).

Outcome: every step ran with the plan's expected output. No stop question, no
deviation. One permission-classifier denial at the first attempt (a compound
Bash call at step J0, nothing executed); after the owner's typed go, the same
steps ran as split commands and none was denied. Review r2 M-1 and all
Minors/Nits untouched. Both PRs left as drafts.

## Steps and commits

| Step | Result | Commit |
|---|---|---|
| J0 base | Worktree clean; HEAD = origin/build/batch-1 (fada29c5); merge of origin/master clean (8db5479b); markers `1`,`1`,`1`,`0`; base `3735 tests run: 3735 passed, 31 skipped`; `--check` D 2, P 27, Q 4, U 3, W 1, V 1 all apply; quote check exit 1 with exactly the one expected NEW miss (`b1_address_shape_summary_open_thresh`) | 8db5479b (merge) |
| J0a rustdoc (D1-D2) | `applied 2 edit(s)`; fmt clean; `rustdoc exit 0`, 0 warning/error lines; exactly `M  crates/mr-codec/src/handout.rs` staged | b9e8ffc7 |
| J1 RED (P1-P27) | `applied 27 edit(s) ... to 3 file(s)`; fmt clean; quote check exit 0 (`3676 rows ... 3055 quote spec text ... 0 new, 189 allowlisted; 0 stale`); 20 B1 rows in TRACE; `exit 100`, `Starting 10 tests`, `10 tests run: 0 passed, 10 failed`; the 36 `row`/`left`/`right` lines identical to section 9.4's list (sorted `diff` of the plan block against the log, empty); no warning | 219fde28 |
| J2 GREEN (Q1-Q4) | `applied 4 edit(s) ... to 1 file(s)`; fmt clean; `exit 0`, `Starting 20 tests`, `20 tests run: 20 passed, 3749 skipped` | 0b9c272f |
| J3 close (U1-U3) | `applied 3 edit(s) ... to 3 file(s)`; gate below; pushed | abd2c0b9 |
| J4 toolkit (V1) | clean tree, hashes equal at 0e458541; `applied 1 edit(s)`; chapter scan exit 0; markdownlint 0 errors, cspell 0 issues, lychee 0 errors; pushed | 4eda581a (toolkit) |
| J4 FOLLOWUPS (W1) | `applied 1 edit(s)`; quote check as at J3; pushed | 4e80ea04 |

## Phase-close gate (step J3), counts from the captured files

| Run | Result |
|---|---|
| nextest (`k2-nextest.log`) | exit 0, `3738 tests run: 3738 passed, 31 skipped` |
| doc (`k2-doc.log`) | exit 0, `test result: ok. 1 passed; 0 failed` |
| fmt, clippy -D warnings | exit 0, exit 0 |
| rustdoc (CI's `cargo doc` command, `k2-rustdoc.log`) | exit 0, 0 warning/error lines |
| vendor-freshness | exit 0, `vendor-freshness: OK -- vendor/ satisfies Cargo.lock and both git sources are grounded.` |
| trace-quote-check | exit 0, `3676 rows ... 3055 quote spec text ... 0 new, 189 allowlisted; 0 stale allowlist entries; 0 unparsed` |
| its tests | exit 0, `OK` |
| TRACE rows by exact name (`k2-rows.log`) | exit 0, `20 tests run: 20 passed, 3749 skipped`; TRACE holds 20 B1 rows (match) |
| regtest, Core v31.1.0 (`k2-regtest.log`) | exit 0, `31 tests run: 31 passed, 0 skipped` |

## Notes

- Section 9.4 writes "Starting 20 tests"; nextest prints `Starting N tests
  across 5 binaries (M tests skipped)`. The counts match.
- Commit trailers are the session's own (Co-Authored-By / Claude-Session).
- Hashes for the hand-back (J5): rustdoc b9e8ffc7, RED 219fde28, GREEN
  0b9c272f, close abd2c0b9, FOLLOWUPS 4e80ea04; toolkit 4eda581a. The final
  head of PR 86 is the commit of this report (see `git log`).
