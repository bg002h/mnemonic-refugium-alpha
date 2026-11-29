# REVIEW-mr1-r144 — the r143 fold

## Scope

- **The fix.** I read `git diff c8907657..HEAD --
  design/SPEC_refugium_mr1.md` (commits 417d82c1 and f6ac7e00) against
  every r143 item and its proposed fix. I also read the whole change,
  `git diff 6605fdbf..HEAD`: §9 Q43 to Q45, §7 `create`'s *ms1 restore
  note*, §1a's BIP 93 length sentence, and the new status entry "The
  desktop app's spec asks, §9 Q43 to Q45".
- **Consistency.** I read §1a's ms1 paragraph (L3944-4100): the
  `--seed-language` kit note (L3977-3984), the consent line and its
  kit copy (L4041-4066), and `create`'s plate check (L4066-4072). I
  also read §5c "Other wordlists" (L6616-6631) and its passphrase rule
  (L7689-7700), §7 `create`'s kit paragraph (L11440-11470), §7 "How
  `upgrade` runs" (L12232-12236), and refugium-wallet
  `design/SPEC_ui_refugium_wallet.md` §4.6.1 (L630-645, read-only).
- **Sources.** I checked these myself:
  - BIP-93's text, scratch copy: L104-140 for the checksum code and
    L227 for "MUST be exactly 16, 20, 24, 28, 32, or 64 bytes".
  - The BIP-39 English list: 2048 words, sha256 `2f5eed53…4dbda`.
  - ms-codec at mnemonic-secret `8fef227`: `consts.rs`
    `MNEM_LANGUAGE_NAMES` L56-67, `CHECKSUM_LEN_SHORT` L26, and the
    length formulas L90-120; `payload.rs` `Payload::Mnem`.
  - ms-cli `main.rs` L85, where `ms decode --language`.
  - Coldcard firmware `3e32e32`: `shared/flow.py` L449-480 and
    `shared/seed.py` L280-316. The firmware has only the English
    wordlist (`bip39.wordlist_en`).
  - SeedSigner `src/seedsigner/views/tools_views.py` L293-450 ("Calc
    final word").
- **End-to-end check, using ms-codec itself.** I built a small binary
  against the local ms-codec 0.10.0 source. It encoded 200 random
  entropies (40 each of 16, 20, 24, 28 and 32 bytes) twice: as `0x00`
  plates and as `0x02` plates with language bytes 0 … 9. That gives
  400 plates. An independent Python script then checked each plate:
  - It verified the checksum with BIP-93's published `ms32_polymod`.
  - It decoded the plate by following the note *literally*. It grouped
    the plate in 4s with hyphens and wrote it in upper case. It then
    removed the spaces and hyphens, folded the case, and dropped 9
    characters and then 13. It read 5 bits per character from the
    alphabet as given and took whole bytes. It checked the first byte:
    for `00` the entropy follows; for `02` the next byte is the
    language, which matched the one encoded, and the entropy starts at
    the third byte.
  - It read 11-bit places and compared them with BIP-39 computed from
    its definition (checksum = the first ENT/32 bits of
    SHA-256(entropy)).
  - For the last word, it listed every valid last word by brute force
    over all 2048 words and kept the ones whose 11-bit place starts
    with the remaining bits.

  Results:
  - All 400 plates pass.
  - The plate lengths are 50/56/62/69/75 (`0x00`) and 51/58/64/70/77
    (`0x02`).
  - The remaining bits are 7/6/5/4/3 for 12/15/18/21/24 words.
  - There are always exactly 2^r valid last words, where r is the
    number of remaining bits. **Exactly one** of them starts with the
    remaining bits, and it is BIP-39's last word.
  - The leftover pad bits are always zero. By kind and entropy length
    they are: `0x00` 16 B: 4, 20 B: 2, 24 B: 0, 28 B: 3, 32 B: 1;
    `0x02` 16 B: 1, 20 B: 4, 24 B: 2, 28 B: 0, 32 B: 3.
  - The note's language order (0 English, 1 Japanese, 2 Korean,
    3 Spanish, 4 Chinese simplified, 5 Chinese traditional, 6 French,
    7 Italian, 8 Czech, 9 Portuguese) matches `MNEM_LANGUAGE_NAMES`
    exactly.

  **The by-hand recipe is correct for every single plate mr accepts.**
