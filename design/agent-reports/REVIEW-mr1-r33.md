# REVIEW mr1 r33 — r32 + Q20 fold (b6aa132)

Target: `design/SPEC_refugium_mr1.md` at b6aa132 ("Fold r32 findings and close Q20 (ms1 framing confirmed)").
Scope: verification of every r32 finding; the diff HEAD~1..HEAD and all text it touches; the Q20 ms1 text,
the "Other wordlists" paragraph and the language-aware merge, checked against BIP-39 and the ms-codec source.
Owner rulings in §9 are fixed and not re-litigated. Deferred work in `design/DRAFT_refugium_rotation.md` is out of scope.

Grading: Important = reachable by a user following printed instructions and causing lost funds, a re-issued
stolen key, or failed recovery.

(Written incrementally; sections are appended as the review proceeds.)

## Part 1 — r32 findings: fixed?

The left column holds r32 ids. Each "See" points to an r33 finding in Part 2.

| r32 | Fixed? | Notes |
|---|---|---|
| I-1 | Yes in the minting rule | §1a, §5c, §7 `upgrade` and Q26 now skip extras only for keyed seats, and the new vector is right. But the recovery the skip relies on has no seating rule: no step of §5c's precedence, `verify` or `export` fills a seat from the Pubkeys TLV. See I-1. |
| M-1 | Yes | Every `create`/`upgrade` prints the keep-old-extras line, gated on nothing. §4, §5c, §7 and §7a agree, and the hot-child-history print now names card, plates and extra plates. |
| M-2 | Yes, with nits | `--lockup-no-window` is repeated for a row created with it, the loop is bounded, and the kit notes list per-row consents. The wording has gaps. See N-4. |
| M-3 | Yes, with a nit | The covering reason leads, the migration clause is gone, and a hot-`off` row prints only the retired text. The heir-only addendum is keyed on "owner cold key", a role-derived notion `address` cannot compute from the card. See N-3. |
| M-4 | Yes | §7, §7a and Q22 name a row that keeps the path locked or `off`, or a card without those keys, with the steps, and `address` lists qualifying rows. |
| M-5 | Partly | The per-seed rehearsal does catch a wrong-seat plate. On a card written with `--no-fingerprints`, though, it fails every correct set, because `verify` requires each seed-supplied seat to be confirmed. See M-1. |
| N-1 | Yes | |
| N-2 | Yes | |
| N-3 | Yes, with a nit | See N-5. |
| N-4 | Yes | "places printed for each" appears in §4, §5c and §7a. |
| N-5 | Yes | The line is conditional ("if it minted any"; "; store this set's…" only when this command minted extras). |
| N-6 | Yes | §6 and §10 point to §7a step (2). |

## External facts checked (authoritative sources)

- **ms-codec** (crate 0.9.0 source, which has the same decode surface as 0.10.0 per the Q20 recon): `consts.rs` has `MNEM_PREFIX = 0x02`, `MNEM_LANGUAGE_NAMES` (0 = english … 9 = portuguese), `VALID_MNEM_STR_LENGTHS` 51/58/64/70/77, `PREIMAGE_PREFIX = 0x03` with `TAG_HASH`. `envelope.rs` maps threshold `'2'..'9'` to `IsShareNotSingleString`. `decode.rs` returns a `hash`/0x03 single without error, and `payload.rs` rejects language ≥ 10 (`MnemUnknownLanguage`). CHANGELOG 0.3.0 (2026-06-01) introduced `mnem`: "a non-English mnemonic could only be backed up as raw `entr` entropy" before it. §1a's Q20 text matches the source, except for the legacy point in M-3.
- **BIP-39 wordlists** (`bitcoin/bips` master, all ten lists downloaded):
  - English, Korean, Italian and Portuguese are in code-point order.
  - French is sorted once accents are stripped. Spanish (11 inversions), Czech (1) and Japanese (28) are sorted in their own collation, not by code point.
  - Chinese simplified and traditional are **not sorted** (both start with 的).
  - Simplified and traditional Chinese share **1,275 words at identical indices**. English and French share **100 words at different indices**. `bip-0039-wordlists.md` says Spanish shares no word with any list.
  - The §5c English block table was re-verified: first/last words are correct, and 707 words start with their block's letter. The letter = ⌊index₁/128⌋ = the entropy's top 4 bits in every language. The "Other wordlists" paragraph wisely makes no sortedness claim.
  - BIP-39 requires NFKD, and Japanese display uses U+3000, which NFKD maps to U+0020.
