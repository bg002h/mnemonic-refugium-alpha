# REVIEW-mr1-r26: adversarial review of the stress-2 fold (I2-I12)

Target: `design/SPEC_refugium_mr1.md` at d2faa14 ("Fold stress test round 2 findings I2-I12"), diff against 21ea850.
Scope: verify I2-I12 are fixed; adversarially review the new material. C1 and I1 are held for the owner and are not flagged. Owner rulings in §9 are taken as fixed.
Line numbers refer to d2faa14.

## Independent checks performed

- `MR_REGULAR_CONST`: recomputed with Python `hashlib`: top 65 bits of SHA-256 of the 22 bytes `shibbolethnumsrefugium` = `0x085d21404aee15059`. **Matches the spec.** The same method (first 16 digest bytes big-endian, `>> 63`) reproduces md-codec's `MD_REGULAR_CONST = 0x0815c07747a3392e7` (`crates/md-codec/src/bch.rs` l.17 and its drift test l.121-131) and mk-codec's `MK_REGULAR_CONST = 0x1062435f91072fa5c` (`mnemonic-key/crates/mk-codec/src/consts.rs` l.18). md-codec's `POLYMOD_INIT = 0x23181b3`, `GEN_REGULAR`, `hrp_expand` and the checksum/verify construction match the spec's string-layer bullet.
- Block-letter table: recomputed from the BIP-39 English list (two independent copies, BitBox02 vendor and Drongo, identical). **All 16 first/last words match**; 707 of 2,048 words start with their block's letter; `dog`=E, `hello`=G, `moon`=I, `satoshi`=L, `puppy`=K all correct.

## Findings

- Core master (`src/wallet/rpc/spend.cpp`, `src/wallet/spend.cpp`, `src/rpc/rawtransaction_util.cpp`, `src/rpc/blockchain.cpp`, `src/rpc/util.cpp`, fetched 2026-09-28):
  - `walletcreatefundedpsbt` builds the tx with `ConstructTransaction(..., options["locktime"], ...)`. `FundTransaction` then sets `coinControl.m_locktime = tx.nLockTime` unconditionally (spend.cpp ~l.1509), which disables anti-fee-sniping. So an omitted `locktime` gives nLockTime 0. **The spec's claim is correct.**
  - Explicit inputs get sequence `MAX_BIP125_RBF_SEQUENCE` when rbf is on (the wallet default), else `MAX_SEQUENCE_NONFINAL` when locktime ≠ 0, else `SEQUENCE_FINAL`. So "Core's default sequence for a nonzero `locktime` already is below 0xffffffff" is **correct**. A per-input `"sequence"` is honoured (`preset_txin.SetSequence`).
  - `scantxoutset`: `desc` is `InferDescriptor(script, provider)` over the provider that `EvalDescriptorStringOrObject` → `desc->Expand(i, provider, ...)` filled. **The corrected I4 fact is right** (with one caveat, Nit N1).
  - A missing change destination only errors when change is actually needed (`scriptChange.empty() && change_pos`). So the recipe's no-change sweep from a wallet with only inactive descriptors works.
- BIP 65/68/112/113 rules in the §7a recipe: checked against the rules as Core implements them. `IsFinalTx` uses `nLockTime < tip+1` for heights and `< MTP(tip)` for times. CLTV needs the input's own nSequence to be non-final and the same lock type. CSV/BIP 68 need version ≥ 2, the disable bit clear, and type bit 22. **Correct**, with one Nit (N3).
- Hot-seat test vectors: all 11 templates (the 3 accept, 5 refuse, and the §5c examples) parse and pass `sanity_check()` in rust-miniscript ff4732e. I used a copy of the `r3proto` harness at `scratchpad/r26chk`, new bin `hotseat`. `r26liana` re-run: parse OK, sane, 172/373/512 WU at `<0;1>` and `<64;65>`. **Confirmed.** Its internal key matches Liana's `unspendable_internal_xpub` (`liana/src/descriptors/analysis.rs` l.412-441) and BitBox02's `taproot_is_unspendable_internal_key` (`policies.rs` l.656ff): NUMS, depth 0, parent fp 0, child 0, and chain code = sha256 of the leaf-key xpub pubkeys in leaf order.
- Jade master: `MAX_ALLOWED_SIGNERS 15` (`signer.h`), `MAX_DESCRIPTOR_REGISTRATIONS 16` (`descriptor.h`), `utils/psbt.c` keypath-only, and `register_descriptor.c` refusing `DESCRIPTOR_TYPE_MINISCRIPT_ONLY` ("pure miniscript"; a full `wsh()` parses as `MIXED`). **All confirmed.** Ledger `get_extended_pubkey.c` l.138-141 (unsafe path without display → `SW_NOT_SUPPORTED`) **confirmed**. SeedSigner `CUSTOM_DERIVATION` **confirmed**. Krux not checked (no source at hand).
- String-layer construction: a Python port of the spec's bullet verifies three md1 strings from md-codec's tests (`md1yqpqqxqq8xtwhw4xwn4qh`, …) with `MD_REGULAR_CONST`. With `MR_REGULAR_CONST` it gives `mr1qqqqqqqqqqqqqqqq5saqe93dj7z0t` for 16 zero data symbols. That string fails verification under md1's residue, and the same data with md1's residue (`mr1qqqqqqqqqqqqqqqq5e7s2tj8lmj64`) fails under mr's. See M3.

