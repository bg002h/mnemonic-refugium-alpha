Build report: FIX create-key-kind (xr item U), Claude Sonnet 5.5 (claude-sonnet-5-5)

Branch fix/create-key-kind (base f1373d39; FIX head afa3d0063). Toolkit: docs/create-key-kind, 08286783cd924af032184279c428e8311cd13013 (base 2e0e3748).

## Commits (mr)
- dceeefa1a fold: r1 I-1 (section 7 trace-runs-rows sentence verbatim) and the PROPOSED markers removed (doc plus one comment line in the gate script). Doc only.
- 74422df71 RED: rows R1-R9 as tests (xr_key_kind.rs, pr45_build.rs, w1p0_root_record.rs, all.rs).
- 0b757f2f8 GREEN: code (create.rs seat_keys, hotrun.rs check (d)), spec S1-S3, E87, TRACE XRKK section, trace-runs-rows.
- 6ce5917f3 FOLLOWUPS: r1 M-1..M-4, N-1..N-4 (`ckk-r1-m1`..`ckk-r1-n4`, deferred-minor, unfixed) plus the FIX section 9 entries `upgrade-key-kind` (names R7 as the row it flips, per architect P-3), `sibling-keys-kind`, `create-key-kind-manual` (owed-to-build, open until the pin bump).

## RED (unchanged code, 74422df71; log /scratch/cache/ckk-red.log)
`cargo nextest run --locked -j 4 -p mr-cli --test cli_tests -E 'test(/(^|::)(xrkk_[a-z_]+)$/)'`: 9 run, 7 failed, 2 passed.
FAIL, each at its refusal assert, exit 0 where 1 wanted (controls passed first): xrkk_keys_other_kind_refused, xrkk_keys_file_other_kind_refused, xrkk_plate_other_kind_refused, xrkk_keys_tpub_on_main_refused, xrkk_hot_key_other_kind_refused, xrkk_hot_seat_key_other_kind, xrkk_root_record_key_other_kind.
PASS (rows the doc says stay): xrkk_off_path_before_kind (R5), xrkk_hot_key_upgrade_unchanged (R7).
R4 (mainnet) is built from public keys only: X0/X1 and REC1 of the signet fixtures relabelled to m/270028'/0'/.. (the path check reads depth and child number); no seed on mainnet. Its control (xpub keys) mints on main.

## GREEN (0b757f2f8)
Same command: 9 run, 9 passed. `scripts/create-key-kind-fix-gate.sh spec cli rows trace`: all ok (spec 17, cli 7, rows 9, trace 2). `manual-post` against the toolkit worktree: both ok.
Texts, E87, XRKK exactly as the doc. R1, R4, R6 listed "not printed" in trace-runs-rows.txt (the advisory check flagged exactly those three; none "printed"). No existing test changed.

## Gate rows (mr CI jobs, all run locally at head 6ce5917f3 unless noted)
- test: `MR_REQUIRE_SHELLS=fish,zsh nice -n 19 cargo nextest run --locked -j 4 --workspace --all-targets --all-features --no-fail-fast`: 4761 run, 4760 passed, 1 failed (version_stamp::audit_a_version_line_matches_this_checkout: the binary was stamped 0b757f2f, the FOLLOWUPS commit moved HEAD during the run; rerun alone at head: 3/3 passed). 34 skipped.
- test (cont.): w14s2 API inventory scripts ok (10 rows); `cargo test --locked --workspace --doc --all-features` ok.
- clippy (`--all-targets --all-features -D warnings`, and the workspace form of the brief): clean. fmt `--check`: clean. doc (`RUSTDOCFLAGS=-D warnings`): clean.
- vendor-freshness.sh and .test.sh: pass (24 passed).
- regtest: Core 31.1 fetched by ci/regtest/get-core.sh into target/core; scripts/regtest-spend/run.sh: 31 run, 31 passed.
- trace.yml: both checker tests, trace-quote-check, trace-runs-check: exit 0.
- manual-mr: the job's lint step run against the toolkit worktree's manual (pin not bumped: the toolkit PR is unmerged): `[lint] OK`, MR_BIN used. Note: lint.sh must run with cwd the toolkit worktree (cspell checks 0 files otherwise; baseline does the same).
- NOT run locally: test-windows, test-macos (other OS), the `decide` job.
- Toolkit manual job (worktree wt-tk-create-key-kind): doc-gate-guard.test.sh 158 passed; apt-cache.test.sh pass; make audit pass (lint, verify-examples); doc-flag-lint.test.sh mutation test 16 passed 0 failed. Not run: PDF and HTML builds (pandoc/texlive steps).

## Review class
`review-class.sh /scratch/cache/wt-mr-create-key-kind f1373d39`: C (other production: create.rs, hotrun.rs) plus D (tests/docs): "REVIEW: one Sonnet slice: static read plus grading of mutation-gate survivors; add an Opus slice only if a survivor maps to a spec rule or TRACE row."

## Notes
- No STOP. `ci/toolkit-manual.rev` is not bumped (toolkit PR unmerged; owed, FOLLOWUP `create-key-kind-manual`).
- Not run: the mutation gate (not in the brief's steps; the class asks for it at review).
- The out-of-order `typed @j (stored @i)` variant is implemented per the doc but has no row (r1 M-4, filed).

C / I / M / N: 0 / 0 / 0 / 0
