# REVIEW-mr1-r257

Scope: `git diff 4eb6bf9c 16f379d1` on branch `claude/spec-thread-4-vlz8ap`
(the fold of `REVIEW-mr1-r256.md` into the §4 entry "Journeys round 8
build: the build's spec items", L7410 to L7674, its normative edits and
`design/FOLLOWUPS.md`), against `ee692025` for the whole fold. Build read
at `origin/claude/project-thread-o0042a` `9b0460ca`; errata E58 from the
scratch copy.

Tally: C / I / M / N = 0 / 1 / 5 / 6

## Summary of checks

- **r256 findings: all answered.** One answer is incomplete (I-1 below).
  - I-1 (a) to (d) are folded at L19241 to L19261, L9898 to L9911 and
    L13406 to L13418, with Build impact (10).
  - M-1 is folded as "Erratum to the "Journeys round 8 build: the bag
    step's fingerprint" entry, above" inside item (10), L7500 to L7506.
    This is the house form (compare L5642, L5861, L6348, L6478). The
    merged entry's own text (L7357 to L7408) is untouched apart from
    remapped citations, so no history was rewritten. That is acceptable,
    but the erratum misses one clause (M-2 below).
  - M-2 to M-4 and N-1 to N-8 are folded. The L20733 note is folded at
    L20830 to L20831: "every time lock of this set is before the tip
    …" matches `current.rs` `TIME_MEMBERS_ENDED` and §7 L17218.
- **N-8's filled-in FP: correct values.** The build's `printed_fps`
  (`create.rs` L2448 to L2450) is `card_fps[i].or(letters.fingerprints[i])`,
  and `KitSeat::card_fingerprint` is `Some(00000000)` for a declared
  `00000000`. So `card_fingerprint.or(fingerprint)` gives:
  - `00000000` exactly where the card keeps a declared `00000000`, which
    is where §4 step (1) needs it;
  - the card's real fingerprint at every other declared seat;
  - at a seat a mixed md1 leaves out, the run's, here the creator's
    seed's own master fingerprint, while `mr decode` prints "@i none".

  A plate minted there with that fingerprint passes, because the slot
  declares none and `mr`'s card-level refusal (`seat.rs` L571 to L583)
  fires only on a fingerprint-free plate. The spec's reason text has a
  contradiction, though: see M-1.
- **I-1(d)'s line is safe.** The quoted clause is the first clause of
  `seedrun.rs` `nofp_consequences` (L76) verbatim, apart from the
  "seat"/"seats" plural. The build refuses such a seed in `verify`
  (`verify.rs` L712 to L742), so "will refuse such a seed without a
  record" holds. Its scope is under-specified: see M-3.
- **"As built" quotes match `9b0460ca`.** New or changed build references
  checked:
  - `seat.rs` L580 (and L613, L723);
  - `seedrun.rs` L58;
  - `create.rs` L2432 to L2438, L3058 and L3099;
  - `kits.rs` L2515, L2519 to L2528 and L2531 to L2535;
  - `uprun.rs` L199 to L210, and `with_remedy` L340 to L344;
  - the tests `jf7_spec59.rs` L848, `jf2_items.rs` L3649 and L3661,
    `jf8_pr63.rs` L126, L185, L278 to L291, L401, L437 and L519,
    `jf7_items.rs` L781, `jf8_b_advice.rs` L125, L256, L375 and L558,
    and `jf6_items.rs` L2662.

  The texts E58 Part B (3), (4)(b) and (10)(a) to (c) are confirmed
  built (E58 L13033 to L13105).
- **Citations: clean, apart from two Nits.**
  - A difflib map from `4eb6bf9c` to `16f379d1` covered all 497
    remapped spec-line citations outside the entry. 489 map exactly.
  - The other 8 point into blocks this fold edited: L6650, L6780,
    L6795, L6809, L6810, L6903, L6929, and L7155 (the N-5 fix, now
    L12302, correct). Each still lands on its edited block; two
    citations end one line early (N-4).
  - No unchanged line cites a moved target.
  - Every new citation in the entry was checked at its start and end.
  - No code, manual or errata number changed.
- **House style: clean.**
  - No added line is over 74 characters, counted in characters.
  - Parentheses, brackets, backticks and quotes balance hunk for hunk.
  - No new "ruled" appears.
  - Each new *default* gives a reason.
  - `@REVIEWS` is the intentional placeholder.
  - No email address appears.

## Findings

### I-1 — ST-B8's sparse TLV still leaves texts that assume a full TLV

- **Location:** `design/SPEC_refugium_mr1.md`:
  - §2 L8288 to L8296 and L8318 to L8324;
  - §7 `verify` L19594 to L19597;
  - §5c L13520 to L13532 (the `--no-fingerprints` letter note for
    co-signers' and heirs' kits);
  - §5c L12391 to L12396 and §1a L8039 to L8040, which are looser.
