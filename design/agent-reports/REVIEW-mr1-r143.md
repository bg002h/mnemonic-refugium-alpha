# REVIEW-mr1-r143: §9 Q43 to Q45 and the ms1 restore note

## Scope

- **The change.** I read `git diff 6605fdbf..HEAD --
  design/SPEC_refugium_mr1.md` (commits d54709aa and c8907657). It adds
  §9 Q43 to Q45 (L15150-15194), the *ms1 restore note* bullet under §7
  `create`'s "Texts the spec leaves open" (L11882-11907), and a
  reference to that note in `create`'s kit paragraph (L11440-11441). I
  also read the supporting
  `design/agent-reports/FACTCHECK-mr1-codex32-kitnote.md`.
- **Authoritative sources.** I checked these myself and did not rely on
  the fact-check's summaries:
  - BIP-93, current text from `bitcoin/bips` master
    (`bip-0093.mediawiki`): the `ms32_polymod` code and constant, the
    "Master seed format" section and Backwards Compatibility.
  - The BIP-39 English list, taken from the rust-bip39 2.2.2 crate
    source (2048 words, sha256 `2f5eed53…4dbda`).
  - mnemonic-secret at `8fef227`: `consts.rs`, `envelope.rs`
    (`dispatch_payload`, `payload_wire_bytes`, `package`), and ms-cli
    `main.rs` / `encode.rs`.
  - Coldcard firmware at `3e32e32`: `shared/stash.py` L64-101,
    `shared/codex32.py` L183-203, `shared/flow.py` L449-480,
    `shared/seed.py` L280-315 and L1590-1645, `shared/decoders.py`
    L23-27, `shared/actions.py` L1514-1525.
- **End-to-end check.** I wrote an independent script with BIP-93's
  checksum code as published, a bech32 5-bit packer, and BIP-39 from
  its definition. It encodes `0x00 ‖ entropy`, then decodes the result
  using the note's recipe *literally*: drop 9, drop 13, read 5 bits a
  character, take whole bytes, check that byte 0 is 00, then BIP-39
  English. Results:
  - Entropy `7f`×16 gives `ms10entrsqplh7lml0alh7lml0alh7lml0als5cclar2zmksh6`.
    That is identical to the fact-check's string and decodes to "legal
    winner thank year wave sausage worth useful legal winner thank
    yellow", the official BIP-39 vector.
  - Zero entropy gives ms-codec's canonical vector
    `ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f`, and its words
    are "abandon … about".
  - The `80`×32 entropy gives the 24-word BIP-39 vector "letter advice
    … bless".
  - One random 16-byte entropy and one random 32-byte entropy both
    round-trip, and every checksum verifies.

  The recipe is correct for a `0x00` English plate of 12 or 24 words.
  The bits left over are 4 (12 words) and 1 (24 words). For the
  `0x02` forms they are 1 and 3.
- **Consistency.** I read §1a's ms1 paragraph (L3925-4075, covering
  the `0x00` language rules, the consent line and the refusals), §5c's
  seed-input paragraph (L7650-7700) and "Which language typed words are
  in" (L6614), and §5c's English-table rule (L6598-6613). I read §7
  `create`'s kit paragraph (L11426-11470) and its "Texts the spec
  leaves open" (L11865-11925), the status-block Build impact entries
  (latest at L3650-3796), and the refugium-wallet UI spec
  §14 items 2, 7, 11 and 13. I also read that repo's FOLLOWUPS entries
  and the app plan's §9 item 6 (read-only).
- **Attribution.** "ruling" appears only in Q44's "no ruling needed" and
  in a companion id. "owner" appears once, in Q43 (M-5 below). Brian is
  not named, and no model ID appears.
