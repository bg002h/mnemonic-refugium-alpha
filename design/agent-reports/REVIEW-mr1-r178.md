# REVIEW-mr1-r178 — recheck of the r177 fold (Q43)

C / I / M / N = 0 / 0 / 0 / 3

Scope: `git diff HEAD~2 HEAD -- design/SPEC_refugium_mr1.md` on
`claude/project-thread-4ymwbf` (the r177 fold, 353 lines changed), each
site read with its surroundings: status entry (Q43 summary, items (6),
reviews line); §5c checks (f), (g), (h), (i), risk (11), the
parentage-check paragraph; §7 *Input and output* usage list; `create`
closing checklist; `upgrade` *The hot seat against the md1* and *The
guardrail's remedies*; `verify` parentage form (head, step (4)); §9
Q43. Build (read only): `verify.rs`, `--against` block: the (0, 0)
compare runs in the card form after the set-id and digest checks and
before the seat checks, refusing with `Failure::fail` (exit 1), so "as
built" holds. Mechanical checks on the added lines: none over 74
characters, no gendered pronouns, and the new printed texts (M-2's two
remedies, M-4's tail, the N-1 variant, the step (4) refusal) have
balanced quotes and parentheses. "No wire change." still holds.

## Status of r177 findings

- **M-1: fixed.** (f) now reads "a match with a seat, on this card or a
  given card, whose letter is the record's child letter" and excludes
  "the md1's seat that `--hot` names"; the status entry agrees. The
  remedy text for an md1 seat: N-1 below.
- **M-2: fixed.** §5c and §7 *The guardrail's remedies* list (f)'s
  guardrail branch, (g)'s compromised refusal, (h), (i) and the tried
  child; (g) now says to move this md1's funds "now". Wording of (f)'s
  branch on an md1 seat: N-1 below.
- **M-3: fixed**, by the "refuse for any `--against` card with a hot
  seat" route: the (0, 0) check runs first (head of the form, status
  (6), §5c), step (4) keys on the card's hot seat, and the witness-only
  case is named and the default's reason widened to include it. The
  check that the seed route also refuses a witness-only md1 holds (child
  j's key changes the funded address, so the witness fails, §7
  `upgrade`). One edge the route leaves: N-2.
- **M-4: fixed.** §7 *The hot seat against the md1* and risk (11) give
  the record tail; the text is balanced and the seed route's advice is
  kept for the seed route.
- **N-1: fixed** (the given-seed variant names n twice, as wanted).
  **N-2: fixed** (Q43 list names `upgrade`'s record remedies,
  `--against` and the parent's-keys text). **N-3: fixed** (the exit-1
  refusal is stated as "not a usage error"). **N-4: fixed** (MD1_CARD
  glossed after "MR1_CARD this card; ").

## Minor

None.

## Nit

**N-1. (f)'s guardrail branch on this card's own seat borrows a remedy
worded for another card.** §5c "In `upgrade` with `--hot` ... (f)'s
guardrail branch takes §7 `upgrade`'s guardrail remedy ('… move that
card's funds and give it up, or move this md1's funds with `create`,
…')", with §7 "ends as the forward refusals above". After r177 M-1 the
branch also fires on this card's own seat, which in `upgrade` is a seat
of the md1 itself; "that card's funds" and "give it up" then name no
card. Funds-safe (the refusal and its `create` remedy hold). Fix: add
to the §5c sentence "for a seat of the md1 itself, 'move this md1's
funds with `create`' alone".

**N-2. A `create` card given `--against` gets `upgrade`'s refusal.**
`verify` step (4) now keys on "`--against` gives the md1 and the card
has a hot seat (an `upgrade` with `--hot`)". A card cannot tell which
verb made it, and a `create` card has a hot seat and a matching md1, so
a user who gives its own md1 with `--against`, when the search would
have taken a lower j, is refused "an `upgrade` from seed <L> refuses
this md1 too: move its funds with `create`" instead of the "nothing to
do" pass. Rare (the `create` checklist never prints `--against`),
over-cautious, never unsafe. Fix: after "(an `upgrade` with `--hot`)"
add "`--against` is for that card only; given beside a `create` card it
gets the same refusal", or leave as is.

**N-3. Build impact (6)'s test list does not cover the new rules.** It
still reads "a sitting given an `upgrade` card with `--against`
refusing j < i and one without a hot seat passing" (L4421-4423). The
r177 additions have no test: a wrong md1 refused by the (0, 0) check
before step (4), a witness-only hot seat refused, the md1's hot seat
excluded from (f) in `upgrade`, and (g)'s "now" remedy. Fix: add them
to the list.