- **rust-bip39 2.2.2**: non-English lists sit behind cargo features (`all-languages`), not in `default`. Stored words are NFKD. `parse` can fail with `AmbiguousLanguages`.
- **Signers and non-English phrases** (firmware or wallet source):
  - Trezor `crypto/bip39.c` uses only `BIP39_WORDLIST_ENGLISH`.
  - SeedSigner `models/seed.py` raises for any non-English code ("TODO: Support other BIP-39 wordlist languages").
  - Jade `keychain.c` calls libwally with a `NULL` wordlist, which means English.
  - embit `bip39.py` defaults to the English `WORDLIST`.
  - Sparrow drongo `Bip39MnemonicCode` loads only `bip39-english.txt`.
  - Electrum `bip39_is_checksum_valid` is documented as "assuming English wordlist".

  So no signer the spec names accepts a non-English phrase. See M-2.

## Part 2 — Findings

### I-1 (Important): §5c seating precedence, §7 `verify` and `export`: no rule fills a seat from the card's Pubkeys TLV, yet the r32 I-1 fold now skips extra plates per keyed seat on the strength of it

**Section:** §5c "Precedence, per seat" (a)–(e); §7 `verify` ("fails only on a seat with neither (… no seed and no plate given)", "Every seed-supplied seat must be confirmed, by the card's fingerprint, by a plate … or by a device record"); §7 `export`'s seating count ("for each letter whose seats (a), (b), (d) and (e) left empty"). Relied on by §1a "Restored" ("or on a card that keys it", r32 N-1), by §5c survivability ("or on a card whose Pubkeys TLV keys that seat"), by the partially-keyed rule and its new vector, and by §7 `upgrade` ("the card needs no mk1 plates to recover").

**Defect.** Every recovery verb fills a seat only from (a) an mk1 plate, (d) a BIP-85 child, (b)/(e) a seed matched by fingerprint, or (c) a seed matched by letter. `verify` fails a seat that has "neither" a seed nor a plate. None of these rules says a seat whose xpub the card's Pubkeys TLV carries is filled from the card. None says a given seed of a keyed seat must derive that xpub. Nor does `verify` accept the TLV as a seat's confirmation. The r31/r32 folds made the TLV load-bearing: a keyed seat now gets **no** extra plate and no kit plate. md-codec itself does not fill the gap. Its `derive_address_missing_pubkey_for_partial_keys` test shows its derivation fails on a partially keyed card, so `mr` must merge TLV xpubs with seat-derived ones, and that merge is specified nowhere. A literal implementation of §5c and §7 therefore treats a keyed seat as empty. Before the fold this affected only fully keyed cards. The fold extended it to every seat of every partially keyed card, through a printed statement ("this card carries the xpubs of seats <keyed>: extra plates for seats <unkeyed> only").

**Failure scenario.** This is the r32 I-1 vector. The owner runs `mr upgrade` on a 2-of-3 md1 `wsh(multi(2,@0,@1,@2))` keyed for `@0`, with `creator:A,B,C`. `upgrade` prints "this card carries the xpubs of seats @0: extra plates for seats @1, @2 only", so the owner stores two extras and nothing for `@0`. Ms1 A burns. The heir runs `mr export --seeds B,C`. Precedence (a)–(e) leaves `@0` empty, since no seed or plate is given for it. `export` has no seating for it, derives no member, and recovery fails with A's xpub sitting on the card. The creator's own `verify --seeds B,C` at any kit also fails "seat 0, letter A: no seed and no plate given".

**Fix.** Add a step (a0) to §5c's precedence, run before (a): "a seat the card's Pubkeys TLV keys is filled by that xpub in every verb; a given plate or seed for that seat must derive the same xpub, or the verb fails (verify, member, address) or warns loudly (export, member --for-spend)". Add "or keyed by the card" to `verify`'s "neither" failure and to its confirmation list. Exclude keyed seats from `export`'s seating count. Extend the r32 I-1 vector: after minting, `verify --seeds B,C` and `export --seeds B,C` fill `@0` from the TLV and pass. A seed A that derives an xpub other than the TLV's fails.

### M-1 (Minor): §5c, §7 `create` checklist: the per-seed extra-plate rehearsal fails every correct set on a card without the Fingerprints TLV

**Section:** §5c (r32 M-5: one `mr verify <mr1> --seeds <every seed but L> --keys <the extra plates of seed L's seats>` per seed L); §7 `create` closing checklist; §6 "Unengraved sets"; §7 `verify` ("**Every seed-supplied seat must be confirmed** … `verify` fails otherwise … 'seats <list> not confirmed'").

