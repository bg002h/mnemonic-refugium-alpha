r3-s4-6: 0C/5I/3M/3N

# J1 build plan review r3, slice s4-6 (plan L3359-5463, steps 4-6), head c261e5a5

Reviewer: Opus, high. Read-only. No worktree made. Code read at 53113fef (the head's `crates/`).
The fold hunks in this slice: A-2 step 7 (R6), A-4 item 6 (`chain_hot`, `addendum_seats`, `seat_seed`, the `run_numbered`
block), A-5 *Extra plates on an addendum*, S-3 item 3, the `fj1_succ_carry_over_shape_flags_usage` R4 leg,
`SuccessorHotIn.free` with items 4, 4b and 5, the R41 note, the H rows (STOP 1/2 legs, AT84 remedies, the extra-plates leg,
the HSP no-AT89 assertion), and TRACE `fj1_succ_carry_over_shape_flags_usage` / `fj1_succ_no_path_convention_then_runs`.

## Verified (no finding)
- `chain_hot`: all 12 `seat_seed` callers are in kits.rs (none in mr-cli). The fold's caller list (:1131, :1470, :1744-1757,
  :2149, :2162, :2202, :3345, :4365, :4408) is complete. `hot_parent_warnings` and `no_cold_owner_key` return early when
  `card.hot` is `None`. `HistoryCard::from_card(.., &[])`, `.child` and `hot_seat()` (history.rs:237-246, 279-308) give the
  base card's entry and its single seat.
- Extra-plates leg of `fj1_hot_at17_new_child_seated_parent`, derived on HN's first addendum (seats B,D,J,A,C,E,F; alice
  lists B,D,A,C,E,F). Without `chain_hot`, `seat_seed(2)` is J, so `every` is false. With it, `every` is true and
  `plated` = {3,4,5,6}, none keyed. Seat @3's place is `seat_seed(4)` = C. `stored_with_covers_every_seat` is false
  (seats 0,1,2,5,6), so the placement line has no offline-test suffix, and the exact line holds (kits.rs:1402-1403).
  `nb.seat(3)` gives "@3" (create.rs:439). `n_of(4, "extra plate")` gives "4 extra plates". AH stays at no extras
  (alice does not list G).
- S-3 item 3: AT30 refuses `--no-fingerprints` on an FP chain for both kinds, so the gate change matters only on a room
  successor of a chain without the TLV (HSP). The fold handles that case correctly, and the HSP assertion holds.
- Step H items 4/4b, STOP 2 leg: named = A … O (B,D,E,G plus 11), and `--word1 @1=P` gives `free` = ∅. Item 4 fires before
  4b: at17_first(HotParent, 0..15). Steps 8b, 8c and 8d print nothing, since @1's key is at round 1. The extra-plates leg's
  addendum keeps `--no-other-addenda`. AT84 (a) and (c) hold against create.rs:2671-2690.
- R4 leg of `fj1_succ_carry_over_shape_flags_usage`: the `s_args` call types check, `--room`/`--shapes` have no clap
  conflict with S's flags, kept-seat fingerprints match N's, and no AT76 prints. Exit 0 is derived.

## Create-input table (fold-touched commands; flags vs `mr create --help` at 53113fef plus edits A1/A2)
| command | flags | result |
|---|---|---|
| R4 leg: S's command + `--room 16 --shapes <N.shapes>`, keys r1 | `--supersedes` (A1), `--no-other-addenda` (requires later_card), `--replace` (requires supersedes), `--room` (existing), `--shapes` (conflicts only with template/slots/…: none given) | OK |
| STOP 2 leg: `<HS base>` − `--no-other-addenda` + 3× `--card` `--replace @1 --replace @2 --word1 @1= --hot-child K:24 --keys` | all exist; `--hot-child` has no `requires` | OK |
| extra-plates leg addendum: `--addendum-to HN --no-other-addenda --shapes … --word1 … --keys … --role …` | `--addendum-to` requires shapes (given) | OK |
| AT84 (a)/(b)/(c) | (c) `--room 16 --shapes` on `--supersedes`: no conflict | OK |
| `fj1_succ_no_replace_refused`'s printed room remedy "`--room` and `--shapes <file>`" | `room: Option<u16>`, no default value | FAILS (I-1) |

