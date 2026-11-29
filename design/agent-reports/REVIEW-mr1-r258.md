# REVIEW-mr1-r258

Scope: `git diff 16f379d1 afc75bce` on branch `claude/spec-thread-4-vlz8ap`
(the fold of `REVIEW-mr1-r257.md` into the §4 entry "Journeys round 8
build: the build's spec items", now L7410 to L7742, its normative edits
and `design/FOLLOWUPS.md`), against `ee692025` for the whole fold. Build
read at `origin/claude/project-thread-o0042a` `9b0460ca`; errata from the
scratch copy of E58 (which holds E57). Line numbers are at `afc75bce`
unless marked.

Tally: C / I / M / N = 0 / 0 / 6 / 5

## Summary of checks

- **r257 findings: all folded.**
  - I-1 (a) to (e): §2 L8365 to L8369 and L8398 to L8403; §7 `verify`
    L19739 to L19746; the kit notes at §5c L13533 to L13548; §5c L12492
    to L12500; §1a L8041 to L8043. Build impact (10) at L7661 to L7674
    and FOLLOWUPS `mr-jf8-build-spec-items` (**Where**, **What**) carry
    the build changes. The fold went further than r257 asked and swept
    the spec itself. It added the typed-letter rule per seat (L11929 to
    L11938, L18046 to L18051, L18077 to L18091), rule (e)'s scope
    (L13181 to L13184), the seat-key line (L12543 to L12546) and §1a's
    card note (L8064 to L8069, L8112 to L8115).
  - M-1: L12346 to L12353. The text reads correctly now.
  - M-2: the erratum is extended at L7500 to L7512. Its citation, L7364
    to L7366, lands on "takes FP from the fingerprint the card carries
    for the seat".
  - M-3: L13520 to L13533, item (10) at L7524 to L7527, and Build impact
    tests. The scope is inconsistent with the code it cites; see M-3
    below.
  - M-4: `m13b_upgrade_flag_keys` re-pinned at L7690 to L7691. Its
    assertion is at `m13b_upgrade_seating.rs` L364, as cited.
  - M-5: (14) and (15) cite `bag_step`'s closing `format!` (L2550, which
    holds "STUB the (0, 0) stub `mr decode` prints" and "or copied from
    …"), and (15) adds the creator's seed-filled seats as a new input.
  - N-1: L10001 to L10007 plus 25 more re-marks (below). N-2: L19378 to
    L19388. N-3: L12346. N-4: L6795 and L6929 now end at L18667 (old
    L18526). The entry's (3) cites "L18590 to L18594, L18653 to L18654",
    the old L18449 to L18453 and L18512 to L18513. N-5: FOLLOWUPS
    **Where**. N-6: the new FOLLOWUPS `mr-mixed-md1-copy-collision-advice`.
