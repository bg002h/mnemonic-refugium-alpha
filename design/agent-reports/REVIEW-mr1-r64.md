# REVIEW-mr1-r64 — narrow re-check of the r63 fold (E46, uncommitted)

Scope: `git diff` of `design/SPEC_refugium_mr1.md` against r63
(`design/agent-reports/REVIEW-mr1-r63.md`) and the "r63 fold" record in
`design/agent-reports/FOLD-e46.md`; build
`origin/claude/project-thread-o0042a` at `2f793a1`
(`crates/mr-cli/tests/m12_fold_r2.rs`,
`design/agent-reports/whole-diff-mr-M12-r4.md` m-r4-1).

**Counts: 0 Critical, 0 Important, 4 Minor, 1 Nit.**

## Checked and found right

- **I-1, the vector, recomputed.** m-r4-1's card: MULTI, letters A, B,
  A; @0 on its own path, @1 and @2 sharing one; plates w (wrong) at
  @0, b1 and c2 at the shared path; seed A; `--try-seatings`. Seed A
  disagrees with w, so its whole fill covers {@0} (the group's @2
  excepted): stray factor 1 + 1 = 2. Group {@1, @2}, plates {b1, c2}:
  2!/0! = 2 plate seatings. Seed A fills @2 (its only group seat), no
  plate equals a2 so none is dropped, @1 takes every seating of
  {b1, c2}: 2!/1! = 2. Group factor 2 + 2 = 4; total 2 × 4 = 8, all
  distinct scripts under `multi`. The wallet (A@0, b1@1, A@2) is the
  stray's A-fill × the group's (b1@1, A@2): emitted. The §5c text
  gives exactly this, and "2 × (2 + 2) = 8 … the wallet among them"
  is right (but see m-1 on the template).
- The rule is well defined where r63 said the old one was not: a
  seed has at most one seat per group (two seats of one letter at one
  path would be one key twice, refused by §4 / BIP 388), the dropped
  plate is exactly the right plate that would otherwise be seated a
  second time (so no duplicate key), and g′ ≥ k′ always holds (the
  group started with g > k and the seed drops at most as many plates
  as seats it takes), so "every seating of its remaining plates" is
  never empty; "one seating when no seat is left" covers k′ = 0.
- "Seatings that give the same scripts counting once" handles the
  overlap of two seeds' offers with the plate seatings (e.g. seeds A
  and B both given, plates {b1, c2}: seed B's (B@1, c2@2) is the plate
  seating (b1@1, c2@2) and counts once: 4, not 5).
