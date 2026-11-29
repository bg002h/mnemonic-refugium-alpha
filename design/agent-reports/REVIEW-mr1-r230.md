# REVIEW-mr1-r230 — build readings of PR 55 (a67f955b)

Scope: `git diff a63892cc a67f955b -- design/SPEC_refugium_mr1.md`
(+221/-14): the new §4 entry "Build readings of PR 55" (L6216-L6349)
and the body edits in §3 `repair` (L7752-L7761), §3 *Card length*
(L8100-L8166), §4 *Missing and misplaced keys* (L8592-L8629) and §5c
*Moves, re-mints and labels* (L10722-L10742). Build checked: PR 57,
head `91e9cc6` (merged to master at `ca8a7c42`). Line numbers are the
spec at `a67f955b` unless a file is named.

Tally: 0 / 1 / 6 / 7

## What was verified and holds

- Commits: RED/GREEN `016c685`/`6d20290`, `75c9730`/`7bcd1e5`,
  `a4e761a`/`76df2b4` are all ancestors of `91e9cc6`. PR 57's head ref is
  `claude/project-thread-o0042a` at `91e9cc6`.
- Item 1: `mr-cli/src/common.rs` `refused_length` (L208-L224) counts
  `codex32::strip_separators(s).chars().count()`. The three rows exist at
  `mr-cli/tests/jf6_items.rs` L4849, L4877 and L4966. The FOLLOWUPS slugs
  and E56 "Spec PR 55 build" / "Review r1 fold" I-1 match.
- Item 2: `mr-codec/src/seating.rs` `round_lead_text` L1657-L1714. The
  key is named once at L1688 and "is"/"are" is chosen at L1711. Row
  `mr-codec/tests/jf6_items.rs` L545 asserts exactly "plate 1 is round
  1's, and this card's seats @0 and @1 are at round 0: …".
- Item 3: only `RoundNote`s enter the lead (L1682-L1693). The row at
  `mr-cli/tests/jf6_items.rs` L4936 asserts "plate 1 and plate 3 are
  round 0's, …" beside "carries seat @0's fingerprint". This matches E56
  "Spec PR 55 build", item 4's build reading.
- Item 4: `mr-cli/src/create/sibling.rs` `every_kit_move` L1175-L1188
  prints `mark the old md1 card "old {name}"`. Rows `jf6_items.rs` L3966
  and `jf5_items.rs` L980 exist. E56 "Nits batch B" (J5 N2, choice 47)
  and the A+B fold's N-2 say the same.
- 5a facts: `codex32.rs` L78-L83 refuses `TooManySymbols` and then
  `TooFewSymbols` before any checksum. `error.rs` L1840-L1856 holds both
  texts. `repair_card` reaches the same `parse`, so both refusals happen
  in `repair` too. A 96-character string plus one character gives "94
  symbols after mr1", and <N> = <m> + 3 holds because both counts strip
  the separators. A concatenation of two strings is caught earlier by
  `InvalidCharacter('1')`, so the "a character added" reading is sound.
- 5b facts: `KitCase` has no heir modes and no length. `KitCard` has
  `heir_modes`, `card_length` (`kits.rs` L674) and `mk_encode`.
  `digest_line` (`kits.rs` L2474) ends both forms with the length.
  `carol=helper` as `executor:carol` for `bob=heir:H` is valid under §5c:
  the executor must be a helper of the same run (L10585-L10588), and
  `--heir-card` refuses only an executor that names no helper role
  (L10671-L10680). Arithmetic: 60×96+43 = 5,803, and 3+93 = 96 is the
  longest single string.
- Every line cited inside the entry lands on the named text: L3790-L3794
  (the PR 31/32 every-kit clause), L6004 (the item (3) wording), L6023-
  L6024 (the item (4) wording), L7755-L7756, L8111-L8142, L8148-L8166,
  L8594-L8603, L8622-L8629 and L10727-L10737. E56's own spec cites
  (L8356, L6024, L9944) are correct for the trees they were written
  against (`e0f7b16`, `2a3ba11`).
- Style: every added line is at most 74 characters (counted as
  characters, not bytes). No added line starts with a list marker, and no
  gendered pronoun is added. Quotes and backticks balance in each edited
  block. Every new *default* gives a reason. The word diff loses no text:
  the only deletions are re-wrapped words that come back unchanged.

## Important

**I-1. The stale "not yet built" markers now contradict the "as built"
claims beside them** (L7757, L8071, L8081, L8089, L8108, L8615). The fold
marks items 1-4 "as built", but it leaves "not yet built" on texts that
PR 55's build shipped. All of the following are in `91e9cc6`, and already
in `a63892cc`:
- the `create`/`upgrade` line "card length: <n> characters, `mr1`
  included, …" (`create.rs` L2888, `kits::card_length_words`);
