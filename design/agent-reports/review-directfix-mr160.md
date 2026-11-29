# Review: mr#160 direct fix (e5f19eee..c81f0b42), Sonnet reviewer

Verified (run, rustc/cargo 1.85.0 = CI pin, head c81f0b42):
- `RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features` exits 0 with zero warnings; re-run after touching both crate roots (forced redocument): 0 warning lines. Matches ci.yml:261-272 exactly (env RUSTDOCFLAGS "-D warnings", same flags).
- Fix (rootrun.rs:752) only wraps `"seed <n>"` in backticks; rendered text is identical, now as code. No meaning change. Diff touches only that line plus report and FOLLOWUPS.
- FOLLOWUPS cites: plan-w14s3-gate.sh:137 and plan-gift-excision-gate.sh:105 both are the unflagged `run doc cargo doc ...` line; rootrun.rs:752 correct; ci.yml flags match.

## Minor
- M1: FOLLOWUPS `plan-gate-cargo-doc-warnings` Owed lists two scripts but the same unflagged `run doc cargo doc` line is also at scripts/plan-fixed-excision-gate.sh:172 and scripts/plan-w14s2-s2-gate.sh:134 (none of the four set RUSTDOCFLAGS). Fix wording: add "and plan-fixed-excision-gate.sh:172, plan-w14s2-s2-gate.sh:134". (Older scripts; may be frozen, so possibly intended.)

C / I / M / N: 0 / 0 / 1 / 0
