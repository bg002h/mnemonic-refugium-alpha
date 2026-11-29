# Fold of build erratum E44 into SPEC_refugium_mr1.md

Base: `d2a5c13` (branch `claude/project-thread-4lxmv5`). Not committed.
Source: E44 (interpretation), M10b's defaults for the hot-child floor
and history (build FOLLOWUPS `mr-spec-errata-e44`, written against
`9c0dc44`).

## Folded (all as *default*, E44)

- **Status block**: new entry "Build errata E44 fold", after the E43
  entry and before "Design from the 2026-09-26 brainstorm". It records
  checks (a) to (g) and ends with an 8-item **Build impact** list.
  Every item matches the build default.
- **§5c hot/cold guardrail, reverse order**: the `--sibling-keys` route
  is a key comparison. The xpub at the given card's hot seat is
  compared with this card's seed derived at that path. A decided
  mismatch prints nothing. The letter-only print says "its hot device"
  when the run does not know the device's name.
- **§5c one hot device on several sets**: one sentence saying that the
  `--hot-on` refusals the spec gives no words for keep the build's text.
  They are: a card not given, no hot seat, a failed hot-seat test
  (naming the rule), and a child at or below a compromised card's child.
- **§5c floor paragraph**: the print text for a `--retire-child` of
  another parent (printed, not refused). The `--retire-child` syntax is
  `<letter>/<12|24>/<i>`, with A … P, 0 … 15 and no leading zero. The
  syntax refusal and the refusal without `--hot-child` keep the build's
  text.
- **§5c `--compromised`**: one sentence, "Disproof wins over
  `--compromised`". r30 N-3's "whether or not its parent is confirmed"
  now adds "unless disproved". The texts for "without `--hot-child`"
  and "card not given" are the build's.
