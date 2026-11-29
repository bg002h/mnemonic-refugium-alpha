# Review B6: safety (funds, keys and secrets)

**Under review:** `fold-I-binary-B6.md`, the spec-PR scope, with its §24 fold log. I read the parts of `fold-I-procedures-P6.md` that B6 texts point to: §3, §5, §6, §7 and §13. I read all of §9, because `create --root` prints it word for word as the no-`mr` sheet.

**Lens:** funds safety, keys and secrets. For each printed text, read alone, I asked whether it can lead a user to:
- lose or lock coins;
- leak a root, seed or passphrase;
- deposit before the checks pass;
- wipe someone else's signer;
- destroy the only copy of words or a plate that must be kept (two roots, heirs, the hot child and the new T20 re-make included);
- decode the root plate into a signer.

I also asked two questions about the new material:
- Now that the `mr`-specific clauses have moved to the kit notes, does the neutral default label still keep the plate from being discarded or loaded on a signer?
- Is the printed no-`mr` sheet, with its new "try each root plate" step, safe to follow literally decades later?

**Scope:** backup only, per the 15:54 ruling. Rotation, loss and theft belong to fold J and are not raised here.

## Facts checked (authoritative source text)

I fetched the sources from `raw.githubusercontent.com/bitcoin/bips/master`. Each sha256 equals the one the design cites:

| File | sha256 |
|---|---|
| `bip-0085.mediawiki` | `dcbeb977…` |
| `bip-0032.mediawiki` | `e5e00a82…` |
| `bip-0039.mediawiki` | `afcbcbed…` |
| `bip-0039/english.txt` | `2f5eed53…` (2048 words) |

- **BIP-85.**
  - L56 gives `HMAC-SHA512(key="bip-entropy-from-k", msg=k)`.
  - L117 gives the path form `m/83696968'/39'/{language}'/{words}'/{index}'`.
  - English is `0'`.
  - The sheet's step 3 request (BIP-39 application, English, 24 words, index I, from the root's words and passphrase) is a correct BIP-85 request.
- **BIP-39.**
  - L95: the seed salt is "mnemonic" + passphrase, so no passphrase means the empty string.
  - My stdlib implementation reproduces vector 1 with `TREZOR` (`c55257c3…`).
- **BIP-32.**
  - My secp256k1 and CKD code reproduces test vector 1's master fingerprint, `3442193e`.
- **The sheet's word-1 block table (P6 §9 step 4).** I recomputed places 128·L to 128·L+127 from `english.txt`. All 15 rows equal the sheet's, from B `avoid`–`cable` to P `useless`–`zoo`.
- **The sheet's by-hand decode.** "drop `ms10entrs` and 13 checksum characters; 0 to 4 spare bits; first byte 00" is unchanged from B5, where it was checked against ms-codec.
- **The 24th word.** It is 3 entropy bits followed by 8 checksum bits, which is correct for 256-bit entropy (23·11 = 253).

## Vector recomputation (independent stdlib Python)

My script is `scratchpad/b6safety/py/v.py`, written fresh for this review. It implements secp256k1, BIP-32 hardened CKD, BIP-39 PBKDF2, BIP-85 and §2.1's chain over the mask. Every value below equals B6 §2.1b's:

| Vector | Recomputed values | Children |
|---|---|---|
| **Dice** (`123456`×16 then `123`) | SHA-256 `5588d363…45dc8c20`; entropy `0a000ab11a6c…011c88bb`; words `anxiety able proof … carry joy`; fp `432124d8` | mainnet B 270035 `61a31759`, D 270052 `16d7c917`; signet B 274127 `d5576a9e`, D 274162 `07583433` |
| **Dice with `TREZOR`** | fp `a80f1dc9` | mainnet B 270036 `73577dbe`, D 270041 `5862ffdd` |
| **Pills** (indexes 0…21) | entropy `0a000000008020060100280600e0200480a0160300680e01e040088120260500`; words `anxiety abandon abandon absurd … beef bind`; fp `7a39df0e` | mainnet B 270037 `5c91eaeb`, D 270041 `e9e5c2ef` |
| **Coins** (T H T H …) | entropy `0a000aaa…aa`; words `anxiety able primary fetch ×10 primary evoke`; fp `67db4865` | mainnet B 270060 `40e06d27`, D 270076 `e87d9f4a` |

