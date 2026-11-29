# REVIEW-mr1-r56: scoped re-review of the E44 fold with the r55 fold

Scope: the uncommitted `git diff` of `design/SPEC_refugium_mr1.md` (the
status entry "Build errata E44 fold, reviewed at r55", §5c hot/cold
guardrail both orders, one hot device on several sets, floor,
`--compromised`, `--first-hot-child`, floor-skip print and `--hot-on`
hint, "When the 16 indexes run out", §7 `create` summary, §7a step
(0)). Also read: `design/agent-reports/REVIEW-mr1-r55.md`,
`design/agent-reports/FOLD-e44.md` ("r55 fold"), and the build at
`origin/claude/project-thread-o0042a` (`crates/mr-codec/src/history.rs`:
`ChildRef::parse`, `confirm`, `floors`, `check_history_flags`,
`skip_print`, `hot_on_hints`, `plan_hot_child`, `hot_on_plan`,
`seat_holds`, `cross_card_guard`, `compromised_label`, `creator_notes`;
`error.rs`; `hot.rs` `child_on_cold_seat`; `design/FOLLOWUPS.md`
`mr-spec-errata-e44`, `mr-m13a-history-wiring`; E44 in
`design/SPEC_ERRATA_mr_v0_1.md`).

**Totals: 0 Critical / 1 Important / 6 Minor / 5 Nit.**

## What checks out

