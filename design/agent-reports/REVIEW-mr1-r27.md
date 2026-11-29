# REVIEW-mr1-r27: adversarial review of the r26 fold

Target: `design/SPEC_refugium_mr1.md` at c575ce8 ("Fold r26 findings"), diff against 53e83a9.
Scope: verify r26's I-1, I-2, M1-M7 and N1-N7 are fixed, and review the new material adversarially. Fixed inputs, not flagged: the §9 owner rulings, stress-test C1 and I1 (held for the owner), and `design/DRAFT_refugium_rotation.md`.
Line numbers refer to c575ce8.

## Independent checks performed

- **Checksum vectors (§3 string layer, l.1317-1331).** I recomputed them with a Python port of md-codec's `bch.rs`: `GEN_REGULAR`, `POLYMOD_INIT = 0x23181b3`, `hrp_expand`, and create/verify. `MR_REGULAR_CONST` = top 65 bits of SHA-256(`shibbolethnumsrefugium`) = `0x085d21404aee15059`. The port verifies md-codec's `md1yqpqqxqq8xtwhw4xwn4qh` under `MD_REGULAR_CONST`. Results:
  - `mr1qqqqqqqqqqqqqqqq5saqe93dj7z0t`: valid under MR. Not valid under MD. **Matches.**
  - `mr1qqqqqqqqqqqqqqqq5e7s2tj8lmj64`: MD residue over `hrp_expand("mr")`. Valid under MD, refused under MR. **Matches.**
  - `mr1qqqqqqqqqqqqqqqq99yhr8stwnm8h`: MD residue over `hrp_expand("md")`. It equals `md1qqqqqqqqqqqqqqqq99yhr8stwnm8h` with its HRP changed. Refused under both residues with HRP `mr`. **Matches.**
  - `mr1qqpqqqqqqqqqqqqq5saqe93dj7z0t`: one substitution at data-part index 2 (0-indexed), `q`→`p`. Invalid under both residues. **Matches.** md-cli's `repair.rs` numbers `position` 0-indexed from the start of the data part (after `md1`), so "position 2" agrees with `md repair`'s convention. The arrow `p` → `q` (old → new) is right.
- `md repair`'s contract (`crates/md-cli/src/cmd/repair.rs` l.1-32) is: exit 0 when nothing was corrected, 5 when something was, 2 on atomic failure, and no partial stdout. **Matches the spec's `mr repair` bullet.** md-codec's `decode_regular_errors` refuses a data part over 93 symbols (`bch_decode.rs` tests l.575ff). 81 data + 13 checksum = 94, so it is refused. **Consistent.**

## Verification of r26 findings

| r26 item | status | notes |
|---|---|---|
| I-1 lowest-index re-issue | **fixed, with a residual hole** | Rule (ii) is monotone (§5c l.3000-3053, §7 l.3914-3924, Q25 l.5010-5023). It has the skip print, a two-theft vector (checked: it gives the stated result), the `--hot-on` warning and the exhaustion refusal. Rule (i) (`--retire-child`) is not monotone, so the "latest card carries the whole history" claim is still false. See I-2. |
| I-2 lost-device sweep | **fixed, with defects** | Step (0), the any-open-path sweep, the destination rules, the owner-heir `--hot @0` case and the `create` warning are all present. Step (0) contradicts the destination rule and the per-member migration route. See I-1. The warning's trigger misses the normal case. See M-1. |
| M1 (e) candidates | **fixed** | Exclusion rule and vector (l.2665-2681, l.2737-2739) are consistent with (a)-(d). §7's K! product has no factor for these candidates. See M-2. |
| M2 typed letter, no TLV | **fixed** | Refusal plus `--accept-typed-letter @j` (l.2413-2420). It is in both synopses (l.3687, l.4017) and in §7 (l.3818-3820). |
| M3 string layer | **fixed** | Correction policy and `mr repair` (l.1303-1316, l.4147-4149) match md-cli. All four vectors verified (above). See N-1 to N-3. |
| M4 `--history` discovery | **fixed** | l.4306-4312. |
| M5 hot-device check | **fixed** | Four addresses; fingerprint "if the app shows it" (l.3939-3950). |
| M6 BitBox02 label | **fixed** | §4 l.1530-1531, §7 l.3749-3758, rehearsal l.4809-4814. Per-member chain code left *open*. |
| M7 Jade caps | **partly fixed** | Covers the 15-key and 16-registration caps. Misses Jade's 512-character template cap and depth-12 cap. See M-3. |
| N1-N7 | **fixed** | N1 l.4389-4395; N2 l.4674-4676 and l.4701-4703; N3 l.4693-4699 (checked against BIP 68 as Core applies it at tip+1: "at least n confirmations, counting the confirming block" is correct); N4 vector verified; N5 l.1130-1133 and l.5120-5121; N6 l.4758-4762; N7 l.2359-2364. |

