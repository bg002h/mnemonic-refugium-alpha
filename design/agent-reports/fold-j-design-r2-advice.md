# Fold J design r2: reviewer's recommendation on I-A, I-B, I-C

For the owner's ruling. Scope: the three r2 Importants only
(`fold-j-design-r2.md`, persisted at `0bbff467`). One recommendation each.

## I-A. A replaced hot seat: next child of the same parent — recommend (1)

**Recommend (1):** a `--replace` of the hot seat makes the **next free BIP-85
child of the same parent** (SPEC:17440-17448: indexes 0 … floor are used by
earlier or retired children; the stolen child is listed as tried with
`--hot-record <L>/<len>/<i>=<word>`), at the computed round; AT77 gets its
third form; `create` refuses the replacement when neither the parent seed
(`--hot-child <L>:<len>`, <L> in `--seeds`) nor the new child's record and
keys are given, naming them. The hot seat keeps its number and its parent's
letter.

Reasons:
- **Funds safety.** The thief holds the child's words, not the parent's: a
  hot device carries a BIP-85 child only, and a child cannot reach its parent.
  SPEC:27108-27121's recipe already keys the compromise on the device and the
  children that were on it, not on the parent. A new child is new entropy the
  thief never saw; the only thing that must not happen is the same child at
  a new round (every round of X is the thief's), which (1) rules out by
  construction.
- **Key reuse.** The 4-bit child index is on the card (its child entry), so
  `verify` and the kits can tell the old child from the new one, and the
  index floor stops the old child being reissued; today's `create` already
  refuses a used index. Nothing new to engrave: the parent's ms1 plate backs
  every child; the phone gets a child of the parent after the successor, as
  AT61 says, so the "own new seed for now" interim is unchanged.
- **Consistency.** The fold's `hot` row ("its parent is not" compromised),
  AT79 and "What it computes" all assume (1). J-F (the signer holding B was
  also the hot device) is the *parent* theft and stays `signer@<i>`, which
  adds the hot seat (AT40); (1) does not touch that path. In root mode the hot
  parent is a root child: (2) would make a phone theft a root-made-seat
  replacement, which under O22 ("one root backs the set") escalates to a new
  root or an ordinary seed replacing a root child, for an item that never
  held the parent.

What the user loses under (2), rejected: a letter (16 per set, AT17), a new
ms1 plate to engrave and carry, every shape that uses the parent swept and
registered again on every signer, and in root mode the O22 escalation above;
all for a theft that the spec's own recipe says did not reach the parent. The
one cost of (1): sixteen phone thefts exhaust the parent's child indexes
(SPEC:17446 then says "give another cold seed as parent"), which is the
spec's existing ceiling, not a new one.

## I-B. A seat on no given card: round 0 — recommend (1)

**Recommend (1):** a seat that no card given to the run carries (a seat the
room successor or the addendum adds) gets **round 0**; the J1 spec states it
in the rounds bullet and in §2.3 for addendum seats. `--round` stays refused
with `--supersedes`.

Reasons:
- **Why rounds exist.** A round moves a seed's key off a path an earlier card
  used for that seat (SPEC:12376-12380: a new round above every round an
  earlier card used for that seat). The path is `m/Pr'/coin'/(32·r + i)'`: a
  fresh seat number i has no earlier path in the chain, so round 0 at it
  collides with nothing. A seed moved to a new seat number keeps its old
  paths unused at the new i, so there is no key reuse either.
- **The sibling question, not the round, covers the one real risk.** A seed
  already used at that seat number on a card *not given* is exactly the
  sibling case (SPEC:12384-12388, `create` refuses a set id a sibling's
  equals, no override), and the answer is to give the card, not to type a
  round.
- **I6's point was that the user never types a round.** (2) reopens the
  typed-round path (wrong-path exports, a knob the kit notes must explain) and
  still needs a default when the flag is omitted, so (2) contains (1) and adds
  a way to get it wrong. The hot seat needs no exception: its key is derived.

What the user loses under (2), rejected: nothing they need; the only case a
typed round would serve is one the sibling check already refuses. What (1)
costs: nothing; AT76 prints `(32·0 + i)'` for the new seat and AT78 covers it.

## I-C. AT21 option (2): the room successor seats the new person — recommend (a)

**Recommend (a):** option (2) is a **room successor** with `--root -
--root-first-card`, whose `--shapes` file adds the new person's seat as a
child of the new root; AT21 (2) ends "`mr create --supersedes <card strings>
<chain flags> --room 16 --root - --root-first-card --replace @<i> … --replace
@<j> --shapes <file>`, the new person's seat a child of root <n+1> in
<file>". Option (1) stays the recommended route for one person.

Reasons:
- **It is the only route that does what (2) says.** A root makes seeds at its
  first card only (AT21's first sentence; SPEC:14036-14043); `--root-first-
  card` makes the successor that card, so the new person's seed can be the new
  root's there and nowhere later. The folded route (carry-over, then an
  addendum) leaves the new person on an ordinary seed, which option (1) gives
  for free: a full move bought nothing.
- **Consistency.** Replacing every root-made seat is "in effect a new seed
  set" (§4.1 threat table, R-Q12); the design's vehicle for a full move is
  the room successor (J-D2), which the fold's I7 bullet lets add seats and
  shapes; AT23 as folded ("a new root joins a set only on a successor that
  replaces every seat the old root made") holds, since a room successor
  changes every seat; "one root backs the set" (O22, J-F4) holds, since the
  old root's seats are all replaced and the new seat is the new root's.
  T21's room-successor clause (F3 step 1) and T10 already cover it.
- **Funds safety.** Same sweeps as the folded route for every shape that uses
  a root-made seat (nearly all, in a root-mode set), with the new root's
  plate engraved once, after `create` accepts the words, as today.

What the user loses under (a) versus the folded route: a shape that uses
ordinary seeds only is swept instead of carried, and each ordinary-seed holder
exports once at a new path and gets a new mk1 plate — the room-successor
cost the owner accepted at J-D2, and in a root-mode set such shapes are rare.
What the user loses under (b), rejected: the new person's root-made seat,
which is the reason they typed `--root`; (b) would have to tell them so in
the refusal, at which point (2) is no longer an option for adding a person.
