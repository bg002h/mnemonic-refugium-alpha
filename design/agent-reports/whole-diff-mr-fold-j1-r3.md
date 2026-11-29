# Fold J1 build: whole-diff review r3 (of the r2 I-1 fix)

Scope: `git diff a31a8906..2273a133` (fix `92be20a0`, FOLLOWUPS `910ca937`,
fold report `2273a133`). Fix author: Sonnet, high effort. Reviewer: Opus.
Runs: a `git archive 2273a133` copy with a scratch probe file
(`zz_r3_probe.rs`, 6 probes), pinned Rust 1.85.0, dev profile (opt-level 2).
The probe fixtures are N, A and A2 from `fj1_common`, and Y2 as in
`fj1_add.rs`. The scratch was removed at the end.

## Q1: does the fix close r2 I-1?

**Yes.**
- **Card seat.** `NewSeat::card_seat` is set before the used-seats filter
  (create.rs:3521). `collision()`, the more-hits suffix and the hot test use
  it. Measured: A2 (`@1,@3`) against Y2 prints "seat @3", where the r2 head
  printed "@1".
- **Run kind.** `RunKind::Addendum { new: &changed }` and `Successor`; a
  first card gets `None`. The successor and first-card texts are unchanged,
  checked byte for byte against the old format strings.
- **Exact text.** A python split of the r2 report's step-3 text into its two
  clauses, `@<i>` substituted, gives the following:
  - both clauses occur verbatim in sibling.rs:1182 and :1185;
  - the probe stderr for A, A2 and S0-based runs ends with exactly the
    matching clause ("3 ends parent", "3 ends new");
  - only one clause prints per line.
- **TRACE legs.** The legs on `fj1_add_sibling_exemption` and
  `fj1_succ_sibling_exemption` match the test code. The parent-seat leg's
  remedy run adds `--no-other-addenda`, which the printed text omits. The
  bare run names it (exit 2: "`--supersedes` needs every addendum … or
  `--no-other-addenda` when it has none"), so the leg is honest.

## Q2: judgement call A, the A2 case (run)

A2 (`--addendum-to N --card A`) plus `--sibling Y2` exits 1 and prints the
parent-seat clause with `--replace @3`. Each step, followed literally:

| Step | Exit | Result |
|---|---|---|
| `create --supersedes N --replace @3` (bare) | 2 | "needs every addendum of card f795… with `--card`, or `--no-other-addenda`": names the next input |
| the same with `--no-other-addenda` (wrong: A exists) | 2 | "`--replace @3`: seat @3 is on no card of this chain" |
| `--supersedes N --card A --replace @3 --word1 @3=<G> --keys … G3r1` | 0 | SA3: "seat @3: letter G kept, round 1: … (privacy replacement)" |
| A2's command on SA3, keeping `--card A` | 2 | "needs every addendum of card <dSA3> with `--card`, or `--no-other-addenda`" |
| the same with `--no-other-addenda`, G3r0 | 1 | path refusal naming round 1, m/270028'/1'/35' |
| the same with `--no-other-addenda`, G3r1 | 0 | correct |

There is no wrong card and no wrong seat, and every misstep refuses and
names the next input. The implementer's reading is the right one. Under the
r2 report's literal rule ("not a seat of the parent card", so the new-seat
clause), A2 would print `--word1 @3=WORD1`. Measured: that exits 1 ("seat 3:
`--word1 @3` gives letter I, but `--seat-map` gives letter G"), a remedy
that cannot work. "Does this run add the seat" is the correct test. The
label "a seat of the parent card" is inexact for A's seat @3: see N-1.

## Q3: judgement call B, `<live card>`

Other remedies use angle-bracket placeholders the same way: `mr repair
<strings>`, `mr member <card> …`, `--seeds <these words>` (child.rs:235),
and spec `<chain cards>`. A holder is not misled, because the bare run names
the next input. Not graded beyond N-2.

## Q4: the deferred-minor `mr-fold-j1-r2-i1-other-filtered-index-prints` (measured)

### I-1 [pre-existing; filed by the fold as `deferred-minor`, re-graded] `letter_reuse` names the wrong seat, on stdout and in the kit notes

- **Where.** `crates/mr-cli/src/create/sibling.rs:1439-1453`. `i` is the
  index into the filtered `new_seats`. It is used for the hot test (:1440)
  and for `who` (:1453).
- **Measured.** Y4 is a set with seat map K,C,M (`--accept-typed-letter @1`,
  keys K0 L1 M2), so its seat @1 is letter C on another seed. `A2 +
  --sibling Y4` exits **0** with:
  `warning: the seed of seat @0 has letter C, as set de02e28c9ec666e1's seat @1, which is another seed: …; choose another letter unless the old seed's plates are gone`.
  - A2's letter-C seat is **@1** (Bob's). Seat @0 is Alice's letter B,
    which A2 does not use.
  - The same line is written into the kit notes (`kc.sibling_notes`,
    create.rs:3892). Measured: it is on stdout's kit sheet, indented.
- **Grade.** Important. The run does not fail closed: it exits 0, and a
  durable kit sheet tells the heir that the seed at seat @0 has letter C,
  which the card contradicts. Likelihood test condition (1) fails. The case
  is ordinary: any addendum that leaves a lower parent seat unused (A2's
  shape), plus a sibling that reuses one of its letters, which is exactly
  what this warning is for. The FOLLOWUPS entry's "It fails closed" is true
  only of the undecidable refusal.