- the runs form;
- the digest line's "; card length: " ending (`kits.rs` `digest_line`);
- the checksum pointer naming `mr upgrade` (`common.rs`
  `KIT_LENGTH_POINTER`, L229);
- `repair`'s uncorrectable tail (`repair.rs` L23-L38);
- §4's round lead (`round_lead_text`).

The contradictions are visible to a reader. At L7756-L7757,
"(build readings of PR 55, item 1)" is followed at once by "(*default*,
not yet built, …)". At L8108, "(*default*, not yet built, review r225
I-1 …)" introduces the "count as typed, separators not counted" clause,
and the next sentence calls the same count "as built". At L8615 the lead
is "not yet built", and seven lines later, at L8622-L8624, its two
refinements are "as built".

Fix: change each of the six markers to "as built, errata E56 "Spec PR 55
build"" and keep their review cites. At L7756-L7757, merge the two
parentheticals: "(*default*, as built, errata E56 "Spec PR 55 build",
review r223 N-5, r224 N-3, r225 I-1; separators not counted, build
readings of PR 55, item 1: …)". Add one sentence to the entry saying
that the PR 55 entry's "not yet built" defaults are built at `91e9cc6`
and are flipped in the body. If the convention is to leave markers until
a separate flip fold, say so in the entry instead. Without either, the
same paragraph says a thing is built and not built.

## Minor

**M-1. 5b's executor case pins a creator kit without the §5c
executor-only-plate lines, and cases 1 and 2 give no card modes**
(L8152-L8160; entry L6298-L6309).

In case 3 the creator holds seeds A and B, bob in executor mode holds no
mk1 plate (`kits.rs` `mk1_seats` L2375-L2378), and carol holds every
plate. So carol's kit holds the only mk1 plate of seats @0 and @1. §5c
(L10583-L10594) then requires the creator's lines "executor carol's kit
holds the only mk1 plate of seat @<i>: … `<mk encode line>` …".
`executor_only_plates` (`kits.rs` L2412ff) skips any seat with no
`KitCard::mk_encode` entry, and `KitCase` has no such input. The vector
would therefore show a creator kit with neither those lines nor §1a's
note.

Cases 1 and 2 are also unspecified. With `heir_modes` `None` (the
library default), bob is open. Under `create`'s default bob would be
sealed. A port cannot tell which the vector means.

Fix: say that cases 1 and 2 set no card modes, so every heir is open as
in the other kit vectors. For case 3, either have `KitCase` also give
each seat's `mk encode` line, for example "`mk encode <seat @0>`" as a
placeholder, so the creator's lines appear, or say that the case gives
none and the creator's executor-only-plate lines are absent, as is the
library's default. Name both inputs in Build impact (5)(b).

**M-2. Build impact (5)(b) misstates the mechanics** (L6336-L6343).
- `card_length_words` (`kits.rs` L2501, not `corpus_m10a.rs`, which the
  bare "(L2501)" after `with_card` suggests) takes strings, not lengths.
  `with_card` has to build placeholder strings of those lengths, or the
  build needs a lengths form of the function.
- "checked with `diff -r` to add that file alone" cannot hold. Each kit
  vector is listed in `tests/vectors/manifest.json` with its
  `trace_rows` (`manifest.json` L2810 for `m10a_kit_vec_roles_basic`),
  and `kit_vector` takes a TRACE row. A new vector therefore changes
  `manifest.json` and needs a TRACE row.

Fix: "(`kits.rs` L2501), over placeholder strings of the case's lengths
(or a lengths form of it)", and "… adds that file and its
`manifest.json` entry, with a TRACE row `m10a_kit_vec_card_length`".

**M-3. "86 for 69" disagrees with E56 and TRACE** (L6232-L6235, L6239;
body L8117-L8118). E56 "Review r1 fold" I-1 (errata L11233) and TRACE
L4469 say "85 for 69". The cited row groups "in groups of 4 after its
`mr1`, as engraved" (`grouped`, `jf6_items.rs` L4832-L4841). That
grouping gives 66/4 → 17 groups, 16 separators, 85, and the row asserts
only 69. The figure 86 is reviewer B's own grouping, which started the
groups at `mr1z`. Fix: write "85 for a 69-character string typed in
groups of 4 after `mr1`", or "85 or 86, as the groups fall". Drop the
row's "(86 for 69)" gloss, or give it as "(69, not 85)".

