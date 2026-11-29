# SPENDTEST-m15-signet — the §7a rehearsal on Brian's Coldcards

Run 2026-10-03 to 2026-10-06 on signet by the controller sessions at the
owner's bench (not an agent). Devices: two Coldcard Mk5, EDGE firmware
6.6.1X (build 2026-08-31, signed by Coinkite), Testnet4 mode. Mk5 A holds
seed bacon (`9a6a2580`), Mk5 B holds zebra (`5d388376`); the other seeds
of the partition (flag `8c7e2500`, gas `0586b1ce`) signed in software
(`sw-hwi`, Core `descriptorprocesspsbt`). Every seed is a public
single-word test seed. Core 31.1. Raw evidence, verbatim:
`M15-signet-RESULTS-device.md` and `M15-signet-RESULTS-run1.md` beside
this file. Answers the hardware half of spec §9 Q4, Q5 and Q13 that
`SPENDTEST-mr1.md` left open. **Jade was not rehearsed.**

## Final run: the five re-minted cards (purpose 270028)

Cards minted by build `ae91c65`/`076b2ef` (spec PR 39), registration
files named by content hash. Mk5 A registered all five, Mk5 B the four
that hold zebra (not Q13 pruned). Every Address Explorer index 0 matched
Core and `mr` on both devices (owner, 2026-10-05 23:59 to 00:05 UTC).
Each card was funded at index 0 and spent back to the fund wallet with
change to the card's change index 0, signed **by wallet name** on Mk5 A
(USB `stxn` with the name, `scripts/signet-rehearsal/cc_named_sign.py`),
the owner approving each on screen.

| card (member, pair) | wallet | signers | private signet (block 197) | public signet |
|---|---|---|---|---|
| owner-heir (0,0) `<0;1>` | m15-dfa943-e0s0 | Mk5 A | `4f2f6a56f932d2da11cbaffd5f72d00aaeb9449574d674d228a604f3740e4f91` | `f90d56e8f91657304b193134f18058aac32a1ac3713a48fb6b4a0750a22dc0fd` |
| 2of3-heir (0,0) `<0;1>` | m15-cb3a77-e0s0 | Mk5 A + flag (software) | `bcbcd117518c8a5ac77e7bb5b500d364ea081e9387f802eb09d29b61a44c0aeb` | `235a7eacd5d5c7dedc9a9f1a0d7b52384c52dc10bbc5d2aa5b479d1fa602c82c` |
| Q13 pruned (0,1) `<2;3>` | m15-c44813-e0s1 | Mk5 A | `e64b4e7520f98ad9160c73fd98f1efe674aa6f9637902c35f2cad4beeed5b069` | `8bada589d92b5cd141b09a62c897958706a9efd4f85aeb28f9866ce6940b5535` |
| Q13 two seats (2,0) `<68;69>` | m15-d9b678-e2s0 | Mk5 A, one pass, 2 sigs | `da5cf577625d03ac04ce9587b601b1aa91c726c3a68f9c9a44b313113d5da6ca` | `735bd1a3f53c8cba6fbe16cc55b6c50c33db3b08eab24c5a5333de067f066ded` |
| Q13 added wait (1,1) `<6;7>`, andor | m15-b2ee03-e1s1 | Mk5 A, nSequence 3 | `cb9d98b9cc57ca7cf4c974003e59933962744c1e1ade291deb618cc588015289` | `ecb434d012e35007ee2d22747f895428735e05ca6a05afdfc65c99077d0e188a` |

Funding: private `c7c3037bbc835f6943dc21404761633450f3a47ea8bbc0a581f44af462591ee5`
(block 194), public `cd10db7177f018053ebd79d18c003efbf6b8234c502a43f36b92062f4e3ef499`
(block 325135). Public spends 1-4 confirmed in 325135, the added wait in
325139. Each card's change (about 0.00014 sBTC) is left in place.

## Earlier runs (499-era keys, private signet unless noted)

| step | result | txid / evidence |
|---|---|---|
| owner-heir (0,0) owner spend, `hwi signtx`, Mk5 A | signed, confirmed | `e29ee7b82fb2fcbb2f853707b7f5cb9202da3eefa0a5837db6421f1fd5566f16` |
| heir card `after(175)`, Mk5 B by menu Sign PSBT | `-26 non-final` at tip 156, accepted at 175 | `fce283fbe162bb5b1f457c2b5aab05a28a35b32b99e70077302095fa9b9e60da` |
| owner-heir by name over USB, Mk5 A | signed, confirmed | `fb02656681a9d2df613aa0943a7970faf5ca2f5c09d65591bdb39dafbcdd2a30` |
| Q13 pruned `<2;3>`, Mk5 A by name | confirmed | `1405b918e2c59ca5758a38370a15fcd9b49f807ad8534fe8965b85838497c148` |
| Q13 two seats `<68;69>`, Mk5 A by name | both bacon sigs in one pass | `76427643ecb57b917af41e12b0f1c61e8fdf3fd621207d619364850e33ff387b` |
| Q13 added wait (sugared `tv:` spelling), 3 confs | accepted | `0ac73bd53451f73ce729aae067e90d37aaa1603f58be4eb003a7c4ccf8234e7a` |
| same, control at 1 conf | device signed; Core `-26 non-BIP68-final` | not broadcast |

## Findings

1. **`<M;N>` beyond `<0;1>` (Q4).** Mk5 B imported and showed matching
   Address Explorer addresses for `<2;3>`, `<34;35>`, `<258740;258741>`
   (the last real member of the classic card) and the synthetic maximum
   `<2147483646;2147483647>`. Past 2³¹−1 Core refuses; not tried on the
   device. Every member above spent from the device.
