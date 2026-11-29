# REVIEW mr1 r34 — r33 fold (f377155)

Target: `design/SPEC_refugium_mr1.md` at f377155 ("Fold r33 findings (seat keyed seats from the card, non-English seed consent)").
Scope: verification of every r33 finding; the diff HEAD~1..HEAD and all text it touches; the new seating step (a0);
the md-codec partial-key claim checked against `descriptor-mnemonic/crates/md-codec`; mismatch refusal per verb;
`--accept-seed-language` and `--seed-language` at recovery; NFKD claims against BIP-39; the derived-seed merge;
the reworded compromised addendum, the `--lockup-no-window` rerun and the "ended" test.
Owner rulings in §9 are fixed. Deferred work in `design/DRAFT_refugium_rotation.md` is out of scope.

Grading: Important = reachable by a user following printed instructions and causing lost funds, a re-issued
stolen key, or failed recovery.

(Written incrementally; sections are appended as the review proceeds.)

## Part 1 — r33 findings: fixed?

The left column holds r33 ids. Each "See" points to an r34 finding in Part 2.

| r33 | Fixed? | Notes |
|---|---|---|
| I-1 | Yes, with gaps | Step (a0) now seats a keyed seat from the Pubkeys TLV in every verb. `verify` no longer fails it as "no seed and no plate given", the TLV confirms it, `export` leaves it out of the seating count, and the vector covers `--seeds B,C`. Three gaps remain. The mismatch refusal also runs in `export`, which contradicts `export`'s own "not refused, scans each candidate" rules (see M-1). "Same xpub" is not defined against the 65-byte TLV entry, and no vector gives the **correct** seed at a keyed seat (see M-2). On a fingerprinted card, whether a wrong seed for a keyed seat still fails `verify` is now ambiguous (see M-3). |
| M-1 | Yes | Each per-seed run passes every extra plate. I re-derived it: every unkeyed seat has an extra plate and every keyed seat is confirmed by the TLV, so a correct set passes on a `--no-fingerprints` card. A plate engraved from another seat's line still leaves one of L's seats without a key, or leaves a seed seat unconfirmed, so the run still fails. |
| M-2 | Yes, but the printed text is wrong | The consent flag, the warning, the kit note and the rehearsal line are all in place. The warning says Electrum takes English words only, which the Electrum source contradicts. See M-4. |
| M-3 | Partly | `--seed-language` exists and `create` checks the plate. Nothing records, for the heir, that a kit's `0x00` plate needs `--seed-language`, and at recovery `mr` derives it in English with no prompt and no consent line. See M-5. |
| M-4 | Yes, with a new defect | The merge is now on the derived BIP-39 seed and the detection rule is specified. The rule requires an exact NFKD match, though, so it refuses accent-less Spanish and French words and 4-letter prefixes, all of which BIP-39's wordlist notes say identify a word. See M-6. Ambiguous Chinese is refused even when the sentence is the same, see N-3. |
| N-1 | Yes | |
| N-2 | Yes | Checked against the BIP-39 text: NFKD is required for sentence and salt ("mnemonic" + passphrase), the published lists are already NFKD (0 of 2048 words change under NFKD in Spanish, French or Japanese), and U+3000 maps to U+0020 under NFKD. |
| N-3 | Yes, with a nit | See N-5. |
| N-4 | Yes, but the new check has one outcome | See N-6. |
| N-5 | Yes in the "ended" test | Step (1)'s own rerun still omits `--min-lead M`. See N-7. |
| N-6 | Yes | |

## External facts checked (authoritative sources)

- **md-codec** (`descriptor-mnemonic/crates/md-codec/src/derive.rs`, `to_miniscript.rs`, `tlv.rs`):
  - `Descriptor::derive_address` returns `Error::MissingPubkey` when **any** `@N` lacks an xpub (`assemble_origin_and_xkey`: `e.xpub.ok_or(Error::MissingPubkey { idx })`). The test `derive_address_missing_pubkey_for_partial_keys` (a 2-of-2 keyed for `@0` only fails with `idx: 1`) exists as cited. So §5c's claim is true. The failure is not specific to partial keying, though: a keyless card fails the same way (N-2).
  - A Pubkeys TLV entry is `(u8, [u8; 65])`: 32-byte chain code ‖ 33-byte compressed key. It has no depth, parent fingerprint, child number or network. `xpub_from_tlv_bytes` fills those fields with placeholders (depth 0, parent `00000000`, child 0, `NetworkKind::Main`). See M-2.
