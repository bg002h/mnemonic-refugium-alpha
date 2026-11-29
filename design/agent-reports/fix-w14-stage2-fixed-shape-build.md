# Build report: FIX w14 stage 2 FIXED shape (small-fix track)

Implementer: Sonnet 5.5, xhigh. FIX: `design/FIX_w14_stage2_fixed_shape.md`. Brief:
`coordinator/briefs/w14-stage2-fixed-shape-fix-build.md`.

STOPs: none.

## PRs and commits

- mr PR (draft): https://github.com/bg002h/mnemonic-refugium/pull/131, branch `fix/w14-stage2-fixed-shape`, head `a2dcfb84`.
  - RED `712903f4` test: RED rows R1-R5 for the FIXED shape destination fix
  - GREEN `2d4e91dc` fix: FIXED destination names the shape; '.;' join; forms assertions
  - FOLLOWUPS `a2dcfb84` docs: FOLLOWUPS for the FIXED shape fix; owed-to-build closed
- toolkit PR (draft): https://github.com/bg002h/mnemonic-toolkit/pull/122, branch `docs/w14-stage2-fixed-shape-manual` from master `c0a99dfb`, head `0ab92485` docs(manual): mr FIXED destination names the shape. Only the four blockquotes of `45-mr.md`.
- Baseline check: mr `origin/master` is `11b851a6`, toolkit `origin/master` is `c0a99dfb` (both unchanged); the four old manual blockquotes occurred verbatim once each.
- `ci/toolkit-manual.rev` unchanged. No `.github/` change. No mutation gate run. Nothing merged.

## RED (unchanged production, `crates/*/src` untouched)

Each row by exact name, `-E 'test(/(^|::)<row>$/)'`, 1 run / 1 failed (logs `red-<row>.log` under `/scratch/cache/w14s2-fixed-shape-gate/`):

- R1 `w14s2_fixed_owner_destination_runs`: `w14s2_fixed_advice.rs:230` `assert_eq!` "complete independent choice text" (left the old choice line, right the new one). The existing owner journey reaches it first, so the new two-shape case was probed separately: a scratch `#[test]` calling it (not kept, file restored) fails at the same assertion on the shape-1 member; with that assertion and the `DESTINATION is {OWNER} The` assertion removed it fails next at the deadline case (stderr line == `deadline_line(..)`, line 967 then); with that removed too it passes. So the addresses (four pinned printed lines of FIX 5), the member line, `--shape 1` exit 0 on both deadline commands, and the I-2 live-shape-1 check hold on base, and the RED assertions are the ones FIX 5 names.
- R2 `w14s2_fixed_gift_destination_runs` `:230`; `w14s2_fixed_unknown_destination_runs` `:230`; `jf3_3_spend_recipe_destination_texts` (codec) `jf3_items.rs:164` (`want` absent from step (3) of `SweepTo::Current`).
- R3 `w14s2_fixed_address_refusal` `w14s2_fixed_advice.rs:1104` "complete conditional refusal"; `jf4_22_deadline_refusal_names_mr_current` `jf4_items.rs:1882` (the new FIXED line missing).
- R4 the `.;` assertion sits after `want` in the same codec test (the loop fails first at Current on `want`).
- Whole suite once (`red-full.log`): 4476 tests run: 4457 passed, 19 failed, 34 skipped. The 19 are exactly FIX 6's completeness list: fj1_guard 1, fj3_member 1, fj3_pages 1, cli jf3_items 2, codec jf3_items 1, jf4_items 1, jf6_items 2, m11_golden 1, pr34_journeys_r4 4, w14s2_fixed_advice 5 (address_refusal, birthday, gift, owner, unknown).
- R5 (tests only; forms patch applied, `cargo fmt`), 25-test selection, one substitution at a time in `handout.rs`, reverted (production diff empty after each):
  - RED tree: G2 11 passed / 14 failed, 12 with `recipe reruns, in step order` (left `["policy","policy"]`), the other two are `w14s2_fixed_address_refusal` and `w14s2_fixed_owner_destination_runs` (RED rows that fail before `execute_recipe`). H2 11 / 14, same 12 (left `["descriptor","descriptor"]`).
  - Fixed tree (GREEN): G2 12 passed / 13 failed; H2 12 passed / 13 failed. All 13 fail `recipe reruns, in step order` in both runs: 7 in `printed_members` (m11_member_migrate_on_spend_text, m11_member_print_migration_deadline, jf15_member_forspend_migrate_every_run, jf15_member_forspend_heir_sweep_line, jf15_member_forspend_heir_line_any_min_lead, jf15_member_forspend_cosigner_no_heir_line, fj3_member_renumbered_shape_paths) and 6 in `execute_recipe` (w14s2_fixed_gift_/birthday_/owner_/unknown_destination_runs, w14s2_fixed_recipient_gift_runs, w14s2_fixed_compromised_runs). Sets and counts equal FIX 5's R5 table.

## Snapshot lines changed

