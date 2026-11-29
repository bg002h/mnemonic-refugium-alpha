# REVIEW-mr1-r224 — re-review of the r223 fold (ebd0b96f)

Scope: `git diff 6ff0314e ebd0b96f -- design/SPEC_refugium_mr1.md`
(the fold of `REVIEW-mr1-r223.md`, 0 / 5 / 9 / 6) into the §4 status
entry "Journeys round 6 fix-list items" (L5953-6126) and the body
passages it cites, with `git diff ccbdfd60 ebd0b96f` for context. The
build was read at `2a3ba11` (`git -C /home/claude/mr-build show
2a3ba11:<path>`): `mr-cli/src/{common.rs,create.rs,repair.rs}`,
`mr-codec/src/{error.rs,kits.rs,seating.rs,chunked.rs}`,
`mr-codec/tests/pr35_purpose_number.rs`, `mr-cli/tests/jf6_items.rs`
and the create snapshots. Line numbers are of
`design/SPEC_refugium_mr1.md` at `ebd0b96f`.

Tally: 0 / 1 / 3 / 5

## r223 findings

| r223 | Status | Where |
|---|---|---|
| I-1 | resolved | L7847-7850: the examples are the build's own |
| I-2 | resolved | L8317-8319 ("plates" in `member`, `address`) |
| I-3 | resolved | L8305-8320: two seats or more, <seats>, once |
| I-4 | resolved | L7547-7562 |
| I-5 | resolved | L7844-7854, L7873-7879 |
| M-1 | resolved | L6007-6008, L6022-6024 |
| M-2 | resolved | L8288-8290 (matches `seat_missing_text`) |
| M-3 | resolved | L7547-7557 |
| M-4 | partly | text resolved; Build impact (7) gaps, M-2 below |
| M-5 | resolved | L6075-6076 |
| M-6 | partly | resolved, but the new reason is wrong, M-1 below |
| M-7 | resolved | L6079-6095 (one test is untestable, N-4) |
| M-8 | resolved | L5953, L5958-5961 |
| M-9 | resolved | L6119-6121 (hash attributed, not checked) |
| N-1 | resolved | L6040-6041, L6056-6061 |
| N-2 | resolved | L7461-7464, L10771-10774 |
| N-3 | resolved | L15826, L16496-16497 |
| N-4 | partly | kit says "characters"; run line still "symbols", I-1 |
| N-5 | resolved | L7529-7534 |
| N-6 | resolved | L14824-14826, L5967-5970 |

## Verified (no finding)

- Arithmetic: 5 × 93 + 85 = 550, 60 × 96 + 43 = 5,803, 85 + 83 = 168.
  Each matches the build's snapshot: `pe__create_height8_out` (550, six
  strings 93 ×5 and 85), `m13a_fold_r5__stress_create` (5,803, 96 ×60
  and 43), `m13a_fold_r5__3of5_create` (168, 85 and 83). The others are
  `decaying` 320 = 4 × 80 and `older12` 362 = 3 × 91 + 89.
- "60 of 96" matches §3. The regular code allows at most 93 data-part
  symbols (L7465-7466, L7512-7513), so with `mr1` a string has at most 96
  characters. The stress card's full chunks are exactly 96.
- "A card's chunks are equal in length but for the last" (L7852) holds.
  In `chunked.rs` `chunk_sizes`, every slice but the last is
  `ceil(total / count)` bytes, and equal bytes give equal symbols. So
  <runs> has at most two runs, and "4 of 80" covers the all-equal case.
- The per-chunk numbers and both totals count the same thing:
  `chars()` of each whole string, `mr1` included (`create.rs`
  L2884; `common.rs` `checksum_length` L205-213). Only the unit word
  differs (I-1).
- The lead (item 4) is now fully specified. It fires only with two or
  more missing seats, so <keys> is always plural. <seats> is defined,
  and a seat with two keys is counted once. <kind> is defined per
  verb and agrees with `earlier_notes_by_seat`'s `give_kind`
  (`seating.rs`). Build impact (4) lists tests for each branch.
- The M-4 change is consistent with L7100-7104, L7259-7264 and the
  vector description at L7298-7299. L7552-7562 describes `repair`'s
  three forms. The pre-release branch in `repair.rs` (L134-137) gives
  exactly "ends after the refusal, or after the caveat", once the
  truncation text itself carries `PRE_RELEASE_REMINT`.
- The "Cited by § and line" list and the cites in Build impact (1)-(6)
  and (8) land on the named text and code. `KitCard` is L583-669 and
  `digest_line` is L2464-2479.
- No r223-era text was lost. Each replaced passage is re-stated or
  superseded on purpose (L7272-7284, L7840-7879, L8288-8320).
- Style: every added line is at most 74 characters (counted in
  characters). No changed line starts with a list marker. There are no
  gendered pronouns. Backticks, double quotes and parentheses balance in
  each changed paragraph. Rewraps stay local. Every new *default* gives
  a reason, though M-1 finds one of them false.

## Important

**I-1. One count has two unit words, and "symbols" contradicts §3's
own definition (L7841-7850, L7857-7862, L5983-5997).** The `create`
and `upgrade` line says "card length: 550 symbols in 6 chunks: 5 of 93
and 1 of 85", "`mr1` included". The kit line and both refusals give the
same number as "characters, `mr1` included". But §3 defines a symbol as
a data-part character: "data part (the symbols after `mr1`)" (L7512),
"0-indexed from the first symbol after `mr1`" (L7517). The build's own
string-layer refusals also count symbols without `mr1`: `TooManySymbols`
reads "the string has 94 symbols after mr1; the regular code allows at
most 93", and `TooFewSymbols` is the same (`error.rs` L1836-1847).