- **Attribution.** The added lines contain no "owner", "operator",
  "Brian" or model ID. The only "ruling" is Q44's "no ruling needed"
  and a companion id (N-4). The restore note, Q45 and the status entry
  mark the wording *default*.
- **Line lengths.** The longest added line is 78 characters, counted
  in characters by script over the diff's added lines.
- **Line numbers** are those of the spec at HEAD (f6ac7e00).

## Verdict on r143

| r143 | Verdict | Where at f6ac7e00 |
|------|---------|-------------------|
| I-1 | Fixed: Coldcard takes 12, 18 or 24 words, and a 15- or 21-word seed needs another signer. The entropy is 16 … 32 bytes for 12 … 24 words, and the checksum is the first 4 to 8 bits. | L11907-11908; L11921-11926 |
| I-2 | Fixed: a `00` plate is read in English "unless this kit's notes name another list for this seed". For `02`, the second byte names the list, the full list follows, and the entropy starts at the third byte. The note adds "Never write the words in another list". The residue is M-3 below. | L11916-11921 |
| I-3 | Fixed: the last word is short by 7, 6, 5, 4 or 3 bits, and the rest of its place is a checksum that needs a computer. Without one, the reader takes the one valid last word that starts with those bits (verified above). The residue is M-2 below. | L11923-11927 |
| I-4 | Fixed: there is a status entry with (1) `create` and `upgrade` print the note in every kit with an ms1 plate and in no other, (2) a test, and (3) `45-mr.md` in lockstep. Q44 adds no work. `upgrade` inheriting the print is consistent with "How `upgrade` runs" (L12232-12236). It lacks the words "No wire change" (N-1). | L3798-3815 |
| M-1 | Fixed: "ignore spaces and hyphens, read upper and lower case alike". | L11911-11912 |
| M-2 | Fixed: the SeedQR sentence is conditional, "Where a plate carries a Standard SeedQR", and names SeedSigner and Coldcard Q. | L11928-11931 |
| M-3 | Fixed: the note no longer contains a section number, and "the ms1 tool" now reads `ms decode`. "never type its English words" became "Never write the words in another list", which is equivalent. | L11906; L11920-11921 |
| M-4 | Fixed for the flag: "the `--passphrase` flag and the prompt for the read verbs". The new library sentence raises M-4 below. | L15199-15202 |
| M-5 | Fixed: the sentence is now "It should cover `--hot-on` too, since all setups share one hot child (UI spec §4.6.1)". The owner attribution is gone. §4.6.1 does record the shared child, but see N-3. | L15186-15187 |
| M-6 | Partly fixed. (a) The note says "or any codex32 import" (L11908-11911). (b) §1a now says "16, 20, 24, 28, 32 or 64 bytes", which matches BIP-93 L227 (L3944-3945). (c) Not folded: Q45 still says "no ms1 spec change needed" (L15206), with no word for the ms1 thread that its single strings lie outside BIP-93's current `ms` format. See M-5 below. | L3944-3945; L11908-11911; L15206 |
| N-1 | Fixed: '12' as 0012. | L11931 |
| N-2 | Fixed: "these plates' lengths". | L11910 |
| N-3 | Moot: the note no longer names Coldcard's menu path. It says "the signer's import by words". | L11906-11907 |
| N-4 | Out of this repo's scope, since it concerns refugium-wallet `design/FOLLOWUPS.md`. Read-only, at refugium-wallet `319d28d`, all three entries still read "Companion: pending" and "Status: open" (L40-41, L49-50, L58-59). Q44 and Q45 are closed here, so the lockstep is still owed in that repo. | — |

## Checks asked for

