# J1-OPEN-R3 Q1 — which seat AT10 names (architect: Fable)

Read-only at `spec/fold-j1` head `f58f4ff1`. Scope: the one open marker
in TRACE row `fj1_stub_at10_then_runs` (TRACE L6232). Nothing else reviewed.

## Verdict

**Option A, pinned as "the lowest seat", one line.** AT10 names the lowest
seat of the addendum whose plate fails the stub check, in one line however
many seats fail and whatever order the plates are given in. Not B (every
seat) and not C (any of @0, @1, @2).

Why A and not B: AT10's remedy is one flag that cures every failing seat at
once (`--card` with the parent card), so a list of seats adds nothing the
user acts on; the spec's one-line refusals name one item, chosen by a fixed
rule, whenever several qualify (four precedents below); and B would turn an
owner-approved singular text (O6, 2026-10-12) into a plural one, with both
forms to specify. The one precedent for listing every item, the §2 stub
refusal ("plate 2 carries …; plate 3 carries …"), lists plates because its
remedy is per plate ("re-mint those plates"); AT10's is not. Why not C: the
row must pin one output (the brief's Sonnet-proof test). "Lowest seat"
rather than "first given": it is independent of `--keys` order, matches
AT17's and AT85's rule, and the row can pin it by giving the plates in
reverse order and still getting "seat @0".

## The exact spec text (AT10, SPEC L20560-20565)

Current clause (L20560-20565, from "A run on an addendum"):

> A run on an addendum given a plate whose
> stubs are all another card's, without that card (no `--card`), is
> refused, exit 1 (**AT10**): "seat @<i>'s plate carries no stub of this
> addendum's shapes: it was minted for the parent card; give the parent
> card with `--card`". New seats' plates are minted with the stubs of
> the shapes that use them. Every other rule of §2's stub check stands.

Replace the sentence ending `--card`". with (the only change is the text
after the closing quote):

> A run on an addendum given a plate whose
> stubs are all another card's, without that card (no `--card`), is
> refused, exit 1 (**AT10**): "seat @<i>'s plate carries no stub of this
> addendum's shapes: it was minted for the parent card; give the parent
> card with `--card`", <i> the lowest seat of the addendum whose plate
> fails the stub check, in one line however many seats fail and whatever
> order the plates were given in (the remedy is the same `--card` for
> every seat; a failing plate the surplus-plate test set aside, because
> another plate at its path passes, makes its seat no such seat; a plate
> at no seat's path is §4's set-aside and never meets AT10). New seats'
> plates are minted with the stubs of
> the shapes that use them. Every other rule of §2's stub check stands.

Add the marker to the clause's attribution if the fold tracks it:
"(owner 2026-10-12, O6; review r1 I8; J1-OPEN-R3 Q1: the seat named)".

## The exact Build impact (3) addition (SPEC L9679-9681)

Current:

> (3) mr-codec, the stub check across a chain (§2's stub check and
> surplus-plate test over every card given) and AT10; rows
> `fj1_stub_*`;

Replace with:

> (3) mr-codec, the stub check across a chain (§2's stub check and
> surplus-plate test over every card given) and AT10, which names the
> lowest seat whose plate fails it, in one line however many seats fail
> and whatever order the plates were given in (J1-OPEN-R3 Q1); rows
> `fj1_stub_*`;

FOLLOWUPS L3116 (the `owed-to-build` line for item (3)) needs no change:
it names item (3) and the rows, not the seat rule.

## The exact TRACE replacement (TRACE L6232)

Replace the row's Check column (everything between the Quote column and
`| P | FJ1 | fj1_stub_at10_then_runs | |`), marker removed:

> `mr verify A --network testnet --keys <N's @0, @1 and @2 plates> <G's @3 plate>` (a key for every card seat of A, review r3 I-2): exit 1, stderr holds exactly one "mr: " line, "mr: seat @0's plate carries no stub of this addendum's shapes: it was minted for the parent card; give the parent card with `--card`" (AT10 names the lowest failing seat once: @0, though @1's and @2's plates fail too); the same run with `--keys <G's @3 plate> <N's @2 plate> <N's @1 plate> <N's @0 plate>` (the plates in reverse order): exit 1, the same one line, still "seat @0"; then run again as it says (`--card N`, the first run's `--keys`): exit 0

The Quote column stays `"seat @<i>'s plate carries no stub of this
addendum's shapes: it was minted for the parent card"` (the clause text
is unchanged, so `trace-quote-check.py` keeps matching; the row's L20389
is a line number, which the checker does not read).

The reverse-order run is what makes the test distinguish "lowest seat"
from "first given": with the plates in `--keys` order @0, @1, @2 the two
rules agree, and a test pinning only that order cannot fail on an
implementation that names the first plate given.

## Evidence

### Spec precedents: a one-line refusal names one item by a fixed rule

- **AT85** (L20362-20364): "Of several retired children, AT85 names the
  one at the lowest index, the first given when two share it". Lowest
  index first, given order as the tie-break.
- **Not linked** (L20411-20415): "refuses, exit 1, naming one card: the
  first card in the order given (the positional card first) that is
  linked to no other card given".
- **Chain-wide checks** (L20546-20548): "The pairs are reported in the
  chain's σ order, the first failing pair only."
- **AT17's no-free-letter form** (L20848-20851): "<what> 'seat @<i>' for
  a seat (the first, in ascending seat order, that the run could give no
  letter)". The closest analogue: a per-seat refusal with several
  qualifying seats, naming the lowest.
- Seat-ordered output elsewhere in §5d is "in ascending seat order"
  (AT11 L20627, AT12 L20646-20650, letters L20890).

The precedent for listing every item is the **§2 stub refusal**
(L10396-10398: "'to use it' when the refusal names one plate", else
"them"; built as "plate 2 carries 01020301; plate 3 carries 01020302",
`crates/mr-codec/tests/pr49_build.rs:79`), whose remedy is per plate
("re-mint those plates", `error.rs:1877`). The **missing-seat refusal**
(L12494-12501) names the first missing seat and lists the others in a
"missing too" tail because each seat needs its own plate or seed. AT10's
remedy is one flag for every seat, so neither form's reason applies.

### What the code does today (AT10 is unbuilt; the §2 check exists)

- `grep -rn 'AT10\|minted for the parent card\|carries no stub'
  crates/mr-codec/src crates/mr-cli/src` → no hit (only `seating.rs:1609`,
  a comment on records). AT10 is owed to the build (FOLLOWUPS L3116).
- The surplus-plate set-aside runs first, over the keys in the order
  given (`seating.rs:2385-2415`: a plate is set aside when it fails and
  another plate at the same path passes). Then `plates::check_stubs_on`
  (`plates.rs:1143-1210`) lists **every** failing plate "in the order
  given" (`keys.iter().filter_map(…)`, labels "plate <k>" by position,
  `plates.rs:119-121`), joined by "; ", in one error. Plates at no seat's
  path are filtered out before it (`seating.rs:2416-2425`, errata E54
  R4-3). So today's order is given order and today's form lists all;
  neither names a seat. AT10 names a seat (the plate's path gives it),
  which is why "lowest seat" is a new rule the spec must state.
- Commands run (outputs captured to the scratchpad):

```
$ cargo nextest run --locked -p mr-codec -E 'test(/m10a_stub/)'
     Summary [   0.179s] 8 tests run: 8 passed, 1145 skipped
$ cargo nextest run --locked -p mr-codec -E 'test(/pr49_build/)'
        PASS [   0.100s] (1/1) mr-codec::codec_tests pr49_build::pr49_stub_remedy_counts_plates
     Summary [   0.101s] 1 test run: 1 passed, 1152 skipped
```

  `pr49_stub_remedy_counts_plates` pins the two-plate form
  "plate 2 carries 01020301; plate 3 carries 01020302: pass
  `--accept-stub-mismatch` to `mr member` to use them" (given order,
  every plate), and `m10a_stub_mismatch_verify_fails` pins `verify`'s
  "re-mint that plate before engraving" (one) — the per-plate remedy that
  justifies listing every plate there and not in AT10.

### Why the row's fixture meets AT10 at three seats

TRACE L6163-6172: B-plate, C-plate and F-plate are N's mk1 plates for
@0, @1 and @2, minted with N's shapes' stubs; A's shape 0 uses @0 and @3
(TRACE L6228, row `fj1_decode_report_carried_and_swept`), with its own
stubs. Without `--card N`, A's `CardStubSet` holds only A's shapes'
stubs, so all three of N's plates fail; G's @3 plate passes. No seat has
two plates, so the surplus test sets nothing aside. "Lowest seat" is @0.

## Must-decide raised

1. (Outside Q1; noted, not decided.) AT10's trigger is written "without
   that card (no `--card`)". A chain run that has a `--card` but not the
   parent (`verify A --card S`: A links to S by `pred_set_id`, L20404-
   20406) with N's plates: AT10 ("give the parent card") or §2's
   "not bound to this card" text? The seat rule above is the same either
   way; the trigger is a separate decision for Build impact (3)'s
   implementer, who would otherwise choose.
