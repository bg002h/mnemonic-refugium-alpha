# Section L: the codec `lost.rs`, what `mr lost-or-stolen` computes

Read `briefs/common.md` first; it binds. You write GREEN step **L** (plan
step 3; GREEN order M, L, V, O, G, S, H, K, P) and your rows' RED
blocks. **Starting commit: `2abac883`** (the lead's skeleton). Your
worktree: `/scratch/code/shibboleth/mr-j3-sec-L`. RED range: R200-R299,
E200-E299. Files: `L-red.md`, `L-green.md`, `L-planowned.md`,
`L-progress.md`, `L-summary.md` in `/scratch/code/shibboleth/mr-j3-parts/`.
Sections M (`member`, `handout`, `export`, `address`) and V (the verb in
mr-cli) author in parallel from the same commit: edit only
`crates/mr-codec/src/lost.rs` (and `lost_text.rs` under "// ---- step
L: … ----" if you need a text), never their files.

## Items

Build impact (3) of spec "Fold J, slice J3" with its FOLLOWUPS line
(`mr-fold-j3-build` (3): the thief's keys `T_c`, the seeds of an ITEM
across cards and of a `--held` seat (r3 I-2), carriers and gone seats
(Q4 option D; Q1; r1 I-1), the openings over every slot (members (0, s)
for `T_c`; members (e_s, s) for the surviving seats and <U>, r1 I-5,
J3-OPEN-R1 Q3 option D, r2 I-3), the wait (Q3 option D) and the sweep
order (its tie), the live chain's compromised and gone seats (r1 I-4;
J3-OPEN-R1 Q2 option A)), **with each set mapped to card seats by the
shape's mapping** (Q1, decided: the plan-owned *Paths* sentence and
Build impact (3)'s clause, already in your worktree's spec). Spec: §5f
*Seats and seeds of an ITEM*, *`--held`*, *`--root-letters`*, *What it
computes* (every bullet), and §3 *Shapes*, §5 *Member (e, s) is valid*.

Replace the skeleton's `Analysis` and `analyse` (keep `analyse`'s
signature `pub fn analyse(input: &Input<'_>) -> Analysis`, which V
calls); keep every lead item above them unchanged. Map every
`member_key_sets` set and every path's keys through
`CardShape::card_seat_map()` (`CardSeatMap::key_sets_to_card`) at the
point you read them, and never hold a local seat; call the shape's
evaluator (`min_signers_within` and the like) in its local seats
(`set_to_local`). This is Q1's one helper: write no mapping of your own.

## Your rows

`fj3_compute_openings_epoch0` (TRACE Kind A, "(codec) `lost::openings`
of N's shape 1 for {@1} …"): **decided by the plan** (decision D8): the
codec rows live in mr-cli's `crates/mr-cli/tests/fj3_lost.rs` (TRACE's
**Files** names `crates/mr-codec/tests/fj3_lost.rs`; the plan moves them
because their fixtures are cards `mr create` makes, and mr-cli's tests
reach `mr_codec` directly; the lead edits TRACE's **Files** sentence in
the plan-owned commit). So `lost::openings` must exist under that name,
and also serve section H's row `fj3_compute_renumbered_shape`, whose
codec leg reads "`lost::openings` of RV's shape 1 for card seats {@1} is
now, and for {@0} none" (H authors that row; write its codec leg as a
helper call H can use, and say its exact signature).

## What wave 2 needs from you (your API; document it)

Sections O (the verdict, AT40, the sweep order, AT41, AT42, the
privacy form, AT45, AT46's plain line, AT49, AT51), G (AT43, the
counted-as-gone lines, AT44, AT46's destroyed line, AT50), S (AT47) and
H (AT48, the older-epoch line, "E and S") print from your `Analysis`.
Give them, as `pub` items with `///` lines citing the spec, at least:

- per card c given (by index, in the order given): `T_c` (card seats),
  its compromised shapes, its gone seats (the hot seat by its rule),
  its root-made seats, the runner's seats on c (<U>, *`--held`*'s
  reading on c), its hot seat and hot entry (parent letter, child
  length, index, child letter) and whether its hot entry names the
  positional card's hot child;
- per seed (by letter and fingerprint, as *Seats and seeds of an ITEM*
  binds them): the cards and seats it fills, whether it is compromised,
  its plates (root plate, own ms1 plate only when an `ms1@` item names
  it), "no plate left", "no carrier left", and whether a seat it fills,
  other than the hot seat, is in `--held`;
- the live chain's compromised seats and gone seats (with `@<h>` by its
  rule), and <R> (AT47's replaced seats: AT41's list and AT43's list,
  each once, ascending);
- an opening function over any seat set on any shape of any card, at
  (i) the least over members (0, s), every slot (`T_c`), (ii) members
  (e_s, s), every slot (survivors, <U>), and (iii) one given member
  (e, s) (the older-epoch line's "a valid member (e, s), e ≠ e_s, could
  change a line"), returning the opening's form (now; now to old
  deposits with <n> blocks or <d> days; at height <h> or at time <t>;
  at height <h> and <n> blocks after each deposit; their time-axis
  forms), its wait, its slot and path (keys in card seats, the path's
  order in `member_key_sets`), and the smallest minimal signing set
  within the seat set (ties: the lowest seat numbers), by *Paths*' tie
  rules; `None` when the set signs no path;
- e_s per (c, k, s) and the slot's valid members and E_s;
- the sweep order as (card, shape) pairs, by its rule and tie;
- the shortfall AT48's <letters> needs: for a seat set <U> and a set of
  seats it may draw on (not in <U>, not in `T_c`, not gone), the fewest
  such seats that with <U> sign a path whose opening is now, every
  alternative of that size (in card seats; H joins them by " or ").

Choose the names and types; write them in `L-green.md` under a heading
"API for wave 2" (each item's exact signature and meaning). O, G, S and
H build against exactly that text and your code at the assembled
commit.

## Measure the computation against TRACE

Only one row is yours, so measure the rest in scratch (never in the
plan): for each fixture and run of TRACE's verdict, AT43, AT48, AT50 and
AT47 rows (`fj3_verdict_*`, `fj3_destroyed_*`, `fj3_carriers_*`,
`fj3_at48_*`, `fj3_od_*`, `fj3_om_*`, `fj3_held_*`,
`fj3_compute_*`, `fj3_at47_text_carry_over`, `fj3_at47_root_line`), the
values the row implies (`T_c`, the compromised shapes, the sweep order,
the openings and their forms, the gone seats, <U>, <R>, e_s), computed
by your `analyse` from that run's cards and items, and give a table in
"Machine checks": row, value expected, value computed. A disagreement
is a defect in your code, or a row-text defect (an E block with its
measurement), or a candidate question.

## Points to settle (decide, or ask)

- `Quorum::Groups` and `Quorum::Over` (`member_key_sets` past
  `MAX_KEY_SETS`): §5f reads "minimal signing sets"; say what the
  triage does with a path whose quorum is not `Sets`.
- A relative time lock under one day (r1 M-6: "0 days"); a time lock
  equal to the tip (r2 M-2: reached, as `member --for-spend` reads it).
- The deferred minors assigned below.

## Deferred minors assigned to you

`mr-fold-j3-spec-r1-deferred-minors` M-6, M-10, M-12;
`mr-fold-j3-spec-r2-deferred-minors` M-2;
`mr-fold-j3-root-made-hot-only-parent`;
`mr-fold-j3-held-merge-other-holder`.