## Verification of I2-I12

| item | status | notes |
|---|---|---|
| I2 hot device lost | **fixed, with defects** | `--retire-child`, sibling skip, `--hot-on` refusal, collision message, §7a procedure all present. See I-1 and I-2 below. |
| I3 BIP 84 hot funds | **fixed** | all four purposes on a child entry (§3 l.917-923, frozen l.1190), required checklist step (l.3778), discovery scan (l.4123). See M4, M5. |
| I4 `--history` / Core fact | **fixed** | Core fact corrected (l.4206-4214) and verified. "Funds found are not all funds" (l.4254). Advice widened (l.4425-4433). |
| I5 mistyped seat-map letter | **fixed** (TLV cards) | block table verified, `--word1`, per-seat "typed, not checked" print, precedence (e). See M1, M2. |
| I6 parent passphrase | **fixed** | §1a rule, all warnings/labels/restore lines, ask-twice + fingerprint note, vector. |
| I7 stock-Core sweep | **fixed** | recipe l.4487-4519, `"timestamp": 0`. Facts verified. See N2, N3. |
| I8 string layer | **fixed** | constant and method verified. Vectors deferred to Q1 (M3). |
| I9 hot-seat test | **fixed** | structural, uses §5a's (unique, innermost) branch. Vectors sane. I found no hole in rules 1-4 (`andor` Z path, `or_d` dissatisfaction, nested splits all come out right). |
| I10 `-tr` presets | **fixed** | presets, §5c examples, §10 vault row. `member --as policy` refuses bare NUMS. See M6. |
| I11 Jade | **fixed** | Q4/Q5, `create` warning for tap leaves. See M7. |
| I12 signer export | **fixed** | §3 l.1078-1089, Q35, §7a rehearsal. |

## Important

### I-1. Retired children live only in kit notes. The lowest-index search re-issues an earlier stolen child.
**Section:** §5c "Retired and sibling children are not free" (l.2897-2928); §7a "Hot device lost or stolen" step (3) (l.4536-4541); §9 Q25 note (l.4767ff).
**Defect:** The search takes the **first** free index in 0 … 15. Only two things make an index not free:
- the `--retire-child` list, which the owner must re-type from the creator's kit notes on every later `create`;
- the hot index of a card given as `--sibling`/`--bundle-card`.