- **Fix.** In `letter_reuse`, iterate `for s in seats.iter()` and make two
  changes:
  - replace `if Some(i as u8) == hot_seat {` with `if Some(s.card_seat) == hot_seat {`;
  - replace `None => format!("the seed of seat @{i}"),` with `None => format!("the seed of seat @{}", s.card_seat),`.
- **Test** (a leg on `fj1_add_sibling_exemption` or a new `fj1_add` row).
  Y4 as above, then `A2 + --sibling Y4`:
  - exit 0;
  - a stderr line exactly "warning: the seed of seat @1 has letter C, as set <idY4>'s seat @1, which is another seed: while that set's plates stay in the kits (§4), an heir holds two seeds of letter C; choose another letter unless the old seed's plates are gone";
  - stdout holds the same text as a kit note;
  - no output holds "the seed of seat @0".
  - On `a31a8906`/`2273a133` it prints "@0", so the leg is RED today.
- **Note.** The hot test at :1440 cannot misfire today, because
  `--addendum-to` conflicts with every hot flag and `ChainRun.hot` is `None`
  on an addendum (chainrun.rs:686). Change it anyway, for consistency.

### Undecidable-seat refusal: M-1 (below)

Measured: Z is a first card with `--no-fingerprints`, `--round @0=1` and
seats K,L,M,I. Its md1 card (`(0, 0) md1 card:`) given to A as
`--sibling`: exit 1, "mr: md1 af555a49's seat @3 (--sibling) and this card's
seat **@1** are both at m/270028'/1'/3': cannot tell …; pass the sibling's
keys with `--sibling-keys`". The card seat is @3.

### More-hits suffix on an addendum: M-2 (below)

Measured: Y5 is a set on B0, L1, M2 and G3 (H typed). `A + --sibling Y5`:
"…seat @0 collides …; an addendum cannot change a seat's round: for a seat
of the parent card, … `--replace @0` …, then make this addendum on that
successor; this card's seat @3 collides with it too: **bump each colliding
seat's round**".
- The line contradicts itself.
- Applied literally to the successor (`--replace @0 --replace @3`): exit 2,
  "seat @3 is on no card of this chain".
- Following the head clause alone (S0, then A on S0 with `--sibling Y5`):
  exit 1 with the correct new-seat clause for @3, whose remedy runs.

## Q5: advice lens on the texts the fix changed

- **Parent clause.** Runs on A/N (the TRACE leg) and on A2/N (Q2).
- **New-seat clause.** It runs when followed in full (another seed's word
  1, its key and its role). Followed narrowly, it loops; see M-3.
- **Successor text.** Unchanged. The Y3 guard leg prints card seat @2, as
  it should, since a successor's used seats are contiguous.

## Minor

- **M-1 [pre-existing]** sibling.rs:1040, undecidable refusal prints the filtered index ("this card's seat @1 … at m/270028'/1'/3'"). Fix: `seats[i].card_seat` in place of `{i}`. Minor by the likelihood test: (1) it fails closed; (2) its remedy (`--sibling-keys`, the sibling's seats) does not use the number; (3) it needs an md1 sibling with no fingerprints, given without `--sibling-keys`, and an addendum skipping a lower parent seat. One token, same function as the fixed lines: fold it with I-1.
- **M-2 [pre-existing, in the line the fix rewrote]** sibling.rs:1082, the suffix "bump each colliding seat's round" on an addendum. It contradicts the line's own lead, and for a new seat it cannot be done. Minor: (1) it fails closed (measured above); (2) the suffix prints no command, and the head command runs; (3) it needs a colliding sibling, and the collision must span a parent seat and a new seat. Suggested: on `RunKind::Addendum`, end with "; this card's seat(s) … collide(s) with it too: the same applies to each" (the spec thread to word it).
- **M-3 [from-fix, ruled text: spec-must-decide]** New-seat clause (sibling.rs:1182), two text defects:
  - `--word1 @3=WORD1` alone, with the old key kept, reprints the identical refusal. Measured: exit 1, same line. It should say the new seed's key goes with it: "(`--word1 @3=WORD1` and its key in `--keys @3=`)".
  - "or, for a move, every seat's (§4)" has lost its noun ("every seat's" what?). On an addendum, the parent seats cannot change at all.
  - This is Brian's adopted build reading, so it goes to the spec thread with `mr-fold-j1-r1-sibling-collision-successor-wording`, not to the build.

## Nit

- **N-1 [from-fix]** sibling.rs:1185: on A2, "for a seat of the parent card" labels seat @3, which is an earlier addendum's seat, not N's. The action is right (Q2). The spec thread could word it "for a seat a card of the chain fixes".
- **N-2 [from-fix]** `<live card>`: on an addendum the run knows the live card. Printing its digest (as AT-texts print `<dN>`) would remove one lookup. Not misleading (Q3).

## Re-grade of deferred items in touched text

- `mr-fold-j1-r2-i1-other-filtered-index-prints`, the `letter_reuse` half: now **I-1** (exit 0, wrong seat on a kit sheet). Its undecidable half stays Minor (M-1), and its suffix half stays Minor (M-2).
- `mr-fold-j1-r1-sibling-collision-successor-wording` (`spec-must-decide`): its recorded build reading is byte-equal to the code. It gains M-3 and N-1.

## Fold accounting

The r2 fix (`92be20a0`, `910ca937`) was authored by Sonnet at high effort.
From that fix: 0 C, 0 I, 1 M (M-3, ruled text), 2 N. Pre-existing: 1 I (I-1,
mis-graded `deferred-minor` by the fold), 2 M. r2 I-1 is CLOSED.

0 C / 1 I / 3 M / 2 N
