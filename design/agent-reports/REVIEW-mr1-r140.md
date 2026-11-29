# REVIEW-mr1-r140 — the r139 fold

## Scope

- **The fix.** I read `git diff 6b1d1b58..5dfbab8a --
  design/SPEC_refugium_mr1.md` (commit 5dfbab8a) against every r139
  item and its proposed fix.
- **Consistency.** I checked the new texts against §3's digest lines
  (L5343-5356), §4's order of a move (L5868-5893), §5c *Moves,
  re-mints and labels* (L7283-7308), the two hot-child history prints
  (L8680-8690, L11320-11330), the order-of-a-move print (L11293-11300),
  §7 `verify --seat-lines` (L12548-12600) and §7a (L13890-13920,
  L14072-14100).
- **Attribution.** The added lines contain no "owner", "ruling" or
  "operator" (grep over the diff's added lines). The new clauses are
  marked *default* with the review item. Nothing of Claude's is called
  the owner's.
- **Line lengths.** No added line is over 78 characters (checked by
  script). No model ID appears.
- **Line numbers** are those of the spec at 5dfbab8a.

## Verdict on r139

| r139 | Verdict | Where at 5dfbab8a |
|------|---------|-------------------|
| M-1 | Fixed as proposed: both step (2)s write the new lines at every heir's kit, both step (4)s and §5c say the short 'old set <set id>'. Residual: M-1 below (heir's kits only, against §3), N-2 (seat-key lines). | L5869-5872, L5883-5886; L14076-14079, L14090-14093; L7287-7292 |
| M-2 | Fixed: "In both prints, which number no steps", placed after the clause that keeps the old card; Build impact (5) agrees. | L7303-7308; L3765-3771 |
| N-1 | Fixed in scope, with a new defect: N-1 below. | L12579-12587 |
| N-2 | Fixed: Build impact (4) quotes no §7a words. | L3702-3706 |
| N-3 | Fixed: §3 names the old pair and §7a says "digest line". Residual: M-1 below. | L5346-5348; L13895, L13916 |
| N-4 | Not fixed: the reflow left new short lines, N-3 below. | L7294-7308 |

## Checks asked for

- **§3 kit digest lines against §4 and §5c.** §3 now says that on a
  move the old pair stays beside the new in "each kit". §4 step (4),
  §5c and §7a mark old lines only "at every heir's kit": M-1.
- **§4 steps (2) and (4).** Step (2) writes the new lines and step (4)
  marks the old ones; no contradiction between them.
- **§5c moves, heir card modes and both prints.** The executor-mode
  paragraph (kit holds no card) and the move paragraph still agree.
  The clause text keeps "step (2)" and the paragraph says the stepless
  prints reword it; no contradiction.
- **§7 kits and §7a recovery.** The digest comparison for "the current
  line, or the 'old set <set id>' digest line" works with §3 once M-1
  is fixed.
- **§7 `verify --seat-lines` failures order.** The new "after the
  letter and fingerprint failures above" gives an order, but the
  sentence overlaps "as above" and names the wrong seeds: N-1.
- **Broken sentences.** None.

## Critical

None.

## Important

None.

## Minor

### M-1. §3 puts the old pair in "each kit"; §4, §5c and §7a mark old lines at heirs' kits only

- **Where:** §3 L5343-5348 ("the owner records it in every kit ...;
  on a move the old pair stays beside the new, marked 'old set <set
  id>'"); §4 L5883-5886 and §7a L14090-14093 ("at every heir's kit the
  old set id and digest lines marked ..."); §5c L7287-7292 ("At every
  heir's kit ..."). §4 step (4) keeps the old card in **every** kit.
- **Why:** the owner's own kits also hold a set id and digest line
  (§3), and after step (4) they also hold the old card. §3 says all kits
  keep the old pair; §4 step (2) and (4), §7a and §5c write and mark
  the lines only at heirs' kits. A reader of §4 does not know what to
  do with the owner's own kits' lines. §7a's recovery check ("the
  kit's recorded card digest for this card's set id ... the 'old set'
  digest line for a kept old card") would then fail to find the old
  digest at such a kit, and the old card there would read as a
  mismatch.
- **Fix:** in §4 steps (2) and (4), §7a steps (2) and (4) and §5c write
  "at every kit" in place of "at every heir's kit" (the sealed and
  executor-mode cases stay in §5c), or, if only heirs' kits hold
  digest lines, write in §3 "in every heir's kit" for the old pair and
  say where the owner's own kits keep theirs.

## Nits

### N-1. The new `--seat-lines` sentence names seeds the fingerprint excluded and doubles "as above"

- **Where:** L12579-12587: "a line that gives no fingerprint, or
  whose fingerprint a seed has, and that no given seed agrees with
  fails once per seed of its letter".
- **Why:** (1) for a line whose fingerprint a seed has, the
  fingerprint picks that one seed (L12559-12561), so "once per seed of
  its letter" blames seeds the line's fingerprint ruled out. (2) the
  clause before it, "a seed that is the only one a line can take ...
  and derives another xpub still fails that line, as above", is the
  same case when one seed qualifies, with the same message.
- **Fix:** write "a line that no given seed agrees with fails once for
  the seed its fingerprint picks, or, on a line without one, once per
  seed of its letter, "seat @<i>: seed <n> derives another xpub ...",
  after the letter and fingerprint failures above", and drop the
  separate "still fails that line, as above" clause or join them with
  "that is,".

### N-2. Step (2) names the set id and digest lines, §5c's clause adds the seat-key lines

- **Where:** §4 L5869-5872 and §7a L14076-14079 ("its new set id and
  digest lines as the current ones") against §5c's printed clause
  (L7298-7300: "write the new set id, digest and seat-key lines").
- **Why:** a heir's kit also gets new seat-key lines on a move (§5c
  L7283-7287, "a move is on new rounds, so every seat-key line
  changes"). The steps that r139 M-1 made self-contained omit them.
- **Fix:** write "its new set id, digest and seat-key lines as the
  current ones" in both step (2)s.

### N-3. The reflow of r139 N-4 left new short lines

- **Where:** §5c L7294-7295 (`when the run has such an heir, "at a`),
  L7305 (`` `mr-spec-pr31-build-defaults` (8)). In ``), L7308 (`M-2).`);
  §4 L5886-5887 (`finds` alone) and §7a L14093-14094 (`old card`).
- **Why:** the same ragged-line defect r139 N-4 named.
- **Fix:** reflow those paragraphs to 78 columns.

Counts (new findings): C / I / M / N = 0 / 0 / 1 / 3
