# REVIEW-mr1-r254

Scope: commit `25e8bd8c` ("spec: fold review r253 (the bag step's
fingerprint)") against `e34c80c1`, and against `origin/master`
`9dc47c4f`. Files: `design/SPEC_refugium_mr1.md` (the entry "Journeys
round 8 build: the bag step's fingerprint", L7357 to L7390; the §5c bag
step's `upgrade` clause, L11894 to L11900; its reasons, L11934 to
L11941; 547 remapped `L` citations) and `design/FOLLOWUPS.md`
`mr-r7-spec-thread-items` (L1218). Build read at
`origin/claude/project-thread-o0042a` `e2774ad0`.

Tally: C / I / M / N = 0 / 0 / 4 / 3

## Summary of checks

- **r253's folds.**
  - I-1: folded in the entry's reason and tests, and the superseded
    round 7 and round 8 tests are named. The §5c reasons still give
    only the mixed md1 (M-2).
  - M-1, M-2 and N-1: folded as proposed.
  - M-3: folded in the bag step and in FOLLOWUPS. In the entry, the new
    words repeat a later clause (N-1).
  - M-4: folded in the entry, but without the commit (N-2). FOLLOWUPS
    still cites "errata E58" bare (M-3).
  - N-2: folded.
- **The rule: sound.**
  - §7 `upgrade` *Keys* (L18819 to L18826): each slot declares the card's
    fingerprint. That is the md1's, else the seat's key's or seed's, or
    none on a `--no-fingerprints` card.
  - L18877 to L18881 refuse `--no-fingerprints` on an md1 that has the
    TLV, so "whose md1 declares none" is exact.
  - §2 (L8026 to L8028) keeps a declared `00000000`. §4 step (1) (L9606
    to L9611) satisfies a `00000000` slot only with a plate that carries
    it. So the new `00000000` test, which expects
    `--origin-fingerprint 00000000`, is right.
  - `verify --keys` refuses a fingerprint-free plate on a card with
    fingerprints (L9624 to L9632), so the main-case test (a keyed md1
    with no TLV, upgraded by default) is the one that matters.
- **The build claims: accurate at `e2774ad0`.**
  - `bag_step` is at L2420, and its md1 clause at L2440 to L2448 is
    still E57's `--from-md1` form with placeholders.
  - L2161 reads `card.fingerprints &&
    s.card_fingerprint.or(s.fingerprint)`.
  - `card_fingerprint` is at L517 to L523.
  - `kits.rs` has no `--privacy-preserving`.
  - The tests cover all four cases: the mixed md1, an md1 with no TLV,
    a declared `00000000`, and a `--no-fingerprints` card.
- **Citations.**
  - A difflib line map of `e34c80c1` against `25e8bd8c` checked all 547
    remapped citations of L7000 or higher. 544 match the map. The other
    3 all hit one old line, L11885, which the fold split (M-1). The
    entry's own block was checked by hand.
  - No unchanged line cites a target that moved.
  - 40 random remapped citations point at lines whose text is identical
    to `e34c80c1`'s. Another 35 random ones are identical to master
    `9dc47c4f`'s.
  - L11934 to L11941 (the reasons) is correct.
  - L6780, L6923 and the entry's two ranges end at L11901, which is one
    line too far (M-1).
- **House style.**
  - No new or changed line is over 74 characters, counted in
    characters. The file has 575 such lines before and after the fold.
  - Backticks and parentheses balance in the entry.
  - Each *default* gives its reason, and "ruled" does not appear in the
    new text.
  - "Cited by § and line (at this fold)" now matches the neighbouring
    entries.
  - The tally line "0 / 1 / 4 / 2, folded" is intended and is not
    flagged.

## Findings

### M-1 — The `upgrade` clause's range ends one line late, at L11901

- **Location:** `design/SPEC_refugium_mr1.md`:6780 ("L11893 to
  L11901"), :6923 ("L11885 to L11901, L11903"), :7363 and :7379 ("L11894
  to L11901").
- **Problem:** The fold re-wrapped the clause's end. Before, at
  `e34c80c1`, L11885 held both the clause's end and "a new re-mint
  sheet". Now the clause ends on L11900: "card without fingerprints,
  whose md1 declares none, §7 `upgrade`); a". L11901, "new re-mint
  sheet, with the values", belongs wholly to the next item. The remap
  sent old L11885 to the second half of the split.
- **Evidence:**
  - L6923's own form shows that the range is meant to stop at the
    clause end. At `e34c80c1` it read "L11870 to L11885, L11887",
    leaving out L11886, the re-mint sheet's first line. Mapped today,
    that is "L11885 to L11900, L11903", leaving out L11901 and L11902.
  - The reasons shifted by 16 lines (old L11918 is new L11934) and the
    clause start by 15 (old L11879 is new L11894). That confirms the one
    extra line comes from the clause's own re-wrap.
- **Fix:** In all four places, change "L11901" to "L11900":
  - :6780 "L11893 to L11900, L11930 to L11944"
  - :6923 "§5c (L11885 to L11900, L11903, …"
  - :7363 "the `upgrade` clause, L11894 to L11900, and its reasons,"
  - :7379 "(L11894 to L11900, L11934 to L11941)"

  Do not re-wrap the short L11901 to get rid of the line: that would
  shift every later citation again.

### M-2 — r253 I-1 is only half folded: the §5c reasons still name only the mixed md1