So a user typing the 96-character stress chunk reads "60 of 96" on the
run line and "at most 93" in a refusal, both in "symbols". A careful
user who reads the run line by §3's word subtracts 3 and gets every
comparison wrong. Comparing counts is the whole purpose of item 3. The
text gives no reason for keeping the build's "symbols" (L7862 only
records that it is kept).

*Fix:* make the run's line "card length: <n> characters, `mr1`
included, in 1 string" / "…, in <k> chunks: <runs>", the same words as
the kit line. Mark it *default*, not yet built, with the reason "one
count, one word; §3's symbols are the data part's". The chunked
snapshots are already re-pinned by Build impact (3); add the one-string
snapshots to that list. Alternatively, keep "symbols" and add a
sentence saying that the run's "symbols" counts `mr1` too, unlike
§3's data-part symbols. That is weaker, because the user sees only the
CLI.

## Minor

**M-1. The reason for leaving the bag label without the length is
false (L7863-7865).** The text says "the kit notes inside the bag carry
it". A sealed heir's kit notes are outside the bag: L10342 has "the kit
notes, outside the bag, print one line per seat…". The bag holds the
card, the mk1 plates, the re-mint sheet and an `upgrade` card's md1
(L10160-10167). The digest lines are kit lines (L10404-10409). The
default itself stands.

*Fix:* "(*default*: the kit notes, outside the bag, carry it beside the
digest, and `export` labels a card that has passed its checksum)".

**M-2. Build impact (7) is incomplete, and its cites are off
(L6108-6116).**

- (a) `HeaderTruncated` has a single `#[error("the card header ends
  inside its {0} field")]` (`error.rs` L2266-2268). "Adds '; ' and
  `PRE_RELEASE_REMINT`" for one field needs a per-field text function,
  like `non_minimal_why` (L3456).
- (b) Two library tests pin the bare text by `assert_eq!` and will
  fail:
  - `pr35_header_purpose_truncated_refused`
    (`mr-codec/tests/pr35_purpose_number.rs` L146-157);
  - the truncated row of `pr35_vec_purpose_number_refused` (L230-231).

  Neither is named.
- (c) "drops its truncated-purpose branch (L108 to L112, L122 to L130)":
  - L108-112 holds the `let truncated` binding. `pre_release` (L113)
    still needs that binding, or the truncated form falls into the
    "check it character by character" arm.
  - The branch itself is L122-133, not L122-130.
  - The pre-release arms are L134-137, not L131-134.

*Fix:* "`error.rs` `HeaderTruncated`'s text gains a per-field tail
(`PRE_RELEASE_REMINT` after '; ' for `PURPOSE_FIELD`, nothing
otherwise); `repair.rs` deletes the `if truncated` arm (L122 to L133)
and keeps `truncated` in `pre_release` (L109 to L118), so the three
forms take L134 to L137; re-pinned:
`pr35_header_purpose_truncated_refused` and the truncated row of
`pr35_vec_purpose_number_refused`".

**M-3. The lead can name the hot seat as owed a plate or record
(L8305-8320).** A missing hot seat reads "the hot seat is …: give the
hot child's own words, or its parent seed, with `--seeds`; no kit holds
an mk1 plate for it" (L8302-8305). `earlier_notes_by_seat` walks every
missing seat, the hot one included. So a key given at the hot seat's
index of another round can make the hot seat one of <seats>. The lead
would then say "give this set's plates of those seats", which
contradicts the hot seat's own sentence.

*Fix:* "the hot seat is never one of <seats>: with it missing, the lead
counts the other seats alone (two or more), or none", with a test row.

## Nit

**N-1.** L7263 lists four readings, "reads 0, 1 or a non-minimal varint
here, or ends inside the field". L7272 then calls truncation "the third
form", and L7553 says "any of its three forms". The forms are counted
by refusal text: a wrong number, non-minimal, truncated. Say so once,
e.g. "the third form (after a wrong number, 0 or 1, and a non-minimal
varint)".

**N-2.** The status entry's (3) attaches "(*default*, not yet built: …
a string that fails its checksum has no chunk index the refusal can
trust)" to the "string <i>" mapping (L6000-6004). The mapping only
documents the build's existing count. The body gives it no "not yet
built" (L7877). Move "not yet built" to the pointer's new ending alone.

**N-3.** `repair`'s added text (L7530-7532) ends "compare them with the
card length on your kit notes' digest line". It drops the checksum
refusal's "(the `card length` line `mr create` or `mr upgrade`
printed)", which is the creator's only source while kits are being
written. Use the same tail in both, or give the reason they differ.

**N-4.** Build impact (3)'s test "a move's 'old set' line" (L6092) has
nothing to test. The old pair is "marked by hand" (L10420-10421), and
the line keeps whatever its own run printed. Kits written before this
lands have no length at all, yet the refusal's pointer assumes one.
Drop the test, or say "the old pair keeps the length its run printed;
a kit line without one gives none". Add the same clause to L7859-7860.

**N-5.** The kit line's <n> is not said to group digits as the run's
line does (`fmt_int`: "5,803"). Say "<n> as the run prints it" so a
user comparing the two sees the same text.
