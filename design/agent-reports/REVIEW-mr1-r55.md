# REVIEW-mr1-r55: adversarial review of the E44 fold (uncommitted)

Scope: `git diff` of `design/SPEC_refugium_mr1.md` (status entry "Build
errata E44 fold", §5c hot/cold guardrail, one hot device on several sets,
floor, `--compromised`, `--first-hot-child`, floor-skip print, "When the
16 indexes run out", §7a step (0)); fold report
`design/agent-reports/FOLD-e44.md`; erratum E44 (scratchpad
`errata.md` L1961); build `origin/claude/project-thread-o0042a`
(`crates/mr-codec/src/error.rs`, `history.rs`, `kits.rs`,
`design/FOLLOWUPS.md` `mr-spec-errata-e44`, `mr-m13a-history-wiring`).

**Totals: 0 Critical / 2 Important / 7 Minor / 4 Nit.**

## What checks out

- Every E44 bullet has a place in the fold: default texts, the
  other-parent `--retire-child` print, disproof over `--compromised`,
  skip-print precedence, both `--hot-on` hint conditions (hot seats,
  review M10b m-1), the "its hot device" print, the three reverse
  routes, the COMPROMISED label, and the kit notes.
- The quoted texts match `error.rs`/`history.rs`, character for
  character where they are quoted: `HotChildExhaustedAll` ("no free
  hot child of seed <L> at <len> words: indexes 0 … 15 are used by
  earlier or retired children of either length: give another cold seed
  as parent"), `FirstHotChildContradicted` ("… attests that seed <L>
  never issued a hot child, but <by>: drop `--first-hot-child <L>`";
  <by> is "set <id>'s child entry names …" or "`--retire-child …` names
  one"), the other-parent print (`check_history_flags`), and the
  reverse letter-only print with `"its hot device"` (`cross_card_guard`).
- The build rules match the prose. `ChildRef::parse` refuses a
  lowercase letter, an index ≥ 16, a leading zero and a wrong length.
  `floors` leaves disproved cards out of both floors and out of
  `retired`, and `hot_on_hints` has the stated conditions. `skip_print`
  takes the first non-disproved card at the floor, then the first
  `--retire-child` flag. `search_above` returns `HotChildExhaustedAll`
  only when floor = 15.
- The Build impact items (1)–(8) are accurate. The separator-audit
  fixtures exist in `tests/m9_guard.rs` (L4421–4490). `child_on_cold_seat`
  (hot.rs L521), `HistoryCard::from_card`, `KitCard.history_notes`
  (placed after the parent-fingerprint line, kits.rs L1374) and the
  FOLLOWUPS "supply the loss date" item all exist.
- No owner ruling is contradicted. Q25 (6) "retires each such child"
  concerns the given parent's children, and a disproved card holds
  none of them. The own-card question is asked only of unconfirmed
  cards, so r30 N-3's "owner's own" never outranked disproof. The
  synopsis (§7 L7564) nests `--hot-on` inside `--hot @j`, so the
  new-card hot-seat condition only drops a hint whose advice would be
  refused, as status (e) says. The kit-note placement is compatible
  with r51 M-2 (§7 L8103), because unordered lines precede the ordered
  run.

## Important

**I-1. The `--hot-on` hint's subject no longer matches the build (§5c,
the floor-skip paragraph).** The fold puts the precedence sentence
between the skip print and "When that set's child is the one at the
history floor …". So "that set" now reads as *the card the skip print
names*, the first card at the floor. The build does not tie the hint to
that card. `hot_on_hints` prints one hint for **each** history-input card
that has a hot seat, whose child is at the history floor, and that meets
the other conditions. The skip print uses the floor, which unconfirmed
non-own cards raise. Counter-example: an unconfirmed non-own card X at
index 5 and a confirmed card Y at index 3 with a hot seat. The skip print
names X. The build prints "pass `--hot-on Y`", and `--hot-on Y` is
accepted, because X is no history input (§5c: an unconfirmed card
"blocks no `--hot-on`"). Read literally, the spec prints no hint.
The same applies when two cards share the child at the history floor:
the build prints two hints, but the spec's "that set" is singular.
Suggested replacement for the sentence starting "When that set's child
is the one at the history floor":

> For each card that is a history input and whose child is the one at
> the history floor, when no **retired** child (named by
> `--retire-child`, or the child of a card given with `--compromised`)
> sits at or above its index (r29 I-2, r30 N-1), it also prints "to
> keep set <id>'s live hot device on this set, pass `--hot-on <id>`",
> whether or not the skip print names that set. The hint is printed only
> when the new card has a hot seat and that card has one, and no other
> history input names a different child (the other length) at that
> index, since `--hot-on` of either is then refused as sharing the
> index (*default*, E44).

**I-2. The §7a step (0) sentence invents an unspecified `create` output
and clashes with "At once".** The added sentence is "No card carries the
device's name or the loss date, so `mr` fills this text only from what
the owner gives `create`". Before the fold, the spec had the **owner**
write the label "at once" (step (0)). No spec text has any verb print
the label. E44 says only that the library has a text function
(`history::compromised_label`) and does not know the date. The build's
plan to have `create` supply the date is an M13a wiring note
(FOLLOWUPS `mr-m13a-history-wiring`), not spec behaviour. As folded,
the sentence implies that some `create` asks for a loss date and prints
the label. It does not say which run does this (step (3)'s replacement
comes after the sweep, not "at once") or where the label is printed. It
also reads as if the owner cannot label the card without running `mr`.
Suggested replacement:

> No card carries the device's name or the loss date, so wherever `mr`
> prints this text it takes both from the owner (*default*, E44); the
> owner writes the label at once, with or without `mr`;

Make the matching change to status (g), "the COMPROMISED label and kit
history notes are text the owner's inputs fill". Change it to "the
COMPROMISED label's device name and loss date come from the owner,
since no card carries them". Build impact (7) can stay as it is.

## Minor

**M-1. The disproof example names the wrong letter (§5c `--compromised`,
status (c)).** "as when its hot seat's letter is not the given parent's
child letter at that length and index". Disproof by letter compares the
**child letter the entry carries** (§3), for any card, including a
cheap-wallet-only card with no hot seat (`confirm`:
`child.letter() != entry.child.child_letter`). The case the paragraph
has just raised is that of a card whose lost child fills no hot seat.
Suggested: "as when the child letter its entry carries is not the
letter of the child the given parent derives at that length and index".

**M-2. The fold does not say what disproof leaves in place.** The
paragraph lists four effects of `--compromised` (history input, retires
its child, "cannot be named by `--hot-on`", suppresses the hint). The
new sentence removes the first two for a disproved card, and a reader may
think it removes the third as well. In the build, `HotOnCompromised` is
checked before confirmation, so `--hot-on` of the card is still refused
as compromised. `creator_notes` also still writes "set <id> is
compromised: never pass `--hot-on <id>`" for every `--compromised`
card. Append to the Disproof sentence: "; `--hot-on` naming it is still
refused as compromised, and its "never pass `--hot-on`" kit note is
still written".

**M-3. The reverse-order undecided case is worded as fingerprint-only,
and "a plate" is not always undecided (§5c hot/cold guardrail).** After
the new sentence "A mismatch any of these routes decides prints
nothing", the next sentence still begins "When no fingerprint is
available". But the `--sibling-keys` route now decides with no
fingerprint. The parenthesis "(a plate, or no key on either side)" is
also inexact. `cross_card_guard` decides a plate seat whose fingerprint
this card records, whenever the other card's TLV gives the child's
fingerprint. Suggested: "When no route decides (no fingerprint on one
side, and no seed for this seat or no `--sibling-keys` xpub at that
card's hot seat) and only the letter matches, it prints …".

**M-4. The forward order still reads `--sibling-keys` as a fingerprint
source (§5c L5797–5799).** The forward text is "by master fingerprint
(from that card's Fingerprints TLV or `--sibling-keys`)". The fold now
says, three sentences later, that "`--sibling-keys` gives xpubs, not a
master fingerprint". In the build, `seat_holds` does the forward
`--sibling-keys` check as an xpub comparison at the seat's origin path.
E44 names only the reverse order, so this is an adjacent consistency fix
and is optional. Suggested: "by master fingerprint (from that card's
Fingerprints TLV) or by its `--sibling-keys` xpub at that seat, compared
with the hot child derived at that seat's path, or, with `--seeds`, as
the same seed". If this is not folded, record it as a follow-up.

**M-5. The §7 `create` summary does not mention the disproof exception
(L7945–7950).** It still reads "`--compromised <set-id>` … declares it
compromised (§7a): it counts as history, retires its child …". Add
"(unless parent confirmation disproves its child entry, §5c)" after
"retires its child".

**M-6. The status entry's list of checked rulings is narrower than the
precedent and than the check itself.** It lists "the status block, the
§9 rulings, Q25's ruling paragraph with its items (2) to (7)". The
precedent entry (L1992–1994) lists "the status block, the §9 rulings,
Q11 with "Also suggest it", Q25, C1, I1, E28 §1, "Require a flag", E32
"Refuse"". The Q25 consequences list (L9750 on) begins at item (1),
one floor per parent across both lengths. This fold's floor-15 text
rests on that item, so leaving it out reads as if it were not checked.
Suggested: "(the status block, the §9 rulings, Q11 with "Also suggest
it", Q25 with its consequences (1) to (7), C1, I1, E28 §1, "Require a
flag", E32 "Refuse")".

**M-7. "When several inputs sit at the floor" is ambiguous (§5c
skip-print sentence).** In §5c, "input" usually means "history input".
But the floor, and the skip print's card, include unconfirmed cards
that are no history input (`skip_print` takes any non-disproved card).
Suggested: "When several given cards or `--retire-child` flags name the
floor's index, the print names the first such card in the order given
(in the compromised form when it is given with `--compromised`), else
the first such `--retire-child` (*default*, E44)."

## Nit

**N-1. Write the texts in full instead of using an ellipsis plus a
description.** For the other-parent print, replace "… names a child of
seed <M>, …", its leading words naming that `--retire-child`" with
"`--retire-child <M>/<len>/<i>` names a child of seed <M>, not of seed
<L>, the hot child's parent: it changes nothing in this search". For
the contradiction refusal, write "`--first-hot-child <L>` attests that
seed <L> never issued a hot child, but <by>: drop `--first-hot-child
<L>`", with <by> "set <id>'s child entry names <L>/<len>/<i>" or
"`--retire-child <L>/<len>/<i>` names one". Optionally write out
`HotOnRetiredCompromised` beside its model text too ("set <id>'s hot
child <len>/<i> is at or below the hot child <len′>/<i′> of compromised
set <id′>: if set <id>'s hot device was ever lost or stolen, this is
the thief's key"), since it guards the same funds-safety case.

**N-2. Two phrases are hard to parse on first reading.** In §5c, "a card
whose child entry parent confirmation (below) disproves" should become
"a card whose child entry is disproved by parent confirmation (below)".
In status (c), "a card parent confirmation disproves cannot hold" should
become "a card whose child entry parent confirmation disproves cannot
hold".

**N-3. The edits leave uneven line wrapping.** Lines of 19–39 columns
remain at "E44). `--hot-cold-seed`", "other form; this refusal's text
and", "(*default*, E44)." (twice), "E44). When that", "also prints
"to", "what tells every later", and the short line
"\"seed <K> has the letter of set <id>'s". Reflow each edited paragraph
to about 72–76 columns. No line exceeds 80 columns.

**N-4. `--retire-child` syntax.** Replace "the letter A … P" with "a
capital letter A … P", since `ChildRef::parse` refuses "a/24/1".
