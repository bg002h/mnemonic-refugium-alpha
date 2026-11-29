# REVIEW mr1 r82: re-check of the r81 fold (Coldcard first-match device finding)

**0 Critical / 0 Important / 1 Minor / 4 Nit**

Scope: the uncommitted diff to `design/SPEC_refugium_mr1.md` (status entry
"Device finding: a Coldcard signs as the first matching wallet", §7 closing
checklist, §7 `address`, §7a "Rehearse before mainnet", §9 Q4). External facts
re-fetched from Coldcard firmware at tag `2026-08-31T1606-v6.6.1X`
(`shared/psbt.py`, `wallet.py`, `usb.py`, `auth.py`, `actions.py`, `flow.py`,
raw.githubusercontent.com) and from the `hwi-3.2.0` wheel (PyPI).

## Source re-verification (all cited ranges correct)

- psbt.py l.1153-1178: `if psbt.active_miniscript:` (l.1153) -> unmatched
  origins leave the input unsigned (`self.sp_idxs = None`); else
  `find_match(xfp_paths, self.af, M, N)` (l.1163), stored as
  `psbt.active_miniscript = wal` (l.1169), then `validate_script_pubkey`
  raising `FatalPSBTIssue('Input #%d: %s')` (l.1172-1178). Correct.
