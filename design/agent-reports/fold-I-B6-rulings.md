# Review of fold I binary B6: owner rulings and spec consistency

**Lens:** owner rulings and spec consistency. The questions:
- Does B6 honour every owner ruling verbatim, especially 21:43 together with 21:09, 21:06 and 19:14?
- Does it misstate or invent any ruling?
- Does §6 list every spec and errata change, with its TRACE rows?
- Are the FOLLOWUPS entries and the fold J deferrals complete and correctly scoped?
- Are the owner items in §0 and §7 (item 16 included) accurate?

**Reviewed:** `fold-I-binary-B6.md`, all of §0, §2.1 to §3.5, §6 to §8b, §19 rows 2, 19 and 24, §23 and §24. The P6 sections B6 points to: §3, §5.1, §6, §7, §9 (all of it), §12, §13 and P6's fold log and Minors.
**Baseline:** spec at `aed8ff0e` (checked out). Read-only; nothing else was written.

## Facts checked

**BIP sources.** Fetched from `raw.githubusercontent.com/bitcoin/bips/master`:

| File | sha256 (prefix) |
|---|---|
| bip-0085 | `dcbeb977…` |
| bip-0032 | `e5e00a82…` |
| bip-0039 | `afcbcbed…` |

These equal the hashes B6 cites. The English wordlist has 2048 words.

**BIP-85.**
- L56: `HMAC-SHA512(key="bip-entropy-from-k", msg=k)`.
- L117: path `m/83696968'/39'/{language}'/{words}'/{index}'`, English `0'`.
- The 24-word test vector: path `…/24'/0'` gives `ae131e23…f37f`. My implementation reproduces it exactly, so it is validated before any B6 vector is computed.

**BIP-39.** The word-1 blocks are 128·L to 128·L+127, recomputed from the list. Every range on the P6 §9 sheet matches, from B `avoid`–`cable` to P `useless`–`zoo`.

## Vector recomputation

I used my own stdlib-Python implementation: secp256k1, BIP-32 CKDpriv, BIP-39 and the §2.1 chain loop. Every value below matches B6.

**Dice** (§2.1b, `123456`×16 + `123`):

| Value | Result |
|---|---|
| SHA-256 | `5588d363…45dc8c20` |
| Entropy | `0a000ab11a6c…011c88bb` |
| Words | `anxiety able proof … carry joy` |
| Fingerprint | `432124d8` |
| Mainnet | B 270035 `61a31759`, D 270052 `16d7c917` |
| Signet | B 274127 `d5576a9e`, D 274162 `07583433` |
| With `TREZOR` (§2.3) | B 270036, D 270041 |

**Pills:**
- Entropy `0a0000000080…260500`, the 24 words as given, fingerprint `7a39df0e`.
- Mainnet B 270037 `5c91eaeb`, D 270041 `e9e5c2ef`.

**Coins:**
- Entropy `0a000aaa…`, words `anxiety able primary fetch … primary evoke`, fingerprint `67db4865`.
- Mainnet B 270060 `40e06d27`, D 270076 `e87d9f4a`.

No B6 change touches a vector, as §24 says.

## Fold check (B5 and P5 Importants, the 21:43 ruling → B6 §24)

| Id | Folded? | Note |
|---|---|---|
| WB5-I1 = JB5-I1 = RB5-I3 = JP5-2 | Yes | Four pieces are in place: T20's new sentence (§3.3), the widened first-card definition, P6 §5.1 (d), and "B6's rows" with Build and FOLLOWUPS `owed-to-build`. P6 §5.1 (d) has everything RB5-I3 asked for: deposit nothing, never leave the seed out, never wipe, the no-passphrase re-make, and the keep-the-passphrase route, which prints T22 as 18:21 (3) requires. One wording edge is RB6-M2. |
| JP5-1 | Yes (P6 §7) | The exit-1 branch has dropped the hop to §12. It now says that her own seats cannot sign, to use the other paths while they can, and that a card with no other path stays locked until the passphrase is recalled, so keep everything. JP5-1 asked for the fix in §12; putting it in §7 and saying "§12 does not apply here" is equivalent. |
| RB5-I2 | Yes | §2.2's label bullet is corrected and §7 item 16(a) no longer claims the notes can tell plates apart. P6 has "try each plate" in §3 step 7, §7 (with the exit-2 branch) and §9 step 4, and §9's placeholder N now says "no plate shows it". |
| RB5-I1 + R 21:43 | Yes | Details below. |