- **Problem:** the r256 I-1 fold fixed the four texts r256 named. A
  search for "card with fingerprints" and "declares fingerprints" finds
  more texts that are false at a seat a mixed md1 leaves out of the TLV
  the card keeps. The two contradictions:
  - **(a) §2, L8288 to L8296: a normative contradiction with §5c
    L13400 to L13406.** The text says "A record whose origin fingerprint
    is `00000000` … governs what a minted card declares, unless a given
    seed fills that seat …: on a card with the Fingerprints TLV the card
    then declares that seed's master fingerprint …, and `create` and
    `upgrade` print 'seat @i (typed @j): the key's fingerprint 00000000 is
    replaced by seed <n>'s <fp>; …'".
    - A sparse card has the TLV, but at a left-out seat it declares none
      (§5c: "the fingerprint the run knows there goes on no card").
    - The build agrees with §5c: `create.rs` L2410 to L2422 skips the
      print whenever `u.md1.fingerprints.is_some()`.
  - **(b) §2, L8318 to L8324: a false build warning.** "On a card with
    the Fingerprints TLV, `create` warns on such a record …: '… the card
    will carry it …'". The build (`create.rs` L2454 to L2461) prints this
    for every `00000000` record under `!a.no_fingerprints`. At a
    left-out seat the binding check accepts the record, since the md1
    declares none there, and the card then does not carry it.
- **The remaining texts are false in the same way:**
  - **§7 `verify`, L19594 to L19597.** "`verify --seeds <own seed> --keys
    <the kit's plates>` passes when the kit is as `create` printed it and
    the card carries fingerprints (the own seat is then confirmed by its
    fingerprint)". An heir or co-signer whose seat the mixed md1 neither
    keys nor fingerprints is refused: "seat @i is not confirmed: give its
    device record or mk1 plate with `--keys`" (`verify.rs` L712 to
    L742).
  - **The letter note, §5c L13520 to L13532 (`kits.rs` L2240).** It is
    given only on `!card.fingerprints`. Rule (e) cannot apply at a
    left-out seat either, so such a holder's kit carries neither the
    letter note nor the device-record note. The fold prints only the
    *first* clause of the consequence line, which addresses the
    creator. The clause "an heir's or co-signer's own seat is then
    confirmed only by their device record" is left out, so that holder
    is never told.
  - **§5c L12391 to L12396 and §1a L8039 to L8040.** "on a card with
    fingerprints the card already gives that seed's offline passphrase
    test" is likewise not true at such a seat.
- **Fix:**
  - **§2, L8291.** Read: "on a card with the Fingerprints TLV (but at a
    seat a mixed md1 leaves out of the TLV an `upgrade` card keeps, §5c,
    where the card declares none and nothing is printed) the card then
    declares …".
  - **§2, L8319.** Read: "On a card with the Fingerprints TLV, at a seat
    the card declares a fingerprint for, `create` warns …". Then add:
    "(at a seat a mixed md1 leaves out, the warning is not printed,
    *default*, not yet built: the card does not carry it there)".
  - **§7 `verify`, L19596.** After "(the own seat is then confirmed by
    its fingerprint)", add: ", except at a seat a mixed md1 neither keys
    nor fingerprints (§5c), which only the device record confirms".
  - **§5c, at the I-1(d) line (L13406 to L13418).** Add: "and the kit of
    each co-signer and heir whose seat is such a seat carries the
    device-record note a `--no-fingerprints` card's kit carries (§5c,
    journeys r7 R7-16) (*default*, not yet built: the creator's line
    reaches only the creator)". Or print the line's later clause "an
    heir's or co-signer's own seat is then confirmed only by their
    device record" as well, and say which.
  - **§5c L12392 and §1a L8039.** Qualify "on a card with fingerprints"
    with "that declares one for the seat".
  - **Build impact (10) and FOLLOWUPS `mr-jf8-build-spec-items`.** Add:
    - `create.rs` L2454 to L2461, the `00000000` warning skipped at a
      seat the card declares none for;
    - `kits.rs` L2240, the device-record note for such holders;
    - tests: an `upgrade` of a mixed md1 with a `00000000` record at a
      left-out seat, printing no "the card will carry it"; and an heir
      kit at a left-out seat carrying the note.

### M-1 — The bag-step reason now says the fingerprint is the run's "not the record's"

- **Location:** `design/SPEC_refugium_mr1.md` L12249 to L12254.
- **Problem:** the text reads "<fp> the fingerprint the kit-plate lines
  print for it, the card's, or, at a seat a mixed md1 leaves out …, the
  one the run took from its record or seed, not the record's, *default*
  …".
  - The fold inserted the left-out branch before the old clause's "not
    the record's".
  - "Not the record's" now directly contradicts "the one the run took
    from its record". At a left-out seat filled by a record it *is* the
    record's.
  - The phrase only ever meant "the card's, not the record's, where they
    differ" (the `00000000` case).
