# Confirmation review r2: spec PR 23 build review r1 fold (`b8e65b1`), Sonnet (Minor-only re-check)

**Verdict: GREEN — 0C/0I/0M/0N.**

1. **M1 fixed.** `crates/mr-cli/tests/m13a_create_close.rs` (~lines 162-171): the tap-leaf (LIANA) half of `m13a_create_print_coldcard_first_match` now asserts (a) the preceding line equals exactly "before the first deposit, register the policy on a signer and check the first `mr address` on its screen" (matches `SIGNER_CHECK` at `crates/mr-cli/src/create.rs:2530` character for character), (b) the following line is `MIGRATE_ON_SPEND`, (c) the Coldcard line appears exactly once. `cargo test --locked -p mr-cli --test m13a_create_close`: 9 passed, 0 failed. Mutation A (push `COLDCARD_FIRST_MATCH` a second time when not jade) → fails at m13a_create_close.rs:170 (count-of-one assert). Mutation B (move the Coldcard line before `SIGNER_CHECK` when not jade) → fails at m13a_create_close.rs:165 (signer-check assert). Both reverted via `git checkout -- crates/mr-cli/src/create.rs`; `git status --short` empty.

2. **N1 fixed.** `git cat-file -t` returns "commit" for both `9723549` and `0a7da34`. `design/TRACE_mr_v0_1.md` (~lines 3991-3997) now names GREEN `9723549` (code) and snapshot `0a7da34` (10 m13a_fold_r5 create snapshots), plus manual `2b7d054` (not verified). The "Build review r1" paragraph correctly states M1 and N1 folded and N2, N3 left, consistent with the commit message and the report. The Coldcard TRACE row (line 4003) rule text now reads "between the signer check and migrate on spend" for the tap-leaf case, matching the test.

3. `cargo fmt --all --check` passed (no diff). The fold touched only the test, TRACE and the report; nothing new introduced.
