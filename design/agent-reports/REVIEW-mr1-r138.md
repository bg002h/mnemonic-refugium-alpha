# REVIEW-mr1-r138 — the r137 fold of the PR 31 and PR 32 build readings

## Scope

- **The fix.** I read `git diff 04711935..7f6b6ba9 --
  design/SPEC_refugium_mr1.md` (commits 9b8ab463 and 7f6b6ba9) against
  every r137 item and its proposed fix.
- **Consistency.** I checked the new texts against §3's digest rules
  (L5305-5340), §5c *Heir card modes* and *Moves, re-mints and labels*
  (L7128-7275), §4's order of a move (L5847-5866), the two printed
  hot-child history lines (L8644-8650, L11283-11289), §7
  `verify --seat-lines` (L12525-12560) and §7a (L13846-13872,
  L14008-14040).
- **Attribution.** The added lines contain no "owner", "ruling" or
  "ruled". The new clauses are marked *default* (r136 M-2, r137 M-1,
  N-1, N-2). Nothing of Claude's is called the owner's.
- **Line lengths.** No added line is over 78 characters (checked by
  script). No model ID appears.
- **Line numbers** are those of the spec at 7f6b6ba9.

## Verdict on r137

| r137 | Verdict | Where at 7f6b6ba9 |
|------|---------|-------------------|
| M-1 | Fixed in §5c as proposed (both lines, sealed and executor-mode kits, old lines marked) and "current" added in §7a at both places. Residuals: M-2 below (no step carries the marking; the old card meets the "current" digest) and N-1. | L7253-7262; L13850-13851; L13869-13871 |
| N-1 | Fixed: the skip applies "once every line has its own agreeing seed", and the only-candidate seed still fails. Residual: N-3. | L12540-12545; L3731-3733 |
| N-2 | Fixed by the first option: the added words are in the printed line, in Build impact (5), and tested in (6). Residuals: N-1, N-2. | L7263-7272; L3750-3755 |

## Checks asked for

- **§5c moves against heir card modes.** No contradiction. The
  executor-mode paragraph (L7170-7183) still says the heir's kit holds
  no card and a digest line naming the executor. The move paragraph
  adds new lines and marked old ones to that kit, and the old card
  stays "in the bag or the executor's kit".
- **§7 kits.** §3 (L5317-5330) still prints one digest line per kit
  and one reworded line in an executor-mode kit. It does not say that
  a move adds a second pair. See M-2.
- **`verify --seat-lines` skip rule.** It agrees with the card-form
  departure paragraph (L12553-12560) and with "each line has already
  needed its own agreeing seed". See N-3 for one case it leaves open.
- **Broken sentences.** None in prose. The one broken quotation is
  N-1.

## Critical

None.

## Important

None.

## Minor

### M-1. §7a attributes to §3 a sentence §3 does not contain

- **Where:** §7a L13868-13871: "(§3: "if this kit's current recorded
  card digest differs from this card's, this is not the engraving the
  owner last recorded")".
- **Why:** I searched the spec. The words "differs from this card's"
  and "not the engraving the owner last recorded" occur only here
  (L13870-13871). §3 says only that the kit "must hold the engraving
  with this digest" (L5313-5314) and that `verify --digest D` fails on
  a mismatch. So a quotation attributed to §3 is not there, and "the
  owner last recorded" reads as the owner's words.
- **Fix:** either (a) in §7a drop the quotation marks and the "§3:"
  and write "(§3 records the digest in every kit: when the kit's
  current recorded card digest differs from this card's, this is not
  the engraving recorded for that kit)"; or (b) keep the quotation and
  add to §3, after "(*default*, E29)" at L5316, "A kit's current digest
  line that differs from a card's digest means that card is not the
  engraving recorded for the kit (§7a)". Take (a): it moves no text
  into the owner's design. Also in either case drop "the owner last".