**The RB5-I1 / 21:43 fold in detail.**
- The default label is now exactly the owner's kind of words plus two neutral clauses: no `mr` verb, no "root".
- The `mr`-specific clauses moved to the root-plate note in the kit notes, which are stored apart from the plate.
- Updated to match: T24's closing quote, the §3.5 pin, recipe step (4), §8's residual-risk line, §19 row 2, and P6 §6 and §13.
- RB6-M1 covers B6's reading of the ruling's second sentence.

**§8 / §8b.**
- "B5 Minors" lists every Minor in the four B5 reviews: WB5-M1…M6, SB5-M1…M6 and N1, JB5-M1…M5, RB5-M1…M6. Each "covered" mark is true of the text.
- "P5 Minors" lists JP5-3…7.
- The carried list matches review-B5-rulings' carried list.
- "B4 Minors" and "Documentation-track Minors" are unchanged from B5.
- I found no in-scope Important hidden among them.
- Re-checked under the new label: JP5-6 (a finder gets no next step), SB5-N1 and RB5-M6 stay Minor.
  - JP5-6: heirs' kits hold no root plate, and the creator's notes name it.
  - RB5-M6: the letter-A seed plate is not the plate 21:43 protects.

**Fold J (§8).** Unchanged apart from the residual-risk line, which correctly names the root-plate note. No new B6 text drags in a fold J topic: P6 §7 and §12 say "a move to a new seed set is fold J's".

## Rulings check

| Ruling | B6 | Verdict |
|---|---|---|
| 15:54 scope | in-scope texts only; P6 §5.1 (d) is a day-0 re-make, not rotation | honoured |
| 16:11 mask, 16:22 "Keep 0", 16:33 sources | unchanged; vectors recomputed | honoured (16:33 verbatim) |
| 18:21 (1)–(3), 18:27 | §5.1 (d)'s keep-the-passphrase route prints T22; T23 unchanged | honoured |
| 18:55 "Keep both", 18:56 "Keep fingerprints" | unchanged | honoured |
| 19:14 "Bare plate only…" | quoted verbatim; T24 keeps "destroys" and "might help … if … lost" | honoured |
| 20:11 "Split", "Printed procedure" | unchanged; the sheet is data-free | honoured |
| 21:06 | quoted as a substring labelled verbatim (RB6-N1); pointed out in P6 §6 and the root-plate note's empty-wallet sentence | honoured |
| 21:09 | the default label follows "words like may contain funds at nonstandard locations"; the only opt-out is `--root-label-set-id` | honoured (the "1) " omission is RB5-M1, carried) |
| **21:43** | quoted verbatim, matching the brief; the plate's one text is ambiguous; the kit notes carry the `mr` clauses | **honoured; the reach of sentence 2 is B6's reading (RB6-M1)** |
| "Keep root plate" | the root-plate note and the plain label keep "while any card uses them" | honoured (RB2-M4 carried) |

## Findings

No Critical and no Important finding.

### RB6-M1 (Minor): §0 states as part of the 21:43 ruling something that is B6's own reading

**Location.** §0's 21:43 bullet: "Documentation (the kit notes, `member --for-spend`'s recipe step (4), `mr --help`, P6 §13, the manual) may say plainly that a plate so labelled is a root plate: it quotes the new label …". Also §7 item 16(b) and P6 §6 ("A plate so labelled is a root plate").

**Problem.** The ruling says documentation "can be stored separately". That fits the kit notes exactly.
- The recipe is printed in every `member --for-spend` on every card, root or not.
- `mr --help` and the manual are public.
- Each of them decodes the fixed label text.

So the plate is ambiguous only to someone who has never read `mr`'s documentation. §7 item 16(b) says this candidly.

This reading is defensible:
- The spec and the manual must pin and mirror the label anyway (§3.5, lockstep), so the label cannot stay secret from mr-aware readers.
- The owner's reply seems aimed at exactly that sub-question of the "Neutral label" card.