- **BIP-39** (`bitcoin/bips` master `bip-0039.mediawiki`, `bip-0039-wordlists.md`, all ten lists):
  - The wordlist "must be encoded in UTF-8 using NFKD". The sentence and "mnemonic" + passphrase are hashed in UTF-8 NFKD. NFKD maps U+3000 to U+0020.
  - Simplified and traditional Chinese share 1,275 words, all at identical indices. English and French share 100 words, none at the same index.
  - Spanish: "Special Spanish characters like 'ñ', 'ü', 'á', etc... are considered equal to 'n', 'u', 'a' … in terms of identifying a word … even if the chars with accents have been replaced with the equivalent without accents". French: "é-è are considered equal to e" for the 4-letter rule.
  - Verified here: in English, Spanish, French, Italian, Czech and Portuguese, the words are unique after stripping combining marks, and their first 4 letters are unique.
- **Electrum** (`spesmilo/electrum` master): `gui/qt/seed_dialog.py` `on_edit` sets `valid = bool(s)` for a BIP39 seed and only labels an unrecognized list "Unknown BIP39 wordlist". So Electrum imports a BIP-39 phrase in **any** language and derives the seed by PBKDF2 of the NFKD text. `keystore.bip39_is_checksum_valid` assumes English only for the **checksum** test. r33's source list read that docstring as "English only".

## Part 2 — Findings

No Critical or Important finding. Every defect below either has a named way out in the refusal text, or needs a rare input combination plus an implementation reading the spec allows.

### M-1 (Minor): §5c (a0), §7 `export`: the mismatch refusal also runs in `export`, where it contradicts `export`'s own "not refused, scan each candidate" rules and blocks a run over a stranger seed that shares a keyed seat's letter

**Section:** §5c precedence (a0) ("a **mismatch is refused** in every verb"); r32 I-1 vector extension ("… is refused … and so is `export`"); §7 `export` ("a given plate or seed for it that derives another xpub is refused"). It conflicts with:
- §7 `export`: "Two given seeds with one used letter are not refused: … otherwise `export` scans each candidate seating";
- §7 `export` `held`: "**every** given seed, even when two of them share a used letter";
- §5c "Two seeds with the same letter": "**`export` instead scans each candidate** (r19 M8): among 6 random pre-existing seeds, two share a letter about 66 % of the time, and the heir should not have to split runs by hand";
- the `--card` rule that one `--seeds` list seats every card of the bundle;
- `--try-seatings`'s surplus-plate escape (two key sets at one set of paths, r18 I1).

**Defect.** Under (c) (a card without a Fingerprints TLV), every given seed of a seat's letter is seated there. So under (a0), any stranger seed with the letter of a keyed seat is a "mismatch", and `export` refuses the whole run. The same happens to a surplus plate at a keyed seat's path. In the hot seat, (d)'s candidates (a stranger's kept child, or a stranger seed of the child letter) are also "inputs that would have filled it". The TLV is exactly the evidence that decides such a collision: at most one candidate derives the card's xpub. So the fold turns the one case where `export` could seat without guessing into a hard stop, and splits the run by hand, which r19 M8 set out to avoid. A seat seed is never a mismatch, since seat letters are distinct, except for a right seed with a wrong passphrase. So a mismatching seed that is not the card's is the common case, not a sign of error.

**Failure scenario.**
1. An `upgrade`d, partially keyed 2-of-3 card is issued with `--no-fingerprints`, keyed for `@0` (letter A), as in the r32 I-1 vector.
2. The heir kit holds B, C and the heir's own wallet seed X, which the bundle list names as `held`. X happens to have letter A (1 in 16).
3. Following §7 (`held` covers "every given seed"), the heir runs `export --seeds B,C,X`. `export` refuses: "seat 0: the card carries its xpub and seed 3 derives another: … drop it or fix it".
4. Dropping X loses the `held` scan of X on this card, and `export --seeds X` alone is refused the same way.

