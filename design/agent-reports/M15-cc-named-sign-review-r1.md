# M15 cc-named-sign review r1 (commit 246598b, branch m15-cc-named-sign)

Reviewer: independent adversarial reviewer, r1. Read-only; no device or node contact.
Scope: `git diff origin/claude/project-thread-o0042a..HEAD`. That covers `scripts/signet-rehearsal/cc_named_sign.py` (new) and changes to `run.sh` and `selftest.sh`.
Firmware ground truth: tag 2026-08-31T1606-v6.6.1X (tag-usb.py, tag-wallet.py, tag-psbt.py in the scratchpad). HWI 3.2.0 ckcc client.

**Verdict: 1 Critical, 2 Important, 8 Minor, 6 Nit. Not green.** The wire format, fingerprint check and refusal mapping are correct. But the default wallet name `jname` contains a `.`, and the Coldcard's SD import cuts the name at the first `.`. As a result the named route never engages with the default names, and two members of the same epoch now collide on registration.

## Verified correct (no finding)

- **stxn layout.** The firmware (tag-usb.py ~581-590) reads `unpack_from('<II32s', args)`, then `B` at offset 40, asserts `len(args) == 41 + name_len` and `1 <= name_len <= 32`, and decodes the name as ascii. The helper sends `pack("<4sII32s", b"stxn", length, 0, sha) + bytes([len(nb)]) + nb`. That is byte-identical to HWI's `CCProtocolPacker.sign_transaction` (protocol.py:94-98, flags 0) with the name suffix appended.
- **Fingerprint check.** `struct.pack("<I", dev.master_fingerprint).hex()` is the same expression HWI uses in `coldcard.py:133 get_master_fingerprint`. A device with the wrong fingerprint is closed and reported as an error, never signed with.
- **Polling and errors.** `send_recv` decodes `refu` to `CCUserRefused` ("You refused permission to do the operation") and `err_` to `CCProtoError("Coldcard Error: ...")`. Both reach `main`'s `except Exception`, which prints `{"error": "..."}` with exit 0. run.sh then prompts and records `refused "<route>: <why>"`, the same semantics as the old hwi route. The loop ends on `strx`, which is `(len, sha)` and checked against the sha on download. Like HWI, it does not end while the device waits.
- **Not-found mapping.** For an unknown name the firmware returns `b'err_Miniscript wallet not found'` (tag-usb.py:139, before anything is shown on screen). The client surfaces this as `CCProtoError: Coldcard Error: Miniscript wallet not found`, which `jq test("not found")` matches. The string "not found" appears nowhere else in the fetched firmware sources. `KeyError 'Could not find Coldcard!'` and `ModuleNotFoundError` do not match, because the test is case-sensitive and those strings have no space in the right place.
- **No signature lands on the wrong wallet.** With a named wallet `w`, psbt.py (~1150-1172) skips inputs whose subpaths do not match. A wallet that matches the prefixes but has the wrong `<M;N>` raises `validate_script_pubkey` → `FatalPSBTIssue` (spk mismatch). A PSBT with no inputs to sign raises `NO_KEY_ERR` (psbt.py:2349). So `signed: out != in` cannot report true for a device that signed nothing; this has the same semantics as HWI's `commands.py:199`.
- **Existing routes are unchanged.** Jade is checked first through `is_jade`, so it is never enumerated. Software signers stay on hwi because of the `type == "coldcard"` check, and a test pins this. The manual-file fallback is intact; it now uses `$errf`/`$route`. `EXPECT_INCOMPLETE`/spend_control is unaffected, because `stage_spend_control` reaches `CC_NAME` through `stage_spend`. Heir keeps the `NOT_AFTER_HEIGHT=$L` prefix (run.sh:552).

## Critical

