# REVIEW-mr1-r131 — journeys round 4, r130 Minor re-check

## Scope

- Re-check of `design/agent-reports/REVIEW-mr1-r130.md` (M-1, N-1, N-2,
  N-3 and the uncounted status-entry Nit) against
  `git diff 1463ecbb..9f815b33 -- design/SPEC_refugium_mr1.md`.
- Then a look for problems the diff introduced: wording, grammar,
  consistency with nearby text, lines over 78, parentheses, quotes.
- Line numbers are those of the spec at 9f815b33. The spec was not edited.

## Verdicts

| r130 item | Verdict | Note |
|---|---|---|
| M-1 (`<net>` unfillable) | **resolved** | L10275-10276 now names the three networks (`--network signet`, `testnet`, `regtest`), matching L10229 and L10243. The `<net>` gloss is gone. Quotes and parentheses balance. |
| N-1 ("a signer checking coin type") | **resolved** | L10273-10274: "any signer given this card's descriptor". |
| N-2 (explicit-path exemption) | **resolved** | The two sentences are merged (L10280-10284): "whatever its keys, gets neither the warning nor the refusal". Cites r130 N-2. |
| N-3 (witness antecedent) | **resolved** | L11371: "a witness of the wallet when the md1 leaves any seat unkeyed". Agrees with `upgrade`'s rule (L11704-11708). |
| Status-entry Nit | **resolved** | L3568-3569: "a card with explicit paths gets neither". |

Counts (new): 0 C / 0 I / 0 M / 2 N

## Critical

None.

## Important

None.

## Minor

None.

## Nits

### N-1. L10274 is a ragged line

- The line is "given this card's descriptor can sign for those seats, and no spend that needs".
- It is 78 characters, so it does not exceed the limit, but it is 6-10 characters longer than its neighbours (59-71).
- The edit left the paragraph unreflowed. The same applies to L10284 (35 characters), L10287 (43) and L3569 (48).
- Fix: reflow L10271-10284, and L3566-3572, to about 68 columns. Cosmetic only.

### N-2. The provenance cite omits r130 N-1

- L10277: "(*default*, r130 M-1; reviews r127 I-1, …)".
- The wording change in L10273-10274 is r130 N-1, and it is not cited. The rest of the paragraph cites every review that shaped it.
- Fix: "(*default*, r130 M-1, N-1; reviews …".

## Checks that held

- "neither the warning nor the refusal" (L10282-10283) has the right antecedents. The warning is in the preceding paragraph, and the refusal is in this one.
- The coin-type warning for explicit-path cards is a different warning, and it is unaffected.
- The status entry (L3568-3569) agrees with the body.
- The refusal quote (L10271-10276) opens and closes once. The two parenthetical groups are balanced.
- The `upgrade` variant's wording (L11371) no longer attaches "such a seat" to the J7 parenthetical.