- **Line lengths.** No added line is over 78 characters (checked by
  script over the diff's added lines).
- **Line numbers** are those of the spec at HEAD (c8907657).

## Verified correct

- An ms-codec single seed plate starts `ms10entrs`: HRP `ms`, `1`,
  threshold `0`, id `entr` for both the `0x00` and `0x02` forms
  (`single_tag`), and share `s`. It ends with a 13-character checksum
  (`CHECKSUM_LEN_SHORT`). The payload is `00 ‖ entropy` or
  `02 ‖ lang ‖ entropy`, packed into 5-bit symbols MSB-first with zero
  padding. So "drop the first 9 and the last 13" is right for every
  single, and so is "drop the few bits left over".
- Coldcard stores an `ms` codex32 secret as a raw master secret
  (`stash.py` L82-85, `nv[0] = len(seed)`, the same marker as the
  `master_secret` branch L95-101). It accepts `ms` strings of 48, 74 or
  127 characters only (`codex32.py` L193-194). mr's plates are 50, 56,
  62, 69 or 75 characters (`0x00`) and 51, 58, 64, 70 or 77 (`0x02`),
  so none of them is accepted.
- Standard SeedQR uses 0-based, zero-padded 4-digit indexes. Coldcard's
  decoder (`decoders.py` L23-27) reads 4-digit groups into
  `wordlist_en[int(n)]`.
- Q43's pointer to the app plan's "§9 item 6" is right: plan §9
  "Decisions for Brian" item 6 covers the case where the hot-child
  change slips. The plan's §8 risk 6, about Jade, is a different list.
- Q44's premise is right as far as it goes: §5c gives every
  `--seeds` verb, `verify` among them, `--passphrase <n>=…` and the
  prompt (L7671-7673).

## Critical

None.

## Important

### I-1. The note covers only 12- and 24-word seeds, and Coldcard's menu is misnamed for the others

- **Where:** L11889 ("Import Existing > 12 Words or 24 Words") and
  L11897-11899 ("16 bytes for 12 words, 32 for 24", "the first 4 or 8
  bits").
- **Why:** mr accepts 15-, 18- and 21-word seeds. §1a L3934-3936 takes
  entropy of 17, 21, 25, 29 or 33 bytes, and §5c L6696-6697 gives the
  chosen-bit caps for 21, 18 and 15 words. A kit can therefore hold a
  15-, 18- or 21-word plate, and for those plates the recipe states the
  wrong byte count and checksum width.
- **Coldcard:** `flow.py` L449-452 offers "12 Words", "18 Words" and
  "24 Words". It has no 15- or 21-word import, and `stash.py` L89
  stores only 16, 24 or 32 bytes. The note omits 18 and does not warn
  that a 15- or 21-word seed cannot go on a Coldcard at all.
- **Fix:** In the recipe, write "the rest is the seed's entropy (16,
  20, 24, 28 or 32 bytes for 12, 15, 18, 21 or 24 words); add its
  checksum bits (the first entropy-bits/32 bits of its SHA-256: 4 for
  12 words … 8 for 24)". For Coldcard, write "Import Existing > 12, 18
  or 24 Words; a Coldcard takes no 15- or 21-word seed". Alternatively,
  print only the line for the word counts the kit's plates actually
  have.

### I-2. The recipe gives the wrong words for a `0x00` plate kept with `--seed-language`, and the `02` sentence leaves the reader stuck

- **Where:** L11896-11902.
- **Why (the `0x00` case):** §1a L3939-3966 says an older `0x00` plate
  may hold any language's entropy. `create` keeps such a plate with
  `--seed-language <n>=<lang>` and writes the matching kit note. The
  restore note, printed in the same kit, tells the reader to read a
  `00` plate "in the BIP-39 English list". That yields the English
  words of the same entropy. §1a L4033-4034 calls those "another seed,
  with other keys". So the note contradicts the kit's own
  `--seed-language` note.
- **Why (the `02` case):** "A first byte of 02 means a seed in another
  list, named by the next byte" has three problems:
  - It does not say that the entropy starts at the third byte.
  - It does not say how a byte names a list.
  - It is wrong for language byte 0, which is English. mr accepts
    `0x02` with language 0 … 9 (§1a L3937).
- **Fix:** For a `00` plate, write "a word's place in the BIP-39
  English list, unless this kit's notes name another list for this
  plate". For an `02` plate, write "If the first byte is 02, the
  second names the seed's list (this kit's notes name it), and the
  entropy starts at the third byte; read the places in that list,
  never in English". Alternatively, have `create` print the list name
  per plate.

### I-3. The last word cannot be done by hand, and the note says only that *checking* needs a computer

- **Where:** L11898-11903.
- **Why:** The recipe's step "add its checksum bits (the first 4 or 8
  bits of the entropy's SHA-256)" cannot be done by hand. It is the
  last word's low 4 or 8 bits, not a check. "Checking the plate's
  checksum and the last word's checksum bits needs a computer" implies
  the by-hand path produces all twelve or twenty-four words. In fact it
  produces every word but the last, plus only the last word's top 7
  bits (12 words) or 3 bits (24 words).
