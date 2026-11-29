# Whole-diff review r2: M14 review fold (f37b773..fa2a74e, toolkit 18c6f803)

## Verdict: GREEN (0 Critical, 0 Important)

Every finding in both r1 reports is closed in code, and the fold added no blocking defect. The four rules the fold says can now fail were each broken on purpose in a probe worktree, and each break was caught by the row the fold names. I found one Nit: the manual's wording for a declared `00000000` differs from what `decode` prints.

## What I ran

I worked in a detached worktree at `fa2a74e` (`/scratch/code/shibboleth/mr-m14-r2`, now removed). Toolchain: rustup shim. Core: v31.1 (`MR_BITCOIN_BIN=/scratch/code/bitcoin-core-release/bitcoin-31.1/bin MR_REQUIRE_BITCOIND=1`). Each run was `cargo nextest run --locked -p mr-cli --test m14_regtest --run-ignored all --no-fail-fast`, captured once to a file.

**Baseline:** 29 tests run, 29 passed, 0 skipped (48.7 s).

**Mutations** (one at a time; the whole M14 binary was run each time):

| # | Mutation | Result | Caught by (failing line) |
|---|---|---|---|
| A | `create` adds `--sibling` cards to the bundle list (`create.rs:1100` filter also takes `--sibling`) | 28 passed / 1 failed | `hot_lost_step3_new_set` at L2436, the also-scan negative assertion; decode printed `` `mr1` set f1955e37…; `mr1` set f294151a… `` |
| B | `address`'s lock-up window guard never refuses (`handout.rs` `LockupWindow` Refuse → Pass) | 27 / 2 | `i1_destination_repeats_consents` (L1411, `code(&o,1)` for `--lockup-no-window`), `i1_lockup_window_longest_lead` |
| C | the "lead … the most the heir's default scan covers" text changed (`current.rs:280`) | 28 / 1 | `i1_lockup_window_longest_lead` (L1504, "e_hi answered with the lead achieved") |
| D | `decode`'s `00000000` arm dropped | 28 / 1 | `m14_decode_seat_fingerprints` |
| E | `ENDS_WITHIN_SCAN` never refused (both sites in `current.rs`) | 28 / 1 | `i1_ended_row_new_set` at L1684, the new (b) `shift:-196` case at M = 30 d |
| F | the split-chain row's threshold moved to 32.0 (so v31.1 must refuse) | 28 / 1 | `core_split_chain` |
| G | the driver ignores the lead-achieved line (test-side) | 28 / 1 | `i1_lockup_window_longest_lead` |
| H | the driver never reruns (1) after the window refusal (test-side) | 28 / 1 | `i1_lockup_window_longest_lead` |

**Gate probes:**
- No env vars (`env -u MR_BITCOIN_BIN -u MR_REQUIRE_BITCOIND`, plain `cargo nextest run`): "1 test run: 1 passed, 28 skipped". The skipped rows are visible, not counted as passes.
- `--run-ignored all` with Core 25 (Satellite) first on `PATH` and no env vars: the row FAILS with "Core 250000 in /usr/local/bin is below this test's minimum 260000".
- `MR_BITCOIN_BIN=/scratch/code/nonexistent`: the row FAILS with "holds no bitcoind and bitcoin-cli".

**Logs:**
- Both committed logs now carry each Core's answer:
  - "Core 310100 / 309900: getdescriptorinfo of <64;65>: Ok(… multipath_expansion …)" and "importdescriptors of <64;65> derives the split-chain addresses";
  - "Core 250000: … Err(… A function is needed within P2WSH …)".
- `grep -c 'tprv\|ms1'` is 0 on all four logs in `scripts/regtest-spend/`.

**Cleanup:** no `bitcoind` from M14 is left running, and both reviewed worktrees are unmodified.

## r1 findings

### Cloud report (`whole-diff-mr-M14.md`)

| Id | Status | Why |
|---|---|---|
| I-1 multipath acceptance not asserted | closed | Below Core 29 the row asserts the refusal and Core 25's text, after asserting the split-chain spelling is accepted. From 29 on it asserts `getdescriptorinfo` is ok, imports, checks there are 2 descriptors and compares derived chains. `run.sh` uses `--success-output final`, and the logs show the lines. Mutation F fails. |
| m-1 skips invisible | closed | The 28 Core rows are `#[ignore = "needs bitcoind: …"]` (28 attributes counted by the run: 1 run, 28 skipped). `run.sh` passes `--run-ignored all` / `--include-ignored`. |
| m-2 bad `MR_BITCOIN_BIN` skips | closed | `core_bin` now asserts. The probe fails as expected. |
| m-3 multi_set dead fallback | closed | `n2 = mint(&c2)` with no branch. The spec's other branch now runs for real: `--hot-on n1` is refused with "is newer than" once a newer card exists, and without it the replacement takes its own child (`xo != x && xo != xp`). |
| m-4 driver-log tautologies | closed | The log loops are gone. Each destination is re-derived by a bare `address` (code 0, same address). The open-row control is refused as open bare and handed out with `--open-slot --accept-deadline`. The lock-up destination is re-derived with `--lockup-slot` alone. |
| m-5 `@i none` / `00000000` | closed | The sparse-TLV and declared-`00000000` cases are asserted by exact line, and mutation D fails. The manual and E49 (1) were updated; see the Nit below for a wording difference. |
| m-6 `hot_device_lost` reads the whole decode | closed | It now reads only the `seat fingerprints (the Fingerprints TLV): ` line. |
| m-7 Core 25 wording | closed | `run.sh`, README and `m14_common` all say "the minimum for spending `wsh()` miniscript (the spec prints v24 for a watch-only wallet)". |
| n-1 bash 3.2 empty array | closed | Uses `${f[@]+"${f[@]}"}`. |
| n-2 `tprv` in panic text | closed | `import` and `signer`'s `getdescriptorinfo` go through `try_rpc_stdin`. Error and panic text pass through `redact`. |
| n-3 orphaned nodes on SIGKILL | closed (documented) | README and the `m14_common` doc say so. |
| n-4 `within` reads the first refusal | closed | `o` is reassigned by the rerun before `within` is read. |
| n-5 E49 (1) "no verb" | closed | Now "a card's own seat fingerprints", with the `member`/`export` origins named. |

