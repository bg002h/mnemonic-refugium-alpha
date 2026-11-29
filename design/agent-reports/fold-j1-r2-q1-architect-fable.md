# Fold J1 r2, J1-OPEN-R2 Q1: architect consult (Fable)

Worktree `/scratch/code/shibboleth/mr-fold-j1`, branch `spec/fold-j1`, head
`afc446e1`. Read-only except this file. Scope: the one clause in TRACE row
`fj1_add_order_commands_run` (`design/TRACE_mr_v0_1.md` L6271) that review
r2 I-4 added and the fold author stopped on.

## Verdict: (d) — (b) with the stub question answered from the spec, and one must-decide on line order

Pin every AT12 seat line of Carol's second run. The fold author is right
that the r2 I-4 clause ("no AT12 line naming <dA>") pins an output AT12
contradicts: that run prints two lines naming <dA>. Option (a) is correct
but leaves four of the run's five AT12 lines unpinned, which is the gap
I-4 was filed to close ("whichever reading the build picks, the tests stay
green"). Option (c) leaves the same gap. Option (b) is the Sonnet-proof
one, and the spec decides the stub-check question it depends on (yes, the
plate passes: below). The spec does not decide the order of one seat's
lines across two live cards, which (b) needs for seat @0; the TRACE text
below is written so it needs no such decision, and the must-decide is
raised for the spec.

## The five AT12 seat lines of Carol's second run

Run (row L6271): `mr verify A --network testnet --card N --seeds "<F
words>" --keys B-plate C-plate G-plate`, at Carol's kit. Carol's kit holds
N's seat @0 and @1 plates (stubs <N0> <N1>) from her N kit and G's @3
plate of A (stub <A0>) from her A kit sheet (TRACE L6276,
`fj1_add_kit_sheets_new_seats_only`).

Fixtures (TRACE L6102-6116): `N.shapes` shape 0 `wsh(multi(2,@0,@1,@2))`,
shape 1 `wsh(or_d(pk(@0),and_v(v:pk(@1),older(52560))))`; `A.shapes` one
block `wsh(multi(2,@0,@3))`; N and A both live; A's seat map B, C, F, G,
rounds none.

AT12's fill rule (SPEC L20634-20639): a seed fills a seat "when that seat
has its letter, and, on a card with the Fingerprints TLV, its master
fingerprint; a plate or record when its origin path is that seat's at
that card's round and the chain-wide stub check passes it". Its line rule
(SPEC L20639-20647, as folded for I-4): "for each live card on which it
fills the seat and some shape of that card uses it, 'seat @<i> (letter
<L>): still live on card <d live>, in shapes <list>' (a live card whose
shapes do not use the seat, such as an addendum's parent seat, gets no
line here; AT11 reports it on the positional card)", "in shape <k>" when
one shape does.

| seat | given | fills N? shapes | fills A? shapes | AT12 lines |
| --- | --- | --- | --- | --- |
| @0 | N's B plate, m/270028'/1'/0', stubs <N0> <N1> | yes; 0 and 1 | yes (round 0, stub check passes chain-wide); 0 | `seat @0 (letter B): still live on card <dN>, in shapes 0 and 1` and `seat @0 (letter B): still live on card <dA>, in shape 0` |
| @1 | N's C plate, m/270028'/1'/1', stubs <N0> <N1> | yes; 0 and 1 | yes; none | `seat @1 (letter C): still live on card <dN>, in shapes 0 and 1` (no <dA> line: I-4) |
| @2 | F's words | yes; 0 | yes; none | `seat @2 (letter F): still live on card <dN>, in shape 0` (no <dA> line: I-4) |
| @3 | A's G plate, m/270028'/1'/3', stub <A0> | N has no @3 | yes; 0 | `seat @3 (letter G): still live on card <dA>, in shape 0` |

So the run prints exactly five AT12 seat lines, two of them naming <dA>
(seats @0 and @3). The fold author's two objections hold: G's @3 line is
certain, and B's @0 line on A is also certain, by the next point.

### The stub-check question (b) depends on: decided yes by the spec