- **Fix:** read "…, the card's (not the record's, where the card keeps a
  declared `00000000`), or, at a seat a mixed md1 leaves out of the
  Fingerprints TLV the card keeps (§5c *Fingerprints on every card*),
  the one the run took from its record or seed, *default*, not yet
  built, …".

### M-2 — The M-1 erratum leaves the merged entry's decision sentence uncorrected

- **Location:** `design/SPEC_refugium_mr1.md` L7500 to L7506 (the
  erratum) and L7364 to L7366 (the merged entry's decision).
- **Problem:** the erratum corrects the PR 65 entry's reason (L7370 to
  L7373) and its first test (L7389 to L7391).
  - The entry's decision still says "the `upgrade` clause's `mk encode`
    command takes FP from the fingerprint the card carries for the
    seat".
  - At a keyed seat a mixed md1 leaves out, the card carries none, and
    the build prints the run's (`kits.rs` L2506).
  - This is the same defect r256 M-1 named. The decision is the line a
    port reads first.
  - FOLLOWUPS `mr-r7-spec-thread-items` was qualified for exactly this
    (N-7), so the spec entry is now the only place left unqualified.
- **Fix:** extend the erratum: "…, and its decision's "takes FP from the
  fingerprint the card carries for the seat" (L7364 to L7366) reads
  "takes FP from the fingerprint the kit-plate lines print for the seat:
  the card's, or, at a seat a mixed md1 leaves out, the one the run took
  from its record or seed"".

### M-3 — I-1(d)'s line does not say which left-out seats it lists

- **Location:** `design/SPEC_refugium_mr1.md` L13406 to L13412; the
  entry's item (10), L7512 to L7518; Build impact (10), L7616 to L7621.
- **Problem:** the text says "at a seat the md1 neither keys nor
  fingerprints nothing on the card confirms a seed, so `upgrade` prints
  … for those seats". Two things are left open:
  - **Which seats are listed.**
    - "Those seats" reads as every such seat, including one a
      co-signer's record or plate fills, where no seed is involved.
    - Under `--no-fingerprints`, the build's list is `creator_seats`, the
      seats the creator's seeds fill (`create.rs` L3044 to L3047).
    - The Build impact test covers only a left-out seat "a seed fills".
    - So whether the line names a left-out seat that no seed of the run
      fills is open, and a port could print it differently.
  - **The quoted text's "every seat".** It says "keep the device record
    of every seat", while the line lists only some of the seats. On a
    sparse card a creator may read it as all seats.
- **Fix:**
  - Read "…for those of them the run's seeds fill (none listed, and no
    line, when no seed fills one)".
  - Note that "every seat" there means every listed seat.
  - Add a Build impact test: a left-out seat filled by a co-signer's
    record and no seed, printing no line.

### M-4 — Item (13)'s re-pin list misses `m13b_upgrade_flag_keys`

- **Location:** `design/SPEC_refugium_mr1.md` L7631 to L7637 (Build
  impact (13)).
- **Problem:** the new "has no key" text (L19091 to L19098) changes the
  head both forms share: ", KEY its mk1 plate or the
  `[fingerprint/path]xpub` record its signer exports at <path>".
  - The no-`--seeds` form is pinned by `m13b_upgrade_flag_keys`
    (`crates/mr-cli/tests/m13b_upgrade_seating.rs` L334, its assertion
    L364): "@1 has no key: the md1 card carries no xpub for it, so give
    it as `--keys @1=KEY`; `mr` never generates a seed".
  - Only `jf2_53_upgrade_seed_for_unkeyed_seat_says_key_needed` is
    listed for re-pinning.
- **Fix:** add "and `m13b_upgrade_flag_keys`
  (`mr-cli/tests/m13b_upgrade_seating.rs` L364) re-pinned".

### M-5 — Items (14) and (15) name only the route's `let`, not the sentence that holds the glosses

- **Location:** `design/SPEC_refugium_mr1.md` L7638 to L7640 and L7652
  to L7654 (Build impact (14), (15)).
- **Problem:**
  - **The site.** Item (14) drops "STUB the (0, 0) stub `mr decode`
    prints". Item (15) moves "or copied from …" behind "; or". Both texts
    live in `bag_step`'s final `format!` (`kits.rs` L2549 to L2552, the
    string at L2550), not in the `route` binding the items cite (L2531
    to L2535).
  - **The input.** Item (15) fills FP per seat "the creator's seeds
    fill". `bag_step(card, heir)` (L2468) receives only the heir's
    `RoleDecl`, so it needs the creator's seats as a new input
    (`KitCard::seed_filled` of the creator's role, the hot seat
    included). Nothing says so.