- **§5c `--first-hot-child`**: the contradiction refusal text ("…
  attests that seed <L> never issued a hot child, but <by>: drop
  `--first-hot-child <L>`"). The refusal for a letter other than the
  `--hot-child` parent's is a default.
- **§5c floor-skip print**: one sentence on precedence. The print names
  the first card at the floor in the order given, then a
  `--retire-child`. The `--hot-on` hint conditions: the new card has a
  hot seat, the card at the floor has one, and no other history input at
  that index names the other length's child.
- **§5c "When the 16 indexes run out"**: the floor-15 text
  (`HotChildExhaustedAll`).
- **§7a step (0)**: the COMPROMISED label is filled only from what the
  owner gives `create`, because no card carries the device name or the
  loss date.
- **§7 kit-note placement**: unchanged. The build puts the history notes
  before every ordered line, which r51 M-2's exclusion clause already
  allows.

## Not folded

None. No E44 default contradicts an owner ruling: I checked the status
block, the §9 rulings and Q25's ruling items (2) to (7). The
disproof-over-`--compromised` reading is consistent with Q25 (6),
because a disproved card's child is not a child of the given parent.
Where the erratum gives no exact words (for example the `--hot-on`
refusals and the syntax refusal), the spec points to the build's text
rather than inventing wording.

## r55 fold

Source: `design/agent-reports/REVIEW-mr1-r55.md` (0 Critical / 2
Important / 7 Minor / 4 Nit). All 13 findings folded, each checked
against `origin/claude/project-thread-o0042a` (`history.rs`:
`hot_on_hints`, `skip_print`, `confirm`, `seat_holds`,
`cross_card_guard`, `hot_on_plan`, `creator_notes`, `ChildRef::parse`,
`check_history_flags`; `error.rs`: `FirstHotChildContradicted`,
`HotOnRetiredCompromised`, `HotOnCompromised`).

- **I-1** (§5c floor-skip paragraph): the hint sentence now reads "For
  each card that is a history input and whose child is the one at the
  history floor … whether or not the skip print names that set", with
  the conditions as a sentence of its own. Matches `hot_on_hints`, which
  maps over every qualifying card.
- **I-2** (§7a step (0)): "wherever `mr` prints this text it takes both
  from the owner …; the owner writes the label at once, with or without
  `mr`". Status (g) reworded to the device name and loss date coming
  from the owner. Build impact (7) unchanged, as suggested.
- **M-1** (§5c `--compromised`, status (c)): the disproof example is the
  child letter the entry carries against the letter of the child the
  parent derives (`confirm`: `child.letter() != entry.child.child_letter`).
- **M-2** (§5c `--compromised`): appended that `--hot-on` naming a
  disproved card is still refused as compromised and its kit note still
  written (`hot_on_plan` checks `HotOnCompromised` before confirmation;
  `creator_notes` writes the note for every `--compromised` id). Status
  (c) says so too.
- **M-3** (§5c hot/cold guardrail, reverse order): "When no route
  decides (no fingerprint on one side, and no seed for this seat or no
  `--sibling-keys` xpub at that card's hot seat) and only the letter
  matches"; the "(a plate, or no key on either side)" parenthesis is
  gone.
- **M-4** (§5c hot/cold guardrail, forward order): folded here, as a
  clear local consequence of E44's reading. The forward route is now
  "by master fingerprint (from that card's Fingerprints TLV) or by its
  `--sibling-keys` xpub at that seat, compared with the hot child
  derived at that seat's path, or, with `--seeds`, as the same seed
  (*default*, E44)", matching `seat_holds`. The forward letter-only
  print's condition now reads "neither a fingerprint nor a
  `--sibling-keys` xpub decides", for the same reason. Status (f) and
  Build impact (6) note it; no follow-up needed.
- **M-5** (§7 `create` summary): "it counts as history and retires its
  child (…), unless parent confirmation disproves its child entry
  (§5c)". Placed after the retire clause so it covers both effects, as
  the §5c text does.
- **M-6** (status entry): the rulings list is now the precedent's, with
  "Q25 with its consequences (1) to (7)" (verified: the Q25 spec note's
  list runs (1) to (7), (1) being one floor per parent).
- **M-7** (§5c skip print): "When several given cards whose child
  entries are not disproved, or several `--retire-child` flags, name
  the floor's index, the print names the first such card in the order
  given (in the compromised form …), else the first such
  `--retire-child`". "Not disproved" added to the suggested wording,
  since `skip_print` skips disproved cards and a disproved card may
  carry an entry at that index. Status (d) updated.
- **N-1**: the other-parent print and the contradiction refusal are
  written out in full (§5c floor paragraph, `--first-hot-child`), and
  `HotOnRetiredCompromised`'s text is written out beside the
  `--retire-child` one (§5c one hot device on several sets), so status
  (a) now lists it among the written-out texts.
- **N-2**: both phrasings adopted (§5c, status (c)).
- **N-3**: every edited paragraph reflowed; no added line exceeds 80
  columns, and the short lines left are paragraph ends.
- **N-4**: "a capital letter A … P" (§5c), "a capital A … P" (status
  (a)), per `ChildRef::parse`.

Status entry: heading "Build errata E44 fold, reviewed at r55", with
"re-reviewed at r55, `design/agent-reports/REVIEW-mr1-r55.md`: 0
Critical / 2 Important / 7 Minor / 4 Nit, all folded".

Not adopted: none. One wording change beyond the suggestions: M-7's
"given cards" is narrowed to those whose child entries are not
disproved (see above).

## r56 fold

Source: `design/agent-reports/REVIEW-mr1-r56.md` (0 Critical / 1
Important / 6 Minor / 5 Nit). All 12 findings folded or dispositioned,
each checked first against `origin/claude/project-thread-o0042a`
(`history.rs`: `seat_holds`, `cross_card_guard`, `skip_print`,
`hot_on_hints`; `hot.rs`: `child_on_cold_seat`).

- **I-1** (§5c reverse order, status (f), Build impact (6)): confirmed.
  `child_on_cold_seat` only refuses a match; `cross_card_guard` is not
  given the parent, so its `is_child` comes from `(seat_fp, child_fp)`
  or `(seed, child_xpub)` only. Narrowed as the reviewer suggested:
  "A mismatch the Fingerprints TLV or `--sibling-keys` route decides
  prints nothing; derivation from the parent refuses a match but
  silences no print (*default*, E44). When neither of those two routes
  decides …". Status (f) takes "a mismatch the TLV or `--sibling-keys`
  route decides prints nothing (derivation from the parent refuses a
  match only)"; Build impact (6) now says derivation "refuses a match
  and silences no print", so it matches the build again.
- **M-1** (§5c forward order): confirmed; `seat_holds` has only the TLV
  and xpub routes and nothing compares the hot child with a `--seeds`
  seed on a given card's seat. The *default* marker now closes the
  xpub route; "or, with `--seeds`, as the same seed" follows unmarked
  (spec text otherwise unchanged). Recorded in the status entry as
  **Build follow-up (1)**: the build confirms another check covers the
  route or adds it; Build impact (6) points to it.
- **M-2** (§5c forward letter-only print): confirmed (`!(named &&
  card_hot == Some(j))`). Adopted: "When only the letter matches, on a
  seat other than the hot seat of a card `--hot-on` names, and neither
  a fingerprint nor a `--sibling-keys` xpub decides, it prints". Status
  (f) and Build impact (6) mention the exemption.
- **M-3** (§5c reverse order): "(the child's fingerprint from that
  card's Fingerprints TLV, or, with the parent given, by derivation; or
  the key comparison below)"; the following sentence kept.
- **M-4**: all three adopted as suggested (§5c `--hot-on` paragraph,
  §5c letter-choice warning, §7 `create` summary); the touched lines
  were reflowed, which also wrapped two pre-existing over-80 lines in
  the letter-choice paragraph.
- **M-5** (§7 `create` summary): adopted as suggested; the refusal and
  the hint suppression come first, the "unless disproved" clause
  scopes only history and retirement.
- **M-6** (§5c skip print): confirmed (`skip_print` returns the first
  non-disproved card at the floor before looking at `retired`).
  Adopted as suggested; status (d) now "names the first card not
  disproved at the floor's index in the order given, else the first
  such `--retire-child`".
- **N-1** (§5c): "is refused like one at or below a `--retire-child`
  (above)".
- **N-2** (status (e)): "for each card that is a history input and
  whose child is the one at the history floor".
- **N-3** (§7a step (0)): "it takes both from the owner (*default*,
  E44), who writes them into the label with or without `mr`".
