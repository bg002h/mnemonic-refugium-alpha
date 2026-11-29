# FX whole-diff r1 I-1 fold report (mr PR #96)

Fold of `design/agent-reports/whole-diff-mr-fx.md` r1 (0 C / 1 I / 5 M / 5 N).
Implementer: Sonnet 5.5, resumed after a power outage; head before fold 0be682fd.

## Commits
- A bd8970aa `FOLLOWUPS: defer whole-diff FX r1 Minors and Nits`: ten entries
  `mr-fx-r1-m1-...` to `mr-fx-r1-n5-...`, status `deferred-minor`. None fixed. M-4 is
  its own entry and says it extends `mr-create-mixed-card-shape0-epochless-lines`.
- B 8166193b `tests, trace: whole-diff FX r1 I-1 fold (per-shape cap row)`: test
  `fx_export_shape_capped_at_own_last_epoch` (reviewer's code, rustfmt'd), TRACE row
  (A, FX, L31669), TRACE FX count 5 -> 6 (A 3 -> 4), Total 3253 -> 3254 (A 490 -> 491).
  No `src/` change.
- C this report.

## Mutations (new row alone, `-p mr-cli`)
- unmutated: PASS
- m13 `export.rs:714` `(lo, hi.min(slast))` -> `(lo, hi)`: FAIL
- m09 `export.rs:1286` later shapes back to `(lo, hi.min(slast).max(lo))`: FAIL
  (applied as `Some((lo, hi.min(slast).max(lo))).map(...)` in place of `sr.map(...)`)
- `export.rs` restored from a copy; `git diff` on it empty.

## Gate (one run, log in the scratchpad)
- `cargo nextest run --locked`: 3938 run, 3938 passed, 34 skipped
- `cargo test --locked --doc`: 1 passed
- `cargo +1.85.0 fmt --check`: clean; `clippy --locked --all-targets -D warnings`: clean
- `vendor-freshness.sh`: exit 0
- `trace-quote-check.py`: 0 new, 194 allowlisted, 0 stale, 0 unparsed
- FX rows by exact name: 6 run, 6 passed; matched 6 = TRACE FX 6
- Regtest: left to CI.

## Notes (not STOP questions)
- `export-epoch-scan-build.md` says "5 rows / matched 5 against TRACE's 5". It is a
  committed record of the build as it stood, true then; left unchanged. The only
  live count is TRACE's (phase row FX and Total).
- Local `cargo +1.85.0 clippy` picked up /usr/bin's cargo-clippy (1.98) because
  /usr/bin precedes ~/.cargo/bin on PATH; 9 spurious errors in mr-codec. With
  ~/.cargo/bin first, clippy 0.1.85 is clean. Worth a papercuts row (not added).
- No `.github/` change.