## Important

### I-1. After a hot-device loss, the old set's own migration route delivers funds to the thief, and step (0) contradicts step (1)'s destination.
**Section:** §7a "Hot device lost or stolen" (l.4711-4766), against §7a "Migration, step by step" (l.4642-4651) and "Moving to a new set" (l.4662-4669).
**Defect:** Two parts.
1. **Step (0) and step (1) contradict each other.** Step (0) (l.4713-4717) says "take no receive address from these cards again". Step (1)'s first-choice destination is "a member of this card at a row that switches the hot path `off`", and that address can only come from `mr address` on the same card. Read literally, step (0) forbids step (1)'s preferred destination.
2. **The old card's migration route still points at X.** Step (1) (l.4750-4751) says a UTXO whose hot path opens later "stays until step (4), and that opening is now its **migration deadline** (per-member deadlines, below)". Funds parked at a hot-off row also keep their own per-member deadlines on the old card. "Moving to a new set" (l.4667-4669) expressly lets "Migration inside the old set, driven by its own deadlines, … proceed" while the new set is being built. That migration takes its destination from `mr address --epoch E' --slot S'` **on the old card**, where S' = 0 unless the row is marked as its own wallet (l.4645-4646). Slot 0 is where the hot path spends now. The hot seat's xpub is the same in every epoch, so X, the thief's key, spends slot 0 of E' as well. Nothing in the tool knows the hot device is lost, so `mr address` gives that address with every guardrail green.

**Failure scenario:**
1. A `2of3-heir`-style set with a hot seat has its hot device stolen. The owner sweeps slot-0 UTXOs to a hot-off, unmarked row (s = 3) of the same card, as step (1) prefers.
2. Engraving and distributing the new set's kits takes weeks.
3. Meanwhile slot 3's per-member deadline approaches, or a UTXO whose hot path opens later reaches its new "migration deadline". The owner follows "Migration, step by step", as the words "migration deadline" and "may proceed" invite. `mr address --slot 0` on the old card gives a slot-0 address of E'.
4. The funds land where `pk(X)` spends, and the thief takes them.

The same happens to any UTXO the owner leaves on the old card until its deadline.

**Fix:**
- In step (0), except the step (1) destinations: "take no receive address from these cards except a hot-off row chosen as a step (1) destination".
- Add to the recipe: "from now on, the old set's per-member migration does not apply. Never take a destination from `mr address` on a card whose hot child is lost, except a row that switches the hot path `off`. Every later move of these funds goes to the new set, or to a step (1) destination."
- Replace "is now its migration deadline" with "is now the deadline to move it, by step (1)'s destination rule".
- In "Moving to a new set", qualify "Migration inside the old set … may proceed" with "unless the old set's hot device is lost (above)".
- Optionally, give `mr address` a `--hot-lost` flag (or a kit-note input) that refuses a row whose hot path is on.

