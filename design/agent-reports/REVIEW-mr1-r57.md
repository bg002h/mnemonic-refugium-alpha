# REVIEW-mr1-r57: scoped re-review of the E44 fold after the r56 fold

Scope: the uncommitted `git diff` of `design/SPEC_refugium_mr1.md`
(status entry "Build errata E44 fold, reviewed at r55 and r56"; §5c
hot/cold guardrail both orders, one hot device on several sets, floor,
`--compromised`, `--first-hot-child`, floor-skip print and `--hot-on`
hint, "When the 16 indexes run out"; §7 `create` summary and hot/cold
line; §7a step (0)), with `design/agent-reports/REVIEW-mr1-r56.md` and
`design/agent-reports/FOLD-e44.md` ("r56 fold"). Build read at
`origin/claude/project-thread-o0042a`: `crates/mr-codec/src/history.rs`
(`ChildRef::parse`, `confirm`, `floors`, `check_history_flags`,
`skip_print`, `hot_on_hints`, `plan_hot_child`, `hot_on_plan`,
`seat_holds`, `cross_card_guard`, `compromised_label`,
`creator_notes`), `error.rs`, `hot.rs` (`child_on_cold_seat`), and
`design/FOLLOWUPS.md` (`mr-spec-errata-e44`, `mr-m13a-history-wiring`).

**Totals: 1 Critical / 0 Important / 1 Minor / 3 Nit.**

## What checks out

- **All 12 r56 findings are folded as the fold record says.** I-1
  (reverse order: "A mismatch the Fingerprints TLV or `--sibling-keys`
  route decides prints nothing; derivation from the parent refuses a
  match but silences no print"; status (f); Build impact (6)), M-1
  (the *default* marker closes the xpub route; Build follow-up (1)),
  M-2 (the named-hot-seat exemption), M-3, M-4 (all three sites), M-5,
  M-6, N-1, N-2, N-3, N-4 (no change), N-5 (b) and (c). N-5 (a) is
  the exception: see C-1.
- **Reverse order matches `cross_card_guard`.** `is_child` is decided
  by `(seat_fp, child_fp)` (the seat's recorded fingerprint or its
  seed's, against the given card's hot-seat TLV fingerprint), else by
  `(seed, child_xpub)`; `Some(false)` prints nothing; the letter-only
  print fires only on `None` with `seat.letter == child_letter`, with
  "its hot device" when `card.device` is `None`. The parent is not
  passed, and derivation from the parent is `child_on_cold_seat`
  (refuses a match with `ChildOnColdSeat`, reports no mismatch). The
  parenthesis "(no fingerprint on one side, and no seed for this seat
  or no `--sibling-keys` xpub at that card's hot seat)" is exact.
- **Forward order matches `seat_holds` and `cross_card_guard`**: TLV
  first, else the `--sibling-keys` xpub at that seat's origin path
  compared with the hot child derived there; the letter-only print
  requires `None`, a letter match and `!(named && card_hot == Some(j))`.
  Build follow-up (1) is accurate: nothing in `seat_holds`,
  `cross_card_guard` or `child_on_cold_seat` compares the hot child with
  a `--seeds` seed on a given card's seat.
- **Skip print** (`skip_print`): the first non-disproved card in
  `f.cards` (only cards whose entry names L) at the floor's index, in
  the compromised form if `c.compromised`, else the first
  `RetiredBy::Flag` at that index. The new sentence covers one card
  plus one flag. Status (d) matches.
- **Hint** (`hot_on_hints`): per card, history input, hot seat on both
  cards, index = history floor, no retired child at or above, no other
  history-input card at that index with a different `ChildRef`. §5c and
  status (e) match.
- **Quoted texts match `error.rs` and `history.rs` exactly**:
  `HotChildExhaustedAll`, `FirstHotChildContradicted` (both <by> forms
  from `plan_hot_child`), the other-parent `--retire-child` print,
  `HotOnRetiredCompromised`, `HotOnCompromised`,
  `HotChildOnSiblingSeat`, `SeedIsSiblingHotChild`,
  `HotOnSameChildNameToo`, both letter-only prints, and the §7a label
  (`compromised_label`). `ChildRef::parse` matches "a capital letter A
  … P and i one of 0 … 15 with no leading zero".
- **§7 `create` summary** (r56 M-5): refusal and hint suppression
  unconditional, history and retirement "unless" disproved: matches
  `hot_on_plan` (`HotOnCompromised` before `confirm`) and `floors`.
- **§7a step (0)** (r56 N-3): consistent with Build impact (7) and
  `mr-m13a-history-wiring` ("supply the loss date"); "takes both from
  the owner" and "`create` supplies the date" do not conflict.
- **Owner rulings**: no contradiction with the status block, §9, Q25
  (1)–(7), C1, I1, "Require a flag" or E32 "Refuse". Nothing the r56
  fold added touches a ruling; the §7 L8054 "or a key comparison" and
  §5c L5923 widening follow Q25 (7)'s "fingerprint or derivation".
- **Status entry** heading and parenthesis carry both reports with
  their counts (r55 0/2/7/4, r56 0/1/6/5), matching the report files.
- **80 columns**: no added line exceeds 80 columns.

## Critical

**C-1. The r56 N-5 (a) reflow deleted a line of the r26 I-1 test
vector (§5c, after L6302).** Base has, in the two-thefts vector:

```
    and no `--hot-on` hint, and the search takes the first of 2 … 15
    whose letter is free, never 24/0 or 24/1 (the pre-r26 rule took
    24/0, the first thief's key). S3 made instead with `--hot-on S2` or
```

The working tree has:

```
    and no `--hot-on` hint, and the search takes the first of 2 … 15
    24/0, the first thief's key). S3 made instead with `--hot-on S2` or
```

The diff shows the removal as its own hunk (`@@ -6156 +6303,0 @@`).
The vector's expected result for S3 ("whose letter is free, never 24/0
or 24/1") is gone and the sentence no longer parses. This is normative
test-vector content, silently lost, and FOLD-e44.md's r56 N-5 entry
says the opposite ("the test vector's lines are unchanged"). Restore
the line verbatim:

> `    whose letter is free, never 24/0 or 24/1 (the pre-r26 rule took`

between "and no `--hot-on` hint, and the search takes the first of 2 …
15" and "24/0, the first thief's key). S3 made instead …", then confirm
with `git diff` that the only change in that paragraph is the rewrapped
E44 sentence above "Test vector (r26". In FOLD-e44.md's r56 N-5 (a),
add: "(a line of the vector was dropped by the first reflow and
restored at r57 C-1)".