### C1. Default Coldcard wallet names contain `.`, which SD import truncates. The named route never engages, and same-epoch members collide on registration
- **Where:** run.sh:86 `cc_name_for` → `jname` (run.sh:91, `m15-<h4>-$e.$s`), run.sh:243 (cp to `<name>.txt`), run.sh:255 (pause text), selftest.sh:460 (the test encodes the bug).
- **Firmware:** tag-wallet.py ~1024, in the SD/file import: `possible_name = (fn.split('/')[-1].split('.'))[0]`, which is then passed to `maybe_enroll_xpub(config=data, name=possible_name)`. `from_file` uses that name verbatim. `find_duplicates` (tag-wallet.py ~611-614) asserts that names are unique ("wallet with name '%s' already exists").
- **Scenario (proof):** `python3 -c "print('/sd/m15-abcd-1.0.txt'.split('/')[-1].split('.')[0], '/sd/m15-abcd-1.1.txt'.split('/')[-1].split('.')[0])"` prints `m15-abcd-1 m15-abcd-1`.
  1. Every member registered from `$D/reg/m15-<h>-e.s.txt` is enrolled as `m15-<h>-e`. At spend, the helper sends `m15-<h>-e.s`, gets `Miniscript wallet not found`, and falls back to plain hwi. That is exactly the first-match / "spk mismatch" path this commit exists to remove. Every later member still fails over USB, and the first member signs only by the fallback.
  2. Members `(e,0)` and `(e,1)` of the same epoch both map to `m15-<h>-e`. The device refuses the second import ("already exists"), and the operator records a `register` row of refused/mismatch. That row measures our naming, not the device's policy judgement, and it pollutes the Q5 per-member registration data. This is a regression: the old files `coldcard-e-s.txt` gave unique names.
- **Why the live check passed:** the device test used the name `m15-q4-e1s0`, which has no dot, so it never exercised `jname`.
- **Fix:**
  - Give the Coldcard its own name without a dot. For example, `m15-<h4>-e<e>s<s>` (the live-tested shape) for cc_name_for and the register file. Leave `jname` unchanged for Jade.
  - Assert in `cc_name_for` that the name has no `.` and is at most 30 characters (`MAX_NAME_LEN = 30`, tag-wallet.py:29). Apply the same check to `CC_WALLET`.
  - Change the selftest to assert that the file name, cut at the first `.`, equals `cc_name_for`, and that `cc_name_for 1 0 != cc_name_for 1 1` after that truncation.

## Important

### I1. With two Coldcards attached, the helper opens whichever one is first on the HID bus
- **Where:** cc_named_sign.py:35 `ColdcardDevice()` (no `sn`).
- **Source:** ckcc/client.py ~35-48 loops `hid.enumerate(COINKITE_VID, CKCC_PID)` and, when `sn` is None, breaks on the first device.
- **Scenario:** Mk5 A and Mk5 B are both plugged in (e.g. a hub), and SIGNERS includes both. For the device that is not first, the helper returns `RuntimeError: connected Coldcard is <other>, not <fp>`. That error does not contain "not found", so there is no hwi fallback, and the operator is dropped to the manual-file prompt. Pressing enter records `refused`.
- **Regression:** before this change, `hwi --fingerprint fp signtx` selected the right device among several, so the first member signed over USB. Now it does not.
- **Fix:** iterate `hid.enumerate(COINKITE_VID, CKCC_PID)` and open each with `ColdcardDevice(sn=info['serial_number'])`. Close any device whose fingerprint does not match, and error only when none matches.

### I2. The `CC_ENUM_CACHE` built at the first Coldcard signer is stale for Coldcards attached later in the same sign_send
- **Where:** run.sh:87-90 (`is_coldcard`), run.sh:358 (reset once per sign_send). Enumeration happens after each signer's `pause "sign on $fp"`, but only the first one fills the cache.
- **Scenario (proof, copy at `/scratch/m15-offline/rev-cc/proof/selftest.sh`, test `t_proof_stale_enum_cache`):**
  - Setup: an hwi stub whose first `enumerate` lists only `a0000000` and later calls list `a0000000` and `b0000000` (operator connects one device at a time). Then run `CC_NAME=m15-abcd-1.0 SIGNERS="a0000000 b0000000" sign_send spend`.
  - Result: `b0000000` is signed by plain `hwi` (results.tsv `$7 == "hwi"`), and the test asserting that bug passes.
  - On real hardware a later member then gets "spk mismatch" and a manual prompt. The route column says `hwi` with no hint that the named route was skipped because of a stale cache.
  - The same silent skip happens when `hwi enumerate` fails (`|| true` leaves an empty cache) or when a Coldcard is PIN-locked at enumerate time.
- **Combined with I1:** every multi-Coldcard sign_send loses the named route on at least one device, whether the devices are attached together (I1) or one at a time (I2).
- **Fix:** enumerate per Coldcard-candidate signer after its pause, i.e. drop the cache (`hwi --fingerprint` enumerates anyway), or re-enumerate on a miss. When the named route is skipped while `CC_NAME` is set, record why, e.g. `route="hwi ($fp not enumerated as a Coldcard)"`.

## Minor