The heir can still restore X's accounts in any BIP-39 wallet, so the funds are not lost, but the one tool the kit tells them to use now blocks, and it names a wrong seed or wrong passphrase as the cause. On a multi-card run (`--card`), a seed that fills a seat of card 2 but has the letter of a keyed seat of card 1 blocks both cards.

**Fix.**
- In `export`, a seed or plate that fails (a0)'s check is not seated at that seat and is **set aside**, with a loud warning: an extra seed (still counted for `held` and child discovery) or a surplus plate. It is no candidate at any seat of that letter, since the seat that letter names is filled.
- On a card without fingerprints, the seed that **does** derive the TLV's xpub is the letter's seed for that letter's unkeyed seats too. This removes the letter's factor from the seating count.
- Keep the refusal in `verify`, `member`, `address`, `create` and `upgrade`. `member --for-spend` may refuse, since the heir has a named way out.
- Rewrite the vector: `export --seeds A′,B,C` on the `--no-fingerprints` card warns and seats `@0` from the TLV. Also state it in §7's no-TLV "letter seatings of colliding seeds" factor: a letter whose seats are all keyed adds no factor.

### M-2 (Minor): §5c (a0): "must derive the same xpub" is undefined against a 65-byte TLV entry, and no vector gives the correct seed at a keyed seat

**Section:** §5c precedence (a0) ("must derive the same xpub at the seat's origin path"); §7 `verify`, `member`, `export`; the extended r32 I-1 vector.

**Defect.** An md1 Pubkeys entry is 32 bytes of chain code followed by a 33-byte compressed key. It carries no version, depth, parent fingerprint or child number (md-codec `tlv.rs:32`, `derive.rs` `xpub_from_tlv_bytes`, which fills depth 0, parent `00000000`, child 0 and `NetworkKind::Main`). A seed derives a full `Xpub` at depth 3 or 4 with a real parent fingerprint and child number. An mk1 plate carries a full xpub, and on signet a test-network one. An implementation that compares `Xpub` values (or their serializations), the natural reading of "same xpub", refuses **every correct** seed and plate at a keyed seat, in every verb. The vector would not catch it:
- `verify --seeds B,C` never gives a seed for `@0`;
- the only input at `@0` is the wrong A′, which is refused under either comparison.

**Failure scenario.** An implementation is built that way and passes every listed vector. The creator's kit check `verify --seeds A --keys …` on the keyed card fails with "seat 0: the card carries its xpub and seed 1 derives another: a wrong plate, a wrong seed or a wrong passphrase". The owner re-types and re-engraves a correct seed, or, worse, concludes that plate A is wrong and replaces it. At recovery, the heir who gives A is refused and is told to drop it. Scanning still works from the TLV, so this blocks rather than loses funds.

**Fix.** Define the comparison: "the same 33-byte public key and 32-byte chain code (the TLV entry carries nothing else); a plate's or seed's depth, parent fingerprint, child number and network are not compared". Add a vector in which `verify --seeds A,B,C` and `member --for-spend --seeds A,B` pass on the partially keyed card, one on mainnet and one on signet, with `@0` confirmed by the TLV.

### M-3 (Minor): §5c (a0), §7 `verify`: on a fingerprinted card, a wrong seed at a keyed seat is no longer clearly a `verify` failure, so the kit check of that seat's ms1 plate may pass

**Section:** §5c (a0) (the check applies to "a given seed that (b), (c), (d) or (e) would seat there"); §5c (b) ("a given seed that matches no seat's fingerprint is an **extra seed**"); §7 `verify` ("fails … on a seat of the given seeds' letter that no given seed's fingerprint matches **and no plate fills**"); §5c "Two seeds with the same letter" ("left to a plate, or refused as unconfirmed").

