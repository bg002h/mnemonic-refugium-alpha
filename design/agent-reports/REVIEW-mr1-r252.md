# REVIEW-mr1-r252: re-check of the r251 fold

Scope: `git diff 1857c8c3 91f7d7f2 -- design/SPEC_refugium_mr1.md` on
branch `claude/spec-thread-4-vlz8ap`, head `91f7d7f2`. The review checks
r251's M-1, M-2 and N-1 (N-2 stays unchanged by design: E56's choices
7, 8, 13 and 14 are unruled) and looks for what the fold broke.

Tally (C / I / M / N): 0 / 0 / 1 / 0

## r251 findings: disposition

- M-1 is resolved. §4 L9858 to L9859 reads "is not checked against the
  seeds, review r251 M-1"; the round-8 entry (L7030) reads "not checked
  against the seeds (review r251 M-1)". No conflict with L17143 remains.
- M-2 is resolved. Build impact (1) adds "a swapped `--role` pair
  printing the name beside the right letter"; (5) adds the label's
  `sc:<x>` equal to the kit-note value and the placement ending present
  only where seed <M>'s seats and the extras stored with it are every
  seat, absent on a one-seed card.
- N-1 is resolved in form: the "is pending" clause at L6420 is gone and
  no "defaults stand until it is answered" remains in the round-7 entry.
  See M-1 below for what the replacement asserts.
- N-2 is left as it was, with reason; agreed.

## Checks with no finding

- Citations, script-checked: round 7 "wrong keys" (29), round 7 "the
  other spec items" (61) and the round-8 entry (140). Every old and new
  pair points at the same line text at start and end, so each range
  still starts and ends on the text it claimed at r251.
- Style on the added lines: none over 74 characters, no list-marker
  starts, no gendered pronoun. The changed paragraphs balance, except
  the §4 bindings paragraph (one open "(" since before r250, pre-
  existing). The file ends with one newline.

## Minor

**M-1. The replacement for "is pending" states facts the repo does not
back and omits the answer.**

Where: L6419 to L6421: "the owner answered the decision card "Seat
checks for all", 2026-10-06 07:48 UTC, recorded in spec PR 59, review
r251 N-1)."

- "07:48 UTC" and "recorded in spec PR 59" appear nowhere else in the
  spec or `design/FOLLOWUPS.md`. FOLLOWUPS L844 uses "Spec PR 59 build"
  for the build of R7-2, not for the owner's answer, so the sentence may
  conflate the two.
- It names the card by its recommended option, "Seat checks for all",
  and never says which option the owner chose. A reader cannot tell
  whether the owner took the recommendation.

Fix: state the chosen option, "the owner chose "<option>" on the
decision card (2026-10-06 <time> UTC)", with the time and the record the
coordinator can cite (the card, or the PR that recorded it). If the
record is the R7-2 build, say "built in spec PR 59" separately. The
wording "review r251 N-1)" also reads oddly after the sentence; "(review
r251 N-1)" inside the clause would keep the parenthesis house form.
