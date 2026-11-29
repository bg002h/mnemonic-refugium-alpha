r4: 0C/4I/10M/1N (design 1, row-text 3)

# Fold J slice J1 spec, review r4 (independent, adversarial)

Branch `spec/fold-j1`, head `9f15e64d`, read-only. Scope: the whole J1
text (`git diff 8f6c9148..HEAD` of SPEC, TRACE and FOLLOWUPS), every
`fj1_` row, and the FOLLOWUPS entries the brief names. SPEC and TRACE
line numbers are at `9f15e64d`. The real CLI is `target/debug/mr`, built
at this head (`cargo build --locked`, ok), with `--help` of `create`,
`verify`, `member`, `address`, `export`, `current` and `decode`, plus
`mk encode --help` and `ms encode --help`. Code read:
`crates/mr-cli/src/address.rs` (`run`), `member.rs:415-470` (the policy
head), `seat.rs:255-270` (`--seeds` values), `create.rs:3124-3146`
(the card-wide `--hot-cold-seed` guard), `create/shapes.rs:125-170`,
`root_fixtures/mod.rs:429-445`, `export.rs:930-945`,
`mr-codec/src/error.rs` (`SeedFillsNoSeat`, `seat_missing_text`,
`RecordNotAKey`), `plates.rs:77-81` and `seating.rs:2132`.

**Verdict.** No Critical. Four Importants. One is a design defect: AT12's
"replaced" line can name, as the card whose funds the seed "still
spends", a retired addendum whose shapes never use the seat. The other
three are row-text defects:
- fixture `create` commands that today's create checks refuse;
- a not-linked row that pins the card the rule does not name;
- two negative controls whose "other set's" plate carries N's own stubs.

The r3 fold and the AT10 fold introduced no C or I. The AT10 clause,
its two rows, Build impact (3) and its FOLLOWUPS line are consistent
with the ratified consensus.

**Thrash-breaker classification.** Under the owner's rule, I-1 is the
only Important that can earn another fold. I-2, I-3 and I-4 are row-text
defects: they go to the J1 build as must-fix.

**Known points, graded.**
- (1) The co-signer page says "this kit" where it otherwise says "your
  kit": **Nit** (N-1). The reader is at their own kit, so no reading
  gives a wrong input.