But §0 introduces the list with "So", as if the ruling said it. Elsewhere B6 tags such inferences ("Per seat … my reading").

**Fix.** Tag the list "(my reading of 'stored separately'; §7 item 16(b) states the consequence)". Name item 16(b) in the owner-facing summary, so the owner sees that the recipe and help decode the label.

### RB6-M2 (Minor): T20's new sentence, read alone, forbids the correct fix for a seed that really has its own passphrase

**Location.** §3.3 T20: "Never leave a seed out of `--seeds` to make this line pass."

**Path.**
1. A creator's old seed E has its own passphrase and was given to `create` correctly.
2. She lists E's plate in `--seeds` anyway, missing the placeholder's parenthesis.
3. T20 exits 1, and `verify` says "if seed N has one, leave it out", which is right for E.
4. The printed sentence says never to do that.
5. The pointer leads to P6 §5.1 (d). Its symptoms match, and its exemption ("only for a seed that really has its own passphrase") does release her.
6. But the keep-the-passphrase sub-bullet then tells her to re-make a card that is already right.

This is safe: nothing is deposited, and the re-make destroys and rebuilds the same card. It is wasted work, and the printed text contradicts `verify`'s own correct advice.

**Fix.** "Never leave out a seed that has no passphrase of its own to make this line pass". In P6 (d), add: "if the seed was given to `create` with its passphrase, it was never meant to be in `--seeds`: leave it out; no re-make".

### RB6-M3 (Minor): a re-pinned TRACE row fails on a correct build

**Location.** §6 "B6's rows", RB5-I1. It asserts that the root-plate note contains "never give it to `create` after this first card's sitting".

**Problem.** The pinned note (§2.2) reads "Never give it to `create` after this first card's sitting", with a capital N. The T20 row in the same block says "case-insensitive"; this row does not. A literal `contains` fails on a correct build, the same class as WB4-M3.

**Fix.** Pin "Never give it to …", or mark the row case-insensitive.

### RB6-M4 (Minor): two places still describe "first card only" as on the label

**Location.** §7 item 2: "'First card only' is a label, not a check". §6, F11 bullet (L2376): "the label's 'first card only' exception".

**Problem.** Since B6, the default label carries no such clause. The plain label and the root-plate note do. The residual-risk line in §8 was updated; these two were not.

**Fix.** Item 2: "… is a printed instruction (the root-plate note; the plain label), not a check". In the §6 bullet, add "(B6: the root-plate note's)". This is the same class as RB5-M2 and SB5-M4, already deferred.

### RB6-M5 (Minor): P6 §5.1 (d)'s re-make with `--root-label-set-id` leaves a plain label with a stale set id

**Location.** P6 §5.1 (d), pointed to by T20 and by the widened first-card definition in §3.3.

**Path.**
1. With the opt-in, the plain label carries the set id.
2. The re-make changes seat C's fingerprint, and with it the set id. The re-run prints a new label.
3. But (d)'s destroy list names "the card and every plate engraved for it but the root plate". It does not name the printed label, which T8's re-make branch does list.
4. The old label, with the wrong set id, can stay with the root plate.

With the default label (byte-identical) nothing changes.

**Fix.** Add "and the printed label" to (d)'s destroy list, as in §3.3's T8 branch.

### RB6-N1 (Nit): the 21:06 quote is a substring labelled "verbatim"

**Location.** §0. The message begins "Another important thing to point out: …".

**Fix.** Quote it whole, or write "(21:06, in part)".

**Carried, already deferred, not re-raised:**
- RB5-M1: the "1) " of 21:09 is still dropped.
- RB5-M2 = SB5-M4.
- RB5-M6.
- WB4-M3 = SB2-M4.
- RB2-M1: `mr-root-procedures-doc` still names P1.
- RB4-M1: the "Signer menus do not reach index 270,028" sentence is printed on the no-`mr` sheet.
- RB1-M3, RB2-M2, RB2-M4, RB3-M4.

## Tally

Critical 0 / Important 0 / Minor 5 (+1 Nit)