- **The last-word sentence.** It is correct. For 12, 15, 18, 21 and 24
  words, the remaining bits are 7, 6, 5, 4 and 3, and the checksum is
  4 to 8 bits. Among the valid last words, the remaining bits fix
  exactly one, for every word count. I checked this by brute force over
  400 plates, not just by argument. The argument: each prefix of the
  remaining bits has exactly one checksum completion.
- **The language byte order.** It matches ms-codec `consts.rs` L56-67
  element for element.
- **"drop the few bits left over".** It is correct. The leftover bits
  are 0 to 4, and always zero bits. "Few" includes none (N-2).
- **"unless this kit's notes name another list for this seed".** It
  matches in substance. `create` puts three prints in the notes of
  every kit that holds such a seed:
  - the `--seed-language` note (L3977-3984);
  - the consent line, "seed <n> is a <language> BIP-39 phrase"
    (L4041-4066);
  - the letter line, "letter I: word 1 <word>, indexes … of the
    <language> list" (L6622-6627).

  But the heir has to tie these prints to the plate in hand (M-3).
- **`upgrade` prints kit notes.** Yes. `upgrade` is `create` over the
  md1 "and every other rule, refusal and print is `create`'s"
  (L12232-12236). So the Build impact's "`create` and `upgrade`" is
  right.
- **Coldcard "takes 12, 18 or 24 words".** Right: `flow.py` L449-452,
  `ImportWallet`. The claim leaves out that Coldcard takes English only
  (M-1).
- **"any codex32 import".** Right. A BIP-93 decoder reads `ms` as a
  raw master seed and must refuse mr's 17-to-34-byte payloads (BIP-93
  L227). A decoder that took one would derive another wallet.
- **Q43 "(UI spec §4.6.1)".** The section exists and says "Its one seed
  is the shared hot child" (L632-634). Its wording differs a little
  from Q43's (N-3).
- **Q44's library sentence.** See M-4.

## Critical

None.

## Important

None.

## Minor

### M-1. The note sends every seed to a Coldcard's word import, which takes English words only

- **Where:** L11906-11908. The note says "use the signer's import by
  words (a Coldcard takes 12, 18 or 24 words; …)".
- **Why:** The note goes into every kit that holds an ms1 plate,
  including kits whose seed is Japanese, Spanish, and so on (`0x02`,
  or `0x00` kept with `--seed-language`). Coldcard firmware `3e32e32`
  has only `bip39.wordlist_en`, and its word-import menu offers English
  words only (`seed.py` L280-316). The consent line printed in the same
  kit lists the English-only signers: Trezor, Jade, SeedSigner and
  Sparrow (L4044-4046). It does not list Coldcard. So the restore note
  is the kit's only mention of Coldcard, and it reads as if a Coldcard
  will take any seed.
- **Fix:** Write "(a Coldcard takes 12, 18 or 24 English words; a 15-
  or 21-word seed, or one in another list, needs another signer)".
  Optionally, add Coldcard to the consent line's English-only list
  with its source.

### M-2. "The signer's list of valid last words" assumes a feature most signers lack

- **Where:** L11926-11927.
- **Why:** Coldcard does list the valid final words: 128 for 12 words,
  grouped by first letter, and 32 or 8 for 18 or 24 words (`seed.py`
  L286-316). SeedSigner's word entry does not list them. Instead, its
  Tools menu has "Calc final word" with "Coin flip entropy", which
  takes exactly the remaining 7 or 3 bits and computes the last word
  (`tools_views.py` L320-450). An heir whose signer has neither has no
  by-hand path, and the note does not say so.
