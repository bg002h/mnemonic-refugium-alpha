# REVIEW-mr1-r249: re-review of the r248 fold

Scope: `git diff 3e06569a e2b1a1b8 -- design/SPEC_refugium_mr1.md
design/FOLLOWUPS.md` on branch `claude/spec-thread-4-vlz8ap`, head
`e2b1a1b8`. The review checks each r248 finding and reviews everything
the fold changed with fresh eyes. The new R8-1 text (§4 L9813 to L9876)
got the closest reading. The build was read at
`claude/project-thread-o0042a` `3d30e1e3`.

Tally (C / I / M / N): 0 / 1 / 3 / 1

## r248 findings: disposition

- I-1 is resolved for the map: a `--seat-map` tie no longer decides a
  line (L9847 to L9864). But the fold hands the deciding role to
  `--word1`, which has the same flaw in the other case (I-1 below).
- I-2 is resolved: the order of the run (L18195 to L18199) now reads the
  seeds and the letters' inputs before the off-path refusal. The wording
  is clumsy (N-1).
- M-1 is resolved: the seed line replaces the remedy, puts the re-mint
  first, names the holder by `--role`, and names the bind under the
  base line's condition (L9825 to L9835).
- M-2 is resolved: §5c's `--word1` check and §7 `create`'s map check are
  each cited where stated.
- M-3 is resolved: "a value no script can carry, so the path is later
  than at E_0" (L14997 to L14998).
- M-4 is resolved: FOLLOWUPS `mr-guard-sweep-speed` Status records the
  ruling.
- N-1 is resolved: `current`'s line no longer nests double quotes.
- N-2 is resolved as far as the text goes: it gives a path and a commit.
  `a7305fdd` is still not on `origin`, as the text itself says, so it
  could not be checked.
- N-3 is resolved: L9752 to L9785.
- N-4 is resolved: L5151 to L5152.

## The hardest question

Take a `--seat-map` written in typed order, with holder-minted plates.
The correct re-mint is refused (`SeatMapDisagreesSeed`), and the refusal
now names both numberings and the map as the possible mistake. That is
safe: the user is stopped, and the advice given, "give it in the stored
order", leads to the right card. Four paths remain where hand-typed input
gives a minted card with a holder on the wrong branch, with no automatic
check failing:

- **(a)** The map in typed order, with the line's **first** reading
  followed (M-1). Since the map agrees with that reading, it passes.
- **(b)** `--word1` given by a user who numbers seats in the stored
  order, in a re-mint run without the note's map (I-1). The line names
  one remedy, and it is the wrong one. The right rebind is refused.
- **(c)** No tie, and the wrong reading chosen. This is r246 M-2's
  stated, accepted exposure.
- **(d)** A correct map from the kit note, with the conditional reading
  followed, after which the refusal's advice reorders the map (M-3).

In (b) and (d), the only check left is the manual `verify --digest`
against the kit notes. In (a) and (c), in a fresh `create`, the only
check is the role table's typed numbers, read by the creator.

## Important

**I-1. A `--word1` tie is no independent evidence: it decides by the
bindings' own belief. In the kit case it brings back the Critical's
pattern, prescribing the wrong remedy and refusing the right one.**

