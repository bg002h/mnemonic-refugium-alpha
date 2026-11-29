r1 c-create: 0C/1I/3M/3N

# Whole-diff review, fold J1 build, slice `c-create`

Reviewer: Opus, high effort, independent. Base 29d99ab8, head 69082217.
Slice: `crates/mr-cli/src/create.rs`, `create/{chainrun,hotrun,kitrun,policy,shapes,sibling}.rs`.
This is r1, so no finding comes from an earlier round's fix commit.

Method: I read the slice's diff in full, and spec §5d (*The successor*, *Keys on a
chain run*, *The hot seat on a successor*, *The hot texts*, *What `create`
checks, in order*). I read plan §6 (STOP 2 Q2 and STOP 3 notes, H0) and STOP 1 to 3.
I ran probes as a temporary test file in a detached scratch worktree at 69082217,
under `/scratch`. I have removed that worktree. I ran three mutations (below).
I edited nothing in the build worktree except this file.

## Important

### I-1 [build]: no test pins step 10's final chain-wide check. Its TRACE row cannot fail for the rule it quotes.

- **Location.** `create.rs:3736-3758`, the step-10 block `if let Some(ch) = &chain { … Chain::read_all … chain_wide … }`.
  The row is `fj1_add_chain_checks_on_new_card` (TRACE L6316). It quotes "`create --addendum-to` and
  `create --supersedes` run the same checks over the chain with the new card in it".
- **Mutation, measured.** I changed `if let Some(e) = chain_wide {` to
  `if let Some(e) = chain_wide.filter(|_| false) {`, which disables the step-10 check. Results:
  - `cargo nextest run -p mr-cli --test cli_tests`: **2731 run, 2731 passed**.
  - The `fj1_|m1x` subset: 1102 of 1102 passed.
- **Why it cannot fail.**
  - The row's CLI legs are a path refusal and the Q5 unused-key refusal. Both fire before step 10.
  - The chain checks themselves are tested only at codec level, with `Chain::read` over a hand-built card.
  - So `create` can lose spec step 10's last check ("the chain-wide checks with the new card in the chain")
    and stay green.
- **What breaks without it.** These are wrong cards, not refusals:
  - an addendum that repeats a shape (check 5);
  - an addendum that puts the hot seat in a second shape (check 4, a hot key in a second spend path).
- **The check works today.** Measured with a probe:
  - An addendum of N with `--shapes` = `wsh(multi(2,@0,@1,@2))` exits 1 with
    "mr: shape 0 of card f79525197a3787c2 and shape 0 of card 2d99a2ebfcda61e6 are the same shape: a chain holds each shape once".
  - An addendum of HN with `wsh(or_d(pk(@0),pk(@2)))` and X0's record at @2 exits 1 with
    "mr: seat @2, the hot seat, is in shape 1 of card 8c0ee14407a62551 and in shape 0 of card 00e40340586b03af: the hot seat is in one shape of a chain".
- **Context.** This is the step that step S changed without being asked (the contiguity/AT7 skip). Its only guard is unpinned.
- **Fix wording.** Add two CLI legs to `fj1_add_chain_checks_on_new_card`, and add them to its TRACE row text too.
  1. A's command with `--shapes` replaced by `shapes(&["wsh(multi(2,@0,@1,@2))"])`, `--word1` dropped,
     `--keys` set to `key('B',0,0) key('C',1,0) key('F',2,0)` and roles `N_ROLES`. Expect:
     - exit 1;
     - one stderr line that starts `format!("mr: shape 0 of card {} and shape 0 of card ", n.digest)` and ends
       " are the same shape: a chain holds each shape once";
     - stdout has no card strings.
  2. `--addendum-to HN --no-other-addenda --shapes shapes(&["wsh(or_d(pk(@0),pk(@2)))"]) --keys key('B',0,0)`
     and `@2=<record_at(X0, 2, 0)>`, with roles `HN_ROLES`. Expect:
     - exit 1;
     - a stderr line that starts "mr: seat @2, the hot seat, is in shape 1 of card <HN.digest> and in shape 0 of card "
       and ends ": the hot seat is in one shape of a chain".

  Each leg fails under the mutation above.

**Answer to the special question (step S skip).** Skipping SlotGap, SlotOverlap and TwoSuccessors at step 10
cannot let a bad chain through:
- The new addendum's σ_base is `next_free_slot()`, and `need ≤ room()` is checked at step 7.
- A carry-over's shapes are the σ-ordered chain shapes.
- A room successor is a new set.
- Any second successor of the base is refused at step 3: AT6 for a `--card` or `--sibling` that names the base.

So every finding that is skipped either already fired at steps 5 and 6, or cannot arise.
`NewSeatsStart` with `room_successor_text` at step 10 is unreachable too, because step 6 refused it first.

## Minor

- **M-1 [build] Refusal order, step 8.**
  - Spec step 8: for a seat that an addendum or a room successor adds, "today's refusal of a seat with no letter",
    then AT15.
  - The build: AT15 (and AT17) fire in `chainrun`. The no-letter refusal fires only at step 10, which is also after step 9's hot refusals.
  - Measured: an addendum of N over `wsh(multi(2,@0,@3,@4))`, @3 with no letter source and `--word1 @4=<C word>`, prints AT15 for @4 first.
  - Fails closed. Conditions: a new seat with no letter, plus a second error (a used letter, or a hot refusal).