- **Coldcard:** Coldcard already offers only the valid final words
  (`seed.py` L286-304: 128 choices for 12 words, 8 for 24). Exactly one
  of them falls in the index range those top bits fix.
- **Fix:** Replace the step with "the last word's place is the
  remaining 7 bits (12 words) or 3 bits (24 words) followed by 4 or 8
  checksum bits from the entropy's SHA-256, which needs a computer;
  without one, a signer that lists the valid last words (a Coldcard
  does) shows exactly one whose place starts with those bits". Then
  keep "Checking the plate's checksum needs a computer". Generalise the
  bit counts per I-1.

### I-4. No status-block entry or Build impact for a new `create` print

- **Where:** The diff touches only §7 (L11440-11441, L11882-11907) and
  §9 (L15150-15194). The status block's latest entry is L3650-3796.
- **Why:** The ms1 restore note is a new print in every kit that holds
  an ms1 plate, and `upgrade` inherits it (§7 "How `upgrade` runs",
  L12206-12210). Every earlier fold that adds or changes a print
  records it under a status-block entry with "No wire change" and a
  numbered **Build impact**. For example, the r141 fold's Build impact
  (5) and (6) name the tests and "the toolkit manual `45-mr.md` in
  lockstep". This fold records none of that, so the build thread has
  no pointer to implement the note, test it, or mirror it in the
  manual.
- **Fix:** Add a status-block entry, "§9 Q43 to Q45, reviewed at r143
  and on". It should give:
  - The fold.
  - "No wire change".
  - Build impact:
    - (1) `create` (and `upgrade`) print the ms1 restore note once in
      the notes of every kit that holds an ms1 plate.
    - (2) a test that pins its text.
    - (3) the toolkit manual `45-mr.md` in lockstep.
    - (4) none for Q43 (open) or Q44 (the existing
      `mr-m11-passphrase-prompt`).

## Minor

### M-1. The character counts break on a grouped or upper-case plate

- **Where:** L11893-11895.
- **Why:** `ms encode` prints the engraving card grouped (`encode.rs`
  L83-93, a group size and a separator). §5c L7658-7660 reads a plate
  "without its whitespace and hyphens, its case as typed". BIP-93 says
  upper case SHOULD be used for handwritten strings, and the UI spec's
  plates are engraved. "Drop the first 9 characters (`ms10entrs`)" and
  the lower-case alphabet with "q = 0" both assume an ungrouped
  lower-case string.
- **Fix:** Add "ignoring spaces and hyphens, upper or lower case
  alike" after "By hand:".

### M-2. The SeedQR sentence has no context or action, and only a Coldcard Q scans

- **Where:** L11903-11905.
- **Why:** mr's plates carry no QR. Per the UI spec §14 item 13, "mr1
  has no QR text yet", and the ms1-plus-SeedQR layout is the app's
  SeedHammer plate (§14 item 8). An mr kit note that says "a signer
  that scans Standard SeedQR … takes each English word as its place …
  as 4 digits" tells the heir neither what to scan nor what to do with
  the digits. Making a QR from words by hand is impractical, and doing
  it on a computer puts the seed online.
- **Coldcard:** "Scan QR Code" is behind `version.has_qr`
  (`flow.py` L453-454), which only the Q has.
- **Fix:** Make the sentence conditional: "If a plate also carries a
  Standard SeedQR, a signer that scans one (SeedSigner, Coldcard Q)
  loads the English words from it; its digits are each word's place,
  counting from 0, as 4 digits ('12' as 0012)". Alternatively, drop the
  sentence until mr has QR text.

### M-3. A section reference is printed inside the user's text, and it cites the wrong section

- **Where:** L11901-11902, "never translate it (§5c)", which sits inside
  the quoted note. Also L11887, "the ms1 tool".
- **Why:** The text inside the quotes is what `create` prints, and a
  section number means nothing to an heir. The rule cited is §1a's
  "never type the English words of the same entropy: they are another
  seed, with other keys" (L4033-4034), not §5c's. Separately, "the ms1
  tool" is `ms decode` (ms-cli `main.rs` L84-87, binary `ms`), which
  also takes `--language` for an older `0x00` plate.
- **Fix:** Write "never type its English words: they are another
  seed", move "(§1a)" outside the quotes, and replace "the ms1 tool"
  with "`ms decode`".

