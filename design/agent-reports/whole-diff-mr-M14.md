**M14 independent whole-diff review, round 1: RED (0 Critical, 1 Important, 7 Minor, 5 Nit)**

Scope: `e808d37..f37b773` in /home/claude/refugium-build, plus mnemonic-toolkit `412c3017` (45-mr.md). Nothing was edited or committed in either repo. The scratch dir is deleted and no bitcoind or cargo process is left running.

(Run in the cloud container, which has no bitcoind: the regtest rows were reviewed by reading. Persisted verbatim by the build thread.)

## Critical
None.

## Important

**I-1. The test never checks E49 (4)'s claim that Core 30.99 and 31.1 accept the `<64;65>` spelling, and the logs don't show it either.**
- Where: `crates/mr-cli/tests/m14_regtest.rs:812-824` and `SPEC_ERRATA_mr_v0_1.md` E49 (4), which says "Pinned by `m14_regtest_core_split_chain`".
- On Core ≥ 29.0, if `getdescriptorinfo` refuses the multipath spelling, the test just prints `eprintln!` and returns, so it still passes. Only Core < 29 is asserted (it must refuse).
- The recorded logs (`scripts/regtest-spend/m14-core-v31.1-v30.99-v25.0.log`, `m14-core-v30.99.log`) are nextest summaries. Nextest hides a passing test's stderr, so neither the "Core N: multipath spelling: Ok(..)" line nor Core 25's quoted refusal ("A function is needed within P2WSH") appears anywhere.
- So a Core or `mr` regression in this spelling would stay green, and the fact the spec thread will carry into §9 Q4 and md's coordinator table has no supporting artifact.
- Checked against Bitcoin Core source on raw.githubusercontent.com (API/PR pages not reachable):
  - `src/script/descriptor.cpp` has no "multipath" at v25.0–v28.0 and 33 mentions at v29.0.
  - v29.0 `getdescriptorinfo` returns `multipath_expansion`.
  - v29.0 `importdescriptors` expands multipath, refusing it only together with `internal`.
  - So the test's `290_000` threshold and the "24.2–28.4 refuse" comment are right.
- **Fix:**
  - For `core.version >= 290_000`, assert `info.is_ok()` and assert the import succeeded; keep the comparison of the two derived chains.
  - For < 29, also assert the refusal text if E49 keeps quoting it.
  - Have `run.sh` record this row's output: `--success-output immediate` for the `MR_EXTRA_CORES` runs and the split-chain row, or `--no-capture`.
  - Re-record the logs and reword E49 (4) to match what is actually asserted.

## Minor

**m-1. Skips are invisible, not just counted as passes.**
- Where: `m14_common/mod.rs:85-92`, `127-142`.
- With `cargo test` here, `m14_regtest` reported "29 passed … finished in 0.05s": 28 of those tests returned early. The `skipped:` line is captured, so `grep -c "skipped: no bitcoind"` over the suite log finds 0.
- FOLLOWUPS `mr-m14-regtest-in-ci` records the gap, but CI and the phase-close "29 of 29 by exact name" count stay green without Core.
- **Fix:** mark the 28 regtest tests `#[ignore = "needs bitcoind: scripts/regtest-spend/run.sh"]` and have `run.sh` pass `--run-ignored all` (nextest) or `--include-ignored` (cargo test). They then show as skipped, not passed, everywhere else.

**m-2. A wrong `MR_BITCOIN_BIN` skips silently.**
- Where: `m14_common/mod.rs:36-41`.
- A set but invalid `MR_BITCOIN_BIN` returns `None`, which is a silent skip when `MR_REQUIRE_BITCOIND` is unset. Yet a named Core that is too old is a hard failure (L131-136), so this is inconsistent.
- **Fix:** panic when the named directory lacks `bitcoind` or `bitcoin-cli`.

**m-3. `m14_regtest_hot_lost_multi_set` has a dead, contradictory fallback.**
- Where: `m14_regtest.rs:2303-2315`.
- If `--hot-on <n1>` is refused, it re-mints without `--hot-on` ("takes its own child"), then asserts `n2.child == Some(xp)`. A fresh search would not return `xp`, so the fallback can't pass.
- It also mints `c2` twice (`run_in`, then `mint`).
- **Fix:** assert `--hot-on n1` succeeds (`mint(&c2)`) and delete the branch, so the spec's own recipe is the only path tested.

