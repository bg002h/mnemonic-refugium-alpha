# REVIEW-mr1-r256

Scope: `git diff ee692025 4eb6bf9c` on branch `claude/spec-thread-4-vlz8ap`
(`design/SPEC_refugium_mr1.md`: new §4 entry "Journeys round 8 build: the
build's spec items", L7410 to L7610, its normative edits in §4, §5c, §7, and
remapped `L` citations; `design/FOLLOWUPS.md`: `mr-bag-own-seed-zero-fingerprint`
resolved, `mr-jf8-build-spec-items` new, `mr-r7-spec-thread-items` Progress).
Build read at `origin/claude/project-thread-o0042a` `9b0460ca` (errata E58
from L12553, FOLLOWUPS `mr-journeys-rerun-fixlist-r8`,
`mr-jf8-b-spec-pr63-thread-items`, `mr-jf8-b-advice-thread-items`, reports
`whole-diff-mr-JF8-A-r1..r4`, `whole-diff-mr-JF8-B-r1, r2, r3-advice, r4, r5`).

Tally: C / I / M / N = 0 / 1 / 4 / 8

## Summary of checks

- **R8-1's final rule: intact.** No edit lets a numbered input decide a
  seat. Every seed-named line still names both readings, the re-mint first.
  The tie refusals keep both causes. The `--word1`-against-`--seat-map`
  form names both inputs, and the two no-seat fallbacks give no ready
  value. Every lead that names two readings, and every tie refusal, now
  carries the check. Checked against `platelead.rs` `text` (L89 to L191)
  and `seating.rs` `CHECK`, `check_tail`, `map_refusal` and
  `word1_refusal` (L5346 to L5420): each quoted text is verbatim.
- **§4 step (1) and a declared `00000000`: sound.** Item (15) prints
  `00000000` at a slot that declares it, so the plate satisfies step (1).
  `mr decode` prints "@i none (00000000)" for that case and "@i none" for
  a left-out seat (§7 `decode`, L20010 to L20014), so the gloss can be
  followed.
- **ST-B8 is forced, so stating it as built is right.** Member (0, 0)'s
  policy id hashes the Fingerprints TLV. Filling the TLV would change the
  md1 wallet's `WalletPolicyId`, and `upgrade --no-fingerprints` already
  refuses an md1 that has a TLV. PR 65's bag-step rule survives: the
  build prints `card_fingerprint.or(fingerprint)`. The card-level
  `verify --keys` refusal (L9834 to L9843) still refuses a
  `--privacy-preserving` plate on a sparse card. Not every text that
  assumed a non-sparse TLV was updated, though: see I-1.
- **ST-B9: safe.** The 540 s against 600 s split is already spec, at
  L2294 to L2295 (`current`'s `--min-lead` at 540 s, §6's 600 s for
  `address` and `member`). The new prefix "`mr current` offers no epoch
  of slot <S>" is true under either measure.
- **"As built" claims: match.** These were checked verbatim against
  `9b0460ca`:
  - (1) and (2): `platelead.rs` and `seating.rs`.
  - (3): `hotrun.rs` L984 to L991.
  - (4) and reading 6: the rerun tail is dropped for `verify` only, at
    `seat.rs` L556 to L560; the export line is at `export.rs` L1897 to
    L1901.
  - (6): `current.rs` L54 to L83.
  - (7): `history.rs` L1927 to L1942.
  - (8): `kits.rs` L839 to L861.
  - (9), (5) and (14)'s current form: `kits.rs` L2468 to L2535.
  - (10): `create.rs` L2432 to L2438.
  - (16): `describe.rs` L669 to L686 and `handout.rs` L1401.
  - The "not yet built" items name the right sites: `handout.rs` L251,
    `uprun.rs` L199 to L210, and `create.rs` L3099 (the stub print).
    Their test lists are incomplete: see M-2.