**Defect.** On a card with fingerprints, (b) never seats a seed whose fingerprint differs, such as the right seed with a wrong passphrase, or a same-letter seed that is not the card's. So (a0)'s mismatch check never sees it: it becomes an extra seed, and (a0) has already filled the seat. Whether `verify` still fails now depends on whether "filled by the card" counts under "no plate fills" and "left to a plate". The fold says a keyed seat "is never reported" as unsupplied, and names only the (a0) mismatch as its keyed-seat failure. A reader can conclude that the seat is supplied and that the fingerprint clause does not apply. The only vector for a wrong seed is on the `--no-fingerprints` card. Before the fold this seat was empty and the fingerprint clause failed `verify` without doubt.

**Failure scenario.** On a partially keyed, fingerprinted card, the owner's kit check `verify <mr1> --seeds <ms1 A>` (with the passphrase mistyped when first recorded in the kit notes) passes. The seat's xpub comes from the card, and A is set aside as an extra seed. The kit believes it holds a signing seed for `@0`. Years later, a path that needs A's signature (the owner's cold path, or one member of a quorum that has lost another key) cannot be signed with the passphrase the kit records. The funds stay on the other paths only.

**Fix.** State in (a0) and in `verify`: "a keyed seat whose letter a given seed has, and whose fingerprint no given seed has, fails `verify` and is refused by `member` and `address`, as on an unkeyed seat ('seat <i>, letter <L>: no given seed has its fingerprint'); the TLV supplies the xpub, never the proof that a kit's seed is the card's". Add the fingerprinted twin of the A′ vector.

### M-4 (Minor): §1a consent warning, §9 Q20: the printed text says Electrum accepts English words only, which Electrum's source contradicts, and it steers an heir away from a working restore route

**Section:** §1a "A seed in a language other than English needs consent" (the printed text "every hardware signer and wallet this spec names (Trezor, SeedSigner, Jade, Specter/embit, Sparrow, Electrum) accepts English BIP-39 words only, so its seat signs only on a signer that takes <language> words"). The same text goes into kit notes and the closing checklist, and §9 Q20 repeats it.

**Defect.** Electrum imports a BIP-39 phrase in any language. `seed_dialog.py` `on_edit` sets `valid = bool(s)` and only shows "Unknown BIP39 wordlist", and `keystore.bip39_to_seed` computes PBKDF2 over `normalize('NFKD', ' '.join(mnemonic.split()))`. `str.split()` splits on U+3000, so Japanese input works too. r33's source note read `bip39_is_checksum_valid`'s docstring ("assuming English wordlist"), which is about the checksum test alone. The warning is copied into every kit that holds the seed. So a spec-mandated message tells the heir something false about the one mainstream wallet on the list that can load the seed, and it says "signs only on a signer that takes <language> words" without naming one.

**Failure scenario.** An heir holds a Japanese seed H (`0x02` plate) for a single-key heir path. `export` finds the funds. The kit note says no wallet the spec names accepts the seed. The heir, who is not technical, stops, or hires someone who converts the words to English by index, which the note forbids, but only after failing. Electrum could have loaded H and exposed its account key for a signer that takes one. Recovery is delayed, not lost, so this is Minor.

**Fix.**
- Remove Electrum from the list. Print instead: "hardware signers this spec names (Trezor, Coldcard, BitBox02, Jade, SeedSigner, Passport, Krux) and Sparrow and Specter/embit take English words only; Electrum imports a BIP-39 phrase in any language (it shows 'Unknown BIP39 wordlist' and derives it correctly), so it can load this seed on an offline machine", and do not claim it signs the member: Electrum has no miniscript, so for a policy member it is a route to the seed's account key for a signer that takes one (§7a's sweep on Core), not a signer. Word the "(Coldcard, BitBox02, Passport, Krux)" part only after a source check (below).
- Re-verify each named device against its firmware source, as r33 did for Trezor, SeedSigner and Jade.
- Correct r33's source list in Q20.

### M-5 (Minor): §1a, §7 `create`: a legacy `0x00` plate of a non-English seed is accepted with `--seed-language`, but nothing tells the heir that the plate needs it, and at recovery `mr` silently derives it in English

