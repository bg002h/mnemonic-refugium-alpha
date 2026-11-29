# Fold J3 spec: J3-OPEN-R1 architect answers (Opus, high)

Worktree `mr-fold-j3`, branch `spec/fold-j3`, head `1913d9c2`. Read-only;
this file is the only edit. Inputs: `fold-j3-spec-r1.md` (I-1..I-10),
`fold-j3-r1-fold.md` (Q1-Q6), SPEC §5f's "J3-OPEN-R1 questions" and its
six markers, TRACE's one marker.

**Picks.** Q1 A (written as an exhaustive either/or), Q2 A, Q3 D (A plus
the reached rule), Q4 A (with the rows completed and one ordering
decided), Q5 B, Q6 A. **Beyond-literal choices:** all three FOLLOWS, 0
CHOICE.

## Machine checks (all run at this head)

Binary: `cargo build --locked -p mr-cli` (target on /scratch): exit 0;
`target/debug/mr --version` → `mr 0.1.0-dev (1913d9c2)`. Tip H = 1000000,
T = 1900000000. Seeds and records from the checker's
`mr-check-scratch/fx/N.sh` and `HS.sh` (N's B and C; HS's B and D = HN's).
Fixtures built in my scratchpad, not in the worktree.

1. **OD builds.** `mr create --network testnet --height 1000000 --time
   1900000000 --shapes OD.shapes --seat-map B,C --keys "@0=<N rec 0>"
   "@1=<N rec 1>" --role alice=creator:B --role bob=heir:C
   --no-other-cards-on-these-paths`, `OD.shapes` = `template
   wsh(or_d(pk(@0),and_v(v:pkh(@1),after(999000))))` / `slots none` /
   `delta-blocks 52560`: exit 0; one string
   `mr1q2qyyter2scsqzyh40veqyppqqxpxpgnxjakqq08evqhsjxce4v2m2ysrxu46sepra64mgty`;
   prints "anchor: height 999,000 (the template's after())", "slot 0: the
   @1 path opens at height 1,051,560 (≈ 2031-02-02)", "earliest epoch the
   tool will hand out (≥ 30 days): 1"; "kit bob (heir): … mk1 plates: seat
   @0". `OH_TEMPLATE` (root_fixtures/mod.rs:424) is
   `wsh(or_d(pk(@0),and_v(v:pkh(@1),after(1260000))))`: unreached at H, so
   it cannot serve (fold's claim confirmed).
2. **What "reached" means in `member --for-spend`** (OD, `--seeds "<C>"
   --keys "<OD kit plate @0>"`, path @1):
   - H = 998999, e 0: "opens 2030-03-17 (less than 1 hour)"
   - H = 999000 (lock = tip), e 0: **"open now"**
   - H = 1000000, e 0: "open now"; e 1: "opens 2031-02-02 (322 days)"
   - H = 1051560 (lock(1) = tip), e 1: **"open now"** ("deadline height
     1,051,560 (reached)"); e 2: "opens 2031-02-09 (328 days)", deadline
     1,104,120.

   Code: `mr-codec/src/handout.rs` `spend_path_lines`: `if at <= t { "open
   now" }`, t = `tip_on(axis, tip)`, on either axis. So a lock equal to
   the tip is reached.
3. **What `mr current` does** (OD, `--slot 0`):
   - `--lead 0`, H = 1000000: "warning: --lead 0 is below --min-lead 30:
     the lead used is 30, …"; "slot 0: epoch 1".
   - `--lead 0 --min-lead 0`, H = 1000000: "slot 0: epoch 1" (= e_0).
   - `--lead 0 --min-lead 0 --accept-tip`, H = 999000: **"slot 0: epoch
     0"**, "deadline height 999,000 …; lead achieved 0 days". e_0 is 1
     there (item 2).
   - Same, H = 1051560: **"slot 0: epoch 1"**. e_0 is 2 there.

   So `current` and `member --for-spend` disagree exactly at lock = tip,
   and `--min-lead` (default 30 days) moves `current` further. The gloss
   is false, as the fold said.
4. **AT48's printed command on OD runs** (row (i)'s run-what-you-print):
   `mr member <OD> --network testnet --epoch 1 --slot 0 --for-spend
   --height 1000000 --time 1900000000 --seeds "<C>" --keys "<OD kit plate
   @0>"`: exit 0; "path @0: nothing you gave signs it: it needs @0; open
   now", "path @1: your seeds sign it; opens 2031-02-02 (322 days)".
5. **HN built** (TRACE's command, `--no-other-cards-on-these-paths`, device
   name on stdin): exit 0; "kit mk1 plate for seat @0", "@2"; "extra plate
   for seat @0/@1/@2"; no "kit mk1 plate for seat @1" (fold's claim
   confirmed). The extra plate for @1 has 3 strings.
6. **Q5 both options run.** `mr member <HN> --network testnet --epoch 0
   --slot 0 --for-spend --compromised --height 1000000 --time 1900000000`
   with:
   - A, `--seeds "<B>" --keys "<HN extra plate @1, all 3 strings>"`: exit 0.
   - B, `--seeds "<B>" "<D>"`, no `--keys`: exit 0.

   Both print "(b) a member of the new set, once it is in every kit, where
   such a path is open" and "(c) when neither is ready …". Their stderr
   differs only in the seat-@1 line, the path-@1 signer clause and the
   printed `--keys`/`--seeds` re-runs; stdout is identical.
7. **Knock-on completeness (I-6).** In TRACE, every row pinning "counted as
   gone: its" carries "if a root made" except
   `fj3_destroyed_root_signer_gone`, the only one that passes
   `--root-letters`.
8. **Quotes** my rows use, checked with the checker's whitespace
   normalisation against the current SPEC: each found once ("never <P>'s
   same child"; "set up the hot wallet on a new device from the successor's
   new hot child (below)"; "(hot): counted as gone: its parent <P>'s plates
   and a signer holding"; "run this again adding `--root-letters` with the
   letters from every"; "For the surviving seats (AT43) and for <U> (AT48
   and"; "A deposit at an older epoch opens sooner"). Q2's quote "its gone
   seats its new seats that are gone" exists only after the Q2 edit below.

## Q1: AT42's `hot` line when the hot parent's seed has no carrier left

**Pick: A**, written so that the two forms cover every case.

**The user's moment.** HN. A fire takes Alice's B plate and B signer; her
phone is missing. Bob, who holds D, runs `hot --destroyed ms1@0
--destroyed signer@0 --held @1`.
- @0 is gone, so `@0` is in <R>. AT47 prints H-S: "the successor takes a
  first hot child of <P'>, seat @0's new seed, never another child of B".
- AT42's branch, "If you are certain no one has the hot device", can only
  mean the successor's new child. No carrier of B is left to re-derive
  B's child 24/0, and the successor's hot seat is not that child anyway.

**Rejected options.**
- **B (same-child form): Important.** It is wrong advice and not
  fail-closed. It contradicts AT47's hot line in the same run. Either the
  user cannot follow it (B is gone), or, if a kit holds the hot child's own
  ms1 plate, it sets up a wallet whose key is in no successor shape.
- **C:** not a text, so it leaves the stop open.

**SPEC** (AT42, L23306-23313). Replace:

> for `hot`, "set up the hot wallet again on a new device from <P>'s same
> child" only when `@<h>` is in <R> because of `hot` alone, and, when the
> run also compromises the parent, "set up the hot wallet on a new device
> from the successor's new hot child (below), never <P>'s same child"
> (review r1 I-2) <!-- J3-OPEN-R1: Q1 -->;

with:

> for `hot`, when `@<h>` is in <R> only because `hot` is named plain (its
> parent seed is not compromised and has a carrier left), "set up the hot
> wallet again on a new device from <P>'s same child"; otherwise (its
> parent seed is also compromised, or has no carrier left), "set up the
> hot wallet on a new device from the successor's new hot child (below),
> never <P>'s same child" (review r1 I-2; J3-OPEN-R1 Q1, option A);

This mirrors AT44's `hot` condition ("when `@<h>` is not in <R>: its
parent seed has a carrier left and is not compromised"), so the two lines
cannot drift apart.

**TRACE** (new row):

| §5f | L23310 | "never <P>'s same child" | (J3-OPEN-R1 Q1 option A) HN, `hot --destroyed ms1@0 --destroyed signer@0 --held @1` (B has no carrier left and is not compromised): exit 0; AT42's line for `hot` "If you are certain no one has the hot device: set up the hot wallet on a new device from the successor's new hot child (below), never B's same child"; no line holds "again on a new device from B's same child" | O | FJ3 | fj3_at42_hot_parent_no_carrier | |

## Q2: an addendum given alone, its gone seats

**Pick: A.**

**The user's moment.** Alice has only AH, the addendum, at hand. G's plate
and signer burned: `--destroyed ms1@3 --destroyed signer@3 --held @0`.
Step 7 lets this through, since @3 is a new seat.
- Under **B**, the gone seats would be "new seats in `T_c`". `T_c` is
  built from plain items only, so the gone seats are empty and so is <R>
  (AT41 needs plain items). AT47 prints only when <R> is not empty, so
  **AT47 prints nothing**: no "next:" and no give-the-base-card line.
  AT43 still prints "seat @3 (letter G): counted as gone …" and its shape
  verdicts. The user learns that G is gone and is never told that a
  successor is needed or how to get its command.
- Under A, "then make a successor replacing seats @3" prints, <R> = {@3},
  and AT47 prints I-4's base-card line.

**Grade of B: Important.** It silently drops a needed step. That is not
fail-closed, so the likelihood test cannot make it Minor. A also matches
the general rule's "likewise": the gone seats are the card seats of the
live chain that are gone, not those in `T_c`.

**SPEC** (*The live chain's seats*, L23170-23173). Replace "its
compromised and gone seats are its new seats in `T_c` (review r1 I-4)
<!-- J3-OPEN-R1: Q2 -->." with:

> its compromised seats are its new seats in `T_c`, and its gone seats its
> new seats that are gone (review r1 I-4; J3-OPEN-R1 Q2, option A).

**TRACE** (new row):

| §5f | L23172 | "its gone seats its new seats that are gone" | (review r1 I-4; J3-OPEN-R1 Q2 option A) AH alone, `--destroyed ms1@3 --destroyed signer@3 --held @0`: exit 0; "then make a successor replacing seats @3"; "seat @3 (letter G): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made G, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds G, on a signer or its own ms1 plate, runs this again adding `--held @3`, and G is not gone"; AT47 is "next:" then "card <dAH> is an addendum of set <HN's set id>: a successor replaces its base card's seats too: give the base card and every other card of this set with `--card`, and run again for the successor's command" and nothing else | O | FJ3 | fj3_addendum_alone_gone_seat | |

## Q3: the epoch at which openings are read

**Pick: D**, which is A (drop the gloss) plus one clause.

The clause states the reached rule that e_s uses: `member --for-spend`'s
rule, `at <= t` (check 2). It also says that e_s is not `mr current`'s
epoch. The measurement shows the two verbs disagree at lock = tip
(check 3), so the spec must say which one e_s follows.

**The user's moment.** Bob runs AT48 on OD while the tip is anywhere
between 1,021,000 and 1,051,559, that is, member (1, 0)'s lock is less
than 30 days away.
- An implementer who follows the gloss (`current --lead 0`) gets lead 30,
  so epoch 2. AT48 then prints "opens to you at height 1,104,120" for
  funds at (1, 0) that open at 1,051,560.
- The older-epoch line covers only members below e_s, so it says nothing
  about (1, 0).

**Rejected options.**
- **C (keep the gloss): Important.** Followed literally, it gives a wrong
  opening, late by one Δ.
- **B (`--min-lead 0` plus the equality exception):** correct today
  (check 3). Rejected because it ties an internal value to another verb's
  guard flags, and because the exception still needs exactly the reached
  rule that D states. No wrong result today.
- **A alone:** acceptable. "Reached" is then inherited only through
  "paths are read as `member --for-spend` reads them", which the
  measurement shows is the point most worth stating.

**SPEC** (*Paths*, L23128-23131). Replace "(`mr current --lead 0 --slot
s`'s epoch, where a deposit made now goes) <!-- J3-OPEN-R1: Q3 -->."
with:

> (a lock is reached when its value is at most the tip's on its axis,
> `--height` for a height lock and `--time` for a time lock, as `member
> --for-spend` reads it, so a lock equal to the tip is reached; e_s is not
> `mr current`'s epoch, which never goes below `--min-lead` and takes a
> lock equal to the tip as not yet reached; J3-OPEN-R1 Q3, option D).

**TRACE:** the boundary case is a clause of Q4's row (i): the run at
`--height 1051560`.

## Q4: fixture OD and its two rows

**Pick: A**, with three things A left undecided now decided:
1. Row (i) also gets the older-epoch line. Member (0, 0) changes AT48's
   line there, because <U>'s C path is open now at (0, 0).
2. The older-epoch line's position. It and AT48's "E and S" line both
   attach "after" the same AT48 line, so their order is otherwise
   undecided.
3. Row (i) gets a boundary run (Q3) and a run of its printed command
   (check 4).

**The user's moment.** Bob is the heir (C), and Alice's B signer is
stolen: `signer@0 --held @1`.
- AT38 says that B spends shape 0 now. That is right at every epoch.
- At e_0 = 1, AT48 tells Bob that his C path opens at 1,051,560, gives a
  runnable `mr member` (check 4), and adds that an older deposit may open
  sooner. It does, at (0, 0) (check 2).

**Rejected options.**
- **B: CHOICE beyond the remit.** It changes the owner-approved C′ "With"
  clause to tell the heir to fetch the thief's seed. It is not a wrong
  verdict, but it is a design change and not a fold decision.
- **C (no fixture or rows): Important.** I-5's rule (e_s) would have no
  row, which is exactly the gap I-5 found ("no row can catch it").

**SPEC** (*Paths*, L23131-23135). Replace:

> print once "a deposit still at an older epoch may open sooner: `mr
> member … --for-spend` on its member gives its paths" (review r1 I-5)
> <!-- J3-OPEN-R1: Q4 -->.

with:

> print once, right after that line (and so before AT48's "E and S" line),
> "a deposit still at an older epoch may open sooner: `mr member …
> --for-spend` on its member gives its paths" (review r1 I-5); a member
> (e, s) below e_s changes a line when that line, computed with (e, s) in
> place of (e_s, s), would read otherwise or not print (J3-OPEN-R1 Q4).

**TRACE fixture** (add to the Fixtures list, after NA and NS):

> - OD (review r1 I-5; J3-OPEN-R1 Q4): `mr create --network testnet
>   --shapes OD.shapes --seat-map B,C --keys @0=B0r0 @1=C1r0 --role
>   alice=creator:B --role bob=heir:C --no-other-cards-on-these-paths` with
>   the tip, `OD.shapes` one block: `template
>   wsh(or_d(pk(@0),and_v(v:pkh(@1),after(999000))))`, `slots none`,
>   `delta-blocks 52560`. Member (e, 0)'s lock is height 999,000 + 52,560 ·
>   e. Member (0, 0)'s is reached at H; member (1, 0)'s, 1,051,560, is
>   not, so e_0 = 1. The fixture asserts that `create` prints "slot 0: the
>   @1 path opens at height 1,051,560 (≈ 2031-02-02)". Bob's kit (heir:C)
>   holds OD's mk1 plate for seat @0. `<OD's strings>` is its one string.

**TRACE rows** (new):

| §5f | L23126 | "For the surviving seats (AT43) and for <U> (AT48 and" | (review r1 I-5; J3-OPEN-R1 Q3 option D, Q4 option A) OD, `signer@0 --held @1`: exit 0; AT38 "EMERGENCY. Whoever holds the signer holding B can spend shape 0 now without anyone else: B alone meets its threshold. Sweep shape 0 first."; AT48 "you cannot sweep shape 0 now with the seeds you hold. Its C path opens to you at height 1,051,560; then sweep it with `mr member <OD's strings> --network testnet --epoch E --slot S --for-spend --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS`." (no `--shape`: OD has one shape), the next line "a deposit still at an older epoch may open sooner: `mr member … --for-spend` on its member gives its paths", then AT48's line starting "E and S: "; no line holds "as well" or "No path of it opens"; the same run with `--height 1051560` (member (1, 0)'s lock equal to the tip, so reached, and e_0 = 2): AT48 holds "Its C path opens to you at height 1,104,120"; (run what you print) the AT48 command with E = 1, S = 0, THEIR_SEEDS "<seed C's words>", KIT_PLATES OD's mk1 plate for seat @0 (the plate the `mk encode` command of OD's "kit mk1 plate for seat @0" line prints), no KIT_SEAT_CHECKS: exit 0, "path @1: your seeds sign it; opens 2031-02-02 (322 days)" | O | FJ3 | fj3_od_at48_reads_e_s | |
| §5f | L23131 | "A deposit at an older epoch opens sooner" | (review r1 I-5; J3-OPEN-R1 Q4 option A) OD, `--destroyed ms1@0 --destroyed signer@0 --held @1`: exit 0; no AT38 or AT39; AT43's lines, in this order: "shape 0: frozen until height 1,051,560, then spendable by C (its C path)", "a deposit still at an older epoch may open sooner: `mr member … --for-spend` on its member gives its paths", "then make a successor replacing seats @0", "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made B, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds B, on a signer or its own ms1 plate, runs this again adding `--held @0`, and B is not gone"; no line starts "sweep shape 0"; no line holds "still spendable now"; AT47 follows with <R> = @0 | O | FJ3 | fj3_od_at43_reads_e_s | |

## Q5: the plate in `fj3_destination_rule_lines`

**Pick: B.**

**The user's moment.** The hot device is stolen. The person who sweeps
with `--compromised` is Alice: HN's `alice=creator:B,D` holds both seeds,
and her kit holds no mk1 plate for D, because her role lists D. The
natural run is `--seeds "<B>" "<D>"`. It needs no plate minting in the
row and uses an existing fixture value ("<seed D's words>", as in
`fj3_at48_member_runs`).

**Grade of A:** no defect. It runs (check 6: exit 0, the (b) and (c)
lines print). It models a less typical holder (B's words plus the stored
extra plate for @1) and adds an `mk encode` step.

**TRACE** (replace the row's Rule cell and clear its Gate):

| §5f | L23700 | "a member of this card's successor (`mr lost-or-stolen` with `hot` prints its command)" | `mr member <HN's strings> --network testnet --epoch 0 --slot 0 --for-spend --compromised --seeds "<seed B's words>" "<seed D's words>" --height H --time T` (no `--keys`: B and D fill every seat, @2 by B's child; review r1 I-8; J3-OPEN-R1 Q5 option B): exit 0; its destination rule's (b) and (c) lines are §5f's, its other lines unchanged | O | FJ3 | fj3_destination_rule_lines | |

## Q6: rows for the new texts and re-runs

**Pick: A.** RULES' run-what-you-print and "one spec rule = one test row"
require them.

**Grade of B (leave to the plan): Important.** Three new printed texts or
re-runs would have no row, and one of them (I-6's re-run) is a command
the user is told to run.

**SPEC:** in AT43 (L23263-23265), replace "<rerun> as above with `@<h>`
(review r1 I-1) <!-- J3-OPEN-R1: Q6 -->." with "<rerun> as above with
`@<h>` (review r1 I-1)."

**TRACE** (new rows):

| §5f | L23261 | "(hot): counted as gone: its parent <P>'s plates and a signer holding" | (review r1 I-1; J3-OPEN-R1 Q6 option A) HS, `--destroyed ms1@E --destroyed signer@E --destroyed hot --held none`: exit 0; "then make a successor replacing seats @2"; "seat @2 (hot): counted as gone: its parent E's plates and a signer holding it, and the hot device, are destroyed; whoever still holds the hot child's own ms1 plate runs this again with `--held @2` in place of `--held none`, and the hot seat is not gone"; no "counted as gone" line for seat @0 or @1; its printed re-run is `fj3_carriers_held_hot_seat`'s command (run there) | O | FJ3 | fj3_hot_counted_as_gone_line | |
| §5f | L23309 | "set up the hot wallet on a new device from the successor's new hot child (below)" | (review r1 I-2; J3-OPEN-R1 Q6 option A) HN, `hot signer@0 --held @1`: exit 0; AT42's line for `hot` "If you are certain no one has the hot device: set up the hot wallet on a new device from the successor's new hot child (below), never B's same child"; no line holds "again on a new device from B's same child" | O | FJ3 | fj3_at42_hot_parent_compromised | |
| §5f | L23254 | "run this again adding `--root-letters` with the letters from every" | (run what you print; review r1 I-6; J3-OPEN-R1 Q6 option A) `fj3_destroyed_root_letters_clause`'s command with `--root-letters B,D` appended (RN's root made B and D): exit 0; no "counted as gone" line; "no seat is left without a plate or signer: every shape spends as before"; AT50 "D's signer is gone: restore a new signer from the root plate on the offline computer (see `mr procedure restoring-from-the-root-plate`)" (no ", or its own ms1 plate" clause: `ms1@1` is given with `--destroyed`); no AT47 | O | FJ3 | fj3_destroyed_root_letters_rerun | |

## The J3-OPEN-R1 paragraph (SPEC L23945-23988)

Replace its lead "(review r1's fold, …, for the owner; each spot is marked
`<!-- J3-OPEN-R1: Qn -->`, and nothing is applied for it)" with "(review
r1's fold, `design/agent-reports/fold-j3-r1-fold.md`; ruled by the owner,
each written at its spot)". Then, as in the J3-OPEN list:
- Q1, Q2, Q4, Q6: "**A (recommended)**" becomes "**A (decided,
  written)**".
- Q3: append "; **D (decided, written)**, A with the reached rule e_s
  follows stated (`member --for-spend`'s: a lock equal to the tip is
  reached) and `mr current` named as not this rule", and drop A's
  "(recommended)".
- Q5: "B, …" becomes "**B (decided, written)**, …", and A's
  "(recommended)" is dropped.

After the fold, `grep -c 'J3-OPEN-R1: Q' design/SPEC_refugium_mr1.md
design/TRACE_mr_v0_1.md` must print 0 for both.

## The fold's three beyond-literal choices

1. **I-6 knock-on to `fj3_destroyed_at43`, `fj3_destroyed_never`,
   `fj3_at48_not_gone`: FOLLOWS.** I-6's fix (b) adds the clause to <why>
   on every run "given no `--root-letters`", with no other condition. All
   three rows run without it, so as pinned before they would fail. The
   clause sits after "destroyed" and before "; whoever still holds", as
   <why> is followed. Check 7 shows the knock-on is complete.
2. **Status block summary and Build impact (3) openings wording:
   FOLLOWS.** I-5's fix moves the surviving seats' and <U>'s openings to
   (e_s, s). The old "openings at epoch 0 over every slot" / "members (0,
   s) over every slot" became false, and Build impact (3) is the build's
   contract (an `owed-to-build` line). The new words match *Paths* exactly
   (`T_c` at (0, s), the others at (e_s, s)). No wrong result.
3. **I-9 gloss after the closing quote mark: FOLLOWS.** The fix asks for a
   gloss, not printed text. In this spec, text inside the quoted line is
   printed, so putting the parenthetical inside the quote would make the
   build print it. Outside is the only placement that keeps the measured
   line "tip = 600,000,000, ≈ 2030-03-17; this must be the current tip"
   unchanged. No wrong result.

CHOICE count: 0.

## Out of scope (ungraded, for review r2)

- The older-epoch line prints "`mr member … --for-spend` on its member" with an
  undefined "…" and no way to name that member's epoch (a printed command
  that cannot run as printed), and e_s is undefined when every epoch of
  the slot has a reached lock (tip past the slot's end).
