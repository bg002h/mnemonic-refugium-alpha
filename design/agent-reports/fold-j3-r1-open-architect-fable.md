# Fold J3 spec: J3-OPEN-R1 Q1 to Q6, architect (Fable, high)

Worktree `/scratch/code/shibboleth/mr-fold-j3`, branch `spec/fold-j3`, head
`1913d9c2`. Inputs: `fold-j3-spec-r1.md` (I-1 to I-10), `fold-j3-r1-fold.md`
(6 STOPs, 3 beyond-literal choices), SPEC §5f's "J3-OPEN-R1 questions"
paragraph and its six `<!-- J3-OPEN-R1: Qn -->` markers, TRACE's one. Read-only
but this file. The other architect's report was not read.

**Picks.** Q1 A, Q2 A, Q3 D (A plus a negative gloss), Q4 A (the fixture
builds; two rows written, with the older-epoch line and the run-what-you-print
member runs added), Q5 B, Q6 A. Three beyond-literal choices: FOLLOWS, FOLLOWS,
CHOICE (harmless). Everything a command could settle was run on this head's
build (§3).

## 1. Picks

### Q1 (I-2): AT42's `hot` line when the hot parent is gone, not compromised

**Moment.** HN. Alice (creator: B, D) lost her phone in the move that also
burned B's ms1 plate and B's signer; she holds D on her second signer. She
runs `hot --destroyed ms1@0 --destroyed signer@0 --held @1`. B has no
carrier left: AT43 ends "then make a successor replacing seats @0, @2" (`@2`
because its parent is gone) and AT47 prints a successor whose hot child comes
from a new parent. AT42's `hot` line is the branch "If you are certain no one
has the hot device:". Under B (the same-child form) it tells her to set up
B/24/0 again: she cannot derive it (no carrier of B is left, and no kit role
of HN lists `hot`, so no child plate exists), and the successor she is told to
make in the previous line retires that child anyway. Under A she is sent to
"the successor's new hot child (below)", which is the only thing she can do.

**Pick: A.** The successor's-new-hot-child form, stated on the parent
directly so the two cases are exhaustive. Rejected: **B** prints an instruction
that cannot be followed (it needs a seed with no carrier) and contradicts
AT47 on the same screen: wrong advice, Important if chosen. **C** (a third
text) is not wrong, but a third branch for Sonnet to print and test buys
nothing: A's text is already true in this case (the child can be neither
re-derived nor kept).

**SPEC text** (replaces L23308 from `; for `hot`,` to the Q1 marker at
L23313):

```
restoring-from-the-root-plate`"; for `hot`, "set up the hot wallet
     again on a new device from <P>'s same child" when <P>'s seed has a
     carrier left and is not compromised (`@<h>` is in <R> because of
     `hot` alone), else "set up the hot wallet on a new device from the
     successor's new hot child (below), never <P>'s same child" (the run
     also compromises the parent, or its seed has no carrier left:
     review r1 I-2; J3-OPEN-R1 Q1, option A); for `root`, "keep the
