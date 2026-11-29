# REVIEW-mr1-r137 — the r136 fold of the PR 31 and PR 32 build readings

## Scope

- **The fix.** I read commit 04711935
  (`git diff 1a279f03..04711935 -- design/SPEC_refugium_mr1.md`)
  against every r136 item and its proposed fix.
- **Consistency.** I checked the new texts against:
  - §3's digest rules (L5305-5330);
  - §5c *Heir card modes* (L7128-7210) and *Moves, re-mints and
    labels* (L7227-7262);
  - §5c's given-seed rule and §7 `verify`'s card form (L12395-12416);
  - §6's closing checklist (L10040-10112);
  - §7 `verify --seat-lines` (L12471-12541);
  - §7a's recovery text (L13826-13832, L13846-13850) and its move
    steps (L14006-14022);
  - §4's order of a move (L3755-3775).
- **Attribution.** I searched the added lines for "ruling", "ruled"
  and "owner". None appears. The status entry says "*default* readings"
  and "Read (*default*, ...)", the body "*default*, the fold's reading".
  The words "owner ruling" that remain (L7227, L12411) are older and
  the owner's own.
- **Line lengths.** No added line is over 78 characters. No model ID
  appears.
- **Line numbers** are those of the spec at 04711935.

## Verdict on r136

| r136 | Verdict | Where at 04711935 |
|------|---------|-------------------|
| M-1 | Fixed as proposed: the closing line is unconditional in the body, the status entry and Build impact (1). | L12521-12529; L3687-3689; L3731-3734 |
| M-2 | Fixed in the text asked for. Residuals: M-1 below (old lines unmarked, sealed kit not covered) and N-2. | L7244-7250; L3695-3699 |
| M-3 | Fixed by option (a): the departure from the card form is stated with its reason, and "a `held` seed sharing a seat's letter" is gone from the reason. Residual: N-1. | L12529-12539; L3689-3694 |
| N-1 | Fixed: the path is written `<x>`, "x mod 32". | L12493-12495 |
| N-2 | Fixed: "DIGEST filled in with <d>, as on a sealed heir's bag label", in §3, the status entry and Build impact (2). It matches L7150-7152. | L5319-5321; L3697; L3735-3736 |
| N-3 | Fixed: "a checksum of the card's bytes ... and finds no member without the card". | L5327-5329 |
| N-4 | Fixed: "readings" in the status entry and "the fold's reading" in the body. No new "ruling" or "ruled". | L3654; L3682; L12534 |
| N-5 | Fixed: the PR 31 review's M-3, M-4 and N-2 are named as such in the status entry and Build impact; "r135 N-2" is named at L3715. | L3682-3699; L3715; L3731-3739 |
| N-6 | Fixed: §3 cites "the PR 31 build's review M-4 and review r135 I-1". | L5322-5323 |

## Verdict notes

- **No contradiction with the card form.** §7 `verify`'s card form
  (L12409-12414) still refuses a seed of a seat's letter that fills or
  agrees with nothing. The `--seat-lines` body now says it departs
  from that rule, and why. §5c and §6 (L10049-10052, which concerns
  the creator's runs) state the card-form rule only, so the two verbs
  are no longer left unreconciled. The claim that the card-form check
  "stays the place where such a seed is refused" holds: a sealed or
  executor-mode heir runs it once they hold the card.
- **No contradiction with §5c's executor-mode text.** §5c L7170-7183
  and §3's reworded digest line agree: the heir's kit holds no card
  and a digest line that names the executor.
- **§6's checklist.** L10104-10108 records the digest in every kit,
  which §3 satisfies for every kit. The seat-line step (L10059-10066)
  quotes no closing line, so it needs no change for r136 M-1.
- **Broken sentences.** None. §3's parenthesis (L5321-5326), the
  status entry's long "Read" sentence (L3682-3699) and the body's
  L12521-12539 each open and close properly.

## Critical

None.

## Important

None.

## Minor

### M-1. A move leaves the heir's kit with two unmarked digest lines, and a sealed heir's kit unmentioned

- **Where:** §5c L7244-7250: "the heir's kit gets the new set id and
  digest lines (§3), the new seat-key lines and the note, keeping the
  old set id and digest lines while the executor keeps the old card
  (§7a step (4); ...)". Also §7a L13830-13831 ("the kit's recorded
  card digest (§3) confirms it") and L13849-13850 ("if this kit's
  recorded card digest differs from this card's, this is not the
  engraving the owner last recorded").
- **Why:**
  - After the move that kit holds two set id lines and two digest
    lines, and the text gives no way to tell the old pair from the
    new. Step (4) marks the old card "old set <set id>: keep until
    `mr export` on it finds nothing" (L14020-14022), but not the
    lines. The executor-mode heir's line says "the card with this
    digest is with executor <helper>" for both, so the heir can still
    pick the old card.
  - §7a's two sentences speak of "the kit's recorded card digest",
    singular. With an old digest kept, "differs from this card's" is
    true of the old line against the new card and sends the reader to
    "this is not the engraving the owner last recorded".
  - The rule names only the executor-mode kit. A sealed heir's kit
    gets a new bag, label and serial (L7234-7242), but its set id and
    digest lines are not named, though they change in the same way. §3
    records both lines in "every kit".
- **Fix:** at L7248-7250 write: "keeping the old set id and digest
  lines, marked 'old set <set id>', while the kit keeps the old card
  (§7a step (4); *default*, review r136 M-2)", and say it for a sealed
  heir's kit as well: "At every heir's kit the set id and digest lines
  change with the card: the new ones are the kit's current lines, the
  old ones are marked as above while the old card stays". In §7a at
  L13830 and L13849 write "the kit's current recorded card digest".

## Nits

### N-1. "A given seed that agrees with no line" is wider than the lines it skips

- **Where:** L12529-12531 and L3685-3686: "A given seed that agrees
  with no line, whatever its letter, is skipped, not failed".
- **Why:** a seed that is the line's own letter's only seed and
  derives another xpub fails its line ("seat @<i>: seed <n> derives
  another xpub", L12514-12515). Read literally, that seed "agrees
  with no line" and is skipped. The sentence at L12536-12537, "Each
  line has already needed its own agreeing seed", settles it, but a
  reader meets the skip first.
- **Fix:** "A given seed that no line takes (by letter, and by
  fingerprint when two seeds share one) and that agrees with none,
  ...", or add "a seed a line takes and that disagrees fails that
  line" after the skip's first sentence.

### N-2. The printed order of a move does not carry the heir's kit lines

- **Where:** §5c L7250-7256 and §7: the line `create` prints after
  step (4), "at an executor-mode heir's kit, the executor's kit takes
  the card (spec §5c *Heir card modes*)".
- **Why:** M-1 of r136 puts new lines in the heir's kit, and the
  status entry says the move gets them (L3697-3699), but the printed
  order says only that the card goes elsewhere. The Build impact list
  (L3731-3745) names no print change for it either, so a build reading
  only the printed text would leave the heir's lines out of the move.
- **Fix:** either add to the printed words "and the heir's kit gets
  the new set id, digest and seat-key lines" and list it as a Build
  impact item with its test, or say in the §5c sentence that it is
  guidance for the creator and the printed order is unchanged.

Counts (new findings): C / I / M / N = 0 / 0 / 1 / 2