### M-4. Q44 understates the build gap

- **Where:** L15172-15175.
- **Why:** "What is missing is the build's prompt for the read verbs"
  is incomplete. The M11 entry's Build impact (11) reads "the build
  adds `--passphrase` and the prompt" (L2368-2370), and UI §14 item 11
  says the build's `mr verify` takes no passphrase. The build lacks the
  flag too. Also, "should take the same way" is unclear for a library:
  a GUI cannot answer a terminal prompt.
- **Fix:** Write "what is missing is the build's `--passphrase` and
  prompt for the read verbs (build FOLLOWUPS
  `mr-m11-passphrase-prompt`); the library's `verify` takes a
  passphrase per input position, as `--passphrase <n>=…` does".

### M-5. Q43 attributes an ask to the owner that its source does not record

- **Where:** L15160-15161, "The UI thread reports the owner asking that
  this cover `--hot-on` too."
- **Why:** The UI spec's §14 item 7 and FOLLOWUPS
  `mr-gui-m0e-hot-child-public-record` list `--hot-on` as the app's
  ask. The owner's recorded words are "one hot seed" and a **shared**
  BIP-85 child (UI spec D13 and D14, Brian 2026-10-04 22:32 and 22:57;
  §14 item 2). `--hot-on` follows from that ruling, but no source the
  spec can cite has Brian asking for `--hot-on`.
- **Fix:** Write "Since the owner chose one shared hot child (UI spec
  D14, 2026-10-04 22:57), which mr shares through `--hot-on`, the
  change must cover `--hot-on` too." Alternatively, cite the verbatim
  message if one exists.

### M-6. Current BIP-93 makes every ms1 seed plate invalid, so the warning is not Coldcard's alone, and §1a's "16–64 bytes" is stale

- **Where:** L11890-11892 and Q45 L15176-15194. Also §1a L3925-3926
  (pre-existing).
- **Why:** BIP-93's current master-seed format says "The decoded master
  seed MUST be exactly 16, 20, 24, 28, 32, or 64 bytes". Its Backwards
  Compatibility section says "all other formerly valid 16-to-64-byte
  strings are now invalid". mr's payloads are 17 to 34 bytes, so any
  conforming BIP-93 decoder refuses them, not only Coldcard. A
  non-conforming or older decoder that took one would restore another
  wallet. §1a still says BIP-93 `ms` is "a raw BIP 32 master seed of
  16–64 bytes". Q45's "no ms1 spec change needed" holds for mr's note,
  but the ms1 thread may want to know that its strings are outside
  BIP-93's ms format.
- **Fix:**
  - Word the note as "Never use a signer's codex32 import (Coldcard's
    Import Codex32) on an ms1 plate: codex32's `ms` is a raw master
    secret, not words …".
  - Correct §1a to "of 16, 20, 24, 28, 32 or 64 bytes (BIP-93's
    current text; earlier revisions took 16–64)".
  - Note the point for the ms1 thread in Q45.

## Nits

### N-1. Double quotes nested inside a quoted note

- **Where:** L11905, `("12" as 0012)` inside the quoted note.
- **Fix:** Use '12'. This follows the single-quotes-inside-quotes
  convention (r138 N-1).

### N-2. "This plate's length" in a note printed once per kit

- **Where:** L11891-11892. The note appears once in a kit that may hold
  several plates.
- **Fix:** "it refuses these plates' lengths".

### N-3. Coldcard's "Import Existing" is only on a Coldcard with no seed

- **Where:** L11889. `flow.py` L474-478 (`EmptyWallet`). A Coldcard
  that already holds a seed imports words as a temporary seed, under
  "Import Words" (`seed.py` L1598).
- **Fix:** Add "(on a Coldcard with a seed, the temporary seed's Import
  Words)".

### N-4. The companion entries are not yet updated

- **Where:** Q43-Q45's companions. refugium-wallet `design/FOLLOWUPS.md`
  `mr-gui-m0e-hot-child-public-record`,
  `mr-gui-verify-passphrase-ruling` and `mr-gui-kit-note-codex32` still
  read "Companion: pending" and "Status: open".
- **Fix:** In that repo, set each Companion to this spec's §9 Q43, Q44
  and Q45. Close Q44 and Q45 there, citing the resolving commit, so
  the cross-repo convention's lockstep holds.

Counts (new findings): C / I / M / N = 0 / 4 / 6 / 4
