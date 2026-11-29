# M15 cc-named-sign review r2 (fold 9ca292f, branch m15-cc-named-sign)

Reviewer: independent adversarial reviewer, r2. Read-only; no device or node contact.
Scope: `git diff origin/claude/project-thread-o0042a..HEAD -- scripts/signet-rehearsal` (cc_named_sign.py, run.sh, selftest.sh), with the fold 9ca292f as the focus.
Ground truth: Coldcard firmware tag 2026-08-31T1606-v6.6.1X (tag-usb.py, tag-wallet.py, tag-auth.py in the scratchpad); HWI 3.2.0 ckcc client.py.

**Verdict: 0 Critical, 0 Important, 3 Minor, 2 Nit. Green: C1, I1 and I2 are closed, and the fold adds no blocking defect.**

## Resolutions

- **C1: CLOSED.** `cc_name_for` (run.sh:87) now yields `m15-<h4>-e<E>s<S>`. register copies the import file to exactly that name plus `.txt` (run.sh:244), and every spend stage signs by the same function (run.sh:504, 524, 552).
  - **Name round trip, checked against the firmware.**
    - SD import takes `fn.split('/')[-1].split('.')[0]` (tag-wallet.py:1024). The name has no `.`, so the whole name survives.
    - `maybe_enroll_xpub` (tag-auth.py:1578-1592) overrides the name only for JSON input. Our file is a plain descriptor, so the filename name stands.
    - `from_descriptor_obj` applies `to_ascii_printable` and asserts `1 <= len <= MAX_NAME_LEN = 30` (tag-wallet.py:522-523). The name is all `[0-9a-z-]`, which is unchanged by that call. Its length is `11 + len(E) + len(S)`, e.g. `m15-0d6e-e7610s0` is 16 characters.
    - At sign time, stxn's `get_miniscript_by_name` (tag-usb.py:130-136) does an exact `w.name == name`. The name sent is the name stored.
  - **Distinct members get distinct names.** E and S are digits separated by the letter `s`, so the encoding is unambiguous: `e1s10` differs from `e11s0`.
  - **Mutations.** `dot` (`-$1.$2`) and `nos` (drop `$2`) are both killed by `t_cc_name_has_no_dot` and `t_cc_name_for_member`.
- **I1: CLOSED.** `open_device` (cc_named_sign.py:33-45) iterates `hid.enumerate(COINKITE_VID, CKCC_PID)`. It opens each device by `sn=`, which ckcc client.py:35-48 honours by skipping other serials. It returns the device whose fingerprint matches, closes the ones that don't, and raises naming the fingerprints it saw when none matches.
  - That error text has no "not found", so run.sh's hwi fallback is correctly not taken.
  - **Mutation.** `openfirst` (always open the first serial) is killed by `t_cc_open_device_by_fingerprint`.
- **I2: CLOSED for the defect as reported (a stale cache).** `is_coldcard` (run.sh:88-91) runs `hwi enumerate` on every call, and the `CC_ENUM_CACHE` reset is gone (grep finds no remaining reference).
  - **Mutation.** `cache` (reinstate the cache) is killed by `t_is_coldcard_sees_late_device`.
  - **Not done.** r1 also suggested recording why the named route was skipped. That was not done; it is carried as Minor m3 below, because the remaining case is a failing enumerate, not staleness.

## Critical
None.

## Important
None.

Checked and found clean:
- **Duplicate imports.** The device refuses both a duplicate NAME and a duplicate POLICY (`find_duplicates`, tag-wallet.py:611-629, comparing desc_tmplt and keys_info).
  - Re-registering the same member in the same CASE is refused as "already exists". The existing wallet has the same name and policy, so named signing still works.
  - Different members differ in `<M;N>`, so their policies never collide.
- **Name-related refusals.** No other character is stripped or rejected, and no length limit is reachable at the current epoch and slot sizes.
- **Unchanged routes.** Jade (`is_jade` first; `jname` is still used only for Jade register and address), software-signer hwi, the manual-file fallback, spend_control (`EXPECT_INCOMPLETE`) and heir `NOT_AFTER_HEIGHT=$L` (run.sh:552) are untouched by the fold.

## Minor