## Minor

**M-1. The compromised-card `--hot-on` refusal's text is reached only
when the compromised card holds this same child (§5c L5989–5993,
status (a)).** The spec now says "A child at or below the child of a
card given with `--compromised` is refused like one at or below a
`--retire-child` (above), with "set <id>'s hot child <len>/<i> is at or
below the hot child <len′>/<i′> of compromised set <id′> …"". In
`hot_on_plan` the newer-or-same-index check runs first, over
`f.cards.filter(history_input && child != c)`, and a compromised card
that is not disproved is always a history input (`floors`:
`Unconfirmed => owner_own || compromised`). So a compromised card whose
child is above the `--hot-on` child, or at the same index at the other
length, gets `HotOnNewerChild` / `HotOnSharesIndex` ("… is newer than
…" / "… shares index <i> with …"), and `HotOnRetiredCompromised` fires
only when the compromised card's child is the `--hot-on` child itself
(a set sharing the lost device). A `--retire-child` flag, by contrast,
is not in `f.cards`, so it always gets its own text. The refusal
itself is right; the text for the other cases is not the quoted one.
Suggested replacement for that sentence:

> A child at or below the child of a card given with `--compromised`
> is refused too: when that card's child is newer or shares the index,
> by the "is newer than" or "shares index" text above, since such a
> card is a history input; when it is this same child (a set sharing
> the lost device), with "set <id>'s hot child <len>/<i> is at or
> below the hot child <len′>/<i′> of compromised set <id′>: if set
> <id>'s hot device was ever lost or stolen, this is the thief's key"
> (*default*, E44).

In status (a), "the `--hot-on` refusal of a child at or below a
compromised card's child" can stay; optionally add "(its own text only
for the same child)". If the spec thread prefers the compromised text
for every case, record a build follow-up instead (check `retired`
before `newest` in `hot_on_plan`, or skip compromised cards in
`newest`) and say in Build impact (1) that the build does not yet
match.

## Nit

**N-1. The reverse order's derivation route names the wrong refusal
text (§5c L5842–5845; pre-existing, touched by r56 M-3).** "(the
child's fingerprint from that card's Fingerprints TLV, or, with the
parent given, by derivation; or the key comparison below): "seed <K>
is set <id>'s hot child <len>/<i>: …"" attaches the derivation route to
`SeedIsSiblingHotChild`, but that route is `child_on_cold_seat`, whose
text is `ChildOnColdSeat` ("seat @j is child <len>/<i> of seed <L>: a
BIP-85 child may fill only the hot seat"). The following sentence ("With
the parent in `--seeds`, the BIP-85 children rule above refuses that
seat") already says so. Suggested: drop "or, with the parent given, by
derivation;" from the parenthesis and read the next sentence as "With
the parent in `--seeds`, the BIP-85 children rule above refuses that
seat by derivation, in its own text, whether or not the card is given."

**N-2. Two ragged lines the fold touched.** L6226 "cold seat there,
this one may be live)", r30 N-8). When" (59 columns) leaves room for
"more"; L9306 "state, so the label is what tells every later" (47
columns, a pre-existing short line the r56 N-3 edit now ends on) could
take "user to declare the card". Reflow each with the line after it.

**N-3. FOLD-e44.md's r56 N-5 (a) claim.** Beyond C-1, the line "so the
line ends as at base" is true of the "Test vector (r26" line, but the
check evidently compared only that line. When C-1 is fixed, verify the
whole paragraph against base (for example `git diff -U0` should show
no hunk starting at the vector's body).
