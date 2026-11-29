r3: 0C/6I/5M/1N

# Fold J slice J1 spec, review r3 (independent, adversarial)

Branch `spec/fold-j1`, head `b3b3a791`, read-only. Scope: the whole J1
text (`git diff 8f6c9148..HEAD` of SPEC, TRACE and FOLLOWUPS), every
`fj1_` row (178 rows), the J1 FOLLOWUPS entries. The real CLI is
`target/debug/mr` built at this head (`cargo build --locked`, ok) with
`--help` of every verb J1 prints; the code read is
`crates/mr-codec/src/seating.rs` (`missing()` L546-550 and L1348-1356,
`hands_out` L2480-2485, `filled_shape_descriptor` L1407-1440),
`plates.rs:77-81` (`records_are_keys`), `error.rs:1816` and
`crates/mr-cli/src/member.rs`. SPEC and TRACE line numbers are at
`b3b3a791`.

**Verdict.** No Critical. Six Important. Three are rows that pin exit 0
(or a refusal text) on runs that the spec and the code refuse: records
given to `address` and `member --for-spend` (I-1); runs on an addendum
that leave a card seat of the positional card empty (I-2); stderr pins
that contradict AT1/AT2 printing first on stderr (I-3, which includes
known gap (2)). I-4 is known gap (1): AT53 gives the holder of a
replaced seat one seed, and the row uses a plate her kit never holds.
I-5: MD-Q1 orders a seat's lines by card only, but a seat can print a
"replaced" line beside "still live" lines. I-6: a row pins a link line
for a link to a card that was not given.

**Known gaps, graded.**
- (1) Carol's H @2 mk1 plate of S: **Important**, I-4.
- (2) the ratify's E2 Nit: **Important**, not a Nit. AT2 prints on
  stderr "before any other line", so "stderr begins "mr: record 1:"" is
  false on these chain runs (I-3).
- (3) MD-Q1's @0 order: **follows**. `mr verify A --card N` gives the
  cards in the order A, then N (the *Terms* definition of a chain run),
  so <dA> comes before <dN>. Rows `fj1_at12_seat_lines_card_order` and
  `fj1_add_order_commands_run` agree with the rule. The rule is
  incomplete, though (I-5).

**Fold accounting** (r2 fold `619207f3` and Q1 fold `12026878`, each
authored by Opus at high effort):
- [r2-fold]: 0C / 2I (I-3, I-4) / 0M / 0N.
- [q1-fold]: 0C / 1I (I-5) / 1M (M-5) / 0N.
- [pre-existing]: 0C / 3I (I-1, I-2, I-6) / 4M (M-1 to M-4) / 1N (N-1).

---

## Important

### I-1 [pre-existing]. Two rows give device records to `address` and `member --for-spend`, and pin exit 0

- **Where:** TRACE L6214 `fj1_read_retired_handout_refused_then_runs`,
  its second run: `mr address S --network testnet --card N
  --kits-updated <dS> --epoch 0 --slot 0 --index 0 --keys B0r0 C1r0
  H2r1` + tip: "exit 0, an address line". TRACE L6215
  `fj1_read_retired_for_spend_not_refused`: `mr member N --network
  testnet --card S --epoch 0 --slot 0 --for-spend --as policy --keys
  B0r0 C1r0 F2r0` + tip: "exit 0, the policy printed".