The children's word 1 passes the sheet's block check:
- Dice: B `buyer`, D `distance`.
- Pills: B `awful`, D `crucial`.
- Coins: B `blossom`, D `design`.

**Result:** match. No B6 change touches a vector, as §24 says.

## Fold check (§24)

- **WB5-I1 / JB5-I1 / RB5-I3 / JP5-2: folded.**
  - §3.3's T20 text carries "Never leave a seed out of `--seeds` to make this line pass." right after "Deposit nothing until it passes."
  - The first-card definition now covers the re-run after a T20 failure.
  - P6 §5.1 (d) exists and says all of the following:
    - deposit nothing;
    - never leave the seed out;
    - never wipe that signer;
    - check the signer's fingerprint with no passphrase;
    - re-make, keeping the root plate, the paper root and the printed words.
  - §19 row 19 and "B6's rows" agree with it.
  - SB5-M5 is covered.
  - The re-make's destroy list has a gap (SB6-I1, below).
- **JP5-1: folded.**
  - P6 §7's exit-1 branch no longer sends the reader to §12. It says the user's own seats cannot sign, to use the other paths "where the card has them", and that with no other path the coins stay locked: "keep everything".
  - The branch keeps the plate and the kit, loads nothing and destroys nothing. That is safe.
  - SB5-M2's first two parts (no MR1_CARD check, unlisted exit-1 cases) stay open as carried Minors. Neither is a destroy path.
- **RB5-I2: folded.**
  - §2.2's label bullet and §7 item 16(a) say that nothing tells two roots' plates apart and that the user tries each in turn.
  - P6 §3 step 7 runs T8 once per plate, just after it is engraved, and checks "this root makes letters …" against the notes.
  - P6 §7 has a try-each loop and an exit-2 branch.
  - P6 §9 step 4 has the "decode each other root plate" loop.
  - Every one of these keeps all plates.
