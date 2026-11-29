# REVIEW-mr1-r110 — heir card modes, Important re-check

Counts (new findings): C / I / M / N = 0 / 0 / 5 / 3

Scope: (1) r109 I-1 … I-5 against `git diff 5e75236e..1f27be51` and the
surrounding spec; (2) the whole heir-card-modes fold, `git diff
7433a917..1f27be51 -- design/SPEC_refugium_mr1.md`, checked fresh for new
Critical or Important problems. r109's Minors and Nits (M-1 … M-7,
N-1 … N-3) are deferred by design and are not repeated here; none has
become Important. Line numbers are 1f27be51's.

## r109 Importants: verdicts

| r109 item | Fix at | Verdict | Notes |
|---|---|---|---|
| I-1 lifecycle at sealed / executor kits | §5c *Moves, re-mints and labels* 6766-6785; cited from §4 5447-5449, §7a 13247-13249, compromise label 13433-13434 | **Resolved** | One rule covers moves, re-mints and labels. It covers the creator's checks before sealing, the new bag and its serial, the old card kept in a bag until `export` finds nothing, labels on the bag, new seat lines checked with `--seat-lines`, executor kits taking the card, and a line added to `create`'s printed order of a move. "A move is on new rounds" agrees with §7a step (1) and 10676. Residual gaps are Minor: M-1 (the hot-child history print) and M-2 (the re-mint sheet). |
| I-2 `upgrade`: md1 copy and old plates outside the bag | §6 9473-9479 | **Resolved** | The md1 copy and loose mk1 plates go into the bag or to the executor's kit, and `upgrade` prints this. Wording issues are Minor (M-3). |
| I-3 hot child outside the bag | §5c 6734, 6746-6753 | **Resolved** | The claim is narrowed to "a member of the set". The warning is in both verbs and marked *default*. The parenthetical "an heir never lists the hot child's parent" is correct: `create` refuses it with no override (refusal list 6950, hot seat 8597-8602, 10873, §1a 3819), and §5c applies the parent rules to both verbs. The cross-reference direction is a Nit (N-1). |
| I-4 executor mode and the "missing seed's kit" redundancy | §5c 6887-6892 | **Resolved** | The text now names the executor's kit as the holder of every xpub. That kit is a helper kit, so it holds an mk1 plate for every seat. Redundancy matches the old spec: creator's kit plus one other kit, as before with the heir's kit. The sealed-bag half of r109's fix ("a sealed bag must be opened for it") is still missing; this is Minor (M-4). |
| I-5 `--seat-lines` and the hot seat | §7 11797-11802 | **Resolved** | The hot child's own words, which have no passphrase, now satisfy the hot seat's line. Since an heir never lists the parent, the parent-with-passphrase case never reaches `--seat-lines`. How the child is matched to the line is still underspecified (Minor M-5, which extends deferred r109 M-2). |

## New findings

No Critical or Important issues. The whole fold is faithful to both
rulings:
- `sealed` is the default, all three modes are offered per heir, and
  co-signer and creator plates are unchanged.
- "Seed-only check" holds: the heir's check reads no card, and the seat
  lines show only xpubs the heir's own seeds derive.
- The creator verifies the whole card, with each bag's plates, before
  sealing (§6 9499-9502, 9530-9532).

I looked for privacy holes in the kit-note lines printed outside the
bag in a sealed heir kit. These are:
- the set id and digest lines and the network line;
- "member (E, 0) … @1 from height";
- the origin paths;
- the parent-plate line, the sibling lines and the block table;
- the spending cost and the migrate-on-spend advice.

None of these carries another seat's xpub, so none finds a member. The
re-mint lines, which do name every seat's key, are inside the bag
(11003-11005).

I also checked recovery when the executor's kit is lost. The heir can
still recover with another kit's card and plates, and the spec says so
(3533-3535, 6757-6758).

### Minor

