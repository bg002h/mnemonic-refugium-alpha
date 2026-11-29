Section L (codec `lost.rs`): done. Every value TRACE's verdict, AT43, AT48, AT50 and AT47 rows imply agrees with `analyse` as measured; GREEN gives 4013 tests run, 4013 passed, 35 skipped, and the checker says step-ok.
One candidate question (L-Q1: the hot seat of an addendum given with `--card`; A built). No deferred minor re-grades to C or I.
Lead-area defect: skeleton `crates/mr-codec/src/lost_text.rs:4` (`<X>` in its `//!` line) fails CI's rustdoc (`-D warnings`, unclosed HTML tag). It is the only rustdoc error at GREEN.
Files: /scratch/code/shibboleth/mr-j3-parts/L-red.md, L-green.md, L-planowned.md, L-progress.md; sources in L-src/. Worktree /scratch/code/shibboleth/mr-j3-sec-L, scratch commit 84d9c744.
Edits: RED 2 (R201 appends the opening API's types plus a stub `openings` to `lost.rs`, which a lead-owned file: flagged; R202 is the row). GREEN 2 (L1, L2, both in `lost.rs`). No E block. No `fj3_common` helper.
Rows: wrote `fj3_compute_openings_epoch0` (home L). Added no new TRACE row. L-planowned adds M-10's leg (HN `signer@0 --held @1`) to O's `fj3_out_at49_at50_at51`, plus six FOLLOWUPS dispositions (all six anchors apply).
RED: fmt 0, clippy 0; the row fails (the stub's None).
GREEN: build, fmt, clippy, doctest and trace-quote all 0 (0 new, 194 allowlisted, 0 stale). Summary [101.569s] 4013 tests run: 4013 passed, 35 skipped. sec-check: none / none / 0 later / 1 row ran / step-ok.
Mutations: M1-M4 are killed by the row. M5 (the card-seat mapping dropped) survives it, as expected: H's RV leg kills it.
API for wave 2 (L-green.md, "API for wave 2"): `openings(card, k, seats, At::{Zero,Es,Member}, tip) -> Option<Opening>`, `slot_epochs`, `shape_seats`, `shortfall`, `seed_key`. `Analysis` holds per-card `T_c`, the compromised shapes, thief openings, root-made, runner (<U>), gone and hot; per-seed plates and carriers; named; the sweep order; the live chain's compromised and gone seats, at43_seats and replaced (<R>).
H's codec leg: `openings(&rv.card(), 1, &{1}, At::Zero, tip)` gives Form::Now (measured); with {0} it gives None.
Deferred minors: M-10 is decided within the spec (`Analysis::named`; a TRACE leg pins it). M-6, M-12, r2 M-2, root-made-hot-only-parent and held-merge-other-holder stay Minor.
Note for O: in `fj3_compute_same_seed_across_cards` the rule's sweep order is S1, N1, S0, N0, not the order the row lists the shapes in.