- **Fix:** in (14) and (15), cite "`bag_step`'s closing `format!`
  (L2550)". In (15), add "`bag_step` gaining the creator's seed-filled
  seats (the caller's creator `RoleDecl`, or a `KitCard` field), the hot
  seat's FP the hot child's".

## Nits

### N-1 — §4's R7-1 refusal is still marked "not yet built"

- **Location:** L9914 to L9918.
- **Problem:**
  - The refusal "plate <k> carries no origin fingerprint, and this card
    declares fingerprints: md cannot seat it; …" is built verbatim at
    `seat.rs` L580 (errata "Spec PR 59 build: R7-1 reconcile", E58 copy
    L12060 to L12095).
  - The fold's own Build impact (10) cites that line, and the new
    parenthesis marks only its narrowing not yet built.
  - The same stale "journeys r7 R7-x, as agreed with the fix-list
    thread, not yet built" marker recurs at L9852, L13353, L13375,
    L19730 and elsewhere.
- **Fix:** at L9915, read "(*default*, journeys r7 R7-1, as agreed with
  the fix-list thread, as built, errata spec PR 59 build: …)". Or add to
  item (16)'s marker list "the other R7 markers are left for the next
  status sweep".

### N-2 — §7 `upgrade` *Keys* hangs the mixed-md1 case on the wrong branch

- **Location:** L19240 to L19246.
- **Problem:**
  - "Or none at a seat a mixed md1 leaves out of the Fingerprints TLV
    the card keeps" sits inside the "else (the card adds the
    Fingerprints TLV)" branch, but a mixed md1 is the md1-declares
    branch.
  - "The heir's plates carry the card's fingerprints (the re-mint
    print)" is inexact at such a seat, whose kit plate carries the run's
    fingerprint (`create.rs` L2448 to L2450).
- **Fix:** read "…which is the md1's declared fingerprint (none at a
  seat a mixed md1 leaves out of the TLV the card keeps, §5c, review
  r256 I-1(a)), else (the card adds the Fingerprints TLV) the seat's
  key's or seed's master fingerprint, or none on a card without
  fingerprints; the heir's plates carry the fingerprints the kit-plate
  lines print".

### N-3 — The two route glosses no longer read differently

- **Location:** L12211 and L12245 to L12248.
- **Problem:**
  - The fingerprint form's gloss now opens "XPUB and PATH from the …
    record", and L12247 gives the `--no-fingerprints` form's gloss as
    "XPUB and PATH from …". The sentence that contrasts them now
    contrasts nothing.
  - It does not say that the "FP <fp> for seat @<i> …" clause is left
    out in the second form.
- **Fix:** at L12247, read "its gloss then "XPUB and PATH from …" with
  no FP clause".

### N-4 — Three citations miss their target's first or last line

- **Location:**
  - L6795 and L6929, "L18508 to L18525";
  - L7572, "(L18452 to L18513)".
- **Problem:** the fold rewrapped L18512 to L18526. The sheet clause's
  reasons now end at L18526 ("`00000000` is); the rest"). The bracketed
  records clause item (3) marks starts at L18449 ("never stored with
  this one[; this kit's own seats' keys …"), not at L18452.
- **Fix:** cite "L18508 to L18526" at L6795 and L6929. At L7572, cite
  "(L18449 to L18453, L18512 to L18513)", and mirror the change in the
  entry's citation list (L7579).

### N-5 — FOLLOWUPS `mr-jf8-build-spec-items`' **Where** misses the I-1 sites

- **Location:** `design/FOLLOWUPS.md` L1227.
- **Problem:** **What** now lists the I-1 changes, the consequence line
  on a sparse card and the narrowed refusal. **Where** names neither
  `crates/mr-cli/src/create.rs` nor `crates/mr-cli/src/create/seedrun.rs`
  (`nofp_consequences`).
- **Fix:** append them to **Where**, with `kits.rs` L2240 if I-1's fix is
  taken.

### N-6 — A copy of a mixed md1 gets the generic collision advice

- **Location:** L19408 to L19419; build `create/sibling.rs`
  `keyless_copy` (L1063 to L1072).
- **Problem:** the "copy of that md1" advice needs "every seat's
  fingerprint declared". A keyless copy of the mixed md1 being upgraded,
  given back as `--bundle-card`, fits neither `keyless_copy` nor
  `bare_unbound_copy`, which needs no fingerprint declared. It is then
  told "the fix is `create` on a new account". This predates ST-B8,
  since it concerns the given md1 and not the minted card, but it sits
  on the same mixed-md1 path.
- **Fix:** record it in FOLLOWUPS (`mr-jf8-build-spec-items`, or a new
  entry): "a copy of a mixed md1: every fingerprint it declares equal to
  the new seat's, and none declared only where the md1 being upgraded
  declares none".
