# REVIEW-mr1-r259

Scope: `git diff afc75bce b664ed39` on branch `claude/spec-thread-4-vlz8ap`.
This is the fold of `REVIEW-mr1-r258.md` plus the second per-seat sweep
in the §4 entry "Journeys round 8 build: the build's spec items" (now
L7410 to L7824), its normative edits and `design/FOLLOWUPS.md`. The whole
fold is checked against `ee692025`. The build was read at
`origin/claude/project-thread-o0042a` `9b0460ca`. Line numbers are at
`b664ed39` unless marked otherwise.

Tally: C / I / M / N = 0 / 2 / 6 / 3

## Summary of checks

- **(1) Is (b) safe? Recommendation: keep (b), seating by letter, not
  the build's refusal, once I-1, I-2 and M-1 are fixed.** Reasons:
  - **The letter is not a numbered input.** At recovery the letter is
    the card's stored seat map: derived from the seed when `upgrade` was
    given it, or typed under the consent §5c now demands at such a seat
    (L12043 to L12060). R8-1 concerns what the minter types at minting
    (`--keys`, `--seat-map`, `--word1`). Seating by the stored letter
    adds no new trust in a typed number. It replays the binding the card
    already carries, exactly as step (c) does on every
    `--no-fingerprints` card.
  - **Seating is not confirmation.**
    - The seat stays unconfirmed: §7 `verify` L19890 to L19904, §5c
      `member`/`address` L13880 to L13892 (Q31, R8-5).
    - Only a device record, a plate or a two-half `--seat-check` value
      confirms it.
    - So a wrong-lettered or stranger seed is never *passed*.
    - In `export` it can mis-seat, but a single seed of the letter is
      already the build's sole candidate there (`fp_candidates`, L3566
      to L3620, falling(1, 1) = 1). Step (b) changes no `export` seating
      outcome; it only changes the labelling.
  - **The build's refusal breaks the fold's own remedy.**
    - In `member` and `address` a record only confirms, never supplies
      (§5c L13884; build `confirmers`).
    - So, as built, at a left-out unkeyed seat `bc` fills nothing, and
      `fp_candidates` refuses outside `export` (L3600 to L3602), even
      with the device record given.
    - The consequence line the fold prints ("keep the device record of
      every seat … and bring it to every `mr address`", L13659 to
      L13661) therefore does not work as built. With the refusal kept,
      the creator's hand-out is dead at those seats unless a plate is
      given.
    - The refusal's text, "no given seed has its fingerprint", is also
      false: the seat has no fingerprint.
  - **Conditions.**
    - The hot seat (I-1) and r34 M-3's keyed-seat rule (I-2) must go per
      seat too, or (b) mis-seats or refuses.
    - The Build impact must say that the letter fill is unconfirmed
      (M-1).
    - Add the hand-out argument above to (c)'s *default* reason (N-3).
- **(2) Is (a)'s declared-plus-left-out admission sound?** Yes for an
  unkeyed left-out seat:
  - The declared seat takes its seed by fingerprint.
  - That seed is no candidate at the left-out seat, by r26 M1 and (c).
  - A wrong passphrase on the declared seed leaves the declared seat
    empty, so the run is refused or offers candidates, never a silent
    swap.
  - **Not** for a *keyed* left-out seat (I-2).
  - The rule counts seats, not seeds, and its reason fails at a
    `00000000` seat (M-3). Its prints name the left-out seat as "seated
    by fingerprint" (M-4).
