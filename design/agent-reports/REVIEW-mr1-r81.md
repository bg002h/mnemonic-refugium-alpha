# REVIEW mr1 r81: Coldcard first-match device finding + §7 `address` Nit

**0 Critical / 3 Important / 4 Minor / 5 Nit**

Scope: the uncommitted diff to `design/SPEC_refugium_mr1.md` (status entry
"Device finding: Coldcard USB signing picks the first matching wallet", §7
closing checklist, §7 `address` wording, §7a "Rehearse before mainnet", §9 Q4).
External facts were checked against Coldcard firmware at tag
`2026-08-31T1606-v6.6.1X` (`shared/wallet.py`, `psbt.py`, `usb.py`, `auth.py`,
`actions.py`, `flow.py`, `desc_utils.py`, `descriptor.py`, `miniscript.py`,
fetched from raw.githubusercontent.com) and against the `hwi-3.2.0` wheel from
PyPI.

## What was verified as correct

- `find_match` (wallet.py l.321-338) iterates `iter_wallets()` (l.243), which
  walks the stored `settings['miniscript']` list in storage order, so "first
  registered" is right (strictly: first among those still stored; `commit`
  appends new ones). It filters only by `addr_fmt` and, when given, M/N, then
  returns the first wallet whose `matching_subpaths` is true.
- `matching_subpaths` (l.352-364): equal key count (`len(xfp_paths) !=
  len(my_xfp_paths)` returns False), then each of the wallet's `[fp/path]`
  origins must be a prefix of some input derivation. Only origins are
  compared; the `<M;N>` pair is not looked at. A removed branch that keeps
  every key keeps the key count (miniscript.py `keys` l.125-132 lists each key;
  miniscript forbids repeated keys), so "a removed branch keeping every key"
  does match the first wallet and is correctly listed.
- Derivation: `derive_desc` (l.415-418) via `subderivation_indexes`
  (l.366-391) takes `(branch, idx)` from the input path's suffix; with one
  branch for all keys, `KeyDerivationInfo.der_index` (desc_utils.py l.233-252)
  returns the integer branch as is, so the `<0;1>` wallet is derived at
  branch 2 or 34. That explains both observations (the `<2;3>` member with the
  same lock produces the same script; the `<34;35>` one with a different
  `after()` does not).
- The script check is `validate_script_pubkey`, wallet.py l.420-425 (assert
  text "spk mismatch"). psbt.py l.1163 calls `find_match(xfp_paths, self.af,
  M, N)` when no wallet is active and stores it as `psbt.active_miniscript`
  (l.1169), then validates (l.1172-1178), raising `FatalPSBTIssue('Input
  #%d: %s')`, which matches "Failure Input #0: spk mismatch" (auth.py
  `failure`, title 'Failure', l.111). The signing screen prints `"Wallet: " +
  active_miniscript.name` (auth.py l.491-493), which matches "showed the first
  wallet's name". For a miniscript witness script `disassemble_multisig_mn`
  yields no M/N, so the M/N filter does not apply.
- USB `stxn` (usb.py l.581-611): an optional name after the 40-byte header,
  `1 <= name_len <= 32`, decoded `ascii` (l.585-593); it is looked up with
  `get_miniscript_by_name` (l.132-139, exact name match, else
  `err_Miniscript wallet not found`) at l.600-604 and passed as
  `miniscript_wallet=w` to `sign_transaction` (l.610-611), which sets
  `psbt.active_miniscript` (auth.py l.411) so `find_match` is skipped. So a
  name over USB does select the wallet.
- Menu path: `SettingsMenu` holds `NonDefaultMenuItem('Multisig/Miniscript',
  ...)` (flow.py l.184-189); each wallet's submenu holds `MenuItem('Sign
  PSBT', f=miniscript_sign_psbt, arg=msc)` (wallet.py l.1080), which calls
  `_ready2sign(probe=False, miniscript_wallet=...)`. "Settings >
  Multisig/Miniscript > <wallet> > Sign PSBT" is right.
- HWI 3.2.0: `hwilib/devices/ckcc/protocol.py` l.94-98
  `sign_transaction(length, file_sha, finalize=False, flags=0x0)` packs
  `'<4sII32s', b'stxn', length, flags, file_sha`: 40 bytes, no name. Claim
  correct.