- **The rule:** the fixture defines `L<i>r<r>` as a
  `[fingerprint/path]xpub` record (TRACE preamble). SPEC §2 *Records
  and surplus plates* (L10410-10412): records "are accepted only by
  `create`, `upgrade` and `verify` as keys". In `member` and `address` a
  record only confirms a seat; `member --for-spend` refuses it. Code:
  `plates.rs:77-81` (`records_are_keys` is false for Address and
  ForSpend) and `error.rs:1816` ("record {position}: `{verb}` takes mk1
  plates as keys …"). This is the same rule that r2 I-1 hit. J1 does not
  change it.
- **Failure:** L6214's second run fills no seat. S has no Pubkeys TLV,
  since `create` writes none. The run exits 1 with "seat @0, letter B:
  no seed and no plate given (record 1 at its path confirms …)".
  L6215 exits 1 with "record 1: `member --for-spend` takes mk1 plates as
  keys". Both rows pin exit 0. The implementer must choose between §2
  and the rows. If the build follows the rows, it drops a guard the spec
  keeps.
- **Fix (TRACE only):**
  - L6214, first run: `--keys B-plate C-plate F-plate` (N's mk1 plates
    for @0, @1 and @2).
  - L6214, second run: `--keys B-plate C-plate H-plate` (N's @0 and @1
    plates and S's @2 plate).
  - L6215: `--keys B-plate C-plate F-plate`.
  - Define "B-plate …" in the fixtures (see N-1).

### I-2 [pre-existing]. Rows run `verify` and hand-outs on addendum A with no key for parent seats @1/@2, and pin exit 0; today's seating check, which J1 keeps, refuses them

- **Where:**
  - TRACE L6221 `fj1_stub_plate_passes_across_chain`: `mr verify A
    --card N --keys <N's @0 and @1 plates> <G's @3 plate>`, "exit 0".
  - L6222 `fj1_stub_at10_then_runs`: the rerun `mr verify A --keys <N's
    @0 plate> <G's @3 plate> --card N`, "exit 0".
  - L6276 `fj1_add_seat_check_wallet_half`: `mr verify A --card N --keys
    <B's @0 plate> <G's @3 plate>`, "(seats @1 and @2, in no shape of
    A, need no key); the same run given those values: exit 0".
  - L6238 `fj1_gate_missing_refused`: `mr address A --card N … --keys
    B-plate G-plate` pins exactly AT3.
  - L6239 `fj1_gate_wrong_value_refused`: `mr address N …
    --kits-updated <dN>`, "exit 0", with the keys elided.
- **The rule:** SPEC L20657-20662, *Seating in a chain run*: "`verify`
  runs today's checks (…, the "no seed and no plate given" check) on
  the positional card, with one change", which is about inputs that
  fill another card. Today's check covers every card seat:
  `seating.rs:1348-1356` (`missing()` over `0..seats.len()`) and
  `hands_out` (L2480-2485: Verify, Member, Address). Only `member
  --for-spend` checks just the shape's seats
  (`filled_shape_descriptor`, L1407-1440). A is four card seats, @0 to
  @3 (TRACE fixture "m 4"). No J1 text exempts an addendum's unused
  parent seats from this check. *Its seat checks* (L19939-19947) and
  *Keys on a chain run* exempt them only from the seat-check value and
  from `create`'s keys.
- **Failure:** L6221 exits 1 with "seat @2, letter F: no seed and no
  plate given". The L6222 rerun and L6276's verify exit 1 on seat @1.
  L6238's text depends on whether AT3 or seating fires first, and the
  spec does not order them. L6239's N run with B and G plates leaves @1
  and @2 empty. Each row pins an outcome that the rule it cites does not
  give, so the implementer must choose: either exempt unused parent
  seats (a rule change the spec never makes), or fail the rows.
- **Fix (recommended, TRACE only; it matches AT4, AT5 and the
  new-kit part, which already give kits every parent plate):** give a
  key for every card seat of the positional card.
  - L6221: `--keys <N's @0, @1 and @2 plates> <G's @3 plate>`.
  - L6222: both runs `--keys <N's @0, @1 and @2 plates> <G's @3 plate>`.
    The first exits 1 with AT10 naming seat @0; the rerun with `--card N`
    exits 0.
  - L6276: the verify run `--keys <N's @0, @1 and @2 plates> <G's @3
    plate>`; its @0 and @3 values (computed over @0 and @3 alone) equal
    the sheets'. Keep the `member … --for-spend --keys <the same two
    plates>` run as the test that a run given keys for the used seats
    alone computes the values.
  - L6238: `--keys B-plate C-plate F-plate G-plate`.
  - L6239: the N run `--keys B-plate C-plate F-plate`, written out.

  **Alternative (owner's call):** add to *Seating in a chain run* "on an
  addendum, a parent seat no shape of the card uses is not checked for a
  key in `verify`, `member` or `address`", with a Build impact item and
  rows.

### I-3 [r2-fold; row L6238 pre-existing]. Stderr pins that contradict AT1/AT2's "on stderr, before any other line" (known gap (2))

- **Where:** TRACE L6267 `fj1_add_at5_runs` (Dan's record run) and L6269
  `fj1_add_at5_passphrase_route` (the record route): "stderr begins "mr:
  record 1: `member --for-spend` takes mk1 plates as keys"". Both
  replaced in `619207f3`. TRACE L6238 `fj1_gate_missing_refused`:
  "stderr exactly "mr: " and AT3".
- **The rule:** SPEC L20380-20384: whenever the room is above 0,
  "`member`, `address`, `current` and `export` print it on stderr, before
  any other line". A's chain room over A and N is 18 − 3 = 15, so AT2 is
  stderr's first line. Row L6211 (`fj1_read_room_line_handout_stderr`)
  pins this for N's `member` and `address`.
- **Failure:** a build that follows the room rule fails all three pins,
  and a build that passes them breaks the rule. The ratify said
  "unmeasured on a chain run; 'holds' is the safer verb" (E2 Nit). In
  fact the spec rules "begins" out on these runs. Not filed (FOLLOWUPS
  has no entry for it).
- **Fix (TRACE):**
  - L6267 and L6269: "stderr begins" becomes "stderr holds".
  - L6238 (with I-2's keys): "stderr is exactly two lines: AT2 (15
    slots, set <idN>), then "mr: " and AT3 with <d> = <dA>".

### I-4 [r2-fold row; pre-existing gloss]. AT53 gives the holder of a replaced seat one seed, and the rows use an mk1 plate her kits never get (known gap (1))

- **Where:** SPEC AT53 L21036-21055 ("--seeds "THEIR_OWN_SEED"" …
  "THEIR_OWN_SEED your seed's words or its ms1 plate"); the co-signer
  page L21083-21093. TRACE L6331 `fj1_kit_at53_runs` ("THEIR_OWN_SEED
  F's words, THEIR_KIT_MK1_PLATES her kit's (B's @0 and C's @1 plates of
  N) and H's @2 plate of S, which came with S"). TRACE L6231
  `fj1_verify_at12_replaced` ("Carol's kit run, … --seeds "<F words>"
  --keys B-plate C-plate H-plate").
- **Failure:** in fixture S, Carol's role is `cosigner:H`. Her S sheet
  gives H's ms1 plate and no mk1 plate for @2. A kit holds no mk1 plate
  for a seat its seed fills, and TRACE L6304
  `fj1_succ_kit_sheets_changed_seats_only` and L6275 (SE: "Carol's (H)
  … and no third line") agree. So "H's @2 plate of S, which came with S"
  never reaches any kit of Carol's, and the gloss "this kit's mk1 plates
  and those that came with the new card" cannot supply it.

  Followed literally at her N kit, AT53 is `mr verify S --card N --seeds
  "<F words>" --keys <B@0> <C@1> …`. It exits 1 with "seat @2, letter H:
  no seed and no plate given". If she gives H alone, she never sees
  AT12's "replaced … keep it" line for F. Both rows pass in a test only
  because the fixture hands Carol a plate she does not hold.

  The same singular gloss fails any kit that holds two or more seeds:
  Alice `creator:B,D` at HN; Erin `cosigner:D,hot`, with D and the hot
  child's ms1 plate. At Alice's HN kit, which holds no mk1 plate, `--keys`
  with no value is clap's exit 2.
- **Fix:**
  - **SPEC AT53 and the co-signer page.** Replace `--seeds
    "THEIR_OWN_SEED"` with `--seeds THEIR_SEEDS`. Replace the gloss
    "THEIR_OWN_SEED your seed's words or its ms1 plate," with
    "THEIR_SEEDS your seeds, each its words or its ms1 plate in one
    quoted value: those this kit holds and any new seed of yours, or hot
    child's ms1 plate, that came with the new card,". After the
    THEIR_KIT_MK1_PLATES gloss add "leaving `--keys` out when there is
    none".
  - **SPEC, the helper clause (L21054-21055):** "with `--seeds
    THEIR_SEEDS` and its "THEIR_SEEDS your seeds, …," clause left out".
  - **TRACE L6331, S case:** `--seeds "<F words>" "<H ms1>" --keys <B's
    @0 and C's @1 plates of N>` plus her values: exit 0, and AT12's seat
    lines exactly "seat @0 (letter B): still live on card <dS>, in
    shapes 0 and 1", "seat @1 (letter C): still live on card <dS>, in
    shapes 0 and 1", "seat @2 (letter H): still live on card <dS>, in
    shape 0", "seat @2 (letter F): replaced on card <dS>; your seed
    still spends card <dN>'s funds until they are swept: keep it", in
    the order I-5's fix gives. Also: the same with `"<H ms1>"` left out
    exits 1, with stderr holding "seat @2, letter H: no seed and no
    plate given".
  - **TRACE L6231:** the same keys and seeds; drop "H-plate".
  - **Build impact (20):** add "AT53's and the co-signer page's
    THEIR_SEEDS gloss".

### I-5 [q1-fold]. MD-Q1 orders a seat's lines by card, but a seat can print a "replaced" line beside "still live" lines; their order, and whether two inputs give two lines, are undecided

- **Where:** SPEC AT12 L20638-20656 (`12026878`: "in ascending seat
  order, and within a seat in the order the cards were given (the
  positional card first): for each live card on which it fills the seat
  … still live …; and when it fills the seat on a retired card and on no
  live card, … replaced …"). Build impact (32).
- **Failure:** "it" is each given seed, plate or record, so one seat can
  get both kinds of line. In Carol's run (L6231, and after I-4's fix),
  H fills S's @2 (still live) and F fills only N's @2 (replaced). The
  same happens in the hot case: at Erin's kit, `<X1 ms1>` fills HN1's @2
  and HN's round-0 @2 plate fills only HN's.

  The replaced line names two cards (<d live> and <d old>), so "in the
  order the cards were given" does not place it. In `verify S --card
  N`, one reading puts it after the S line (by <d old> = N, or by the
  sentence's order). In `verify N --card S`, the card-order reading
  puts it first. A seed and a plate of that seed at one path, both
  given, fill the same seat on the same card; the text does not say
  whether that prints one line or two. No row pins any of this, so
  every reading passes.
- **Fix (SPEC L20643-20645):** replace "in ascending seat order, and
  within a seat in the order the cards were given (the positional card
  first):" with "in ascending seat order; within a seat, the "still
  live" lines first, in the order the cards were given (the positional
  card first), then the "replaced" lines, in the order their <d old>
  cards were given; a line identical to one already printed is not
  printed again:".
  - Build impact (32): add "the replaced lines after the still-live
    lines; identical lines once".
  - TRACE: L6231 pins the four lines of I-4's fix in that order.
  - TRACE: a new row runs `mr verify N --network testnet --card S` with
    the same inputs and expects the same order.

### I-6 [pre-existing]. A row pins a link line for a link to a card that was not given

- **Where:** TRACE L6229 `fj1_verify_at12_link_line_addendum`: "`mr
  verify A --network testnet --card SA` (N not given): "card <dA> is an
  addendum of card <dN>: it belongs to your set" (through SA's
  pred_set_id) and "card <dSA> is the successor of card <dN>: it belongs
  to your set"".
- **The rule:** SPEC L20630: "one link line per link among the cards
  given". *Links* (L20399-20405): "A successor links to the given card
  whose digest is its `pred_digest`". N is not given, so SA has no link.
  Only A–SA links (A's parent_set_id is SA's pred_set_id), and its line
  is the first one.
- **Failure:** the row pins a second line that the rule never prints.
  The implementer must choose between the rule and the row (r2 I-1's
  class).
- **Fix (TRACE L6229):** "… (N not given): exactly one link line, "card
  <dA> is an addendum of card <dN>: it belongs to your set" (through
  SA's pred_set_id); no line names <dSA>, since SA's link to N is not
  among the cards given".

---

## Minor (one line each)

- M-1 [pre-existing] TRACE L6264 `fj1_add_at4_runs`: Alice's two HN1 runs drop the `--card "<HN's strings>"` that AT4 prints (<chain cards>), so they do not run what is printed. Add it.
- M-2 [pre-existing] TRACE L6310 `fj1_succ_at4_at5`: "AT5 lines for seats @0, @1, @2" does not give the count. S's shapes give five lines (shape 0: @0, @1, @2; shape 1: @0, @1). Pin all five and their order.
- M-3 [pre-existing] TRACE L6333 `fj1_kit_helper_at53_runs`: "run as printed" names no NEW_CARD, no plates and no values. The implementer must choose them (the class of r1 M-7).
- M-4 [pre-existing] TRACE L6299 `fj1_succ_contiguity_by_kind`: the room successor's `--keys` and roles are not given (the class of r1 M-7).
- M-5 [q1-fold] TRACE `fj1_at12_seat_lines_card_order` re-runs `fj1_add_order_commands_run`'s run only. With A positional, a build that orders "newer card first" or "addendum first" also passes. Add `mr verify N --card A …`, expecting the <dN> line first.

## Nit

- N-1 [pre-existing] TRACE L6214, L6221, L6230-L6231 and others: "B-plate", "C-plate", "H-plate" and "F-plate" are not defined in the fixtures (which card's plate, which round). Define them once.

---

## Check 1: create-input table

The real flags are from `target/debug/mr <verb> --help` at this head.
"J1" means declared new by J1: the §7 synopses and Build impact (4),
(5), (10), (11), (14).

| printed text | flags | J1-new | problem |
|---|---|---|---|
| AT4 `mr address <card strings> --network --shape --epoch --slot --index --seeds --keys … --seat-check --height --time` | real | `--kits-updated`, `--card` | `--seeds` with no value at a seedless kit (R2C-1, deferred) |
| AT5 `mr member … --shape --epoch 0 --slot 0 --for-spend --as policy --height --time --seeds --keys --seat-check` | real (`policy` is an `--as` value) | `--card` | none |
| AT53 and the co-signer page `mr verify NEW_CARD --card --network --seeds --keys --seat-check` | real | `--card` | one seed only; `--keys` with no value (I-4) |
| AT3 and orders `mr verify --digest <d>` | real | none | no `<mr1>`, a usage error (r1 M-1, deferred) |
| AT6 remedies, AT10, not-linked, AT7, AT74, addenda answer | fragments | `--kits-updated`, `--card`, `--supersedes`, `--addendum-to`, `--no-other-addenda` | AT74's `--room` with no value (r2 M-9, deferred) |
| Q6, carry-over flags, no-convention, `--room` line | `--room`, `--shapes`, `--replace` | `--replace` | `--room` with no value (r2 M-9, deferred) |
| AT80 to AT85, kept-hot-child warning | `--hot-child`, `--first-hot-child`, `--seeds`, `--hot-record`, `--hot-key`, `--hot-parent-passphrase`, `--hot-parent-fp`, `--sibling`, `--retire-child`, `--compromised` | `--replace` | none |
| AT88, AT89, AT30, Pubkeys mismatch | `--word1`, `--seeds`, `--keys`, `--no-fingerprints` | `--replace` | none |
| kit sheet copy-or-mint `mk encode --xpub --origin-fingerprint/--privacy-preserving --origin-path --policy-id-stub` | real (`mk encode --help`) | none | none |
| third part line `ms encode --phrase -` | real | none | none |
| `mr procedure [<name>]` | none | verb | none (17 pages: 1 + the 13 in `mr --help` + 3) |

No printed flag is neither real nor declared. Placeholders: AT4, AT5
and AT53 put the card strings first as a positional, and the
multi-valued flags end at the next flag.

## Check 2: case table (U = undecided)

| rule | case | outcome |
|---|---|---|
| seating on an addendum | parent seat that no shape uses, no key, in `verify`/`address`/`member` | D by L20657 (refused); rows say exit 0 (I-2) |
| seating on an addendum | the same in `member --for-spend` | D (`filled_shape_descriptor`: shape seats only) |
| records as keys | `address`, `member --for-spend` in a chain run | D by §2 (confirm / refuse); rows contradict (I-1) |
| AT1/AT2 placement | refused hand-out, `--for-spend` refusal | D (stderr, first); rows contradict (I-3) |
| AT3 vs seating order | a hand-out missing both the gate and a key | U, Minor-class; bypassed by I-2's keys |
| AT53 | kit with one seed / two seeds / a replaced seat's holder / no mk1 plate | D / unrunnable / unrunnable / clap exit 2 (I-4) |
| AT12 seat lines | one seat, two live cards | D by MD-Q1 |
| AT12 seat lines | one seat, a still-live line and a replaced line | U (I-5) |
| AT12 seat lines | two inputs fill one seat on one card | U (I-5) |
| AT12 link lines | addendum linked through `pred_set_id`, predecessor not given | D (one line); row contradicts (I-6) |
| AT12 | unused parent seat on a live card | D (no line, r2 I-4) |
| kit-sheet new-kit part | retired seat, Pubkeys seat, older hot child, filled vs copy-or-mint, third ms1 line | D (consensus C, D, E3) |
| AT4/AT5 hot clauses | shape uses the hot seat or not; `hot` kit; hot parent | D |
| AT5 passphrase route | copy, record → `mk encode`, hot parent | D (ratify A) |
| kind reader | `pred_digest` card not given | U, Minor (r2 M-1, deferred) |
| everything else r2 graded D | unchanged since r2 | D |

## Check 3: advice lens (followed literally)

- AT53 at Carol's N kit given S: refused (I-4). At Alice's HN kit given
  HN1 (two seeds, no mk1 plate): refused, or clap exit 2 (I-4).
- AT5 (all three routes), AT4 at Alice's, Erin's and Eve's kits, AT10
  then `--card` (once I-2's keys are given), AT6, AT74, AT80 to AT85,
  AT88, AT89, the kept-hot-child warning, and Q6 then the
  room-without-shapes text: each leads to a runnable next command. No
  path gives a wrong card or a wrong seat binding.
- Copy-or-mint `mk encode` with the signer's record xpub: depth 3, so it
  passes `mk` (re-measured by the ratify).

## Check 4: run what you print

- Rows that pin an exit or an output the spec or code does not give:
  - L6214 and L6215 (I-1)
  - L6221, L6222, L6276, L6238 and L6239 (I-2)
  - L6267, L6269 and L6238's stderr (I-3)
  - L6231 and L6331's S case, whose plate is not in the kit (I-4)
  - L6229 (I-6)
- Rows that only pin text: L6310 (M-2) and L6333 (M-3), plus r1 M-8's
  list, still deferred.

## Check 5: deferred minors in text touched by `13a04636..HEAD`

| item | touched by | re-grade |
|---|---|---|
| r2 M-10 (AT12 "your seed" for a plate) | AT12 (r2 and Q1 folds) | Minor: the advice is "keep it", and keeping is safe |
| r2 N-2 (`--seeds "KIT_SEEDS"` quoting) | AT4/AT5 glosses | Nit/Minor: literal substitution splits words and is refused loudly |
| R2C-1 (AT4 `--seeds` with no value) | AT4 gloss | Minor (clap exit 2) |
| R2C-2 (bag count) | new-kit part | Minor |
| r1 M-1 (`mr verify --digest`), r1 M-8 | AT3/AT4 unchanged; AT5 rows | Minor |
| r2 M-1 to M-4, M-6 to M-9, M-11 to M-13, N-1; r1 others | not touched | stay deferred |

None of them is now C or I. The FOLLOWUPS design must-decide entries (r7, r8) are resolved; J2/J3 carry the rest. No change.

## Check 6: external facts

- BIP-39 English letter ranges, recomputed from
  `vendor/bip39/src/language/english.rs` (2048 words): every one of the
  16 ranges matches AT16 and TRACE `fj1_add_letter_used_refused` (A
  abandon…avocado … P useless…zoo).
- BIP-32 paths `(32·r + i)'`: 34' (r 1, i 2), 96'/128' (r 3/4, i 0),
  32'/33' are correct.
- Core `importdescriptors` `active`, default false: unchanged since r2,
  correct.
- `ms encode --phrase` and `mk encode` flags: real.
- No new codex32, BIP-85 or BIP-388 claim.

## Design concern (ungraded)

AT53's single THEIR_OWN_SEED copies today's §5c check line
(`kits.rs:2635`). That line has the same one-seed limit at multi-seed
kits outside fold J.

0 / 6 / 5 / 1
