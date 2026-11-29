# REVIEW-mr1-r213: the fold of review r212 (f115bb58, after bbc93f02)

Counts: 0 / 0 / 1 / 3

Scope: `git diff bbc93f02 f115bb58 -- design/SPEC_refugium_mr1.md`
(166 insertions, 135 deletions), HEAD f115bb58, after `git pull`.
No Critical or Important finding.

## Facts verified

- **New vectors, recomputed** with 164 + 4 * (varint(L) - 1 + L):
  - `sh(pk(@0))`: rs = 1 + 33 + 1 = 35, push 1, signature 73, so
    L = 73 + 1 + 35 = 109, varint 1; 164 + 436 = 600 WU, 150 vB.
  - `sh(pkh(@0))`: rs = 25 (OP_DUP, OP_HASH160, push 20, 20 bytes,
    OP_EQUALVERIFY, OP_CHECKSIG), pushes 73 + 34 = 107, so
    L = 107 + 1 + 25 = 133; 164 + 532 = 696 WU, 174 vB.
  - The build's figures, 456 and 592, are 160 + 4 * 74 and
    160 + 4 * 108 (items plus the item-count varint), as r212 gave.
  - The two earlier vectors (1,188 and 748) are unchanged.
- **M-1 to M-4 and N-1 to N-7 are folded** as r212 proposed, except
  the points under M-1 below. N-3's "for `pkh`, its key, 34 bytes with
  its push" is at L15609-15611 and the vectors at L15693-15697.
- **Lost text.** A word-multiset comparison of the whole file shows
  every removed word is a reflow, a line cite renumbered, or an
  intended replacement (r212's M-1, M-2, M-3, N-1, N-2, N-4, N-6).
  The dropped clause "its remedy, `wsh()`, also lifts the 520-byte
  limit to 3,600" is r212 N-2's own removal. The `--open-slot` and
  deadline-guardrail text, the "(above)" cite and the row-check ending
  for an ordinary row are kept.
- **Style, every added line.** None over 74 characters (Python,
  characters). No gendered pronoun. No added line starts with a list
  marker, inside or outside a blockquote. Backticks, double quotes
  and parentheses balance in every hunk (net 0). Every new *default*
  gives a reason (r212 M-1: "the failure is the slot's; its members
  may hold funds"; M-2 and M-6 cite their reasons). No structure is
  merged: the status entry keeps its blank `>` lines.
- **Line cites** in the status entry were spot-checked at HEAD and are
  right (they start on the text named); see N-2 for the one end-point.
- **Bare `sh()` ending across places.** §4's P list (L7452), §5a
  (L8355-8411), §7 `member` (L16971-16974), §7 `export`
  (L18027-18036), the status entry (10) and Build impact (10) all say
  the same: a slot's own refusal, ranked before invalidity, ending
  "recovery skips every member of this slot and derives the rest",
  slot 0 counted as a row for §4's warning, `export`'s "skipped:" line
  and the "finds nothing" rule.

## Minor

**M-1. The new ending is not in §5a's list of §4 warning endings, and
two endings are now given for "a row the row check refuses".**
L8344-8353 and L8398-8405; also L18017-18020.

- L8344-8353 lists the endings by cause: the row check's ("recovery
  skips this row's members that fail it", L8347-8348, "for a row the
  row check refuses"), the no-path row's, and the duplicate row's.
  The bare-`sh()` ending (L8402-8404) is given only in the rule's own
  paragraph.
- L8398 now says a card from elsewhere that breaks the rule "is read
  as a card with a row the row check refuses". By L8347-8348 that row
  takes the "this row's members that fail it" ending; by L8402 it
  takes "every member of this slot". A reader of the list gets the
  wrong one.
- `export`'s "keep this card" rule (L18017-18020) names "a row-check
  or written-form skip" only. The M-1 *default* says the bare-`sh()`
  skip is "kept as for a row-check skip", but the sentence that
  decides the line's ending does not name it.

*Fix:* in the list at L8346-8353, after the row-check item, add: "or,
for a bare `sh()` slot's own refusal (below), "owner policy, which
`create` refuses; recovery skips every member of this slot and derives
the rest"". At L18019 read "a row-check (a bare `sh()` slot's
included) or written-form skip".

## Nit

**N-1.** L14687-14690 against L5453-5454. The status entry (Q7) says
the lock is "now glossed" as "counts as a row the run would refuse".
The spec's moved gloss (r212 N-6) reads "counts as one the run would
refuse". *Fix:* in Q7, quote "counts as one the run would refuse" and
say the gloss sits under `--open-slot` alone.

**N-2.** L5546-5550 (M-4). "these rows are to be added with PR 49's
build, not on the build branch's tip" refers to the two added rows.
r212 M-4 also asked that the already-cited row
`pr49_current_slot_ending_before_ehi_refuses` (L5538-5541) be said to
be in PR 49's pending work, since it is not at `c9bca3e1` either.
*Fix:* "these rows, and the row named above, are PR 49's build's to
add; none is on the build branch's tip (`c9bca3e1`)". Also, the §5a
cite "L8355 to L8412" ends on a blank line; the rule ends at L8411.

**N-3.** L8409-8411. The reflow leaves a short line, "such a member",
before "with the slot's refusal." *Fix:* join them: "and `member` and
`address` refuse such a member with the slot's refusal."
