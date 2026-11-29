# REVIEW-mr1-r145 — the r144 fold

## Scope

- **The fix.** I read `git diff f6ac7e00..HEAD --
  design/SPEC_refugium_mr1.md` (commits 499eab3b and 77564bf0) against
  every r144 item and its proposed fix.
- **Consistency.** I checked the new texts against §1a's
  `--seed-language` kit note (L3978-3988), §5c "Other wordlists"
  (L6617-6631, the letter print "of the <language> list"), the plate
  label rule (L6704-6710, "engrave letter <L> as a plain label next to
  this ms1 plate"), §7 `create`'s ms1 restore note (L11905-11941), the
  status entry (L3797-3819) and §9 Q43 to Q45 (L15187-15225).
- **Attribution.** The added lines contain no "owner" or "operator"
  and no model ID. "ruling" appears once, inside the companion id
  `mr-gui-verify-passphrase-ruling` (L3801), which r144 N-4 told the
  fold to keep. Claude's choices carry *default* (the restore note,
  Q44's library sentence, Q45).
- **Line lengths.** No added line is over 78 characters (script over
  the diff, counted in characters).
- **Line numbers** are those of the spec at 77564bf0.

## Verdict on r144

| r144 | Verdict | Where at HEAD |
|------|---------|---------------|
| M-1 | Fixed: "a Coldcard takes 12, 18 or 24 English words; a 15- or 21-word seed, or one in another list, needs another signer". The optional consent-line addition was not made, which r144 allowed. | L11910-11912 |
| M-2 | Fixed: "use the signer's last-word tool where it has one: from a Coldcard's list of valid last words take the one word whose place starts with those bits, or give a SeedSigner's Calc final word those bits". See N-3. | L11932-11934 |
| M-3 | Fixed in both places. The restore note reads "unless this kit's notes give a language for this plate's letter (then decode with `ms decode --language <language>`)"; the kit note reads "give the plate of letter <L> as …", with <L> defined. See the consistency check below. | L11921-11923; L3983-3988 |
| M-4 | Fixed: "takes them keyed by input position, as `--passphrase <n>=…` is (§5c; *default*)". It matches §5c L7694. | L15204-15206 |
| M-5 | Fixed: Q45 drops "no ms1 spec change needed" and says "for the ms1 spec: BIP 93's current text allows only 16, 20, 24, 28, 32 or 64-byte `ms` seeds, so ms1's single plates, carrying 17 to 34 bytes, are outside BIP 93's `ms` format". The range is right: 0x00 gives 17 to 33 bytes, 0x02 gives 18 to 34. | L15211-15214 |
| N-1 | Fixed: "No wire change." ends the status entry. | L3818 |
| N-2 | Fixed: "drop the 0 to 4 bits left over (all 0s)". | L11920 |
| N-3 | Fixed: "since the app keeps one hot child for every setup (UI spec §4.6.1)". | L15193-15194 |
| N-4 | Fixed: "no decision needed"; the companion id is kept. | L15200 |

## Checks asked for

- **Kit note against restore note.** They agree. The kit note names
  the plate by its letter, and the plate carries its letter as a label
  (L6709), so an heir can match them. The kit note gives the language
  as `<language>`, and the restore note's "then decode with `ms decode
  --language <language>`" uses the same word. A `0x00` plate kept in
  English gets no kit note, and the restore note's default reads it in
  English. Both notes go in the notes of every kit that holds the seed.
  Consistent.
- **Status entry's Build impact.** Item (2) matches the kit note's
  wording ("give the plate of letter <L> as …"). Items (1), (3) and (4)
  read correctly after the renumbering. See N-2.
- **Wording.** The new sentences parse. One corruption of the
  restore note's lead-in, M-1 below.
- **Wrapping.** Added lines are all within 78 characters. See N-1 for
  one ragged line.

## Critical

None.

## Important

None.

## Minor

### M-1. The fold dropped the first two characters of the restore note's lead-in

- **Where:** L11905: `  - he ms1 restore note* (§9 Q45, *default*; facts checked in`.
  It was `*The ms1 restore note*` before the fold.
- **Why:** The italic is unbalanced, so a markdown renderer pairs that
  `*` with the next one (the `*default*` after it) and the emphasis
  flips for the rest of the item. A reader sees "he".
- **Fix:** Restore `  - *The ms1 restore note* (§9 Q45, *default*; …`.

## Nits

### N-1. The §1a rewrap left a short ragged line

- **Where:** L3990-3992: "given without `--seed-language` derives in
  English a master / fingerprint that no / seat has, and some seat's
  fingerprint is known …". The fold reflowed the text up to
  "fingerprint that no" and stopped, leaving a 19-character line.
- **Fix:** Join "fingerprint that no seat has, and some seat's" and
  reflow to 78 characters.

### N-2. Build impact (2) does not say `upgrade`

- **Where:** L3815-3816. Item (1) says "`create` and `upgrade`"; item
  (2) says only "the `--seed-language` kit note (§1a)". §1a makes both
  verbs add the note (L3981).
- **Fix:** Write "(2) `create` and `upgrade` name the plate's letter in
  the `--seed-language` kit note (§1a): …".

### N-3. The last-word sentence offers SeedSigner's tool for every length

- **Where:** L11932-11934. The tool takes 7 or 3 remaining bits (12 or
  24 words), per r144 M-2's source read. The sentence follows "7, 6, 5,
  4 or 3 bits" and points to it without that limit. The earlier clause
  says only a Coldcard needs another signer for 15 or 21 words.
- **Why:** An heir with a 15-, 18- or 21-word seed and a SeedSigner
  gets no hint that the tool does not fit.
- **Fix:** Write "or, for 12 or 24 words, give a SeedSigner's Calc
  final word those bits".

Counts (new findings): C / I / M / N = 0 / 0 / 1 / 3