## Case table (rules an r2 fold changed here)
| rule | case | decided outcome |
|---|---|---|
| `chain_hot` | first card / successor / upgrade | `None` (`KitCard::new`); unchanged |
| | addendum, base with seated hot child | the 3 tests plus `seat_seed` read it |
| | addendum, base hot child with no seat, or no hot entry | `hot_seat()` / `child` `None` → `None` |
| | role lists base's hot child letter on an addendum | RoleChildLetter (its remedy fails: I-4) |
| `addendum_seats` | first/successor/upgrade | `None` → every seat, unchanged |
| | addendum, unkeyed new seats, `every` | extras for new seats only; place scans all seats |
| | addendum, all new seats keyed | `EVERY_XPUB` (the fold says it speaks of new seats) |
| | addendum adding no seat | `plated` = ∅, no prints (guarded by `!keyed.is_empty()`) |
| S-3 item 3 | FP chain; kept seat with `fp_seat` `Some`, mismatch | AT89 kept |
| | FP chain, seat with no fingerprint | not tested |
| | non-FP chain, room successor (TLV added) | not tested |
| | privacy replacement mismatch | AT15 seat |
| H item 4/4b | x≠P, x named, `p_seat` None, `free` ∅ / ≠∅ | AT17 HotParent / AT15 hot parent with `free` |
| | x not named, or x = P, `free` ∅ | 4b AT17 HotChild |
| A-2 step 7 | card given twice | counted once (but S-2 item 7: I-5) |

## Important

**I-1 [r2-fold, omission of R4; a3914662 + 084a68e4, Opus high] Q6's `--room` remedy (`NO_REPLACE`) is still valueless.**
- Location: SPEC:20600-20602; PLAN:14310 (R41 `NO_REPLACE`); row PLAN:4528 and TRACE `fj1_succ_no_replace_refused`;
  FOLLOWUPS:3220.
- Failure: R4 says "the `--room` texts are fixed like AT84". The fold fixed `no_path_convention` and `carry_over_flag`
  only. Its FOLLOWUPS annotation of spec r2 M-9 then lists AT84, the no-convention text and the carry-over flags as fixed,
  and AT74 as Minor. It drops "Q6's remedy", which M-9 names, without a disposition.
- Followed literally, "or `--room` and `--shapes <file>`" gives `--room --shapes f`. That is clap's "a value is required
  for '--room <n>'", exit 2. The row's "each remedy run (S's command; R's command)" runs R's command, not the printed
  remedy.
- Fix (stop-and-ask): `NO_REPLACE` and SPEC:20601-20602 read "…, or `--room 16 --shapes <file>` for a room successor (a
  full move; <file> every shape you keep, in card seats, keys at the new round's paths)".
- The row's room remedy then runs as printed: the refused command + `--room 16 --shapes <N.shapes>`, keys
  `@0=B0r1 @1=C1r1 @2=F2r1`, roles N's (the refused command's carol lists H, a fixture artifact): exit 0.

**I-2 [r2-fold, a3914662] The two R4 texts lack AT84's "keys at the new round's paths", so each remedy fails as printed.**
- Location: SPEC:20565-20566 and 20626-20628; PLAN:14279, 14289; the R4 leg at PLAN:4532; TRACE
  `fj1_succ_no_path_convention_then_runs`.
- Failure: replace S's `--slots f` with `--room 16 --shapes <N.shapes>` as printed, with keys unchanged (`@0=B0r0 @1=C1r0`).
  A room successor puts every seat at round 1 (S-2 4h), so the run prints ROOM_LINE, then AT76 "seat @0 (letter B): export
  its key at m/270028'/1'/32'", then the path refusal: exit 1. The plan's own `fj1_succ_room_line_before_at76` pins this.
- Both rows say "run as printed" but silently move the keys: R4 to round 1, and U's @1 from m/48'/1'/1'/2' to
  m/270028'/1'/1'. The text never tells the user to do this. AT84 (R3) carries the clause; R4 said "like AT84".
- Fix (stop-and-ask): insert ", keys at the new round's paths" into both parentheticals:
  - `no_path_convention`: "(<file> every shape you keep, in card seats, keys at the new round's paths; 16 keeps the default room)";
  - `carry_over_flag`: "(a full move; <file> every shape you keep, in card seats, keys at the new round's paths)".

**I-3 [r2-fold, a3914662] `carry_over_flag`'s "in its place" silently drops `--horizon` (exit 0, wrong horizon).**
- Location: SPEC:20624-20628; PLAN:14286-14291; CARRY_OVER_FLAGS (PLAN:3777) includes `--horizon`.
- Failure: `--supersedes N … --horizon 20` is refused: "`--horizon`: … drop it, or give `--room 16 --shapes <file>` in its
  place …". Followed literally, the user removes `--horizon 20` and adds room + shapes. A shapes block has no horizon key
  (create.rs:71-74), and S-3 item 4 then takes `cards[0]`'s horizon. The run exits 0 with a card that lacks the horizon
  the user asked for, and nothing says so.