- **N-4**: informational; nothing added. Status (e)'s "both conditions
  only drop a hint whose advice would be refused" stays true and makes
  no admissibility claim. The optional `c.child.length == req.length`
  hint filter is left to the build.
- **N-5**: (a) the "need a format change. Test vector (r26" line is
  reflowed by rewrapping the E44-edited sentence before it, so the line
  ends as at base and the test vector's lines are unchanged; (b) the
  heading is "Build errata E44 fold, reviewed at r55 and r56", and the
  parenthesis gives both reports with their counts, all folded; (c) the
  `seat_holds` doc comment is recorded as Build impact (9), a comment
  fix with no behaviour change.

Not adopted: none. No owner ruling touched.

## r57 fold

- C-1: restored the r26 I-1 two-thefts vector line "whose letter is free, never 24/0 or 24/1 (the pre-r26 rule took" verbatim; `git diff -U0` now shows no hunk inside the vector body.
- M-1: §5c compromised `--hot-on` sentence replaced with r57's wording (newer/shares-index texts for a history-input compromised card; the compromised text only for the same child).
- N-1: derivation route dropped from the reverse-order parenthesis; the next sentence says the BIP-85 children rule refuses "by derivation, in its own text".
- N-2: ragged lines left as they are (cosmetic). N-3: checked via the hunk list.
- Status heading now "reviewed at r55–r57" with r57's counts.
- r58 re-review: 0 Critical / 0 Important / 0 Minor / 2 Nit (cosmetic, left). Note: the r56 N-5 (a) entry's claim that the test vector's lines were unchanged was wrong; r57 C-1 found and restored the dropped line.