**Section:** §1a (an older `0x00` plate "may hold any language's entropy", and `mr` derives it in English unless given `--seed-language`); §1a "`create` checks the plate itself" ("… or a `0x00` plate used with `--seed-language`: check it with `mr verify --seeds <the plate>`"); the kit-note rule, which records only the consent line.

**Defect.** `create` explicitly blesses a legacy `0x00` plate used with `--seed-language` as the kit's plate. What goes into the kit notes is the consent line ("seed <n> is a <language> BIP-39 phrase …"). It does not say that this plate must be given with `--seed-language <n>=<language>`. At recovery, a `0x00` plate without the flag is derived in English. So there is:
- no consent refusal (English needs none);
- no language warning;
- a wrong seed whose letter is still right.

On a fingerprinted card, (b) makes it an extra seed and the seat is reported missing. On a card without fingerprints, (c) seats it silently at the wrong keys. The fold's own warning says typing the English words of the same entropy gives another seed, and `mr`'s default does exactly that.

**Failure scenario.**
1. The owner's heir seed H is Japanese. The kit holds H's ms1 plate from ms-cli 0.2 (`0x00`).
2. At `create`, the owner follows the printed check, runs `verify --seeds <plate> --seed-language 1=japanese --accept-seed-language 1`, sees it pass, and stores the kit. The kit note reads "seed 1 is a japanese BIP-39 phrase …".
3. Years later the heir runs `export --seeds <plate>`. The seat of H is missing, the heir path's members are not found, and nothing names the flag.

Recovery of that path fails until someone guesses the flag. This needs a pre-0.3.0 plate (ms-codec 0.3.0 is dated 2026-06-01) of a non-English seed, so it is Minor.

**Fix.**
- **Default:** `create` and `upgrade` refuse a `0x00` plate given `--seed-language` other than `english`, with: "re-back up seed <n> as a `0x02` plate with ms-cli from ms-codec 0.3.0 on, so the plate names its language". An override flag may keep the plate. With that flag, print into every kit that holds the seed: "give this plate as `--seeds <plate> --seed-language <n>=<language>`; without it `mr` derives another seed".
- **At recovery:** when a `0x00` plate's English derivation matches no seat's fingerprint and the card has fingerprints, try the nine other lists. On a match, print "seed <n> matches seat <i> when read as <language>: rerun with `--seed-language <n>=<language>`". This is a hint, not a silent seating.

### M-6 (Minor): §5c "Which language typed words are in": the exact-match detection refuses accent-less Spanish and French words and 4-letter prefixes, which BIP-39's wordlist notes say identify a word

**Section:** §5c "Which language typed words are in" (`mr` "accepts them in the **one** list in which every word is found and the checksum holds. When no list validates them, they are refused as invalid words").

**Defect.** `bip-0039-wordlists.md` makes these words identifiable without exact spelling:
- Spanish: "an application with the Spanish wordlist will be able to identify the words … even if the chars with accents have been replaced with the equivalent without accents".
- French: é and è are "considered equal to e".
- Every Latin-script list: 4-letter prefixes are unique.

I checked: in English, Spanish, French, Italian, Czech and Portuguese, the words are unique after stripping combining marks, and their first 4 letters are unique. Metal backups routinely store 4-letter prefixes (a stamping plate has no "á"). The new rule requires every NFKD word to appear in a list verbatim, so all of this input is refused as "invalid words". That tells the user their backup is invalid when it is not.

**Failure scenario.** An heir's kit holds a Spanish seed's words stamped on steel, without accents and cut to 4 letters, as the steel product instructs. `export --seeds "abac …"` is refused "invalid words". The heir has no Spanish list in the kit notes (they carry only the English table and the 128-word block), so the heir concludes the backup is broken. The ms1 plate is the primary form, so this matters only when the plate is gone. Minor.

**Fix.** Before detection, for each word, NFKD-normalize, strip combining marks and lower-case, then match against each list's word with the same stripping, or against a unique 4-letter prefix. Rebuild the sentence from the **canonical list words** (NFKD, with accents) before hashing, since BIP-39 hashes the canonical spelling. Print the expanded words, so the heir can check them against the backup. Accept such a sentence only in the one list that matches with its checksum, as now. Add a vector: a Spanish phrase given without accents and cut to 4 letters derives the reference seed.