Where: §4 L9839 to L9847 ("A `--word1 @j=WORD` tie … decides: its line
keeps one remedy … a contrary rebind is refused"); the reason at L9864
to L9865 ("`--word1` shares the bindings' numbering, so it cannot be
read in the wrong one"); the entry's (1), L7025 to L7028; Build impact
(1).

`--word1 @j` and `--keys @j=` are numbered by the same user, with the
same belief about the numbering. A user who binds kit plates by their
stored numbers (R7-18's case) believes `@` counts stored seats, and
writes `--word1 @s=` for stored @s's holder. That word ties the plate's
letter to the seat the plate is bound to, so the line keeps one remedy,
the re-mint. That is wrong for a kit plate.

The right rebind is then refused by §5c's `--word1` check, "naming both
letters", with no hint about numbering. Following the re-mint mints a
card with the holders swapped, and `verify --seeds` passes. This is a
re-mint: if the note's `--seat-map` is given too, the
`--word1`-against-map refusal stops the run. Without it, only a
manual `verify --digest` catches the swap.

Sharing the bindings' numbering is exactly why `--word1` cannot correct
them. It only confirms whatever the bindings already assume. It points
to the rebind only when the user numbered the two inconsistently.

Fix: treat a `--word1` tie as the map is now treated. The line names the
tie's reading first and keeps the other reading conditional, "if your
`@` numbers count seats in the stored order, …". On a template typed out
of order, §5c's `--word1`-against-seed refusal names both numberings, as
`SeatMapDisagreesSeed` now does. Then let no input decide a line
outright, and drop the "cannot be read in the wrong one" reason.

## Minor

**M-1. The map line names the map's reading first. With a map in typed
order that reading is the swap, and it passes every check.**

Where: §4 L9850 to L9853 ("the seat map puts seed <L> at stored @<s>,
typed @<t>: <the remedy that reading gives>; if that map was written in
typed order, …"); against L9862 to L9864 ("the Critical above must not
be reachable through one hand-typed flag").

With holder-minted plates and a typed-order map, the map's reading is
the rebind. It is followed, the map agrees, and the card mints with the
swap. The only cue is the "typed @<t>" shown on the line. The R8-1 lead
puts the re-mint first because a wrong re-mint is caught by the digest
comparison in a re-mint (the only place kit plates arise), while a wrong
rebind is caught by nothing in a fresh `create`. The map line drops that
asymmetry.

Fix: give the re-mint reading first on every line, the map's included,
marking which reading the map gives. Or restate L9862 to L9864 as "not
prescribed or forced by one hand-typed flag", with (a) above named as
part of the accepted exposure.

**M-2. "Without a `--word1` tie a rebind is not refused whichever named
reading it follows" contradicts the map refusal in the sentence before.**

Where: §4 L9865 to L9868; the entry's (1), L7033 to L7034.

With a `--seat-map` tie and no `--word1`, a rebind against the map is
refused (L9853 to L9861). The same sentence then says "a map in the
wrong order fails only the reading that disagrees with it".

Fix: "with no tie, a rebind is not refused whichever named reading it
follows; with a `--seat-map` tie, only the reading against the map is".

**M-3. The map refusal names only the map as the mistake, so it can
steer a re-mint into reordering a correct map.**

Where: §4 L9857 to L9861 ("…: if your map lists the seats in typed
order, give it in the stored order").

In a re-mint, the kit note gives the map in the stored order, so the
map is right. If the user follows the conditional re-mint reading, the
map refuses it, and the only advice is to reorder the map. Reordering
makes the map agree with the wrong seating. The card mints, and only a
manual `verify --digest` against the kit notes catches it.

Fix: name the other cause too: "…; or the plate bound here belongs at
typed @<x>, where the map puts letter <L>: bind it there (a map from
your kit notes is in the stored order already)".

## Nits

**N-1. The order of the run lists the seeds after the step it says
comes after them.** L18195 to L18199: "rounds and keys, the off-path
refusal … coming after the seeds and the letters' inputs are read …;
the seeds; the letters' inputs". Fix: "rounds and keys; the seeds; the
letters' inputs; then the off-path refusal of keys at their typed
numbers' paths, whose lines name each plate's seed …". Say also that
the map and `--word1` checks run after it. In the build those checks
derive at the seat's path (`seating.rs` `by_seed`), so they do not fire
on an off-path plate, and saying so keeps that order.

## Other checks (no finding)

- The R8-1 seed line is right in both readings, checked symbolically:
  - **Holder-minted plates.** "if typed @<j>" re-mints at the stored
    path of the seat the plate is bound to, which is the right remedy.
  - **Kit plates.** "if typed @<j′>" binds to the typed number of the
    seat whose path the plate is at, which is the right remedy.
  - **Typed-order map.** "<L>'s holder is typed @<s>" is the true seat.
- The off-path refusal comes before `SeatMapDisagreesSeed` on the first
  run (`by_seed` derives at the seat's path). So a kit run with bindings
  by stored number gets the off-path lines, not the map refusal.
- Citations: every L#### of both round-7 entries and the round-8 entry
  was resolved by script. Each start and end falls on the text named.
- Style: every added line is 74 characters or fewer. No added line
  starts with a list marker or contains a gendered pronoun. Parentheses
  and quotes balance in §4 L9785 to L9876 and in the round-8 entry.
  The *default*s carry reasons. The review line is in house form.
- FOLLOWUPS: only `mr-guard-sweep-speed`'s Status changed, and it is
  consistent with the entry's (16).
