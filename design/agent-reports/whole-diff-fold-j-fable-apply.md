# Fold J Fable whole-diff: fix text applied (Haiku, high)

Brief: `coordinator/briefs/whole-diff-fold-j-fable-apply.md`. Source:
`whole-diff-fold-j-fable-fixtext.md` (on this branch). Result: mr gates
GREEN; toolkit manual gate FAILED, so STOP before the toolkit commit.

## Commits

- mnemonic-refugium `reports/fold-j-fable`:
  - `c682f607` FOLLOWUPS: defer fold J Fable whole-diff's Minors and Nits
  - `d1eda94e` fix: fold J Fable whole-diff (0 C / 1 I)
    (18 files, 431+ / 40-; `mr --version` prints `(d1eda94e)`)
- mnemonic-toolkit `build/mr-fold-j-fable-manual` (worktree
  `/scratch/code/shibboleth/mt-mr-fold-j-fable-manual` at `21011a9a`):
  NO commit. The patch (5+ / 2-) is applied in the worktree, uncommitted.

## mnemonic-refugium gates (d1eda94e)

- `cargo nextest run --locked --no-fail-fast`: exit 0; `4206 tests run: 4206 passed, 34 skipped`
- FJF rows by exact name: exit 0; `3 tests run: 3 passed, 4237 skipped`
- `cargo test --locked --doc`: exit 0
- `cargo fmt --check`: exit 0, no output
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0
- `bash ci/repro/vendor-freshness.sh`: exit 0, `vendor-freshness: OK -- vendor/ satisfies Cargo.lock and both git sources are grounded.`
- `python3 scripts/trace-quote-check.py`: exit 0, `4144 rows with a Quote column: 3523 quote spec text, 621 cite none; 187 rows with a quote the spec does not hold (189 pieces: 0 new, 189 allowlisted); 0 stale allowlist entries; 0 unparsed`
- `python3 scripts/test_trace_quote_check.py`: exit 0, `OK`

## Toolkit gates (uncommitted patch, MK_BIN mk 0.13.0, MR_BIN patched mr d1eda94e)

- `bash ci/doc-gate-guard.test.sh`: `88 passed, 0 failed` (matches)
- `cargo build --bin mnemonic`: exit 0 (matches)
- `make audit ...`: exit 2 (expected 0). `[lint] FAILED`, `make: *** [Makefile:287: lint] Error 1`. The lint reports 10 `stale marker in 44-mk-cli.md (mk <verb>)` lines: `--in`, `--from-md1-set`, `--keys`, `--out` "defined by the pinned mk-cli 0.13.0; remove it from the marker". Verify-examples and anchor-check results are absent from the log.
- `ci/doc-flag-lint.test.sh`: exit 1, `10 passed, 2 failed` (expected `12 passed, 0 failed`). `FAIL baseline: unmutated manual fails flag-coverage`, plus 15 of the same mk stale-marker lines.
- `make pdf MERMAID_FILTER=skip`: exit 0
- `make html MERMAID_FILTER=skip`: exit 0

## STOP

The mk stale-marker failures are not in the mr patch. The report's own
note says a local mk built from another commit than the tag fails the
same unrelated mk lines. The `mk` on this machine (`/home/bcg/.cargo/bin/mk`)
reports `mk 0.13.0`, but I did not confirm it is the pinned tag build,
and I did not run the lint on an unpatched worktree. No toolkit commit
was made and nothing was pushed for the toolkit. Next step, for the
controller: confirm the mk build (or install the pinned tag to a scratch
root) and re-run the toolkit gates.

Pushed: `reports/fold-j-fable` (mr commits and this report). Not pushed:
`build/mr-fold-j-fable-manual` (no commit).