- (2) The r3 fold's derivation table: I spot-checked 11 entries against
  SPEC at `44a628b2` and the code. All of them hold, cited line for
  cited line:
  - L6224 run 1 (L20464-20468) and run 2 (L10412-10416, L16875-16879,
    `plates.rs:77-81`);
  - L6225 (L20729-20730);
  - L6231 (L20556-20557, L20662-20666);
  - L6249 (L20375-20387; chain room 18 − (2 + 1) = 15);
  - L6250 (L20719-20721);
  - L6278 (`error.rs:1815-1816`);
  - L6342 with H left out (`seat_missing_text`: empty notes give "no
    seed and no plate given");
  - L6244 (L20464-20466);
  - L6239 (L20633, L20402-20406);
  - L6232 (the "mr: " prefix, `main.rs:401`);
  - L6287 (L6687-6691).
- (3) The AT10 fold extended FOLLOWUPS `mr-fold-j1-build` (3). This is
  **correct, not a finding**: an `owed-to-build` line must track its
  Build impact item, and (3)'s text changed. The consensus text's
  "needs no change" was the slip. The extension matches SPEC L9679-9682
  word for word and names both `fj1_stub_at10_*` rows.

**Fold accounting.**
- [r3-fold] (`44a628b2`, Opus at high effort): 0C / 0I / 1M (M-1) / 1N (N-1).
- [at10-fold] (`339760f4`, Opus at high effort, folding the Opus/Fable consensus): 0C / 0I / 0M / 0N.
- [pre-existing]: 0C / 4I (I-1 to I-4) / 9M (M-2 to M-10) / 0N.

---

## Important

### I-1 [pre-existing] [design]. AT12's "replaced" line names "the newest retired card on which it fills the seat", which can be an addendum whose shapes never use the seat

- **Class: [design].** The rule is decided. Read literally, it prints a
  wrong card in advice that AT53 sends every kit to read.
- **Where:** SPEC L20668-20672: "and when it fills the seat on a retired
  card and on no live card, "seat @<i> (letter <L>): replaced on card
  <d live>; your seed still spends card <d old>'s funds until they are
  swept: keep it", <d live> the live base card and <d old> the newest
  retired card on which it fills the seat."
  - Build impact (32).
  - The r3 I-5 order rule (L20660-20661, "in the order their <d old>
    cards were given") builds on this definition.
- **The rule's terms:**
  - A plate fills a seat of a card "when its origin path is that seat's
    at that card's round and the chain-wide stub check passes it"
    (L20657-20658). There is no condition that a shape of that card uses
    the seat. AT11 relies on this ("sits in no shape of this card",
    L20642-20643).
  - An addendum repeats every parent seat (L19940-19944).
  - "Newer" is the card of a link that names the other (L20646, "the
    newer card of each link"). So an addendum is newer than its parent.
  - The "still live" form requires "some shape of that card uses it"
    (L20662-20663). The "replaced" form has no such condition.
- **Failure.** Take fixtures N, A and SA. SA is the carry-over
  successor that absorbs A and replaces @2, F → H.
  - Bob (heir:C) holds N and A, with B-plate, F-plate and G-plate. He
    follows AT53 when SA arrives: `mr verify SA --network testnet --card
    N --card A --seeds "<C words>" --keys B-plate F-plate G-plate <SA's
    @2 plate>`.
  - F-plate fills @2 of N and @2 of A. Both are retired, and it fills no
    live card. F-plate carries <N0>, and SA's shape 0 prints <N0> again,
    so it passes.
  - The newest retired card on which it fills @2 is A, so the line is
    "seat @2 (letter F): replaced on card <dSA>; your seed still spends
    card <dA>'s funds until they are swept: keep it".
  - A's only shape uses @0 and @3, so F spends nothing on A. The card
    whose funds F's key does guard, N (shape 0), is not named.
  - SA's report gives A's shape as carried (AT8). A holder who reads
    "until card <dA>'s funds are swept" can conclude that nothing is left
    to sweep, and discard the seed while N's shape 0 still holds funds.
    Here B and C sweep N's 2-of-3 without F, but a template that needs
    the seat does not.
  - Carol (seed F) reaches the same case through the seed form. Whether
    a seed "fills" A's @2 also depends on whether A's Fingerprints TLV,
    which has no @2 entry, gives @2 "its master fingerprint", which is
    itself unclear.
  - Between two retired cards that both use the seat, such as SA and A
    for G's @3 after a later seed replacement, "newest" is undefined:
    A links to N, not to SA. An implementer must choose.
  - No row covers either case.
- **Fix (SPEC L20668-20672):** replace "and when it fills the seat on a
  retired card and on no live card," with "and when it fills the seat on
  a retired card some shape of which uses the seat, and on no live
  card,". Replace "<d old> the newest retired card on which it fills the
  seat." with "<d old> the first card, in the order the cards were given,
  among the retired cards on which it fills the seat and some shape of
  that card uses it; an input that fills the seat only on cards whose
  shapes do not use it prints no line for that seat."
  - Build impact (32) and its FOLLOWUPS line: add "<d old> the first
    given retired card whose shapes use the seat".
  - TRACE, new row `fj1_at12_replaced_names_a_card_that_uses_the_seat`:
    `mr verify SA --network testnet --card N --card A --seeds "<C words>"
    --keys B-plate F-plate G-plate <SA's @2 plate>` exits 0, and its only
    "replaced on card" line is exactly "seat @2 (letter F): replaced on
    card <dSA>; your seed still spends card <dN>'s funds until they are
    swept: keep it". The same holds with `--card A --card N`. Define
    "<SA's @2 plate>" in the fixtures as the plate SA's "kit mk1 plate
    for seat @2" line prints.

### I-2 [pre-existing] [row-text]. Fixture `create` commands that today's create checks refuse, in rows that pin exit 0

- **Class: [row-text].** The rules are decided: the card-wide hot/cold
  test (`create.rs:3124-3139`), the typed-letter rule (SPEC L484-485)
  and the role rule (§5c *Kits by role*). The rows omit the inputs those
  rules need.
- **Where and failure:**
  - **No `--hot-cold-seed`.** The TRACE preamble (L6093-6099) gives the
    flag to N, X, S, SA and R only. It says why: "without the flag
    today's card-wide test refuses N, exit 1". These creates carry N's
    two shapes (shape 1's `pk(@0)` beside shape 0's quorum) and lack the
    flag, so each exits 1 with "seat @0's seed alone spends now, and the
    same seed sits in a multi-key quorum at seat @0: … pass
    `--hot-cold-seed` to accept":
    - R4, SC and SC2 in `fj1_decode_kind_from_rounds` (L6230). R4's
      shapes are N3.shapes, which are N's plus a block. SC and SC2 are
      carry-overs of N.
    - Both runs of `fj1_succ_rounds_computed` (L6297): the successor of
      S, and the room successor of R with N.shapes.
    - The room successor of `fj1_succ_contiguity_by_kind` (L6311), which
      is also r3 M-4.

    Every one of these rows pins exit 0, or output that only a made card
    prints. The r3 Q1 ratify's "R5 is runnable exactly to the degree R's
    and R4's are" missed this. R5 needs no flag, and R4 is not runnable.
  - **No `--accept-typed-letter`.** `fj1_later_card_after_card_without_fingerprints`
    (L6272) defines "N0 (N's command with `--no-fingerprints`)". That card
    is refused: SPEC L484-485 says "on a `--no-fingerprints` card a seat
    whose letter no seed or `--word1` confirms is refused unless
    `--accept-typed-letter @j`". This is why fixture NP (L6136-6138)
    carries `--accept-typed-letter @0 @1 @2`. The row's N0 runs pin exit
    0.
  - **A role naming a letter no seat uses.** `fj1_add_parent_retired_then_runs`
    (L6262) gives A's other flags with `--addendum-to N --card S`, then
    "run as it says: exit 0 (an addendum of S)", that is `--addendum-to
    S --card N` with A's other flags. Those flags include `--role
    carol=cosigner:F`. An addendum of S has seats B, C, H and G, so step
    10's role check refuses carol, exit 1: "role carol lists seed F,
    which no seat of this card uses and no bundle entry names; …". Row
    `fj1_succ_role_old_letter_refused` (L6319) pins the same refusal.
- **Fix (TRACE only):**
  - Preamble L6094-6095: replace "and N's, X's, S's, SA's and R's also
    `--hot-cold-seed`" with "and every `create` whose shapes include N's
    two blocks (N, X, S, SA, R, R4, SC, SC2, S′, SE, the two successors
    of `fj1_succ_rounds_computed` and the room successors of
    `fj1_succ_contiguity_by_kind`) also `--hot-cold-seed`". The
    parenthesis that follows is unchanged.
  - L6272: replace "N0 (N's command with `--no-fingerprints`)" with "NP
    (N's command with `--no-fingerprints` and the three
    `--accept-typed-letter`, as the fixture defines it)". Read every "on
    N0" and "N0's" of the row as NP's (A's command on NP is AP).
  - L6262: replace "run as it says: exit 0 (an addendum of S)" with "run
    as it says (`--addendum-to S --card N`, A's other flags with `--role
    carol=cosigner:H` in place of `--role carol=cosigner:F`, since F is on
    no seat of an addendum of S): exit 0 (an addendum of S)".

### I-3 [pre-existing] [row-text]. `fj1_chain_not_linked_first_card` pins the card the not-linked rule does not name

- **Class: [row-text].** The rule is decided, and it fits AT53's flow,
  in which the newly received card is positional. The row pins the other
  card.
- **Where:** TRACE L6210: "`mr verify N --network testnet --card X`: exit
  1, stderr exactly "mr: card <dX> names no card given: it is not a later
  card of this set; ask the sender"".
- **The rule:** SPEC L20414-20424: refuse "naming one card: the first card
  in the order given (the positional card first) that is linked to no
  other card given, … <d new> is the named card's digest."
- **Failure:** N and X are both first cards and neither is linked. The
  first unlinked card in the order given is N, the positional card, so a
  correct build prints "mr: card <dN> names no card given: …". The row
  pins <dX>. The sibling row `fj1_chain_not_linked_names_set_then_runs`
  (L6211) does follow the rule: A, positional, is named. So the two rows
  read the rule two ways, and the implementer must choose.
- **Fix (TRACE L6210):** "`mr verify X --network testnet --card N`: exit
  1, stderr exactly "mr: card <dX> names no card given: it is not a later
  card of this set; ask the sender" (X, the positional card, is the first
  card linked to no other card given); `mr verify N --network testnet
  --card X`: the same text with <dN>".

### I-4 [pre-existing] [row-text]. Two negative controls use "X's" plate, but X's stubs are N's, so neither control can fail on the rule under test

- **Class: [row-text].** The stub and surplus rules are decided. The
  fixture chosen for the control cannot exercise them.
- **Where:**
  - TRACE L6234, `fj1_stub_surplus_only_without_any_cards_stub`: "a
    plate carrying only X's stubs is set aside".
  - TRACE L6231, `fj1_stub_plate_passes_across_chain`: "a plate of
    another set (X's @0 plate) is still refused as today".
- **The facts:**
  - X is "N's command with seeds K, L and M" (L6133-6135), so it uses
    N.shapes, keyless.
  - "A keyless card's stub is its template id" (L6101-6102), so X's
    plates carry <N0> and <N1>.
  - The surplus rule sets aside "only a plate that carries no stub of
    any shape of any card given" (SPEC L20559-20561). The stub check
    passes "a plate when it carries any stub of any shape of any card
    given" (L20557-20559).
- **Failure:**
  - In `verify S --card N`, an X plate carries <N0>, so the surplus test
    does not set it aside. The pin "set aside" is the opposite of what
    the quoted rule gives.
  - In `verify A --card N`, X's @0 plate passes the stub check.
  - In both rows, any outcome comes from fingerprint seating (K's fp
    against B's declared fp), which J1 does not define. Whether X's
    plate is given in place of B-plate or beside it is also unstated.
  - So each control either pins an outcome the rule does not give, or
    passes for an unrelated reason: a false PASS on the rule it quotes.
- **Fix (TRACE):**
  - Fixtures: add "**Z-plate** is `mk encode --xpub <B0r0's xpub>
    --origin-fingerprint <B's fp> --origin-path "m/270028'/1'/0'"
    --policy-id-stub <Z>`, <Z> the template id of `wsh(pk(@0))`. The
    fixture asserts that <Z> differs from <N0>, <N1>, <A0>, <HN0> and
    <HNs1>."
  - L6234: replace "a plate carrying only X's stubs is set aside" with
    "Z-plate given too (after B-plate): set aside, since it carries no
    stub of any card given and B-plate at the same origin path passes;
    the run exits 0".
  - L6231: replace "a plate of another set (X's @0 plate) is still
    refused as today" with "Z-plate in B-plate's place: exit 1, §2's
    stub-check failure for `verify` (N is given, so not AT10)".

---

## Minor (one line each)

- M-1 [r3-fold] TRACE L6250 `fj1_gate_missing_refused`: "stderr is exactly two lines" assumes that AT3 refuses before any other stderr line of the hand-out. The spec orders AT2 first but never orders AT3 against the hand-out's warnings (r3's U cell). Either state "AT3 before the keys are read" or pin "line 1 AT2; holds "mr: " and AT3".
- M-2 [pre-existing] TRACE fixtures A.shapes, A2, AX, AY and AH, R2's new block, R3's block and the AT89 lower-seat block have no `slots` line. `create` refuses each, exit 1: "`--shapes` block 0: give its slot table … there is no default (§5b)" (`shapes.rs:164-167`). `root_fixtures::shapes` adds `slots none`. Say so, or write `slots none` in each.
- M-3 [pre-existing] SPEC L20750-20757 AT4: KIT_SEEDS "this kit's seeds" at a kit that holds a seed the new successor replaced is refused by `address` with `SeedFillsNoSeat` ("drop it or fix it"), because only `verify` has the chain-run seating exception (L20674-20678). The refusal is loud and its remedy works.
- M-4 [pre-existing] SPEC L20689-20690 vs L28423-28424: both the chain lines and "network: …, coin type …" print "before the first card's lines", in no stated order. Rows L6230 and L6246 pin "stdout begins "live card:"".
- M-5 [pre-existing] SPEC L20562-20577 AT10 with `--accept-stub-mismatch` (L10376-10378): the literal reading refuses anyway. Say so.
- M-6 [pre-existing] SPEC L20566-20569 AT10's text for a failing plate at a new seat says "minted for the parent card; give the parent card". The rerun with `--card` then meets §2's stub check, which converges.
- M-7 [pre-existing] TRACE L6263 and L6313: the "run as it says" reruns give no flags. With A's flags, `--addendum-to N --card A` meets the `--no-other-addenda` usage error, then chain check 5 (A's shape twice). With S's flags, `--supersedes S --card N` meets AT15 for H, and `--supersedes N --card A` meets the no-key refusal for @3. Name the flags (the r1 M-7 class).
- M-8 [pre-existing] TRACE L6223 and L6272: "N0" names two different fixtures (room 0; no fingerprints) and is also the stub `<N0>`.
- M-9 [pre-existing] SPEC L21056-21058 AT53 "every card in this kit as `--card`": a kit that holds another set's `mr1` bundle card meets the not-linked refusal "… ask the sender".
- M-10 [pre-existing] TRACE L6211: "run again as the text says (`--card N` added, X left out)". The text does not say to drop X. Kept, X is named next, and the run still converges.

## Nit

- N-1 [r3-fold] SPEC L21109-21110, the co-signer page: "those this kit holds" on a page that says "your kit" elsewhere (known point 1).

---

## Check 1: create-input table

The real flags are those `--help` lists at this head. "J1" means declared
new by J1: §7 synopses and Build impact (4), (5), (10), (11) and (14).

| printed text | flags | J1-new | problem |
|---|---|---|---|
| AT4 `mr address <card strings> --network --shape --epoch --slot --index --seeds --keys … --seat-check --kits-updated --height --time --card` | real | `--kits-updated`, `--card` | `--seeds` with no value (R2C-1, deferred); a replaced seed in KIT_SEEDS (M-3) |
| AT5 `mr member … --shape --epoch 0 --slot 0 --for-spend --as policy --height --time --seeds --keys --seat-check --card` | real | `--card` | none (`--for-spend` does not refuse a seed that fills no seat, `error.rs` `SeedFillsNoSeat` doc) |
| AT53 and the co-signer page `mr verify NEW_CARD --card --network --seeds THEIR_SEEDS --keys … --seat-check` | real (`--seeds` takes several values, each split at commas, `seat.rs:259-268`) | `--card` | none since r3 I-4; M-9 |
| orders, AT3, `current`'s line: `mr verify --digest <d>` | real | none | no `<mr1>` (r1 M-1, deferred) |
| AT10 "give the parent card with `--card`" | fragment | `--card` | none |
| AT80, AT81, AT83 hot flags and source lines | `--hot-child`, `--first-hot-child`, `--seeds`, `--hot-record`, `--hot-key`, `--hot-parent-passphrase yes\|no`, `--hot-parent-fp`, `--sibling`, `--retire-child`: real in `create --help` | `--replace` | none |
| kept-hot-child warning `--retire-child <P>/<len>/<j>`, `--compromised <id>` | real | none | none |
| Q6, AT84, AT74 `--room` | real | none | no value (r2 M-9, deferred) |
| copy-or-mint `mk encode --xpub --origin-fingerprint/--privacy-preserving --origin-path --policy-id-stub` | real (`mk encode --help`) | none | none |
| third part line `ms encode --phrase -` | real (`ms encode --help`) | none | none |
| `mr procedure [<name>]` | none | verb | none |

No printed flag is neither real nor declared new by J1.

## Check 2: case table, for the rules the r3 and AT10 folds touched (U = undecided)

| rule | case | outcome |
|---|---|---|
| AT10 | addendum, no `--card`, parent-seat plates | D: AT10, lowest failing card seat, one line (L20566-20571) |
| AT10 | `--card` = the parent's successor repeating the stubs | D: passes (L20557-20559) |
| AT10 | `--card` = a room successor with new templates | D: AT10 (L20562-20565; row R5) |
| AT10 | parent given, plate fails | D: §2's stub check (L20575-20576) |
| AT10 | surplus plate; plate at no seat's path | D: not counted; §4's set-aside |
| AT10 | `--accept-stub-mismatch` | D by the literal reading (refuses); M-5 |
| AT10 | `export`, `member --for-spend` | D by the literal reading (refuses); r1 M-13's second half, deferred, still Minor |
| AT10 | a failing plate at a new seat | D; misleading text (M-6) |
| AT12 order | still-live then replaced; identical lines once | D (L20659-20662) |
| AT12 replaced | fills retired base N (uses the seat) and retired addendum A (does not) | D but wrong: names A (I-1) |
| AT12 replaced | two retired cards using the seat, unlinked to each other | U (I-1) |
| THEIR_SEEDS | one seed; two seeds; a replaced seat's holder; a `hot` kit; a helper; no mk1 plate | D (L21058-21064, L21074-21076) |
| AT3 vs the hand-out's other stderr lines | gate refusal | U, Minor (M-1) |

## Check 3: advice lens (followed literally)

- **AT10's remedy** (add `--card` with the parent): at Alice's, Carol's
  and Dan's kits, and with R5 or S as the only `--card`, it leads to exit
  0 (rows L6232 and L6233). For a failing new-seat plate it leads to §2's
  stub check (M-6). It never gives a wrong card or a wrong binding.
- **AT53 with THEIR_SEEDS:**
  - Carol (F, then H) at N given S: runnable; four lines.
  - Bob (C) at N given S: runnable.
  - Alice (B and D, no mk1 plate) at HN given HN1: runnable with
    `--keys` left out.
  - Erin (D and hot) at HN given HN1: runnable with `"<X0 ms1>"` and
    `"<X1 ms1>"`.
  - Bob or Carol at N and A given SA: runnable, but the "replaced" line
    names card A, which holds none of F's funds (**I-1**).
- **AT4** at a creator kit whose own seed the successor replaced:
  refused, remedy "drop it" (M-3).
- **AT5** with a seed that fills no seat: accepted, since
  `--for-spend` does not refuse it.

## Check 4: run what you print

- Rows that pin an exit or output the decided rules do not give:
  - L6230, L6297, L6311, L6272 and L6262 (I-2);
  - L6210 (I-3);
  - L6234, plus L6231's control (I-4).
- Rows that only pin text: r1 M-8's list and r3 M-2 and M-3, still
  deferred. The reruns at L6263 and L6313 run with unstated flags (M-7).
- The new rows L6232, L6233 and L6245 run every command they pin, with a
  concrete fixture.

## Check 5: deferred minors in text touched by `726c628e..HEAD`

| item | touched by | re-grade |
|---|---|---|
| r1 M-13, second half (AT10 in `export` and `member --for-spend`) | AT10 clause | Minor: the literal reading refuses, and the remedy `--card` works |
| r2 M-10 (AT12 "your seed" for a plate) | AT12 order sentence | Minor (I-1 is a separate defect: which card is named) |
| r3 M-3 (helper AT53 row) | AT53 helper clause | Minor |
| r3 M-5 (card-order row) | AT12 | Minor |
| r3 N-1; Q1R N-1 to N-3 | fixtures; AT10 row | Nit, or done |
| r1 M-1, r2 N-2, R2C-1, R2C-2 | not touched | stay deferred |

None is now C or I.

## Check 6: external facts

- **BIP-32 / BIP-44 paths** `(32·r + i)'` on coin type 1 for testnet:
  - 34' is r 1, i 2;
  - 32' and 33' are round 1, seats 0 and 1;
  - 96' to 128' takes round 3 to round 4, seat 0;
  - all correct.
- **Link widths:** 64 + 64 = 128 bits and 64 + 8 + 5 = 77 bits, as
  stated.
- **Core `importdescriptors`:** `active` defaults to false, and
  `getnewaddress` and `getrawchangeaddress` draw only from active
  descriptors. Unchanged, and correct.
- **BIP-39 letter ranges:** unchanged since r3's recomputation.
- No new codex32, BIP-85 or BIP-388 claim.

## Design concern (ungraded)

The not-linked rule names the positional card even when it is the
user's own first card (`verify N --card X` tells the user to "ask the
sender" about N). I-3 pins the rule as it stands. Naming the first
unlinked `--card` when the positional card names nothing would read
better.

0 / 4 / 10 / 1
