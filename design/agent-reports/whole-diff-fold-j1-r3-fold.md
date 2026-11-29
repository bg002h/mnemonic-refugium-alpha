# Fold J1 build: whole-diff r3 I-1 fold

Author: Sonnet 5.5 (implementer). Base bd1d8c3e (draft PR #95, `build/fold-j1`).

## Fix

- Commit `b5ae394e`: `crates/mr-cli/src/create/sibling.rs`, `letter_reuse`.
  `for (i, s) in seats.iter().enumerate()` became `for s in seats.iter()`;
  the hot test is `Some(s.card_seat) == hot_seat`; the name is
  `format!("the seed of seat @{}", s.card_seat)`. Exactly the r3 I-1 fix.
- Test: a new leg on `fj1_add_sibling_exemption`
  (`crates/mr-cli/tests/fj1_add.rs`: `y_letter_c`, `sibling_letter_reuse_card_seat`,
  called from `sibling_collision_remedy`). A2 (`a2_args`, used seats @1 and @3)
  plus `--sibling Y4` (seat map K,C,M, `--accept-typed-letter @1`, keys K0 L1 M2):
  exit 0; stderr has the line "warning: the seed of seat @1 has letter C, as set
  <idY4>'s seat @1, which is another seed: …"; the kit sheet on stdout holds
  the same text without "warning: "; no output holds "the seed of seat @0".
  The stdout note carries no "warning: " prefix (measured), so the leg asserts
  the stripped text.
- TRACE row `fj1_add_sibling_exemption` (§5d L19997, "and an addendum on its
  parent chain's keys") gained the leg's text. No new row.
- Toolkit manual: 45-mr.md does not quote this warning ("the seed of seat @"
  not found); no toolkit change.

## RED then GREEN

- RED, final test body on the bd1d8c3e source (sibling.rs stashed): FAIL,
  "no line "warning: the seed of seat @1 has letter C, as set
  53f6162c19aeeb90's seat @1, …"", with the run printing "seat @0".
- GREEN on `b5ae394e`: PASS, 1 of 1 by exact name.

## FOLLOWUPS (commit `7c69dcc2`)

- Updated `mr-fold-j1-r2-i1-other-filtered-index-prints`: the letter_reuse half
  resolved by `b5ae394e`; the undecidable-seat refusal stays `deferred-minor`
  as r3 M-1.
- New `deferred-minor` entries: `mr-fold-j1-r3-m2-more-hits-suffix-addendum`,
  `mr-fold-j1-r3-m3-new-seat-clause-text`, `mr-fold-j1-r3-n1-parent-card-label`,
  `mr-fold-j1-r3-n2-live-card-digest`.

## Gate (rustc/cargo 1.85.0 first on PATH, no `--release`)

- `cargo nextest run --locked`: 3932 run, 3932 passed, 34 skipped, 0 failed.
- `cargo test --locked --doc`: 1 passed.
- `cargo fmt --check`: clean. `cargo clippy --locked --all-targets -- -D warnings`: clean.
- `bash ci/repro/vendor-freshness.sh`: OK.
- `python3 scripts/trace-quote-check.py`: 0 new, 194 allowlisted, 0 stale,
  0 unparsed; `scripts/test_trace_quote_check.py`: 22 tests OK.
- Touched TRACE row `fj1_add_sibling_exemption` by exact name: matched 1 of 1, PASS.

Not run: the regtest rows (need Core), CI jobs beyond the listed gate. Nothing
undecided; no stop.