- **All 13 r55 findings are folded**, as FOLD-e44.md's "r55 fold"
  says: I-1 (hint for each qualifying history-input card, "whether or
  not the skip print names that set"), I-2 (§7a and status (g)), M-1
  (the child letter the entry carries, as `confirm` compares it), M-2
  (`HotOnCompromised` is checked before `confirm` in `hot_on_plan`;
  `creator_notes` writes "never pass `--hot-on`" for every
  `--compromised` id), M-3, M-4, M-5, M-6, M-7 (with "not disproved",
  which is right: `skip_print` filters `standing != Disproved`), N-1 to
  N-4. Remarks on M-5 and M-7 as folded are below (M-5, M-6 here).
- **Quoted texts match the build character for character**:
  `HotChildExhaustedAll`, `FirstHotChildContradicted` with both <by>
  forms (`plan_hot_child`), the other-parent `--retire-child` print
  (`check_history_flags`), `HotOnRetiredCompromised`, `HotOnCompromised`,
  the reverse letter-only print with "its hot device"
  (`cross_card_guard`), the forward letter-only print, and the §7a label
  (`compromised_label`).
- **`ChildRef::parse`**: capital A … P only, 12|24, one or two digits,
  below 16, no leading zero. The spec's "a capital letter A … P and i
  one of 0 … 15 with no leading zero" is exact.
- **Disproof over `--compromised`** (`floors`): a disproved card sets
  no floor, is no history input, is not pushed to `retired`, and is
  skipped by `skip_print`; `hot_on_hints` needs `history_input`. The
  §5c sentence and status (c) match.
- **The hint** (`hot_on_hints`): history input, hot seat on both cards,
  index = history floor, no retired child at or above, no other
  history-input card at that index with a different `ChildRef` (only
  the length can differ, since a non-disproved entry at L/len/i carries
  the derived letter), new card with a hot seat. The extra
  `!c.compromised` is implied by the retired condition (a
  non-disproved compromised card retires its own child). Spec matches.
- **Forward `--sibling-keys` route (r55 M-4)**: `seat_holds` compares
  the Fingerprints TLV, else derives the hot child at the given card's
  seat origin path and compares public key and chain code with the
  `--sibling-keys` xpub. "compared with the hot child derived at that
  seat's path" is exact, and it is a derivation in Q25 (7)'s sense
  ("whenever a fingerprint or derivation shows the match"), so the
  scope widening contradicts no ruling.
- **Owner rulings**: no contradiction with the status block, §9, Q25
  (1)–(7) (verified: the consequences list ending at L9815 runs (1) to
  (7)), C1, I1, "Require a flag" or E32 "Refuse". Q25 (6)'s "retires
  each such child" concerns the given parent's children, which a
  disproved card cannot hold.
- **Build impact (1)–(8)** are accurate, except for the reverse-order
  claim in (6) (I-1 below).
- **Wrapping**: no added line exceeds 80 columns; the only short
  non-final added line is noted in N-5.

## Important

**I-1. "A mismatch any of these routes decides prints nothing" is not
the build's behaviour for the parent-derivation route (§5c L5833–5838,
status (f) L2214–2217, Build impact (6)).** The reverse order lists
three routes: the TLV fingerprint, the `--sibling-keys` key comparison,
and "with the parent given, by derivation". The third is M10a's
`child_on_cold_seat`, which only **refuses a match** (it compares each
cold seat with the 32 conventional children of every given seed); it
reports no mismatch. `cross_card_guard` is not given the parent: its
`is_child` is decided only by `(seat_fp, child_fp)` or by
`(seed, child_xpub)`. So with the parent L in `--seeds`, a given card
that has no Fingerprints TLV and no `--sibling-keys`, and a cold seat
of this card whose letter is that card's child letter (a different
seed that happens to share the letter), derivation from L decides a
mismatch, yet the build prints "seed <K> has the letter of set <id>'s
hot child …". The spec now says it prints nothing, and Build impact
(6) says the routes "match the build default". The extra print is a
caution, not a funds risk, but the sentence is new in this fold and
the claim of a match is wrong. The parenthetical "(no fingerprint on
one side, …)" hides the gap, since the parent gives the child's
fingerprint by derivation. Suggested replacement for "A mismatch any
of these routes decides prints nothing. When no route decides (no
fingerprint on one side, and no seed for this seat or no
`--sibling-keys` xpub at that card's hot seat) and only the letter
matches, it prints":

> A mismatch the Fingerprints TLV or `--sibling-keys` route decides
> prints nothing; derivation from the parent refuses a match but
> silences no print (*default*, E44). When neither of those two routes
> decides (no fingerprint on one side, and no seed for this seat or no
> `--sibling-keys` xpub at that card's hot seat) and only the letter
> matches, it prints

In status (f), replace "a decided mismatch prints nothing" with "a
mismatch the TLV or `--sibling-keys` route decides prints nothing
(derivation from the parent refuses a match only)". Build impact (6)
can then stay. If the spec thread prefers the stricter reading, keep
the sentence and instead record a build follow-up (pass the
`--hot-child` parent to `cross_card_guard` and derive the child's
fingerprint there), and change Build impact (6) to say the build does
not yet match.

## Minor

**M-1. The forward order's "(*default*, E44)" marker also covers the
`--seeds` route, which E44 does not name and `cross_card_guard` does
not implement (§5c L5810–5813).** As folded, the marker follows "or,
with `--seeds`, as the same seed", so it reads as if all three forward
routes were E44 defaults. E44 names only the reverse order, and the
forward pass (`seat_holds`) has only the TLV and xpub routes; no build
code compares the hot child with a `--seeds` seed on a given card's
seat. Suggested:

> by master fingerprint (from that card's Fingerprints TLV), or by its
> `--sibling-keys` xpub at that seat compared with the hot child
> derived at that seat's path (*default*, E44), or, with `--seeds`, as
> the same seed, unless

and add to the fold notes (or build FOLLOWUPS) that the forward
"`--seeds`, as the same seed" route has no counterpart in
`cross_card_guard`, for the build to confirm it is covered elsewhere
(the "hot letter on any other seat of this card" refusal) or add it.

**M-2. The forward letter-only print's condition omits the build's
exemption for a named card's hot seat (§5c L5818–5822).** `cross_card_guard`
prints it only `if card.seat_letters[j] == x.letter() && !(named &&
card_hot == Some(j))`: the hot seat of a card `--hot-on` names carries
the child's letter by design and gets no print. The sentence was
rewritten by this fold (r55 M-4), so it should carry the exemption.
Suggested: "When only the letter matches, on a seat other than the hot
seat of a card `--hot-on` names, and neither a fingerprint nor a
`--sibling-keys` xpub decides, it prints".

**M-3. The reverse order still lists `--sibling-keys` as a fingerprint
source, then corrects it two sentences later (§5c L5825–5827).** "(the
child's fingerprint from that card's Fingerprints TLV or
`--sibling-keys`, or, with the parent given, by derivation)" is
followed by "`--sibling-keys` gives xpubs, not a master fingerprint,
so its route is a key comparison". The forward order was fixed at the
source (r55 M-4); do the same here. Suggested: "(the child's
fingerprint from that card's Fingerprints TLV, or, with the parent
given, by derivation; or the key comparison below)", keeping the
following sentence as it is.

**M-4. Three unchanged sentences still say only "when a fingerprint
decides", now narrower than both orders (§5c L5903–5905, L6005–6007;
§7 L8033–8034).** After this fold the `--sibling-keys` xpub decides in
both orders. Suggested:
- L5904: "refused with no override when a fingerprint or a
  `--sibling-keys` xpub decides";
