# Whole-diff review r2: JF2 Nits batches A and B (fold of r1)

Scope: `d91cd63..8b3b8d6` (675d2d3 RED, 2088ee0 GREEN, 8b3b8d6 docs) plus toolkit `8c852b2` (45-mr.md); batch diff `345535b..8b3b8d6` re-read for fold breakage.

**VERDICT: GREEN, 0 Critical / 0 Important / 1 Minor / 3 Nit. 2,006 passed, 0 failed, 31 ignored.**

## Gates run
- `CARGO_INCREMENTAL=0 cargo test --locked --workspace --no-fail-fast` (once, `target/tmp/jf2nits-r2.txt`): 2,006 passed, 0 failed, 31 ignored (r1: 2,000 / 30; +6 rows, +1 ignored row).
- `cargo fmt --check` clean; `cargo clippy --locked --all-targets -- -D warnings` clean.
- TRACE: the 6 `jf2_r1*` rows each match exactly one passing test (`jf2_r1i1_sendall_scoped_to_member_utxos`, `jf2_r1i1_sendall_line_never_lacks_inputs`, `jf2_r1m1_recipe_commands_parse_in_shells`, `jf2_r1m3_recipe_rerun_carries_consent_flags`, `jf2_r1m4_seat_no_fingerprint_seed_names_seat_at`, `jf2_r1m5_height_when_open_keyed_on_the_row`).
- CI, run 321 on `8b3b8d6` (the head): `regtest (Bitcoin Core 31.1)` SUCCESS (31/31 ignored rows, including the reworked `m14_regtest_sweep_sendall` and the new `m14_regtest_sweep_sendall_older`); `cargo test (linux)` SUCCESS (nextest + doc; fish 3.7.0 and zsh 5.9 required via MR_REQUIRE_SHELLS on the self-hosted VM, so `jf2_r1m1` ran `-n` in all five shells there); clippy, fmt, doc, vendor SUCCESS; macOS skipped; `cargo test (windows)` was still IN PROGRESS when read (not red). Run 320 on `2088ee0` was cancelled by the newer push (regtest/clippy cancelled, not failed); run 319 (RED commit) failed by design (the codec binary did not compile until GREEN).
- Here fish and zsh are not installed, so locally `jf2_r1m1` exercised sh/bash/dash only; CI is the evidence for fish/zsh.

## I-1 (funds): resolved
- `recipe_sendall` (`handout.rs`) now prints `"inputs":[{"txid":"TXID","vout":VOUT}]` for every path, plus `"sequence":N` in the object for a relative lock, then `locktime` (absolute, max) and `"psbt":true`. Core `sendall`: `inputs` entries are txid, vout, optional sequence; with `inputs` it spends only those (other wallet UTXOs untouched), `locktime` and `psbt` are valid options, version 2 default, so BIP 68 holds. Supplying `inputs` changes no fee semantics (no change output, fee taken from the sweep). Sequence math unchanged and right: blocks N; seconds N|1<<22 (BIP 68 type flag); max across locks; absolute locks use `locktime` with the replaceable default (0xfffffffd, non-final).
- Placeholders TXID and VOUT are deliberately not valid JSON/hex values: running the line unedited fails loudly in Core (JSON parse error). A reader who follows step (2) (note the member's txid/vout) and step (3) (one object per UTXO of the member, sequence as printed) sweeps only that member's coins, one command per UTXO set. The over-sweep and the wrong-locktime-for-another-member failure are closed; the reworked regtest row demonstrates both (the unscoped options build a 3-input PSBT; the scoped ones spend exactly member (0,0)'s two UTXOs, one output, locktime = lt, accepted, member (0,1)'s coin stays). CI green on Core 31.1.
- Step texts (2) and (3) read correctly; step (3) now says "without `inputs`, `sendall` sweeps every UTXO of the wallet, other members' too".

## Minor

### M-1. The rerun still drops `--seed-language` and `--accept-seed-language` (`member.rs` `consent_flags`, `RecipeCall.head/tail`)
`consent_flags` carries `--open-slot`, `--accept-stub-mismatch`, `--accept-unconfirmed-seeds` only when the run had them (verified: strictly conditional, never added otherwise; the other guard consents are skipped under `--for-spend` per `handout::checks(..., for_spend)`, so the claim in the doc comment holds). But `SeedArgs` (`seat.rs:23-35`) also has `--seed-language n>=lang` and `--accept-seed-language n`; a run that needed them prints `--seeds SEEDS` without them, so the rerun can refuse (loud, same class as the r1 M-3, no funds risk). Not blocking: carry them or say in the manual that they are not carried.

## Nit
- N-1. `jf2_r1m1_recipe_commands_parse_in_shells` parses a command as one file at a time with `-n` and a `VOUT` bare word inside single quotes; it proves the syntax, not that the JSON is valid once edited (the JSON half is covered by `jf2_r1i1_*` replacing VOUT with 0). Fine; just noting that the two rows together are the check. It does run every printed command (four-space lines plus backticked `bitcoin-cli`, `tr `, `mr ` spans) for an after() and an older() card in each installed shell (`sh`, bash, dash, zsh, fish), and `shells()` panics on a required-but-missing shell, so M-1 of r1 is met; macOS sets no MR_REQUIRE_SHELLS (stated in E52).
- N-2. `m14_regtest_sweep_sendall_older`: valid. `fund` mines one block, so after `fund(a)` height = conf is a's block, `fund(b)` confirms b at conf+1; mining to conf+N gives b exactly N confirmations, the BIP 68 minimum for inclusion in block conf+N+1. This margin is exact (no slack); a future change to `fund` or `mine_to_height` would turn it into a non-final failure rather than a pass, which is the safe direction. Expected result (version 2, one output, every input sequence N, accepted) is asserted correctly.
- N-3. The FOLLOWUPS/E52/TRACE text agrees with the tree (6 rows; R2-20 ACCEPTED ruling and `mr-ci-shells-fish-zsh` resolved are recorded; ignored-row grep rule applied). The E52 M-4 "deliberate residual" lists about 50 bare "seat N" texts left for one later pass; consistent within each sentence, tracked in `mr-journeys-rerun-fixlist-r2`.

## Hunted items that hold
- M-4: the only sentence that mixed `@N` and a bare number is fixed (`error.rs` `seat_no_fp_seed_tail`); three vectors regenerated, intended text only.
- M-5: `height_when(height, tip, open)` is keyed on `LockOrigin::Open` at the three codec call sites (guard deadline line, describe deadline lines, export unlock text); the CLI `export` `deadline_span` passes `false`, correct because it formats `D_k(e) = A + e*Delta` (an epoch deadline, never a row's lock). Test `jf2_r1m5` pins both polarities.
- E47: no secret echo; the recipe prints only descriptors and placeholders (`SEEDS`, `MK1_PLATES`); consent flags are plain switches. Fish-safe: no parentheses or `$(...)` on any command line; single-quoted JSON.
- Manual (toolkit `8c852b2`, `45-mr.md`) matches the code: sendall always has `inputs` (TXID/VOUT to fill), `sequence` for a relative lock, rerun consent flags, "the row's, not any height of 1 or below".
- CI YAML change: `sudo apt-get update && sudo apt-get install -y fish zsh`, hosted Linux only; skipped on self-hosted legs as logged.