- **Coverage: complete.** The fold answers:
  - Part A: R8-1 (a) to (e), review r2 fold I-1, M-1 and items 6, 7, 10,
    11 and 12, re-check r3 fold M-2, N-1 and N-3, the R8-11 spec-thread
    item, and review r1 N-3;
  - Part B: ST-B1 to ST-B10 (ST-B3's readings 1, 2 and 6), review r1
    N-5, and review r5 N-2 and N-3;
  - master's FOLLOWUPS `mr-bag-own-seed-zero-fingerprint`.

  The fold does not mention one report finding, `whole-diff-mr-JF8-A-r4.md`
  N-1 (see N-1).
- **Citations: clean.** I ran a difflib line map of `ee692025` against
  `4eb6bf9c` over every changed `L` citation:
  - 548 citations were checked. 532 map exactly to a byte-identical line.
  - The other 16 point at lines the fold itself edited: old L11907,
    L11919, L11949, L11950, L16768, L18091 and L20397. Each still marks
    the start or end of its edited block. L12220 for R8-13's reasons is
    loose (N-5).
  - No unchanged line cites a moved target.
  - No citation of code, the manual or the errata changed.
  - All 21 of the new entry's own ranges start and end on the text they
    name.
- **House style: mostly clean.**
  - New prose stays within 74 characters. Four remapped citation lines
    reach 75 (N-6).
  - The fold adds no unbalanced backticks, quotes, parentheses or
    brackets. The two §4 and §7 paragraphs whose parentheses do not
    balance were already unbalanced by the same count at `ee692025`.
  - "ruled" is not newly used.
  - `@REVIEWS` is the intentional placeholder.

## Findings

### I-1 — ST-B8's sparse TLV leaves four texts that assume a full TLV

- **Location:** `design/SPEC_refugium_mr1.md`:
  - §5c L13321 to L13330 (the new exception);
  - §7 `upgrade` *Keys* L19148 to L19153 and L19155 to L19165;
  - §4 L9834 to L9843;
  - build: `crates/mr-cli/src/create.rs` `card_fps` L2432 to L2438, and
    `crates/mr-cli/src/create/seedrun.rs` `nofp_consequences`, which runs
    only under `--no-fingerprints`.
- **Problem:** the exception says only that `mr decode` prints "@<i>
  none", that the fingerprint "goes on no card", and that the re-mint
  note names the seat. The re-mint note names only seats the md1 *keys*
  (§7 kit notes L18401 to L18404, `KitCard::md1_no_fingerprint`). Four
  texts written for "never sparse" are now wrong or silent:
  - **(a) §7 `upgrade` *Keys*, L19148 to L19151.** It says each slot
    declares "the md1's declared fingerprint, else (the card adds the
    Fingerprints TLV) the seat's key's or seed's". A mixed md1 fits
    neither branch: the card keeps the md1's TLV, and the slot declares
    none.
  - **(b) L19155 to L19165, the canonical-order refusal.**
    - The text says it "arises on a card without fingerprints". It also
      says "With fingerprints, step (1) seats each plate by its own, so
      two seats at one origin path never fall to canonical order".
    - On a sparse card, two unkeyed seats at one origin path that the
      md1 leaves out of its TLV do fall to canonical order.
    - The build then prints the remedy "`upgrade` keeps the md1's keys:
      `create` a card on a new account" (`uprun.rs` `with_remedy`,
      L340 to L344). The spec gives that remedy only "where only a
      `00000000` fingerprint could reach it".
  - **(c) §4 L9834 to L9843.** "A card that declares fingerprints can
    only be seated by md from plates that carry them", and the
    `verify --keys` refusal says "md cannot seat it". At a seat the
    sparse TLV leaves out, md's test has no declared fingerprint to fail,
    so md can seat such a plate. `mr`'s card-level refusal still fires,
    so this is safe, but the stated reason is false there.
  - **(d) An unkeyed seat that a mixed md1 leaves out.** The card has
    neither a key nor a fingerprint at that seat, so nothing on the card
    confirms a seed there.
    - Later, `address` and `member` refuse that seed unless given a
      record or `--accept-unconfirmed-seeds`.
    - Under `--no-fingerprints`, `create` and `upgrade` print the
      warning "nothing on the card confirms seats <list>: keep the
      device record …". A sparse card prints nothing.
    - The guarantee that §5c's "Every seat needs a known fingerprint"
      gave, that every seed-filled seat is confirmable by the card, no
      longer holds, and nothing says so.