- **(3) r258 findings: all folded.**
  - M-1: L10489 to L10496.
  - M-2:
    - one scope in §5c (L12043 to L12047), §7 `create` (L18197 to
      L18203), Build impact (L7710 to L7714) and FOLLOWUPS **What**;
    - the keyed-seat consent text (L18237 to L18244);
    - the three tests (L7728 to L7731).
    - The new text's scope is too wide (M-2 below).
  - M-3: L13657 to L13671, item (10) L7524 to L7529, FOLLOWUPS.
  - M-4: §1a L8147 to L8158 and L8201 to L8205, §5c L12620 to L12624,
    `card_counts` in Build impact, and the new FOLLOWUPS
    `mr-card-note-apart-alternative-void`. The Build impact's wording
    has a trap (M-6).
  - M-5: L12043 to L12048, L18228 to L18233, rule (e) L13317 to L13321
    and a test (L7728).
  - M-6: L13680 to L13690, Build impact L7717 to L7718 and the test at
    L7733 to L7734.
  - N-1: L18807 to L18810 and L18828 to L18829.
  - N-2: L12620 to L12624.
  - N-3: L18201 to L18203 (*default* with a reason).
  - N-5: §5c L12049 to L12060, `create` L18245 to L18248, Build impact
    L7712 to L7713, and the new FOLLOWUPS
    `mr-word1-lifts-typed-letter-consent`. Its `seating.rs` L5249 is the
    typed-letter refusal's `word1` test, as cited.
  - N-4 is neither refilled nor recorded as left (N-1 below).
- **(5) Build citations at `9b0460ca`.**
  - These are correct:
    - `Seater::bc` L3465 to L3522;
    - `would_fill` L2198 to L2211;
    - the (a0) `would` L2609 to L2617;
    - `fp_candidates` from L3566;
    - `no_fingerprint_seed` L3848;
    - `create_letters`' shared-letter prints and refusal L5183 to L5199;
    - `SeatNoFingerprintKnown` L5201;
    - L1032;
    - typed-letter texts L5225 to L5262 and L5283 to L5289;
    - `verify.rs` L712 to L742 and L721 to L732;
    - `kits.rs` L2207 to L2210, L2233, L2240 to L2275, L2505, L2531,
      L2788, L2820, L2868 and L2972;
    - `UpgradeSharedLetterNoFingerprints`, "keep the Fingerprints TLV"
      (`error.rs` L1554);
    - FOLLOWUPS' `PASSPHRASE_TEST_NOTE` L34 and the `--word1` consent
      arm L5290 to L5296.
  - `LetterInputs` is off by two (N-2).
  - The (d) erratum is right: as built, `verify --seeds <own> --keys
    <kit plates>` at a left-out own seat is refused by `fp_candidates`
    → `no_fingerprint_seed`, "seat @<i>, letter <L>: no given seed has
    its fingerprint" with no tail (`error.rs` L1214), before `verify.rs`
    L712.
  - The second sweep missed rules that still go by the card's TLV alone:
    - `Seater::d` (L3340 to L3363; I-1);
    - the r34 M-3 block (L2777 to L2804; I-2);
    - `group_seeds` (L3769, L3784) and the stray fill (L3703) (M-1);
    - `mint_for_xpub` (L4016; M-5);
    - the plate-gap fingerprint clause (L2865; M-5).
- **(6) Citations.**
  - A difflib map from `afc75bce` to `b664ed39`, with `L\d+` masked so
    that the rewrapped lines pair, was taken over every hunk whose
    masked text is unchanged. It covered all 368 remapped spec
    citations of L7000 and above outside the entry.
    - 367 map exactly.
    - One (L7087 to L7089, old L19732 → L19906) lands one line into a
      rewrap on the same words.
    - The two rewrapped citation lists, L6649 to L6656 and L7201 to
      L7232 (46 and 145 citations, the same count before and after),
      were checked by hand. The six off-by-rewrap targets (L8206,
      L8343, L10032, L17119, L19806, L19926) each land on the same text.
    - A random 45 of the 368 were also compared old-text against
      new-text: 45 of 45 are the same text.
  - Inside the entry, all 60 distinct spec ranges of L7000 and above
    were printed at their first and last lines. Each lands on its named
    text.
  - Only the entry and the edited paragraphs gained non-citation tokens.
    No code, manual or errata number changed. Build line numbers (all
    below L7000) were not touched by the remap.
