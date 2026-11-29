# Build report: xr-lost-bound (mr-7), branch fix/xr-lost-bound

Document: design/FIX_xr_lost_bound.md (items A and B together). Merged origin/master
(0bc4d99e, mr PR 172, is an ancestor) as d0eb4ec7, a plain merge, no conflicts.

## Gate before code (merged head)
scripts/xr-lost-bound-fix-gate.sh apply red aonly green: "GATE: PASS". No block needed
re-anchoring; every RED row's base result matched the document's table (12 rows: 10 FAIL, 2 PASS;
the FAIL rows hit the 60 s "did not answer" text or an assert, per the table).

## Commits (after the merge)
- 8735aabc xr-lost-bound: TRACE rows (blocks A-trace, B-trace), Phase XRLB
- beb94a6c xr-lost-bound: spec (blocks A-spec, B-spec): section 5f AT38 tie-break and AT48 <letters>
- 1ddc7ddc xr-lost-bound: GREEN (blocks A-code, B-code; two deferred-minor FOLLOWUPS entries)
- f96bafa8 xr-lost-bound: RED rows (tests blocks A-tests, B-tests; base code)

RED commit body holds each row's base result line (FAIL [ 64.346s] ... through the 12 rows).
GREEN = blocks A-code, B-code plus the two section 9 FOLLOWUPS entries. Spec (A-spec, B-spec)
and TRACE (A-trace, B-trace, Phase XRLB) follow as their own commits.

## Gate (full CI), logs under /scratch/cache/build-xr-lost-bound/
- nextest (-j 6, --workspace --all-targets --all-features --no-fail-fast): Summary [1291.470s] 4645 tests run: 4645 passed (5 slow), 34 skipped. No timeout kills.
- w14s2 API inventory job: exit 0. doc tests: exit 0. clippy -D warnings: exit 0. fmt --check: exit 0.
- cargo doc (RUSTDOCFLAGS=-D warnings): exit 0. vendor-freshness + its test: exit 0.
- trace job (both checkers and their tests): exit 0. decide job (run-decision test, shared-ci hashes, code-docs check and test, pr-merge-check test): exit 0.
- manual-mr: built mr, ran the toolkit lint at the pinned rev 8b19f53e (toolkit archive at the pin): markdownlint, flag-coverage, glossary, index, root-shaped OK; lychee OK on a full archive; the cspell step reports "Files checked: 0" locally (environment, independent of this change; the mr chapter is unchanged) so the lint exits 1 on that step only.
- Not run: regtest job (needs Core 31.1 download; local bitcoind is Satellite v0.2.4); mutation gate (coordinator); Windows/macOS jobs.

## Gate script's `built` stage
Rows 1-12 pass in the real tree (built rows all PASS). Its first check, one
`git apply -R --check` over all eight blocks, fails here: "patch failed:
crates/mr-cli/tests/fj3_lost_bound.rs:1" (git cannot reverse a file-creating patch
(A-tests) together with the patch that edits that file (B-tests) in one invocation; the pair fails
alone too). Equivalent check done instead: the eight blocks reverse-applied one by one in reverse
order, then forward-applied again; all succeed and the tree ends clean and identical to HEAD.
The gate script is not edited by me; flagged for the coordinator.

## Snapshot or expected-output lines changed outside the document's list
None.

## STOPs
1. Toolkit manual (document section 8; two hunks, 45-mr.md) NOT applied and no toolkit PR opened:
   the document says "not applied by this FIX's build" while the brief's step 4 applies a manual
   section; the brief's table gives no manual note for mr-7. Also section 8 says the build PR
   bumps ci/toolkit-manual.rev while the brief says leave it unchanged (the rev is already 8b19f53e,
   not the document's 3753b5c7). Coordinator to say whether to open the toolkit PR now.
2. The gate's `built` single-invocation reverse check (above).

STOPs: 2 (both about process, none about code or text)
Counts: Critical 0, Important 0, Minor 0