- **Fix:** Write "without one, take from the signer's list of valid
  last words, where it has one (a Coldcard does), the one word whose
  place starts with those bits, or enter those bits in its final-word
  tool (SeedSigner's Calc final word, as coin flips)".

### M-3. For a `0x00` plate in another list, the note does not say how to tie the kit's notes to the plate, and `ms decode` reads it in English

- **Where:** L11905-11906 ("`ms decode`") and L11916-11917 ("unless
  this kit's notes name another list for this seed").
- **Why:** The kit's prints that name the list each identify the seed
  differently:
  - The `--seed-language` note says "give this plate as …" (L3979),
    with no letter.
  - The consent line says "seed <n>" (L4044), the creator's run
    position, which means nothing to an heir.
  - Only the letter line names both the letter and the list: "letter
    I: word 1 <word>, indexes … of the <language> list" (L6622-6627).

  In a kit with two ms1 plates, "for this seed" leaves the heir to
  work out which print belongs to which plate. Separately, `ms decode`
  of such a plate prints the English words unless it is given
  `--language` (ms-cli `main.rs` L85). Those are the other seed that
  the note warns against.
- **Fix:** Write "… read in the BIP-39 English list unless this kit's
  notes name another list for this plate's letter ('letter <L>: …
  of the <language> list'; then `ms decode --language <language>`)".
  Also add the seed's letter to the `--seed-language` kit note ("give
  the plate of letter <L> as …").

### M-4. Q44's new library sentence contradicts §5c and cites an API the spec does not define

- **Where:** L15201-15202. The sentence says "The library's `verify`
  takes the passphrases as an argument, one per seed, as `create`
  does."
- **Why:**
  - §5c keys passphrases **by input position**, not by seed: "for the
    n-th seed given", grouped through the derived seed so that a plate
    and its words count once (L7689-7700). "One per seed" is a
    different rule.
  - The spec defines no library signature for `verify` or `create`,
    so "as `create` does" has no source.
  - The sentence is Claude's reading, and it carries no *default*
    mark.
- **Fix:** Write "The library's `verify` should take the passphrases
  as an argument keyed as `--passphrase <n>=…` is (by input position,
  §5c), since an app cannot answer a terminal prompt (*default*)".

### M-5. (Carried, r143 M-6 (c)) Q45 still says "no ms1 spec change needed" without the BIP-93 point

- **Where:** L15206.
- **Why:** BIP-93 L227 now says the decoded master seed MUST be 16, 20,
  24, 28, 32 or 64 bytes. The payloads of ms-codec's single plates are
  17 to 34 bytes, so every ms1 seed plate is an invalid BIP-93 `ms`
  string. That fact belongs to the ms1 thread. It is not an mr change.
- **Fix:** Append "(the ms1 thread may note that BIP-93's current text
  allows only 16, 20, 24, 28, 32 or 64-byte `ms` seeds, so ms1's
  single strings are outside BIP-93's `ms` format, r143 M-6)".

## Nits

### N-1. The status entry omits "No wire change"

- **Where:** L3804-3815.
- **Fix:** Add "No wire change." before **Build impact**, as the
  earlier entries do and as r143 I-4's fix asked.

### N-2. "drop the few bits left over" includes none

- **Where:** L11915.
- **Why:** The count is 0 for an 18-word `0x00` plate and for a
  21-word `0x02` plate. The recipe still works there, but "few" can
  make an heir look for bits that are not there.
- **Fix:** Write "drop the 0 to 4 bits left over (all 0s)".

### N-3. "all setups share one hot child" is broader than UI spec §4.6.1

- **Where:** L15186-15187.
- **Why:** §4.6.1 L632-641 says the app's one seed is the shared hot
  child, but "only the first setup carries `--hot-child`". Later
  cheap-wallet-only setups mint with no child, and a later hot seat
  shares it through `--hot-on`.
- **Fix:** Write "since the app keeps one hot child for every setup
  (UI spec §4.6.1)".

### N-4. "no ruling needed" in a closure of Claude's

- **Where:** L15194.
- **Why:** The phrase claims no ruling, so attribution is not broken.
  But the spec reserves "ruling" for the owner's decisions.
- **Fix:** Write "no decision needed". Keep the companion id
  `mr-gui-verify-passphrase-ruling` as it is.

Counts (new findings): C / I / M / N = 0 / 0 / 5 / 4 (M-5 carried from
r143 M-6)
