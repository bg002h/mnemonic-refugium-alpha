# M15 device results

## Mk5 A (bacon x24), 2026-10-03

- USB: d13e:cc10, hwi enumerate fingerprint 9a6a2580 (bacon), unlocked.
- Firmware (USB version query): 5.5.0, build 2026-03-05, bootloader 3.3.0, mk5.
- xpub m/499'/1'/0' (signet) = tpubDCGUF2Kjffqe8cLgbQqddjF1zHSePF8Pw7D2QaALsZ1jYB1Z1o1DVwkuQeYKw1zMPVhGKkFCVBZ3rNASDRrXDGui2oHrowqtMiEVcfXUWah
  (equals sw-hwi's bacon key at that path).
- Import file: owner-heir member (0,0), bacon @0 from the device, zebra @1 from sw-hwi,
  /scratch/m15-sw/device-a-5.5.0/main/reg/coldcard-0-0.txt, copied to the Coldcard
  virtual disk as m15-owner-heir-0-0.txt (verified byte-equal).

- 06:49 UTC: flashed 2026-08-31T1606-v6.6.1X-mk-coldcard.dfu (SHA-256 43561b2c...219f2c,
  matches Coinkite's signed signatures.txt) via the virtual disk. After: USB version
  6.6.1X build 2026-08-31, bootloader 3.3.0; hwi model coldcard_edge; fingerprint
  9a6a2580; xpub m/499'/1'/0' unchanged. Import file re-copied (the virtual disk is
  reset on reconnect/reboot).

| step | firmware | result | device message (verbatim) |
|---|---|---|---|
| import owner-heir (0,0) miniscript descriptor (Settings > Multisig Wallets > Import from File, virtual disk) | 5.5.0 (build 2026-03-05), file m15-owner-heir-0-0.txt, descriptor #v8kmgyu2 | refused: PASS as expected refusal (not EDGE) | "unsupported descriptor" (owner's paraphrase, 2026-10-03 06:41 UTC) |
| import owner-heir (0,0) miniscript descriptor #v8kmgyu2 | 6.6.1X (EDGE), device in mainnet mode | refused: setup, not a firmware result (tpub keys vs mainnet mode) | "wrong chain" (owner report, 06:50 UTC) |
| same import after Advanced/Tools > Danger Zone > Testnet Mode > Testnet4 | 6.6.1X (EDGE), Testnet4 mode | ACCEPTED: registered; owner confirmed both keys on screen (9a6a2580/499h/1h/0h, 5d388376/499h/1h/1h) (Q5: per-member registration works) | import successful (owner report, 06:53 UTC) |

Q4: the <0;1> multipath pair was accepted in the EDGE import (member (0,0)).

Expected addresses for the registered owner-heir (0,0) wallet (Core deriveaddresses on
the descriptor = mr address = offline golden for (0,0) receive 0):
- receive 0 tb1qjg3sjrpejxnernuu4czz9evtmavkz2nnuakt3q5dkj43wldxq2ls7mhu2t
- receive 1 tb1qmh7d9yauuy25ah8tydrapnmr36rlluezvk9cn09sc69umv8ep02sl5gsst
- receive 2 tb1qt6fc4l30dz0f4m5wzk8lxkz5sh7u8dae9g2m3cug0gtnea72jvhqenp6wj
- change 0  tb1qw4w5rymfarhu9ghldr2ds6aaycg8gjeurrr8pck8fxg7f46684hqf70ref

| step | firmware | result | device |
|---|---|---|---|
| Address Explorer > <wallet> receive 0 (and 1, ...l5gsst, per owner) vs Core/mr | 6.6.1X Testnet4 | MATCH | owner saw tb1qjg3sjrpejxnernuu4czz...q2ls7mhu2t (06:56 UTC) |
| first device-signed spend, private signet: owner pk branch of owner-heir (0,0), PSBT via `hwi signtx` over USB, approved on device | 6.6.1X Testnet4 | ACCEPTED: 1 partial sig from 9a6a2580's key; finalized; txid e29ee7b82fb2fcbb2f853707b7f5cb9202da3eefa0a5837db6421f1fd5566f16 confirmed (0.0005 to m15-fund, 0.0004636 change to change 0) | approved on screen 2026-10-03 ~06:58 UTC |

## Mk5 B (zebra x24), 2026-10-03

- USB d13e:cc10; hwi enumerate model coldcard_edge, fingerprint 5d388376 (zebra), unlocked.
- Firmware (USB version query): 6.6.1X, build 2026-08-31, bootloader 3.3.0, mk5.
- xpub m/499'/1'/1' (signet) = tpubDC8xoM2wbG9TDUr9... equals sw-hwi's zebra key (full match).
- Device chain mode at 06:59 UTC: native master key prefix "xpub" -> Bitcoin (mainnet) mode;
  needs Testnet Mode -> Testnet4 before importing tpub descriptors.
- 07:01 UTC: Testnet4 mode confirmed (native prefix tpub); m15-owner-heir-0-0.txt (#v8kmgyu2) copied to its virtual disk, byte-checked.

| step | firmware | result | device message |
|---|---|---|---|
| import owner-heir (0,0) on Mk5 B (zebra = heir seat @1) | 6.6.1X Testnet4 | ACCEPTED: owner saw 9a6a2580 (first key) and 5d388376 (second key) | owner report 07:03 UTC |
| Address Explorer receive 0 vs Core/mr | 6.6.1X Testnet4 | MATCH: tb1qjg3sjrpejxne...wldxq2ls7mhu2t (same as Mk5 A) | owner report 07:03 UTC |

## Heir test, private signet (Mk5 B signs), 2026-10-03

- Card: owner-heir with after(175) (private tip 155), keys bacon @0 (device xpub), zebra @1
  (device xpub = sw-hwi), run.sh d24cac7 PRIV=1, WORK=/scratch/m15-sw/device-heir; watch-only
  import [true,true]; receive 0 tb1qhcg532yrn23upv4j7m9vpv8wleza0k8gqh58a820rv4ktcvq878sxfdxye
  (Core on the import file = mr). Import file #07fnv3qv copied to Mk5 B as m15-heir-after175.txt.

| step | result | note |
|---|---|---|
| import heir card on Mk5 B | pending | |
| import heir card on Mk5 B | ACCEPTED, same fingerprints; Address Explorer receive 0 tb1qhcg532yrn23upv4j...tcvq878sxfdxye (= Core/mr) | owner report 07:05 UTC |
| heir spend via `hwi signtx` (USB) on Mk5 B | REFUSED by device: "Coldcard Error: Input #0: spk mismatch" (calc 0020 9223090c... = the owner-heir after(1260000) wallet's address, psbt 0020 be1148a8... = heir card). Two registered wallets with identical keys and paths (<0;1>/*): USB signing picked the first. Test-setup artifact (the heir card deliberately reuses member (0,0)'s paths; mr create's --no-other-cards-on-these-paths guards against exactly this), and evidence for Q5. | 07:07 UTC |
| heir spend, signed on Mk5 B via Settings > Multisig/Miniscript > <after(175) wallet> > Sign PSBT (virtual disk; named-wallet route) | signed: 1 partial sig from zebra 02a5379c...; Core finalize complete | owner approved 07:08 UTC |
| broadcast at tip 156 (< L=175) | REFUSED: "error code: -26 error message: non-final" (as expected) | |
| mined to tip 175, rebroadcast the same tx | ACCEPTED: txid fce283fbe162bb5b1f457c2b5aab05a28a35b32b99e70077302095fa9b9e60da, locktime 175, 4 witness items (heir path), 1 conf; 0.0005 to m15-fund, 0.0004636 change | |

## Q4: multipath <M;N> beyond <0;1> (Mk5 B, 6.6.1X Testnet4), 2026-10-03

Source (tag 2026-08-31T1606-v6.6.1X, shared/desc_utils.py:170-215): <a;b> must be two
different non-hardened integers, one multipath per key, ranged; no order/consecutive rule;
no explicit maximum (BIP32 non-hardened < 2^31). wallet.py:352-364 matches a PSBT to a
wallet by key-origin prefixes only, not by <M;N>: prediction, USB signing of a member whose
keys are shared with an earlier-enrolled member picks the earlier one (spk mismatch) unless
the wallet is named.

mr's allocation on the classic owner-heir card: chain = 2(e*17+s): (0,1)<2;3>, (1,0)<34;35>,
last real member (7610,0)<258740;258741> (slots 15-16 are open slots).

Files (owner-heir keys bacon @0, zebra @1, device-form; Core-checksummed):
| file | pair | after | Core receive 0 | device import | Address Explorer 0 |
|---|---|---|---|---|---|
| m15-q4-e0s1.txt | <2;3> | 1260000 | tb1qyrlhchpatdzkwet733j75tuhj6gaecdc4e225k6sma3255p2g85sruc2ak | ACCEPTED | MATCH (owner report 07:18 UTC) |
| m15-q4-e1s0.txt | <34;35> | 1325536 | tb1q209pj9z9dmx2lpq2qm8va7v598yzx0cdsf5xhje9l5m3elwfr7cs067agf | ACCEPTED | MATCH (owner report 07:18 UTC) |
| m15-q4-e7610s0.txt | <258740;258741> | 499988960 | tb1qj87qeee607aclucfqeqp4ct443d0fjtx2ahsyd3nrhyp736au7cq9vqxxg | ACCEPTED | MATCH (owner report 07:18 UTC) |
| m15-q4-max.txt (synthetic) | <2147483646;2147483647> | 1260000 | tb1qrefaszn9r9xqjm8huvdrh50vk6tm2lj482x9g62p947eyrec5gzqm74kud | ACCEPTED | MATCH (owner report 07:18 UTC) |
| m15-q4-over.txt (synthetic) | <2147483648;2147483649> | 1260000 | Core refuses: "Key path value 2147483648 is out of range" | not copied (virtual disk went read-only) | |

Q4 verdict (Coldcard Mk5, 6.6.1X EDGE): <M;N> beyond <0;1> is accepted, up to the BIP32 non-hardened maximum <2147483646;2147483647>; addresses match Core and mr at every tested pair, including the last real member <258740;258741>. Past 2^31-1 is refused by Core and is invalid BIP32, not tested on device.
- Mk5 B now holds 6 registered miniscript wallets (owner-heir <0;1>, heir after(175), and the four Q4 pairs): a starting point for Q5 capacity checks.

## USB wallet-matching test (Mk5 B, 6.6.1X Testnet4, private signet), 2026-10-03 17:1x UTC

| PSBT input | registered wallets with these keys | USB `hwi signtx` result | why (source, tag 6.6.1X) |
|---|---|---|---|
| member (0,1) <2;3>, after(1260000), recv tb1qyrlhch...uc2ak | <0;1> owner-heir (first), <2;3>, <34;35>, ... | SIGNED (zebra sig 032a5919..., path /2/0) | psbt.py:1160-1169 find_match picks the FIRST wallet by key-origin prefixes (descriptor.py:198-216 xfp_paths has no <M;N>; wallet.py:352-364); wallet.py:419-425 derives that wallet at the input's /2/0 and compares spk. (0,0) and (0,1) have the same template and after() value, so the spk coincides: signed under the wrong wallet's name. |
| member (1,0) <34;35>, after(1325536), recv tb1q209pj9...67agf | same | REFUSED: "Coldcard Error: Input #0: spk mismatch / calc: 0020fd7ec28f9e6d88e3596302552d2b7675849dcef88ed15560cc8d1dea1005f661 / psbt: 002053ca1914456eccaf840a06cecef99429c8233f0d82686bcb25fd371cfdc91fb1" | calc = the FIRST wallet's template (owner-heir after(1260000)) derived at /34/0 (Core: tb1ql4lv9ru7...stam4yp, spk 0020fd7ec2...f661). Proves first-match by key origins only, then derivation at the input's own chain. |

Checks: (1) the <2;3> result came from `hwi signtx` itself (`"signed": true`); the virtual-disk
copy is extra. (2) The device's zebra signature equals sw-hwi's deterministic (RFC 6979)
signature over the same PSBT byte for byte, so it is valid for the <2;3> witness script.
(3) Correction to the earlier prediction: the matcher does NOT iterate until validation
passes and does NOT use <M;N>; it takes the first key-origin match (wallet.py:321-337,
352-364; descriptor.py:198-216) and then validates by deriving that wallet at the input's
path (wallet.py:366-387, 419-425). A later member signs only if its script equals the first
wallet's template at that path. (4) The after(175) heir card: same <0;1> chains and a
different after() value -> spk mismatch. Consistent.

Refugium consequence: on a Coldcard (6.6.1X) holding several members of one card, USB
signing works only for members whose script equals the first-enrolled member's (same
template and lock values); any member with a different lock (a later epoch, a shifted or
added wait, a pruned branch) fails with spk mismatch unless signed from the named wallet
(menu Sign PSBT, or USB stxn with the wallet name: usb.py:581-590; HWI 3.2.0 cannot).
Even when it signs, the device labels the transaction with the first wallet's name.
| member (1,0) <34;35> again, via cc_named_sign.py: USB 'stxn' WITH wallet name "m15-q4-e1s0" (usb.py:581-590) | same | SIGNED (approved on screen); zebra sig 029a8ca2..., byte-identical to sw-hwi's deterministic signature (valid); finalizepsbt incomplete only because the heir path needs after(1325536) | named USB route fixes the first-match problem |

## Bench session 2026-10-05 (Mk5 A, 6.6.1X Testnet4, build ac7faa4, Pr 499)

- cc_named_sign.py --list on Mk5 A (9a6a2580): {"wallets": ["m15-owner-heir-0-0"]} (a JSON list).
- Named USB signing (stxn with name "m15-owner-heir-0-0", 18 ASCII bytes): owner-heir (0,0) receive 1,
  private signet; approved on device; signed:true; finalized; broadcast; txid
  fb02656681a9d2df613aa0943a7970faf5ca2f5c09d65591bdb39dafbcdd2a30, 1 confirmation.
- Sweep (private signet, software signer bacon, to m15-fund tb1pkl22awsmw3...m2vvy): every UTXO in the
  card wallets m15-heir, m15-q13-{pruned,addwait (nSequence 3),twoseat}, m15-deva-priv,
  m15-devheir-priv, m15-q4e0s1-priv, m15-q4e1s0-priv and 3 of m15-main's swept and mined.
  Left: 2 UTXOs (0.001 each) at tb1qgpv6s4... and tb1qjarm55..., members of the FAKE-key test
  card (synthetic BIP32-test-vector xpubs, offline run 2026-10-03): no private key exists;
  unspendable by design; private chain only.
- Public signet: only m15-fund (plain BIP86 tr wallet, bacon m/86'/1'/0'; no card descriptors)
  holds coins: 4 UTXOs, 0.00181467 sBTC. Nothing to sweep; not spent.

## Q13 on Mk5 A (6.6.1X Testnet4, build ac7faa4 Pr 499, private signet), 2026-10-05

Keys: bacon /0h and /1h from Mk5 A (equal to sw-hwi), gas /2h and zebra /1h,/3h from sw-hwi.
Cards via run.sh PRIV=1, WORK=/scratch/m15-sw/q13dev; files named for cc_named_sign (no dot); Core = mr at index 0.
| file | case | member, pair | locks | index 0 | import | address |
|---|---|---|---|---|---|---|
| m15-04b0-e0s1.txt | pruned (keep off) | (0,1) <2;3> | none (wsh(pk)) | tb1qrm84ngk8y4qqkvad4z0k39qwh9t28n6lnnl5lcgyptxhp0grn63q3e5vwn | ACCEPTED (owner 03:06 UTC) | MATCH ...3e5vwn |
| m15-7581-e1s1.txt | added wait (add-wait:3, lock-up) | (1,1) <6;7> | older(3), after(1325536) | tb1q5rjnwjmvx0p4axe82hg6vdz83ehqwnmpk3mrgaq645q6kexm2cyq0wy644 | REFUSED: "Unknown operator '1),and_v'" miniscript.py:183 (owner report 03:06 UTC). Cause: Coldcard 6.6.1X has no 0/1 terminals (OPERATORS, miniscript.py:875-900); mr's add-wait form and_v(v:older(3),1) uses `1`. Equivalent andor(pk,older(3),...) is valid but a different script (tb1q64up628...u4x4): spec-level decision. | |
| m15-d5ce-e2s0.txt | two seats (2of3-heir, bacon @0+@1) | (2,0) <68;69> | after(1391072) | tb1q7us2m7anhhlcxpdr8yyytpw8zd9jkcxlcx87lwkha8ueedqug8us3f5z7h | ACCEPTED (owner 03:14 UTC) | MATCH |
- Owner decision 2026-10-05 03:11 UTC (via the project's decision card, "Fix the spec"): rewrite add-wait as
  andor(U,older(N),rest); never emit a bare 0/1 in any rewrite or preset; test outputs against Coldcard's
  operator list; warn on user-typed templates containing 0/1. Spec PR owned by the spec thread.
- Q13 spends on Mk5 A (private signet, cc_named_sign.py route, approved on device):
  - pruned m15-04b0-e0s1 (0,1): 1 signature (bacon), txid 1405b918e2c59ca5758a38370a15fcd9b49f807ad8534fe8965b85838497c148, 1 conf.
    Device showed a warning that the change output's path differs from the input's by branch (/3/0 vs /2/0): expected for the member's change chain.
  - two seats m15-d5ce-e2s0 (2,0): ONE signing pass added BOTH bacon signatures (/0h/68/0 and /1h/68/0; 2 partial sigs);
    2-of-3 complete; txid 76427643ecb57b917af41e12b0f1c61e8fdf3fd621207d619364850e33ff387b, 1 conf, 4 witness items.
  - added wait m15-7581-e1s1: not registrable (no 0/1 terminals); see the owner decision above.
- Added wait, sugared spelling: m15-7581-tv.txt (andor(pk,tv:older(3),...), device-form keys, same script) IMPORTED on Mk5 A;
  Address Explorer index 0 = tb1q5rjnwj...0wy644 = Core = mr (owner 03:57 UTC). The earlier refusal was the unsugared
  and_v(v:older(3),1) text from `--as policy` (run.sh coldcard_file), not the script.
- Added-wait spends on Mk5 A, signed by name m15-7581-tv (private signet, owner approved, no device warning beyond the usual):
  - receive 0 at 3 confirmations, nSequence 3: accepted; txid 0ac73bd53451f73ce729aae067e90d37aaa1603f58be4eb003a7c4ccf8234e7a, 1 conf.
  - control, receive 1 at 1 confirmation, nSequence 3: the device signed (it does not check confirmations); Core
    refused: "error code: -26 error message: non-BIP68-final". So older(3) is enforced by the chain. Not rebroadcast.
- Coldcard showed a relative-timelock (wait) warning on the added-wait signing (owner 03:59 UTC): expected for the older(3) path.
- Sweep before spec PR 39 (private signet, software signer bacon, to m15-fund), Q13 device cards:
  pruned 1dc9dd6924142442253a97b558826f7a3bff088f762fd537ae96c9297bd15296;
  two-seat 34bfff7603363384460224ba8f0fbdb4c563c6f00c9bb6009db9398f2a099500;
  added wait (2 UTXOs incl. the control coin, nSequence 3) first refused "-26 non-BIP68-final" at 1-2 confs,
  then after mining 2 blocks 862a43c85386c7a37baf029c08fe7688634f9a204d0b3ef57408b715b2ac0aa2. All three wallets now empty.

## Re-mint at purpose 270028 (build ae91c65, CI green; selftest 83/83), private signet, 2026-10-05

Keys m/270028'/1'/j' from sw-hwi (equal to the devices' keys at the same path). Files staged, not on devices:
| card (member) | file (wallet name) | pair | index 0 (Core = mr) |
|---|---|---|---|
| owner-heir (0,0) | owner-heir/reg/m15-94fc-e0s0.txt | <0;1> | tb1qpa9tgjmjwlauwrnny0c5g5am9xgxmcznk4pgyx5pav2gavml3tlstfsw2n |
| 2of3-heir (0,0) | 2of3-heir/reg/m15-cf65-e0s0.txt | <0;1> | tb1q0ydxqjrc4zmzmk50cqu3z9038auy3l3wkfhvghqdn0cvu3p45a5s6f2gj6 |
| Q13 pruned (0,1) | q13-pruned/reg/m15-04b0-e0s1.txt | <2;3> | tb1qcfa0tkq9re5puqnjnlfqwwngtqquvaahn980h782wgvfcxumeh9sn6hd2w |
| Q13 two seats (2,0) | q13-twoseat/reg/m15-d5ce-e2s0.txt | <68;69> | tb1qwwawcud4t7kx2055fehdwl9hvd9j26ugwwetwuvzmkuk2s66l3jqgdmr5r |
Note: the pruned and two-seat names equal the 499-era wallets already on Mk5 A (the name hashes only CASE).
Added-wait not re-minted (spec PR 39 pending).
- Re-staged with content-hashed names (branch m15-cc-name-hash, not pushed): owner-heir m15-dfa943-e0s0,
  2of3-heir m15-cb3a77-e0s0, Q13 pruned m15-c44813-e0s1, Q13 two seats m15-d9b678-e2s0 (same files and
  index-0 addresses as above; the 4-hex-named copies in reg/ are stale and must not be imported).
- 2026-10-05: m15-cc-name-hash rebased onto faf4959 (contains PR 39 build 076b2ef). Re-minted q13-addwait at 270028:
  remint-270028/q13-addwait/reg/m15-b2ee03-e1s1.txt, wsh(andor(pk,older(3),...)), idx0
  tb1qc8jtu382lt3a30j359tahtdus832xafvj2nvf4ujv0r7meak5d4qqquljf (Core = mr), no bare 0/1. The four other staged
  files regenerate byte-identical at that head.

## Re-minted 270028 cards on the devices, 2026-10-05/06 (6.6.1X Testnet4, private signet)

Files copied 23:55 UTC: Mk5 A (/run/media/bcg/COLDCARD, sn 2063305A3441) got all five; Mk5 B (COLDCARD1, sn 2061397F4833)
got all but q13-pruned (no zebra key). Byte-checked; Core deriveaddresses index 0 = the re-mint table above.
| wallet | card | Mk5 A import + Address Explorer 0 | Mk5 B import + Address Explorer 0 |
|---|---|---|---|
| m15-dfa943-e0s0 | owner-heir (0,0) | ACCEPTED, MATCH tb1qpa9t...tfsw2n (owner 23:59 UTC) | ACCEPTED, MATCH (owner 23:59 UTC) |
| m15-cb3a77-e0s0 | 2of3-heir (0,0) | ACCEPTED, MATCH (owner 00:01 UTC) | ACCEPTED, MATCH (owner 00:01 UTC) |
| m15-c44813-e0s1 | Q13 pruned (0,1) | ACCEPTED, MATCH (owner 00:02 UTC) | n/a |
| m15-d9b678-e2s0 | Q13 two seats (2,0) | ACCEPTED, MATCH (owner 00:05 UTC) | ACCEPTED, MATCH (owner 00:05 UTC) |
| m15-b2ee03-e1s1 | Q13 added wait (1,1) | ACCEPTED, MATCH (owner 00:05 UTC) | ACCEPTED, MATCH (owner 00:05 UTC) |
- USB delete (msdl, 6.6.1X usb.py:565-568; scratchpad cc_delete.py, one prompt at a time): first attempt 23:5x UTC unconfirmed (owner was importing), nothing deleted. 00:07-00:09 UTC: owner confirmed each prompt; Mk5 A deleted m15-owner-heir-0-0, m15-04b0-e0s1, m15-d5ce-e2s0, m15-7581-tv; Mk5 B deleted m15-owner-heir-0-0, m15-heir-after175, m15-q4-e0s1, m15-q4-e1s0, m15-q4-e7610s0, m15-q4-max. msls after: A = the five new wallets, B = dfa943, cb3a77, d9b678, b2ee03.

### Spends of the re-minted cards, signed by name on Mk5 A (cc_named_sign.py, USB stxn), 2026-10-06 ~00:48-00:5x UTC

Funding: one tx from m15-fund (private signet) c7c3037bbc835f6943dc21404761633450f3a47ea8bbc0a581f44af462591ee5,
0.001 to each card index-0 address (block 194). Watch-only wallets r270-<name>. Each spend: 0.0005 to m15-fund
tb1p9hvjfkmq07..., change to the card change index 0. Work dir /scratch/m15-sw/r270 (sign.sh, PSBTs, hex).
First run timed out unattended (owner away, nothing signed); rerun on owner "sign now" 00:47 UTC; owner approved each on screen.
| wallet | branch | signers | result | txid |
|---|---|---|---|---|
| m15-dfa943-e0s0 owner-heir (0,0) | owner pk | Mk5 A bacon (1 sig) | 2 witness items; confirmed block 197 | 4f2f6a56f932d2da11cbaffd5f72d00aaeb9449574d674d228a604f3740e4f91 |
| m15-cb3a77-e0s0 2of3-heir (0,0) | thresh 2-of-3 | Mk5 A bacon (1 sig) + sw-hwi flag 8c7e2500 | 4 witness items; block 197 | bcbcd117518c8a5ac77e7bb5b500d364ea081e9387f802eb09d29b61a44c0aeb |
| m15-c44813-e0s1 Q13 pruned (0,1) <2;3> | wsh(pk) | Mk5 A bacon (1 sig) | 2 witness items; block 197 | e64b4e7520f98ad9160c73fd98f1efe674aa6f9637902c35f2cad4beeed5b069 |
| m15-d9b678-e2s0 Q13 two seats (2,0) <68;69> | thresh 2-of-3 | Mk5 A, ONE pass, both bacon seats (2 sigs) | 4 witness items; block 197 | da5cf577625d03ac04ce9587b601b1aa91c726c3a68f9c9a44b313113d5da6ca |
| m15-b2ee03-e1s1 Q13 added wait (1,1) <6;7>, andor form | pk + older(3), nSequence 3, input 3 confs | Mk5 A bacon (1 sig) | 2 witness items; block 197 | cb9d98b9cc57ca7cf4c974003e59933962744c1e1ade291deb618cc588015289 |
- Mk5 B (zebra) signed nothing: zebra sits only on heir branches with after(>=1260000); private tip 197.
- Note: an old run.sh process (PID 1527574, "run.sh xpubs card register" in mnemonic-refugium-m15minors) has spun at 99% CPU since Oct 02; not touched.

### Public signet repeat (node /scratch/bitcoin-signet), 2026-10-06 00:53-01:3x UTC, owner-authorized ("go", 00:53 UTC)

Funding from m15-fund (public, 0.00181467 before): cd10db7177f018053ebd79d18c003efbf6b8234c502a43f36b92062f4e3ef499,
0.0003 to each card index-0, 4 sat/vB, confirmed block 325135. Spends: 0.00015 to m15-fund
tb1pjfjrc5tmphlw4k9slt8lmzegn4g0zkcp7xdvugjpdaxsjmqja79s2kpq5g, change to the card change 0, 4 sat/vB.
Signed by name on Mk5 A (owner approved each on screen, destination checked in full); work dir /scratch/m15-sw/r270pub.
| wallet | signers | txid |
|---|---|---|
| m15-dfa943-e0s0 owner-heir (0,0) | Mk5 A bacon | f90d56e8f91657304b193134f18058aac32a1ac3713a48fb6b4a0750a22dc0fd |
| m15-cb3a77-e0s0 2of3-heir (0,0) | Mk5 A bacon + sw-hwi flag | 235a7eacd5d5c7dedc9a9f1a0d7b52384c52dc10bbc5d2aa5b479d1fa602c82c |
| m15-c44813-e0s1 Q13 pruned | Mk5 A bacon | 8bada589d92b5cd141b09a62c897958706a9efd4f85aeb28f9866ce6940b5535 |
| m15-d9b678-e2s0 Q13 two seats | Mk5 A, one pass, 2 sigs | 735bd1a3f53c8cba6fbe16cc55b6c50c33db3b08eab24c5a5333de067f066ded |
| m15-b2ee03-e1s1 Q13 added wait, nSequence 3 | Mk5 A bacon | ecb434d012e35007ee2d22747f895428735e05ca6a05afdfc65c99077d0e188a |
- b2ee03: signed 00:57 UTC with the funding tx unconfirmed; testmempoolaccept "non-BIP68-final" at 0-2 confirmations;
  accepted and broadcast at tip 325137 (funding 3 confs). Owner also saved the signed PSBT to the Mk5 A virtual disk
  (recent-txn-part.psbt, copied to r270pub/vdisk; finalizes byte-identical to the broadcast tx).
- b2ee03 ecb434d0... confirmed in block 325139. All five public spends confirmed. m15-fund after: 0.00104699 sBTC; each card keeps ~0.00014 change at its change index 0 (public signet).

## Signer export test at m/Pr'/0'/k' (spec §3, TRACE m15_signet_signer_export_pr), 2026-10-06 ~03:05 UTC

hwi getxpub over USB (no device prompt), both Mk5 in Testnet4 mode (tpub prefix), compared with sw-hwi's
derivation from the public seeds: Mk5 A 9a6a2580 m/270028h/0h/0h and /1h MATCH; Mk5 B 5d388376
m/270028h/0h/0h and /1h MATCH.

## Q5 capacity on Mk5 B (6.6.1X Testnet4), 2026-10-06 03:01-03:2x UTC

Source (tag 2026-08-31T1606-v6.6.1X): no coded wallet-count limit; all of a seed's settings, wallets included,
are one AES-encrypted JSON file in /flash/settings (nvstore.py _write_slot: padded to >= 4 KiB, allowed to grow);
a failed save rolls the wallet back and raises WalletOutOfSpace ("No space left", wallet.py commit/confirm_import).
Test: 26 synthetic owner-heir members (bacon @0, zebra @1, after(1260000)), pairs <20;21> to <70;71>, names
m15-q5-01..26, ~375 bytes each as stored, USB-enrolled one at a time ('mins' with JSON {name, desc}; the owner
approved each on screen), msls checked after each. Start 4 wallets; result: all 26 enrolled, 30 wallets held,
no refusal, no slowdown seen. One CCBusyError on the second upload (device still finishing the first import);
retried. Files /scratch/m15-sw/q5 (list.tsv, enroll.py).

## Migrate on a device, private signet (§7a rehearsal), 2026-10-06 ~03:09 UTC

Owner-heir card (270028), sendall of member (0,0)'s change (4f2f6a56...:0, 46,122 sat) to member (1,0) receive 0
tb1qgjr2r2njerkc4lkss0ct9ssckvgqrjphavnffvq6456dq2zra0rs365yvs (mr address --epoch 1 --slot 0, chain 34,
deadline height 1,325,536), one output, no change, fee 278 sat. Signed by name m15-dfa943-e0s0 on Mk5 A
(cc_named_sign.py, owner approved), finalized, confirmed block 198:
txid 6828bda17f1134bd9dc2831051122d64bcedf82ba1357ec4688e940e32cd5a55.

## Taproot internal key on Mk5 A (owner-heir-tr, TRACE m15_signet_liana_key_label, Coldcard half), 2026-10-06 03:10-03:13 UTC

Card minted by run.sh (PRESET=owner-heir-tr, build ae91c65, keys bacon @0 / zebra @1 at 270028), WORK=/scratch/m15-sw/trcheck/oh-tr.
mr's policy: template tr(@0/<0;1>/*,{pk(@1/<0;1>/*),and_v(v:pk(@2/<0;1>/*),after(1260000))}), policy key @0 =
tpubD6NzVbkrYhZ4YtBZCXt9PC7qdYJasKhLMHcMXJkLvjdgdMNivH9MLa7CibAo88JaVtgjVVHwuQ3skdrZV1ExHG2PsF8wNvxmznHSaQE5DHN
(depth 0, pubkey 0250929b...3ac0 = BIP341 H, checked). Import file m15-61c23b-e0s0 (Core-checksummed), USB-enrolled
on Mk5 A, owner approved. Device import screen: "taproot P2TR tr(@0/**,{pk(@1/**),and_v(v:pk(@2/**),after(1260000))})"
(owner, 03:11 UTC); key details: "Provably unspendable internal key" heading on @0 (owner, 03:13 UTC; the device sets it
only when the key's pubkey equals H, desc_utils.py is_provably_unspendable). Receive 0 by USB msas =
tb1pwckdgdt5agnv4cvydrl9m6zuzqwntv923p64ejxxp4wjjy260lwqaykkjk = Core = mr; owner saw it on screen (03:12 UTC).
Jade half not run (owner dropped the Jade, 2026-10-06).