**Defect.** In each run, the seats of the seeds other than L are filled by seeds and confirmed by nothing, since only L's extras are given. On a card with the Fingerprints TLV the fingerprints confirm them. But `create --no-fingerprints` exists (§7, r20 M6), and a creator-only set is exactly the shape that mints extras. On such a card, `verify` fails every one of these runs with "seats … not confirmed", whether or not the plates are right. So the printed read-back cannot pass for a correct set. It teaches the creator to ignore the failure, or to reach for `--accept-unconfirmed-seeds`-style reasoning, and then a real mis-engraving goes unnoticed.

**Failure scenario.** A creator-only 2-of-3 set is made with `--no-fingerprints` and `creator:A,B,C`. The checklist run for L = C, `verify --seeds A,B --keys <extra @2>`, fails "seats 0, 1 not confirmed". The same failure appears for L = A and L = B. The creator concludes the check is noise, stores the plates, and a plate engraved from `@1`'s line (r31 M-5) goes undetected. After ms1 C is lost, `export --seeds A,B --keys <plate labelled @2>` cannot seat `@2`. This needs a mis-engraving as well as the loss, so it is Minor.

**Fix.** Give **every** extra plate in each run: `mr verify <mr1> --seeds <every seed but L> --keys <every extra plate>`. Each seat other than L's is then confirmed by its own plate (a given seed must agree with it). A wrong-seat plate still leaves one of L's seats with no plate and no seed, so the run still fails as intended, and `verify`'s per-plate "plate k → seat @j" line still exposes the label mismatch. Alternatively, keep the current form and state that it applies only to a card with fingerprints.

### M-2 (Minor): §1a, §5c: non-English seeds (`0x02` plates, non-English words) are accepted by default, but no signer the spec names can load them, and `mr` never exports a key