Does Carol's N-kit B plate (stubs <N0> <N1>, none of A's) fill A's seat @0
in this run? Yes. SPEC L20545-20553, *The stub check across a chain*: "In
a chain run the stub check passes a plate when it carries any stub of any
shape of any card given, retired cards included". N is given (`--card
N`), <N0> and <N1> are stubs of N's shapes, so the chain-wide check passes
the plate, and AT12's fill rule (L20637-20639) asks for exactly that check
("the chain-wide stub check passes it"), not a per-card check. The origin
path m/270028'/1'/0' is A's seat @0 at round 0 (A's rounds field is none,
TRACE L6243). A's shape 0 uses @0. The line prints.

The same reading is already assumed by TRACE L6226
(`fj1_verify_at11_addendum_parent_seats`): `mr verify A --card N --keys`
N's plates and G's prints "seat @0 (letter B): sits in shape 0" on A, which
needs N's @0 plate to pass on A. And the one-card refusal AT10 (L20553-
20557) refuses that plate on A only "without that card (no `--card`)";
with `--card N` it is the case AT10's remedy produces.

### What the spec does not decide: the order of one seat's lines across cards

SPEC L20639-20640 orders the seat lines "in ascending seat order" and then
says "for each live card on which it fills the seat ...". No order among
the cards of one seat is stated (the link lines have one, L20627: "in the
order given of the newer card of each link"; the seat lines do not). Seat
@0 here has two live cards, N and A, and this row is the first in TRACE
where one seat gets two AT12 lines (L6230's `fj1_verify_at12_still_live`
has N retired). The TRACE text below leaves the two @0 lines' order open
in a way a test asserts without judgement; the must-decide closes it.

### Code

AT12 is not built: `grep -rln "still live on card" crates/` matches only
`crates/mr-cli/tests/fi_final.rs` (a different, fold I text), nothing in
`crates/mr-cli/src`; `verify` has no `--card` (fold report, `--help`
check). The spec is the only ground, and it decides the output as above.

## Replacement TRACE text (row `fj1_add_order_commands_run`, L6271)

Replace the Expected column's text from "(run what you print) at Carol's
kit" to the end of that column, i.e. this (current):

> (run what you print) at Carol's kit, `mr verify A --network testnet --digest <dA>` and `mr verify A --network testnet --card N --seeds "<F words>" --keys B-plate C-plate G-plate`: each exit 0; (review r2 I-4) the second run prints exactly "seat @2 (letter F): still live on card <dN>, in shape 0" and <!-- J1-OPEN-R2 Q1 --> no AT12 line naming <dA>

with this:

> (run what you print) at Carol's kit, `mr verify A --network testnet --digest <dA>` and `mr verify A --network testnet --card N --seeds "<F words>" --keys <B's @0 and C's @1 plates of N> <G's @3 plate of A>`: each exit 0; (review r2 I-4; architect Q1) the second run's "still live on card" lines are exactly these five, each exactly as written, in this order except that the two seat @0 lines may come in either order: "seat @0 (letter B): still live on card <dN>, in shapes 0 and 1", "seat @0 (letter B): still live on card <dA>, in shape 0", "seat @1 (letter C): still live on card <dN>, in shapes 0 and 1", "seat @2 (letter F): still live on card <dN>, in shape 0", "seat @3 (letter G): still live on card <dA>, in shape 0"; it prints no "replaced on card" line

Two phrases besides the clause change: `--keys B-plate C-plate G-plate`
becomes `--keys <B's @0 and C's @1 plates of N> <G's @3 plate of A>` (the
row's wording for the same plates at L6274, `fj1_kit_at53_runs`), so the
implementer does not choose between Carol's N-kit @0 plate and A's "if new
to this set" @0 plate (both pass chain-wide and print the same lines, but
the row should name one); and the marker `<!-- J1-OPEN-R2 Q1 -->` is
removed.

Once the must-decide below is taken, drop ", except that the two seat @0
lines may come in either order" and, if the decision is not "positional
card first", swap the two @0 lines in the list.

Why this is Sonnet-proof: the test filters stdout to lines containing
"still live on card", asserts the count is 5, asserts lines 3-5 equal the
three texts, and asserts lines 1-2 as a set equal the two @0 texts; and
asserts no line contains "replaced on card". Every value is fixed by the
fixtures; nothing is left to a reading of AT12. It fails if the build
applies the stub check per card (no @0 <dA> line), prints a line for an
unused parent seat (an @1 or @2 <dA> line, the I-4 defect), lists N's
shape 1 for @2, or prints a "replaced" line for a parent seat.

## Does this force a spec text change?

No, for the TRACE text above as written (order-free for the two @0
lines). Yes, if the must-decide is taken by pinning the order, which is
the better end state; the exact text is under the must-decide.

## Must-decide (one)

**MD-Q1. The order of AT12's seat lines across cards for one seat.** SPEC
L20639-20640 orders seat lines by seat only. When a seed or plate fills a
seat on two or more live cards whose shapes use it (an addendum and its
base, as here; SA with A), the order of that seat's lines is undecided.
Proposed default, matching the link lines' rule at L20627: the cards in
the order given, the positional card first. Exact spec text, inserted at
L20640 after "in ascending seat order": change

> in ascending seat order: for each live card on which it fills the seat and some shape of that card uses it,

to

> in ascending seat order, and within a seat in the order the cards were given (the positional card first): for each live card on which it fills the seat and some shape of that card uses it,

With that default, the TRACE list above is already in the decided order
(A is positional, so "@0 ... <dA>" precedes "@0 ... <dN>": swap the first
two lines of the list) and the "either order" clause is dropped.

## Commands run

- `git log --oneline -1` → `afc446e1 agent-reports: fold J1 r2 fold report (I-1 to I-4, E1-E3)`; `git status --short` clean.
- `grep -n "J1-OPEN-R2 Q1" design/TRACE_mr_v0_1.md` → one hit, L6271.
- `sed -n 20540,20565p; 20590,20665p design/SPEC_refugium_mr1.md` (stub check across a chain, AT11, AT12, seating in a chain run).
- `awk 'NR>=20540 && NR<=20665 && /order/' design/SPEC_refugium_mr1.md` → L20540, 20561-20562, 20620, 20627, 20640: no card order for seat lines.
- `grep -n "still live on card" design/SPEC_refugium_mr1.md` → no example beyond AT12's definition.
- `grep -rln "still live on card\|sits in shape" crates/` → `crates/mr-cli/tests/fi_final.rs` only.
- `sed -n 6089,6135p design/TRACE_mr_v0_1.md` (J1 fixtures N, A).