`crates/mr-cli/tests/snapshots/cli_tests__m11_golden__member_oh_for_spend_slot1.snap`, committed in the RED commit (it is the expectation of `m11_golden_member`, one of the 19 RED tests; placing it in GREEN would have left that test green under unchanged production). The diff against the old file is lines 60 and 66 only (insta's `.snap.new` of the RED run differed from the edited file at exactly those two lines; it was compared and removed):

- line 60: `FIXED keeps epoch 0, slot 1, and the same spending policy;` becomes `FIXED keeps epoch 0, slot 1, this run's shape (on a card of two or more shapes, give `mr address` this run's `--shape` on this card; without it, `mr address` gives shape 0; on a live card that replaces a retired source card, give the live card's shape that replaces this run's, whatever its number) and the same spending policy;`
- line 66: `keep FIXED funds at the source member's epoch and policy` becomes `keep FIXED funds at the source member's shape, epoch and policy`, and `never return funds to that retired card.; the wallet only watches` becomes `never return funds to that retired card. The wallet only watches`.

At GREEN no `.snap.new` is written and the snapshot test passes.

## Gate on head `a2dcfb84` (logs in `/scratch/cache/w14s2-fixed-shape-gate/`)

- `cargo nextest run --locked` (gate-nextest.log): `Summary [ 376.837s] 4476 tests run: 4476 passed (4 slow), 34 skipped`
- `cargo test --locked --doc`: `test result: ok. 3 passed; 0 failed`
- `cargo fmt --check`: exit 0. `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
- `bash ci/repro/vendor-freshness.sh`: `OK -- vendor/ satisfies Cargo.lock and both git sources are grounded.`
- `python3 scripts/trace-quote-check.py`: `187 rows with a quote the spec does not hold (189 pieces: 0 new, 189 allowlisted); 0 stale allowlist entries; 0 unparsed`
- `bash scripts/gate-w14s2-fixed-spec.sh`: `PASS W14S2FIX static specification gate`
- `python3 -I scripts/check-w14s2-fixed-spec.py`: `PASS: seven exact texts, frozen history, 14 W14S2FIX spec/TRACE rows`
- `python3 -I scripts/w14s2-fixed-inventory.py`: `PASS: 14 TRACE obligations + 1 CLI companion; 67 coverage paragraphs; 49 existing tests`
- Core rows, `scripts/regtest-spend/run.sh .../bitcoind-31.1/bin` (Bitcoin Core v31.1.0): `31 tests run: 31 passed (3 slow), 0 skipped`
- R1-R5 and every FIX 6 test by exact name (19 RED tests union the 25-test R5 selection, 38 names, gate-exact-names.log): `38 tests run: 38 passed, 4472 skipped`.

## Toolkit manual checks (mnemonic-toolkit worktree, the `manual.yml` steps for a change to `45-mr.md`)

- `docs/manual/tests/lint.sh` as the refugium `manual-mr` job runs it (mr lines only, `MR_BIN` the fixed-branch `mr`): 7 of 7 OK, no "MR_BIN unset" (markdownlint 0 errors, cspell 0 issues, lychee 0 errors).
- `bash ci/doc-gate-guard.test.sh`: 158 passed, 0 failed.
- `make audit` (lint with `MR_BIN` set, verify-examples 62 transcripts, anchor-check at baseline): exit 0. A first run failed only on stale markers in `44-mk-cli.md` because the locally installed `mk` is newer than its tag; with `mk-cli` installed from tag `mk-cli-v0.13.0` (cargo install, `--locked`; CI installs without `--locked`) it passes. `md` 0.20.3 and `ms` 0.20.1 are the machine's installed binaries (same versions as CI's pins).
- `bash ci/doc-flag-lint.test.sh`: 15 passed, 0 failed.
- `make pdf` and `make html`: built.

## Judgement calls (none is a product point)

- R1's helpers and checks are in a private `two_shape_owner_runs()` called at the end of `w14s2_fixed_owner_destination_runs` (the "new last case"); `held_member`, `held_destination` and the plate-seat list share a new `plate_seats(holder)`, and `held_call` builds the `--shape`-optional argv. The fold-r1 `member` follow-up checks the `member (0, 0): ...; shape 1 (id b24ac52a)` line on stdout plus stderr combined (FIX 5 does not name the stream).
- I-2 assertion 3 is in `check_mapped_live_destination`: the same call with `--shape 1` gives an address different from live shape 0's. Assertion 1 adds `err(&retired).lines().any(|l| l == choice_line(0, 0))` beside the existing `source_choice(&retired, 0)`.
- FOLLOWUPS: Build impact (1)(2)(3)(8) closed `GREEN 2d4e91dc`; (5)(6)(7) closed `RED 712903f4 to GREEN 2d4e91dc`; (4) stays `owed-to-build` (toolkit PR #122 merge, then the `ci/toolkit-manual.rev` bump), so that entry's Status stays `open`.
- The FOLLOWUPS text does not name the toolkit PR number (the PR did not exist when the FOLLOWUPS commit was made); it names the branch.