- **Evidence:** the build's `card_fps` takes `u.md1.fingerprint(i)` for
  every seat whenever `u.md1.fingerprints.is_some()`. `nofp_consequences`
  is called only on the `--no-fingerprints` path. REVIEW-mr1-r253's
  summary relied on L19148 to L19153 and on "never sparse" to show that
  "the fingerprint the card carries for the seat" is always defined.
- **Fix:**
  - Extend the §5c exception: "…and the re-mint note names the seat (§7
    kit notes); at a seat the md1 neither keys nor fingerprints nothing
    on the card confirms a seed, and `upgrade` prints
    `--no-fingerprints`' consequence line for those seats, 'nothing on
    the card confirms seats <list>: …' (*default*, not yet built: the
    md1 wallet had the same gap, and the creator is told once)".
  - In §7 `upgrade` *Keys* L19150, after "the seat's key's or seed's
    master fingerprint", add ", or none at a seat a mixed md1 leaves
    out of the Fingerprints TLV the card keeps (§5c)".
  - At L19156, read "So the refusal arises on a card without
    fingerprints, or between seats a mixed md1 leaves out of its
    Fingerprints TLV (§5c), …".
  - At L19163, read "where only a `00000000` fingerprint, or none at
    such a seat, could reach it".
  - In §4 L9835, read "can only be seated by md, at each seat it
    declares one for, from plates that carry them". Keep `mr`'s
    card-level refusal, and change "md cannot seat it" to "md cannot
    seat it at a seat that declares one".
  - Add the build change, the consequence line on a sparse card, to
    FOLLOWUPS `mr-jf8-build-spec-items`. Add a test: an `upgrade` of a
    keyless mixed md1, the left-out seat seed-filled, printing the line.

### M-1 — The PR 65 entry's mixed-md1 reason and test are not formally corrected