### I-2. Rule (i) is not monotone, so "the latest card carries the whole history" is false and a stolen child can still be re-issued.
**Section:** §5c retired-index rule (l.3000-3033); §7 (l.3914-3924); §9 Q25 note (l.5010-5023).
**Defect:** Rule (ii) retires every index at or below a given card's hot index. Rule (i) retires only the exact index `--retire-child` names. The spec itself names the cases where `--retire-child` is given for an index **above** every given card's hot child: "still needed with no such card, for a retired index above that card's hot child" (l.3026-3029). In those cases the search can take an index **below** the retired one. The new card's 4-bit hot index then does not cover the retired index. The next `create` that relies on that card alone (the case the r26 I-1 fix was built for: "a child stolen two devices ago is not issued again when its kit note is missing", l.3012-3013; "the latest card carries the whole history", Q25 l.5016-5017) passes the stolen index as free.
**Failure scenario:**
1. Parent A, 24 words. Phone P1 with hot child A/24/5 on set S1 is stolen. (Indexes 0-4 were passed over on S1 because their letters were not free there.)
2. The owner makes an unrelated new set U, on other paths and not a replacement. U has `--sibling T` (a live card whose hot child is A/24/2) and, from the kit note, `--retire-child A/24/5`. Rule (ii) passes over 0-2 and rule (i) passes over 5, so the search takes 3. U's hot index is 3.
3. Years later the note is lost, and the owner makes set W with `--sibling U` only, as the spec says a sibling card suffices. Rule (ii) passes over 0-3. The search takes 4 unless 4's letter is taken on W, in which case it takes **5**: the stolen P1 key, now W's hot seat and cheap wallet. `pk(X)` "alone spends" at slot 0, so the thief can spend every deposit to W's slot 0 immediately.

The same happens when a replacement is made under the other length. For example, S2 = A/12/0 after A/24/5 is stolen: a later 24-word search with only S2 as sibling has no floor at length 24. `create` prints a line about this (l.3030-3032), but that only asks for the kit note that went missing.
**Fix:** Make rule (i) monotone as well. The search takes the first index with a free letter **above** every retired index. That means above every index `--retire-child` names, and above every hot index of a given card, for this parent and length. Then the new card's hot index always exceeds every retired index, and the "whole history" claim holds by construction. It costs only more reserved indexes, which the fold already accepted. Add a vector with a retired index above the sibling's hot index (steps 1-3 above, where W must not take 5). Also keep the other-length print, and add it to the kit notes: "seed A's 24-word children up to 5 are retired, and no card records it".

## Minor

### M-1. The "no cold owner key" warning misses the normal case.
**Section:** §5c l.3163-3169; §7 l.3959-3961.
**Defect:** `create` warns only "for every card on which no seat but the hot seat has a letter the creator's role lists".
- The creator's role lists "normally every seed" (Kits by role, l.2450), including an heir's seed the creator made. So `owner-heir --hot @0 --role alice=creator:A,H --role bob=heir:H` has seat H with a creator-listed letter, and **no warning is printed**. Yet the set has exactly the §7a "no cold owner key" property: the only non-hot path is the heir's `after()` path.
- The warning is also silent when the creator's only cold keys sit in quorums the owner cannot assemble alone, for example `thresh(2,pk(owner_cold),pk(cosigner))` beside the hot path. §7a's destination rule already excludes that case ("a co-signer quorum you cannot assemble").

**Failure scenario:** An owner who made the heir's seed on their own device builds the endorsed owner-heir hot-seat set. They get no warning, and learn only after the theft that the only recovery is a fee race against the thief.
**Fix:** Warn when no spending path, at any row of the table, other than the hot seat's branch, is satisfiable by keys whose letters the creator's role lists and **no heir's role lists**, without an `after()`/`older()` beyond the short-delay threshold. At minimum, drop from the test every letter an heir's role also lists. Add a vector with `creator:A,H`.

### M-2. §7's K! product has no factor for letter candidates on a TLV card, so the new (e) vector's count is not normative.
**Section:** §7 `export` seating count (l.4365-4375); §5c l.2733-2739 and the r26 M1 vector (l.2670-2681).
**Defect:** §7 lists the factors that multiply under K!:
- the origin-group seatings;
- "the letter seatings of colliding seeds (§5c, r19 M8)", which is the no-TLV case;
- the hot-seat candidates on a card **without** a TLV;
- the seed-beside-plate seatings.