### Local report (`whole-diff-mr-M14-local.md`)

| Id | Status | Why |
|---|---|---|
| I-1 step (3) sibling check cannot fail | closed | The check reads the "also scan:" line for `` `mr1` set <8hex>… ``. It has a positive control: the same cards given as `--bundle-card` are listed. Mutation A fails at the negative assertion. |
| I-2 E49 (3) premise false | closed | E49 (3), the TRACE build-log note and FOLLOWUPS (3) are restated, and "the spec's condition stands". Case (b) pins `keep shift:-196` at M = 30 d: `ENDS_WITHIN_SCAN`, then `NewSet`, with no `address` run. Mutation E fails at (b). |
| I-3 multipath acceptance | closed | Same as cloud I-1. The fold asserts acceptance from 29, which is stricter than the suggested ≥30. Only 30.99 and 31.1 were run, and E49 (4) says so. |
| I-4 NewSet and lead achieved never reached | closed | (b): `current --lead <horizon>` answers e_hi with the lead achieved, and the driver reruns (1) at it (the log is asserted, and the epoch is confirmed). (c): `NewSet("…short at every destination epoch")` after two `address` runs, the second following the rerun. Mutations B, C, G and H fail. |
| I-5 gate passes with an old Core on `PATH` | closed | A too-old Core now fails wherever it is found (probe above), and the rows are ignored by default. So the CLAUDE.md gate as written gives an exact-name count of 1 for M14's 29, which is a short count and so a FAIL. Plan §6 step 7 says to run with `--run-ignored all` and a named Core. CLAUDE.md is not edited; FOLLOWUPS `mr-m14-regtest-in-ci` records that as the owner's to change. |
| m-1 `--lockup-no-window` never shown to bind | closed | Row 2 waits 19,900 blocks. Each row's create-time consent, left out alone, gives code 1 and "override: <flag>". Mutation B fails at L1411. |
| m-2 driver-log scan | closed | Same as cloud m-4. |
| m-3 dead start retry | closed | Each attempt runs `remove_dir_all` then `create_dir_all` at the top of the loop. |
| m-4 `move_new_set` thin | closed | Two kits (alice A, bob B), each running `verify --digest` with its own seed plus `--keys` for the other seat ("card digest: matches", "verify: passed"). Asserted lines: the old set's "0 kit … + 2 extra plates", the extra-plate place, the new set's kit lines, and the "keep the old set's extra plates … until `mr export` … finds nothing" line. |
| m-5 X and fingerprints from fixtures | closed | X's index is parsed from the device lines and `decode`'s child entry. Its fingerprint comes from `create`'s "the hot child's master fingerprint" and is checked equal to the BIP-85 re-derivation. Step (3) has two device children, both `--retire-child`, and the newer non-compromised S3 given; it asserts `xn > x1`. |
| m-6 `@i none` untested | closed | Same as cloud m-5. |
| m-7 secret handling | closed (beyond follow-up) | Same as cloud n-2. |
| n-1 multi_set fallback | closed | Same as cloud m-3. |
| n-2 §7 → §6 | closed | Both the test comment and E49 (6) were fixed. |
| n-3 `run.sh` details | closed | Same as cloud n-1 and m-2. |
| n-4 E49 (4) names the wrong call | closed | Now "refuses it in `getdescriptorinfo`". |

## Critical

None.

## Important

None.

## Minor

None.

## Nit

**n-1: the manual's wording for a declared `00000000` differs from the code.**
- **Where:** toolkit `docs/manual/src/40-cli-reference/45-mr.md` (18c6f803) and `crates/mr-cli/src/decode.rs:142`.
- **What:** the manual says `"@i none" for a seat the TLV leaves out or declares 00000000`. `decode` prints `@i none (00000000)` for the declared case, and E49 (1), TRACE and the test all say that.
- **Reproduction:** `m14_decode_seat_fingerprints` asserts `@2 none (00000000)`.
- **Fix:** have the manual say `"@i none (00000000)" for a declared 00000000`.

Observation, not a finding: the repo's CLAUDE.md "Phase close" line still does not name `--run-ignored all` or `MR_BITCOIN_BIN`. That no longer gives a false pass: M14 counts 1 of 29, which is a FAIL. For a later phase, M14's rows show as 28 skipped rather than run. Plan §6 step 7 and FOLLOWUPS `mr-m14-regtest-in-ci` already carry this for the owner.