**Section:** §1a "ms1 is not BIP 93's `ms`" (default (a): accept `0x02` and derive in the plate's language); §5c "Other wordlists"; §7a "Sweep on stock Core" step (4) ("Sign the PSBT on the signers that registered the member's policy … `mr` never exports a private key"); §5c "Making a lettered seed" (the device list).

**Defect.** A seat is spendable only through a signer that holds its seed. Every signer and wallet the spec names takes **English BIP-39 only** (source-verified above: Trezor, SeedSigner, Jade, embit/Specter, Sparrow, Electrum). The fold accepts a Japanese or Chinese seed silently and prints its letter and word 1 in that language. It never says that the seat can be signed for only by a signer that accepts that language. It also never warns about the one tempting workaround, which gives the wrong keys: typing the **English words of the same entropy**. That is another seed, as the fold itself notes. The signet rehearsal (§6 "Rehearse before mainnet") catches this at setup only if the owner runs it for every seat. An heir decades later meets it with no guidance.

**Failure scenario.** An owner's heir seed H is a Japanese phrase, backed up by ms-cli as a `0x02` plate. `create` accepts it, and the owner rehearses only the owner path. Years later the heir runs `export --seeds H`, which finds the funds. Every signer at hand refuses the Japanese words. A helper converts them to English by index, which yields a different seed, so the signer cannot sign. `mr` never exports a key, so recovery stalls until someone finds a non-mainstream tool (for example a BIP-39 page that exports an xprv into Core). No funds reach a stranger, and the rehearsal can catch it, so this is Minor.

**Fix.** For each given seed in a language other than English, have `create` and `upgrade` print: "seed <L> is a <language> BIP-39 phrase: no signer this spec lists accepts it; its seat signs only on a signer that takes <language> words. Never enter the English words of the same entropy: they are another seed". Make the rehearsal line name that seat explicitly. Consider requiring a consent flag (`--accept-non-english <n>`), which leaves default (a) intact for decode and recovery, and put the same warning in the kit notes for the heir.

### M-3 (Minor): §1a: `0x00` plates written by ms-cli before ms-codec 0.3.0 may hold a non-English phrase's entropy; `mr` derives them in English with no way to say otherwise

**Section:** §1a ("`0x00` ‖ entropy …, which ms-cli writes for an English phrase"); §5c merge on (entropy, language, passphrase).

**Defect.** ms-codec's CHANGELOG 0.3.0 (2026-06-01) says that before `mnem`, "a non-English mnemonic could only be backed up as raw `entr` entropy, losing which wordlist regenerates it". So `0x00` plates of Japanese, Spanish and other phrases exist from ms-cli 0.1–0.2. The fold describes `0x00` as English-only. `mr` derives such a plate in English, which is a different seed, and offers no per-seed language override.

**Failure scenario.** The owner gives `create` the Japanese words (so the card's fingerprint and xpub come from the Japanese seed). The heir kit holds that seed's old `0x00` ms1 plate. At the kit check the owner types the words rather than the plate, so nothing fails. Years later the heir gives the plate, which `mr` derives in English. Seat H's fingerprint matches nothing, and `export` cannot seat H. Recovery fails until someone guesses the language. This needs a legacy plate plus a check run on words rather than the plate, so it is Minor.

**Fix.** Qualify §1a: "ms-cli from ms-codec 0.3.0 on writes `0x00` only for English; an older `0x00` plate may hold any language's entropy". Add `--seed-language <n>=<lang>` for a `0x00` plate (and for words, M-4). When `create` is given non-English words, print "this seed's ms1 plate must be a `0x02` plate (ms-cli 0.3.0 or later): check it with `mr verify --seeds <the plate>`, not the words".

### M-4 (Minor): §5c merge and `--seeds` words: language detection is unspecified, and the (entropy, language, passphrase) key splits one seed in two when its words sit in two lists

**Section:** §5c "Recovery from seeds" (merge on "(entropy, wordlist language, passphrase) triples"); §5c "Other wordlists" ("or words in another BIP-39 list").

**Defect.** The spec accepts words in any BIP-39 list but never says how `mr` decides which list. BIP-39's lists overlap: simplified and traditional Chinese share 1,275 words **at identical indices**, so ≈0.34% of random 12-word Chinese phrases ((1275/2048)¹²) are valid in both. English and French share 100 words at different indices. rust-bip39's `Mnemonic::parse` refuses such input with `AmbiguousLanguages`. When both readings have the same indices, the sentence, entropy and BIP-39 seed are identical. Yet a merge keyed on language treats the phrase and its `0x02` plate (tagged the other Chinese variant) as **two seeds of one letter** with one fingerprint. That hits §5c's "two given seeds with one letter" refusal and the r26 M1 "a seed whose fingerprint is a seat's is a candidate for no other seat" logic.

**Failure scenario.** An heir gives a traditional-Chinese seed both as its `0x02` plate and as typed words that happen to use only shared characters. `mr` either stops on an unhandled ambiguity or tags the words as simplified. The merge then fails, and `verify`/`member` refuse with two seeds for letter L. The heir can recover by dropping one input, so this is Minor.

**Fix.** Merge on what determines the keys: the 64-byte BIP-39 seed (PBKDF2 of the NFKD sentence with the NFKD passphrase), or equivalently (NFKD sentence, passphrase). Keep the entropy only for the letter. Specify detection: accept words when exactly one list validates them (checksum included). When several do, accept silently if they give the same sentence, and otherwise refuse with "these words are valid in <lists>: add `--seed-language <n>=<lang>`".

### N-1 (Nit): §5c "Other wordlists": a lettered seed in another language has no creation route, and for Chinese the "index range" is unusable without a numbered list

The paragraph says the owner "chooses word 1 from that index range of that list". But every device §5c names for completing word 24 (Coldcard, BitBox02, Jade, SeedSigner, Passport, Krux) and Specter DIY work in English only (see M-2). The two Chinese lists are frequency-ordered, not sorted, so indexes 1024–1151 are no contiguous run of characters a person can find. The kit notes carry only the English table, so an heir reading a Chinese word 1 by hand cannot map it to a letter. **Fix:** say "make a lettered seed in English; a seed in another language keeps the letter its entropy gives". For such a seed, have `create` print the 128 words of its block in that list rather than only the index range.

### N-2 (Nit): §1a: derivation "from that sentence" should state BIP-39's normalization, and the implementation needs the bip39 crate's language features

BIP-39 derives from the NFKD sentence. Japanese words are displayed with U+3000, which NFKD maps to U+0020. rust-bip39 2.2.2 ships non-English lists only behind cargo features (`all-languages` is not in `default`). **Fix:** "words joined by U+0020, NFKD-normalized with the passphrase, per BIP-39", plus a test vector for one Japanese and one Spanish `0x02` plate against BIP-39 reference seeds.

### N-3 (Nit): §7 `address --compromised`, §7a: the heir-only addendum is keyed on "owner cold key", which is defined by `--role` and cannot be computed from the card

§5c defines an owner cold seed by roles (r27 M-1: "the creator's role lists its letter, no heir's role lists it"). The card records neither the roles nor which letter is the owner's, and `address` takes no `--role`. So the r32 M-3 addendum "when no remaining path of that row holds an owner cold key" cannot be computed by `address`. **Fix:** print, per remaining path of the row, the letters that satisfy it ("this row leaves only paths of keys <letters>: funds here pass to whoever holds them"). Or key the addendum on a mark the card does carry.

### N-4 (Nit): §7a step (2): the `--lockup-no-window` fallback text has an arbitrary "once", a cap the user may never have seen, and a clause its own preamble excludes

- "rerun (1) with a longer lead, once" names neither the lead to try nor why only once.
- "below the longest lead `current` printed" assumes `current` refused in step (1). When (1) succeeded, no cap was printed.
- The third fallback case, "the paths it compares are relative, so the row was created with `--lockup-no-window`", contradicts the preamble "at a row created without that flag". That case is already covered by the repeated consent.
- When the fallback takes `--lockup-no-window` for a row whose owner never consented at create, the owner is not told to compare the printed opening dates with the heir's deadline.

**Fix:**
- "rerun (1) at the longest lead `current --slot S --lead <max>` accepts".
- Drop "once".
- Drop the third case.
- Add "and read whether the owner path opens at least `--min-lead` before every other path; if not, move this row's funds by 'Moving to a new set'".

### N-5 (Nit): §7a step (1) and §7 `current`: the "ended" test does not pass `--min-lead` to `current`, and "ends within the heir's scan" is neither an answer nor a refusal

§7a says a row has ended when `current --slot S --lead <your --min-lead>` refuses. But r32 N-3 gave `current` its own `--min-lead` (default 30 days), which gates the L' it offers and the "ends within the heir's scan" line. An owner whose `address --min-lead` is not 30 days gets verdicts from two different thresholds. It is also unclear whether the e_hi "ends within the heir's scan" line comes with an epoch (an answer) or instead of one (a refusal), and step (1)'s "refuses only for the lead" depends on which. **Fix:** write the test as `current --slot S --lead M --min-lead M`, with M the owner's `--min-lead`. State that the "ends within the heir's scan" line is a refusal with no epoch.

### N-6 (Nit): §1a, §5c, Q20: the spec cites ms-codec 0.10.0, which is not on crates.io

The Q20 recon records crates.io `max_version` = 0.9.0. 0.10.0 is only in the source tree, and its changes are hashlock-API-only. A release of `mr` cannot depend on an unpublished crate. **Fix:** cite "ms-codec 0.9.0 or later (decode surface unchanged in 0.10.0)", or record the publish of 0.10.0 as a precondition.

## Items checked with no finding

- **Q20 framing against source.** Checked: `0x00`/`0x02`/`0x03` prefixes, payload and string lengths, language 0…9 (≥ 10 → `MnemUnknownLanguage`), id `entr` for both seed kinds, `hash` for preimages, a preimage decoding without error, threshold `'2'..'9'` → `IsShareNotSingleString`, and no master-seed error in ms-codec. All are correct. The master-seed refusal (via `inspect` plus the listed error kinds) covers CLN's 74-character strings and every 16-byte seed, which fail the length gate. The remaining undetectable window is stated correctly. Other errors (`TagKindMismatch`, `MnemUnknownLanguage`, `PayloadLengthMismatch`) fall through to "printed as ms-codec reports it", which is acceptable.
- **Seed letter in other languages.** ⌊index₁/128⌋ equals the entropy's top 4 bits for every list and every length. The table's first and last English words were re-verified. "I = indexes 1024–1151" is correct.
- **Same entropy in two languages = two seeds.** This is correct (BIP-39 hashes the sentence), and so is the resulting same-letter refusal (except for the identical-sentence Chinese case, M-4).
- **r32 M-1 prints.** §4 step (4), §5c, §7 `create`/`upgrade`, both order-of-a-move prints and §7a "Moving to a new set" (2) and (4) are consistent. Old extras stay at their own places, new ones go to their printed places, and nothing says "replace" or "beside".
- **r32 M-3 texts.** The covering reason is true at every row that keeps the hot path. A hot-`off` row prints only the retired text, and §7 and §7a match. "This card is never migrated" matches §7a's "Never on a compromised card".
- **r32 M-4.** The advice now excludes the owner's spending wallet unless it locks or drops the path. `address` lists qualifying rows, and Q22 matches.
- **Partial-key minting vector.** "0 kit mk1 plates + 2 extra plates" is consistent with the kit rule (the creator lists every seed) and the per-seat skip. No per-seed rehearsal line is printed for seed A, which has no extras.

## Tally

Critical: 0, Important: 1, Minor: 4, Nit: 6
