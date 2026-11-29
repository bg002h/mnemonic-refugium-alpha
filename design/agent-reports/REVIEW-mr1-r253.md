# REVIEW-mr1-r253

Scope: commit `e34c80c1` ("spec: the bag step's upgrade clause takes the
card's fingerprints") against `origin/master` `9dc47c4f`;
`design/SPEC_refugium_mr1.md` (new entry "Journeys round 8 build: the bag
step's fingerprint", L7357 to L7385; §5c bag step L11879 to L11885 and
its reasons L11918 to L11925; 540 remapped `L` citations) and
`design/FOLLOWUPS.md` `mr-r7-spec-thread-items` (L1218). Build read at
`origin/claude/project-thread-o0042a` `e2774ad0`.

Tally: C / I / M / N = 0 / 1 / 4 / 2

## Summary of checks

- **The rule against the rest of the spec: sound.** On a card with the
  Fingerprints TLV every seat carries a fingerprint: §5c "Every seat
  needs a known fingerprint" (L13019 to L13025: `create` and `upgrade`
  refuse a seat no record, plate or seed gives one for, "so the TLV is
  never sparse"), §7 `create` L17464 to L17468, and §7 `upgrade` *Keys*
  (L18806 to L18810: the slot declares the md1's declared fingerprint,
  else the seat's key's or seed's). So "the fingerprint the card carries
  for the seat" is always defined when the card has fingerprints. That
  includes a declared `00000000`, which `upgrade` keeps as declared
  (L8019 to L8021). The rule then prints `--origin-fingerprint 00000000`,
  which is what §4 step (1) needs: a slot declaring `00000000` is filled
  only by a plate that carries it (L8022 to L8025). mk-cli 0.12.1's
  `parse_fingerprint` takes it. A card without fingerprints comes only
  from an md1 without the TLV, because L18861 to L18865 refuse
  `--no-fingerprints` there. So `--privacy-preserving` is printed exactly
  where `verify --keys` does not refuse it (L9612 to L9616). The rule
  matches §7 *Kit plates* / *Extra plates* (L18408 to L18422) and the
  creator-seat clause (L11906 to L11908). No other normative text still
  lets the md1's declaration decide. The remaining "the md1 declares no
  fingerprint" at L11938 is about `md descriptor`'s output, which is
  correct.
- **Citations: clean.** A difflib line map of master against e34c80c1
  checked all 540 changed `L` citations, and each one matches the
  mapping. The two whose target line was itself edited (L6780 and L6923,
  old L11853 to new L11885) still end the edited clause, which is right.
  No unchanged line holds a citation whose target moved. 30 random
  remapped citations were spot-checked by text: 29 point at
  byte-identical lines and 1 at the edited clause end. No citation to
  code, to the manual or to the errata changed. `kits.rs` gained one new
  citation (L2420) and nothing else moved. The new entry's own citations
  are correct: L11879 to L11885 is the md1 clause, and L11918 to L11925
  is its reasons' new text.

## Findings

### I-1 — The entry's reason misses the main case, and earlier build tests now pin the old behaviour

- **Location:** `design/SPEC_refugium_mr1.md`:7369 to 7372 (reason),
  :7376 to 7381 (tests); see also :6938 to 6942 and :7302 to 7306.
- **Problem:** The entry blames a *mixed* md1 (some seats with
  fingerprints) for the bug. But the old rule also failed in the more
  common case: a keyed md1 with no Fingerprints TLV at all, upgraded by
  default, which adds the TLV.
  - Under the old rule every keyed seat then printed
    `--privacy-preserving`.
  - The card declares fingerprints, so `verify --keys` refuses every
    plate minted from that line (L9612 to L9616). `upgrade`'s own
    "re-mint every mk1 plate with its origin fingerprint" print (L18732)
    says so.
- Two earlier build-impact entries still give tests for the superseded
  behaviour:
  - Round 7, item (2), L6941: "test: an `upgrade` of a keyed md1 with no
    fingerprints prints that form".
  - Round 8, item (9), L7305 to L7306: "a keyed card with no fingerprint
    at a seat, printing `--privacy-preserving`".
- **Evidence:** At `e2774ad0`, `kits.rs` has no `--privacy-preserving`
  and no test in `crates/mr-*/tests` prints it. Neither earlier test has
  been written yet, so a builder working from those entries would pin the
  wrong output. The new entry's tests cover the mixed md1 and the
  `--no-fingerprints` card, but not a keyed md1 without fingerprints
  upgraded by default.
- **Proposed fix:** In the reason, replace "(*default*: a mixed md1, which
  declares a fingerprint for some seats only, can leave out one the card
  carries for a seat, since …" with:

  > (*default*: an md1 that declares no fingerprint for a seat, one
  > without the Fingerprints TLV that `upgrade` gives it or a mixed md1
  > that declares fingerprints for some seats only, leaves out one the
  > card carries, …

  In the Build impact, add after the first test:

  > an `upgrade` of a keyed md1 with no Fingerprints TLV, the card adding
  > it, printing `--origin-fingerprint` at every keyed seat; this
  > replaces round 7's item (2) test "an `upgrade` of a keyed md1 with no
  > fingerprints prints that form" and round 8's item (9) test "a keyed
  > card with no fingerprint at a seat", which now take a
  > `--no-fingerprints` card

### M-1 — The Build impact describes code that is not at `e2774ad0`, and does not name the card-fingerprint field

- **Location:** `design/SPEC_refugium_mr1.md`:7374 to 7378.
- **Problem:** The entry says `bag_step` "(L2420, its md1 clause L2440 to
  L2448) reads FP and the form from the card's fingerprints, not the
  md1's". At `e2774ad0`, L2440 to L2448 is still E57's `--from-md1` form
  with literal placeholders ("XPUB, PATH and FP the seat's, as `md
  decode` of the md1 shows them"). It reads no fingerprint at all. Round
  8's item (9) R8-13 form and round 7's quoted PATH and
  `--privacy-preserving` are not built either, so "not the md1's"
  describes no change against that commit.
- The entry also does not say *which* field holds the card's
  fingerprint. `KitSeat.fingerprint` is the seed's or record's
  fingerprint. At a seat whose md1 declares `00000000`, the card carries
  `KitSeat.card_fingerprint` instead (kits.rs L517 to L523). L2161 already
  reads the card's value as
  `card.fingerprints && s.card_fingerprint.or(s.fingerprint)`. A build
  that took `s.fingerprint` would print the seed's real fingerprint
  there, and `mr verify` would refuse the plate (§4 step (1), L8022 to
  L8025).
- **Proposed fix:** Replace "(1) `mr-codec/src/kits.rs` `bag_step` (L2420,
  its md1 clause L2440 to L2448) reads FP and the form from the card's
  fingerprints, not the md1's;" with:

  > (1) `mr-codec/src/kits.rs` `bag_step` (L2420, its md1 clause L2440
  > to L2448, still E57's `--from-md1` form there, built with round 8's
  > item (9)) fills FP from the card's fingerprint for the seat
  > (`card_fingerprint`, else `fingerprint`, as L2161 reads it) and
  > prints `--privacy-preserving` only when `card.fingerprints` is
  > false;

  Then add the test:

  > a keyed seat whose md1 declares `00000000`, its seed given, printing
  > `--origin-fingerprint 00000000`

### M-2 — The reason names only a seed as the source of the card's fingerprint

- **Location:** `design/SPEC_refugium_mr1.md`:7371.
- **Problem:** "since a seed given at `upgrade` gives it". The card's
  fingerprint at a seat the md1 does not fingerprint comes from "the
  seat's key's or seed's master fingerprint" (§7 `upgrade` *Keys*, L18807
  to L18809). A `--keys` record whose key equals the md1's xpub supplies
  it as well (L13021 to L13024: "its record, its plate's origin
  fingerprint or its seed").
- **Proposed fix:** Change it to "since a seed or a key record given at
  `upgrade` gives it".

### M-3 — The bag step's new wording: "whatever the md1 declares" says nothing, and "filled in from the md1" now overstates

- **Location:** `design/SPEC_refugium_mr1.md`:11882 to 11885 (and the same
  words in the entry at 7366 and in FOLLOWUPS L1218).
- **Problem:**
  - `upgrade` refuses `--no-fingerprints` on an md1 that carries a
    Fingerprints TLV (L18861 to L18865). So a card without fingerprints
    always has an md1 that declares none, and "whatever the md1 declares"
    can never matter. It also suggests a fingerprinted md1 could yield a
    fingerprint-free card.
  - "filled in from the md1 it holds, STUB as above, FP the fingerprint
    the card carries" now covers only XPUB and PATH, but still reads as
    if the md1 fills the whole command.
- **Proposed fix (bag step):**

  > filled in, XPUB and PATH from the md1 it holds, STUB as above, FP
  > the fingerprint the card carries for the seat (`--privacy-preserving`
  > in place of `--origin-fingerprint FP` on a card without
  > fingerprints, whose md1 declares none, §7 `upgrade`)

  In the entry and in FOLLOWUPS, change "whatever the md1 declares" to
  "not the md1's declaration".

### M-4 — The entry cites an erratum and a review report that no ref holds

- **Location:** `design/SPEC_refugium_mr1.md`:7359 to 7361 and 7373;
  `design/FOLLOWUPS.md`:1218.
- **Problem:** "errata E58" is not in `design/SPEC_ERRATA_mr_v0_1.md` on
  master, on this branch or at `e2774ad0`, where the last entry is E57,
  L11485. `whole-diff-mr-JF8-B-r3-advice` is not in any ref's
  `design/agent-reports/` either.
  - The entry says it was "read at `e2774ad0`", but the review is not
    there.
  - The neighbouring entry cites a fix-list review as
    `design/agent-reports/whole-diff-mr-JF8-A-r1.md` with its commit and
    the push it will reach (L7053 to L7055).
- **Proposed fix:** Cite it as the neighbour does:

  > `design/agent-reports/whole-diff-mr-JF8-B-r3-advice.md` M-1
  > (fix-list thread, commit <sha>, reaching
  > `claude/project-thread-o0042a` with its next push)

  Also write "errata E58, to be written by the fix-list thread". If the
  number is not yet allotted, write "the fix-list thread's next
  erratum".

### N-1 — One new line is over 74 characters

- **Location:** `design/SPEC_refugium_mr1.md`:7362 (75 characters).
- **Proposed fix:** Re-wrap so that "L11879 to L11885," moves to the next
  line:

  > its decision: (1) (§5c bag step, the `upgrade` clause, L11879 to
  > L11885, and its reasons, L11918 to L11925): …

### N-2 — The "Cited by" form differs from the neighbouring entries

- **Location:** `design/SPEC_refugium_mr1.md`:7373.
- **Problem:** The neighbouring entries write "Cited by § and line (at
  this fold):" (L6647, L6922, L7210). This entry writes "Cited by § and
  line:".
- **Proposed fix:** Change it to "Cited by § and line (at this fold): §5c
  (L11879 to L11885, L11918 to L11925)."

Backticks, parentheses and *default* usage in the new text are balanced
and correct. "ruled" does not appear. `@REVIEWS` is intentional and is
not flagged.