- §7 `address` wording: "or to a card on which none of <keys> fills a seat"
  reads correctly for one or several keys. It is the strict reading (a card
  where some, not all, of the keys sit could also keep the path from
  spending), which is the safe side for user-facing advice; no change needed.

## Important

**I1. "Over USB" is too narrow: every signing route not started from the
wallet's own menu picks the first match, the air-gapped ones included.**
Quotes: status entry "Over USB, a Coldcard signing a miniscript PSBT uses the
**first registered wallet whose key origins match**"; checklist "a Coldcard
signs over USB as the first registered wallet with the same keys"; §7a "a
Coldcard signs over USB as the first registered wallet whose key origins
match"; §9 Q4 "signs over USB as the first registered wallet".
Source: the top-level "Ready To Sign" item (flow.py l.485/565) calls
`_ready2sign` with `miniscript_wallet=None` (actions.py l.1983), which reads
the PSBT from microSD, Virtual Disk, NFC or QR (l.1997-2043), and
`sign_psbt_file(..., miniscript_wallet=None)` (auth.py l.1118-1198) reaches the
same `psbt.active_miniscript = self.miniscript_wallet` (None, l.411) and the
same `find_match` at psbt.py l.1163. Only the wallet menu's Sign PSBT (or a
USB name) chooses the wallet. The spec stresses air-gapped use (§7a "the
channel the owner will use (air-gapped, if that is how the device is used)"),
so an SD-card user would read the line as not applying to them.
Fix: replace "over USB" with "unless told which wallet" or similar, e.g.
status: "A Coldcard signing a miniscript PSBT, over USB or from Ready To Sign
(microSD, Virtual Disk, NFC, QR), uses the first registered wallet ...
(psbt.py l.1153-1178); only a wallet's own Sign PSBT menu, or a USB `stxn`
carrying the wallet's name, chooses the wallet". Mirror in the checklist, §7a
and §9 Q4.

**I2. One member per PSBT on a Coldcard: a PSBT mixing inputs of two members
with the same keys fails even when the wallet is named.**
Source: the wallet is chosen once per PSBT and kept (psbt.py l.1153-1169): a
later input whose origins match is validated against that wallet (l.1172-1178)
and raises `FatalPSBTIssue` on "spk mismatch"; a later input whose origins do
not match is silently left unsigned (`self.sp_idxs = None`, l.1155-1157). The
wallet menu and `stxn` name fix the wallet too, so they do not help. The spec
does contemplate multi-member spends: §7a (l.~11033) "one transaction carries
only inputs whose `after()` paths share it", and a lost-device or retirement
sweep (§7 `address` "§7a's recipe moves every fund off it") may gather many
members. Migrate-on-spend itself ("this member's other UTXOs") is
single-member and safe.
Fix: add to the status entry, §7a and §9 Q4: "it signs one wallet per PSBT,
so a spend gathering UTXOs of several members needs one PSBT per member (an
input of another member with the same keys is refused, 'spk mismatch'; one
with other keys is left unsigned)", and fold "one member per PSBT" into the
checklist line (see I3).

**I3. The checklist line says "lock" where the cause is "script", and it gives
the user no way to tell which members it covers.**
Quote: "a Coldcard signs over USB as the first registered wallet with the same
keys, so sign a member whose lock differs from that wallet's from the member's
own wallet menu (Sign PSBT) or with a host that sends the wallet name".
The status entry and §7a say "script" and list "a removed branch keeping every
key" among the cases; a pruned row can have the same locks and a different
script, so "lock" understates it. A user also does not know which wallet the
device picks (storage order, changed by deletes). The device's signs are
observable: a refusal "spk mismatch", or a Wallet name on the screen that is
not the member being spent (and the `<2;3>` case, signing under another
member's name, should be stated as expected so the screen check is not read as
an attack or a fault).
Fix (proposed text): "a Coldcard signs as the first registered wallet with
the same keys unless you start from the member's own wallet (Settings >
Multisig/Miniscript > <wallet> > Sign PSBT, the PSBT on microSD, Virtual Disk,
NFC or QR) or a host sends that wallet's name over USB; if it refuses ('spk
mismatch') or names another member, sign that way; one member per PSBT".

## Minor

