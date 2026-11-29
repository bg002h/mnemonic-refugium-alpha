# Review of fold I P6 (`fold-I-procedures-P6.md`): journey walk-through

**Lens.** I walked each of the thirteen sections literally, start to finish, as three readers:
- **The owner:** Brian, using the fish shell, an offline computer and SeedHammer-engraved steel plates. I walked one root and two roots (J3b: masks {B, C, D, G, H} and {E, F}), with and without a root passphrase, and with a seed of his that no root made.
- **An heir:** Bob (J7, a root-made heir) and Carol (J8, her own seed and passphrase).
- **A family member, decades later:** someone who finds a plate carrying the new neutral label, with the kit notes stored somewhere else.

**Ground truth.** `fold-I-binary-B6.md`. I read these parts of it in full: §0 (including the 21:43 ruling), §2.2, §3.2, §3.3 (T20, T8 and the widened "first card"), §3.5 (the label texts), §4.1 to §4.3, §5, §7 item 16 and §24.

**Code and spec.** Spec and code at `aed8ff0e`: `error.rs` (`seed_plate_disagree_text`, `seat_no_fp_seed_tail`, `fp_mistyped_text`, `no_passphrase_note`), `seating.rs` 3195–3330 (`verify`'s order: the strict rule, then `mistyped_by_seed`, then the seed-vs-record comparison) and `plates.rs` 1335–1370. Spec §2 "mk1 binding": the stub is the template id, which no fingerprint moves.

**Diff.** `diff P5 P6` holds exactly the four fold-log items, the new header and the "P5 Minors" list, with no unlisted edit.

Read-only: no git repo was touched and no `mcp__hearthbot__` tool was called. Scratch files are in `scratchpad/jp6/dl/` (BIP texts and `fish.rst`).

## Facts checked (against authoritative source text)

All of these were fetched again today.

**From `raw.githubusercontent.com/bitcoin/bips/master`:**
- **`bip-0039/english.txt`:** sha256 `2f5eed53…dbda`, 2048 words, sorted. Blocks 128·L to 128·L+127 recomputed: B `avoid`–`cable` … P `useless`–`zoo`. These match §9 step 4 word for word.
- **`bip-0085.mediawiki`:** sha256 `dcbeb977…`, unchanged. The BIP-39 application is `m/83696968'/39'/{language}'/{words}'/{index}'` with English = 0, so §9 step 3's request ("BIP-39 application, English, 24 words, index I") is well-formed.
- **`bip-0093.mediawiki` L152:** "correct up to 4 character substitutions, up to 8 unreadable characters … or up to 13 consecutive erasures". So "an ms1 string corrects up to 4" (§3 step 9, §5.2) stands.

**From `fish-shell` `doc_src/cmds/fish.rst` L57–58:** "**-P** or **--private** … will not access old or store new history". So §1's and §9's `fish --private` stands.

**Label texts.** P6 quotes the default label in §6 and §13 step 3: "may hold funds at nonstandard derivation paths; keep it; never load it on a signer or online device". This is byte-for-byte B6 §3.5. The opening of the plain label ("root N, letter A …") also matches §3.5. §6's list of what the root-plate note carries (never give it to `create` after the first sitting; `mr child` on the offline computer; a wallet at standard paths shows nothing) matches B6 §2.2's note text.

**`mr child`** (B6 §4.1):
- It prints "this root makes letters <list>" after the passphrase prompt. The mask comes from the root's words alone, so the letters a plate shows do not depend on the passphrase. This makes §7's "another root's plate, not a wrong passphrase" sound.
- A `--letters` letter outside the mask is exit 2, "this root's mask does not list <L>".
- The two exit-1 texts §7 quotes are §4.1's.

**`verify`'s texts quoted in §5.1 (d):**
- "seed N has fingerprint X, not the card's Y for seat @I" is `error.rs:3928`.
- "seat @I, letter L: no given seed has its fingerprint; seed N has this letter but fp X, not the card's Y" is `error.rs:1233` with `:3988`.
- "if seed N has one, leave it out" is `:3559`.

All quotes are accurate. A third text reaches the same case: JP6-2.

**What moves when one seat's fingerprint changes:**
- The card carries the Fingerprints TLV, and the card digest is "over all card bytes" (spec L48). The set id hashes the fingerprints (B6 §0, 19:14). So both change.
- The mk1 stub on a fingerprint-only card is the template id, which does not change (spec L9443 ff.).
- The extras' `sc:` values change with the set id.
- This bears on JP6-1.

## Fold check

| Id | Folded? | Where, and what I checked |
|---|---|---|
| WB5-I1 = JB5-I1 = RB5-I3 = JP5-2 | **Yes, with one gap** | §5.1 (d) matches B6 §3.3 point by point: deposit nothing; never leave the seed out (B6's printed sentence, paraphrased); never wipe that signer; with no passphrase of its own, re-make the first card with the record exported again with none, destroying the card and every plate but the root plate; meant to keep the passphrase, re-make with it given to `create`. The widened "first card" (a re-run after a T20 failure, same root and passphrase, same root and heir ms1 strings) is B6's. **Gap:** the re-make never replaces the kit notes and bag sheets printed at step 8, which carry the old set id and digest (JP6-1). |
| JP5-1 | **Yes** | §7's exit-1 branch no longer goes to §12. It says your own seats cannot sign, to move the coins through the card's other paths now (co-signers, or the heirs' path after its timelock), and, with no other path, that the coins stay locked until the passphrase is recalled: keep everything. It also explicitly sets aside §12's root paragraph. This matches B6 §24's JP5-1 line. |
| RB5-I2 | **Yes** | **§3 step 7:** T8 runs once per root plate, each just after engraving; nothing is added to the labels. **§7:** try each plate; `--check` shows a plate's letters; an exit-2 branch; exit 1 tries the other plate. **§9:** the placeholder N, and step 4's failure clause decodes each other root plate before the passphrase is doubted. All match B6 §2.2's label bullet and §7 item 16(a), and no step claims the notes tell the plates apart. Minors: JP6-3 (the single restore line), JP6-4 (§9 stops at the first plate that passes), JP6-6. |
| RB5-I1 and R 21:43 | **Yes** | **§6:** the new label is quoted whole and said plainly to be a root plate's, as the ruling allows ("Documentation can be stored separately and ambiguity doesn't matter for that"). The `mr` clauses are now attributed to the root-plate note, not the label. **§13 step 3:** quotes the new label beside the plain one. Nothing on the plate's text in P6 says "root". |

## Findings

### JP6-1 (Important): §5.1 (d)'s re-make leaves the kit notes and bag sheets printed at step 8 in place; they carry the old card's set id and digest, so Bob's later digest check and any re-mint's digest check can never pass

**Location:** §5.1 (d), second and third bullets ("Then make the first card again at this sitting: destroy this card and every plate engraved for it but the root plate … keep the root plate, the paper root and the words `mr child` printed … Engrave from its prints, and run T8 and every closing-checklist line again").

**Path** (J1 plus Brian's old seed C, which no root made and which has no passphrase of its own; this is the case (d) was written for):
1. At step 4, C's signer takes Brian's habitual passphrase, and the key is exported. At step 5, `create` writes a card that declares that wallet's fingerprint Y for seat @1.
2. Step 8, in its own order, engraves the card and its second copy and **prints the kit notes and Bob's bag sheet from `report.txt`**. Only then does it run the closing checklist. T20 exits 1 with "seed 2 has fingerprint X, not the card's Y for seat @1".
3. Brian follows (d)'s second bullet:
   - He turns the passphrase off and exports with none.
   - He destroys the card and every engraved plate but the root plate. He keeps the root plate, the paper root and the printed words.
   - He re-runs `create --root -` "with the same command line", which overwrites `report.txt`.
   - He engraves from its prints and runs T8 and the checklist (whose lines come from the new report), and all pass.
4. Nothing in (d), nor in §5.2's list it points to ("as §5.2 does"), names the printed kit notes or bag sheets. §3 step 8, the only step that prints them, is not re-entered: (d) says "Engrave from its prints, and run T8 and every closing-checklist line again". So at step 9 Brian seals Bob's bag with the bag sheet printed in step 2, and files his own kit notes from step 2.
5. Seat @1's fingerprint moved from Y to X, so the card's digest and set id moved too (the digest is over all card bytes; the set id hashes the fingerprints). The index lines, the re-mint sheet's inputs and the no-`mr` sheet are unchanged, so nothing on the old pages looks wrong.

**What follows:**
- **Bob, decades later** (§13 step 2): "he checks the card with `mr verify MR1_CARD --digest DIGEST` (the digest his bag sheet gives)". It fails on the true card, every time, and §13 has no branch for that. A careful heir stops here, at the one moment the heir path is meant to work. A less careful one learns to ignore the digest.
- **Brian's re-mint** (§8, every card copy lost):
  - Step 4: "Check the digest against the one the kit notes give … never the digest the re-mint prints."
  - Step 5 then loops through every input and `mr child` re-run, "never conclude … that the backup is lost". Step 6 ("Once the digest matches: … engrave the card") is never reached.
  - So a correct re-mint is never engraved and the offline computer is never wiped. The wallet's descriptor exists only in a run he has been told not to trust.
  - No coins are lost, because the keys are intact. But the one recovery path for a lost card dead-ends.
- **The old notes' heir-plate check and T20 lines** carry the old `--set-id`, so a later re-check from the notes fails too.

**Why Important and not Critical:** following the documented route leads, years later, to a failure that §13 and §8 cannot resolve: a dead end and a contradiction between the kit's recorded values and the card. No key leaks and no plate is destroyed wrongly. The coins can still be moved by someone who sees past the digest.

**Fix** (P6 §5.1 (d), the second bullet, and by reference the third):
- In the destroy list, after "the mk1 plates of your seats": "and every page printed from the first run's report: your kit notes and each heir's kit notes and bag sheet (they carry the old card's set id and digest)".
- After "Engrave from its prints": "print the kit notes and bag sheets again from the new `report.txt` (§3 step 8)".

B6 §3.3's "first card" definition could name the printed notes in the same breath ("its heir plates, extra plates and printed notes … destroyed"). That is the binary half's call. The case is new with the T20 re-make: §5.2's T8 re-make runs at step 7, before step 8 prints any notes.

### JP6-2 (Minor): (d) quotes two of `verify`'s texts, but a fresh export made after the signer's passphrase session ended prints a third, which calls the fingerprint "mistyped"

**Location:** §5.1 (d), its quoted texts.

**When it fires:**
- Session passphrases end at power-off. Between step 4 and T20 lie hours of engraving.
- If Brian's export again comes from the bare seed, the record carries X while the card declares Y. The strict rule fails (`seating.rs:3207`), then `mistyped_by_seed` (`seating.rs:4054`) finds that seed C derives that key.
- `verify` then prints `fp_mistyped_text` (`error.rs:3579`): "seat @1: seed 2 derives its key, but its master fingerprint is X, not the Y declared for it: the fingerprint was mistyped; … re-mint the card and plates with fingerprint X before any deposit (the seat's key record with [X/…], and `mk encode --origin-fingerprint X`)".

**How a reader fares:**
- (b) "names a seed of `--seeds`" catches the reader first and loops harmlessly (retyping does not help).
- (d)'s bold description does fit this text. But its stated cause ("its signer took a passphrase") contradicts `mr`'s ("mistyped"). `mr`'s own remedy re-mints the card without (d)'s destroy list, which would leave the old card's extras and seat C's old mk1 plate (in Bob's bag) beside the new card.

**Fix:** add the third text to (d)'s list ("or 'seed N derives its key, but its master fingerprint is X, not the Y declared for it'"), with "the signer's passphrase session had ended when you exported again: the card is wrong, not mistyped; follow (d), not `mr`'s re-mint clause".

### JP6-3 (Minor): with two roots the notes' single restore line always exits 2, and "try the other root plate" exits 2 too

**Location:** §7 step 2, the exit-2 branch.

**What happens:** B6 §4.2 prints one restore line, `--letters` holding all the creator's root-made letters less the heirs'. In J3b that is B, C, E, F, H across both masks, so "Run your restore line from the notes" gives exit 2 with **either** plate.

**How a reader fares:**
- The exit-2 branch says "this plate is another root's, or the line names letters of two roots; check as just said and try the other root plate". The other plate also exits 2.
- The way out is the earlier clause "give each plate only the letters it makes". The reader must apply it by editing the command: `--check` to learn the plate's mask, then `--letters` equal to that mask less the heirs' letters.
- It works, and the exit-2 branch never points at the passphrase, so nothing unsafe follows.

**Fix:** in the exit-2 branch: "with two roots your notes' line always names letters of both: for each plate, run `--check` and then the line with only your letters among those it prints".

### JP6-4 (Minor): §9 (the printed sheet) stops at the first plate that passes step 4, so with two roots a wrong plate passes about 1 time in 16 for a root with one own letter

**Location:** §9 step 4's new clause ("a plate that fails this check may be another root's plate … decode each other root plate and check again from step 2").

**What happens:**
- With another root's plate, root N's indexes give random words, and each letter's word-1 check passes with probability 1/16.
- For a root with a single letter of the reader's, the wrong plate passes 1 time in 16. The sheet then goes on to step 5 (load) and step 6 (destroy the paper, wipe), and words of no wallet sit on a new signer.
- The plates stay, so nothing is lost. But the reader learns of it only when signing or registering fails, with no sheet step to return to. (JP3-5 (a), deferred, is the single-root form.)

**Fix:** "with more than one root plate, run steps 2 to 4 with every plate before loading any, and use the one plate on which every letter passes; if two pass, or none, load nothing".

### JP6-5 (Minor): (d)'s first check can end in "find the seed's right plate" when no such plate exists

**Location:** §5.1 (d), first bullet.

**What happens:**
- With no passphrase entered, the signer's fingerprint can be neither X (the plate) nor Y (the card): it holds other words.
- Or it can be Y: the signer holds another seed C' with no passphrase, and the plate Brian gave is another seed's.
- In both, "stop, change nothing, and find the seed's right plate or words" has no exit if the signer's seed was never engraved.
- Deposit nothing still holds, so this is only a dead end at day 0.

**Fix:** "if it is the card's Y, the signer's seed is the card's and the plate is not its backup: engrave that seed's ms1 plate from the signer's words (or give the right plate) before going on; otherwise …".

### JP6-6 (Nit)

- **§3 step 7:** "which must be the letters the notes list for that root". The notes are printed only at step 8; at step 7 they are in `report.txt` (or the step-1 seat map). Also, "in the order the notes list the roots" gives no physical meaning to "order".
- **§5.1 (d):** "the same command line, `--keys` giving that seat the new record" is only the same line if the new record overwrites the old file.
- **§5.1 (d):** "but the root plate" is singular. With two roots, say "every root plate".

## Walks (what holds)

**The owner (Brian, fish, offline computer, steel plates):**
- §1 to §4 are unchanged from P5's walk and hold.
- **§3 step 7 with two roots:** engraving one plate at a time and running T8 right after each ties each physical plate to its root by the letters T8 prints. Step 9's "for each root, every plate of it but the one that passed T8" can then be followed.
- **§5.1 (d):** following it never wipes Brian's old seed, never drops it from `--seeds`, and deposits nothing before the re-made card passes. The re-run is the same first card under B6. Apart from JP6-1, it ends with a sound card.
- **§7 with two roots:** `--check` identifies a plate whatever passphrase is typed, so a plate is never mistaken for a passphrase failure. The exit-1 branch stops before any load or destroy and gives the right action when no signer is left (J1: Bob's heir path after `older(52560)`; J2: Dan and Eve now).
- **§8, §10 to §12:** unchanged.

**Heirs:**
- **Bob (§13):** the new label quote tells him a root plate when he sees one. His own plate's label ("for Bob's kit: letter D, no passphrase") is distinct from it. Steps 1 to 3 are unchanged, apart from JP6-1's stale bag sheet in the (d) case.
- **Carol (J8):** unchanged.

**The family member, decades later, kit notes elsewhere:**
- The plate says only "may hold funds …; keep it; never load it on a signer or online device". Followed literally, it is kept and never typed into a wallet or an online scanner, so it neither leaks nor is discarded.
- Should they reach the manual, §6 now says plainly that a plate so labelled is a root plate and that the notes are needed. §7 and §9 then need those notes and the passphrase. JP5-6 (no next step for the finder) stays deferred and was not re-raised.
- The 21:43 ruling is honoured: the plate is the only ambiguous item.

**Deferred Minors:** none re-raised (JP2-*, JP3-*, JP4-*, JP5-3 to JP5-7).

**Overall:** no path walked loses funds, leaks a key, wipes someone else's seed under a printed instruction, or puts a root on a signer. JP6-1 is a dead end that reaches the heir and the re-mint, years after a correct-looking sitting.

**Critical 0 / Important 1 / Minor 4** (plus 1 Nit item)