### m1. `open_device` stops at the first device that fails to open, and relies on `serial_number`
- **Where:** cc_named_sign.py:38-44.
- **Scenario:** two Coldcards are attached, and the one that is not the target is listed first by `hid.enumerate`. Its `ColdcardDevice(sn=...)` raises during `resync` or `start_encryption`, for example because it is busy or wedged. The exception leaves the loop, so the target is never tried. The error has no "not found", so the operator gets the manual prompt. `hwi --fingerprint` in the same state handles each device separately.
- **Second scenario:** if hidapi reports an empty `serial_number`, `ColdcardDevice(sn="")` treats it as None and opens the first device on every iteration.
- **Cost:** rare, and fails safe: no signature lands on the wrong device and the reason is shown.
- **Fix:** wrap each device in `try/except`, close it, and record `"<serial>: <error>"` in `seen`. Or open by `info['path']` with `hid.device(); d.open_path(path); ColdcardDevice(dev=d)`, as HWI's coldcard.py:101 does.

### m2. A policy already enrolled under another name blocks registration, and the pause gives no warning
- **Where:** run.sh:256 (pause text) and the register stage.
- **Firmware:** `find_duplicates` refuses "Duplicate wallet. Wallet '<old>' is the same" when the same desc_tmplt and keys_info are already enrolled under any name.
- **Scenario:** a device still holds a member enrolled before this fold under the truncated dotted name `m15-<h>-<E>`, under `coldcard-E-S`, or under a hand-tested name such as `m15-q4-e1s0`. Mk5 B currently lists 6 wallets.
  - The new import is refused, and the operator records the register row as refused/mismatch. That is the same Q5 pollution r1's C1 described.
  - Spend then sends the new name, gets "not found", and falls back to plain hwi. That route hits first-match / spk mismatch for later members.
- **Fix:** have the pause tell the operator to delete any earlier enrollment of this policy first. Better, run `cc_named_sign.py --fingerprint $fp --list` before the pause and print a warning when wallets other than this case's names are present.

### m3. A failing `hwi enumerate` still drops to plain hwi silently (carry-over from r1's I2 fix suggestion)
- **Where:** run.sh:89 (`|| true` → `[]`) and run.sh:370.
- **Scenario:** enumerate errors, or lists the Coldcard with an `error` field and no fingerprint. The route becomes `hwi`, with nothing in results.tsv saying the named route was skipped.
- **Coverage:** the `enumfail` mutation is killed by 4 tests, so the normal path is pinned. Only the labelling of the failure path is missing.
- **Fix:** when `CC_NAME` is set and the signer is not Jade but `is_coldcard` is false, set `route="hwi ($fp not enumerated as a Coldcard)"`.

## Nit

- **n1.** `t_cc_name_has_no_dot` bounds the length at `<= 32`, which is the stxn limit, but import enforces 30 (tag-wallet.py:29, 523).
  - **Mutation:** `len32`, whose names reach 32 characters (`m15-signetrehearsal-<h4>-e7610s0`), survives that test. It is killed only by the exact-string `t_cc_name_for_member`.
  - **Fix:** use `-le 30`. This is related to the deferred r1 M5.
- **n2.** Closing non-matching devices is untested. The `noclose` mutation gives 56/56. It is harmless in a one-shot process, so it is recorded only.

## Proof artifacts (outside the repo)
- `/scratch/m15-offline/rev-cc2/base`: a copy of signet-rehearsal at 9ca292f (56/56 passed).
- `/scratch/m15-offline/rev-cc2/mut.sh` and `m-*`: the mutation runs.

| mutation | result | tests that caught it |
| --- | --- | --- |
| openfirst | 55/56 | `t_cc_open_device_by_fingerprint` |
| nofpmsg | 55/56 | `t_cc_open_device_by_fingerprint` |
| cache | 55/56 | `t_is_coldcard_sees_late_device` |
| dot | 54/56 | `t_cc_name_has_no_dot`, `t_cc_name_for_member` |
| nos | 54/56 | `t_cc_name_has_no_dot`, `t_cc_name_for_member` |
| enumfail | 52/56 | 4 tests |
| len32 | 55/56 | `t_cc_name_for_member` only |
| noclose | 56/56 | none (survived) |
