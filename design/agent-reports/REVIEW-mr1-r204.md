# REVIEW-mr1-r204: r203 fold re-check (191725ee)

Counts: 0 / 0 / 2 / 3 (Sonnet re-check)

Scope: `git diff HEAD~1 HEAD -- design/SPEC_refugium_mr1.md`, read
word by word. No Critical, no Important. Line numbers are HEAD's.

## Verification table

| r203 | Verdict | Where |
|---|---|---|
| M-1 pass is half the comparison | Fixed | checklist L10168-10176 (per-heir line, hear the pass before the first deposit); `verify` L15558-15562; status L5028-5032; build L5146 |
| M-2 fallbacks name an absent source | Fixed in form only: M-1 below | `verify` L15652-15659; refusal L10275-10278; status L5043-5046; build L5147 |
| M-3 passphrased holder, record line | Fixed for the checklist and the note's trigger; the closing-line fallback still names a seed line: M-2 below | L10165-10167, L15552-15556, L15563-15565, build L5146-5147 |
| M-4 `member` note, all forms | Fixed | L16252-16258 (every `--as`, `--for-spend`, stderr, after output); §1a L5549-5553; status L5034-5036; build L5148-5149 |
| N-1 gate the heir clause | Fixed | L10168-10169 "when the run has a sealed or executor-mode heir, one line per such heir" |
| N-2 `create` or `upgrade` | Fixed | L15558-15559; status L5027-5028 |
| N-3 sweep trigger | Fixed | L12608-12620, status L5014-5015, build L5155-5158 |
| N-4 plural/colon; (13)(a) cite | Fixed | L16253-16254; build L5188-5192 (r202 M-4, set equality, no value at own or held hot seat, one at `00000000`) |

## Task 2: the new record line ("record <k> -> seat @<i>, sc:<x>")

- Allowlist: it prints a position, a seat number and a computed hash, no
  typed value; the same shape as the plate line (L15524-15526). Fine.
- Per-seat report: the existing "seat @<i>: filled by record <k>, sc:"
  (L4971, L10086) is the untied-seat report; the new line is the
  per-record line, as "plate 2 -> seat @2" sits beside "filled by plate".
  No contradiction.
- Closing "only filled" line: it is unchanged and still exits 0; see M-2
  for its fallback text.
- Note trigger (L15563-15565): "on a seed line, or on a record's line when
  it was given no seed". Consistent with the checklist and test
  (L5146-5147). Plate lines still print no note, as before.
- Build impact: the test is listed (L5146, "a record-only `verify`
  printing the record's line and the note"); the code site is not: M-2.
- Elsewhere: nothing contradicts it. L16258-16260 still says only "plate
  2 -> seat @2" for `--keys`: N-1.

## Task 3: lost text

A token-multiset comparison of all removed against all added words shows
only the intended rewording and rewrap. "**Check the first address on a
signer**" is intact as its own list item (L10306) directly after the
checklist item. Review counts (L5192-5196) are right: r203 = 0 / 0 / 4 / 4.

## Task 4: style

Added lines over 75 chars: 0. Gendered pronouns: 0. Backticks balanced in
every hunk; the odd double-quote counts are hunks that open or close a
quote on an unchanged neighbour line (L10163, L10275, L15652, L5046), each
checked. No list marker at the start of a blockquote prose line.

## Minor

**M-1. The sealed/executor-heir fallback is circular (r203 M-2).**
Where: refusal L10272-10278; `verify` L15652-15659; status L5043-5046.
The fallback applies when the kit notes "give none", yet the new
parenthesis sends the reader to "the value the creator's or executor's
kit notes give". With the notes lost or old there is still no source,
and r203 M-2's two proposals (hand over the seat-key line's record form
to `mr verify --keys`; or re-mint the kit notes) were not taken.
Fix: replace the parenthesis in all three with "(for a sealed or
executor-mode heir's seat, which prints none: give the record form of
the xpub on the heir's seat-key line to `mr verify MR1_CARD --keys` and
read the seat check it prints, or re-mint the kit notes)"; the build
test follows.

**M-2. Passphrased holder: the closing-line fallback still names a seed
line; the build names no code site for the record line.**
Where: `verify` L15650-15652 and L15655-15656 ("the value `mr verify`
with that seat's seed prints on its seed line"); build (1) L5129-5138.
A passphrased holder's seat has no seed line (their seed is left out,
L15552-15556), so the same gap r203 M-3 fixed in the checklist remains
in this fallback. Separately, build (1) says `verify --seeds` ends seed
lines with the seat check but never says `verify.rs` prints a record's
line.
Fix: add ", or on its device record's line" after "on its seed line" in
both fallbacks (L15652, L15656); add to build (1) after "ends each seed
line with its seat's seat check": "and prints each device record's line,
'record <k> -> seat @<i>, sc:<x>'".

## Nit

**N-1.** L16258-16260 lists "plate 2 -> seat @2" as what `--keys` prints;
add "and 'record 1 -> seat @0, sc:<20 hex>' beside each record's".

**N-2.** The note (L15563-15565) is stderr for `verify`, a stream newly
named here; the build tests (L5145-5148) pin stderr for `member` only.
Add "(on stderr)" to the keep-apart-note test at L5145.

**N-3.** §1a L5547-5549 reads "`mr verify` with a seed ... print"; a
record-only run now prints the note too: "`mr verify` with a seed or, if
it is given none, a record". Also the note's "your seats'" fires for a
creator's records-only run; harmless.

## One line per finding

- M-1: the heir fallback sends "if the kit notes give none" back to the
  kit notes (circular); take r203 M-2's record-form or re-mint fix.
- M-2: the closing-line fallback still names a seed line for a
  passphrased holder; build (1) has no code site for the record line.
- N-1: L16258 `--keys` print description omits the record line.
- N-2: pin stderr for `verify`'s note in the build test.
- N-3: §1a "`mr verify` with a seed" omits the record-only trigger.