- A room successor takes `--horizon` as a flag (S-3 item 4; `fj1_succ_room_takes_fields`' `--horizon 25` run). The right
  remedy is "add", not "in its place".
- Fix (stop-and-ask): `carry_over_flag(Some("--horizon"))` reads "`--horizon`: a carry-over successor takes its shapes and
  fields from the cards it absorbs; drop it, or keep it and add `--room 16 --shapes <file>` for a room successor (a full
  move; <file> every shape you keep, in card seats, keys at the new round's paths)".
- The shape flags keep "in its place". Add "with this flag's value in <file>", since a literal follower also loses
  `--slots f`. The R4 leg itself shows this: it gives N's own shapes file.

**I-4 [r2-fold, a3914662 change (1); settled by S2, its advice is not] On an addendum, RoleChildLetter's remedy loops.**
- Location: PLAN:3432 (change (1)) and 3465 ("refused with today's RoleChildLetter text"); error.rs:2628-2629;
  kits.rs:2115-2121.
- Failure: take an addendum of HN with `--role eve=cosigner:J`, J being X0's letter.
  1. It is refused with "role eve lists letter J, the hot child's own: list `hot` to hold child 24/0 of seed B".
  2. Following it, `eve=cosigner:hot` is refused, because `card.hot` is `None` on an addendum: "`hot` names no hot child:
     this run has no `--hot-child`".
  3. `--hot-child` is a clap conflict with `--addendum-to` (edit A1), exit 2.
- The two refusals point at each other, and the way out (leave J out; no addendum shape uses @2) is printed nowhere.
- This is reachable with a typical role: a creator re-typing HNE's roles (`eve=cosigner:hot`) on an addendum gets step 2
  first, then tries J. Fails closed, but the printed remedy cannot run (likelihood condition 2 fails).
- Fix (stop-and-ask, new text):
  - When `card.hot` is `None` and `chain_hot` is `Some`, RoleChildLetter's remedy reads "…, the hot child's own: an
    addendum carries no hot child, so leave {letter} out of this role (this kit keeps child {child} of seed {parent} from
    the card it was made with)".
  - The `Listed::Hot` refusal on an addendum gets the same "leave `hot` out of this role" remedy.

**I-5 [pre-r2 text; gap opened by the R6 fold a3914662] S-2 item 7's carry-over shapes leave a card given twice undecided.**
- Location: PLAN:4323 ("each live addendum's shapes in `σ_base` order").
- Failure: R6 dedupes a repeated card in `Chain` (step 3 item 0) and in A-2 step 7, but S-2 item 7 builds a carry-over's
  `shapes`/`carried` from "each live addendum", and a copy's retired state is its first copy's (not retired).
- The two readings give different results. Selecting by `link_of(i)` excludes the copy. Selecting by `CardLink::Addendum`
  plus `!is_retired(i)`, as A-2 step 3 selects `addenda`, carries the addendum's shapes twice (same σ_base). That gives a
  successor card with a duplicated shape, or a u16 underflow in `room = s_total − Σ S_k`.
- `Chain` exposes no live-addenda list. The implementer must choose.
- Fix (stop-and-ask): S-2 item 7 reads "… then each live addendum's shapes in `σ_base` order (a card `chain.dup_of(i)`
  names as a copy is skipped: J1 plan review r2 s1-3 I-1, R6)".

## Minor / Nit
- M-1 [r2-fold] `fj1_hot_at84_then_each_remedy` (b) also drops `--seeds`, but the cell now says "each run as printed";
  run (b) with only `--hot-child B:24` dropped.
- M-2 [pre-r2, R6] A-5 `LaterKits.copies` ("each chain card given, in run order") prints a card given twice twice on every
  sheet, against step 3 item 0's "No text names it"; skip `dup_of(i).is_some()`.
- M-3 [r2-fold] The R4 leg's "a room successor (`--room` given)" asserts nothing. Assert the decoded `CardLink::Successor`,
  and that `rounds` lists @0, @1 at 1.
- N-1 [r2-fold] Change (2) is redundant on an addendum (`hot_seat()` is `None`, so the `used` loop already meets
  `seat_seed(h)` = parent); harmless.
- N-2 [r2-fold] The STOP 2 leg names seed "P", while step H's items use `P` for the parent letter (E here); confusing.
- N-3 [s2b-fold] The extra-plates leg's "(without the filter … the count is 7)" is unmeasured: without the filter, `cmd(x.seat)`
  indexes the unused parent seats' plate keys.

## Rows that only pin text
None among the fold-touched rows. I-1 and I-2 are rows whose "as printed" runs differ from the printed text.

## Fold accounting
- 5 I from a3914662 (r2-fold, Opus high). I-1 also covers 084a68e4's M-9 annotation, and I-5 is a gap R6 left in pre-r2
  text.
- 0 from 9a6b7ff3 (s2-fold); 1 N from 8197f416 (s2b-fold).

## Design concerns (ungraded)
- S2b keeps a carry-over successor's extras on every seat, kept seats included, while §5d's sheet lists changed seats only.
  `every` still needs the creator to list parent seats' seeds.
- `HotParentHeir` does not read `chain_hot`, so an addendum heir listing the base's hot parent is accepted, while
  `covered` now gives that heir the hot seat.

0 / 5 / 3 / 3
