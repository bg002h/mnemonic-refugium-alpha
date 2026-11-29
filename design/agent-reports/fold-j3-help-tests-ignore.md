# J3 help tests ignored owed-to-build (Brian 2026-10-14)

Branch `spec/fold-j3`, PR #92 (draft). Base head `b69e591f`.

## Lines changed

- `crates/mr-cli/tests/fh_items.rs`: +1 line, before `fh_1_help_prints_the_procedure_word_for_word`.
- `crates/mr-cli/tests/fi10_pointer.rs`: +1 line, before `fi_help_prints_the_thirteen_procedures_word_for_word`.
- Both: `#[ignore = "owed-to-build: mr-fold-j3-build (J3 §5c help text)"]`. No existing owed-to-build ignore convention existed (the only other ignores are m14_regtest's `needs bitcoind`), so the brief's wording was used.
- `design/FOLLOWUPS.md`: +1 line (an "Un-ignore" bullet) in the `mr-fold-j3-build` entry, status `owed-to-build`, citing `d30c14dc`.
- No SPEC, TRACE, `.github/` or CI change.

## Regtest check

`scripts/regtest-spend/run.sh` runs `cargo nextest run -p mr-cli --test m14_regtest --run-ignored all`: scoped to the m14_regtest binary. The two ignored tests live in `cli_tests`, so the regtest job does not run them. CI regtest job passed.

## Gate

- `cargo nextest run --locked`: `Summary [76.926s] 3736 tests run: 3736 passed, 33 skipped`.
- `cargo test --locked --doc`: pass (1 passed).
- `cargo fmt --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings`: pass under the pinned 1.85.0 toolchain (as CI). The machine's `/usr/bin/cargo` is the system 1.98.1, which ignores `rust-toolchain.toml` and reports 9 unrelated lints in untouched `mr-codec` code; the pinned run (PATH set to the 1.85.0 toolchain bin) is clean. Nextest, doc and vendor ran under the system toolchain.
- `bash ci/repro/vendor-freshness.sh`: OK.
- `python3 scripts/trace-quote-check.py`: 0 new, 199 allowlisted, 0 stale, 0 unparsed.

## Ignored-test diff

`cargo nextest list --locked --run-ignored only` before: 31 tests (30 m14_regtest + 1 other). After: the same 31 plus exactly
`mr-cli::cli_tests fh_items::fh_1_help_prints_the_procedure_word_for_word` and
`mr-cli::cli_tests fi10_pointer::fi_help_prints_the_thirteen_procedures_word_for_word`. Skipped went to 33.

## Commits

- (a) `d30c14dc1406f792c3460f276e669a8053f6b30f` mr-cli tests: ignore 2 help tests owed-to-build.
- (b) `e1870b9a873ff066e3eb7f21b695467c185ccfa0` FOLLOWUPS: owed-to-build un-ignore of 2 help tests.

## CI (run 38660079966, head e1870b9a)

First attempt: `cargo test (windows)` failed with "The self-hosted runner lost communication with the server" (infrastructure, no test output). It was re-run once with `gh run rerun --failed`. At the last poll, all jobs passed:
vendor/ satisfies Cargo.lock: success; cargo doc: success; cargo fmt: success; cargo clippy: success; regtest (Bitcoin Core 31.1): success; cargo test (linux): success; cargo test (windows): success (after the rerun); cargo test (macos): skipped. TRACE quote check (separate workflow): success. Run conclusion: success.

(The coordinator's stop message said windows was pending; the poll that preceded it already showed it complete and green.)

## State

PR #92 draft, mergeable `MERGEABLE`, mergeStateStatus `CLEAN`. Not marked ready, not merged.