**M1. The status entry's review pointer dangles, and it names a person where
the spec says "operator".** Quotes: "review reports below" (nothing below
lists them; the next paragraph is the design preamble) and "sent with Brian's
approval". Earlier entries put the reviews in the header parenthetical
("reviewed at r79 and r80 ... `design/agent-reports/REVIEW-mr1-r79.md`: 0
Critical / ..."), and the spec calls the owner "the operator" or "owner"
throughout ("Decisions are the operator's unless marked *default*").
Fix: header "**Device finding: Coldcard first-match signing, reviewed at
r81** (2026-10-03; `design/agent-reports/REVIEW-mr1-r81.md`: <counts>, <folded>;
found by the M15 signet rehearsal ..., sent with the operator's approval;
...)".

**M2. The selection call site is not cited.** The claim rests on psbt.py
choosing via `find_match` and keeping that choice; the entry cites only
wallet.py. Fix: add "`shared/psbt.py` l.1153-1178 (the wallet is chosen at the
first miniscript input and kept for the rest)" to the status entry and §9 Q4.

**M3. The wallet menu's Sign PSBT does not take the PSBT over USB.** It calls
`_ready2sign(probe=False, miniscript_wallet=...)` (wallet.py l.1068-1070),
which offers microSD, Virtual Disk, NFC or QR import (actions.py
l.2005-2043). Quotes: status "signed from that wallet's own menu"; §9 Q4
"signed from its wallet's menu"; checklist "from the member's own wallet menu
(Sign PSBT)". A USB-host user should be told the PSBT has to go by file, NFC
or QR. Fix: add "(the PSBT by microSD, Virtual Disk, NFC or QR)" once in the
status entry and in the checklist line.

**M4. The name a host sends must be the Coldcard's stored name, which is at
most 30 characters.** Quote: "a name of 1 to 32 ASCII characters". `stxn`
accepts 1-32 (usb.py l.589), but stored names are capped at `MAX_NAME_LEN =
30` (wallet.py l.29; asserted on import at l.523; truncated at l.1384, and
de-duplicated with a suffix at l.1450-1460 on migration), and
`get_miniscript_by_name` needs an exact match. A rehearsal script that sends
the coordinator's or `mr`'s name may get "Miniscript wallet not found". Fix:
"the wallet's name exactly as the Coldcard stores and shows it (at most 30
characters; `stxn` takes 1 to 32 ASCII)".

## Nit

**N1. Line ranges.** `find_match` is l.321-338 (l.338 is its `return None`),
not "l.321-337". "l.419-425": l.419 is blank; the check is l.420-425, and the
derivation the sentence also cites is l.415-418 (say "l.415-425"). "usb.py
l.581-590" covers the parsing only up to `name = str(...)`; the lookup and
hand-off are l.600-611 (say "l.581-611").

**N2. "so a member's `<M;N>` pair plays no part"** is exact for selection. In
derivation it also plays no part when all of a member's keys share one pair
(`der_index` returns the integer branch, desc_utils.py l.233-252), as mr's
members do. If keys took different branches, `der_index` would check the
branch against the wallet's pair and fail. Fix: "plays no part in the choice".

**N3. "(a later epoch, ...)"**: an earlier epoch registered later is in the
same position. Fix: "another epoch".

**N4. Other cards.** "a Coldcard holding several members of one card" is the
usual case, but `find_match` takes any wallet with the same origins and key
count, including another card's member at the same seat paths. §4's collision
refusal makes this rare, and the checklist's "with the same keys" already
covers it. Optional fix in the status entry: "several members of one card (or
any wallets with the same key origins)".

**N5. "With it, the E49 build Nit in §7 `address`"** is hard to parse (E49's
(e) already changed this sentence; this is a later Nit on the same line).
Fix: "Also folded: a build Nit on E49 (e)'s line in §7 `address`, now 'or to a
card on which none of <keys> fills a seat', which reads right for one key or
several."

## Consistency checks passed

- The checklist order (Jade line, then Coldcard line, then §7a's
  migrate-on-spend) matches Build impact (1), "after the Jade line".
- §9 Q4 "Still open: no other device run is recorded" is amended consistently
  with the new device paragraph; §7a's gate wording is unchanged.
- "Keys a slot drops": a member that drops a key has a different key count,
  so it does not match the first wallet and finds its own registration. The
  entry's list of affected members (same keys, other script) is consistent
  with that.
- The `<0;1>`, `<2;3>` and `<34;35>` use sites are k = 0, 1 and 17 of the
  `<2k;2k+1>` scheme Q4 already states.