### N-1 (Nit): §5c, §7: "a card with a TLV" now has two readings

Before the fold, "with a TLV" or "without a TLV" in (b), (c), (e), the hot-seat rules and `export`'s count meant the Fingerprints TLV. The fold adds "the card's Pubkeys TLV" throughout, and §7 `export` now says "on a card **with** a TLV, for each letter whose seats (a0), … left empty (a seat the Pubkeys TLV keys …)". The r32 I-1 vector's `--no-fingerprints` card has a Pubkeys TLV and no Fingerprints TLV. So is it "a card with a TLV" for (b) versus (c), for (e), and for `verify`'s "two seeds for one used letter on a card without a TLV"? **Fix:** replace every bare "TLV" in the seating rules with "Fingerprints TLV" (or "fingerprints"), and write "Pubkeys TLV" wherever (a0) is meant.

### N-2 (Nit): §5c (a0): md-codec's derivation fails on any card with an unkeyed seat, not only a partially keyed one

The cited test is real (`derive.rs:217`, `MissingPubkey { idx: 1 }`). The cause is `assemble_origin_and_xkey`'s `e.xpub.ok_or(MissingPubkey)`, which fires for **any** `@N` without an xpub, so a keyless card fails the same way. `mr` therefore always merges seat-derived xpubs into the TLV list before deriving. The partially keyed case adds only that some entries come from the card. **Fix:** "md-codec derives only when every `@N` carries an xpub (`MissingPubkey` otherwise), so `mr` fills each unkeyed `@N` from its seated key and each keyed one from the TLV before deriving".

### N-3 (Nit): §5c "Which language typed words are in": ambiguous Chinese words are refused even though both readings give the same seed, and the refusal asks for a choice the user cannot make

When simplified and traditional Chinese both validate the words, the characters and indices are identical, so the sentence, the seed and the letter are identical. The fold refuses them "even when both readings give the same sentence" and asks for `--seed-language`. An heir cannot tell the two apart and may think a wrong choice gives wrong keys. r33 M-4's fix accepted this case silently. **Fix:** accept when every reading gives the same NFKD sentence, and print "valid in <lists>, one sentence: the seed is the same". Refuse only when the readings differ. At minimum, add "either choice gives the same seed" to the refusal.

### N-4 (Nit): §7: only `create`'s synopsis lists `--seed-language` and `--accept-seed-language`

§5c says every verb that takes `--seeds` takes both flags. The synopses of `upgrade` (which lists `--accept-12-word`), `verify`, `member`, `address` and `export` do not. **Fix:** add both to every synopsis that has `--seeds`, next to `--passphrase`.

### N-5 (Nit): §7 `address --compromised`, §7a: the per-path letter list does not show thresholds, and "only" is printed once per path

"this row leaves only paths of keys <letters>: funds here pass to whoever holds them", printed for each kept path, reads oddly in two ways. Printed once per path, "only" makes no sense. For a `multi(2,…)` path, "keys A, B, C … whoever holds them" does not say that two are needed. **Fix:** print one line per row: "this row leaves these paths: <path 1: A alone; path 2: 2 of B, C, H after <date>>; funds here pass to whoever can satisfy one of them", with thresholds and locks taken from the row.

### N-6 (Nit): §7a step (2): the new `--lockup-no-window` check always fails, so its "otherwise keep S' = S" branch is dead

`address` refuses for a short window exactly when "the earliest-opening path does not open at least `--min-lead` before every other path locked at slot 0" (§6). The fold's follow-up check, "whether the owner path opens at least `--min-lead` before every other path", covers the same paths or more. After that refusal it therefore fails, whichever path is the owner's. So every such row goes to "Moving to a new set". That is safe, but the text implies there is a choice. Also, "a run with a longer lead refuses and prints it" is not always true: a lead that lies beyond e_hi gives the e_hi answer, not a refusal. **Fix:** "When that rerun is refused again, or no longer lead exists, this row's funds move by 'Moving to a new set' (the window is shorter than `--min-lead` at every destination epoch)". Name the command that finds the longest lead: `current --slot S --lead <horizon> --min-lead M`, which prints either the refusal's L' or the e_hi answer's lead achieved.