It never counts the TLV-card candidates at a seat "that no given seed of its letter matches", which `export` "still tries … as a labelled candidate". It also never states the r26 M1 exclusions: a seed whose fingerprint is another seat's, and a seat that (e) filled. The r26 M1 vector pins "exactly **one** seating", and the §5c "Two seeds with the same letter" bullet adds candidates, but the normative formula that decides whether `export` refuses above K! omits them.
**Failure scenario:** A TLV card with two fingerprint-unmatched seats of letter C, and three given seeds of letter C, has 3 × 3 = 9 letter seatings. Combined with other factors, one port counts them and refuses above 24. Another follows §7 literally, never counts them, and emits more than K! seatings, or counts differently from the vector.
**Fix:** Add to §7's product: "on a card with a TLV, for each seat that (a), (b), (d) and (e) left empty, the number of given seeds of its letter whose fingerprint is no seat's (r26 M1)". Add a vector with that factor above 1.

### M-3. The Jade warnings miss Jade's 512-character template limit and its depth limit.
**Section:** §7 presets Jade note (l.3783-3790); §9 Q4, Q5.
**Defect:** In Jade master:
- `MAX_DESCRIPTOR_SCRIPT_LEN 512` (`main/descriptor.h` l.17) bounds the policy template string that Jade parses and stores.
- `MAX_DESCRIPTOR_ALLOWED_DEPTH = 12` (`main/descriptor.c` l.36, enforced l.228: "Descriptor/script too deep") refuses deeper miniscript.

Both are registration refusals, like the 15-key cap that r26 M7 added. `mr`'s templates grow with seats, with add-wait and add-deadline rewrites, and with nested `or_d`/`andor` branches. A 16-seat or many-branch member can pass the 15-key test and still exceed either limit. The rewrites mean the length and depth can differ per member, so one member may register and a later one fail.
**Failure scenario:** A `wsh()` set whose slot-0 member registers on Jade has a shifted or to-deadline member that adds wrappers and exceeds depth 12 or 512 characters. The owner learns this at migration, with a deadline running, when Jade refuses to register the destination member.
**Fix:** `create` computes, for every member, the BIP 388 template length and the miniscript depth as Jade measures it. It prints "Jade cannot register member (e, s): template over 512 characters / depth over 12". Cite `descriptor.h` l.17 and `descriptor.c` l.36 and l.228 in Q4.

### M-4. `--hot-on` to a retired child is only a warning, and nothing on the old card marks X as retired.
**Section:** §5c l.2968-2974; §7a step (3) and N6 (l.4752-4762).
**Defect:** After a theft, the old card S1 stays in every kit ("keep until `mr export` on it finds nothing"), and its hot entry still names X. The kit notes still list S1 among "the sets sharing the hot device" (l.2960-2961). A later `create … --hot-on S1` takes X with no search. Two guards exist:
- `--retire-child` names X, which needs the kit note;
- a newer card with a higher hot index is also given, which prints only a warning. The spec itself calls the warning's condition weak evidence ("that card may have passed over it only because it was in use on a live device").

The monotone rule does not help on this path, because `--hot-on` skips the search.
**Failure scenario:** Years after a theft, the owner makes a vault "on the same phone as my spending set". From the old kit-note list they pick S1's set id rather than the replacement's, and give S1 plus the replacement R1 as siblings. The warning scrolls by. The vault's hot seat is the thief's key, and its `pk(X)` path spends slot 0 at once.
**Fix:** Make the warning a refusal. Keep the r26 alternative: `--hot-on` to a child at or below another given card's hot index for the same parent and length needs an explicit `--hot-on-lower <id>`, and the refusal says "if that device was lost, this is the thief's key". Also, `create` for the replacement should print into the kit notes "set S1's hot child <len>/<i> is retired: never pass `--hot-on S1`".

## Nit