- **The 26 "as built" re-marks: all 26 checked.** Each quoted text is
  present at `9b0460ca`, and each errata section named exists in E57.
  - `common.rs` L235, L247, L257 (the length tails; E57 "Spec PR 58
    build" 1).
  - The vector `m10a_kit_vec_card_length.json` has no `mk encode` line
    (item (b)).
  - `plates.rs` `compare_text` L2130 to L2150 ("its seat check needs
    every seat's key: rerun with seat @<j>'s plate or seed, then compare
    it with the seat holder's (…)", including "given a key for every
    seat"; reconcile 1).
  - `seat.rs` L580: the R7-1 refusal, verbatim but for the narrowing,
    as the marker says (reconcile 3).
  - `seat.rs` L801: the sealed heir's `mr verify MR1_CARD --seeds
    KIT_SEEDS --keys KIT_PLATES "HEIR_RECORD"` (reconcile 4 and 5).
  - `verify.rs` L421: `AGAINST_TEMPLATE_ONLY` (R7-5, reconcile 7).
  - `render.rs` L646: "no seat check printed: …" (R7-2).
  - `kits.rs` L39, `SEAT_CHECK_PASSPHRASE_NOTE` (R7-2, r233 M-5).
  - The R7-4 text "seat <i>: the card carries its xpub and record <k>
    derives another" (pinned at `jf3_items.rs` L976).
  - "; or leave the value out: this verb runs without it" (pinned at
    `jf7_nits.rs` L402; E57 R7-2 item on `value_check`).
  - E57 R7-1 (a) and (b) and R7-3 match their markers. So does R7-2's
    `sc:fe28-2294-e1d5-c4f0-146d-9d55-9651-902f` vector and its 64-bit
    halves.
- **The fold's new build citations are correct at `9b0460ca`:**
  - `kits.rs` L2207 to L2210 (`card_counts` takes
    `card_fingerprint.or(fingerprint)`, so the run's fingerprint counts
    at a left-out seat) and L2788 (seat-key line fingerprint);
  - `kits.rs` L2240 to L2275 (`NOFP_LETTER_NOTE`, the own-seat note and
    the check line, under `!card.fingerprints` only);
  - `create.rs` L2411 to L2422 (the replacement print skipped whenever
    `md1_declares`), L2454 to L2461 (the warning for every `00000000`)
    and L3044 to L3047 (`creator_seats`);
  - `seating.rs` L5225 to L5262 and L5283 to L5289 (every branch by
    `inputs.fingerprints`);
  - `verify.rs` L712 to L742 (the not-confirmed refusal, with no path on
    a card that has the TLV).
- **Citations.**
  - A difflib map from `16f379d1` to `afc75bce`, with citation numbers
    masked so that the rewrapped lines pair, covered all 551
    remapped-or-kept citations of L7000 and above outside the entry.
  - 541 map exactly. The other 10 point into rewrapped blocks: L5538,
    L6649, L6650 (3), L6652, L6654 (2), L6795 and L6929. Each was read
    by hand and lands on the same text, the last two being r257 N-4's
    fix.
  - Inside the entry, all 51 distinct ranges were printed at their first
    and last lines. Each lands on its named text.
  - No code, manual or errata number changed.
- **House style: clean** apart from N-3 and N-4.
  - Every added spec line is 74 characters or fewer.
  - Parentheses, brackets, backticks and double quotes balance hunk for
    hunk.
  - No "ruled" was added.
  - `@REVIEWS` is intentional.
  - No email address appears.

## Findings

### M-1: §4 still says a canonical-order refusal on `upgrade` comes only from `--no-fingerprints` or `00000000`

- **Location:** `design/SPEC_refugium_mr1.md` L10396 to L10403.
- **Problem:** the text reads: "The refusal of a seating that differs
  from the rule can then arise only on an `upgrade`, … and there only on
  a card without fingerprints (`--no-fingerprints`) or through a
  `00000000` fingerprint, declared by the md1 or given by a record no
  seed replaces".
  - Review r256 I-1(b), folded at §7 `upgrade` L19388 to L19402, says
    the refusal also arises "between seats a mixed md1 leaves out of its
    Fingerprints TLV". There, as there, two unkeyed seats at one origin
    path fall to canonical order.
  - §4's "only" now contradicts §7.
  - This is a text that assumes a full TLV, and the r257 sweep missed
    it.
- **Fix:** read "… and there only on a card without fingerprints
  (`--no-fingerprints`), between seats a mixed md1 leaves out of the
  Fingerprints TLV an `upgrade` card keeps (§5c *Fingerprints on every
  card*, review r256 I-1(b)), or through a `00000000` fingerprint, …".
  Add the line to item (10)'s list of texts.

### M-2: The typed-letter rule's scope differs between the spec and its Build impact, and a keyed left-out seat's consent is taken in silence

- **Location:**
  - §5c L11929 to L11938 ("at a seat a mixed md1 neither keys nor
    fingerprints");
  - §7 `create` L18046 to L18051 and L18077 to L18091;
  - Build impact (10), L7664 to L7666 ("going by the seat's declared
    fingerprint, not the card's TLV");
  - FOLLOWUPS `mr-jf8-build-spec-items` **What** (L1228, same words).
- **Problem:**
  - **(a) The refusal's scope.** The spec refuses at a left-out seat the
    md1 neither keys nor fingerprints. The Build impact and FOLLOWUPS
    say the form, consent and line go by "the seat's declared
    fingerprint". At a left-out seat the md1 *keys*, the card declares
    none, so a port that follows the Build impact refuses that seat
    without `--accept-typed-letter`, where the spec does not.
    - The two are not the same rule.
    - The build's `--no-fingerprints` precedent (`seating.rs` L5244 to
      L5256) refuses keyed seats too, so neither reading is "as built".
  - **(b) A consent taken in silence.** Under the spec's scope, a keyed
    left-out seat given `--accept-typed-letter @j`, with no seed, no
    `--word1 @j` and not a record's hot seat, needs no consent.
    - The four warning texts at L18074 to L18093 do not fit it.
      - The second needs "the card declares a fingerprint for the seat".
      - The third and fourth need `--word1` or `--hot-record`.
    - So none is printed, and the consent is taken in silence. L18071 to
      L18073 forbid that ("A consent that nothing in the run needs is
      warned of, never taken in silence").
  - **(c) Tests.** The new tests cover only the refusal and the line.
    None covers:
    - the check command's device-record form at such a seat;
    - the second text *not* printed at a left-out seat;
    - the second text still printed at a seat the mixed md1 declares.
- **Fix:**
  - Pick one scope and state it in all three places. Suggested: "at a
    seat the card neither keys nor declares a fingerprint for", in the
    Build impact and FOLLOWUPS as "going by whether the card keys the
    seat or declares a fingerprint for it".
  - Give the keyed left-out seat a warning text. Suggested:
    "`--accept-typed-letter @j`: the card carries seat @j's xpub, which
    seats its seed whatever its letter; the flag changes nothing"
    (*default*). Alternatively, state that such a seat is refused as on
    a `--no-fingerprints` card, matching the build's precedent.
  - Add the three tests in (c).

### M-3: The consequence line's seats are "the run's seeds" in the text and the creator's role in the cited code

- **Location:**
  - §5c L13520 to L13521 and L13531 to L13533;
  - item (10), L7524 to L7527;
  - Build impact (10), L7662 to L7663;
  - FOLLOWUPS **What** ("that the run's seeds fill").
- **Problem:** the rule says the line lists the left-out seats "the
  run's seeds fill". Its reason and the Build impact cite `create.rs`
  L3044 to L3047, which is `creator_seats(&roles, …)`, defined at L1588
  to L1600: the seats whose letters the *creator's role* lists.
  - These differ whenever a seed given to the run is listed by another
    role, for example a co-signer's seed brought to the sitting.
  - The quoted line says "keep the device record of every seat with the
    creator's kit". That fits the creator's seats, not a co-signer's.
  - A port can print either set.
- **Fix:** read "for those of them the creator's role's seeds fill
  (none listed, and no line, when none does), as `--no-fingerprints`'
  list" in §5c, item (10), the Build impact and FOLLOWUPS. Alternatively,
  keep "the run's seeds" and cite a new computation rather than
  `creator_seats`.

### M-4: §1a's "erring on the safe side" is not safe at a kit whose seeds fill only left-out seats

- **Location:** §1a L8064 to L8069 and L8112 to L8115; §5c L12497 to
  L12500; build `kits.rs` L2207 to L2234.
- **Problem:** the build counts the run's fingerprint at a left-out seat
  (`card.fingerprints && s.card_fingerprint.or(s.fingerprint) != 0`).
  The fold states this as built, "erring on the safe side". Take a
  co-signer's or open heir's kit whose seeds fill only seats a mixed md1
  neither keys nor fingerprints:
  - **(a)** It gets `PASSPHRASE_TEST_NOTE`, "this kit's card lets a
    thief of this kit test passphrase guesses offline: …, or keep this
    kit's card apart from its ms1 plates". The card there carries
    nothing of the kit's seats, so the claim is false, and the offered
    alternative protects nothing.
  - **(b)** Because `card_note` is then true, the build suppresses
    `SEAT_CHECK_PASSPHRASE_NOTE` (L2233 to L2234). That note names the
    test the kit does give: its `--seat-check` values, whose wallet
    halves hash its own seed's key, with its mk1 plates of every other
    seat.
  - **(c)** So a holder who follows the printed alternative, keeping
    the card apart with a weak passphrase, keeps a working offline test
    in the kit and is told otherwise.
  - The same void alternative exists on a full-TLV open kit that carries
    values (since R7-2). The fold's own text, "where the card note above
    is printed it already names the test", hides it. The left-out case
    extends a gap that predates this fold.
- **Fix:**
  - At L8064 to L8069, follow r113 M-4 per seat: "the card counts only
    where it declares a fingerprint, or keys a seat, the kit's seeds
    fill; at a seat a mixed md1 leaves out it does not, so such a kit
    gets the `--seat-check` or seat-key note instead (*default*, not yet
    built: the card note's 'keep this kit's card apart' protects nothing
    there; as built, `kits.rs` L2207 to L2210 counts the run's
    fingerprint)".
  - Drop "erring on the safe side", and fix L8112 to L8115 and L12497 to
    L12500 to match.
  - Add the `kits.rs` change and a test to Build impact (10) and
    FOLLOWUPS: a co-signer's kit at a left-out seat carrying the
    seat-check note and no card note.
  - File the full-TLV case in FOLLOWUPS: the card note's alternative is
    void wherever the kit carries values.

### M-5: A seat that declares `00000000` is treated as "declares a fingerprint" by the new per-seat typed-letter rule

- **Location:** L18077 to L18083 (the second consent text, now "the
  card declares a fingerprint for the seat"); rule (e) L13181 to L13184;
  §5c L11923 to L11938.
- **Problem:** E29 makes a declared `00000000` a declared fingerprint.
  Rule (e) never fills a seat by it, since `00000000` is never compared
  (§4 L10056, §9 Q38; no seed has that master fingerprint).
  - A seat that keeps `00000000` with no seed is reachable two ways:
    `create` with a `00000000` record and no seed (warned, L8398 to
    L8406), and an `upgrade` of an md1 declaring it.
  - At such a seat a wrong typed letter is as uncorrectable as on a
    `--no-fingerprints` card.
  - Yet the seat is not refused, and the consent text says "this card
    carries fingerprints, so a wrong letter of seat @j can be corrected
    at recovery", which is false there.
  - This predates the fold. But the fold rewrote this rule per seat
    ("declares a fingerprint for the seat") without carving it out.
- **Fix:**
  - Read "the card declares a fingerprint other than `00000000` for the
    seat" in the second text.
  - At L11930, extend the refusal: "so do they at a seat a mixed md1
    neither keys nor fingerprints, or that declares `00000000`, …"
    (*default*, not yet built: rule (e) compares no `00000000`).
  - Alternatively, record it in FOLLOWUPS `mr-jf8-build-spec-items` as a
    spec-thread item. Note that `seating.rs` L5283 to L5289 gives the
    false text today.

### M-6: The own-seat check line adopted for left-out holders is an unstated build text, and it omits the kit's seat-check values

- **Location:** §5c L13537 to L13548 ("and the own-seat note, …, with
  its check line"); build `kits.rs` L2266 to L2273.
- **Problem:**
  - The spec has no text for R7-16's own-seat note or its check line
    anywhere outside this new sentence. The sentence quotes the note but
    adopts "its check line" by reference to the build.
  - That line is `mr verify MR1_CARD --network <net> --seeds
    "THEIR_OWN_SEED" --keys THEIR_KIT_MK1_PLATES "THEIR_DEVICE_RECORD"`.
    It has no `THEIR_KIT_SEAT_CHECKS`, while §6's checklist command for
    the same holder (L16587 to L16589) carries them.
  - On a sparse card the co-signer's kit carries values for its plate
    seats (the untied-possible seats, R7-1 (b)). A holder who runs the
    kit's own line therefore ends "verify: passed, but … only filled",
    a result the checklist's form avoids.
  - The `--no-fingerprints` kit has the same gap today; the fold
    extends it.
- **Fix:** spell the check line in §5c: "with its check line, `mr verify
  MR1_CARD --network <net> --seeds "THEIR_OWN_SEED" --keys
  THEIR_KIT_MK1_PLATES "THEIR_DEVICE_RECORD" THEIR_KIT_SEAT_CHECKS`, as
  §6's checklist gives it (*default*, not yet built: as built, `kits.rs`
  L2268, without the values, so the run ends 'passed, but …')". Add it to
  Build impact (10), FOLLOWUPS and the kit-notes test.

## Nits

### N-1: The sealed heir's sheet clause still reads as if the line's fingerprint were the card's

- **Location:** L18645 to L18647 and L18664 to L18665.
- **Problem:**
  - "<fp> the line's fingerprint, `00000000` where the line gives none,
    as only a seat whose card declares no fingerprint, or `00000000`,
    does". At a seat a mixed md1 leaves out, the card declares none, but
    the seat-key line gives the run's fingerprint (`kits.rs` L2820, as
    the fold states at L12543 to L12546).
  - "The fingerprint, which the card carries" is false there too.
  - The output as built is fine. Only the explanations are wrong.
- **Fix:** read "…, as only a seat whose line prints none does (a seat
  whose card declares none on a `--no-fingerprints` card, or
  `00000000`)" and "the fingerprint, which the card carries (or, at a
  seat a mixed md1 leaves out, the seed's own, §5c), …".

### N-2: A parenthesis with no verb

- **Location:** L12497 to L12500.
- **Problem:** "(review r197 M-5; at such a seat the card note, which the
  build gives there, §1a, review r257 I-1)" does not say what the card
  note does. The meaning is that it stands in place of the line note.
- **Fix:** read "…; at such a seat the creator's kit carries the card
  note in its place, as the build gives it there, §1a, review r257
  I-1)". Adjust it if M-4 is taken.

### N-3: The new §7 `create` clause has no *default*

- **Location:** L18047 to L18048.
- **Problem:** "(§5c, review r257 I-1, not yet built)" marks a fold
  decision without *default* and without a reason. Its §5c twin (L11935)
  has both.
- **Fix:** read "(§5c, *default*, review r257 I-1, not yet built: step
  (e) cannot correct a letter there)".

### N-4: Ragged rewraps

- **Location:** L8070, L8252, L9223, L9605, L9617, L9942, L12354, L13464,
  L13487, L13586, L13855, L16969, L17129, L19639, L19748, L19791 and
  L20548, among others.
- **Problem:** the rewrapped markers leave stub lines of 2 to 22
  characters, such as "    origin", "  for" and "    run is". This is
  legal under the 74-column rule, but it is noisy in later diffs.
- **Fix:** refill those paragraphs at the next touch.

### N-5: `--word1 @j` lifts the consent at a left-out seat, which R8-1 calls no independent evidence

- **Location:** L18084 to L18087 (the third text), reached by the
  per-seat rewrite at a left-out seat.
- **Problem:** R8-1 (L10284 to L10291) holds that `--word1 @j=WORD`, like
  `--seat-map`, is typed by the same person with the same belief about
  the numbering.
  - It fixes the letter's value, never which seat the holder's is.
  - At a left-out seat, rule (e) can no more undo a numbering error than
    on a `--no-fingerprints` card.
  - The behaviour is the `--no-fingerprints` precedent (build readings
    of PRs 48 and 49, item 6), so it is consistent with the build. It is
    not discussed against R8-1, though.
- **Fix:** add to L11935's reason: "`--word1 @j` confirms the letter as
  on a card without fingerprints, never the seat, journeys r8 R8-1; a
  wrong numbering is the role table's and the holder's check's to catch"
  (*default*).