**M-1. The hot-child history print may lack the sealed/executor
addition.**
Lines 8178-8182 and 10671-10675 ("If you are moving from it, follow the
order of a move: engrave, then every kit with `verify --digest` and
`verify --keys` …"), against 6782-6785.
Problem: the rule adds its line "to the printed order of a move". This
is the print for `--sibling` on shared paths (10663, 11167). It is not
clear whether the line is also added to the history print, which
describes a move in the same words.
Fix: in 6782, write "to the printed order of a move, and to the
hot-child history print's 'follow the order of a move' (§5c, §7)".

**M-2. The move rule does not say what happens to the re-mint sheet.**
Lines 6772-6775.
Problem: the rule says the creator "puts the new card and its plates
in a new bag". The new set's re-mint lines name every seat's new key,
and §7 (11003-11005) puts them inside the bag. The rule does not
mention them, and does not say whether the old set's sheet stays with
the old card.
Fix: write "the new card, its plates and its re-mint sheet", and "an
old card, with its plates and re-mint sheet, …".

**M-3. Wording in the `upgrade` md1 bullet.**
Lines 9470-9479.
Problem:
- (a) The bullet's own list still says to "replace" every heir's md1
  copy "with the `mr1` card". For an executor-mode heir, that gives the
  heir the card.
- (b) "Until then … goes into that heir's bag" puts the md1 into a bag
  that is sealed only after `mr verify` passes. Once verify passes, the
  md1 is retired. So the md1 never needs to sit in a sealed bag, and
  retiring it from a sealed bag would mean opening the bag.
- (c) It is unclear whether "in a sealed or executor-mode heir's kit"
  also qualifies "an heir's md1 copy".

Fix: write "every copy of the md1 card … replace them with the `mr1`
card (for a sealed heir inside the bag, for an executor-mode heir in the
executor's kit)". Then write "a sealed or executor-mode heir's md1 copy
and any loose mk1 plate leave the heir's hands at once: into the open
bag until `mr verify` passes and the md1 is retired before sealing, or
to the executor's kit".

**M-4. A sealed heir as the only other holder of every xpub.**
Lines 6883-6892.
Problem: in the sentence "the creator's own kit then needs that plate
from that kit", the plate sits inside a sealed heir's bag. The fix for
r109 I-4 covered executor mode but not this half.
Fix: add "(from a sealed heir's kit by opening its bag and re-sealing
it, §5c *Heir card modes*)".

**M-5. How the hot child is matched to the hot seat's line.**
Lines 6797-6798 and 11797-11806.
Problem: the hot seat's line reads "seat @<h> (hot child <len>/<i> of
seed <P>): …" and prints no letter for the child. Yet the run "takes
the given seed of the line's letter (by word 1)". The failure "seat
@<i>, letter <L>: no given seed has this letter" is therefore undefined
for that line. Separately, the I-3 warning says "watch", but a kit
holding the child's ms1 plate can **spend** the cheap hot wallet. The
existing kit note says so ("spends … the cheap hot wallet today").
Fix: print the child's letter on the hot seat's line ("seat @<h> (hot
child <len>/<i> of seed <P>, letter <C>): …"), and match by it. In
6752, write "it can watch and spend the cheap hot wallet without
opening the bag".

### Nits

**N-1.** Line 6747: "an heir never lists the hot child's parent,
above". The refusal is below this point (6950, 8597). §1a has it at
3819. Write "(refused, below)".

**N-2.** Lines 6786-6787 contain two blank lines. Line 11798 ("    seat.
For each line …") picked up a four-space indent unlike the lines around
it. Line 5452 is 84 characters long. Re-wrap.

**N-3.** Line 6796 ("the hot seat when the role lists its parent or
`hot`") and the "or a seed of the parent's letter" branch at 11800-11802
describe a case `create` and `upgrade` refuse for heirs. Seat lines are
printed only in heir kits. Drop the parent branch, or mark it as never
reached.