### M-2. The marking of old lines is cited to a step that does not carry it, and the old card meets the "current" digest

- **Where:** §5c L7259-7262 cites "§7a step (4)" for marking the old
  set id and digest lines; the status entry (L3701-3703) and Build
  impact (5) say the order of a move "says so". §7a step (4)
  (L14036-14040) and §4's order of a move step (4) (L5857-5860) mark
  the old card and plates "old set <set id>: keep until ..." and say
  nothing of the kit's lines. §7a L13850-13851 and L13869-13871 test
  the card against the kit's *current* digest.
- **Why:**
  - Step (4) is not where the lines are marked, so the cite is wrong,
    and a reader of §4 or §7a alone never learns that lines are
    written or marked. Only the printed clause (§5c) says it, and it
    is printed only when the run has an heir kit of this kind.
  - A kept old card, scanned by `mr export` until it finds nothing,
    differs from the kit's current digest by design. §7a's two
    sentences then say "this is not the engraving the owner last
    recorded" about a card the move told the heir to keep. The old
    pair is marked, but §7a never says it is the one to compare with.
- **Fix:** (1) at §4 L5857-5860 and §7a L14036-14040 add after "marked
  'old set <set id>: keep until ...'" the words ", and at every
  heir's kit the old set id and digest lines marked the same way
  (§5c *Moves, re-mints and labels*)". (2) In §7a L13850-13851 and
  L13869-13871 write "the kit's recorded card digest for this card's
  set id (the current line, or the line marked 'old set <set id>' for
  a kept old card)". (3) Change §5c's cite to "§5c, §7a step (4)" only
  after (1) is made.

## Nits

### N-1. Double quotes inside double quotes in the status entry

- **Where:** L3750-3753 (Build impact (5)): `("at each such heir's kit,
  write ... mark the old set id and digest lines "old set <set id>"
  while the old card stays", r137 N-2)`.
- **Why:** the inner pair closes the quotation early, so the printed
  words appear to end at "lines". §5c L7267-7269 uses single quotes
  for the same inner words.
- **Fix:** write 'old set <set id>' with single quotes, as §5c does.
  Likewise L3701 "marked "old set <set id>"" is in running prose and
  reads, but single quotes would match.

### N-2. The added clause names steps and a move that the history print does not have

- **Where:** §5c L7263-7274 puts the clause after the move's step (4)
  "and in the hot-child history print after its line for a sibling on
  other origin paths"; the clause opens "at a sealed heir's kit the
  creator does step (2) and re-seals". That print (L8644-8650,
  L11283-11289) is one line with no numbered steps and says "If you
  are moving from it", so "step (2)" has nothing to refer to, and the
  new-lines instruction applies only if a move is in fact meant.
  Neither L8647 nor L11284 quotes the clause, so a builder following
  those quotations leaves it out.
- **Fix:** in L8644-8650 and L11283-11289 add "followed by §5c's
  heir-kit line when the run has such an heir (§5c *Moves, re-mints and
  labels*)", and in §5c write "does the step that puts the card in
  every kit" for the history print, or name "step (2)" for the order
  of a move only.

### N-3. The skip rule leaves open two same-letter seeds that both derive another xpub

- **Where:** L12540-12545: a seed "that is the only one a line can
  take (by letter, and by fingerprint when two given seeds share the
  letter) and derives another xpub still fails that line".
- **Why:** with two seeds of a letter, a line that gives no
  fingerprint (a `--no-fingerprints` card), and both seeds deriving
  another xpub, neither is "the only one". Read literally both are
  skipped, and the line is left with no agreeing seed. The previous
  sentence, "once every line has its own agreeing seed", settles it,
  but the failure message to print is not given.
- **Fix:** add "a line that no given seed agrees with fails, naming
  each seed of its letter: "seat @<i>: seed <n> derives another
  xpub ..."" after "as above".

Counts (new findings): C / I / M / N = 0 / 0 / 2 / 3
