# REVIEW-mr1-r74: re-check of the r73 fold

**Scope.** I compared the working tree with local commit `ecfa2a2`
using `git diff ecfa2a2 -- design/SPEC_refugium_mr1.md`: 375 '+' lines
and 65 '-' lines. I diffed it line by line against the r73 diff. The
fold's record is `design/agent-reports/FOLD-e48.md`, section "r73 fold".
Every r73 finding was re-checked against build `e808d37`.

**Counts: 0 Critical / 0 Important / 0 Minor / 1 Nit.**

## r73 findings re-checked

**I-1 (the scope of ruling (2)): resolved.**
- **§2.** It now confines "not compared" to `mr`'s cross-card and
  history tests. It lists exactly the readers that use `real()` or
  `hot_seat_check`, and the cross-card-impossible print is now included.
  It states that §4's rule (md's test, `plates::satisfies`), `upgrade`'s
  binding check and seating rule (`check_satisfies`,
  `card_slot_fingerprint`) and the given-back test (`upgraded_md1`,
  `undecided_alike`) compare the declared bytes.
- **Carried `00000000`.** The exception for a key that carries
  `00000000` matches `card_slot_fingerprint`.
- **Other places:**
  - §4 step (1) has the sentence.
  - "The md1 given back" says it twice ("compared as declared",
    "counts as declared here").
  - The rulings status entry and Build impact (3) are restated.
- **Consistency.** These now agree with §4 L4489 ff. and *Keys* "through
  a `00000000` fingerprint, declared by the md1", and with the wording
  of §9 Q38.

**I-2 (`--hot-on` on candidate keys): resolved.** The forward branch
now matches `history::filled_forward`:
- "deriving none" decides none of the seats;
- a fingerprint decides the seat it names;
- `--hot-on` puts the child on the hot seat unless a fingerprint rules
  that out;
- otherwise the refusal applies, preferring seats of the child's letter
  where the letters leave one;
- if the hot seat is among the candidates, the undecidable text is used.

Confirmation now says the seat is "disproved … when the child is none
of those keys, and otherwise left unconfirmed". Status (d) adds the
`--hot-on` exception.

**I-3 (the refusal's precedence): resolved.**
- The lead-in now excepts the refusal case.
- The refusal paragraph applies only to a card "the bullets above would
  set aside (its payload the md1's and no known key differing …)". It
  says such a card "is neither set aside nor read as another wallet".
  This matches `upgraded_md1`, which returns `Undecided` only after
  `Is`/`SamePayload` and `keys_agree`.
- A same-payload card with a differing key stays under the "not set
  aside" bullet, as in the build.

**I-4 (the cross-card-impossible print): resolved as an open question.**
- Status (f) carries the *open* sentence.
- New §9 Q39 (L11649–11665) sets out the problem and the suggested
  default, labelled as pending a decision and to stay as built until
  then.
- The behaviour text is unchanged and still matches
  `crosscard_impossible`. See n-1.

**Minor and Nit findings: all resolved.**
- **m-1:** status (g) parenthetical now reads correctly.
- **m-2:** the placement exemption is added. It matches
  `sibling.rs:217` and the `may` closure, where a mismatch is refused
  only when both fingerprints are `real`.
- **m-3:** the three §5c route lists now name the identified key
  (L6582–6599).
- **n-1:** Build impact (12) names `hotrun::guard_failure`, the four
  forward refusals, `HotOnNewerChild` and `HotOnSharesIndex`.
- **n-2:** "and paths, never a key's text nor a fingerprint" is added.

## '-' lines

There are 65 '-' lines. Each was read: the 59 checked at r73, plus six
new ones.
- §4 step (1)'s "takes the one key that satisfies it. (2) A slot
  satisfied by exactly": every word is kept, with the parenthetical
  inserted.
- Five §5c route-list lines: every word is kept. "`--sibling-keys`
  xpub" now sits inside "identified key (its `--sibling-keys` xpub, else
  its Pubkeys TLV key, below)", and "nor a" became "nor an".

No text, vector or requirement was lost.

## Final scan

- **Status headers.** "r68 to r74" is correct, r73's counts are filled
  in, and r74 is TBD. The E47 amendment entry reads "at r73 and r74".
- **Owner rulings.** No reading contradicts an owner ruling. Ruling (2)
  is now written to the scope the build implements and FOLLOWUPS
  records.
- **§9 numbering.** Q38 is followed by Q39 and then "Mandatory
  follow-ups". No range reference ("Q1–Q38" or similar) needed updating.

## Nit

### n-1. The §5c print paragraph does not point to §9 Q39

**Where:** §5c L7453–7462.

**Problem:** The paragraph that defines the cross-card-impossible print
still reads as a settled *default*. The open question is noted only in
status (f) and in §9 Q39. A reader of §5c alone does not see that the
print is under question.

**Fix:** after "at its own paths (*default*, E47)", add "; whether the
print belongs on runs with a hot child instead is open, §9 Q39".
