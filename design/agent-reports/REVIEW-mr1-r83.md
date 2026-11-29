# REVIEW mr1 r83: re-check of the r82 fold

**0 Critical / 0 Important / 0 Minor / 0 Nit**

Scope: uncommitted diff to `design/SPEC_refugium_mr1.md` (status entry, §7 closing checklist, §7 `address`, §7a, §9 Q4), against REVIEW-mr1-r82.md (M1, N1-N4). Firmware facts were verified at r82 (psbt.py l.1153-1178, wallet.py, usb.py); the fixes change no cited range, so none was re-fetched.

## r82 findings

- **M1 fixed.** Status entry now reads "a later input of another member with the same keys is refused ("spk mismatch") unless its script equals the chosen wallet's, even when the wallet is named, and one with other keys is left unsigned, so **a spend gathering several members' UTXOs takes one PSBT per member**". This agrees with the device run in the same entry (the `<2;3>` member with equal script signed) and with psbt.py (unmatched origins leave the input unsigned). Grammar parses. §9 Q4 and §7a state only the rule, as r82 said needed no change.
- **N1 fixed.** Header "reviewed at r81 to r83" matches the spec's "to" for three or more rounds; the r83 report is cited without counts, as expected.
- **N2 fixed.** "at the first input that matches a registered wallet" (status entry).
- **N3 fixed.** Checklist: "> Sign PSBT, then load the PSBT from microSD, Virtual Disk, NFC or QR)" and "if it refuses ('spk mismatch') or shows another member's name"; single quotes inside the double-quoted line.
- **N4 fixed.** §7a: "and signs for one wallet per PSBT, so the rehearsal signs ...".

## Consistency

Status entry, §7 checklist Coldcard line, §7a and §9 Q4 agree on the trigger (no wallet menu, no USB name), the routes (wallet menu with microSD/Virtual Disk/NFC/QR, or USB `stxn` name; HWI 3.2.0 sends none), the one-PSBT-per-member rule, and the line ranges cited. The checklist order (Jade, Coldcard, §7a) matches Build impact (1). No new grammar or accuracy error found.
