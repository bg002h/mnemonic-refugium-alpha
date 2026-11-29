# Fold J design note: pre-spec review r3 (scoped to the r2 fold)

**Counts: 1 Critical / 1 Important / 8 Minor / 3 Nit.**

Artifact: `design/DESIGN_fold_J.md` at `a3581f6f` (fold `31e5e566`,
FOLLOWUPS `a3581f6f`; branch `spec/fold-j`, head `a8e825ee`). Diff
reviewed: `git diff 8da441ce a3581f6f`. Inputs: `fold-j-design-r2.md`,
`-advice.md`, `-advice-2.md`, `-advice-3.md`, `-fold-stop.md`,
`-fold-stop-2.md`, `-fold.md`. Normative: `design/SPEC_refugium_mr1.md`
(line numbers at this head). Rulings and advice texts were not
relitigated. AT-id contiguity and the flag check were taken as
machine-verified.

**Fidelity.** Every accepted text is in the note verbatim: §2.1 "A
replaced hot seat" (advice-2 and advice-3 Q3), AT47 (advice-3 Q2), AT61
and the §4.2 hot bullet (Q1), AT80 (Q4), AT21 (2) and §3.1 (Q5), the
three mirrors (Q6), AT77's third form (stop 2), I-B in §2.1 and §2.3,
and the `--round`/`--addendum-to` conflict. Greps for the old rules find
nothing left: "Never take another child" survives only inside AT61's
conditional, no text gives the hot seat its parent's letter, `--round`
appears only in its two refusals, and AT21 no longer has a carry-over
route. Both blocking findings are in cases the rulings did not reach.
Both come from the hot-seat rule the fold wrote, which is
unconditional.

---

## Critical

### C-1. A replaced hot seat is always "a new child of the same parent", so when the parent is stolen the successor's hot seat is a child of the stolen seed (from 31e5e566)

**Where.**
- §2.1 "A replaced hot seat" (design 241-245): "A `--replace` of the hot
  seat … is a **new hot child of the same parent** … The parent seed is
  not replaced. So `--replace @<hot>` is always a new child".
- AT47's hot addition (1529): "the successor takes the next hot child of
  <L> for seat @<h>: give `--hot-child <L>:<len>`, with seed <L> in
  `--seeds` …".
- AT80 (1562): "the successor takes the next hot child of seed <L>".
- AT77's third form (1559): "child <len>/<j> of <L> … replaces child
  <len>/<j'>".
- The texts that disagree: AT61 (1543) "If seed <L> itself may have been
  taken, never take another child of <L> …: after the successor, make
  it a child of <L>'s replacement"; §4.2 procedure 2's hot bullet
  (1037-1042); §4.1 (978-986), where every BIP-85 child of a compromised
  seed is compromised and "replacing every root-made seat" includes the
  hot seat; procedure 3 step 3 (1062).

**Literal failing case: walk J-F, "Alice's signer was also the hot
device", or simply her signer holding B where B is the hot parent.**
1. She runs `mr lost-or-stolen CARD signer@0 --held …`.
2. "What it computes" (1227-1229) adds the hot seat, because its parent
   is among the thief's keys. AT41 says "make a successor replacing
   seats @0, @<h>".
3. AT47 prints the cold text for @0 (fresh letter Q). For @<h> it prints
   the hot line with <L> = the hot seat's parent = **B**, the stolen
   seed: "give `--hot-child B:<len>`, with seed B in `--seeds` …".
4. §2.1 makes the same reading: "the same parent", and "the parent seed
   is not replaced".

The successor's hot seat is then BIP-85 child j of B. SPEC §4.1 as the
note adopts it (978-980) and SPEC:27108-27121 both say a thief holding
B derives every child of B. The hot seat passes the hot-seat test (one
branch whose only key it is), so the thief alone spends the swept
shape's hot path on the new card. That is a stolen key that still spends
on a card AT8/AT9 report as the completed move.

