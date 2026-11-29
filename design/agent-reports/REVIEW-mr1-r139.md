# REVIEW-mr1-r139 — the r138 fold of the PR 31 and PR 32 build readings

## Scope

- **The fix.** I read `git diff 7f6b6ba9..6b1d1b58 --
  design/SPEC_refugium_mr1.md` (commit 6b1d1b58) against every r138
  item and its proposed fix.
- **Consistency.** I checked the new texts against §3's digest rules
  (L5314-5330), §4's order of a move (L5862-5880), §5c *Moves,
  re-mints and labels* (L7255-7291), the two hot-child history prints
  (L8660-8670, L11300-11310), the order-of-a-move print (L11296-11302),
  §7 `verify --seat-lines` (L12535-12580) and §7a (L13866-13900,
  L14058-14075).
- **Attribution.** The added lines contain no "owner", "ruling",
  "ruled" or "operator" (grep over the diff's added lines). The new
  clauses are marked *default* with the review item. Nothing of
  Claude's is called the owner's. M-1's "the owner last recorded" is
  gone.
- **Line lengths.** No added line is over 78 characters (checked by
  script). No model ID appears.
- **Line numbers** are those of the spec at 6b1d1b58.

## Verdict on r138

| r138 | Verdict | Where at 6b1d1b58 |
|------|---------|-------------------|
| M-1 | Fixed as proposed (a): no quotation marks, no "§3:", "recorded for that kit". Residual: N-2 (the comparison wording is new text, the status entry still quotes the old). | L13893-13897 |
| M-2 | Fixed in part. (1) is done in both step (4)s, (2) in both §7a places, (3) in §5c's cite. Residuals: M-1 below (writing the new lines is still in neither step (2); "the same way" names a marking the lines do not carry). | L5869-5872; L14066-14069; L13872-13875; L7273-7275 |
| N-1 | Fixed: single quotes at L3702 and L3758. | L3702; L3758 |
| N-2 | Fixed for the history prints only. The order-of-a-move print has the same defect: M-2 below. | L7287-7290; L8667-8669; L11307-11309 |
| N-3 | Fixed: the sentence names each seed of its letter and gives the message. Residual: N-1 below (overlap with the fingerprint and letter failures). | L12562-12566 |

## Checks asked for

- **§4 order of a move against §5c.** §4 step (4) and §7a step (4)
  now both carry the old-lines marking, and §5c cites both. No
  contradiction in the marking. The writing of the new lines is
  still only in §5c: M-1.
- **§5c moves, heir card modes and hot-child history prints.** The
  executor-mode paragraph still says the heir's kit holds no card.
  The move paragraph adds lines to that kit and marks old ones, and
  the old card stays in "the bag or the executor's kit". No
  contradiction. The history prints now carry §5c's heir-kit line.
  The first print of the order of a move does not say how "step (2)"
  is worded: M-2.
- **§7 kits.** §3 (L5326-5330) still prints one digest line per kit
  and says nothing of a second pair after a move. §7a now speaks of
  "the 'old set <set id>' line". Nothing in §3 says a kit can hold
  two pairs: N-3.
- **§7a recovery digest comparison.** "recorded card digest for this
  card's set id (the current line, or the 'old set <set id>' line for
  a kept old card)" works with the marking: the old card meets the
  old pair. It reads "the 'old set <set id>' line" for what is a
  pair of lines: N-3.
- **§7 `verify --seat-lines` failures.** The new sentence agrees with
  "once every line has its own agreeing seed" and with the card-form
  departure paragraph. It overlaps the earlier fingerprint and
  letter failures: N-1.
- **Broken sentences.** None.

## Critical

None.

## Important

None.

## Minor

### M-1. §4 and §7a steps (4) mark old lines that no step of either wrote, and "the same way" names a marking the lines do not carry

- **Where:** §4 L5869-5872 and §7a L14066-14069: "and at every
  heir's kit the old set id and digest lines marked the same way
  (§5c ...)". §4 step (2) (L5866-5869) and §7a step (2)
  (L14061-14064) say only "put the new card and its plates in every
  kit" and run `verify`. §5c L7268-7273 says the new lines are written
  and the old ones marked 'old set <set id>' (no "keep until").