- **Location:** `design/SPEC_refugium_mr1.md` L7370 to L7373 (PR 65's
  reason) and L7389 to L7391 (PR 65's test); the new entry, item (10),
  L7487 to L7494.
- **Problem:**
  - PR 65's reason still says a mixed md1 "leaves out one the card
    carries".
  - Its test still reads "a seat whose md1 entry has none printing
    `--origin-fingerprint` with the card's value". Under ST-B8 the card
    carries no value there; the build prints the run's
    (`card_fingerprint.or(fingerprint)`).
  - Item (10) quotes the old wording in passing. It does not mark it the
    way neighbouring entries mark a superseded clause, as "Erratum to the
    "…" entry, above: …" (L6290, L6345).
  - A reader of the PR 65 entry alone, or a port writing its row from
    it, gets the wrong expectation.
- **Fix:** add to item (10): "Erratum to the "Journeys round 8 build:
  the bag step's fingerprint" entry, above: its reason's "or a mixed md1
  … leaves out one the card carries" (L7370 to L7373) reads "a mixed md1
  leaves out one the run knows", and its first test's "with the card's
  value" (L7390) reads "with the fingerprint the run took from its
  record or seed, the card keeping the md1's sparse TLV"."

### M-2 — The Build impact's re-pin lists miss rows that pin texts this fold changes

- **Location:** `design/SPEC_refugium_mr1.md`:
  - L7565 to L7567, item (4);
  - L7584 to L7587, item (13);
  - L7587 to L7598, items (14) and (15).
- **Problem:** each listed item misses rows at `9b0460ca` that assert the
  text it changes:
  - **(13)** `jf2_53_upgrade_seed_for_unkeyed_seat_says_key_needed`
    (`mr-cli/tests/jf2_items.rs` L3649, its assertion L3661) pins "…
    `upgrade` keeps the md1's keys, so give seat @1's xpub".
  - **(14) and (15)** `--policy-id-stub STUB` and the "XPUB, FP and
    PATH" gloss are pinned by:
    - `jf8_pr63.rs` helper `route` (L278 to L291) and the rows that use
      it;
    - `jf8_pr63_2_upgrade_bag_step_quotes_path` (L126);
    - `jf8_pr63_2_upgrade_mixed_md1_names_each_form` (L185);
    - `jf7_r7_21_bag_step_offers_from_md1_only_for_keyed_seats`
      (`jf7_items.rs` L781);
    - `jf8_b_advice.rs` helper `want_command` (L125) and
      `jf8_pr64_9_keyed_upgrade_prints_each_seats_command_filled_in`
      (L256).
  - **(4)** `jf8_pr63_9a_member_refusal_keeps_its_tail` is "re-pinned",
    but after the change its name states the opposite of what it pins.
    TRACE rows are named after test functions, so the row needs a new
    name too.
  - **(15)** tests only the declared-`00000000` case. It adds no row for
    a card that carries a real fingerprint, where the gloss must not
    send the user to `00000000`, and none for a sparse seat ("none",
    the record's).
- **Fix:**
  - In (13), add "`jf2_53_upgrade_seed_for_unkeyed_seat_says_key_needed`
    (`jf2_items.rs` L3661) re-pinned".
  - In (14), add "the rows that pin `STUB` or "XPUB, FP and PATH" re-pinned:
    `jf8_pr63.rs` `route` (L278 to L291) and its rows,
    `jf8_pr63_2_upgrade_bag_step_quotes_path`,
    `jf8_pr63_2_upgrade_mixed_md1_names_each_form`,
    `jf7_r7_21_bag_step_offers_from_md1_only_for_keyed_seats` and
    `jf8_b_advice.rs` `want_command`".
  - In (4), write "re-pinned and renamed (`…_drops_its_tail`), its TRACE
    row with it".
  - In (15), add "a card with fingerprints, the gloss naming `mr
    decode`'s value; and a mixed md1's left-out seat, the record's".

### M-3 — The own-seed route's new FP clause makes "or copied from …" ambiguous

- **Location:** `design/SPEC_refugium_mr1.md` L12144 to L12149 (the
  printed bag-step text).
- **Problem:** the clause now reads "…, FP the fingerprint the card
  carries for the seat as `mr decode` prints it (`00000000` where it
  prints 'none (00000000)'), or the record's where it prints 'none', or
  copied from a helper's or co-signer's kit or an extra plate, never from
  another heir's sealed bag".
  - Before the fold, "or copied from …" followed the STUB gloss and read
    as the alternative to minting the plates.
  - Now it follows "or the record's", so it reads as a third source for
    FP.
  - This is printed text the creator follows at an offline sitting, and
    it is not yet built, so the build will copy the ambiguity.
- **Fix:** end the gloss before the alternative, as in "…, or the
  record's where it prints 'none'; or the plates copied from a helper's
  or co-signer's kit or an extra plate, never from another heir's sealed
  bag; …". Mirror the change in item (15)'s Build impact.

### M-4 — Some "not yet built" markers are left on texts E58 Part B built

- **Location:** `design/SPEC_refugium_mr1.md`:
  - L14157 ("set <id> is compromised" alone; E58 Part B (10)(a));
  - L14901 (the `--hot-record` letter line; (10)(c));
  - L18147 (§7 `create`'s `--hot-on` note; (10)(b));
  - L17580 (`create`'s "has no key" plate-or-record remedy; (4)(b));
  - L18421 (the sheet's records and their `00000000` parenthesis; (3)).
- **Problem:** the fold re-marks some PR 63 items "as built, errata E58
  Part B …":
  - §5c's `--hot-on` note, L14431;
  - the bag-step route, L12161;
  - `current`'s refusal text, L20718;
  - the `--network` fold, L17054.

  It leaves the five texts listed above marked not yet built, though
  E58 Part B builds each of them. FOLLOWUPS `mr-jf8-build-spec-items`
  then says "The rest of the fold's items state the build as built",
  while the body still asks a build for them.
- **Fix:** re-mark each one "*default*, as built, errata E58 Part B
  (<n>), …", keeping its reason. Alternatively, add to the entry: "the
  other markers of spec PR 63's Build impact items that E58 Part B
  built are left for the next status sweep".

## Nits

### N-1 — The generic refusal's "whichever it is" has no antecedent (A-r4 N-1, unanswered)

- **Location:** L10038 to L10043; the entry's item (1), L7420 to L7434.
- **Problem:** `whole-diff-mr-JF8-A-r4.md` N-1 notes that the generic
  off-path refusal names no either/or, so "whichever it is" has nothing
  to refer to. The entry lists `-r4.md` among its sources but does not
  answer it.
- **Fix:** add to item (1): "(the generic refusal reuses the tie
  refusals' text whole, though it names no either/or, A-r4 N-1: one
  string, *default*)", or reword its tail to "; whichever you do,
  check …".

### N-2 — `upgrade`'s "has no key" text does not exclude the hot seat

- **Location:** L19000 to L19004.
- **Problem:** "A seat the md1 does not key and no `--keys @<i>=` binding
  fills is refused". The build's `ruled` set leaves out the hot seat,
  whose key is the child's (`uprun.rs` L195).
- **Fix:** read "A cold seat the md1 does not key …".

### N-3 — ST-B10's exception contradicts "both in one unit"

- **Location:** L20701 to L20712.
- **Problem:** "both spelled …, in one unit, which <M> picks" is followed
  by "an <N> … is printed in the next smaller unit".
- **Fix:** read "in one unit, which <M> picks (but see below for an <N>
  that rounds to 0)".

### N-4 — Item (5)'s *default* gives no reason

- **Location:** L7466 to L7467.
- **Problem:** "(*default*, as built)" gives no reason, which the house
  style asks for.
- **Fix:** add the reason, ": the gloss names only the placeholders the
  command holds".

### N-5 — R8-13's reasons citation starts three lines early

- **Location:** L7154 and L7215 ("L12220 to L12237").
- **Problem:** R8-13's reasons begin at "`--policy-id-stub <stub>` in
  place of `--from-md1 MD1`", which is L12223. The citation was already
  loose at the old line (L11950 for L11952).
- **Fix:** cite L12223 to L12237.

### N-6 — Four remapped citation lines exceed 74 characters

- **Location:** L6856, L6922, L7014 and L7212.
- **Problem:** the remap's longer numbers push each line to 75
  characters.
- **Fix:** rewrap.

### N-7 — `mr-r7-spec-thread-items` still words FP as "the card carries"

- **Location:** `design/FOLLOWUPS.md` L1236.
- **Problem:** the entry reads "FP otherwise the fingerprint the card
  carries for the seat". Under ST-B8 that is inexact at a seat a mixed
  md1 leaves out.
- **Fix:** append "(at a seat a mixed md1 leaves out, the one the run
  took from its record or seed, since the fold "Journeys round 8 build:
  the build's spec items", ST-B8)".

### N-8 — Item (15) leaves FP as a placeholder the run could fill in

- **Location:** L12144 to L12146 and L7525 to L7531.
- **Problem:** item (14) fills in <stub> because the run knows it and a
  placeholder beside a filled-in command reads as a second value. The
  same holds for FP:
  - The run knows the card's fingerprint for each of the creator's
    seats.
  - Printing those values leaks nothing new, since the card is in the
    same kit.
  - Leaving FP as a placeholder sends the user to `mr decode` and its
    "none (00000000)" trap.
- **Fix (optional, *default* either way):** print "FP <fp> for seat
  @<i>, …" per seat the creator's seeds fill, with the decode gloss as
  the fallback, or give the reason for leaving FP unfilled.

Also, at L20733, "the time members' end" names `current`'s
`TIME_MEMBERS_ENDED` answer unquoted. Quoting its opening words, "every
time lock of this set is before the tip …", would make it findable.
