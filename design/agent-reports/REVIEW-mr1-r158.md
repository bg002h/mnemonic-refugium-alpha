# REVIEW-mr1-r158: re-check of the r157 fold

Scope: uncommitted `git diff` of `design/SPEC_refugium_mr1.md`: status entry
"Four PR 40 build questions" (L3901-3930), §5a *Cheapest form of an added
lock* (L6535-6575), §7 placeholder rule (L11183-11200), §7 `mr units`
(L13580-13583), `THEIR_DEVICE_RECORD` sites (L7250, L10496, L10523).
Read-only.

## C / I / M / N

**0 / 0 / 1 / 1**

## r157 fold check

- M-1 (below-range clamp): fixed. L6544-6547 now reads "a value below its
  kind's minimum is clamped to it, and one above its kind's range makes the
  member invalid", matching *Evaluation* step 3 (L6300-6303).
- M-2 (`RECORDS_OR_PLATES_FOR_EVERY_SEAT`): fixed in §7 (L11198-11200: stays
  bare, user quotes each record, "as `--keys`'s refusal hint says"; the hint
  exists at L4433 and L10856). Not mentioned in the status entry (N-1).
- M-3 (`units` member): NOT fixed (M-1 below).
- N-1 (status vs body): fixed; status (1) now says "every valid member" and
  carries the checked-form-by-slot sentence.
- N-2 (wrapping): fixed; new lines at L7244-7256, L10490-10500, L10518-10525
  and the §7 paragraph are all at most 72 columns.

## Findings

### M-1: `mr units` mark still names no member whose written form fails
- Location: §5a L6570-6574; §7 `units` L13580-13583; status (4) L3921-3923.
- Problem: all three still say "a unit operation whose written form would
  fail as a row's only operation". `units` has no row or member, so "its
  written form" has no referent; only "as a row's only operation" hints at
  it. (Same as r157 M-3 / r156 M-6.)
- Fix: "marks a unit operation whose member (the template with that one
  operation as the only row, each lock at its kind's minimum) would have a
  written form that fails its type or sanity check", in §5a and §7, and one
  phrase in status (4).

### N-1: Status (3) omits the new bare-placeholder exemption
- Location: status L3917-3921 against §7 L11198-11200.
- Problem: status lists `THEIR_KIT_PLATES` and `EVERY_EXTRA_PLATE` as bare but
  not `RECORDS_OR_PLATES_FOR_EVERY_SEAT`, now an explicit §7 exemption (a
  build-impact item for the build thread).
- Fix: add "and `RECORDS_OR_PLATES_FOR_EVERY_SEAT`, which may hold records,
  stays bare, its user quoting each record" to (3).

Checked without issue: backticks and quotes balance in all changed text; the
old `THEIR_KIT_MK1_PLATES_AND_DEVICE_RECORD` appears only in the status entry
as the renamed-from word; the three `THEIR_DEVICE_RECORD` sites match status
"three places"; cross-references (*Rows must yield valid members* L6446,
*Cheapest form of an added lock* L6484, §7 `mr units`, `45-mr.md`) resolve;
status review counts (r155 0/1/7/2, r156 0/0/6/3, r157 0/0/3/2) match.
