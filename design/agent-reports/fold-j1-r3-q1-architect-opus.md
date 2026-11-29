# Fold J1 r3, J1-OPEN-R3 Q1: architect answer (Opus)

Question: when several seats' plates fail AT10 in one run, which seat does
AT10 name? Worktree `mr-fold-j1`, branch `spec/fold-j1`, head `f58f4ff1`.
Read-only; nothing committed.

## Verdict

**Option A, sharpened.** AT10 stays one line and names the **lowest card
seat** whose given plate carries no stub of the addendum's shapes,
**whatever order the plates are given in**. Plates the surplus-plate test
sets aside, and plates at no seat's path, are not counted.

The TRACE row must also give N's plates **highest seat first**. Given in
ascending order, as the row now gives them, a build that names the first
plate given (today's stub refusal works in `--keys` order, see Evidence 3)
would pass the row without implementing the rule. The reordered row can fail.

Why not B (name every seat):
- The remedy is one action for every failing seat: "give the parent card
  with `--card`". Listing @1 and @2 adds no step the user takes.
- AT10 asserts "it was minted for the parent card". Without the parent,
  `mr` cannot tell N's stub from another set's stub at the same path. With
  B, one stray plate makes the line false for every seat it lists. With A,
  only one seat is asserted, and the rerun with `--card N` exposes any
  remaining stray plate through today's stub refusal. That second refusal
  is a refusal, not a wrong result.
- B adds new grammar (a plural form and a list format) and new
  user-facing wording that would need owner approval.

Why not C: the row would accept any of three outputs. That is not
Sonnet-proof, and it leaves a spec placeholder with no rule behind it.

## Spec text: the AT10 clause (SPEC L20552-20565)

Current, L20560-20565:

```
  given). A run on an addendum given a plate whose stubs are all another
  card's, without that card (no `--card`), is refused, exit 1 (**AT10**):
  "seat @<i>'s plate carries no stub of this addendum's shapes: it was
  minted for the parent card; give the parent card with `--card`". New
  seats' plates are minted with the stubs of the shapes that use them.
  Every other rule of §2's stub check stands.
```

Replace the two lines that begin `  card with `--card`". New seats' …` with
the following (the text before `", <i>` is unchanged):

```
  card with `--card`", <i> the lowest card seat at whose path a plate
  given carries no stub of the addendum's shapes, whatever order the
  plates are given in, and one line however many seats' plates do (the
  parent card is the remedy for each; a plate the surplus-plate test
  sets aside, or one at no seat's path, is not counted). New seats'
  plates are minted with the stubs of the shapes that use them. Every
  other rule of §2's stub check stands.
```

## Build impact (3) addition (SPEC L9678-9680)

Current:

```
> (3) mr-codec, the stub check across a chain (§2's stub check and
> surplus-plate test over every card given) and AT10; rows
> `fj1_stub_*`;
```

Replace with:

```
> (3) mr-codec, the stub check across a chain (§2's stub check and
> surplus-plate test over every card given) and AT10, its <i> the
> lowest card seat whose plate fails it, whatever the order of
> `--keys`, one line however many fail (§5d); rows `fj1_stub_*`;
```

Implementation note for the build (not spec text): compute AT10 over the
same set `check_stubs_on` receives today, the `owned` keys after the
surplus set-aside and the no-seat-path filter (`seating.rs:2385-2438`).
Map each failing plate to the seat whose path it holds, and take the
minimum.

## TRACE replacement (TRACE L6232, marker removed)

Replace the whole row with:

```
| §5d | L20389 | "seat @<i>'s plate carries no stub of this addendum's shapes: it was minted for the parent card" | `mr verify A --network testnet --keys <N's @2 plate> <N's @1 plate> <N's @0 plate> <G's @3 plate>` (a key for every card seat of A, review r3 I-2; N's plates given highest seat first, so a build that names the first plate given, not the lowest seat, fails the row): exit 1, stderr holds "mr: seat @0's plate carries no stub of this addendum's shapes: it was minted for the parent card; give the parent card with `--card`" and neither "seat @1's plate" nor "seat @2's plate" (AT10's <i> is the lowest seat whose plate fails it; one line); run again as it says (`--card N`, the same `--keys`): exit 0 | P | FJ1 | fj1_stub_at10_then_runs | |
```

"stderr holds" rather than "is": the stderr of an addendum run may carry
AT1 or AT2 first. The r3 fold uses the same reading at L6278 (SPEC L20387).
Seating goes by path, so reordering `--keys` changes nothing else in the
row, and the rerun keeps "the same `--keys`".

## Evidence

1. **The rule is silent.** In SPEC L20562-20564, AT10's text has one
   `<i>` and no rule chooses it. The §2 stub check (L10524-10526) and the
   §5d stub check across a chain (L20552-20559) say which plates pass and
   which are set aside, but never which seat a refusal names.
2. **Precedent: a one-line refusal with a single slot names the lowest
   or first.**
   - §5d itself, AT85, L20362-20365: "Of several retired children, AT85
     names the one at the lowest index, the first given when two share
     it".
   - §5d chain-wide checks, L20547-20548: "the first failing pair only".
   - §5d contiguity check AT74, L20494: "of two with one σ_base, the one
     given first".
   - §7 `upgrade` fingerprint refusal, L12436-12437: "@<i> … the lowest
     seat a given seed disproves".
   - Chunk-set refusal, L11717: "the refusal names the lowest missing
     index".
   - md1-route σ and the quorum seat, L17322-17323 and errata L2076: "the
     lowest such seat".
3. **Counter-precedent: refusals that name every failing item.** Both
   differ from AT10 in a way that matters.
   - Today's stub refusal names every mismatched plate, in `--keys`
     order (`plates.rs:1143-1210`; `bad` is collected in key order and
     joined "; "). Each plate there may need its own re-mint.
   - The missing-seat refusal (SPEC L12492-12502, `error.rs:4895-4980`
     `missing_too_text`) names the lowest seat in full, then the others as
     "(seats @1 (letter B) and @2 (letter C) are missing too)". Each
     missing seat needs its own seed or plate.

   AT10 has one remedy for all seats, so the single-slot pattern fits.
   Command run:
   ```
   $ cargo nextest run --locked -p mr-codec -E 'test(/pr49_stub_remedy_counts_plates$/)'
       PASS [   0.107s] (1/1) mr-codec::codec_tests pr49_build::pr49_stub_remedy_counts_plates
        Summary [   0.108s] 1 test run: 1 passed, 1152 skipped
   ```
   This test pins "plate 2 carries 01020301; plate 3 carries 01020302: …"
   (`crates/mr-codec/tests/pr49_build.rs:75-80`). Today's code therefore
   names plates in the order given. Hence the row reorder.
4. **AT10 is not built.** `grep -rn "minted for the parent" crates/`
   returns nothing. No current behaviour constrains the choice.
5. **"Seat @<i>'s plate" is well defined.** An addendum requires the path
   convention (SPEC L10647-10648, "malformed: an addendum card without the
   path convention"). Each seat path `m/Pr'/coin'/(32·r + i)'` therefore
   belongs to one seat. A plate at no seat's path is set aside as another
   set's (`seating.rs:2416-2424`). Records carry no stub and are not plates.
6. **Gate on the proposal**, applied to a scratch copy of `design/` and
   `scripts/` (not the worktree):
   ```
   $ python3 -I scripts/trace-quote-check.py
   3855 rows with a Quote column: 3234 quote spec text, 621 cite none; 192 rows with a quote the spec does not hold (194 pieces: 0 new, 194 allowlisted); 0 stale allowlist entries; 0 unparsed
   $ grep -c J1-OPEN design/TRACE_mr_v0_1.md design/SPEC_refugium_mr1.md
   design/TRACE_mr_v0_1.md:0
   design/SPEC_refugium_mr1.md:0
   ```
   This matches the f58f4ff1 baseline counts, so no allowlist entry is
   needed. The row's quote is unchanged.

## Must-decide

None. One observation, which needs no rule change: in a run without
`--card`, a stray plate of another set at a seat's path also meets AT10,
and "minted for the parent card" is then not true of it. `mr` cannot
distinguish the two cases without the parent card. Rule A limits the claim
to one seat, and the rerun with `--card N` reaches today's stub refusal for
that plate, so no wrong result follows. If anything is needed, it is
documentation only.