```

**TRACE row** (new; it also carries Q6's I-2 case, so one row serves both):

| §5f | L23308 | "set up the hot wallet on a new device from the successor's new hot child (below), never <P>'s same child" | (review r1 I-2; J3-OPEN-R1 Q1 option A) HN, `hot signer@0 --held @1` (the parent compromised): exit 0; AT42's `hot` line is "If you are certain no one has the hot device: set up the hot wallet on a new device from the successor's new hot child (below), never B's same child"; HN, `hot --destroyed ms1@0 --destroyed signer@0 --held @1` (the parent gone, not compromised): exit 0; the same AT42 line, and AT43 ends "then make a successor replacing seats @0, @2"; in both, no line holds "from B's same child"; HN, `hot --held @1`: AT42's `hot` line is "If you are certain no one has the hot device: set up the hot wallet again on a new device from B's same child" | O | FJ3 | fj3_at42_hot_successor_child | |

### Q2 (I-4): the live chain of an addendum given alone

**Moment.** AH alone (Dan, cosigner: G, has only the addendum at hand). His
G plate and G signer burned: `--destroyed ms1@3 --destroyed signer@3 --held
@0`. No plain item, so `T_c` is empty. Read literally (B), the live chain's
gone seats are "its new seats in `T_c`" = none: AT43 prints "shape 0: never
spendable again: its funds are lost" (2-of-2 of B and G) and then no "then
make a successor replacing seats @3", <R> is empty so AT47 prints nothing,
while AT46 says "seats @3 left with no plate or signer". The run says the
funds are lost and names no successor: a wrong verdict, not fail-closed.

**Pick: A.** Rejected: **B** as above (Important if kept; it is also
incoherent, since gone seats come from `--destroyed` and `T_c` from plain
items, so the literal reading can never hold).

**SPEC text** (replaces L23169-23172, "the positional card is an addendum
… <!-- J3-OPEN-R1: Q2 -->. A"):

```
  the positional card is an addendum whose base card is not given, the
  live chain is that addendum alone: its compromised seats are its new
  seats in `T_c`, and its gone seats its new seats that are gone
  (*Carriers*; review r1 I-4; J3-OPEN-R1 Q2, option A). A
```

**TRACE** (extend `fj3_addendum_needs_base`, L6743, before its `mk1@2` case):
"`--destroyed ms1@3 --destroyed signer@3 --held @0`: exit 0; "shape 0: never
spendable again: its funds are lost"; "then make a successor replacing seats
@3"; "seat @3 (letter G): counted as gone: its ms1 plate and a signer holding
it are destroyed; if a root made G, its root plate still carries it: run this
again adding `--root-letters` with the letters from every line \"root … made
letters …\" in the kit notes of this set's cards; whoever still holds G, on a
signer or its own ms1 plate, runs this again adding `--held @3`, and G is not
gone"; AT47 is "next:" then the addendum text above and nothing else (J3-OPEN-R1
Q2 option A)".

### Q3 (I-5): how to state the epoch e_s

**Measured** (§3): on a lock 3,000 blocks ahead of the tip (NR), `member
--for-spend` at epoch 0 says "opens 2030-04-05 (18 days)", so e_0 = 0, while
`mr current --lead 0 --slot 0` warns and answers **epoch 1** (it searches at
`--min-lead` 30 days); `--lead 0 --min-lead 0` answers epoch 0. On a lock
equal to the tip (EQ), `member` says "open now" (so the lock is reached and
e_0 = 1) while `current --lead 0 --min-lead 0` answers **epoch 0**, "lead
achieved 0 days". So C is false in the common case and B is false at the
boundary it names. `current` also diverges where B does not say: it caps at
e_hi unless `--beyond-horizon` (`current::answer`, `top = last.min(hi)`), and
refuses a slot whose row leaves no path. A gloss that needs a growing list of
exceptions is a gloss Sonnet will implement by calling `current`.

**Pick: D** = A (drop the `current` gloss) plus a negative gloss that stops an
implementer from reaching for `current`, and a one-clause anchor of
"unreached" to the predicate the paragraph already uses for "now". Rejected:
**C** gives the surviving seats' opening at epoch 1 where a deposit at epoch 0
opens in 18 days (a wrong "frozen until" date: Important). **B** is right
only with its exception and still wrong beyond e_hi; a rare wrong result, and
needless once the definition stands alone. **A** alone is acceptable; D adds
one sentence that costs nothing.

**SPEC text** (replaces L23126-23131, from "its `With <letters>` clause), it is
read instead" to the Q3 marker):

```
  its `With <letters>` clause), it is read instead at the members (e_s,
  s), s each slot of the shape, e_s the lowest epoch at which every
  absolute lock of member (e, s) is unreached at the tip (reached as
  `member --for-spend` reads it, §7: a lock at the tip's height is
  reached; this is not `mr current`'s epoch, which never answers below
  `--min-lead` and, with `--min-lead 0`, takes a lock equal to the tip
  as still ahead; review r1 I-5; J3-OPEN-R1 Q3). A deposit at an older
  epoch opens sooner:
```

(The next sentence, "A deposit at an older epoch opens sooner: …", stays.)

### Q4 (I-5): fixture OD and its two rows

**Checked.** `OH_TEMPLATE` (`root_fixtures/mod.rs:424`) is
`after(1260000)`: unreached at H = 1,000,000, and `delta-blocks` moves only
later epochs, so the reviewer's OD cannot be built as written. The fold's A
builds: `create` with `after(999000)`, `slots none`, `delta-blocks 52560`
exits 0 with no consent flag (stderr: "warning: slot 0 ends at epoch 9,493
…", harmless); `decode` gives its shape id; `member --for-spend` at epoch 0
says the C path is "open now" and at epoch 1 "opens 2031-02-02 (322 days)";
`current` (both forms) answers epoch 1. So e_0 = 1 and member (1, 0)'s lock
is 1,051,560, as the fold says. Row (i)'s "With B as well" cannot print: B is
in `T_c` (AT48's clause names only seats "not in <U>, not in `T_c` and not
gone"), and it would send Bob to the thief for a key.

**Pick: A**, with three additions the fold's draft lacks: (1) the I-5
"older epoch" line, which prints on both rows (member (0, 0)'s C path is
open now, so a member below e_0 changes the line); (2) run-what-you-print on
row (i)'s printed `mr member` command, at E = 1 (the member the line's
opening belongs to) and at E = 0 (the older-epoch case); (3) OD's kit plate
for seat @0 as KIT_PLATES, since `member --for-spend` refuses a run that
leaves seat @0 empty (measured: "seat @0, letter B: no seed and no plate
given …", exit 1). Rejected: **B** changes AT48's clause to name a `T_c`
seat: "With B as well (from their holders or the estate)" tells the heir to
obtain the thief's key from the thief: wrong advice, Important. **C** leaves
the I-5 rule, the one accepted design change of r1, with no row and no
fixture; the plan would invent both, and "one spec rule = one test row" would
be unmet at the gate.

**TRACE fixture** (add to the fixture list after NS, L6688-6700):

```
- OD (review r1 I-5; J3-OPEN-R1 Q4, option A): `mr create --network
  testnet --shapes OD.shapes --seat-map B,C --keys @0=B0r0 @1=C1r0
  --role alice=creator:B --role bob=heir:C
  --no-other-cards-on-these-paths` with the tip, `OD.shapes` one block
  `template wsh(or_d(pk(@0),and_v(v:pkh(@1),after(999000))))`, `slots
  none`, `delta-blocks 52560` (member (0, 0)'s lock, H − 1000, is reached
  at the tip and member (1, 0)'s, height 1,051,560, is not: e_0 = 1);
  `<idOD0>` its shape's display id; OD's kit plate for seat @0 is the
  plate the `mk encode` command of its "kit mk1 plate for seat @0" line
  prints (Bob's kit holds it).
```

**TRACE rows** (new; row (i) and row (ii)):

| §5f | L23127 | "it is read instead at the members (e_s, s)" | (review r1 I-5; J3-OPEN-R1 Q4 option A) OD, `signer@0 --held @1`: exit 0; AT38 prints ("B alone meets its threshold"); AT48 is "you cannot sweep shape 0 now with the seeds you hold. Its C path opens to you at height 1,051,560; then sweep it with `mr member <OD's strings> --network testnet --epoch E --slot S --for-spend --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS`." and no line holds "With B as well" (B is in `T_c`); then once "a deposit still at an older epoch may open sooner: `mr member … --for-spend` on its member gives its paths"; (run what you print) that command with E = 1, S = 0, THEIR_SEEDS = "<seed C's words>", KIT_PLATES = OD's kit plate for seat @0 (one quoted value) and no KIT_SEAT_CHECKS: exit 0, "path @1: your seeds sign it; opens 2031-02-02 (322 days)"; the same with E = 0: exit 0, "path @1: your seeds sign it; open now" | O | FJ3 | fj3_at48_opening_at_e_s | |
| §5f | L23128 | "e_s the lowest epoch at which every absolute lock of member (e, s) is unreached at the tip" | (review r1 I-5; J3-OPEN-R1 Q4 option A) OD, `--destroyed ms1@0 --destroyed signer@0 --held @1`: exit 0; no AT38 or AT39; "shape 0: frozen until height 1,051,560, then spendable by C (its C path)"; no line holds "still spendable now" and none starts "sweep shape 0"; "then make a successor replacing seats @0"; once "a deposit still at an older epoch may open sooner: `mr member … --for-spend` on its member gives its paths"; AT47 follows with <R> = @0 | O | FJ3 | fj3_at43_frozen_at_e_s | |

(Row (i)'s quote and row (ii)'s are both in the Q3 text above, verbatim.)

### Q5 (I-8): the key in `fj3_destination_rule_lines`

**Moment.** The row runs §7a's command for a stolen hot device on HN. The
person who runs it is Alice: the hot child is B/24/0, her role lists B and D,
and her kit gives her both seeds. Her command is `--seeds "<B>" "<D>"` and no
`--keys` (AT48's own gloss: "leave `--keys` out when THEIR_SEEDS fill every
seat"). Measured: exit 0, destination lines (a), (b), (c) print. Option A
(`--seeds "<B>" --keys <HN's extra plate for seat @1>`) also runs (exit 0,
measured), but it is nobody's run: the extra plate for seat @1 is stored
"with the creator's copy of seed B's ms1 plate" (HN's own `create` output),
i.e. with Alice, who holds D and would never reach for its plate; and it
makes the row mint a plate for a text that has nothing to do with plates.
The row's current text (records) is refused, as r1 measured.

**Pick: B.** Rejected: **A** is correct and runnable; it is only the less
plausible holder and a heavier fixture. Either closes I-8.

**TRACE text** (replaces L6818's command cell and clears its Gate cell):
"`mr member <HN's strings> --network testnet --epoch 0 --slot 0 --for-spend
--compromised --seeds "<seed B's words>" "<seed D's words>" --height H --time
T` (Alice's run: her role lists B and D, and seed B fills the hot seat @2, so
no `--keys`; review r1 I-8; J3-OPEN-R1 Q5 option B): exit 0; its destination
rule's (b) and (c) lines are §5f's, its other lines unchanged".

### Q6 (I-1, I-2, I-6): rows for the new printed texts and re-runs

**Pick: A.** "Run what you print" is a gate rule, not a plan item: a printed
re-run with no row is a command Sonnet may print wrong with every test
green, and a new verdict line (I-1's gone hot seat) with no row has no RED
to go GREEN. Rejected: **B** leaves three texts the fold wrote today with no
pin until the plan, which must then re-derive them from the spec.

- (I-1) new row:

| §5f | L23260 | "seat @<h> (hot): counted as gone: its parent <P>'s plates and a signer holding it, and the hot device, are destroyed" | (review r1 I-1) HS, `--destroyed ms1@E --destroyed signer@E --destroyed hot --held none`: exit 0; "you hold no seat of this card"; "shape 1: still spendable now by B (its B path)"; "sweep shape 1 now by its B path"; "then make a successor replacing seats @2"; no line starts "seat @" but one (E fills no seat): "seat @2 (hot): counted as gone: its parent E's plates and a signer holding it, and the hot device, are destroyed; whoever still holds the hot child's own ms1 plate runs this again with `--held @2` in place of `--held none`, and the hot seat is not gone"; its printed re-run is `fj3_carriers_held_hot_seat`'s command | O | FJ3 | fj3_gone_hot_seat_line | |

- (I-2) covered by `fj3_at42_hot_successor_child` (Q1 above, first case).
- (I-6) extend `fj3_destroyed_root_letters_clause` (L6772): "; (run what you
  print) the same command with `--root-letters B,D` added: exit 0; no line
  holds "counted as gone"; "no seat is left without a plate or signer: every
  shape spends as before"; no AT47" (D is root-made and its root plate is
  not named destroyed, so D has a plate left: *Carriers*).

## 2. The fold's three beyond-literal choices

1. **I-6 knock-on to `fj3_destroyed_at43`, `fj3_destroyed_never`,
   `fj3_at48_not_gone`: FOLLOWS.** I-6's fix (b) adds the clause to <why> on
   every run "given no `--root-letters`"; those three rows run N and N1P
   without it and pin the whole counted-as-gone line, so without the re-pin
   each row fails against the text it quotes. The fold's diff (`git show
   0576add1 -- design/TRACE_mr_v0_1.md`) changes only the pinned line in
   each; the commands are untouched. The alternative, adding
   `--root-letters` to those commands, would falsely mark B or C root-made
   on cards made without a root and change <why> itself.
2. **Status block and Build impact (3), "openings … at e_s": FOLLOWS.** I-5
   made "openings at epoch 0 over every slot" false; the fold's phrase ("the
   thief's keys' at epoch 0; the surviving seats' and the runner's at e_s")
   restates I-5's rule and decides nothing. It is a summary: no verdict, no
   command.
3. **I-9 gloss placement: CHOICE, harmless.** The fix text says "add after
   \"tip = <height>, ≈ <date>\"", which is inside the quoted printed line.
   The fold put it after the closing quote. Inside, it would read as printed
   text and contradict both the measured `member` line and the row
   `fj3_flag_tip_line_no_check`, which pins the exact line; outside is the
   only placement under which that row can pass. It cannot give a wrong
   result or an unrunnable command.

## 3. Machine checks

Build: `cargo build --locked -p mr-cli` (target under the worktree on
/scratch): "Finished `dev` profile"; `mr --version` → `mr 0.1.0-dev
(1913d9c2)`. `mr lost-or-stolen --help` → "error: unrecognized subcommand"
(not built, as expected); `mr --help` lists it 0 times. `mk --version` →
`mk 0.13.0`. Tip H = 1000000, T = 1900000000. Seeds and records from the
checker's `mr-check-scratch/fx/N.sh` and `HS.sh` (B = N's seat 0, C = N's
seat 1, D = HS's seat 1). Words and plates elided.

Q4 fixture OD, `mr create --network testnet --shapes OD.shapes --seat-map B,C
--keys @0=<B rec> @1=<C rec> --role alice=creator:B --role bob=heir:C
--no-other-cards-on-these-paths --height H --time T`, `OD.shapes` =
`template wsh(or_d(pk(@0),and_v(v:pkh(@1),after(999000))))` / `slots none` /
`delta-blocks 52560`: exit 0; stderr "warning: slot 0 ends at epoch 9,493
(height 499,951,080, ≈ after the year 9999)"; "delta: 52,560 blocks"; `mr
decode` → "shape 0 (id 97b6112b)". Its "kit mk1 plate for seat @0" `mk
encode` command minted (exit 0; a 3-string plate, given to `--keys` as one
space-separated value, as `member --help` says).

- `mr member <OD> --network testnet --shape 0 --epoch 0 --slot 0 --for-spend
  --seeds "<C>" --keys "<OD plate @0>" --height H --time T`: "path @0:
  nothing you gave signs it: it needs @0; open now", "path @1: your seeds
  sign it; open now". Epoch 1: "path @1: your seeds sign it; opens
  2031-02-02 (322 days)".
- The same with `--seeds "<C>"` alone: exit 1, "mr: seat @0, letter B: no
  seed and no plate given: …" (so the rows' KIT_PLATES is needed).
- `mr current <OD> --network testnet --lead 0 --slot 0 --height H --time T`:
  "warning: --lead 0 is below --min-lead 30: the lead used is 30, since
  `current` never offers a lead below --min-lead (§7)", "slot 0: epoch 1",
  "slot 0 at epoch 1: deadline height 1,051,560 (≈ 2031-02-02); lead
  achieved 322 days". With `--min-lead 0`: "slot 0: epoch 1".

Q3 probes (same `create`, the lock changed):

- EQ, `after(1000000)` (the lock equals the tip): `member` epoch 0 "path
  @1: your seeds sign it; open now"; `current --lead 0 --min-lead 0`: "slot
  0: epoch 0", "deadline height 1,000,000 (≈ 2030-03-17); lead achieved 0
  days". `current --lead 0` (default `--min-lead`): "slot 0: epoch 1".
- NR, `after(1003000)`: `member` epoch 0 "path @1: your seeds sign it;
  opens 2030-04-05 (18 days)" (e_0 = 0); `current --lead 0`: the warning
  and "slot 0: epoch 1", "deadline height 1,055,560"; `current --lead 0
  --min-lead 0`: "slot 0: epoch 0", "lead achieved 18 days".

Q5 on HN, built here with TRACE's HN command (`--seat-map B,D,hot --hot-child
B:24 --hot @2 --first-hot-child B --seeds "<B>" --keys @0=<B rec> @1=<D rec>
--role alice=creator:B,D --role bob=heir:D --no-other-cards-on-these-paths`,
shapes `J1_TEMPLATE` and `J4_SHAPE_1`, the device name on stdin): exit 0, a
2-string card; lines "kit mk1 plate for seat @0" and "@2", none for @1;
"extra plate for seat @0", "@1", "@2"; "extra mk1 plate for seat @1 (seed D):
store it with the creator's copy of seed B's ms1 plate, never with seed D's".

- Option B: `mr member <HN's 2 strings> --network testnet --epoch 0 --slot 0
  --for-spend --compromised --seeds "<B>" "<D>" --height H --time T`: exit
  0; "(a) a member of another card already in every kit …", "(b) a member
  of the new set, once it is in every kit, where such a path is open", "(c)
  when neither is ready before the thief can act, a plain cold single-sig
  wallet of yours outside every card, as a waypoint: …"; "the cheap hot
  wallet B/24/0:86:0: the thief can drain it at once …".
- Option A: the same with `--seeds "<B>" --keys "<HN extra plate for seat
  @1>"`: exit 0; the same (a), (b), (c) lines.
- The row's current form, `--keys "@1=<D rec>"`: exit 1, "mr: record 1:
  `member --for-spend` takes mk1 plates as keys; …" (I-8 confirmed).
- I-7 (`fj3_at48_member_runs`), `--shape 1 --epoch 0 --slot 0 --for-spend
  --seeds "<D>" --keys "<HN kit plate @0>" "<HN kit plate @2>"`: exit 0;
  "path @0: nothing you gave signs it: it needs @0; open now", "path @1:
  your seeds sign it; opens 328 days after each UTXO confirms", "path @2:
  nothing you gave signs it: it needs @2; open now" (the fold's run
  reproduced).

Not runnable here: every `mr lost-or-stolen` row (Q1, Q2, Q4's triage lines,
Q6), since the verb is unbuilt; their pins above follow the spec text
literally and the fixtures' shapes.

## 4. Out of scope (ungraded, for review r2)

I-5's printed line "a deposit still at an older epoch may open sooner: `mr
member … --for-spend` on its member gives its paths" prints a command with a
literal ellipsis (not runnable as printed, advice lens); and reading the
surviving seats' and <U>'s openings at e_s is still optimistic for a deposit
at an epoch above e_s (any deposit `address` placed at a lead longer than
e_s's lock, or made while e_s's lock was within `--min-lead`), so AT43's
"frozen until" can be earlier than that deposit's real opening.

author: Fable 5.1, high