The spec admits that "a sibling card carries the latest one by (ii)", and only the latest. An index retired two thefts ago is protected by nothing on any card.
**Failure scenario:**
1. 2027: phone with child A/24/0 is stolen. The owner moves to S2 with `--retire-child A/24/0`, and the search takes index 1.
2. 2031: phone with A/24/1 is stolen. The owner runs `create` for S3 on a fresh machine, with S2 as `--sibling` (skips 1) and `--retire-child A/24/1`. They do not have the kit note listing A/24/0 (it is in the creator's kit, perhaps off-site, and nothing prompts for it).
3. The search returns index 0, if its letter is still free on S3. That is the 2027 thief's key, now S3's hot seat and cheap hot wallet.
4. `create` prints the child's words and "use child 24/0 for nothing else", with no warning. The discovery scan can later report funds there, but by then they are the thief's.

**Fix:** Make the search **monotone**. An index is not free when it is ≤ the highest index that any given `--sibling`/`--bundle-card` card's hot entry names for this parent and length, retired or not. Lower indexes were all either used or skipped for a reason, and giving them up costs only reserved slots. The latest sibling then carries the whole history in its 4-bit index, at no card bits. Keep `--retire-child` for the case with no sibling card. Also:
- print "indexes ≤ <i> skipped: below the sibling's hot child";
- add a vector with two successive thefts.

Alternatively, refuse an index below a sibling's hot index unless `--reuse-lower-child <i>` is given.

### I-2. The "hot device lost" sweep cannot run on the spec's own owner-heir hot-seat set, and its destination can lock the owner out.
**Section:** §7a "Hot device lost or stolen" step (1) (l.4520-4535), against §5c "Owner-heir preset with a hot seat" (l.3012-3031).
**Defect:** Step (1) says to sweep "with cold keys only" to "a member of this card at a row that switches the hot path `off`". §5c endorses `create --template-preset owner-heir --hot @0 …`, where "the owner's only key in the template is the hot child, so the set has no cold owner key". On that set:
1. **No cold key can sweep.** At slot 0 the only paths are `pk(@0)` (X, now the thief's) and the heir's `after()` path. The one way the owner can move the funds now is to re-derive X from the parent seed and passphrase (§5c derivation) and race the thief on the hot path. The procedure never says so; it forbids it by "cold keys only".
2. **The destination hands control to the heir.** On a row that switches the hot path `off` in `owner-heir --hot @0`, the only path left is the heir's. Funds swept there are unspendable by the owner forever and pass to the heir at the deadline. The same happens on any template whose only owner key is the hot seat.

Both are mainnet fund-control failures for a user following the procedure literally.
**Fix:** Rewrite step (1):
- "Sweep by any path open now: a cold path if the card has one, otherwise the hot path itself, using X re-derived from seed <parent> with its passphrase (`mr` prints how). The thief holds X too: pay a high fee and be ready to RBF, and expect to lose some races."
- Destination: "a member where a path of **your cold keys** is open, never one whose remaining paths are only the heir's or a co-signer quorum you cannot assemble. If the card has none, a new set or a plain cold single-sig of yours."
- `create` should print, for a set with no cold owner key, "if the hot device is lost, your only recovery is racing the thief with the re-derived hot key".

Add step (0): stop receiving on every affected card at once. Mark its coordinator wallets not-for-receiving, and tell payers not to reuse its addresses.

## Minor

### M1. A seed seated by precedence (e) stays a letter candidate for another seat of its own letter.
**Section:** §5c (e) (l.2572-2585) and "Two seeds with the same letter" (l.2638ff).
**Defect:** On a TLV card, a seat that no given seed of its letter matches gets each seed of that letter as a labelled `export` candidate. (e) removes candidates only from the seat it fills.
**Failure scenario:** Seat 3 was typed M but belongs to the heir's seed I, and another seat has letter I, belonging to I′, not given. (e) seats seed I at seat 3. The I seat still takes seed I as a candidate, so `export` doubles its seatings with one that derives seed I at the wrong seat. No vector pins the count.
**Fix:** A seed whose fingerprint equals some seat's fingerprint is a candidate for no other seat. Add a vector for (e) giving its seating count, and the case where a seed of the typed letter M is also given (it must not be a candidate at seat 3).

### M2. A mistyped letter on a `--no-fingerprints` card still breaks the heir's kit, with only an advisory print.
**Section:** §5c (e) "on a card with a TLV only" (l.2572), the "letter typed, not checked" print (l.2332-2337).
**Defect:** Without a TLV, (e) cannot run. The heir's seed I becomes an extra seed, and seat 3 has no source in a kit that holds seed I's ms1 plate rather than seat 3's mk1 plate. The print says the holder "must run `mr verify`", but nothing enforces it.
**Fix:** On a `--no-fingerprints` card, `create` refuses a seat whose letter no given seed or `--word1` confirms, unless an explicit override is given (e.g. `--accept-typed-letter @j`). Or at least make the print say "on this card a wrong letter cannot be corrected at recovery".

### M3. String layer: error correction is unstated, and every vector is deferred to Q1.
**Section:** §3 "String layer and checksum" (l.1225-1261).
**Defect:**
- md-codec corrects up to 4 substitutions (`chunk.rs` ~l.540ff, `bch_decode.rs`). The bullet defines only validity ("valid iff polymod = …"). Two ports may differ: one refuses a one-typo engraving, the other silently "corrects" it.
- The checksum vectors wait for Q1's payload layout, although the checksum is layout-independent.

**Fix:**
- State the policy, e.g. "a decoder may correct up to 4 substitutions and must print every corrected position, never silently".
- Pin layout-independent vectors now. By the bullet's own construction, 16 zero data symbols give `mr1qqqqqqqqqqqqqqqq5saqe93dj7z0t` (valid). The same data under md1's residue gives `mr1qqqqqqqqqqqqqqqq5e7s2tj8lmj64` (must be refused).
- Name the "md1 checksum and HRP `mr`" vector exactly (N4).

### M4. `--history` over discovery objects is unbounded in practice.
**Section:** §7 "Child discovery scan" (l.4123-4139).
**Defect:** Discovery objects are "scan objects of the run … (`--history` applies)". With 16 seeds, `--history` would import 4,096 ranged descriptors (about 4 M scriptPubKeys) into a Core watch-only wallet, then run repeated genesis rescans until `txcount` stops rising. That is hours and many GB of wallet state, for accounts that are normally empty. The quick-scan figures (about 1 min per seed, about 10 min for 16) check out against §7's measured rate.
**Fix:** Exclude discovery objects from `--history` unless the quick scan found funds on them. On a hit, print the `--history` command for that one child account.

### M5. The hot-device checklist step asks for things phone wallets often cannot show or set.
**Section:** §7 `--hot-child` required step (l.3778-3784).
**Defect:** The step checks "master fingerprint <fp> and first receive address <addr>", with only the BIP 86 address printed, and says "set the device to BIP 86 account 0". Many phone wallets show no master fingerprint and cannot select BIP 86. A user whose app shows the BIP 84 address sees a "mismatch" and is told to do something the app cannot do. `export` scans all four purposes anyway.
**Fix:** Print the first receive address at all four purposes, and accept a match with any of them ("your app uses BIP 84: fine, `export` scans it"). Make the fingerprint check "if the app shows it".

### M6. The Liana-style key is "recognised" by BitBox02 only for members whose rows remove no leaf.
**Section:** §4 (l.1449-1462, "computed once, over the leaf-key occurrences of the template as written … even one whose slot removes leaves") and §7 presets (l.3599-3611).
**Defect:** BitBox02 labels the internal key "Provably unspendable" only when its chain code equals sha256 over the **registered policy's** leaves (`taproot_is_unspendable_internal_key`). A member whose row switches a leaf `off` registers a policy with fewer leaves, so BitBox02 shows a bare unknown xpub instead. Ledger never labels it. Registration still works, so this is not a fund-safety failure. It does remove the one on-device assurance that the key path is dead, and a user in the §7a rehearsal may read the difference as tampering.
**Fix:**
- State that the label appears only for members with every leaf.
- Put "the internal key shows as Provably unspendable (BitBox02), or matches `mr`'s printed UNSPENDABLE xpub" in the rehearsal.
- Or compute the chain code per member over that member's leaves. That changes derivation, so the owner decides.

### M7. The Jade warning covers taproot only. The 15-key and 16-registration caps are not warned at `create`.
**Section:** §7 presets Jade note (l.3628-3632); §9 Q4/Q5 (l.4649-4667).
**Defect:** A `wsh()` template may have more than 15 placeholders (§5c: three seeds may fill ten placeholders, and seats go to 16). Jade refuses such a registration (`MAX_ALLOWED_SIGNERS 15`). Every funded member is a separate registration, and Jade holds 16 (`MAX_DESCRIPTOR_REGISTRATIONS`). `create` warns about neither.
**Fix:** `create` also prints "Jade cannot register this set (more than 15 keys)". The migration/rehearsal text notes that a Jade holds at most 16 registrations across all wallets, so old members must be deleted before new ones are registered.

## Nit

- **N1 (§7 l.4206-4214).** Core's `desc` reads `[fp/Pr'/c'/(32·r+i)'/<chain>/<index>]` only when the exported key carries its origin, which needs plates minted with origin fingerprints. For fingerprint-free plates, Core's origin is the xpub's own fingerprint followed by `<chain>/<index>`. Add "when the plates carry their origin".
- **N2 (§7a l.4487-4494).** `"timestamp": 0` means one genesis rescan per import. Say to import every member to be swept in **one** `importdescriptors` call. `sendall` with `inputs` (per-input `sequence`) and `locktime` is a simpler no-change sweep; the regtest run used it for migration.
- **N3 (§7a l.4509-4512).** "once the UTXO has that many blocks … since it confirmed" is off by one against BIP 68 as Core applies it (mempool checks at tip+1). Say "at least n confirmations, counting the block that confirmed it". Also, `older(n)` in miniscript is already the BIP 68-encoded value. Say "set `sequence` to the `older()` argument as written", so no one adds bit 22 twice.
- **N4 (§3 l.1257-1261).** "the same data with an `md1` checksum and HRP `mr`" can mean md1's residue with `hrp_expand("mr")` or with `hrp_expand("md")`. Pin both strings.
- **N5 (§3 l.1087-1088, Q35).** "Krux offer[s] a custom derivation path" is not backed by a cited source, unlike the other devices' claims. Cite it, or mark it unverified.
- **N6 (§7a l.4520ff).** When X served several sets through `--hot-on`, the procedure does not say how to put the new child X′ on all their replacements: the first new set takes X′, and each later one needs `--hot-on <first new set>` plus its old card as `--sibling`.
- **N7 (§5c l.2283-2288).** `--word1` does not say what happens with a word outside the BIP-39 list (presumably refused, with a nearest-word hint), or with `--word1` for a seat that a given seed already fills (check it, or refuse it).

Critical: 0, Important: 2, Minor: 7, Nit: 7