- **Location:** `design/SPEC_refugium_mr1.md`:11939 to 11941.
- **Problem:** The entry's reason now covers the main case, a keyed
  md1 with no Fingerprints TLV that `upgrade` gives one. The §5c reasons
  for the same decision still read "a mixed md1 can leave out a
  fingerprint the card carries for a seat". Those reasons are the
  normative text a builder or a reader of §5c sees. r253 I-1's whole
  point was that the mixed md1 is the lesser case.
- **Fix:** Replace L11939's "review JF8-B-r3 advice M-1: a mixed md1 can
  leave out a fingerprint" and the line after it with:

  > review JF8-B-r3 advice M-1: an md1 without the Fingerprints TLV,
  > which `upgrade` adds, or a mixed md1 can leave out a fingerprint
  > the card carries for a seat, and `mr verify` refuses a plate minted

  Re-wrap within L11934 to L11945 so that the line count stays the same.
  If it cannot, remap the citations again.

### M-3 — FOLLOWUPS still cites "errata E58" bare (r253 M-4 not carried there)

- **Location:** `design/FOLLOWUPS.md`:1218 (at the end of **What**:
  "fix-list review JF8-B-r3 advice M-1, errata E58").
- **Problem:** r253 M-4 listed FOLLOWUPS:1218 among its locations. The
  entry now says "errata E58, to be written by the fix-list thread".
  FOLLOWUPS keeps the bare number. E58 is in no ref's
  `SPEC_ERRATA_mr_v0_1.md`: the last entry is E57, L11485, at
  `25e8bd8c`, `9dc47c4f` and `e2774ad0`.
- **Fix:** In FOLLOWUPS L1218, change "fix-list review JF8-B-r3 advice
  M-1, errata E58)" to:

  > fix-list review JF8-B-r3 advice M-1
  > (`design/agent-reports/whole-diff-mr-JF8-B-r3-advice.md`), errata
  > E58, to be written by the fix-list thread)

### M-4 — "as the bag's other plates … are chosen" is not true of the creator's own-seed branch at a declared `00000000`

- **Location:** `design/SPEC_refugium_mr1.md`:7367 to 7369 (entry). The
  underlying text is the bag step's first branch, L11885 to L11889.
- **Problem:** The entry says the `upgrade` clause now chooses FP "as
  the bag's other plates and the kit and extra plates are chosen". The
  bag step's first branch, which mints the plates of the creator's own
  seeds, takes XPUB, FP and PATH "from the `[fingerprint/path]xpub`
  record each seed's signer exports". That is the seed's real master
  fingerprint, not the card's.
  - On an `upgrade` set whose md1 declares `00000000` at a seat the
    creator's seed fills, the card keeps `00000000`: §2, L8026 to L8028;
    §7 `upgrade` *Keys*, L18822 to L18824.
  - §4 step (1) (L9606 to L9608) then satisfies that slot only with a
    plate that carries `00000000`.
  - So the plate the first branch mints there fails `mr verify`, the
    same failure this fold fixes in the `upgrade` clause.
  - The gap was there before the fold. The fold's new `00000000` test,
    and the parity claim, are what bring it to light.
- **Fix:**
  - Now: in the entry, change "as the bag's other plates and the kit and
    extra plates are chosen" to "as the kit and extra plates are
    chosen".
  - Then open the gap as a spec-thread item, in `mr-r7-spec-thread-items`
    or a new FOLLOWUPS entry: "the bag step's own-seed branch takes FP
    from the signer's record; at a seat whose card declares `00000000`
    (an `upgrade` keeping the md1's) it must take the card's, or the
    plate fails §4 step (1)".
  - Do not change the normative branch in this fold without a decision.

### N-1 — "not by the md1's declaration" repeats the clause two lines later

- **Location:** `design/SPEC_refugium_mr1.md`:7367.
- **Problem:** The sentence reads "…on a card without fingerprints, not
  by the md1's declaration, as the bag's other plates … are chosen …, in
  place of the md1's declaration that round 7's item (2) and round 8's
  item (9) chose". The new phrase says what "in place of the md1's
  declaration" already says. Its placement also attaches it to the
  `--privacy-preserving` half only.
- **Fix:** Delete ", not by the md1's declaration" from L7367, so it
  reads "> without fingerprints, as the bag's other" (or "as the kit and"
  with M-4's fix), and re-wrap L7367 to L7368.

### N-2 — The source citation leaves out the commit that the neighbour form gives

- **Location:** `design/SPEC_refugium_mr1.md`:7360 to 7361.
- **Problem:** r253 M-4 proposed the neighbour's form, "(fix-list
  thread, commit <sha>, reaching …)", which is L7053 to L7054's form
  with "commit a7305fdd". The fold dropped the commit.
- **Fix:** Insert "commit <sha>, " after "(fix-list thread, " once the
  fix-list thread gives the sha. Until then, write "(fix-list thread,
  not yet on a ref here, reaching `claude/project-thread-o0042a` with
  its next push)".

### N-3 — The Build impact leaves `card_fingerprint`'s doc comment stale

- **Location:** `design/SPEC_refugium_mr1.md`:7382 to 7384 (Build impact
  (1)); `kits.rs` L520 to L522 at `e2774ad0`.
- **Problem:** The doc comment reads "Only the passphrase notes' 'the
  card counts' test reads it (spec §1a)". Under this fold `bag_step`
  reads it too, so the comment becomes false. The Build impact does not
  say so.
- **Fix:** After "(`card_fingerprint`, else `fingerprint`, as L2161
  reads it)", add:

  > , and `card_fingerprint`'s doc (L517 to L523), which says only the
  > passphrase notes' test reads it, names the bag step too
