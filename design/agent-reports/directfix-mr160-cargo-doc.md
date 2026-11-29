# Direct fix, mr#160 cargo doc failure

Head: 374aec284bc110211b81141fe3ff2b2a452a0975 (pushed to build/w14s3; parent e5f19eee). Not undrafted, no .github/ change.

- RED: `RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features` (CI env from ci.yml doc job) -> `unclosed HTML tag 'n'` at rootrun.rs:752, rc=101. Only that one error.
- Fix: one doc-comment line, `"seed <n>"` wrapped in backticks. GREEN: same command rc=0.
- Local CI (each captured once): fmt --check 0; clippy -D warnings 0; nextest --workspace --all-targets --all-features --no-fail-fast (MR_REQUIRE_SHELLS=fish,zsh) 4548 run, 4548 passed, 34 skipped; doctests 0; trace-quote-check 0; trace-runs-check 0; ci/code-docs-check.sh ok; pr-merge-check.test.sh 23 passed; api-stub-check.sh (incl. doc -D warnings) passed.
- Not run locally: regtest, vendor-freshness, manual-mr (need bitcoind / toolkit checkout), windows/macos jobs.
- Note: a first nextest run was SIGTERMed by the tool timeout (not a test failure); rerun in background was clean.

## Which gate skipped cargo doc
Not determinable with certainty. scripts/plan-w14s3-gate.sh runs `doc` only in its `implementation` stage (line 137); the narrower scripts the build used per slice (gate-w14s2-api.sh, s2b-fix-gate.sh, creator-warn-fix-gate.sh) run nextest only, with no fmt/clippy/doc. Likely the g10b_lines commit was gated by one of those or a nextest-only run. Suggest filing: per-slice fix gates should end with the CI doc line, or call a shared "ci-mirror" script (fmt, clippy, doc with RUSTDOCFLAGS=-D warnings, doctest). Note the w14s3 gate's `doc` line sets no RUSTDOCFLAGS, so even when run it would NOT fail on this error (rustdoc's unclosed-tag is a warning without -D warnings). That is the most probable root cause: plan-w14s3-gate.sh:137 (and the same line in plan-gift-excision-gate.sh:105) lacks RUSTDOCFLAGS="-D warnings".

Counts: Critical 0, Important 1 (gate doc line lacks -D warnings), Minor 0.