**m-4. Two flag checks only test the test's own driver.**
- Where: `m14_regtest_i1_no_open_slot_destination` (L1483-1495) and `i1_lockup_window_longest_lead` (L1430-1434).
- These assert that `Migration`'s own log lacks `--open-slot`, `--accept-*`, `--beyond-horizon`, `--for-spend` or `--lockup-no-window`. The driver never adds them, so the checks can't fail because of `mr`. `assert_ne!(consented, addr)` compares different slots, so it is trivially true.
- The parts that do test `mr` are that every run reaches `Dest::Member` without those flags, and that `--for-spend` prints "not for receiving".
- **Fix:** add a negative control that does exercise `mr`. For example, the open row's destination with `--open-slot` is handed out at slot S, while the recipe's run never reaches it. Or drop the tautological loop and say in the row's note what is actually pinned.

**m-5. Gaps around the new `decode` line.**
- Where: `crates/mr-cli/src/decode.rs:133-148`.
- The "@i none" branch (a sparse Fingerprints TLV; md-codec's `sparse_lookup` allows one) has no test. `m14_decode_seat_fingerprints` covers only a full TLV and a missing one.
- A declared `00000000` prints as `@i 00000000`, while E47's reading (review M13b r6 n-2) treats it as none.
- The manual text (45-mr.md) mentions only "none when the card has no Fingerprints TLV", not "@i none".
- Otherwise the change is correct:
  - The values are bounded public card values, printed through `Report` (`r.line`).
  - No secret is printed, exit codes are unchanged, and the snapshot is updated.
  - The `--for-spend` help in the manual matches the code word for word.
  - The spec gap is real: §7 `decode` (L8696-8708) lists no fingerprints. Printing them by default is reasonable.
- **Fix:** add a sparse-TLV case to the row. Decide whether `00000000` prints as "none" and record that in E49 (1). Add "@i none" to the manual.

**m-6. `m14_regtest_hot_device_lost` checks the whole `decode` output.**
- Where: L1977-1982.
- `out(&o).contains(fp)` looks anywhere in the output, not on the "seat fingerprints" line. The RED failure shows it works today, but a later `decode` line naming a child (bundle checklist, kit lines) would make S3 count as "compromised" for the wrong reason.
- **Fix:** read the line with `line_starting_out(&o, "seat fingerprints (the Fingerprints TLV): ")`.

**m-7. Core 25 is described as the spec's minimum for `wsh()` miniscript.**
- Where: `run.sh` header, `README.md` ("the spec's minimum … Core 25"), `m14_common` L83 ("Core 25, the spec's printed minimum for wsh()").
- The spec (L373, L9331-9335) prints v24 for watch-only `wsh()` miniscript and v25 for spending. Release notes confirm this:
  - 24.0.1: `wsh()` miniscript import, #24148
  - 25.0: spending P2WSH miniscript, #24149
  - 26.0: miniscript in `tr()` leaves, #27255
- Admitting Core 25 for the split-chain row (which spends) is correct; only the wording is wrong.
- **Fix:** "Core 25, the minimum for spending `wsh()` miniscript (the spec prints v24 for a watch-only wallet)".

## Nit
1. In `run.sh`'s `cargo test` fallback, `"${f[@]}"` with an empty array under `set -u` fails on bash < 4.4 (macOS's bash 3.2). Use `${f[@]+"${f[@]}"}`.
2. When an import fails, `Core::import`'s panic message (`m14_common` L321-324) prints the request, including signer `tprv`s. They are public test keys, but this contradicts the module doc's "No test prints a seed". Redact it, or name the wallet only.
3. If the test process is SIGKILLed (e.g. a future nextest timeout), the bitcoind children are orphaned. `Drop` covers panics only. Optional: spawn each node in its own process group, or document it.
4. In `Migration::step1` (L946-953), `within` reads the first `current`'s output, not the longest-lead rerun's. Harmless today.
5. E49 (1) says "no verb prints a card's seat fingerprints". `member`/`export` descriptors do carry `[fp/path]` origins once keys are known; it is `decode`, with no keys, that printed none. Soften the wording.