- **M1. Test gap: the stage wiring and the helper's device-facing code are untested.** Mutations on copies in `/scratch/m15-offline/rev-cc/m-*` (runner `mut.sh`) left these at **53/53 passed**:
  - removing `CC_NAME=$(cc_name_for ...)` from stage_spend (`nospendname`), stage_migrate (`nomigname`) or heir_early (`noheirname`). Each of these disables the whole feature;
  - removing the `CC_ENUM_CACHE=` reset (`nocachereset`);
  - dropping the stxn name-length byte (`nolenbyte`), setting stxn flags to 1 (`flags1`), or disabling the fingerprint check (`nofpcheck`).

  These mutations were killed: `nofallback`, `routelabel` (2 tests), `notype`, `nocp`, `len33`. So 6 of the new tests can fail; `t_cc_name_for_member` and `t_sign_cc_without_name_uses_hwi` were not targeted.

  Fix: add a stage_spend test that checks the cc stub's `--name` argument. Add an offline helper test that injects a fake `hwilib.devices.ckcc.client.ColdcardDevice` through PYTHONPATH and asserts the exact stxn bytes and the fingerprint refusal.
- **M2. `CC_WALLET` gives every member the same name.** At run.sh:86/243 every member's file is copied to the same `$CC_WALLET.txt`, each overwriting the last. Only one wallet can carry that name on the device (unique-name assert), and every member then signs by that one name, giving spk mismatch for the others. A `/` in `CC_WALLET` makes `cp` die, and a `.` truncates as in C1. The variable is not in the README. Fix: document it as single-member only (heir/q13), and refuse it when MEMBERS has more than one entry or the value contains `.` or `/`.
- **M3. A `jname` die inside `$(cc_name_for ...)` does not stop the run** (run.sh:504, 524, 552). The die exits only the nested substitution, so `CC_NAME` becomes empty and signing silently takes plain hwi. It is unreachable at current lengths (`len(e)+len(s) <= 5`), but `set -e` does not cover it. Fix: compute `CC_NAME` in a plain `local n; n=$(cc_name_for ...)` assignment before the call.
- **M4. QR import names the wallet by its descriptor checksum.** tag-wallet.py ~1040 calls `maybe_enroll_xpub(config=data)` with no name, and `from_file` then uses `name = cs`. The pause text says "SD/QR ... the file name becomes the wallet name", but that is true only for SD. QR-registered wallets always take the not-found fallback. Fix: say "SD only" in the pause and README, or name QR-registered members by checksum.
- **M5. The name limit is 32 but the device can hold at most 30.** cc_named_sign.py:28 allows 32 (the stxn limit), but import enforces `MAX_NAME_LEN = 30` (tag-wallet.py:29, 523). A 31-32 character name passes the helper yet can never exist on the device. This is cosmetic once C1 asserts 30 in run.sh.
- **M6. A missing or broken `CC_PY` regresses the first member.** If `CC_PY` is missing or lacks hwilib, the output has no "not found", so there is no fallback to hwi, even for the first member that hwi would have signed. The failure is visible (the why shows the python error), but it costs a manual round. Fix: fall back to hwi on an empty or non-JSON output too, and label the route.
- **M7. A heir_card re-run reuses the same wallet name** (`cc_name_for 0 0` in case `heir`). That name belongs to a new wallet with a different `after(L)`. The device refuses the import until the old wallet is deleted; if the operator keeps the old one, named signing hits spk mismatch (an error, not a wrong signature). Fix: fold L, or a short policy hash, into the heir name, or document the deletion in the README.
- **M8. The README does not document the new route.** `CC_PY`, `CC_WALLET`, the `cc-named:` route column value and the `.cc.err` file are absent (grep of README.md: none).

## Nit

- **N1.** `--list` returns `{"wallets": "<JSON string>"}`: `asci` decodes to `str`, so the value is not the list the docstring shows. Use `json.loads` on it.
- **N2.** The helper skips HWI's `check_mitm()`. That is acceptable on a private signet, but it should be noted.
- **N3.** No `convert_to_v0()` is done before upload, unlike HWI. Core emits v0 today.
- **N4.** `test("not found")` could be tightened to `test("Miniscript wallet not found")`.
- **N5.** `t_cc_named_sign_py_checks_input_offline` returns 0 on "skip", so a skip is counted as ok in 53/53.
- **N6.** The output can include a progress line on stderr only; that is fine. The polling loop has no overall timeout, the same as HWI.

## Proof artifacts (outside the repo)
- `/scratch/m15-offline/rev-cc/base`: a copy of signet-rehearsal at 246598b (53/53 passed).
- `/scratch/m15-offline/rev-cc/mut.sh`, `m-*`: the mutation runs listed in M1.
- `/scratch/m15-offline/rev-cc/proof/selftest.sh` `t_proof_stale_enum_cache`: the I2 reproduction.