**M-4. §3 `repair` does not mention its two new tails** (L7747-L7761
against L8120-L8121). §3 *Card length* says the over-93 and under-13
refusals gain their tails "in every verb that reads a card and in
`repair`". The `repair` paragraph, which a reader of that verb reads,
names only the uncorrectable tail. Inside `repair`, the over-93 tail also
says "`mr repair` cannot correct it" of itself. The library's
`Uncorrectable` text sets a precedent for that, but the spec should own
it. Fix: after L7761's parenthetical, add "Its refusals of a string over
93 symbols or under 13 after `mr1` gain the tails §3 *Card length* gives
(build readings of PR 55, item 5 (a))".

**M-5. The FOLLOWUPS entries are not moved on this branch.**
`design/FOLLOWUPS.md` at `a67f955b` (L836, L845) still reads
`mr-over-93-refusal-names-no-count`: "needs a spec line first", owning
phase "the spec thread", and `mr-card-length-in-codec-vectors`: owning
phase "none". Fix: add a Status note to each, "spec line: build readings
of PR 55, item 5 (a)" or "item 5 (b)", "(spec PR <n>); build pending",
and change the owning phase to "a build batch".

**M-6. The md1 name forms in item 4 are unspecified, and the reason
overstates the apostrophes** (L6266-L6270, L10729-L10736).
"<name> the md1's name as the run's other lines give it ("md1
<prefix>", with its paths, or its place among its flag's values, …)"
never gives the exact forms the build prints: "md1 <prefix> at <path>[,
<path>…]" (`sibling.rs` L900-L906) and "… (the <flag> value <k>)"
(L927). No other spec line states them; L11969 and L17055 use only "md1
<prefix>".

The reason "its name carries the apostrophes of its origin paths" is
also true only when the paths were appended. A lone md1 is "md1
a235ee75", with no apostrophe.

Fix: quote both forms, citing errata E53 (J5 N-4) and E56 choice 47.
Reword the reason to "its name can carry the apostrophes of its origin
paths".

## Nit

**N-1.** At L8133-L8134 the quote "the string has <m> symbols after mr1;
it needs at least …" differs from the build, which says "symbol" when
<m> is 1 (`error.rs` L1852-L1854). Add "("symbol" when <m> is 1)".

**N-2.** The spec says "(spaces and hyphens)" at L8113 and L6230, but
`strip_separators` drops any whitespace (tabs and newlines too) and `-`
(`codex32.rs` L48-L54). Write "(whitespace and hyphens)", or keep
"spaces" and add "and other whitespace".

**N-3.** Off-by-one cites. `refused_length` is "L199 to L224" in the
entry, but L199 is blank; the doc comment starts at L200 and the
signature at L208. `KitCase` is "L2600 to L2654", but it ends at L2653.

**N-4.** E56 has two "Review r1 fold" headings: the Importants fold at
L10401 and the PR 55 build's at L11225. Item 1's "E56 "Review r1 fold",
I-1" and item 2's "C M-1" should read "E56 "Spec PR 55 build", "Review
r1 fold"", as FOLLOWUPS L832 does.

**N-5. Ragged reflows.**
- L7755-L7761 runs at 62-65 characters against 70-74 around it. Reflow
  to 74 without splitting a code span; the tool split `` `mr create` ``
  when tried, so hand-wrap it.
- L8594-L8604 is the same at 61-67. Reflow and keep `<keys>` and
  `"@<i>"` whole.
- L10727-L10737 splits "build readings of PR / 55, item 4" across lines
  L10733-L10734. A 74-column reflow keeps it whole:
  ```
    journeys r6 J5 N2, build readings of PR 55, item 4: an md1 card has no
    set id and its kit no set-id or digest lines to mark, so the card itself
  ```
  The block reflowed from L10725 is 17 lines, one fewer.

**N-6.** A value of `mr1-` is not "a lone `mr1`" to the lone check, which
uses `trim`. After E56's r2 re-check M-2 it reaches `TooFewSymbols(0)`,
so under 5a it takes the new tail with <N> = 3. That is a reasonable
result, but say so ("`mr1` with separators only takes this tail") and
add it to Build impact (5)(a)'s tests next to the lone `mr1` row.

**N-7.** §5c L10704-L10712 still says "At every kit … the set id and
digest lines (§3) change with the card … the old ones are kept, marked
'old set <set id>'". The md1 exception follows only at L10727. Add
"(an md1's kit has none; its card is marked, below)".

## Not findings

- Item 3's wording "(a note of another kind beside it keeps no seat out,
  and names no key in <keys>)" matches the build exactly.
- "md1 <prefix>" in double quotes nested inside the printed text's
  double quotes is verbatim from the build, and E55 R5-15 (b) chose it.
- 5a's under-13 step, "check that the whole string was given", does not
  overlap `GroupsSplit`, which catches the multi-argument case first.
  The tail is left for a cut single argument or chunk.
- Toolkit manual `45-mr.md` was not checked (not checked out), as the
  entry itself says.
