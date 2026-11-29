# REVIEW-mr1-r141 — the r140 fold

## Scope

- **The fix.** I read `git diff 5dfbab8a..4d70f0b5 --
  design/SPEC_refugium_mr1.md` (commit 4d70f0b5) against every r140
  item and its proposed fix.
- **Consistency.** I checked the new texts against §3's digest lines
  (L5349-5357), §4's order of a move (L5876-5902), §5c *Moves,
  re-mints and labels* (L7283-7318), the printed order of a move and
  the hot-child history print (L8693-8700, L11324-11337, L11910-11914),
  §7 `verify --seat-lines` (L12586-12594), §7a (L13900-13903,
  L13921-13925, L14082-14102) and the status entry's Build impact
  (L3757-3786).
- **Attribution.** The added lines contain no "owner", "ruling" or
  "operator" (grep over the diff's added lines). The new clauses are
  marked *default* with the review item. Nothing of Claude's is called
  the owner's.
- **Line lengths.** No added line is over 78 characters (checked by
  script). No model ID appears.
- **Line numbers** are those of the spec at 4d70f0b5.

## Verdict on r140

| r140 | Verdict | Where at 4d70f0b5 |
|------|---------|-------------------|
| M-1 | Fixed in §3, §4 (steps 2 and 4), §5c and §7a (steps 2 and 4): every kit takes the new pair and marks the old one; the seat-key lines stay an heir's kit's. Residual: M-1 below (the printed move line and Build impact (5) still carry the heir-kit clause only). | L5353-5357; L5877-5894; L7293-7302; L14082-14100 |
| N-1 | Fixed: the sentence now says "once for the seed its fingerprint picks, or, on a line without one, once per seed of its letter", after the letter and fingerprint failures; the doubled "as above" clause is gone. | L12586-12594 |
| N-2 | Fixed: both step (2)s name the seat-key lines at a sealed or executor-mode heir's kit. | L5878-5880; L14084-14086 |
| N-3 | Mostly fixed; one short line is left, N-1 below. | L5897-5898 |

## Checks asked for

- **§3, §4, §5c, §7a against each other.** §3 (every kit's new pair
  current, old pair beside it), §4 steps (2) and (4), §5c and §7a steps
  (2) and (4) now say the same thing, and §7a's recovery comparison
  (L13902, L13923: the current line, or the 'old set <set id>' line for
  a kept old card) works at every kit. No contradiction among them.
- **§4 order of a move.** Step (2) writes the new lines, step (4) marks
  the old ones. Sound.
- **§5c.** "the seat-key lines are an heir's kit's alone" agrees with
  the §7 placement rule (L11791-11792, seat-key lines in a sealed or
  executor-mode heir's kit).
- **§7 kits and the printed move line.** The print does not say what
  the new §3/§4/§5c text says for kits without an heir: M-1.
- **Status entry's Build impact.** It does not list the every-kit
  lines: M-1.
- **§7 `verify --seat-lines`.** Reads correctly; the skip and the
  failure no longer overlap. Nothing to fix.
- **Broken sentences, attribution.** None.

## Critical

None.

## Important

None.

## Minor

### M-1. The printed move line and Build impact (5) still carry the heir-kit clause only; the every-kit lines are specified but never printed

- **Where:** §5c L7303-7312 (the printed clause, "when the run has
  such an heir ..."); the printed order of a move L11324-11329 and its
  step (2) text L11910-11914 ("put the new card and its plates in
  every kit, and its extra plates at their places, and run ..."); the
  hot-child history print L8693-8700 and L11332-11337; Build impact (5)
  L3774-3780; the status entry's r140 sentence L3749-3755 ("on a move
  every kit ... takes the new set id and digest lines at step (2) and
  marks its old ones at step (4)").
- **Why:** r140 M-1 made it a rule for **every** kit (§3, §4, §5c, §7a)
  to take the new set id and digest lines and to mark the old ones
  'old set <set id>'. The only text `create` prints about this is the
  clause "at each such heir's kit, write the new set id, digest and
  seat-key lines, and mark the old ... lines", printed only "when the
  run has such an heir". A run with no heir, and the owner's own kits
  in any run, get no printed line, and §7's quoted step (2)
  (L11910-11914) says nothing of the lines. The rule is then a spec
  rule the build does not print or write, which is the contradiction
  the status entry's Build impact list exists to prevent: the build
  reads (5) and prints the heir clause alone, so the kit lines'
  marking at non-heir kits is never prompted and §7a's recovery
  comparison finds no 'old set' line there.
- **Fix:** (a) in §5c, say the printed order of a move and the history
  print add, for every run, "write each kit's new set id and digest
  lines as its current ones, and mark its old set id and digest lines
  'old set <set id>' while the old card stays" (the heir clause then
  adds only the seat-key lines and the sealing words), or say plainly
  that the marking at non-heir kits is by §4 alone and not printed. (b)
  Make §7's quoted step (2) (L11910-11914) agree, adding "with the
  kit's new set id and digest lines as its current ones". (c) Add to
  Build impact (5) "(and, in every run, the every-kit set id and digest
  lines of step (2) and the 'old set <set id>' marking of step (4))",
  or, if (a)'s second form is chosen, name in Build impact that the
  build prints nothing for them. (d) State in the same text whether the
  new pair is written by hand (the owner copies it from `create`'s
  printed set id and digest, §3) or printed by `create` in each kit's
  notes, so the build knows whether to write it.

## Nits

### N-1. The reflow left a short line in §4

- **Where:** §4 L5897-5898 ("sweep before step (2) leaves any kit not
  yet updated" then "holding only a card whose funds are gone. §7a's
  migration inside the"); likewise the added lines L5877-5878-style
  fragment "verify --digest <new digest>` and `mr verify --keys` (with"
  at §7a L14090-14091 (61 columns).
- **Why:** the same ragged-line defect r139 N-4 and r140 N-3 named.
- **Fix:** reflow those two paragraphs to 78 columns.

### N-2. The PR 31 Build-impact paragraph still says "every heir's kit"

- **Where:** L3702-3706 ("on a move every heir's kit, sealed or
  executor-mode, gets the new set id and digest lines as its current
  ones, keeping the old ones marked ...") and L3739-3746 (r138 and r139
  folds, "at every heir's kit").
- **Why:** those are history of what earlier folds said, but L3702-3706
  is the PR 31 entry's present-tense claim and now conflicts with the
  r140 sentence in the same entry (every kit).
- **Fix:** add "(every kit, from r140 M-1)" after "every heir's kit" at
  L3702-3706, or word it "every kit, an heir's included".

Counts (new findings): C / I / M / N = 0 / 0 / 1 / 2