- L6005–6007: "prints its letter-only line when neither a fingerprint
  nor a `--sibling-keys` xpub decides; when either shows that seat's
  seed is another seed, `create` **warns** instead";
- L8034: "are refused with no override when a fingerprint or a key
  comparison decides".

**M-5. The §7 `create` summary's "unless" clause can be read as
scoping the whole list (L7968–7971).** "it counts as history and
retires its child (…), unless parent confirmation disproves its child
entry (§5c), refuses `--hot-on` to it with no override, and suppresses
the … hint" can be read as "unless disproved" also lifting the
`--hot-on` refusal, which the build keeps (`HotOnCompromised` before
`confirm`) and §5c now states. Suggested:

> declares it compromised (§7a): it refuses `--hot-on` to it with no
> override and suppresses the "pass `--hot-on`" hint for it, and,
> unless parent confirmation disproves its child entry (§5c), it
> counts as history and retires its child (the search takes an index
> strictly above it).

**M-6. The skip-print precedence sentence does not cover one card plus
one `--retire-child` at the floor (§5c L6205–6209).** "When several
given cards …, or several `--retire-child` flags, name the floor's
index" is triggered by two cards or two flags; a single card and a
single flag at the same index is neither, yet it is the case where
"else" (card before flag) matters most. `skip_print` takes the card.
Suggested:

> When more than one given card whose child entry names seed <L> and
> is not disproved, or `--retire-child` of seed <L>, names the floor's
> index, the print names the first such card in the order given (in
> the compromised form when it is given with `--compromised`), and a
> `--retire-child` (the first given) only when no such card does
> (*default*, E44).

Match status (d): "names the first card not disproved at the floor's
index in the order given, else the first such `--retire-child`".

## Nit

**N-1. "as beside the `--retire-child` text above" does not parse
(§5c L5970–5971).** Suggested: "A child at or below the child of a card
given with `--compromised` is refused like one at or below a
`--retire-child` (above), with "set <id>'s hot child …" (*default*,
E44)."

**N-2. Status (e) "for each history input" (L2208).** History inputs
include `--retire-child` flags; the hint is per card. Suggested: "for
each card that is a history input and whose child is the one at the
history floor".

**N-3. §7a repeats "at once" (L9285).** Step (0) already opens "At
once, **stop receiving** … Label the card". Suggested: "…it takes both
from the owner (*default*, E44), who writes them into the label with or
without `mr`; `mr` keeps no state, …".

**N-4. The hint may still give advice `--hot-on` would refuse
(informational; no spec change required).** `hot_on_hints` does not
check the card's child length against `--hot-child`'s, confirmation
(an owner's-own unconfirmed card is a history input but `hot_on_plan`
refuses "cannot confirm"), or `hot_seat_rule`. Status (e)'s "both
conditions only drop a hint whose advice would be refused" stays true;
it is not a claim that every printed hint is admissible. Optional build
follow-up: add `c.child.length == req.length` to the hint filter.

**N-5. Minor tidying.** (a) L6270 "need a format change. Test vector
(r26" is a 42-column line mid-paragraph; reflow it with L6271. (b)
When this review is folded, the status heading becomes "reviewed at
r55 and r56" and the parenthesis "re-reviewed at r55 and r56, … r56:
<counts>", as the E43 entry does. (c) Build-side, not spec:
`seat_holds`'s doc comment still says "(Fingerprints TLV or
`--sibling-keys`)", while `HistoryCard.fingerprints` holds the TLV
only; worth a line in `mr-spec-errata-e44` or M13a's notes.