- **M-2 [build; plan H0 defect] A room successor that drops the hot parent's seat.**
  - Plan H0 fixes `@<p>` on the predecessor, and spec §5d does not decide this case.
  - Probe HP: @0 D, @1 hot (child of B), @2 B. Room successor over `wsh(or_d(pk(@0),pk(@1)))`, which drops @2. Measured:
    - With `--replace @1 --hot-child E:24 …`: "`--hot-child E:24`: seat @1's hot child on this card is a child of B, its parent, which seat @2 keeps".
      That is false: the same run prints "seat @2 (letter B): dropped by this card".
      It also refuses the fresh-parent path that spec allows "when the hot parent fills no seat".
    - AT81 adds "and `--hot-parent-fp <fp>`" although B fills no seat on the new card.
  - The printed remedy `--hot-child B:24` runs (exit 0).
  - Fails closed. Conditions: a room successor; the hot seat below its parent's seat; that seat dropped; a new parent wanted.
  - For the spec thread: decide whether "fills no seat" is judged on the successor.
- **M-3 [build] Remedies that ask for a key the run does not need.**
  - The kit re-mint note for a carry-over that keeps the hot seat (`hot_kept`) always says to give `@h=` the hot device's record.
    When a card in the chain keys @h in its Pubkeys TLV, no key is needed. A given key must equal the entry, so the note does no harm.
  - Same class: the no-key list's wording for keyed seats.

## Nits

- N-1. A room successor given `--replace @i` of a dropped seat lists `--replace @2` in its re-mint note (measured).
  It is harmless, since the re-mint ignores it again.
- N-2. A room successor that keeps a dropped seat's `--keys @2=` is refused with "`--keys @2`: the template has no placeholder `@2`".
  A chain run has no template. The refusal fails closed.
- N-3. Graded as asked: `create`'s card read refusal "`--card` value 1:" against the other verbs' "card 2:".
  It matches spec step 2 ("naming its flag and value position"), and STOP 11 leaves `create` out of the manual paragraph. Consistent, not a defect.

## Case table: decided outputs, verified

| run | seat class | letter | round | AT lines | evidence |
|---|---|---|---|---|---|
| addendum | parent seat | live card's | live card's | none; key unused → `addendum_key_unused` | A fixtures, Q5 leg |
| addendum | new seat | `--word1` or seed; AT15 if used; AT17 if none free | 0 | none | `fj1_add_*`, probe M-1 |
| carry-over | kept | as on the cards | as on the cards | AT89 kept-fp (TLV chain) | `fj1_succ_*` |
| carry-over | `--replace`, same letter | old | 1 + max (retired included) | AT77 privacy; AT15 on fp mismatch | `fj1_succ_privacy_fingerprint_refused` |
| carry-over | `--replace`, new letter | fresh (AT15/AT17) | 1 + max | AT77 seed | `fj1_succ_at77_seed_replacement` |
| room | kept, not in `--replace` | old | 1 + max | AT89 kept-fp | `fj1_succ_room_kept_fingerprint_refused` |
| room | `--replace` (STOP 2 Q2) | open; AT88, AT15, AT77 apply; no AT89 kept-fp | 1 + max | AT77 | shape-flags row; probe: privacy @1 → "seat @1: letter C kept, round 1"; mutation M1 → 7 tests fail |
| room | `--replace` of a dropped seat (STOP 3) | ignored | — | AT89 dropped line only; exit 0 | `fj1_succ_room_replace_dropped_seat_ignored`; mutation M3 → that test fails |
| room | added seat ≥ chain_m | `--word1` or seed | 0 | none | probe: letters [B,C,F,G], @3 round 0 |
| room | hot kept (SameChild) | X | 1 + max | AT77 hot kept, warning | `fj1_hot_at81_then_room_keeps_child`, probe p9b |
| either | hot in `--replace` (NewChild) | new child's | 1 + max | AT77 hot forms | `fj1_hot_replace_next_child`, p9d |
| carry-over | hot kept (Kept) | X (record_letters) | unchanged | none; no-key names the hot device | `fj1_hot_carry_over_kept_hot_key` |

`check_roles` hot-first applies only when `addendum_seats.is_some() && hot.is_none()`, so no first card's order changes.

For `--replace`:
- `conflicts_with = "addendum_to"` gives clap's conflict text, exit 2 (measured).
- Without `--supersedes`, clap's missing-required text, exit 2 (measured).
- A `--sibling` equal to the predecessor exits 0 on S and on HN's hot successor and room successor (probes p8, p11).

## Create-input table: printed commands run

| printed advice | run | result |
|---|---|---|
| AT81 remedy `--hot-child B:24` + seed | p9b, `fj1_hot_at81_*` | exit 0 |
| AT82 remedy `--hot-child B:24` | p9d | exit 0 |
| AT84 (a) `--replace @h`, no `@h=` / (b) drop `--hot-child` / (c) `--room 16 --shapes` | `fj1_hot_at84_then_each_remedy` | exit 0 each |
| AT80 parent kept / replaced / seatless / seatless fresh | `fj1_hot_at80_*` | exit 0 |
| AT85 add `--replace @h` | `fj1_hot_at85_then_runs` | exit 0 |
| AT89 kept-fp "give `--replace @i`" (room) | shape-flags row, room leg | exit 0 |
| re-mint note (room, `--replace` dropped) | same inputs as p3 | exit 0 |

Flags checked against clap: `--addendum-to`, `--supersedes`, `--replace @i`, `--card`, `--no-other-addenda`, `--room`.

## False-PASS hunt (mutations)

- **M1.** Room `--replace` letter opening removed (`chainrun.rs:929`, limited to CarryOver): 7 tests fail. Pinned.
- **M2.** Step-10 chain check disabled: 0 of 2731 fail. That is I-1.
- **M3.** Dropped-seat `--replace` filter removed (`chainrun.rs:893`): `fj1_succ_room_replace_dropped_seat_ignored` fails. Pinned.

## External facts

There is no BIP or codex32 surface in this slice. The convention path `m/270028'/<coin>'/(32·r+i)'` and the round inference in `round_on` match spec §5d.

0 / 1 / 3 / 3
