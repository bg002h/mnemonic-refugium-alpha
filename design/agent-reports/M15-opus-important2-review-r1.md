# M15 opus review r1 — CONTROL_FPS vacuous-pass Important (commit cde42eb)

Reviewer: Opus, independent adversarial, read-only. Scope: `git diff 338e0f5..HEAD -- scripts/signet-rehearsal` (run.sh +20/-3, selftest.sh +32/-1).

## Method

- Read the diff and the surrounding `sign_send` / `stage_spend` / README contract.
- Decoded the live owner-heir addwait wallet PSBT (`/scratch/m15-sw/run1/q13-addwait/psbt/spend.psbt`, read-only `decodepsbt`): one input, wsh, `bip32_derivs` fps `9a6a2580` (owner, gates `older(3)`) and `5d388376` (heir, `pkh` + `after(1260000)`), no taproot derivs.
- Ran a COPY of the script dir (scratchpad, not the repo) with 14 extra probe tests added to selftest.sh. Result: 56/57. The original 43 all pass. The probes below give the observed control row for each case.

| probe | CONTROL_FPS / PSBT | row | correct? |
|---|---|---|---|
| x1 | `" "` (space only) | FAIL (empty set) | yes |
| x2 | `",,"` | FAIL (empty set) | yes |
| x3 | `"b0000000,"` | ok | yes |
| x4 | `"*"` (glob: expands to cwd filenames) | FAIL (regex rejects) | yes |
| x5 | `"b0000000 deadbeef"` | FAIL naming deadbeef | yes |
| x6 / x7 | 9 hex / 7 hex | FAIL | yes |
| x8 | `"B0000000"` | ok (lower-cased) | yes |
| x9 | newline-separated, incl. unsigned a0000000 | FAIL (a0000000 did not sign) | yes |
| x10 | trailing tab | ok | yes |
| x11 | `b0000000` present in PSBT but not the older() key holder | ok | see Minor M1 |
| x12 | tr: CONTROL_FPS = internal-key-only fp (no leaf hashes) | FAIL "no signing key" | yes (a key-path sig would finalize anyway) |
| x13 | tr: default set, internal key a (no leaves), leaf key b signed script-path | ok | yes, no false FAIL |
| x14 | derivation with no `master_fingerprint`, default set | **ok** | no: see Nit N1 |

## Findings

### Critical
None.

### Important
None.

### Minor

**M1. run.sh:407-414 — a CONTROL_FPS that names a real key, but not the holder of the older() branch, still gives `ok`.**
Scenario: on owner-heir addwait, `CONTROL_FPS=5d388376 SIGNERS=5d388376` (the heir). The heir signs, the finalizer leaves the PSBT incomplete because the owner never signed, and the row is `ok`. That `ok` proves nothing about `older(3)`. In the stub, probe x11 has the same shape and gives `ok`. This is not a regression: the Important covered typo, wrong case and absent fingerprints, and all three are closed now. The `ok` row's note also names the CONTROL_FPS. Still, the README invites this mistake ("say the heir seat is on a firmware that refuses miniscript"), and the operator can name the wrong seat. Fix (cheap, documentation only): in README:91 say that CONTROL_FPS must be the key on the older() branch, and that naming any other key makes an `ok` meaningless. Fix (stronger, optional): also require the signers' combined PSBT to finalize once the input's nSequence is set (a positive control). That needs a re-sign, so it is probably not worth it here.

**M2. README.md:82-89 — the FAIL list (a)-(e) is not updated for the two new FAIL causes.**
The new causes are (f) a CONTROL_FPS entry that is not an 8-hex fingerprint with a signing key in the wallet PSBT, and (g) a wallet PSBT with no signing-key fingerprint, or one whose fingerprints cannot be read. The rows explain themselves, but the README describes itself as the contract. Fix: add both causes to the list.

### Nit

**N1. run.sh:405 — the default-path fingerprint set accepts a JSON `null` fingerprint, which brings back the vacuous pass.**
If a derivation has no `master_fingerprint`, `jq -r ... unique[]` emits the string `null`. `$fps` is then non-empty, so the empty-set guard passes. In the per-key check, `.master_fingerprint == "null"` never matches, so `$w` is empty and the check passes. Probe x14 gives `ok`. Core always emits `master_fingerprint` for `bip32_derivs` / `taproot_bip32_derivs`, so real Core input cannot reach this. That is why it is only a Nit. Fix: apply the `^[0-9a-f]{8}$` test to the default path too (loop over `$fps` after the if/else, not only inside the CONTROL_FPS branch), or add `select(.master_fingerprint != null)` in the jq filter.

## Checked and clean

- **Multi-input / a key on one input only.** Not reachable. `stage_spend` takes `.[0]` of the UTXOs with `add_inputs:false`, so the control PSBT always has one input. `EXPECT_INCOMPLETE` has one caller (`stage_spend_control`), and the per-input logic is correct for N inputs anyway.
- **`grep -qx` against a multi-line `$allfps`.** Line-anchored. `$fp` is regex-validated to 8 hex characters before grep sees it, so there are no pattern metacharacters. An empty `$allfps` does not match and gives FAIL.
- **`tr 'A-F,' 'a-f '`.** The two sets have equal length (7). Other uppercase letters and non-hex characters fall to the regex and give FAIL.
- **Unquoted `for fp in $fps`.** Globbing is possible (`*`), but every expansion must pass the 8-hex regex **and** be in `$allfps` (probe x4 gives FAIL).
- **errexit / pipefail.** `local` is declared before the `allfps=$(...) || {...}` assignment, so jq's status is not masked. The `if ! [[ ]] || ! grep` sits in a condition context. `tr` cannot fail. Every new exit writes a row before `die`.
- **False FAIL on planned runs.** owner-heir with the default fingerprint set: `allfps` = {9a6a2580, 5d388376}, matching the live decode. With `CONTROL_FPS=9a6a2580`: present. tr with a real internal key and no leaf: excluded from the default set (x13 gives ok). This matches the caller's live results.
- **Changed old test `t_spend_control_incomplete_is_the_expected_result`.** It now needs a PSBT with derivations, because the stub's default decode has no `bip32_derivs` and would now (correctly) FAIL as an empty set. The new `t_spend_control_empty_fps_fails` covers that empty-set case. Nothing is hidden: the test still asserts the ok path (rc 98, nothing sent, `ok` row) with a key that has really signed.
- **`t_spend_control_unparseable_wallet_psbt_writes_row`.** It exercises the jq-failure branch: the stub returns 'not json' with exit 0, so `decp` is set and the jq call fails.

## Resolution of the Important

**Closed.** A mistyped, wrong-case, absent or malformed CONTROL_FPS entry now gives FAIL with a row (x4-x7, plus the four committed tests). So does an empty fingerprint set from either source (x1, x2, committed test). An unreadable wallet PSBT also gives FAIL with a row. The only remaining `ok`-without-proof paths are M1 (the operator names a real but wrong key, recorded in the note) and N1 (unreachable with Core).

## Verdict

0 Critical / 0 Important / 2 Minor / 1 Nit. cde42eb closes the Important and introduces no new Critical or Important.
