# REVIEW-mr1-r251: re-check of the r250 fold and the R8-6 ruling

Scope: `git diff 94156cba 1d20b035 -- design/SPEC_refugium_mr1.md` on
branch `claude/spec-thread-4-vlz8ap`, head `1d20b035`. The review checks
r250's three findings and the owner's R8-6 ruling (decision card "On the
label", 2026-10-06 16:17 UTC), and looks for what the fold broke. It
covers §4 R8-1 (L9802 to L9900), the re-mint notes (L17991 to L17995,
L18009 to L18012, L18026 to L18032), §5c's `--word1` refusals (L11357,
L11365), the extra-plate label (L12156 to L12180), §1a (L7638 to L7644)
and the bag label (L11820 to L11826).

Tally (C / I / M / N): 0 / 0 / 2 / 2

## r250 findings and the ruling: disposition

- M-1 is resolved. Both re-mint notes say "<digest> is this kit's
  digest, never the one the re-mint itself prints" (L17994, L18011), and
  the default paragraph (L18028 to L18032) says DIGEST is filled in as
  the executor-mode heir's line fills it, the current set's line on a
  moved kit, never the one marked 'old set <set id>'.
- M-2 is resolved. One rule covers records and mixed sets (L9843 to
  L9852), and the exposure lists (a) to (f) with the checks (L9886 to
  L9900). Entry and §4 agree on "six paths".
- N-1 is resolved. The `--word1` refusal is written out (L9876 to
  L9881) and §5c's two refusals end "(on a template typed out of order,
  both numberings and both causes, §4)" (L11357, L11365).
- R8-6 is recorded as ruled. "ruled (owner, 2026-10-06 16:17 UTC,
  decision card "On the label")" stands at L7112, L7643, L11826 and
  L12167. A grep of the spec and `design/FOLLOWUPS.md` finds no
  "pending" wording about R8-6, the label, the value or the placement
  warning; `FOLLOWUPS.md` has no R8-6 text and was not changed. Two
  other "pending" strings are not R8-6 (see N-1 and N-2).

## Checks with no finding

- Citations, script-checked. Round 7 "wrong keys" (29) and "the other
  spec items" (61): every old and new citation pair points at the same
  line text, so each range still starts and ends where it did at r250.
  Round 8: every item but (1), (2) and (5) pairs the same way. For (1),
  (2) and (5) the new ranges were read: L9802 to L9900 (names a rebind
  .. `verify --digest`), L18232 to L18237 (the order of the run), the
  three digest-note ranges, L11357 to L11358, L11365 to L11366, L11820
  to L11826, L12152 to L12154, L12156 to L12180, L7638 to L7644, L11788
  to L11793, L13191 to L13192, L19133 to L19137 and L19143 to L19144
  each start and end on the text claimed.
- Style on the 360 added lines: none over 74 characters, none starting
  with a list marker, no gendered pronoun. The changed paragraphs balance
  parentheses, quotes, backticks and brackets, except the §4 bindings
  paragraph (L9314 on), which is one "(" open both at 94156cba and now
  (pre-existing, the diff does not cause it). The file ends with one
  newline. The review line (L7349) is in house form.
- "key bound here" appears in both refusal forms (L9875, L9881) and
  nowhere else; the two forms agree. No text says a tie decides a seat:
  L7028 and L9852 deny it, and L9867 "says which reading the tie gives"
  keeps the other reading conditional.
- The record line "export it at <path>" (L9855) matches the record
  lead's own "export it at its stored seat's path" (L9787 ff.).
- The label text appears only at L7109 and L12156 and agrees with both.

## Minor

**M-1. "is not checked" for the `--role` name collides with the spec's
statement that a `--role` name is checked.**

Where: L9858 to L9859 ("the name comes from `--role` and is not
checked") and L7030 ("beside the seed letter and unchecked"), against
L17143 ("A `--role` name is checked before any question on stdin") and
L17118 (the label bound).

A reader of §7 knows a `--role` name is checked (length, shape, secret
look). A builder may read the new clause as dropping that check or as
meaning the line prints the name unvalidated.

Fix: "the name comes from `--role` and is not checked against the seeds"
at L9858, and "beside the seed letter, not checked against the seeds" at
L7030.

**M-2. Build impact (5) has no test for the ruled label and its
placement warning.**

Where: L7276 to L7279 (test: J7's creator-only `cardm` with seed C
lost, `address` given the label's value handing out).

The ruling's content is the value on the label ("sc:<x>") and, where
seed <M>'s place holds every seat's key, the ending "this plate's seat
check, with seed <M>, tests seed <M>'s passphrase offline: use a strong
passphrase" (L12165 to L12167). The one test pins handing out only. The
ending, its absence on a card where the seed's place holds fewer seats,
and the one-seed form can ship wrong with that test green. Build impact
(1) likewise names no test for path (f), the one path with a new line
text.

Fix: add to (5) "tests: the label's `sc:<x>` equal to the kit-note
value, the ending present only where seed <M>'s seats and the extras
stored with it are every seat, absent on a one-seed card"; add to (1) "a
swapped `--role` pair printing the name beside the right letter".

## Nits

**N-1. L6420 still says the R7-2 decision card is "pending".**
Pre-existing, not R8-6: "Brian's decision card, whose recommended option
is "Seat checks for all", is pending, and these defaults stand until it
is answered". Item (4) of the round-8 entry (L7096 ff.) records that
every value covers every seat, reversing r200 M-3, so the card looks
answered. Fix: record the answer where it was given, or confirm it is
open with the owner.

**N-2. L9778 "owner choices 7, 8, 13 and 14, pending the owner"
(E56 R6-2).** Pre-existing, not R8-6. Same check: if those choices are
ruled, say "ruled"; otherwise leave.
