# Build fold J1, STOP 9: recommendations (two legs of `fj1_kit_addendum_check_line_names_parent`)

Reviewer: Opus, read-only, at `69d6c056`. One row run by exact name (log in
the reviewer's scratchpad): `1 test run: 0 passed, 1 failed`. It fails at leg 1,
and the stderr matches STOP 9 word for word.

| Leg | Defect in | Option | Kind | If left as is |
|---|---|---|---|---|
| 1 (record in `--keys`) | **code and plan X4**; the spec and TRACE are right | 1, made concrete below | NEEDS RULING | **Important** |
| 2 (A2P without AP) | **TRACE** (the leg's inputs), and the test that copies it | 3 | FYI | Minor (it blocks the gate) |

**Fold accounting.** Neither leg came from the STOP 8 fold. Both are in the
RED commit `4fc748a6` (`git log -S` on each leg's text). STOP 8's `d6219ef3`
added only K.4's three asserts (`git diff 8401d7c5 69d6c056`). Those asserts
now pass, so the run reaches the two older legs for the first time.

## Leg 1: Carol's record F2r0 added to `--keys`

**What the spec says.** The record must be accepted.
- §5c (SPEC L17026-17028): the tool confirms a seated seed "against the
  device-exported `[fingerprint/path]xpub` record for that seat, when one is
  given".
- §5d *`--seat-check` in a chain run* (L21283-21289; L25781-25785): a value
  naming another card is checked "as a one-card run of that card checks it".
  A one-card `verify` of NP given seed F and record F2r0 takes the record as a
  key, and seed F fills @2.

So TRACE's exit 0 and "seat @2: confirmed by" are right. The measured stdout
already prints "seat @2: confirmed by seed 1 (record 4 agrees)".

**Where the refusal comes from.** `seat::other_cards_checks`
(`crates/mr-cli/src/seat.rs:414-453`) seats NP with
`SeatingInputs::new(SeatVerb::Export)` (`:441`). It passes every run key whose
path is one of NP's seat paths, and F2r0's path m/270028'/1'/2' is NP's @2.
`plates::keys_for_card` (`plates.rs:2424-2459`) refuses any record under
`Export`. `Seater::new` (`seating.rs:2393-2442`) then turns that into
`RecordSeedFills { verb: "export" }` (`error.rs:1842`). Plan X4
(PLAN L6459-6461) decided `inputs_c.verb = SeatVerb::Export` "so a missing seat
is not refused". The plan did not see the effect on records, so the code
follows a plan that disagrees with the spec. Under CLAUDE.md, the plan is the
defect.

**Reach (from reading the code, not measured).** `member.rs:314` and
`address.rs:279` call the same function with `&keys.inputs`. So a `member` or
`address` chain run hits this too, whenever it has another card's values and a
record at one of that card's seat paths. An addendum shares its parent's
paths. In those runs the refusal contradicts itself: "in `member` and
`address` a record confirms a seed".

**Is the wording a defect, and is it on master?** Yes, it is a defect: a
`verify` run prints "`export` takes mk1 plates as keys … `export` needs none".
That names the wrong verb, and its rule is false for `verify`, where a record
is a key. It is **not on master**. `origin/master` has no
`other_cards_checks`, and no `SeatVerb::Export` in `verify.rs`, `member.rs` or
`address.rs`. The only hit is `seat.rs:886`, which is `export`'s own path.
This is a J1 step X regression.

**Advice lens.** Following "drop record 4" in this leg gives exit 0, the
first leg's run. It is not a wrong result here. But the refusal names the
wrong command, its stated reason is false, and in `member` and `address` its
parenthetical contradicts the refusal. Likelihood test, condition (1) fails:
the problem it names is not the problem. Condition (3) also fails: there is
one input choice, a record that §5c invites, on a chain run every addendum
kit's check line already makes. Grade: **Important.**

**Options ruled out.**
- STOP 9 option 2 (pin the `export` refusal): pins a wrong-verb refusal that
  contradicts the spec.
- STOP 9 option 3 (drop the leg): ships the regression in `verify`, `member`
  and `address`.
- Dropping records from `keys_c`: in `verify`, a seat of card c that only a
  record fills is left empty, and its value warns "checks nothing" where a
  one-card run would check it. That is a check that passes without checking.
- Inner verb = the run's verb: this also turns X4's other `Export` leniencies
  (the stub mismatch on a parent plate at an addendum, shared letters, a seed
  that fills no seat) into refusals. That reaches beyond X4 and is unmeasured.

**Instruction (option 1, narrowed to records).**
1. `crates/mr-codec/src/seating.rs`, `pub struct SeatingInputs`: after `pub
   verb: SeatVerb,` add
   ```rust
       /// The verb whose rule decides whether a record is a key
       /// ([`plates::keys_for_card`]), when not `verb`: a chain run's
       /// other-card seating is `Export` but takes records as the run's
       /// verb does (spec §5d *`--seat-check` in a chain run*).
       pub record_verb: Option<SeatVerb>,
   ```
   In `SeatingInputs::new` add `record_verb: None,`.
2. In `Seater::new`, inside the `plates::keys_for_card(` call, replace the
   argument `verb,` with `inputs.record_verb.unwrap_or(verb),`. Leave the
   `Err` arm as it is: it takes `verb: v` from the error, so any refusal names
   the record verb.
3. `crates/mr-cli/src/seat.rs`, `other_cards_checks`: add the parameter
   `verb: SeatVerb` right after `network: Network`. After `let mut inputs =
   SeatingInputs::new(SeatVerb::Export);` add `inputs.record_verb =
   Some(verb);`. Add to its doc: "a record is taken as `verb` takes it: a key
   in `verify`, a confirmer in `member` and `address`".
4. Callers: `verify.rs` `other_card_seat_checks` passes `SeatVerb::Verify`,
   `member.rs:314` passes its `verb` (`Member` or `ForSpend`), and
   `address.rs:279` passes `SeatVerb::Address`.
5. Edge cases, decided:
   - `ForSpend`: the positional seating refuses a record first
     (`keys_for_card`), and the inner text would name `member --for-spend`.
   - `Member` and `Address`: a record becomes a confirmer and fills no seat,
     so the value checks are unchanged.
   - No test text changes. Leg 1 stays TRACE's.
6. Run the row, every `fj1_` row and the full suite. **STOP** if leg 1 still
   fails, quoting the output, or if any test that passed at `69d6c056` fails.
7. In the plan §6 note, add "STOP 9 leg 1: X4's inner seating takes records
   as the run's verb (`SeatingInputs::record_verb`)". This needs no spec,
   TRACE or FOLLOWUPS change.

## Leg 2: A2P without `--card <AP>` and without G's @3 plate

**Which refusal comes first.** The spec states no explicit order between
AT74 and today's seat checks. It does say that `verify` refuses a contiguity
failure, exit 1 (L21094-21096), and the plan decides the order: V3.2 runs
`chain_checks(&cards, ChainUse::Refuse, r)?` "before any line is printed".
The code follows it: `verify.rs:604` comes before `seat::run` at `:790`.

TRACE also pins exactly this run without keys:
`fj1_chain_contiguity_gap_refused_then_runs` (TRACE L6232), `verify A2
--card N`, exit 1 with AT74. Keys and seeds cannot cure a missing card. So the
leg's inputs reach AT74. The measured text, "σ_base 3 … slots 2 … 2 was not
given …", is right.

**Advice lens on AT74.** "Give every card of this set with `--card`": Carol's
kit holds AP, and adding it is the leg's passing exit-0 run. The advice is
correct.

**Defect.** The TRACE leg dropped `--card <AP>` together with G's plate, and
the test copies it. The leg's purpose, "(A2P's shape uses @3)", still stands
once AP is given. The passing analogue `fj1_kit_at53_runs`
(`fj1_kits.rs:222-231`) is `verify A --card N` with seed F, the B and C
plates and the other card's values, and it gives exactly "seat @3, letter G:
no seed and no plate given". That shows the missing-seat refusal comes before
the other-card checks.

**Instruction (option 3).**
1. `crates/mr-cli/tests/fj1_kits.rs`, the last block of
   `fj1_kit_addendum_check_line_names_parent`. Replace the second `fills` and
   its run with a copy of the exit-0 A2P run (same `w2`, the same
   `("THEIR_KIT_SEAT_CHECKS", check_args(&values))` with all three cards'
   values, and `args.extend(s(&["--card", &ap.value()]))`). Change only
   `("THEIR_KIT_MK1_PLATES", vec![np.plate(0), np.plate(1)])`. Then
   `exit(&o, 1); holds(&err(&o), "seat @3, letter G: no seed and no plate given");`.
   **STOP** and quote the output if that text differs.
2. In TRACE L6372, replace "the same without `--card <AP's strings>` and
   without G's @3 plate: exit 1, stderr holds "seat @3, letter G: no seed and
   no plate given" (A2P's shape uses @3)" with "the same without G's @3 plate:
   exit 1, stderr holds "seat @3, letter G: no seed and no plate given"
   (A2P's shape uses @3; AP stays given, since without it `verify` reads the
   chain first and refuses the gap, AT74, as
   `fj1_chain_contiguity_gap_refused_then_runs`)".
3. Run `python3 scripts/trace-quote-check.py`. The row's quote column is
   unchanged, so expect no new allowlist entry.

## Minors and Nits

- M: the spec does not state that a chain run's contiguity and chain-wide
  checks come before seating (§5d *Seating in a chain run*). Plan V3.2
  decides it, and the code follows. Deferred-minor for the spec.
- N: after leg 1's fix, the X4 docstring's "(`Export`, so a missing seat is
  not refused)" still gives `Export` as the reason, while the missing-seat
  refusal lives in the CLI (`seat.rs:907`), not in `seat_reporting`.

0 / 1 / 2 / 1
