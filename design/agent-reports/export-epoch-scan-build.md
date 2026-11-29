# Build report: export per-shape epoch ranges (C-1, I-1)

Implementer: Sonnet, 2026-10-16. Authority: `export-epoch-scan-fix-plan.md`
(0baea485) and Brian's rulings R-1, R-2, M-1 (2026-10-16). Branch
`triage/export-epoch-scan`, base origin/master 0f6ee01e. The plan's diff
applied unchanged: `git diff 92148728 HEAD -- crates/mr-cli/src/export.rs
crates/mr-codec/src/export.rs` was empty before the change. The test file and
the diff were extracted from the plan by `sed`, not retyped. No STOP was hit.

PRs: mr #96 (draft), toolkit #108 (draft, manual lockstep).

## Steps

| Step | Commit | Result |
|---|---|---|
| 1 RED: `crates/mr-cli/tests/fx_export_epoch_axis.rs` + `#[path] mod` line in `tests/all.rs` before `gs_items` | 822cd4f5 | `cargo nextest run --locked -p mr-cli -E 'test(/^fx_export_epoch_axis::/)'`: 5 run, 0 passed, 5 FAILED at HEAD. Reasons: `later_shape_past_shape_0_last_epoch`, `mixed_card_epochs_and_exhaustive_per_shape` exit 1 where 0 expected; `mixed_card_needs_tip` exit 0 where 1 expected; `mixed_card_default_scan_reaches_later_shape_epochs` and `history_advice_names_a_shape_without_axis` missing the expected line (the old "epochs 0 … 0" and "this epoch-less card" output). Three on an exit code, two on a missing line, as the plan says. |
| 2 GREEN: plan diff to `crates/mr-cli/src/export.rs` and `crates/mr-codec/src/export.rs` | d300ea0f | same selector: 5 run, 5 passed. |
| 3 TRACE section FX (5 rows), Counts row FX, Total 3248 to 3253 (P 1315, O 719, A 490) | 1a3abfe3, c38dbe4f | `trace-quote-check.py`: 192 rows with a quote the spec does not hold, 194 pieces, 0 new, 194 allowlisted, 0 stale, 0 unparsed; no allowlist entry added. `test_trace_quote_check.py`: 22 OK. |
| 4 FOLLOWUPS | 1a3abfe3, c38dbe4f | `mr-export-epoch-axis-per-shape` (`resolved d300ea0f`); `mr-export-epoch-axis-range-lines-owed-to-spec` (`spec-must-decide`, owner: next spec round, per R-1, R-2); `mr-create-mixed-card-shape0-epochless-lines` (`deferred-minor`, M-1; line cite corrected to `create.rs:4220-4225` at 0f6ee01e, the plan's 4206-4216 was at 92148728). |
| 5 Toolkit manual | toolkit d477a07d | `45-mr.md` `mr export` paragraph: tip requirement wording and the per-shape range sentence, as the plan words them. The history-advice sentence in the manual needs no change (plan Step 5). The flag table texts are unchanged (no CLI help text changed). |

## Gate (pinned 1.85.0 first on PATH, each run captured once to a file)

- `cargo nextest run --locked`: 3937 run, 3937 passed, 34 skipped.
- `cargo test --locked --workspace --doc --all-features`: ok.
- `cargo fmt --all --check`: clean. `cargo clippy --locked --workspace
  --all-targets --all-features -- -D warnings`: clean.
  `RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps
  --document-private-items --all-features`: clean.
- `bash ci/repro/vendor-freshness.sh`: OK.
- The five FX rows by exact name (`-E 'test(/(^|::)fx_export_(...)$/)'`):
  5 run, 5 passed; matched 5 against TRACE's 5.
- Regtest: left to CI.
- Toolkit, pinned md, mk, ms from `/scratch/cache/ci-tools/bin` first on PATH,
  `MR_BIN` the #96 build: `make audit` lint OK, verify-examples OK (62
  transcripts), anchor-check OK (9 baseline danglers, no new);
  `ci/doc-flag-lint.test.sh`: 12 passed, 0 failed.

## Not done

The mandatory whole-diff adversarial review
(`whole-diff-mr-fx.md`) has not run; #96 stays draft until it does.
