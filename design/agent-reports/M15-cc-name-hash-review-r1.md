# M15 Coldcard name hash: review r1

Reviewer: independent adversarial reviewer (r1). Target: commit 3dee99c, branch `m15-cc-name-hash` off ae91c65, `git diff ae91c65..HEAD -- scripts/signet-rehearsal`. The review was read-only. No device was touched and no RPC was made. All mutation work ran on copies under `/scratch/m15-offline/rev-name/`.

**Verdict: 0 Critical, 1 Important, 5 Minor, 3 Nit. Not green.** The run.sh change does what it claims: the name is a function of CASE and the exact bytes that the device imports. The one Important finding is a test regression. The change made the two spend and migrate stage-name tests vacuous, so a spend or migrate stage that signs with no name, or with the wrong member's name, now passes the selftest.

## Settled (checked, no finding)

- **The file that is hashed is the file that is imported.** Register runs `coldcard_file` (which does `rm -f` and then writes), then `cc_name_for` hashes `reg/coldcard-E-S.txt`, then `cp` copies those same bytes to `reg/<name>.txt`, which the operator imports. `coldcard_file` is called only from `stage_register` (grep), so nothing rewrites the file between register and spend. The spend, spend_control, migrate and heir_early stages all hash the same `$D/reg/coldcard-E-S.txt`. heir_early sets `CASE=heir D=$WORK/heir` in a subshell, which matches heir_card's `in_case heir`. The q13 cases use `CASE=q13-<c>`, and the same CASE applies when they are spent.
- **The file does not depend on TIP.** The staged re-mint `coldcard-*.txt` files hold only the descriptor and checksum, e.g. q13-pruned: `wsh(pk([9a6a2580/270028'/1'/0']tpub.../<2;3>/*))#qvea4vrq`. The `tip = 193` lines appear only in `desc-*.txt` and `policy-*.txt`, which are not hashed. Locks come from the card (for heir, L is fixed at heir_card). The BIP 388 fallback text (template plus key lines) also holds no tip value.
- **Any script change gives a new name.** The descriptor text is the script, so a change to the purpose, the keys, `<M;N>` or the locks changes the bytes and therefore the name. A stale name could only survive through a 2^-24 hash collision, or through `CC_WALLET` (see m3).
- **Collisions.** The suffix `-e<E>s<S>` is part of the name, so names can collide only between wallets with the same (E,S) on one device, across cases or re-mints. At about 20 such wallets the birthday bound is about 190/2^24 ≈ 1e-5. A collision is refused at import as a duplicate name, and `cc_existing_warn` names it. It is not a finding.
- **Length.** `m15-` + 6 hex + `-e` + E + `s` + S is 13 characters plus the digits of E and S. It stays within 30 characters while E and S together have at most 17 digits. The regex check is still applied.
- **Plain-hwi fallback does not sign against the wrong script.** On a "not found" name, and when there is no name, signing falls back to plain hwi. The first-key-origin wallet then either has the PSBT's script, and signs correctly, or fails `validate_script_pubkey` with "spk mismatch". This is settled in M15-cc-named-sign-review-r1.md, line 15. The failure is closed, and no signature lands for a stale script. See m1 and m2 for visibility.

## Important

