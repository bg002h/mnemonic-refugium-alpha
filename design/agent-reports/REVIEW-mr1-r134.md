# REVIEW-mr1-r134 — the r133 fold: purpose-field trade-off, TLV refusal scoped

## Scope

- **The fix.** I read commit a9c283b6
  (`git diff e8514b51..a9c283b6 -- design/SPEC_refugium_mr1.md`) against
  every r133 item (M-1 to M-3, N-1 to N-5).
- **New problems.** I looked in the diff for wrong facts, contradictions
  with the surrounding text, broken sentences from reflows, lines over
  78 characters and changed quotes. I grepped "(a0)", "not given",
  "fills a seat from", "keyed-card" and "r24 M1".
- **The deliberate deviation.** r133 N-3 suggested a vector "the same
  card with seeds for every seat and no `--network`, handed out at
  mainnet's coin type". I checked the reasoning for dropping it.
- **Line numbers** are those of the spec at a9c283b6.

## r133 verdicts

| Item | Verdict | Notes |
|------|---------|-------|
| M-1 | resolved | §3 (L4703-4705) says the field holds one value in version 0 and is kept for a later version (*default*, r133 M-1); the status entry (L3608-3611) carries the same clause. The admit-any-value alternative is named in §3 (L4695-4697, r132 M-3). |
| M-2 | resolved | L10323-10325 now reads "refused only by the TLV hand-out rule below ... narrowed by review r132 I-1". Build impact (3) (L3636-3637) keeps whether `--network` was given, for this refusal alone. |
| M-3 | resolved | The rule is scoped to "a card with the path-convention flag, whatever its keys" (L10346-10347); explicit-path cards are exempt (L10352-10354) and the coin-type warning covers them. The status entry (L3616-3617) and Build impact (L3635) are scoped the same way. The r24 M1 vector is added (L10359-10361). |
| N-1 | partly | The L3600 overlong line is fixed and the six listed ragged lines are reflowed. Two added lines are 79 characters and a few reflows leave short lines (N-1 below). |
| N-2 | resolved | L3619-3621 now says a pre-fold card "is refused at the purpose number (it decodes only by chance, then to other keys)". |
| N-3 | resolved, with one deviation (accepted) | Vectors are in §7 `--network` (L10357-10361); the value-refusal text is in §3 (L4693-4694); the non-minimal vector says "of 270028" (L4711); the error is named `TlvHandoutNetworkNotGiven` (L3636). The dropped vector is correctly dropped, see below. |
| N-4 | resolved | §5b has "at most 87 and 90" (L6390); the "second encoding" phrase is replaced (L4695-4697); the sibling scope reads "all such cards share the purpose number, frozen per version, §3" (L11050-11051). |
| N-5 | resolved | `member` (L12331-12333), `address` (L12629-12630) and the TLV paragraph (L10390-10391) now name the `--network` need. |

## The dropped N-3 vector

The deviation is correct.

- (a0) (L7491-7494) says a seat the card's Pubkeys TLV keys is "filled
  by that xpub ... first, in every verb, with `--keys`, `--seeds` or
  both", and no seed is seated there instead.
- So a card keyed for every seat, given seeds for every seat and no
  `--network`, still fills each seat from the TLV, and the new refusal
  (L10345-10350) fires. The suggested vector would be refused, not
  "handed out at mainnet's coin type".
- A given seed is only compared with the TLV key at the seat's origin
  path, and a mismatch is refused (L7499-7508). On a signet card, the
  seed at the mainnet coin type would mismatch anyway.
- r133 N-3 was wrong on this point. No vector is needed in its place.
  Optional: one vector on a partly keyed convention card (one seat from
  the TLV, one from a seed, no `--network`) would show that a single TLV
  seat is enough to refuse. See N-2.

## Consistency checks (all hold)

