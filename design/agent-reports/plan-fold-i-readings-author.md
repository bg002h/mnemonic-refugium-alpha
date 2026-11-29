# Author report: build addendum for spec PR 76 (fold I readings)

Plan: `design/PLAN_build_fold-i-readings.md` (PR #79, branch
`plan/fold-i-readings`), with `scripts/plan-edits.py`. Author: Opus,
2026-10-11. Base `3e8edd0a`.

## Gate results

Every edit block was applied from the plan's own text, by
`scripts/plan-edits.py`, to a worktree of `3e8edd0a`, on the pinned
toolchain (1.85.0, clippy 0.1.85):

- RED (R1-R15): fmt clean; trace quote check 189 allowlisted, 0 new, 0
  stale (`--write-allowlist` leaves the file unchanged); the 9 rows by
  exact name: 2 passed (items (4), (11)), 7 failed on their missing text.
- GREEN (G1-G6): the 9 rows pass; nextest `3717 tests run: 3717 passed,
  31 skipped`; doc tests, fmt, clippy `-D warnings`, vendor freshness,
  `test_trace_quote_check.py` all pass; the retired row's filter runs 0
  tests; Core regtest 31/31 with the nix Core v31.1.0.
- Bookkeeping (B1-B11) applied with stand-in hashes; quote check unchanged.
- Toolkit (T1-T5) on mnemonic-toolkit `4d703bb4`: markdownlint-cli2,
  cspell and lychee `--offline` clean on `45-mr.md`.
- Not run: the toolkit's full `make lint` (needs all four CLIs; no flag,
  glossary term or index marker changes).

## Choices made (implementation only; plan §3)

RED commit carries items (4) and (11) and the allowlist drops (the quote
check passes at every commit); new TRACE phase FIR (7 rows), FI-4 rows
changed in place, the retired row "RETIRED at `b999eff6`" with Quote "—";
item (4)'s row Kind W to O; T6's no-role loop after the co-signer loop;
T6 names the last seat; item (9)'s condition is the spec's literal one;
item (9)'s row in `fi7_kits.rs`; the T6 row is not added to
`POINTER_ROWS`; `tail_refusals` unchanged; the `shapes_file` helper in
`fi4_shapes.rs` is deleted with its only caller (clippy `dead_code`
otherwise); an errata section is added in the bookkeeping commit, as
earlier builds did; every edit applied by script.

## Stop and ask (1)

1. The procedure "When create refuses a root" (spec §5c L18720-L18728,
   printed verbatim by `mr --help`) has no table row for T6's no-role form.
   No wrong outcome follows (step 3 covers a role typo; the tail says keep
   the paper, destroy nothing). Does Brian want an `owed-to-spec` line?

## Observations outside scope (not changed)

- TRACE's Counts row FI-final says 10 rows; the table holds 11 (the
  WR2-M2 row was added later without the count). Pre-existing.
- FOLLOWUPS `mr-address-weaker-shape-warning-undefined` "Where" still says
  the test is `#[ignore]`d; it is stale once this build lands.
- `/usr/local/bin/bitcoind` on 13764k is Bitcoin Satellite (Core 25):
  the regtest step needs the nix Core path (papercut 2026-10-07).
- The draft brief's (6)/(9) placement and its "drop the allowlist in
  GREEN" step are superseded by the plan.
