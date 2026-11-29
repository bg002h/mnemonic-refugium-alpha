# REVIEW-mr1-r58: scoped re-review of the E44 fold after the r57 fold

Scope: the uncommitted `git diff` of `design/SPEC_refugium_mr1.md`
against HEAD, with `design/agent-reports/REVIEW-mr1-r57.md` and
`design/agent-reports/FOLD-e44.md` ("r57 fold"). Build read at
`origin/claude/project-thread-o0042a`: `crates/mr-codec/src/history.rs`
(`hot_on_plan`, `floors`, `seat_holds`), `error.rs` (`HotOnNewerChild`,
`HotOnSharesIndex`, `HotOnRetired`, `HotOnRetiredCompromised`,
`SeedIsSiblingHotChild`, `ChildOnColdSeat`), `hot.rs`
(`child_on_cold_seat`).

**Totals: 0 Critical / 0 Important / 0 Minor / 2 Nit.**

## What checks out

- **C-1 (test vector restored).** The r26 I-1 two-thefts vector,
  from "(§1a), so that choice would need a format change. Test vector
  (r26" (HEAD L6143, tree L6298) through the following 57 lines, is
  byte-identical to `git show HEAD:design/SPEC_refugium_mr1.md`
  (`diff` of the two 58-line extracts is empty). The line "whose letter
  is free, never 24/0 or 24/1 (the pre-r26 rule took" is back in place.
  The diff hunk at `-6135,11 +6288,13` now ends its changes at "(§1a),
  so that choice …", and no hunk starts inside the vector body.
- **Every '-' line is an intentional E44 edit.** All 66 removed lines
  across the 13 hunks were checked against their '+' replacement. Each
  is a reflow of text kept verbatim, or an edit the E44 fold and its
  reviews call for: the forward/reverse guardrail routes (r56 I-1, M-3;
  r57 N-1), the "or a `--sibling-keys` xpub decides" widenings, the
  `--retire-child` other-parent text, "unless disproved" (r30 N-3), the
  skip print and hint (status (d), (e)), the floor-15 text, the §7
  `create` summary reordering (r56 M-5; every clause kept), the §7 L8062
  "or a key comparison", and the §7a label sentence (";" becomes "."
  before the inserted sentence). No text was dropped by accident.
  Examples checked: "The sibling collision rule still applies …",
  "That base rule is the owner's; the **floor** … §9 Q25)", "one
  without `--hot-child` is refused", and "(the search takes an index
  strictly above it)" all survive.
- **M-1 matches `hot_on_plan`.** Its order is: the `--hot-on` card
  itself compromised gives `HotOnCompromised`. Then `newest` runs over
  `f.cards.filter(history_input && child != c)` at index ≥ c.index,
  giving `HotOnNewerChild` when the index is higher and
  `HotOnSharesIndex` when it is equal. Then `f.retired` at index
  ≥ c.index gives `HotOnRetired` or `HotOnRetiredCompromised`. A
  compromised card that is not disproved is always a history input
  (`floors`: `Unconfirmed => owner_own || compromised`, `Confirmed =>
  true`), so the only compromised card that reaches the retired check is
  one whose child equals c (excluded from `newest` by `child != c`).
  The new sentence says exactly this. Both texts it points to, "is
  newer than" and "shares index", appear earlier in the same paragraph
  (L5960–5963: "set <id′>'s hot child <len′>/<i′> is newer than …", "…
  shares index <i> with …"). The quoted compromised text matches
  `HotOnRetiredCompromised`'s `#[error]` character for character. A
  disproved compromised card is neither history nor retired, so it is
  not refused here. "such a card is a history input" fits that, since
  §5c's disproof-wins sentence comes before it.
- **N-1 reads correctly and matches the build.** The reverse-order
  parenthesis is now "(the child's fingerprint from that card's
  Fingerprints TLV, or the key comparison below)". The sentence "With
  the parent in `--seeds`, the BIP-85 children rule above refuses that
  seat by derivation, in its own text, whether or not the card is
  given." matches `child_on_cold_seat`. That function derives each
  given seed's 32 conventional children, skips the hot seat, and
  refuses a cold seat by fingerprint or xpub with `ChildOnColdSeat`
  ("seat @j is child <len>/<i> of seed <L>: a BIP-85 child may fill
  only the hot seat"), whether or not any card is given. The quoted
  `SeedIsSiblingHotChild` text still matches `error.rs`.
- **Status heading and counts.** The heading is "**Build errata E44
  fold, reviewed at r55–r57**", with "re-reviewed at r55, r56 and r57".
  The counts are r55 0/2/7/4, r56 0/1/6/5 and r57 "1 Critical … / 0
  Important / 1 Minor … / 3 Nit", which matches REVIEW-mr1-r57.md's
  totals. "no owner ruling changed" still holds.
- **80 columns.** No '+' line in the diff is longer than 80 columns
  (checked mechanically).

## Nit

**N-1. Ragged lines the r57 fold added (§5c).** Three '+' lines end
far short of 80 columns:

- L5847 `    "seed <K> is set <id>'s` (27 columns);
- L5854 `    given. A mismatch the Fingerprints` (39 columns);
- L6001 `    Where these refusals give no words,` (39 columns).

These are cosmetic, like r57 N-2, which the fold left as they are.
Reflow each with the line after it if the paragraph is touched again.

**N-2. The r56 N-5 (a) record is still uncorrected (FOLD-e44.md
L190–192).** It still says "the test vector's lines are unchanged".
r57 C-1 asked for "(a line of the vector was dropped by the first
reflow and restored at r57 C-1)" to be added there. The new "r57 fold"
entry does record the restoration, so the history is complete, but
anyone reading only the r56 section sees a claim that was false at the
time. Suggested: append that parenthesis to r56 N-5 (a).