### I1. The spend and migrate stage-name tests became vacuous: both sides are the empty string
- **Where:** selftest.sh:551-555 (`t_stage_spend_signs_by_member_name`) and selftest.sh:556-560 (`t_stage_migrate_signs_by_source_member_name`). They interact with run.sh:96-100 (no file gives no name).
- **Scenario:** Neither test writes `reg/coldcard-1-0.txt`. `cc_name_for 1 0` therefore prints "" (the no-file branch), the stage passes `CC_NAME=""`, and the assertion `"" = ""` holds. These tests exist for r1 M1/M3: each signing stage must hand sign_send the member's own name. They can no longer fail on that.
- **Proof (copies in /scratch/m15-offline/rev-name/):**
  - Mutant `spendnoname` (run.sh:615 `cn=`, so spend never passes a name). At 3dee99c the result is 84/85, killed only by `t_stage_dies_when_the_wallet_name_is_refused` (through the CC_WALLET check), and `t_stage_spend_signs_by_member_name` passes. The same mutant at ae91c65 (`prev-spendnoname`) is killed by `t_stage_spend_signs_by_member_name`.
  - Mutant `migto` (run.sh:636: migrate signs with the TO member's name). At 3dee99c the result is **85/85, so the mutant survives**. At ae91c65 (`prev-migto`) the result is 82/83, and `t_stage_migrate_signs_by_source_member_name` kills it.
- **Fix (verified on the copies, `fix-*`):**
  - In the spend test, add `ccfile 1 0 spend-script; [ -n "$(cc_name_for 1 0)" ] || return 1` after `stage_stubs`.
  - In the migrate test, add `ccfile 1 0 from-script; ccfile 2 0 to-script; [ -n "$(cc_name_for 1 0)" ] || return 1`.
  - With this change, `spendnoname` is killed by the spend test and `migto` is killed by the migrate test. The base suite still passes 85/85.

## Minor

- **m1. The new route for a stale import is the "not found" fallback, which looks like success when the first wallet happens to fit (run.sh:480).** Hashing makes "name not found" mean exactly "this script is not enrolled under this name". That happens when an old file was imported, when the file came from the pre-change staging, or when the import was done by QR. The stage then signs through plain hwi. For a first-enrolled member it succeeds, and the row is `ok` with route `hwi (named wallet ... not found on the device)`. It is not a funds risk (spk validation, see Settled), but the rehearsal row no longer proves that named registration happened. Fix: when the member's file exists and the name is not found, make the route note say "this script's wallet is not enrolled under its name: re-register", or record the row as not ok for the named-signing TRACE row.
- **m2. With no file there is no name, and plain hwi runs silently in results.tsv (run.sh:99, run.sh:488).** The "no file" note goes only to stderr, and the route is recorded as plain `hwi`, the same as for a non-Coldcard signer. This happens, for example, when a spend runs in a WORK or CASE whose register never ran. On a Coldcard, later members then hit spk mismatch with no hint about the missing name. Fix: for a Coldcard with an empty `CC_NAME`, set the route to `hwi (no reg/coldcard-E-S.txt: no wallet name)`, or stop.
- **m3. `CC_WALLET` bypasses the guarantee (run.sh:97).** A fixed override name survives a script change, which is the very stale-wallet case this commit removes. It is documented as an override, and it is refused when MEMBERS lists several members. Fix: in the README, say that CC_WALLET opts out of the script binding, or fold the hash into it.
- **m4. Stale `reg/m15-*-eEsS.txt` import files accumulate (run.sh:281).** Before this commit, one CASE had one name, so `cp` overwrote the previous file. Now a re-register with a changed script leaves the old-name file next to the new one in `reg/`. An operator who copies `reg/m15-*.txt` to SD imports both, or picks the stale one. Fix: `rm -f "$D/reg"/m15-*-e$e"s"$s.txt` before the `cp`, or warn when one exists.
- **m5. The docs and the pause text describe the old scheme.**
  - run.sh:295 and README.md:151-154 say "a re-run of heir_card makes a new policy under the same name ... or named signing meets the old policy". A re-run now gives a new name. The old heir wallet stays enrolled, and `cc_existing_warn` no longer flags it.
  - README.md:42 and README.md:133 still say `m15-<case hash>-e<E>s<S>`.
  - Operationally, the staged re-mint files under `/scratch/m15-sw/remint-270028/*/reg/` carry the old 4-hex names (`m15-94fc-e0s0`, `m15-cf65-e0s0`, `m15-04b0-e0s1`, `m15-d5ce-e2s0`). The new code names them `m15-dfa943-e0s0`, `m15-cb3a77-e0s0`, `m15-c44813-e0s1` and `m15-d9b678-e2s0` (computed). If the operator imports the staged files, every spend takes the m1 fallback. **Re-run register (re-stage) before the SD import.**

## Nits

- **n1.** `[ -s "$f" ]` against `-e`: the `exists` mutant survives 85/85. That is harmless, because `coldcard_file` never writes an empty file.
- **n2.** The register `[ -n "$ccn" ] || die` (run.sh:281) is unreachable after a successful `coldcard_file`. The `nodie` mutant survives 85/85. It is fine as a guard.
- **n3.** The hash input `CASE\n || file` is ambiguous only if CASE contains a newline, and CASE is a directory name. It has no practical effect.

## Mutation summary (copies, /scratch/m15-offline/rev-name/, outputs `<mutant>.out`)

| mutant | change | result |
|---|---|---|
| nocase | drop CASE from the hash | killed (heir_early test) |
| caseonly | hash CASE only (old idea) | killed (changes_with_the_script, heir) |
| cut4 | 4 hex | killed (cc_name_for_member, heir) |
| pathhash | hash the path, not the content | killed (changes_with_the_script, heir) |
| nofilename | no file gives a CASE-only name | killed (empty_without_file) |
| order | name before coldcard_file | killed (register_writes_cc_named_import_file) |
| nocp | no import copy | killed (register_writes_...) |
| spendnoname | spend passes no name | killed only by an incidental test; **spend-name test passes** (I1) |
| migto | migrate uses the TO member's name | **survives 85/85** (I1) |
| exists | `-s` changed to `-e` | survives (n1) |
| nodie | drop the register die | survives (n2) |

The three new tests can fail: `nocase`, `caseonly`, `cut4`, `pathhash` and `nofilename` are each killed by one of them or by the updated heir test.

Verdict: 0 Critical / 1 Important / 5 Minor / 3 Nit. Not green until I1 is fixed (a two-line test fix).