- wallet.py: `MAX_NAME_LEN = 30` at l.29; `find_match` l.321-338;
  `matching_subpaths` l.352-364 (key count, then `[fp/path]` prefixes);
  `derive_desc` l.415-418 and `validate_script_pubkey` l.420-425 ("spk
  mismatch"). Correct.
- usb.py l.581-611: `stxn` with optional name, `1 <= name_len <= 32`, ascii,
  `get_miniscript_by_name` (exact match) at l.600-604, `sign_transaction(...,
  miniscript_wallet=w)` at l.611. Correct.
- Ready To Sign: top-level `MenuItem('Ready To Sign', f=ready2sign)` (flow.py
  l.485 NormalSystem, l.565 HobbledTopMenu) -> `_ready2sign(...,
  miniscript_wallet=None)` (actions.py l.1983) offering SD / Virtual Disk /
  NFC / QR, -> `sign_psbt_file`, which sets `self.psbt.active_miniscript =
  self.miniscript_wallet` (auth.py l.411), i.e. None, so `find_match` runs.
  The wallet menu's `Sign PSBT` (wallet.py l.1080) calls `_ready2sign(probe=
  False, miniscript_wallet=item.arg)` (l.1068-1070) and passes the wallet to
  NFC and QR too. Screen line `"Wallet: " + active_miniscript.name` at
  auth.py l.493. The Ready To Sign route claim is correct.
- One wallet per PSBT: correct in substance (chosen once, kept; a named wallet
  is fixed from the start), but see M1 for an overstatement.
- HWI 3.2.0 `hwilib/devices/ckcc/protocol.py` l.94-98 packs
  `'<4sII32s', b'stxn', length, flags, file_sha`, 40 bytes, no name;
  `coldcard.py` l.190 sends it. "HWI 3.2.0 sends no name" is correct.

## r81 findings, one by one

- **I1 (over USB too narrow): fixed.** Status entry: "unless it is started
  from a wallet's own menu or given a wallet name over USB ... This holds for
  the top-level Ready To Sign route (microSD, Virtual Disk, NFC, QR) as for
  plain USB." Checklist, §7a and §9 Q4 all drop "over USB" for the
  "unless started from a wallet's menu or given its name over USB" form.
- **I2 (one member per PSBT): fixed**, in the status entry (bold), §7a, §9
  Q4 and the checklist ("one member per PSBT"). One wording overstatement,
  M1 below.
- **I3 (checklist: lock -> script, observable signs): fixed.** The checklist
  no longer says "lock"; it gives the menu route with the PSBT channels, the
  USB-name route, and the observable triggers ("refuses with spk mismatch or
  shows another member's name"). Phrasing Nit in N3.
- **M1 (dangling pointer, personal name): fixed.** Reviews now sit in the
  header parenthetical; "sent with the operator's approval". The r82 slot
  without counts is as expected. Header connective Nit in N1.
- **M2 (psbt.py call site): fixed** in the status entry and §9 Q4
  (l.1153-1178), with "chosen once per PSBT, at its first miniscript input,
  and kept" (precision Nit in N2).
- **M3 (menu route takes no USB PSBT): fixed** ("the PSBT read from microSD,
  Virtual Disk, NFC or QR" in the status entry; "the PSBT on microSD, ..." in
  the checklist).
- **M4 (30-char stored name): fixed**: "the wallet name, exactly as the
  Coldcard shows it, ... a stored name is at most 30 characters,
  `MAX_NAME_LEN`, l.29 of `wallet.py`".
- **N1 (line ranges): fixed**: l.321-338, l.415-425, usb.py l.581-611.
- **N2: fixed**: "plays no part in the choice".
- **N3: fixed**: "another epoch".
- **N4: fixed**: "A wallet of another card at the same seat paths could be
  picked too; §4's collision refusal makes that rare."
- **N5: fixed, acceptably**: "Folded with it, the E49 build's review Nit on
  §7 `address`: 'or to a card on which none of <keys> fills a seat', which
  reads right for one key or several." The §7 `address` hunk changes exactly
  that phrase.

## Minor

**M1. "a later input of another member with the same keys is refused" is
too broad: the device run itself shows a same-key member that is accepted.**
Quote (status entry): "The wallet is chosen once per PSBT, at its first
miniscript input, and kept: a later input of another member with the same
keys is refused ("spk mismatch") even when the wallet is named". A later
input of the `<2;3>` member, whose script at its path equals the chosen
`<0;1>` wallet's derivation at branch 2 (the case the same entry reports as
signing), passes `validate_script_pubkey` (wallet.py l.420-425) and is
signed. Only a same-key member whose script differs is refused. (The wording
came from r81's own proposed fix; the error is the reviewer's.) The advice,
"one PSBT per member", stays correct as the simple safe rule.
Fix: "a later input of another member with the same keys is refused ('spk
mismatch') unless its script equals the chosen wallet's, even when the wallet
is named, and one with other keys is left unsigned, so **a spend gathering
several members' UTXOs takes one PSBT per member**". §9 Q4 ("the wallet is
fixed per PSBT, so several members' UTXOs take one PSBT per member") and §7a
state the rule only, so they need no change.

## Nit

**N1. Header connective.** "reviewed at r81 to r82": the spec uses "and" for
two rounds ("reviewed at r79 and r80", "r53 and r54", "r63 and r64") and "to"
for three or more ("r65 to r67", "r68 to r76"). Fix: "reviewed at r81 and
r82" (or keep "to" if a third round is expected).

**N2. "at its first miniscript input"** is exactly "at the first input whose
key origins match a registered wallet": an earlier miniscript input that
matches no wallet is left unsigned and does not fix the choice (psbt.py
l.1163-1167). Fix (optional): "at the first input that matches a registered
wallet".

**N3. Checklist line phrasing.** Quote: "... > Sign PSBT, the PSBT on
microSD, Virtual Disk, NFC or QR) ... if it refuses with spk mismatch or shows
another member's name, sign that way". "the PSBT on microSD" reads as a fifth
menu item, and the device text is unmarked. Fix: "... > Sign PSBT, then load
the PSBT from microSD, Virtual Disk, NFC or QR) ... if it refuses ('spk
mismatch') or shows another member's name, sign that way". (Single quotes,
since the line is itself in double quotes.)

**N4. §7a fragment.** Quote: "a Coldcard signs as the first registered wallet
whose key origins match unless started from a wallet's menu or given its name
over USB, and one wallet per PSBT, so the rehearsal signs ...". "and one
wallet per PSBT" has no verb. Fix: "..., and signs for one wallet per PSBT,
so ...".

## Consistency checks passed

- Status entry, checklist, §7a and §9 Q4 agree on the trigger (no wallet
  menu, no USB name), the routes (wallet menu with SD/VDisk/NFC/QR, or USB
  `stxn` name), and the one-PSBT-per-member rule.
- The checklist order (Jade line, Coldcard line, §7a migrate-on-spend)
  matches Build impact (1).
- §9 Q4 "Still open: no other device run is recorded" remains consistent
  with the new Coldcard paragraph.
- The `<0;1>`, `<2;3>`, `<34;35>` use sites remain k = 0, 1, 17 of
  `<2k;2k+1>`.
- No new error introduced by the §7 `address` wording change; it matches
  what the status entry quotes.
