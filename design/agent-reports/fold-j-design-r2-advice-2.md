# Fold J design r2: reviewer's answer to the fold author's two I-A stop questions

For the owner's ruling. Inputs: `fold-j-design-r2-fold-stop.md` (persisted
at `2690aa7a`), the spec lines it cites, re-read at this head. Scope: the
two questions only.

**Neither changes the I-A conclusion** (a stolen phone is answered by the
next child of the same parent, never by replacing the parent, never by the
same child at a new round). Both change the mechanism my r2 Fix and advice
named, and in both the author's reading of the spec is right and mine was
wrong.

## Question 1: how the stolen child is listed — agree, with one scope line

**Agree** with the author: the `--supersedes` card is a hot-child history
input (a J1 spec item, beside `--sibling`, `--bundle-card`, `--retire-child`,
`--first-hot-child`, SPEC:17200-17210); the stolen child is treated as a
`--compromised` card's child is, i.e. **retired**, not merely "at the floor";
`--retire-child <L>/<len>/<i>` names every other child on the stolen device's
line and on each synced device's or backup's line (§7a step (3),
SPEC:17296-17300); `--hot-record` keeps its spec meaning (the new child's
record with `--hot-key`, in a run without seed L; extra values are children
tried and not used, SPEC:18166-18170). My "list the stolen child with
`--hot-record`" is refused beside seed L (SPEC:17832-17834) and, in a run
without L, would record the stolen child as "tried", so it is withdrawn.

Reasons:
- **Funds safety turns on "retired", not "floor".** A card given as plain
  history leaves its child *at* the floor, where `--hot-on` may still take
  it; a retired index blocks `--hot-on` (SPEC:17273-17279, "a stolen index
  must block `--hot-on`"). The `--supersedes` card after a phone theft is the
  newest card with the stolen child, so the premise of SPEC:17280-17296 (the
  newest card carries the whole history) holds, and retiring its child plus
  `--retire-child` for the device's other children puts the replacement
  above every lost child "whatever the newest card given", which is exactly
  §7a's post-theft rule.
- **Runnable as printed.** `--hot-child <L>:<len>` with L in `--seeds` (or
  the new child's `--hot-record` and `--hot-key` without L), plus
  `--retire-child`, are all today's `create` flags with their spec meanings;
  nothing new is parsed. AT47's hot-seat line as the author drafts it is the
  command the user can run.

One line to add, so the rule does not reach a non-theft successor: the
`--supersedes` card's child is **retired only when the hot seat is in
`--replace`**. A carry-over successor that does not replace the hot seat,
and a room successor that does not, carry the child entry unchanged (the
room successor gives it a new round only, which is safe when the device was
not lost). So `--replace @<hot>` is always a **new child**; there is no
privacy replacement of the hot seat, and a round-only change of it comes
only with a room successor that does not `--replace` it. That also removes
the I-A failure's root: no reading of `--replace @<hot>` keeps the stolen
child.

## Question 2: the hot seat's letter — agree

**Agree**: the hot seat's letter on the seat map is the child's own letter
(SPEC:17692-17693, 17030, 14163); my r2 and advice-1 wording "its parent's
letter" was wrong (SPEC:17650's "its letter" is the hot entry's parent
letter, not the seat map's). So the new child gives the hot seat a new
letter; in a successor run the child search counts as taken every letter any
card given to the run names (O11, R-Q10), so the stolen child's letter is
never reused while the chain's cards are kept; §2.1's privacy-versus-seed
letter rule skips the hot seat (its letter is computed from the child's word
1, so `--seeds`/`--word1` are never asked for it); AT77's third form names
both letters as the author drafts it.

Reasons:
- **Key reuse and the walk.** With the child's letter in the chain-wide
  "used" set, AT15/AT17 and the kit's letter lines treat the stolen child
  like any retired seed, which is what R-Q10 ("a new seed always gets a fresh
  letter") wants; the stolen child *is* a seed of the card (SPEC:17691 "the
  child is its own seed here").
- **One correction to my advice-1 reasons, not to its conclusion.** I said
  option (1) costs no letter; it costs one of the 16 (the new child's),
  because the child's letter must be free among the parent's own, every
  seat's and every given card's letters (SPEC:17030-17034). Option (2) costs
  that letter *and* the parent's replacement letter, plate and sweeps, so
  (1) still dominates. The only new ceiling is SPEC:17033's own: when no
  child of L at either length has a free letter, `create` says "give another
  cold seed as parent", which is where (2) begins, chosen by the user, not
  forced on them.
- **Texts that name the hot seat's letter** (AT45's label "COMPROMISED SEAT
  @<i> (letter <L>)", AT50, AT76's exclusion, AT77) all read correctly with
  the child's letter; nothing else in the fold keyed on the parent's letter
  for the hot seat.

## Net effect on the I-A fold

The I-A ruling folds as: `--replace @<hot>` = the next free child of the same
parent, at a letter free chain-wide, at the computed round; the
`--supersedes` card is a history input whose child is retired under that
`--replace`; `--retire-child` for the device's other children; `--hot-record`
unchanged; AT77 third form with both letters; AT47's hot line as the author
drafts it; AT61 gains "or, when only the phone was taken, the next child of
<L>, which the successor makes".
