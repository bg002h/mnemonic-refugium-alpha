# REVIEW-mr1-r231 — re-review of the r230 fold (755acdbe)

Scope: `git diff 91470540 755acdbe` (design/SPEC_refugium_mr1.md
+/-, design/FOLLOWUPS.md 4 lines): the fold of r230 (0/1/6/7) and the
new item 6 (Brian's "Keep 1" ruling, 2026-10-06 05:39). Build checked:
master `ca8a7c42` (PR 57, head `91e9cc6`), and errata E56 there
(`design/SPEC_ERRATA_mr_v0_1.md`). Line numbers are the spec at
`755acdbe` unless a file is named.

Tally: 0 / 0 / 3 / 6

## r230 findings

- **I-1: resolved.** The six markers read "as built, errata E56 "Spec
  PR 55 build"" with their review cites: L7808, L8130, L8140, L8148,
  L8168, L8686. At §3 `repair` the two parentheticals are one
  (L7808-L7814). The entry says so (L6227-L6233).
- **M-1: resolved.** Cases 1 and 2 set no card modes (open heirs);
  case 3 gives no `mk encode` lines; both inputs are named in Build
  impact (5)(b) (L6380-L6382) and in §3 (L8226-L8231). Checked:
  `kits.rs` L1641 makes an heir with no `heir_modes` open;
  `executor_only_plates` (L2410ff) skips a seat with no `mk_encode`
  entry; `create.rs` L1755-L1759 treats an heir with no mode as sealed. See N-1 for one omission.
- **M-2: resolved.** `card_length_words` is cited at `kits.rs` L2501
  and said to take strings; the vector adds its `manifest.json` entry
  and a TRACE row.
- **M-3: resolved.** "85 for a 69-character string typed in groups of
  4 after its `mr1`": `grouped` (`mr-cli/tests/jf6_items.rs`
  L4832-L4841) joins `mr1` to the first group, so 66 symbols make 17
  groups and 16 separators, 69 + 16 = 85. This matches E56 "Review r1
  fold" I-1 ("85 for 69") and TRACE L4469. The row gloss "(69, not 85)"
  is right; the row asserts `counted(69)`.
- **M-4: resolved** at L7814-L7820, but see M-3 below.
- **M-5: resolved.** Both FOLLOWUPS entries name their spec line and
  "a build batch", "build pending".
- **M-6: resolved.** Both name forms are quoted and match `sibling.rs`
  L905 (`"{} at {}"`, paths joined ", ") and L927 (`"{} (the {} value
  {k})"`). The reason now says "can carry". See N-2 and N-6.
- **N-1 to N-7: resolved.** "("symbol" when <m> is 1)" (L8199) matches
  `error.rs` L1850-L1854; "whitespace and hyphens" matches
  `strip_separators` (`codex32.rs` L48-L54: `is_whitespace() || '-'`);
  `refused_length` L200-L224 and `KitCase` L2600-L2653 are exact; the
  E56 "Review r1 fold" cites are qualified with "Spec PR 55 build";
  the three ragged blocks are reflowed and "build readings of PR 55,
  item 4" is whole (L10808-L10809); `mr1-` is covered (L8205-L8207,
  L6314-L6318, test at L6374-L6377, matching `card_value_strings`'
  keep-separators branch and `TooFewSymbols(0)`); §5c says an md1's kit
  has none (L10778-L10779).

## What else was verified and holds

- Item 6 attribution: "owner ruling, Brian, decision card, 2026-10-06
  05:39, "Keep 1"" at L15210 and L6338-L6339; it is not labelled
  *default* anywhere it now appears. §7's "which is the owner's to
  choose" clause is gone; no other spec text names exit 2 as open for
  these six values except the PR 55 entry, which the erratum covers
  (L5971-L5973 and L6089-L6091, both landing on the named text). The
  guard row `jf6_r6_9_malformed_hot_family_values_exit_one` exists
  (`jf6_items.rs` L3496) and asserts exit 1 for all six.
- Every line cite in the entry lands: L3790-L3794, L5971-L5973, L6004,
  L6023-L6024, L6089-L6091, L7808, L7814-L7820, L8130/L8140/L8148/L8168,
  L8168-L8207, L8213-L8238, L8666-L8675, L8686, L8694-L8701, L10778,
  L10800-L10812, L15209-L15216.
- Build cites: `with_card` L2814-L2865, `kit_vectors` L2999,
  `KitCard::card_length` L674, `heir_modes` L645, `mk_encode` L668,
  `read_card_any_network` L247-L256, `every_kit_move` L1175-L1188.
  "errata E53, journeys J5 N-4" matches the build's own comment
  (`sibling.rs` L882-L884) and E53's "two md1 siblings of one policy id
  on other paths are named "… at PATH"" (errata L8943) and Nit 11.
- FOLLOWUPS: the two edits sit on master's text, change only Owning
  phase and Status, and are correct.
- Style: every added line is at most 74 characters (counted as
  characters); no added line starts with a list marker; no gendered
  pronoun; double quotes and backticks balance in each edited block
  (the §4 lead, §3 `repair`, §7 and the entry each gain an even count);
  every new *default* gives a reason. The word diff loses no substance:
  the deletions are re-wraps, the superseded "86", "spaces", "not yet",
  the old line cites, "Reviews: pending" and the §7 exit-2 clause; the
  dropped "or "… in <k> chunks", `create.rs`" from the L8133 reason is
  history only.

