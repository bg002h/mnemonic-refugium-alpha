# Re-check: phase B3N review r1 fold (Minors/Nits)

- **Range:** mnemonic-refugium `build3-nits` 3839b3a..1d373a9 (fold commit 1d373a9); mnemonic-toolkit `build3-nits` 33cc6c5..dc5a3cd (`docs/manual/src/40-cli-reference/45-mr.md`)
- **Date:** 2026-10-06
- **Verdict:** **GREEN** (0 Critical / 0 Important)
- **Counts:** C=0 I=0 M=0 N=1

## Method

Dev/test profile only (CARGO_TARGET_DIR=/home/claude/cargo-target-nits, no `--release`, nothing under /tmp). `cargo test -p mr-cli --test b3n_nits`: 5 passed. Two mutations applied and reverted (`git checkout`; worktree clean afterwards):

- **A, M-1 guard reverted** to the old `slots.iter().any(|s| first(&s.path, old))`: `b3n_m1_*` FAILS, the other four pass.
- **B, `&& *l != tailed` removed** from the J7 N-1 drop (seating.rs:4374): `b3n_m2_*` FAILS, the other four pass.

## Findings

- **M-1: fixed.** `pre_release_tail` now returns empty unless every slot starts at `PURPOSE_NUMBER` (270028'); the doc comment now matches the code. The row builds a `shared_path` card (`m/48'/1'/0'/2'`) with a 499' plate at `m/499'/1'/0'`, runs `verify`, has "plate at m/499'/1'/0': no seat of this card" and lacks "pre-release build's" and "this release's path". Mutation A kills it.
- **M-1 guard on a normal release card: cannot suppress the tail.** The three `b3n_n4_*` rows run on the default fixture (every seat at 270028') and still assert the tail text; they pass after the fold. The guard only fires on a seat not at 270028'.
- **M-2: fixed.** Seed for seat @0, 499' plate for missing seat @1; for `member`, `address`, `member --for-spend` and `export` the row `has` the pre-release note ("plate 1 is a plate of a pre-release build (purpose 499')") and `lacks` the tailed-line prefix "plate at m/499'/1'/1': no seat of this card". Mutation B kills it, so the tailed half of the drop is now pinned. The four verbs loop in one fn, as the TRACE row says.
- **N-1: non-fix justified.** The tail is composed in the plate round (`Seater::a`), before seeds fill seats, so "fill" vs "keep" for a seat missing in the run is unknown there. The build log records a first try that wrote "to fill" for a seat a seed fills later and broke `b3n_n4_stray_pre_release_plate_with_every_seat_seeded`; the proper fix is composing the tail after the run. Disclosed in errata and TRACE.
- **N-2: noted, justified.** Before B3N a testnet-card key at `m/499'/0'/0'` got nothing; it now gets the generic 270028' clause. Improvement, no regression.
- **N-3: no change**, per the owner ruling that `verify` keeps its set-aside lines (unchanged from r1).
- **N-4: fixed.** TRACE rows 4739-4743 cite L8907-8909.
- **Manual sentence: accurate.** "a card any seat of which is not at purpose 270028' (an `upgrade`-issued card's explicit paths) gets the line without a tail" is exactly the guard (any slot not at 270028' gives an empty tail), and the added prose is verified by mutation A and the M-1 row. Prose only, no flag change.
- **TRACE counts: consistent.** By script over all 23 phase rows: 0 rows whose D..A columns fail to sum to Rows; column sums 2437 / 99 / 836 / 125 / 521 / 226 / 215 / 415 equal the Total row. B3N is 5 = P 5; text 4774 (3 to 5, 2,435 to 2,437, P 834 to 836) agrees.
- **Row names: exact.** Each of the 5 B3N names is exactly one `fn` in the workspace and appears exactly once in TRACE; `b3n_nits.rs` has exactly 5 `fn b3n_`.

## Nits (new)

- **N-5:** the M-1 row covers only the shared `m/48'` card; a card with an explicit 499' seat or an 84' card is covered by the same guard (any slot not at 270028') but has no row of its own. No action needed.