- **(7) House style.**
  - Every added line is at most 74 characters (counted in characters).
  - Parentheses, brackets, backticks and double quotes balance in every
    touched paragraph and in the entry (234/234 parentheses, 2/2
    brackets).
  - "ruled" appears only in rewrapped owner text (L551).
  - `@REVIEWS` is intentional.
  - No email address appears.
  - One new stub line, "  candidates)." (L13262; N-1).

## Findings

### I-1: Step (d) still goes by the card's TLV, so under (b) a stranger's seed takes a left-out hot seat by letter and the parent's child is never tried

- **Location:**
  - §5c (d) L13263 to L13297 ("with a Fingerprints TLV, the kept child
    whose master fingerprint equals that seat's fills it. **Without a
    Fingerprints TLV** (r23 I1) …");
  - the new (c) clause L13249 to L13262;
  - build `seating.rs` `Seater::d` L3301, its TLV arm L3340 to L3363.
- **Problem:**
  - An `upgrade` with `--hot` keeps the md1's sparse TLV. Its hot seat's
    card fingerprint is `u.md1.fingerprint(hot)` (`create.rs` L2432 to
    L2438), so the hot seat is a left-out seat whenever the md1's TLV
    leaves out the seat `--hot` names.
  - At recovery, (d)'s TLV arm finds no kept child with the seat's
    (absent) fingerprint and returns without deciding the seat (L3340
    to L3346: `return Ok(())` before `decided.insert`).
  - (c) now seats "a seat it declares no fingerprint for" by its letter.
    The hot seat's letter is the child letter, so the first given seed
    of that letter whose fingerprint is no seat's fills it silently:
    - a stranger's seed, one time in 16 per extra seed;
    - or the user's own seed of another wallet.
  - The parent's derived child is never tried there.
  - This is exactly what r23 I1's no-TLV rule exists to stop: "So a
    stranger's child never silently displaces the right seed, in a cold
    seat or in the hot seat" (L13295 to L13297).
  - With no such seed, the seat stays empty and the card is unrecoverable
    from its parent seed: as built today, and still under the fold.
- **Fix:** in (d), after "**Without a Fingerprints TLV** (r23 I1)", read
  "(and, on a card with it, at a hot seat it declares no fingerprint
  for, a seat a mixed md1 leaves out, §5c *Fingerprints on every card*)".
  Then add "(*default*, not yet built: (c) seats such a seat by its
  letter, so without this a stranger's seed of the child letter would
  take it; as built, `seating.rs` `Seater::d` L3340 to L3363 goes by the
  card's TLV and leaves the seat open)".
  - Add `Seater::d`'s arm, with `fill_child`'s `confirmed` flag going by
    the seat's declared fingerprint, to Build impact (10) and FOLLOWUPS
    **Where**/**What**.
  - Add two tests:
    - an `upgrade --hot` of a mixed md1 that leaves the hot seat out,
      whose `export` with the parent seed seats the child;
    - the same with a stranger seed of the child letter, which gives
      candidates, not a silent fill.
  - Alternatively (*default* if simpler), have `upgrade` refuse a mixed
    md1 whose `--hot` seat its TLV leaves out, naming the re-encode
    remedy of (a).

### I-2: r34 M-3's "keyed seat still needs its fingerprint" refuses the keyed left-out seat that (a) admits beside a declared seat of its letter

- **Location:**
  - §5c L13196 to L13204 ("on a card with a Fingerprints TLV, a keyed
    seat whose letter a given seed has, whose fingerprint no given seed
    has, and which no given plate fills, fails `verify` and is refused
    by `member` and `address`");
  - (a)'s admission at L11980 to L11988;
  - build `seating.rs` L2777 to L2804.
- **Problem:**
  - (a) admits a letter with at most one left-out seat, "keyed or not".
    Its reason: "a seed whose fingerprint is another seat's is never its
    candidate".
  - Take declared seat D and keyed left-out seat K, both letter C. Run
    `verify` (or `member`/`address`) with D's seed and not K's; this is
    the co-signer whose own seat is D, checking their kit.
  - (a0) fills K from the Pubkeys TLV. With `would` going per seat (the
    Build impact's (a0) change), D's seed is not K's candidate, so
    nothing is `supplied`.
  - The r34 M-3 block then fires: `self.fps && hands_out() && !supplied
    && self.seeds.iter().any(|s| s.letter() == l)`, D's seed having
    letter C. It returns `no_fingerprint_seed(K)`: "seat @K, letter C:
    no given seed has its fingerprint", with no tail since K declares
    none.
  - So the holder's own check fails on an admitted card, with a false
    text.
  - The spec rule is card-level ("on a card with a Fingerprints TLV"),
    and the second sweep did not list it. Its "(a0) step's `would`"
    item (L7740) does not reach this block.
- **Fix:** at L13197, read "on a card with a Fingerprints TLV, a keyed
  seat it declares a fingerprint for, whose letter …". Then add: "at a
  keyed seat it declares none for (a seat a mixed md1 leaves out, §5c),
  a given seed of its letter whose fingerprint is no seat's is compared
  with the card's xpub as in (a0), and a seed whose fingerprint is
  another seat's is that seat's and is not compared (*default*, not yet
  built, r26 M1: no fingerprint there to need; as built, `seating.rs`
  L2777 to L2804 goes by the card's TLV)".
  - Add the block to Build impact (10) and FOLLOWUPS.
  - Add a test: an `upgrade` of a mixed md1 whose declared seat and
    keyed left-out seat share a letter; `verify --seeds <the declared
    seat's seed> --keys <its kit's plates>` passes.

### M-1: (b)'s Build impact does not say the letter fill is unconfirmed, and two more TLV-only seating rules are left out

- **Location:** Build impact (10) L7739 to L7742; FOLLOWUPS
  `mr-jf8-build-spec-items` **What**; build `seating.rs` `bc` L3471 to
  L3480, `group_seeds` L3769 and L3784, stray fill L3703.
- **Problem:**
  - (b)'s safety rests on the fill staying unconfirmed (§7 `verify`
    L19890 to L19895; §5c L13883 to L13892). The cited `bc`'s TLV arm
    fills with `fill_seed(i, si, true)`, which pushes
    `Confirmation::FingerprintsTlv` (L3444 to L3453).
  - A port that changes only `would_fill`, the first function the Build
    impact names, therefore marks a letter-seated seat as confirmed. A
    stranger's or a wrongly typed letter's seed would then pass
    `verify`, `member` and `address` unconfirmed by anything.
  - The one `verify` test listed would catch it there. No test covers
    `member` or `address`, which are the verbs the consequence line
    sends the creator to.
  - Two more rules go by the card's TLV alone and are not in the second
    sweep's list of rules that "hold per seat already" (L7578 to L7587):
    - `group_seeds` offers a seed in an undecided plate group only at a
      seat of its fingerprint (`!self.fps || seat_fp == Some(fp)`,
      L3769) and marks it `confirmed: self.fps` (L3784);
    - the stray fill (L3703) does the same.
- **Fix:** in Build impact (10), after "so such a seat is seated by (c)",
  read ", filled unconfirmed (`fill_seed(…, false)`, no
  `Confirmation::FingerprintsTlv`); `group_seeds` (L3769, L3784) and
  the stray fill (L3703) going by the seat's declared fingerprint too".
  - Add tests: `address` and `member` with the creator's seeds at a
    left-out unkeyed seat, which are refused as unconfirmed without the
    device record and issued with it.
  - Mirror the change in FOLLOWUPS.

### M-2: The new keyed-seat consent text has no card condition, so it pre-empts the `--no-fingerprints` refusal's consent at a keyed seat

- **Location:** §7 `create` L18237 to L18244 ("or, when no given seed
  checks it and the card keys the seat and declares no fingerprint
  other than `00000000` for it, …"), and Build impact L7714.
- **Problem:**
  - On a `--no-fingerprints` card every seat "declares no fingerprint".
    The fold's own (a) reason says that `--no-fingerprints` refuses
    keyed seats too (L11988; build L5244 to L5256), so the consent is
    needed there and taken.
  - Read as written, the third text holds at such a seat. It is also
    tried before the `--word1` text, "the first of these five that
    holds" (L18258).
  - So a needed consent prints "the flag changes nothing", the false
    text r193 M-2 removed in another form.
- **Fix:** read "… and, on a card with the Fingerprints TLV, the card
  keys the seat and declares no fingerprint other than `00000000` for
  it, …". Add the same words to the Build impact and FOLLOWUPS, and add
  a test: `--no-fingerprints` with a keyed seat given
  `--accept-typed-letter`, which prints no "changes nothing".

### M-3: (a) counts seats, not seeds, and its reason fails at a seat declaring `00000000`

- **Location:** §5c L11972 to L11992; §7 `upgrade` L19392 to L19394;
  Build impact L7736 to L7738; FOLLOWUPS **What**.
- **Problem:**
  - **(a) Seats, not seeds.** The refusal fires "when two or more seats
    of one letter are seats the card declares no fingerprint other than
    `00000000` for". Two left-out seats filled by **one** seed
    (`--same-seed`) are such a pair once another seed of that letter
    fills a declared seat (the letter is then shared, `create_letters`
    L5111 to L5155).
    - The upgrade is refused with "seats <list> have different seeds of
      letter C", which is false.
    - Recovery would seat both seats from the one seed left by (c).
  - **(b) The `00000000` seat.** The admission's reason says the single
    such seat takes "the one seed left by (c)". When that seat declares
    `00000000`, (c) does not seat it: (c) covers only "a seat it
    declares no fingerprint for" (L13251 to L13252), and such a seat is
    filled only by a plate that carries it (§4 step (1)).
- **Fix:**
  - Read "when two or more seats of one letter whose seeds differ (by
    the seeds or the fingerprints the run knows) are seats …".
  - Read "that seat taking the one seed left by (c), below, or, at a
    seat declaring `00000000`, only its plate".
  - Mirror both in §7 `upgrade`, the Build impact and FOLLOWUPS.
  - Add a test: a same-seed pair at two left-out seats beside a declared
    seat of the letter, issued.

### M-4: For an admitted declared-plus-left-out pair, `upgrade`'s shared-letter prints say "seated by fingerprint"

- **Location:** §5c L11992 to L11994 ("seats <list> share letter C and
  are told apart only by this card's fingerprints: …"); §7 `upgrade`
  L19394 to L19396 ("on this card, seats <list> are seated by
  fingerprint: it must carry its Fingerprints TLV").
- **Problem:**
  - Under (c) the left-out seat of an admitted pair is seated by its
    letter, as the one seed of the letter whose fingerprint is no
    seat's.
  - Both prints list it as seated by fingerprint. The fold's (a) reason
    calls the build's print "false there" for the refused case, but it
    is still printed, unchanged, for the admitted one.
  - The heir's instruction, "give every seed of letter C", stays right.
- **Fix:** for a letter with one such seat, read "seats <list> share
  letter C: seat @<d> is told apart by this card's fingerprint, and
  seat @<u> takes the seed of letter C that is no other seat's: an heir
  must give every seed of letter C" (*default*, not yet built). Add it to
  the Build impact and the admitted-pair test.

### M-5: Mint hints at a left-out seat print `--privacy-preserving`, which mints a plate `mr` then refuses

- **Location:** build `seating.rs` `mint_for_xpub` L4012 to L4018 (`let
  fp = if self.fps { self.seat_fp[i] } else { None }`), used by the
  `SeatMissing` remedy (L4466 to L4471) and `no_fingerprint_seed`
  (L3886 to L3897); the plate-gap clause L2860 to L2871. The second
  sweep's closing list (L7578 to L7587) omits both.
- **Problem:**
  - **(a) The mint hint.** At a seat a mixed md1 leaves out, `seat_fp`
    is `None`, so the printed `mk encode` mints a fingerprint-free
    plate. The fold keeps §4's refusal of such a plate on any card that
    declares fingerprints (L10077 to L10098, "`mr`'s refusal below
    holds there too"; L7584 to L7586). The remedy therefore leads to a
    refused plate.
  - **(b) The gap text.** The clause says a plate at such a seat's path
    carries "fingerprint <f>, which no seat at <p> declares: a plate of
    another card, or minted with a mistyped fingerprint". That is false
    for a plate the kit-plate lines told the user to mint with the
    seed's own fingerprint (§7 kit plates, L19132 to L19142).
- **Fix:** add both to the second sweep:
  - "the mint hint (`seating.rs` L4016) prints the record's own origin
    fingerprint at a seat the card declares none for, as the kit-plate
    lines do";
  - "the plate-gap clause (L2865) names no 'another card' for a seat
    that declares none" (*default*, not yet built).
  - Add them to the Build impact, with a test for `member` or `address`
    at a left-out seat given only its record, whose printed `mk encode`
    carries `--origin-fingerprint`.

### M-6: "`card_counts` reading `card_fingerprint` alone" is wrong if ported literally

- **Location:** Build impact (10) L7719 to L7721; FOLLOWUPS **What**
  ("`card_counts` … counting the card at no seat it declares none for");
  build `kits.rs` L2205 to L2210, `KitSeat::card_fingerprint` doc L518
  to L524, `KitCard::new` L878.
- **Problem:**
  - `card_fingerprint` is `None` in two cases: at a left-out seat, and
    wherever `KitCard` leaves it unset. The doc says "`None`: the card's
    is [`Self::fingerprint`]", and `KitCard::new` sets `None`.
  - The literal port `card.fingerprints && s.card_fingerprint !=
    Some(zero)` is still true for `None`, so the card still counts at a
    left-out seat.
  - A port that instead treats `None` as "declares none" drops the card
    note on every path that leaves the field unset, a full-TLV card
    included.
- **Fix:** read "`card_counts` counting a seat only where the card
  declares a fingerprint other than `00000000` for it (`card_fps`,
  carried as its own field, e.g. `declared: Option<Fingerprint>` set
  from `card_fps` on every path, not by `card_fingerprint`'s fallback)".
  Mirror it in FOLLOWUPS.

## Nits

### N-1: r258 N-4 is neither done nor recorded, and the fold adds a stub line

- **Location:** entry L7823 ("REVIEW-mr1-r258.md: 0 / 0 / 6 / 5,
  folded"); new L13262 ("  candidates)."); the r258 N-4 stubs, such as
  "  for" and "  plate or" (old L19748 and L19791).
- **Problem:** earlier entries record a ragged-line nit they left
  ("pre-existing ragged line, left", L3816). This one says "folded".
- **Fix:** read "0 / 0 / 6 / 5, folded but N-4 (ragged rewraps, left
  for the next touch)", and refill L13261 to L13262.

### N-2: `LetterInputs` is cited from its first field

- **Location:** L7738 ("`LetterInputs` (L4790 to L4821)").
- **Problem:** the struct opens at L4788 (doc L4786). L4790 is the
  `seeds` field's doc line.
- **Fix:** read "(L4788 to L4821)".

### N-3: (c)'s *default* reason omits its strongest ground

- **Location:** L13254 to L13262.
- **Problem:**
  - The reason says only that "no fingerprint can match there".
  - It leaves out that the build's refusal also defeats the fold's own
    consequence line: in `member` and `address` a record only confirms,
    so as built no device record ever lets `address` use such a seat.
  - It also leaves out that step (c)'s fill confirms nothing, which is
    why the letter, a stored seat map rather than a typed number, is
    safe under R8-1.
- **Fix:** add ": the letter is the card's stored seat map, not a typed
  number (journeys r8 R8-1), and the fill stays unconfirmed, so only a
  device record, plate or value passes it; as built, `member` and
  `address` refuse such a seat even with its device record, which only
  confirms there, so the consequence line's 'bring it to every `mr
  address`' could not be followed".