## Script robustness
- Datadirs are under `CARGO_TARGET_TMPDIR` (`target/tmp/m14/<name>`), wiped before the test and removed in `Drop`.
- Each node is stopped (`stop`, a 30 s wait, then kill and wait), including on panic. No `target/tmp/m14` was left behind.
- Ports: `-listen=0`, so only the RPC port is used. A bind race retries 5 times, and cookie auth per datadir keeps a test from talking to another test's node.
- `run.sh` uses `set -euo pipefail` and quotes paths correctly.
- No seeds are logged on success.

## Plan bullets vs covering rows

| M14 plan bullet | Rows |
|---|---|
| receive at (0,0) | sweep_stock_core, sweep_sendall, migrate_step5_archive, … |
| receive at (e,s), e>0 or s>0 | core_split_chain ((1,0) chain 64, (2,16) chain 160), sweep_stock_core ((0,1)), every migration destination |
| migrate to same slot S'=S | i1_hot_off_row_same_slot, i1_step2_open_row_slot0 (lock-up row), i1_destination_repeats_consents, i1_travel_row_to_slot0 |
| open rows to slot 0 | i1_step2_open_row_slot0, i1_travel_row_to_slot0 |
| `address` rerun at slot 0 only on the open refusal | i1_step2_open_row_slot0 (the lock-up refusal keeps S) |
| heir path after the deadline | sweep_after_locktime, core_split_chain, sweep_sendall |
| an older() path | sweep_older_sequence (height and time, bit 22), epochless_restart |
| sweep with explicit locktime and sequence | sweep_after_locktime, sweep_older_sequence, sweep_sendall |
| `member --for-spend` JSON pinned | sweep_stock_core (structure), migrate_step3_source / liana (descriptor text vs `member`, Core derive); full golden in M11 tests |
| step (1) with --min-lead | i1_step1_current_slot_s |
| destination repeats the row's consents | i1_destination_repeats_consents |
| short lock-up window: longest-lead rerun | i1_lockup_window_longest_lead |
| open row that switched off the hot path kept off slot 0 | i1_open_row_kept_off_slot0, i1_travel_row_to_slot0 (part 2) |
| "has ended" = `current --slot S --lead M --min-lead M` | i1_ended_row_new_set (a); "ends within scan" (b) |
| Core ≥25 wsh / ≥26 tr leaves | harness `CORE_MIN_TR=260000`; split-chain admits 250000; liana (tr) row |
| (E49 decode fingerprints) | m14_decode_seat_fingerprints, hot_device_lost |

## Docs, TRACE, errata, FOLLOWUPS
- I parsed TRACE's 8-column rows with `\|` handled and RETIRED rows left out. Total is 1,595 and M14 is 29 (V 26, A 1, P 1, O 1); the overall kind totals P 376, A 367, O 303, F 196, V 192, D 95, W 66 match the Counts table.
- All 29 M14 row names match a test function exactly.
- The quote at L9749 is spec line 9749 at `bb1c05b`.
- The plan "Built" note, the FOLLOWUPS entries (`mr-spec-errata-e49`, `mr-m14-regtest-in-ci`), the errata header and E49 agree with each other, apart from I-1 and m-7.
- `ENDS_WITHIN_SCAN` matches spec L9032.

## Suite (this container, no bitcoind)
- `CARGO_INCREMENTAL=0 cargo test --locked --workspace --no-fail-fast`: exit 0, 97 result lines, **1,690 passed, 0 failed, 1 ignored**. In `m14_regtest`, 29 "passed" in 0.05 s: only `m14_decode_seat_fingerprints` actually ran; the other 28 returned early (see m-1).
- `cargo fmt --check`: ok.
- `cargo clippy --locked --all-targets -- -D warnings`: ok.

I could not run the regtest rows here; I reviewed them by reading. Their Core facts were checked against release notes 24.0.1/25.0/26.0 and the Core v25–v29 source.

To reach GREEN, fix I-1. The Minor findings are recommended.