### N-7 (Nit): §7a step (1): the first rerun still uses `current`'s default `--min-lead`

"(1) `mr current --lead <your lead> --slot S` … When it refuses only for the lead, rerun it with the longest lead it prints." That L' is floored at `current`'s default 30 days, not at M. When 30 days ≤ L' < M, step (1) offers an E' that the next sentence's ended test (at `--min-lead M`) says does not exist. **Fix:** write step (1) as `mr current --lead <your lead> --slot S --min-lead M`, so the rerun lead and the ended test use one threshold.

### N-8 (Nit): §1a, §5c: flags keyed by input position meet the derived-seed merge

`--accept-seed-language <n>` and `--seed-language <n>=…` are per input position. The merge joins a seed given as its `0x02` plate (position 1) and as its words (position 2). The spec does not say whether consent at one position covers the merged seed, which `--passphrase` settles ("either position of a merged seed names it", §7 `export`). (a0) also says a plate "must derive the same xpub", though a plate carries its xpub. **Fix:** "consent given at either position of a merged seed covers it" (inputs in different languages never merge, since they are different seeds). Write "a given plate must carry, or a given seed derive, …" in (a0).

## Items checked with no finding

- **(a0) against (a) to (e).** In "Order", (a0) runs first, and (a) to (e) only check what they would have seated. (e) runs only on seats (a0) to (d) left empty, so a keyed seat takes no fingerprint-over-letter seating, and the r26 M1 rule is untouched. `verify`'s wrong-letter refusal ("on a seat whose fingerprint a given seed of another letter has") is its own clause, not tied to (e) seating anything, so it still fires on a keyed seat whose card letter is wrong. "A seed that fills a keyed seat and other, unkeyed seats still fills those" matches the one-seed-per-letter rule.
- **Hot seat.** A keyed hot seat is filled from the TLV. (d)'s child is checked against the TLV. A `--child`-declared seed is checked the same way. A parent that fills a keyed cold seat still gives its child to an unkeyed hot seat. The hot plate that the extra-plate rehearsal counts "as its parent's" exists only for an unkeyed hot seat, which is consistent with the minting skip. (The stranger-child case is in M-1.)
- **Seating count.** §7 `export`'s Fingerprints-TLV factor leaves keyed seats out, and `--try-seatings` never treats a keyed seat as undecided. The no-fingerprints colliding-letter factor needs M-1's change.
- **r33 M-1 rehearsal**, re-derived per seat as in Part 1: every seat of a correct set is filled by a plate, a TLV key or a seed that agrees with its plate. A wrong-seat plate leaves one of L's seats with neither, or leaves a seed seat unconfirmed on a `--no-fingerprints` card, so it still fails.
- **Merge on the derived seed.** It is correct. Plate and words of one seed give one PBKDF2 output. The same entropy in two languages gives two seeds, except when the two lists spell it the same way (identical-index Chinese), which is one seed. Letters come from the entropy alone.
- **NFKD and U+3000.** Match BIP-39 (Part 1). "Hashed with the NFKD passphrase" omits the `"mnemonic"` salt prefix, which a reader of BIP-39 supplies. Not a defect.
- **ms-codec citation (r33 N-6).** 0.9.0 is the published crate, and `mr` depends on a published release. The Q20 text is consistent with §1a.
- **"Ended" test (r33 N-5).** At `--lead M --min-lead M`, `current` cannot print a "lead of at most L'" refusal (L' is never below M), so any refusal there means the row has ended, and the e_hi case now refuses with no epoch. Consistent with §7 `current`.
- **Compromised addendum (r33 N-3).** It is now computable from the card: the row's paths and the seat map. §7a leaves the owner-versus-heir reading to the person, which is right, since the card records no roles. Wording only: N-5.

## Tally

Critical: 0, Important: 0, Minor: 6, Nit: 8