## Minor

**M-1. FOLLOWUPS still reads "OWNER CHOICE R6-9, pending Brian"**
(`design/FOLLOWUPS.md` L829, the "Minors batch A" bullet; L831 also
says "R6-9 stays at exit 1 by default"). The fold edits FOLLOWUPS but
leaves the tracker saying the ruling is pending, which E56 "Spec PR 55
build"'s A+B fold N-3 had already flagged as a docs item. Fix: append
to L829 "; ruled 2026-10-06 05:39 UTC, Brian, decision card, "Keep 1":
exit 1 (spec §7 *Input and output*, build readings of PR 55, item 6)",
and at L831 change "by default" to "(owner ruling, item 6)". Note for
the build thread: errata E56 choice 39 still ends "Brian decides; if
exit 2 wins, …" (errata L11023-L11025) and "Spec-thread items: … the
exit-code list (choice 39) if exit 2 is chosen" (L11042-L11043); both
want a one-line "ruled: Keep 1" there.

**M-2. The erratum leaves item (1)'s own "*default*" standing**
(L5965-L5966). The PR 55 entry's item (1) still says "exit 1, by
default, … (*default*, as built, E56 choice 39: …". Item 6's erratum
names only "The owner may choose exit 2 instead" (L5971-L5973) and the
Build impact branch (L6089-L6091). A reader of item (1) sees a default
that is now a ruling. Fix: in item 6's erratum, after "(L5971 to
L5973) is settled", add "and its "by default" and *default* (L5965 to
L5966) read as the owner's ruling".

**M-3. The new `repair` default is not marked "not yet built"**
(L7814-L7820; entry L6301-L6305). "Its refusals of a string over 93
symbols or under 13 after `mr1` gain the tails …; in `repair` itself
the over-93 tail keeps "`mr repair` cannot correct it" (*default*: one
text in every verb, …)" carries no build state. At `ca8a7c42`
`repair.rs` L23-L38 adds a tail only for `Uncorrectable`, so neither
tail exists in `repair`. Every other item 5 (a) default says "not yet
built" (L6313, L8190, L8201), and the fold's own I-1 fix was about
markers that disagree with the build. Fix: "(*default*, not yet built:
one text in every verb, …)" at L7818 and the same at L6303.

## Nit

**N-1.** The case-3 reason says only "the creator's executor-only-plate
lines (§5c) … are absent" (L8229-L8231, L6381-L6384). With no seats
returned, §1a's note on those lines (`executor_plates_note`,
`kits.rs` L2388) is absent too. Add "and §1a's note on them".

**N-2.** The two md1 name forms are given as alternatives ("… at
<path>…" for each on other origin paths, "… (the <flag> value <k>)"
for each on the same paths, L10803-L10807, L6278-L6281). The build
applies them in turn (`sibling.rs` L896-L929): with three md1s of one
name, two on one path list and one on another, the two get "md1 <prefix>
at <path> (the <flag> value <k>)". Add "(both, in that order, when
both apply)".

**N-3.** L6318 "E56 "Review r2 fold"'s re-check M-2" is ambiguous: E56
has two "Review r2 fold" headings (the Importants' and the PR 55
build's, errata L10508 and L11272), the r230 N-4 case for r1. Write
"E56 "Spec PR 55 build", "Review r2 fold"'s re-check M-2". L6374
(unchanged) has the same form; fix both or neither.

**N-4. Ragged reflow at the §4 lead's marker** (L8686-L8690): L8687 is
60 characters and L8689 is 58, against 65-74 around, and neither is
forced ("fix-list" fits on L8687, "which" on L8689). Reflow L8686-L8694
to 74. The other short changed lines (L6225, L6254, L6259, L6282,
L6319-L6320, L6352, L6364-L6365, L6381, L6391, L8176, L8217, L8225)
each precede a long code span or a quoted heading kept whole.

**N-5.** Manual clause, L6398-L6399: "any note there that exit 2 is
still open goes (bg002h/mnemonic-toolkit, …)" reads as unfinished; the
parenthetical now hangs off "goes". Write "is to be removed". The
ruling's "05:39" gives no zone; the ruling came 12 minutes after the
`ca8a7c42` merge (22:27 -0700), so "05:39 UTC" (L6225, L6339, L15210),
as the spec's other rulings give it (e.g. "2026-10-02 05:35 UTC").

**N-6.** "errata E53, journeys J5 N-4" (L6280, L10805) sits beside
"journeys r6 J5 N2" in the same sentence. E53 is the round 3 fix list,
so write "journeys r3 J5 N-4" to tell the two J5s apart.

## Not findings

- The row `jf6_s55_i1_units_counts_the_oh_cards_characters_only`'s own
  comment (`jf6_items.rs` L4967-L4968) still says "said 86 for 69":
  that is reviewer B's grouping from `mr1z`, while the row's `grouped`
  gives 85, which errata and TRACE record. A build-side comment, not
  the spec's; the build thread may correct it.
- "(L15209 to L15216)" starts one line before "exits 1 (owner ruling"
  (L15210); L15209 holds "none is on the closed list, so each", the
  clause the ruling settles. Fine.
- The toolkit manual `45-mr.md` was not checked (not checked out).