The same reading is reached by walk J-E and procedure 3, with the root
plate stolen and B root-made:
- Step 3 replaces the hot seat by name ("the hot seat whose parent the
  root made included").
- §2.1 makes its replacement a new child of root-made B, which the
  thief derives from the root.
- AT21 (2) reaches it too in a root-mode set whose hot parent is
  root-made. There is no theft in that case, but the result is a hot
  child of a seed the same run replaces.

If instead `create` refuses B because B now fills no seat on the
successor (SPEC:17648-17651: a parent that fills no seat needs a role
listing it), then AT47 prints a command that cannot run, with no
refusal text in §7.2.

Before the fold, this case read as the same child at a new round
(29bb2bba's privacy reading), which is also the thief's. The fold fixed
the `hot` case and wrote the rule without a condition. Advice-1's own
scope statement says J-F "stays `signer@<i>` … (1) does not touch that
path". AT61, as ruled, already separates the two cases. The §2.1 rule,
AT47, AT80 and AT77 do not.

**Fix.** The same-parent rule is not withdrawn, only scoped. The
owner's AT61 split carried into §2.1 and the rows:
- **§2.1, after "the next free index … at the computed round", add:**
  "This holds when the hot parent's seat is not replaced in the same
  run (`hot`). When it is (the parent's seed is compromised: `@<i>`,
  `ms1@<i>`, `signer@<i>` of the parent's seat, or `root` with a
  root-made parent), the hot seat's new child is a child of the parent
  seat's replacement seed <L'>, with `--hot-child <L'>:<len>`, <L'> in
  `--seeds` (its key by `--keys` as every cold seat's), and
  `--first-hot-child <L'>` as its history input. `create` refuses a
  `--hot-child` whose letter is neither the hot parent's (parent kept)
  nor that seat's replacement's (parent replaced), naming the one it
  takes."
- **Replace** "The parent seed is not replaced" with "The parent seed
  is replaced only when its own seat is".
- **AT47's hot line:** "<L>" is "the hot parent's letter on the
  successor (the replacement's fresh letter when the parent's seat is
  replaced)". In that case print "give `--hot-child <L'>:<len>` with
  seed <L'> in `--seeds` and `--first-hot-child <L'>`", with no
  `--retire-child` clause, since every child of the old parent is
  compromised. Rename the placeholder so it is not the cold text's
  fresh-letter <L>.
- **AT80:** the same two forms.
- **AT77's third form:** "child <len>/<j> of <L'> (letter <X'>) replaces
  child <len′>/<j'> of <L> (letter <X>)".
- This needs an owner ruling only for the parent-replaced branch.
  AT61's first clause already rules its outcome ("a child of <L>'s
  replacement").

---

## Important

### I-1. A room successor's hot seat is "the same child at a new round", but nothing in the note produces that child, and AT18's command has no `--hot-child` and no refusal to name it (from 31e5e566)

**Where.**
- §2.1 (design 264-272): "`--hot-child <L>:<len>` is given as today
  whenever the successor derives the hot seat's key: the hot seat in
  `--replace` … and every room successor (the same child at a new
  round)".
- §2.1 (248-250): "The `--supersedes` card is a hot-child history
  input … whose child is retired … when and only when the hot seat is
  in `--replace`".
- §2.1 (264): `--hot-on` is refused with `--supersedes`.
- AT18 (1500), unchanged: "Then run `mr create --supersedes <card
  strings> <chain flags> --room 16 …`".

**Literal failing case.**
- Alice's card has a hot seat and is out of room. AT18 fires, and she
  follows it. Under §2.1 she must also give `--hot-child B:24` with B in
  `--seeds`.
- Today, `--hot-child` alone searches: "the search takes an index
  strictly above the floor … and `--hot-on` only the child at the
  history floor" (SPEC:17282-17286).
- The `--supersedes` card is a history input whose child is not retired
  here, so it sets the floor at the current child's index j'.
- The literal search therefore takes index > j': a **new** child with a
  new letter, not "the same child". The phone holds child j'. It cannot
  sign the hot seat on the new card, and AT77/AT61 tell her nothing
  about loading a new child.
- The only spec mechanism for "the child at the floor" is `--hot-on`,
  which the fold refuses with `--supersedes`. An implementer must choose
  between an implicit `--hot-on` from the predecessor's hot entry and
  the search.

A second gap on the same path:
- AT18 prints no `--hot-child`. Its "…" stands for "flags the run's own
  refusals name" (1478).
- No §7.2 row names `--hot-child` for a room successor: AT80 covers only
  `--replace` of the hot seat.
- Today's no-key refusal lists "every seat but the hot one, whose key is
  derived" (SPEC:21699-21708). It never says `--hot-child`.
- So AT18, followed literally on a hot-seat card, reaches a refusal whose
  text nobody has decided.

**Fix.**
- **§2.1, add after "(the same child at a new round)":** "with
  `--supersedes` and the hot seat not in `--replace`, `create` runs no
  child search: it takes the child the predecessor's hot entry names
  (parent, length, index), as `--hot-on` would, and refuses a
  `--hot-child` whose letter or length differs from that entry, naming
  the entry".
- **New row AT81** (create `--supersedes --room` on a card with a hot
  seat, without `--hot-child`): "seat @<h> is the hot seat: a room
  successor gives it a new round of the same child, <L>/<len>/<j>: give
  `--hot-child <L>:<len>`, with seed <L> in `--seeds` or with that
  child's `--hot-record`, `--hot-key` and `--hot-parent-passphrase` at
  the new round".
- **AT18:** after AT76, on a card with a hot seat, print "and for the
  hot seat give `--hot-child <L>:<len>` with seed <L> in `--seeds`".

---

## Per-ruling closure

| ruling | status | note |
|---|---|---|
| I-A next child of the same parent | folded verbatim | unconditional: C-1 (parent-stolen case) |
| I-A `--supersedes` card as history, retired only under `--replace` | folded | M-2, M-8 |
| I-A the child's own letter | folded | — |
| I-A AT77 third form | folded verbatim | M-3, N-1 |
| I-A AT47 hot form with `--retire-child` | folded verbatim | C-1 (<L> when the parent is replaced), M-7, N-2 |
| I-A `--hot`/`--hot-on` refused with `--supersedes` | folded verbatim | I-1 (room successor child), M-5, M-6 |
| I-A AT80 | folded verbatim | C-1, M-1 |
| I-B round 0; `--round` refused with `--supersedes` and `--addendum-to` | folded | sound: "the changed seats" and the round-0 sentence agree; §2.3 matches |
| I-C AT21 (2) room successor with new root | folded verbatim | M-4 |
| Q1/Q5/Q6 rewordings | folded verbatim | AT61 vs §2.1: C-1 |

---

## Minors (recorded, not gating)

- **M-1** (from 31e5e566). §2.1 "Its refusal" (260-262) still reads "or
  `--hot-record` plus `--hot-key`". It drops `--hot-parent-passphrase`,
  and drops `--hot-child` in the record form, both of which AT80 and
  SPEC:22773-22776 require. Use AT80's wording.
- **M-2** (from 31e5e566). §2.1 "The stolen child" (253-254): "names the
  stolen device's other children". It omits "and on the line of each
  device or backup synced with it", which AT47 (advice-3 Q2) and
  SPEC:17296-17300 carry.
- **M-3** (from 31e5e566). AT77's third form uses one <len> for both
  children. The new child may be at the other length ("try the other
  length", SPEC:17439-17443); print <len'> for the old one.
- **M-4** (from 31e5e566). In AT21 (2), "with the new person's seat added
  in <file>" can be read as a file holding only the new seat. A room
  successor takes all its shapes from `--shapes` (1476), so a file
  without the set's existing shapes drops them. Say "<file> holding
  every shape of the set in card seats, with the new person's seat
  added".
- **M-5** (from 31e5e566). A room successor may change shapes and drop
  seats (§2.1), but `--hot` is refused. It is undecided whether the
  predecessor's hot seat number must pass the hot-seat test in the new
  `--shapes`, and what happens when the file drops it or puts it in a
  multi-key branch.
- **M-6** (from 31e5e566). `--hot-child` given to a carry-over successor
  that keeps the hot seat: "not needed", but the note does not say
  whether it is refused, ignored, or makes a new cheap hot wallet
  (SPEC:22763: `--hot-child` alone makes only the cheap wallet).
- **M-7** (from 31e5e566). AT47's record form: a runner without seed <L>
  picks the new child's index on a signer. AT47 does not name the floor,
  so add "at an index above <j'>, the stolen child's".
- **M-8** (from 31e5e566). The `--supersedes` card always satisfies the
  mandatory history input (SPEC:17136-17138). The "history is missing"
  prompt therefore never fires, even when parent L's newest child is on
  another set's card, and the search can take an index that set's live
  device holds. This is today's `--sibling` move premise
  (SPEC:17293-17296); one sentence in J1 should say so.

## Nits

- **N-1** (from 31e5e566). AT77's third form ends "the stolen phone's
  seed spends nothing here" even where nothing was stolen (AT21 (2), a
  privacy `--replace @<h>`).
- **N-2** (from 31e5e566). AT47 uses <L> for the cold text's fresh letter
  and for the hot line's parent in one printed block when both kinds are
  replaced.
- **N-3** (from 31e5e566). Line 212 "The changed" is a stray wrap. Line
  727 ("…first card (SPEC:14036-14043; review r2 I-C). Reserving spare
  mask letters at `mr root`") is over-long. Cosmetic.

---

Fold accounting: all 1 C, 1 I, 8 M and 3 N come from the previous
round's fix commit `31e5e566`. That fold was authored by Opus at high
effort under the stop-and-ask rule. C-1's case was also broken before
it, under 29bb2bba.

C / I / M / N: 1 / 1 / 8 / 3