- The guarantee is narrowed correctly ("provided the group's other
  seats' keys are among its plates"); the K! bound still covers the
  group factor; the whole-fill rule ("a seat an undecided plate group
  holds excepted") and §5c's "So no seed fills a seat an undecided
  plate group holds … the one exception is `--try-seatings`' labelled
  candidate seatings of a given seed in that group" agree; the hot
  seat rule ("not filled by (d) either … the child's parent … is no
  extra seed") agrees with "never a derived child; a given seed merged
  with one counts as given".
- §7 count, status (c) and Build impact (6) say the same as §5c: plate
  seatings plus each seed's seatings of the plates it leaves, a plate
  the seed derives dropped, under K!; (6) now names seed A and "the
  wallet emitted among 8 seatings", matching m-r4-1 (build: 4
  seatings, wallet absent, so "differs" stands).
- **m-2 vector** against `m12_export_stray_seed_whole_fill_count`
  (`crates/mr-cli/tests/m12_fold_r2.rs:107`): `lettered(HOT, &[0, 1, 2,
  0])`, all four plates `p`, strays `r2-stray-1` and `r2-stray-2` of
  letter A; asserts `seating_count == [3]` and that @0 and @3 are both
  plates or one seed. Per-seat reading: 3 options at each of the two A
  seats, 3² = 9. The §7 text ("letters A, B, C, A, plates at all four
  seats and two seeds of letter A that disagree with them, 3 seatings
  (not the 9 a per-seat reading gives)") is right; the test's own
  comment still says "not 81" (build side, not this spec's concern).
- Minors and nits m-1 … m-5, n-1 … n-5 are folded as FOLD-e46.md
  records, with the stated m-5 deviation (keeping a single decided
  seating unlabelled) sound. n-5's arithmetic: 2,147,482 × 20 + 19 =
  42,949,659; the quick bound 2,147,482 × 1,000 + 999 =
  2,147,482,999 < 2³¹ and the next window starting at 2,147,483,000.
- `git diff`: 17 '-' lines, each a line rewritten with its text kept
  in the '+' lines (none a reflow loss); no added line over 80
  columns (the two over-80 lines in the hunks are unchanged context).

## Critical

None.

## Important

None.

## Minor

### m-1: the I-1 vector does not name its template, and the count depends on it

§5c: "(vector: the card of letters A, B, A, seats 1 and 2 on one path,
… seed A: 2 × (2 + 2) = 8 seatings, the wallet among them)"; Build
impact (6) likewise. m-r4-1's card is `multi`. Under `sortedmulti`
(one sorted group whose placeholders occur nowhere else) §7 counts the
two plate seatings once, giving 2 × (1 + 2) = 6. Proposed §5c:

> (vector: a `multi` card of letters A, B, A, seats 1 and 2 on one
> path, …

and in (6): "(the review's m-r4-1 card: `multi`, letters A, B, A, …".

### m-2: the new overscan sentence says the seed's group seatings "cannot be the wallet" beside the rule's fill, but they are the wallet when the rule's fill is that seed

§5c: "The factors multiply as every factor does, so a seed's seating in
a group also meets the rule's fill of that seed's other seats; those
seatings cannot be the wallet but are scanned and counted." When no
plate disagrees at the seed's other seats (m-r4-1's row "b1, c2, seed
A": rule (c) seats A at @0), the rule's fill of @0 *is* seed A, and
that product is exactly how the wallet is emitted (count 1 × (2 + 2) =
4, wallet among them). Only a fill that gives such a seat to something
other than the seed (a disagreeing plate, another stray's whole fill)
is a mixed fill. Proposed:

> The factors multiply as every factor does, so a seed's seating in a
> group also meets every fill of that seed's other seats; those that
> give such a seat to anything but that seed (a plate, another seed)
> cannot be the wallet but are scanned and counted.

### m-3: §7 defines "the number of seatings" as the product of g!/(g − k)! and then multiplies the group-seed term on top

§7: "the product, over undecided origin groups, of g!/(g − k)! …
`export` emits them when that count, times … and, under
`--try-seatings`, each given seed offered in an undecided plate group
(§5c: the group's factor is its plate seatings plus …), is at most
K!". Read as the list is written, the seed term multiplies "that
count", whereas §5c makes it an addend inside the group's factor. The
parenthesis rescues it, but the product sentence itself is now wrong
under the flag. Proposed: in the product sentence, after "for a group
of g keys and k slots" add "(under `--try-seatings`, plus its given
seeds' seatings, §5c, *default*, E46)", and in the list replace ", and,
under `--try-seatings`, each given seed offered in an undecided plate
group (§5c: … E46)," with nothing (the product now carries it).

### m-4: two given seeds in one group are offered one at a time, so a group whose plates lack both their keys still misses the wallet, silently

Card A, B, A as above, seeds A and B given, plates at the shared path
c2 and d2 (both foreign): each seed's offer seats a foreign plate at
the other group seat, so (A@2, B@1) is never counted, and the count
line reports every seating as emitting. The narrowed guarantee does
not claim this case, so nothing contradicts; but m-r4-1's point was
that a silent miss be recorded. Proposed, after "provided the group's
other seats' keys are among its plates": "(the seeds of one group are
offered one at a time, never together: a wallet two given seeds share
in one group whose plates lack both their keys is not emitted,
*default*, E46)". Alternatively offer each seed together with every
other offered seed of the group; I do not recommend it without a
count bound argument.

## Nit

- **n-1** §5c hot-seat sentence: "is not filled by (d) either: the
  group's seatings decide it and the count is the group's" now sits
  right after the sentence naming the `--try-seatings` exception; a
  given seed of the hot letter (or one merged with the derived child)
  is offered there under the flag. Add "(a given seed excepted under
  `--try-seatings`, below)" after "decide it" so the hot-seat rule
  does not read as exception-free.