- **RB5-I1 / R 21:43: honoured everywhere a root label is printed or quoted.**
  - The default label is exactly "may hold funds at nonstandard derivation paths; keep it; never load it on a signer or online device" in §0, §2.2, T24, §3.5, the §6 spec bullet, recipe step (4), §7 item 16, P6 §6 and P6 §13 step 3.
  - A grep of B6 and P6 finds no other quote of the label. "read it only with" survives only in history lines (§0's description of the move, §8b, the §23 log).
  - The moved clauses are in the root-plate note: "A wallet that reads root <n>'s plate at standard paths shows nothing: never judge it worthless from that. Never give it to `create` after this first card's sitting (…)". They are also in §19 row 2.
  - §8's residual-risk line now names the root-plate note.
  - The plain label is unchanged.
- **R 21:09: still honoured.** The default label contains:
  - no "root", "seed set", "letter A", set id, number, `mr` or `create`;
  - no passphrase-dependent value.
- **Re-pinned TRACE rows on a correct build:**
  - The T20 sentence row is a case-insensitive substring of the pinned text, so it passes.
  - The re-make row passes. On B5's SB4-I1 variant with C re-exported with no passphrase, `create --root -` is accepted. The root and Bob ms1 strings are deterministic functions of the root, the passphrase and the network, so they are equal. T8 exits 0 and T20 prints `record … → seat @2`.
  - The RB5-I1 label row passes. The default label has no "root", "mr" or "create" substring.
  - The root-plate note row passes. Both quoted phrases are in the note, and nothing in it varies with the passphrase or the flag.
  - The T24 row passes. T24 ends with the whole label.
- **§8 / §8b.** I re-read "B5 Minors", "B4 Minors" and "Documentation-track Minors" under this lens. None hides an in-scope Important:
  - **WB4-M2 (an unhandled T20 `--set-id` failure):** fails safe. "Deposit nothing until it passes" holds.
  - **SB4-M4 (an independent heir's own plate):** the plate predates the sitting and is not "engraved for it".
  - **SB5-M1:** partly covered. See SB6-M4.
  - **RB4-M1 (SeedSigner reaches 270,028):** the sheet still says "never a signer" for the root.

## Findings

Before raising each Critical or Important, I traced a path from a real user action.

### Critical

None.

### Important

**SB6-I1. The T20 re-make destroys the card's plates but leaves its printed kit notes, bag sheets, re-mint sheet and second card copy, all of which are stale.**

**Where:**
- P6 §5.1 (d), first sub-bullet: "destroy this card and every plate engraved for it but the root plate (its heir plates, extra plates and the mk1 plates of your seats …)".
- B6 §3.3's widened first-card definition: "whose card was destroyed … and whose heir plates and extra plates … were destroyed and every copy retrieved".

**What is new:**
- A T8 failure comes at sitting step 7. At that point P6 §3 step 8 has not yet engraved the second card copy or printed any kit notes or bag sheets. `> report.txt` is overwritten by the re-run.
- A T20 failure comes at step 8, after the following have been made:
  - the card and its second copy for the extras' place;
  - the creator's printed kit notes: the digest, the set id, the re-mint sheet and the no-`mr` sheet;
  - each heir's kit notes and bag sheet.
- The re-make changes seat C's key, so the set id (which hashes the fingerprints) and the digest change.
- Neither P6 §5.1 (d) nor B6 §3.3 names any of these papers. The second card copy is covered only by "this card" (P6) or "every copy retrieved" (B6, the spec, which the user does not read).
- P6 §3's rehearsal paragraph does list "card strings, kit notes, bag sheets" for destruction, so the omission here is a gap, not a choice.

**Failure path:** T20 fails on J1+C (B5's SB4-I1 variant). The user follows §5.1 (d) literally:
1. They destroy the card and the listed plates, then re-run.
2. Step 8 prints new notes. The first run's printed notes and Bob's first bag sheet remain on the table and can end up filed, since bags are only sealed at step 9.
3. The second copy of the old card, engraved for the extras' place, may also survive.

Three outcomes follow, decades later:
- **Bob, with a stale bag sheet.** He runs `mr verify MR1_CARD --digest DIGEST` (P6 §13 step 2) and it fails on the real card. P6 gives him no next step, and the creator may be gone. That is a dead end on the heir's path.
- **The creator, with stale notes.** Her re-mint (§8 step 4) checks against a digest it can never reach. §8 step 5 loops: "never conclude … lost", but it never converges.
- **The creator, with the stale second copy.** That copy exists precisely for the case where the notes' place is lost (§2.2, P6 §6). If it is the stale one, it declares C's slipped key, and its wallet's addresses never received a deposit. With the notes' place gone, the creator has no re-mint sheet. Her coins are then reachable only through another kit's copy. That is close to locking coins.

**Fix:**
- In P6 §5.1 (d), after "destroy this card": "both engraved copies (the one for the extras' place too), and every paper `create` printed for it: your kit notes (with the re-mint sheet and the no-`mr` sheet), each heir's kit notes and bag sheet; the re-run prints them again".
- In B6 §3.3's definition: "whose card (every engraved copy) and printed kit notes and bag sheets were destroyed …".
- Extend the B6 TRACE re-make row only as data: the re-run's kit notes carry the new digest, which differs from the first run's.

### Minor

- **SB6-M1. P6 §5.1 (d)'s "Engrave from its prints" can produce a second root plate.**
  - **The problem:** the re-run prints "root 1's plate: engrave this ms1 string" again. Read literally, "engrave from its prints" includes it, which leaves two plates of the root. The destroy line's "every plate of it but the one that passed T8" usually removes one, but only if T8 was run on one plate.
  - **Fix:** "engrave the heir plates, mk1 plates and extras from its prints; engrave no new root plate (keep the one that passed T8)", as §5.2 already says for its own branch.

- **SB6-M2. §5.1 (d)'s first check blames the plate when the signer is the likelier fault.**
  - **The problem:** "if it is not X, the plate or words you gave in `--seeds` are not this signer's seed; stop, change nothing, and find the seed's right plate or words". The common cause is a key exported from the wrong signer (another seed of the user's). Read alone, the sentence suggests C's plate is wrong, and that plate may be the only backup of a seed that holds other coins. "Change nothing" prevents any destruction, so this fails safe.
  - **Fix:** "the signer you exported from does not hold that seed with no passphrase, or the plate is not that seed's: keep both, find which signer shows fingerprint X with no passphrase, export from it and re-make".

- **SB6-M3. T20's new sentence, read alone, can push a seed that really has its own passphrase into an unnecessary re-make.**
  - **The path:** a user lists such a seed in `--seeds` by mistake, against the placeholder's qualifier. `verify` then says "if seed N has one, leave it out", while T20 says never. P6 §5.1 (d)'s second sub-bullet re-makes the card, destroying and re-engraving the heir plates, although the card is already right. The re-run gives the same strings, so nothing is lost.
  - **Fix:** "Never leave out of `--seeds` a seed that has no passphrase of its own to make this line pass". In (d)'s second sub-bullet: "if the key you gave `create` was exported with the passphrase you mean to keep, the card is right: give that seed by its record only and rehearse it (§11)".

- **SB6-M4. "Nothing on a plate or in the notes says which plate is which root's" is not quite true, and the try-each loop can false-pass.**
  - **Where:** B6 §2.2 and §7 item 16(a).
  - **What is true:** a plate's words 1 and 2 carry its mask: word 1's place minus 0 gives the top 7 bits, and word 2's place divided by 8 gives the low 8. The notes list each root's letters.
  - **The false pass:** the sheet's loop (P6 §9 step 4) stops at the first plate whose word-1 check passes. A wrong plate passes about 1 time in 16 for each letter, so a one-letter root's wrong plate passes 1 time in 16. The user then loads an unrelated seed onto a new signer. Both plates stay and the paper is re-derivable, so nothing is lost. This is SB5-M1's carried half, now reached through B6's new loop.
  - **Fix:** in the sheet, "a plate is root N's only if every letter the notes list for root N passes on it", plus the hand mask reading (or an index of plate places in the notes).

- **SB6-M5. The root-plate note's exception is narrower than the first-card definition.**
  - **The mismatch:** the note says "a re-run at that sitting, after a failed check … is the same first card". B6 §3.3's definition covers a T8 or T20 re-make with no same-sitting condition. A user who re-makes the next day is told by the note never to give the plate to `create`. They then do nothing, which fails safe.
  - **Fix:** align the two: either the note drops "at that sitting", or the definition and P6 §5.1 (d) say "at this sitting".

- **SB6-N1 (Nit).** P6 §3 step 7's "keep the plates apart … in the order the notes list the roots" names no way to record that order on or near a plate. Given SB6-M4's fix, the order is not needed.

**On the brief's two questions.**
- **The neutral label.** Read alone, it still keeps the plate ("keep it") and keeps it off every signer and online device ("never load it on a signer or online device", which also covers a codex32 import). The empty-wallet reason is implicit in "may hold funds at nonstandard derivation paths", and the root-plate note and P6 §6 state it. An heir reaches the plain meaning through recipe step (4) and P6 §13 step 3, both of which quote the label whole.
- **The no-`mr` sheet.** It is safe to follow literally:
  - its only loads come after the word-1 check, onto new signers, with no passphrase, never an heir's letters;
  - its only destroys are paper copies of derived words, and the root plate always stays;
  - the two-root loop keeps every plate and defers doubt about the passphrase until every plate fails.

**Critical 0 / Important 1 / Minor 5** (plus 1 Nit)
