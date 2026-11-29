# REVIEW-mr1-r157: re-check of the r156 fold

Scope: uncommitted `git diff` of `design/SPEC_refugium_mr1.md`: status entry
"Four PR 40 build questions" (L3901-3930), §5a *Cheapest form of an added
lock* new text (L6535-6575), §7 placeholder rule and `mr units` (L11188-11192,
L13568-13573), and the `THEIR_DEVICE_RECORD` sites (L7246, L10491, L10518).
Read-only. The §7 "Input and output" paragraph is re-wrapped (large diff);
a word diff shows the only content change is the added device-record
sentence, so the re-wrap is harmless.

## C / I / M / N

**0 / 0 / 3 / 2**

## r156 fold check

- M-1 (cross-reference): fixed in form ("§5a *Evaluation* ... §5's member
  validity"; *Rows must yield valid members* (above) is at L6446, correct),
  but the attributed claim is now wrong (M-1 below).
- M-2 (§7 rule): added, "one quoted value per record" also answers M-3.
  `RECORDS_OR_PLATES_FOR_EVERY_SEAT` not addressed (M-2 below). The "mk1
  plate placeholders stay bare" clause is in the status entry only.
- M-3: fixed by the §7 words "one quoted value per record".
- M-4 (checked-form failure by slot): folded in body (L6560-6562); status
  entry (1) does not mention it (N-1).
- M-5 (`verify` exits 1): fixed, in body and status (4).
- M-6 (`units` has no member): NOT fixed (M-3 below).
- N-1 "every valid member": fixed in body; status still says "every member"
  (N-1 below). "in every verb but `units`": fixed.
- N-2 (`decode`): fixed in body and status.
- N-3 (status plates): fixed.

## Findings

### M-1: "a value outside its kind's range makes the member invalid" is false below the range
- Location: §5a L6544-6547 (the new "Types and sanity ..." sentence).
- Problem: *Evaluation* step 3 (L6300-6303) clamps a value below the kind's
  minimum (the member is then open) and makes only a value above the range
  invalid. "Outside" includes below, so the sentence contradicts the clamp.
- Fix: "a value above its kind's range makes the member invalid, with no
  script, and one below it is clamped to the minimum, §5's member validity".

### M-2: `RECORDS_OR_PLATES_FOR_EVERY_SEAT` is bare and can hold records
- Location: L7266 and L10482 against the new §7 rule (L11188-11192).
- Problem: the rule says a printed device-record placeholder is
  double-quoted. This placeholder is for records or plates, printed bare, so
  the rule and the text disagree or leave it open (same `'` hazard).
- Fix: exempt it in the §7 sentence ("a placeholder that may stand for
  plates or records, such as `RECORDS_OR_PLATES_FOR_EVERY_SEAT`, stays bare
  and is rejoined as `--keys` reads it; quote each record") or quote it.

### M-3: `mr units` "written form" still has no member (r156 M-6 not folded)
- Location: §5a L6570-6574; §7 `units` L13571-13573; status (4).
- Problem: "a unit operation whose written form would fail" names no member
  whose written form it is; `units` has no row. "as a row's only operation"
  is the only hint.
- Fix: "marks a unit operation whose member (the template with that one
  operation, each lock at its kind's minimum) would have a written form that
  fails ...", in §5a and §7, and one phrase in status (4).

### N-1: Status (1) text differs from the body
- Location: status L3903-3908 ("every member of slot <s>") against §5a
  ("every valid member of slot <s>"); also omits the checked-form-by-slot
  sentence.
- Fix: say "every valid member" in the quoted line; add "a checked-form
  failure found once per slot is named by the slot in a recovery verb's
  list of skipped members" to (1).

### N-2: Line wrapping of the new placeholder lines
- Location: L7246, L10491 (75 chars), L10518 (73), against the 72-71 wrap of
  neighbours.
- Fix: re-wrap; cosmetic only.

Backticks and quotes in all changed text balance. Cross-references (*Rows
must yield valid members* above, *Cheapest form of an added lock* from §7,
`45-mr.md`) resolve. Status counts (r155 0/1/7/2, r156 0/0/6/3) match the
reports.