2. **Name-aware signing is required for members of one card.** Over USB
   without a name, the Coldcard takes the first registered wallet whose
   key origins match (6.6.1X `psbt.py` `find_match`, `wallet.py`
   352-364; `<M;N>` is not compared) and derives that wallet at the
   input's path: a member with a different template or lock fails "spk
   mismatch" (shown on `<34;35>`), and one with the same script signs
   under the wrong wallet's name (shown on `<2;3>`). Signing from the
   member's own wallet works: the menu's Sign PSBT, or USB `stxn` with
   the wallet name (`cc_named_sign.py`; HWI 3.2.0 cannot send it). The
   final run signed all ten spends this way. Spec §7's Coldcard
   checklist line (`m13a_create_print_coldcard_first_match`) says so.
3. **Per-member registration and capacity (Q5).** Each member is its own
   registration and imports cleanly. 6.6.1X has no coded wallet-count
   limit: all of a seed's settings, wallets included, are one encrypted
   JSON file in `/flash/settings` (`nvstore.py` `_write_slot`, at least
   4 KiB and allowed to grow); a failed save rolls back and shows "No
   space left" (`wallet.py` `WalletOutOfSpace`). On Mk5 B, 26 synthetic
   owner-heir members (pairs `<20;21>` to `<70;71>`, about 375 bytes each
   as stored) were USB-enrolled one at a time on top of 4: **30 wallets
   held, no refusal**. A real card registers only the members in use, so
   30 per seed is ample; the ceiling itself (flash space) was not sought.
4. **Bare `0`/`1` refused.** 6.6.1X has no `0`/`1` terminals
   (`miniscript.py` OPERATORS): the pre-PR-39 added wait
   `and_v(v:older(3),1)` was refused "Unknown operator '1),and_v'". The
   owner ruled the spec fix (2026-10-05 03:11 UTC, spec PR 39): added wait
   as `andor(U,older(N),rest)`, no bare 0/1 anywhere.
5. **The andor added wait signs, and `older()` is enforced by the
   chain.** The re-minted `wsh(andor(pk,older(3),…))` registered, matched
   addresses and signed with nSequence 3 (the device shows its relative
   timelock warning; it does not check confirmations). Core refused it as
   `non-BIP68-final` until the input had 3 confirmations, on both
   networks, then accepted it.
6. **Two seats of one seed on one device sign in one pass.** The two-seat
   member's bacon accounts `/0h` and `/1h` both signed in a single
   approval (2 partial signatures, 4 witness items).
7. **USB delete by name.** 6.6.1X `msdl` (`usb.py` 565-568) deletes a
   registered wallet by name over USB after an on-screen confirmation;
   10 stale wallets were removed this way. Useful for clearing superseded
   members.
8. Device change-path warning: on the pruned `<2;3>` spend the device
   noted that the change path's branch differs from the input's (`/3/0`
   vs `/2/0`); expected for a member's change chain.

## M15 close (2026-10-06)

- **Signer export at `m/Pr'/0'/k'`** (spec §3): both Mk5s' xpubs at
  `m/270028'/0'/0'` and `/1'` (USB, no prompt) equal the software
  derivation from the same seeds.
- **Migrate on a device** (§7a): owner-heir (0,0)'s change swept in full
  to member (1,0)'s receive 0 (`mr address --epoch 1`, chain 34), signed by
  name on Mk5 A, private signet block 198:
  `6828bda17f1134bd9dc2831051122d64bcedf82ba1357ec4688e940e32cd5a55`.
- **Taproot internal key** (§7a, the `-tr` presets): an owner-heir-tr card
  registered on Mk5 A by USB. mr's policy key @0, the `UNSPENDABLE(liana)`
  xpub `tpubD6NzVbkr…aQE5DHN`, has the BIP 341 point H as its key (checked);
  the device showed the template `tr(@0/**,{pk(@1/**),and_v(v:pk(@2/**),after(1260000))})`
  and listed @0 under "Provably unspendable internal key", which 6.6.1X
  prints only when the key equals H (`desc_utils.py`
  `is_provably_unspendable`). Receive 0 from the device over USB
  (`msas`) = Core = mr: `tb1pwckdgdt5…aykkjk`. Not spent.

## TRACE rows

- `m15_signet_q4_signers`: closed for Coldcard Mk5 EDGE 6.6.1X (findings
  1, 2). Jade not rehearsed.
- `m15_signet_q13_pruned_addwait_multiseat`: closed for Coldcard Mk5 EDGE
  6.6.1X (findings 4, 5, 6 and the final run).
- `m15_signet_q5_per_member_registration`: closed for Coldcard Mk5 EDGE
  6.6.1X (finding 3).
- `m15_signet_signer_export_pr`: closed (M15 close above).
- `m15_signet_rehearsal`: closed: receive, spends at members other than
  (0,0) on devices, the device migrate, key export at `m/270028'/1'/k'`
  from the devices (equal to the keys the cards were minted with).
- `m15_signet_liana_key_label`: closed for the Coldcard half; the Jade
  half (16 registrations) moves to FOLLOWUPS `mr-m15-jade-rehearsal`
  (owner dropped the Jade from M15, 2026-10-06).

Not covered: Jade, taproot spends, the heir path of the 270028 cards
(their `after()` heights are out of reach on signet), more than one
migrate, time-based `after()`, other coordinators.