- **Why:**
  - A reader of §4 or §7a alone is told to mark old lines but never
    to write the new set id and digest lines, which are what the old
    ones are old against. The move steps of r138 M-2 fix (1) were
    meant to make the steps self-contained; they are so for the
    marking only.
  - "marked the same way" points at "old set <set id>: keep until
    `mr export` on it finds nothing", the full marking of the card
    and plates. §5c and the status entry (L3702, L3758) print the
    short form 'old set <set id>' for the lines. Two readings of one
    printed marking.
- **Fix:** (1) in §4 step (2) and §7a step (2) add after "in every
  kit": "(at every heir's kit, with its new set id and digest lines
  as the current ones, §5c *Moves, re-mints and labels*)". (2) In
  step (4) of both write "marked 'old set <set id>' (§5c ...)"
  instead of "marked the same way (§5c ...)".

### M-2. The order-of-a-move print has no numbered steps either, so "step (2)" there has nothing to refer to

- **Where:** §5c L7283-7290: the clause is "printed after the order
  of a move's step (4)", reading "the creator does step (2) and
  re-seals", and the new sentence rewords it "the creator does the
  step that puts the card in every kit and re-seals" for the history
  print only. §7 L11296-11302 prints the order of a move as "engrave,
  then every kit with `verify --digest` and `verify --keys`, then the
  sweep, then keep the old card, its plates and its extra plates
  marked until `mr export` on it finds nothing" (r32 M-1), with no
  numbers.
- **Why:** r138 N-2 found that "step (2)" has no referent in a print
  that numbers no steps. The fold fixed the history print and left
  the order of a move's own print, which §7 quotes with no numbers
  either (only §4 and §7a number theirs). The clause "printed after
  the order of a move's step (4)" has the same gap: the print's last
  clause is "then keep ...".
- **Fix:** in §5c write for both prints: "In both prints, which
  number no steps, the clause reads 'the creator does the step that
  puts the card in every kit and re-seals' for 'the creator does step
  (2) and re-seals' and is printed after the clause that keeps the old
  card". Or print numbers in the order-of-a-move print (the spec's
  own wording) and say so at L11296-11302. Update Build impact (5)
  (L3758-3762) to "in both prints".

## Nits

### N-1. The new `--seat-lines` failure overlaps the earlier ones

- **Where:** L12562-12566: "a line that no given seed agrees with
  fails, naming each seed of its letter, "seat @<i>: seed <n>
  derives another xpub ...".
- **Why:** L12547-12552 already fails a line whose letter has no
  given seed ("no given seed has this letter") and a line whose
  fingerprint no seed of its letter has (decided before any xpub is
  derived). With a fingerprint the line gets the fingerprint message,
  so the new message applies only to a line with no fingerprint (or a
  fingerprint that matches a seed that derives another xpub). The
  sentence does not say so, and "naming each seed" reads as one
  message per seed on a line.
- **Fix:** write "a line that gives no fingerprint, or whose
  fingerprint a seed has, and that no given seed agrees with fails
  once per seed of its letter, "seat @<i>: seed <n> ...", after the
  letter and fingerprint failures above".

### N-2. Build impact (4) quotes §7a's old words

- **Where:** L3703-3705: "§7a's "current recorded card digest"".
- **Why:** §7a now reads "recorded card digest for this card's set id
  (the current line, or the 'old set <set id>' line ...)" (L13872-
  13875, L13893-13896). The quotation is not in §7a.
- **Fix:** write "§7a's comparison with the kit's recorded card
  digest for the card's set id".

### N-3. §3 does not say a kit may hold two digest pairs

- **Where:** §3 L5326-5330 (the kit's notes as "two lines"); §7a
  L13872-13875, L13893-13896.
- **Why:** after a move a kit holds two pairs (current and 'old set
  <set id>'), and §7a speaks of "the 'old set <set id>' line" for
  what is two lines (set id and digest). §3, where the kit's lines
  are defined, never mentions the old pair.
- **Fix:** add to §3 after "(*default*, E29)": "; on a move the old
  pair stays beside the new, marked 'old set <set id>' (§5c *Moves,
  re-mints and labels*)", and in §7a write "the 'old set <set id>'
  digest line".

### N-4. A ragged short line at §5c L7274-7276

- **Where:** "`create` adds to the\n  printed order of\n  a move, and to".
- **Why:** the fold left a line of three words in a reflowed
  paragraph.
- **Fix:** reflow L7274-7278.

Counts (new findings): C / I / M / N = 0 / 0 / 2 / 4
