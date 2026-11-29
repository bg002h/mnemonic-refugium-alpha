# Fold J1, review r4 I-1: ratification of the consensus text (Fable, ratifier)

Branch `spec/fold-j1`, head `0474fc27` (adds
`fold-j1-r4-i1-consensus-text.md`), read-only. Inputs: the consensus
text, `fold-j1-r4-i1-architect-{opus,fable}.md`, `fold-j1-spec-r4.md`
(I-1, I-2), SPEC, TRACE, FOLLOWUPS and `crates/mr-cli/src/create.rs` at
head, and the writer's scratch gate at
`/scratch/code/shibboleth/scratch-r4i1-consensus/`. SPEC line numbers
are the scratch copy's unless marked "head". Nothing is committed.

## Verdict

**Points 1, 2, 3, 4: ACCEPT. Point 5: ACCEPT on (a) and (c); OBJECT on
(b), one Minor erratum** (option B's text omits one outcome and one
cost; exact text below). The consensus text is exactly right for the
agreed rule and is Sonnet-proof as written. The erratum touches only the
must-decide addressed to the owner, not the spec, TRACE or FOLLOWUPS
text, so the fold can proceed with or without it; it should be applied
before the must-decide reaches the owner.

## 1. AT12 clause and the amended *Seating in a chain run* sentence: ACCEPT

The new AT12 text (L20677-20688) and the amended sentence (L20694-20697)
implement "one line per retired card on which the input fills the seat
and some shape of that card uses it, when it fills the seat on no live
card some shape of which uses it; no line for a card whose shapes do
not use it". Checked against both architects' case tables:

| case (Fable's 12, plus Opus's extras) | consensus text decides | by |
|---|---|---|
| fills on a live card whose shapes use it | still-live line(s), no replaced line | L20677: "on no live card some shape of which uses it" fails |
| one retired card uses it, no live (Carol's F, `verify S --card N`) | one line, N | L20678-20679; rows L6242, L6245 unchanged |
| retired base uses, retired addendum does not; SA live (row 1) | one line, N; A never named | L20678-20679, L20684-20686 |
| two retired cards both use it, base + addendum (row 2) | two lines, given order | L20678-20682, order L20669-20670 |
| base + retired successor both use it (N, S1, S2 live) | two lines | same |
| two retired cards unlinked to each other (A, SA for G's @3) | one line each | same; "newest" is gone |
| fills only on retired cards whose shapes do not use it (row 3) | no seat line; not refused | L20686-20688; L20692-20697 |
| seed and its plate both given | one line | L20670-20671, unchanged |
| room successor R of N, round-0 plate | replaced line, <d old> N, <d live> R | L20681; "your seed" for a plate stays r2 M-10 |
| carried shape on the retired card uses the seat | unreachable as replaced (carried = no changed seat) | head L20607-20609 |
| two live base cards | AT7 refuses; <d live> unique | head L20451-20453 |
| no `--seeds`, no `--keys` | link lines only | L20688-20689 |
| Opus 8: fills on a live addendum that does not use it, and a retired card that does | replaced lines | the live condition tests only cards that use the seat |
| Opus 9: the live base card has no seat @i (AT89) | a line per retired card using it, <d live> the live base card | decided; wording loose, default |
| Opus 12: carried N→S, swept on S2 | lines for N and S, both "keep it" | harmless |

Every case is decided by the text alone; none needs the Fingerprints
question (§5). <L> is now bound ("the seat's letter on it", "it" =
that retired card, as row L6242's "letter F" on S requires). The
amended seating sentence is exact: an input that fills a seat on a card
given whose shapes use it always gets a still-live line (a live card
uses it) or a replaced line (none does), so "AT12 reports it" holds in
every reachable case, and the row-3 case (fills only A's unused @2) is
now stated, "no line names it". The sentence's scope (inputs that fill
no seat of the positional card) is disjoint from AT11's, so the two
cannot conflict. Build impact (33) sits after (32) in the ";" list and
its wording equals the FOLLOWUPS (33) line word for word.

## 2. No new fixture: ACCEPT

- **H-plate fills SA's @2.** SA is "S with `--card A` in place of
  `--no-other-addenda`, `@3=G3r0` added" (TRACE L6127-6128), so SA's @2
  is S's `@2=H2r1`: letter H, round 1, path m/270028'/1'/34'. H-plate is
  "S's mk1 plate for seat @2 (letter H, round 1)" (TRACE L6165-6167):
  same xpub, same origin path. Its stubs are those of S's shapes that
  use @2, shape 0 only, i.e. <N0>; SA's shape 0 prints <N0> (preamble
  L6101-6103, asserted by the fixture), so the chain-wide stub check
  (L20566-20569) passes it. It fills SA's @2 by L20665-20667.
- **Row 2 is a valid chain run.** `verify N --card R --card A`:
  R links to N by `pred_digest` (N given); A links to N by
  `parent_set_id` (N given) (head L20404-20409). One linked group, so
  the not-linked rule (head L20410-20420) does not fire. Live base card:
  R (N is named by R); N and A are retired (head L20426-20431). The
  contiguity check runs on A as "a retired base card given, that card's
  addenda" (L20492-20494): y = Σ S_k of N = 2, A's σ_base = 2, passes.
  The chain-wide checks run over the live chain, R alone (L20521-20522).
  `--no-other-addenda` is a `create`-time attestation (L21273-21280,
  L23647-23648); no verb refuses a later run that gives R with A, and
  §5d reads A's shape as dropped (L20624-20625). B-plate (path @0 round
  0, stubs <N0> <N1>) fills N's @0 and A's @0 (A repeats N's letter and
  round, head L19940-19944) and not R's @0 (round 1, TRACE L6129-6131);
  no live card is filled; N's shapes 0 and 1 and A's shape use @0, so
  exactly two replaced lines, N then A. Seeds C and F fill R's @1 and @2
  (same letters and fingerprints at round 1), which R's shapes use, so
  they get still-live lines only. The four pinned lines, in the pinned
  order, are the complete set of still-live/replaced lines.
- **Each row can fail.** Under the head rule ("newest"): row 1 names A
  (A is newer than N), row 2 prints only A's line, row 3 prints a line
  naming A; each contradicts its pin. Under r4's "first given" rule only
  row 2 fails (it prints N's line alone); rows 1 and 3 coincide with r4's
  rule. That is sufficient: the three rows together separate the
  consensus from both predecessors, and the writer's text says exactly
  this ("Row 2 fails under the head rule ... and under r4's").
- The three rows use only N, A, S, SA, R, B-plate, C-plate, F-plate,
  G-plate, H-plate and `<H ms1>`, all defined in the preamble
  (L6093-6170). No fixture bullet or plate definition is added, so
  nothing joins r4 I-2's `--hot-cold-seed` list.

## 3. Pinned outputs and the order rule: ACCEPT

Each pinned output traces to a cited line; I re-derived every one.
- Row 1: exit 0 (SA's @0 B-plate, @1 seed C, @2 H-plate, @3 G-plate;
  F-plate fills N's @2 and is exempt by L20692-20694); the one F line
  (L20664-20667 fills; A does not use @2, L20684-20686); the H line
  first within @2 (L20668-20669); both card orders identical (one
  replaced line); Carol's form (seed H fills SA's @2; seed F fills N's
  @2 by letter and fingerprint, exempt). No link line contains
  "replaced on card".
- Row 2: as §2. Order: seat @0's two replaced lines (no still-live line
  at @0), then @1, then @2 (ascending seats, L20667-20668); within @0,
  N then A "in the order their <d old> cards were given" (L20669-20670),
  N positional in both runs.
- Row 3: A links through SA's `pred_set_id` (head L20406-20409, row
  L6240 already runs it); A is retired; no contiguity check on A (N not
  given, SA not an addendum, so AT10 does not apply, and every plate
  passes the stub check anyway through SA's shapes); F-plate fills A's
  @2 only, unused, so no line (L20686-20688) and no refusal
  (L20692-20697); the H line as row 1.
- MD-Q1 / r3 I-5: the order sentence is untouched (L20668-20670); rows 1
  and 2 pin still-live-before-replaced within a seat and given-order
  among replaced lines. No existing row changes: L6242 and L6245 have
  one retired card, N, which uses @2; L6287 and L6346 pin no replaced
  line for an addendum, and under the new text none is printed (F fills
  N's @2 on a live N in L6287).
- Row quote lines: L20684, L20678 and L20686 each begin the quoted
  text in the scratch SPEC (checked by `nl`).

## 4. `create` commands: ACCEPT

- `cargo run --locked -q -p mr-cli -- create --help` at head: exit 0,
  136 lines, byte-identical to the writer's
  `scratch-r4i1-consensus/create-help.txt`. Present: `--network`,
  `--shapes`, `--seat-map`, `--keys`, `--role`, `--word1`, `--room`,
  `--hot-cold-seed`, `--no-other-cards-on-these-paths`, `--height`,
  `--time` (the preamble's "tip", SPEC head L6908). Absent, all J1-new:
  `--addendum-to`, `--card`, `--no-other-addenda`, `--supersedes`,
  `--replace`. So A, S, SA and R cannot run at this head; the J1 build's
  RED step runs them, as the writer says.
- The preamble exists at TRACE L6093-6099 and applies: "every `create`
  below also passes `--no-other-cards-on-these-paths` and the tip, and
  N's, X's, S's, SA's and R's also `--hot-cold-seed`". N, S, SA and R
  each carry N's block 1 `or_d(pk(@0),…)` beside block 0's
  `multi(2,@0,@1,@2)`, which the card-wide test refuses without the flag
  (`create.rs:3124-3139`, `guard::hot_cold_guard_card` over every shape
  when `more` is non-empty); each has it. A's only shape `multi(2,@0,@3)`
  has no alone-spending seat, so it needs none, and a needless flag only
  warns (`create.rs:3141-3146`). r4 I-2's missing-flag fixtures (R4, SC,
  SC2, the `fj1_succ_rounds_computed` and `fj1_succ_contiguity_by_kind`
  successors, N0) are not used by these rows.
- Roles: N names B, C, F; A names B, C, F, G; S and SA name B, C, H (and
  G); R names B, C, F: every seat letter has a role.

## 5. The Fingerprints / AT11 must-decide

**(a) ACCEPT.** Both AT12 clauses test "fills" only on a card some shape
of which uses the seat (L20671-20672, L20677-20679). On such a card the
seat's Fingerprints entry is present in every shape that uses it or in
none (canonical rule 11, L10725-10729; chain check 6, L20542-20547), so
L20664-20665's definition is well-defined there, and an addendum's
empty entry at an unused parent seat is never consulted. The point does
affect exit status in runs where a seed fills only such a seat (one-card
`verify A`, or a chain run without N); row 3 uses F-plate, defined by
path, so its pins are independent of the answer.

**(b) OBJECT, Minor (M-1).** The three options cover the two cases that
matter (one-card `verify A` with Carol's own seed F; a chain run with N
given), and C states the refusal of Carol's own seed with the right §5c
text (L16518-16522). But B's description is incomplete in a way that
favours it: it says a wrong F-letter seed "is not seated on A, and AT11
then prints no line for it" and stops. The actual outcome is a refusal:
the seed then fills no seat of the positional card A and none of N, so
the seating sentence does not exempt it and §5c refuses it as "derives
no seat's key", exit 1. B also has a cost it does not state, that a
seed's fill on A depends on which other cards are given. A and C each
carry a cost line; B carries none. Replace B's text with:

```
- **(B) By the chain's fingerprint, else by letter (Opus's
  recommendation).** The seed fills the seat when its master fingerprint
  is the seat's on a card given whose shapes use the seat. When no such
  card is given, it fills by letter alone. A one-card run behaves as
  (A), with (A)'s cost. In a chain run with N given, a wrong F-letter
  seed is not seated on A and fills no seat of N, so §5c refuses it as
  under (C), exit 1, and AT11 prints no line for it. Cost: the same
  `verify A --seeds "<F words>"` seats a seed alone that it refuses with
  N given, so a kit's result changes with the cards it holds.
```

The "(Opus's recommendation)" tag is attribution, not advocacy; keep it
or drop it as the owner prefers. One combination is not listed, "by the
chain's fingerprint, else refuse" (C's one-card outcome with B's chain
outcome); it differs from C only in whether AT11 prints the seed form on
A when N confirms the seed, and is not needed for the decision (N-3).

**(c) ACCEPT.** No line decides it. I searched the spec for "by letter
alone", "fills by letter", "no shape of this card uses", "parent seat"
with "seed", "has no fingerprint" and "without a fingerprint": the hits
are all the no-Fingerprints-TLV rules (§5c (c), L16260; L16280;
L16344-16348), which are about cards without the TLV, not a seat that
has no entry on a card with it. §5c (b) (L16261-16263) presumes the seat
declares a fingerprint; AT12's parenthetical (L20664-20665) is scoped to
AT12; AT11 (L20645-20653) does not define a seed's fill; seat checks
exclude such a seat (L19945-19947) but say nothing about seating. Row
L6237 tests plates only; rows L6287 and L6346 reach the case and pin
exit 0, which holds under every option because F fills N's @2.

## Gate (re-run by me)

Scratch base equals head: `cmp design.orig/<f>
mr-fold-j1/design/<f>` identical for SPEC, TRACE and FOLLOWUPS;
`scripts/trace-quote-check.py` and the allowlist identical to head's.
`diff -u design.orig/<f> design/<f>` equals each saved `<f>.diff`.

```
$ python3 scripts/trace-quote-check.py        # scratch, after the edits
3859 rows with a Quote column: 3238 quote spec text, 621 cite none; 192 rows with a quote the spec does not hold (194 pieces: 0 new, 194 allowlisted); 0 stale allowlist entries; 0 unparsed
exit 0
$ grep -c J1-OPEN design/SPEC_refugium_mr1.md design/TRACE_mr_v0_1.md
design/SPEC_refugium_mr1.md:0
design/TRACE_mr_v0_1.md:0
$ cargo run --locked -q -p mr-cli -- create --help   # head
exit 0, 136 lines, identical to scratch-r4i1-consensus/create-help.txt
```

Not covered by the gate, as the writer says: the row commands and the
J1 `create` commands (AT12, `--card`, `--supersedes` unbuilt).

## Residual

- **M-1** (5b above): option B's text omits the §5c refusal and its
  context-dependence cost. Exact replacement given. Must-decide text
  only; no spec, TRACE or FOLLOWUPS change.
- **N-1.** The replaced-line order "in the order their <d old> cards
  were given" (L20669-20670) takes "(the positional card first)" from
  the still-live clause of the same sentence. Row 2 pins it explicitly
  ("N, the positional card, is given first"), so the build cannot
  misread it. No change.
- **N-2.** Row 2's chain has R made under `--no-other-addenda` while A
  exists, a state §5d reads as "dropped" and no verb refuses. It is
  reachable (the attestation is unchecked), but it models a creator's
  false attestation. The writer's fallback (SB plus J-plate) is the
  clean-chain alternative at the cost of one fixture on r4 I-2's list.
  Owner's taste; documentation only.
- **N-3.** The unlisted fourth combination in 5(b), not needed.
- 0 Critical, 0 Important.