- **N-1 (§3 l.1326-1328).** The `mr repair` vector says "position 2" without stating the origin. md-cli's `repair.rs` (l.77) counts 0-indexed from the first data symbol after the separator. A port counting from 1, or from the start of `mr1…`, prints 3 or 5. State "0-indexed from the first symbol after `mr1`, as `md repair`", and make the position part of the vector's expected output.
- **N-2 (§3 l.1310).** "a string over 93 symbols" should say "a data part (after `mr1`) over 93 symbols, 80 data + 13 checksum". Otherwise a reader may count the HRP and separator.
- **N-3 (§3 l.1317-1320, §9 Q1 l.4856-4859).** The "valid" vector has 16 data symbols. That makes it checksum-valid only: every verb still refuses it at the payload layer. Say "checksum-valid". Also, Q1 still says the string layer's "vectors land with this layout". Change it to "the layout-independent vectors are pinned in §3; the card vectors land with this layout".
- **N-4 (§7a l.4744-4749).** For `owner-heir --hot @0`, "racing the thief … to … a new set once it is in every kit" cannot both hold: a race is won or lost in blocks, and a new set takes weeks. In a race, the only usable destination is the plain cold single-sig. Say so, and say "prepare that wallet's address before anything else".
- **N-5 (§5c l.3004-3009).** Rule (ii) matches a sibling's hot-entry parent by **letter** only. A co-signer's sibling card whose hot entry is a different seed with letter A reserves this seed A's indexes up to its index, and can make `create` refuse for exhaustion, or fire the `--hot-on` warning spuriously. Confirm the parent as the `--hot-on` path does (TLV fingerprint or `--sibling-keys`). When the parent cannot be confirmed, apply the rule anyway and print "set <id>'s hot parent A is unconfirmed as this seed".
- **N-6 (§5c l.3006, §7a l.4712-4714).** "The hot entry of a card" is defined through the hot seat (the child entry whose child letter is a seat's letter, l.2965). A cheap-wallet-only card (`--hot-child` without `--hot`) has a child entry but no hot seat. Say that rule (ii) and the lost-device recipe cover the card's child-flag entry whether or not it fills a seat.
- **N-7 (§5c l.3004-3009, §7 l.3919-3920).** "Unless `--hot-on` names that card" in rule (ii) is dead text: with `--hot-on`, `create` "does not search" (l.2963-2964). Either drop the clause or say "(with `--hot-on` there is no search; see the warning above)".
- **N-8 (§5c l.2997-2999).** When every index is passed over because of retirement or rule (ii), the refusal still says "no free letter among seed <L>'s children". Name the cause instead: "indexes 0 … <i> retired or at or below set <id>'s hot child; the rest have letters taken".
- **N-9 (§5c l.2670-2681).** In the r26 M1 vector, seat 4 is reported missing, so the "one seating" can derive no address (every address needs every xpub). State that `export` emits no descriptor for that template and reports seat 4 missing. Otherwise a port may think the vector expects one scannable seating.

## Checks with no finding

- **CLI synopses.** `--accept-typed-letter` appears in both the `create` (l.3687) and `upgrade` (l.4017) synopses, with typed and stored numbering, matching §5c. `--retire-child` stays nested under `--hot-child` in both, matching "one without `--hot-child` is refused". `mr repair` is listed (l.4147), and its body in §3 matches md-cli's contract.
- **Frozen list (l.1208-1268).** Seating "by fingerprint (step (e) included)" covers the r26 M1 exclusion. The string layer's HRP, code, init and residue are frozen. The hot-child search and the error-correction policy are create-time and verb policy, and are rightly not frozen.
- **§9 status.** The Q25 spec note records the monotone rule as *pending the owner*, consistent with §5c. Q5 records the Jade caps. The status block (l.452-495) lists every r26 item and marks the fold as not re-reviewed. C1 and I1 remain unfolded, as held.
- **Hot-device check at four purposes** (l.3939-3950): consistent with the child entry's four-purpose coverage (§3) and the discovery scan.
- **N3 counting.** BIP 68 as Core applies it (mempool tests tip+1 ≥ h + n) means at least n confirmations counting the confirming block. **Correct.**

Critical: 0, Important: 2, Minor: 4, Nit: 9
