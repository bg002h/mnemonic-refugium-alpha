# REVIEW-mr1-r142 — the r141 fold

## Scope

- **The fix.** I read `git diff 4d70f0b5..ff3a75d4 --
  design/SPEC_refugium_mr1.md` (commits 2354a9e9 and ff3a75d4) against
  every r141 item and its proposed fix.
- **Consistency.** I checked the new texts against §3's digest lines
  (L5359-5381), §4's order of a move (L5876-5912), §5c *Moves,
  re-mints and labels* (L7289-7341), §7's printed move text and step
  (2) (L11324-11329, L11926-11935), §7a's "Moving to a new set"
  (L14100-14125) and the status entry's Build impact (L3757-3796).
- **Attribution.** The added lines contain no "owner", "ruling" or
  "operator" (grep over the diff's added lines). The new clauses are
  marked *default* with the review item. Nothing of Claude's is called
  the owner's.
- **Line lengths.** No added line is over 78 characters (checked by
  script over the diff). No model ID appears.
- **Line numbers** are those of the spec at ff3a75d4.

## Verdict on r141

| r141 | Verdict | Where at ff3a75d4 |
|------|---------|-------------------|
| M-1 (a) | Fixed: §5c now has both prints carry, in every move run, "at every kit, write the new set id and digest lines, and mark the old ones 'old set <set id>' while the old card stays", the heir clause keeping the seat-key lines and the sealing words only. | L7319-7333 |
| M-1 (b) | Fixed: §7's quoted step (2) reads "with the kit's new set id and digest lines as its current ones". §4 and §7a step (2) say the same. | L11927-11931; L5889-5891; L14104-14106 |
| M-1 (c) | Fixed: Build impact (5) names the every-kit clause, the heir clause, and step (2)'s added words, and they match §5c word for word. | L3779-3796 |
| M-1 (d) | Fixed: §5c says the new pair is the one `create` prints in each kit's notes (§3), which the creator writes, and the old pair is marked by hand. | L7316-7318 |
| N-1 | Fixed: the §4 and §7a paragraphs are reflowed. | L5906-5912; L14108-14112 |
| N-2 | Fixed: the PR 31 clause reads "every kit, an heir's sealed or executor-mode kit included (every kit from r140 M-1)". | L3703-3708 |

## Checks asked for

- **§3, §4, §5c, §7a against each other.** The new pair is current at
  every kit, the old pair marked at step (4), the seat-key lines an
  heir's kit's alone: the same in all four. No contradiction.
- **§5c's numbering follow-up.** §5c no longer says the order of a
  move's print numbers no steps; it says the clause takes the stepless
  words in both prints, so one clause reads the same in each. §7
  quotes step (2) as numbered, so the two agree.
- **Build impact (5).** Consistent with §5c's printed texts, including
  the placement "after the clause that keeps the old card".
- **Broken sentences.** None; (5) parses, though it is long.
- **Attribution, line lengths.** Clean.

## Critical

None.

## Important

None.

## Minor

None.

## Nits

### N-1. In the numbered print the every-kit clause says "write" the new lines a second time

- **Where:** §5c L7319-7323 (the every-kit clause, "write the new set
  id and digest lines", printed after the clause that keeps the old
  card) against §7's quoted step (2) L11927-11931 and §4 step (2)
  L5889-5891 (the new lines are written at step (2)); Build impact (5)
  L3779-3796.
- **Why:** In the order of a move, step (2) already has the creator
  put the kit's new set id and digest lines in as current, before
  `verify`, and the every-kit clause, printed after step (4)'s keeping
  of the old card, says to write them again. A reader of the print
  could take it as a second write, or as the lines being written only
  after the sweep. In the hot-child history print, which has no steps,
  the "write" is needed. Harmless but not the same instruction twice.
- **Fix:** In §5c and Build impact (5), word the clause so it holds in
  both prints: "at every kit, the new set id and digest lines are its
  current ones (step (2) in the order of a move), and mark the old ones
  'old set <set id>' while the old card stays". Or say in §5c that in
  the order of a move the clause's "write" is step (2)'s, not a second
  write.

Counts (new findings): C / I / M / N = 0 / 0 / 0 / 1