- **Scope agreement.** The refusal is scoped to the path convention in
  the status entry (L3616-3617), Build impact (L3635), §7 `--network`
  (L10345-10354), the TLV paragraph (L10390-10391), `member`
  (L12331-12333) and `address` (L12629-12630). No unscoped copy remains
  (grep "fills a seat from").
- **The error text is true where it applies.** "neither the card nor its
  xpubs record a network" holds on a flag-set card, whose origins are
  rebuilt from the network. Explicit-path cards, where it would be
  false, are exempt.
- **The r24 M1 vector fits.** The card is at `m/48'/1'/0'/2'` with `@0`
  and `@1` keyed (L2760, L12116). Read on mainnet by default, it carries
  coin type 1', so the coin-type warning fires and nothing is refused.
- **"Retires four rules" (L10327-10341) still holds.** The gate, the
  no-`--network` refusal, the warning and the keyed-card mainnet refusal
  are retired; the one new refusal is stated "in its place" and is
  narrower than the retired no-`--network` refusal.
- **Owner quotes.** "we are unlikely ... derivation paths" is intact
  across the new line break (L3601-3602) and matches §3 and Q35. The
  2026-10-04 23:58 quote is unchanged (L10330-10335).
- **Counts.** "r133 0/0/3/5" (L3600) matches REVIEW-mr1-r133.md.
- **Reflows.** No sentence is broken or changed in meaning in the
  reflowed paragraphs (L4135, L4549-4554, L4739-4743, L5437-5438,
  L6388-6393, L10234, L10800-10807, L11832-11834, L14773).

## Critical

None.

## Important

None.

## Minor

None.

## Nits

### N-1. Two 79-character lines and some ragged reflows remain

- **Where:**
  - L6393: "round 1. That pushes most cards into chunks (at most 45 content
    bytes each, §3" is 79 characters.
  - L11832: "the convention written out (§3); when P differs from the input
    bits (e.g. an" is 79 characters.
  - Short lines left by the reflows: L4553 ("canonical) are"), L4710
    ("written in the field,"), L4743 (`` `PathComponent`, ``), L10359
    ("handed out; the r24 M1 testnet") and L12333 ("`--network`): the
    synopsis's"). L11833-11834 and L6393 are the other lines of those
    two reflows.
- **Fix:** break L6393 and L11832 before their last word, and reflow the
  five short-line paragraphs to 78 columns.

### N-2. The new vectors cover the convention card only when every seat is keyed

- **Where:** L10357-10361: "a fully keyed signet card on the convention,
  `address` with no `--network`, refused; ... handed out".
- **Why:** the rule fires on any seat filled from the TLV (L10345), not
  only on a fully keyed card. A builder who implements "all seats keyed"
  passes both vectors and still lets a partly keyed card through. This
  is the case the dropped N-3 vector was close to.
- **Fix:** add: "a card on the convention with one seat keyed by the TLV
  and the other seeded, `address` with no `--network`, refused (the
  keyed seat is filled from the TLV even when a seed is given, §5c
  (a0))".

### N-3. §3's value-refusal text is inside a parenthesis of citations

- **Where:** L4693-4694: "(D, *default*, review r132 M-2, M-3; "purpose
  number <v>: this version's cards carry 270028")".
- **Why:** the message sits among the citations and reads as one. The
  non-minimal and truncated refusals have no text of their own either
  (L4711-4712 say "refused" and "refused naming it").
- **Fix:** move the text after the clause: "... refuses any other value
  with "purpose number <v>: this version's cards carry 270028" (D,
  *default*, review r132 M-2, M-3)". Leave the other two refusals as
  they are, since they name the field.

## Whole-diff sweep (e8514b51..a9c283b6)

- No Critical or Important finding.
- The diff changes only the fold's own ranges and reflows; no number,
  path or command text changed outside them.
- The mk1 plate claim, the 14-bit and 27-bit figures and the 129/132/87/90
  figures are unchanged and still check.

Counts (new findings): C / I / M / N = 0 / 0 / 0 / 3
