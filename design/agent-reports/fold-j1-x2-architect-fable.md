# Fold J1, the X-2 question: architect decision (Fable)

Branch `spec/fold-j1`, head `6b20b44d`, read-only but for this file. Nothing is
committed.

Inputs: `fold-j1-spec-r3.md` (I-2), `fold-j1-r3-fold.md`,
`fold-j1-r4-i1-consensus-text.md`, `fold-j1-at11-architect-{opus,fable}.md`,
`fold-j1-at11-consensus-text.md`, `fold-j1-at11-consensus-ratify.md`,
`fold-j1-at11-consensus-closeout.md`, the close-out's scratch
`/scratch/code/shibboleth/scratch-at11-closeout/` (SPEC, TRACE, FOLLOWUPS as it
holds them; line numbers "closeout L…" are its), and at head
`crates/mr-codec/src/{seating,kits,error}.rs`, `crates/mr-cli/src/{verify,seat,
member,address,export}.rs`, `crates/mr-cli/tests/{jf7_importants,m11_golden}.rs`
and the snapshot `cli_tests__m11_golden__address_oh.snap`.

My gate is `/scratch/code/shibboleth/scratch-x2-fable/`: `design.r4i1/` is head
plus the r4 I-1 consensus (byte-equal to `scratch-r4i1-consensus/design/`),
`design/` is that plus `apply_x2_c.py`, diffs `x2c-<file>.diff` (against
`design.r4i1/`) and `total-x2c-<file>.diff` (against head). Line numbers
"scratch L…" below are `design/`'s.

## 1. The pick: (c)

**On an addendum, a parent seat that no shape of the addendum uses is neither
required nor checked, in every verb. A given input for it is seated (a plate or
record by its path; a seed by the chain's fingerprint where a card given declares
one in a shape that uses the seat, else by letter), reported, and never
confirmed, failed, tied or refused for want of a check; it is refused only on a
contradiction another input or a card given can show (the chain fingerprint, a
plate or record at the seat, the parent's `--seat-check` values).**

This reverses r3 I-2's TRACE-only fix and takes the alternative that review r3
itself offered ("add to *Seating in a chain run* … on an addendum, a parent seat
no shape of the card uses is not checked for a key in `verify`, `member` or
`address`"), extended to confirmation and ties. The owner decides.

### Why neither (a) nor (b) ends the cascade

The cascade has one root. r1 I-6 (*Its seat checks*) and canonical rule 11 scope
an addendum's own checks to the seats its shapes use: no Fingerprints entry and no
seat-check value exists for an unused parent seat. r3 I-2 kept the requirement
that every card seat be filled. So every verb demands, at those seats, an input
that nothing on the addendum can check, and each consensus step since has
invented a per-verb way to check it (the AT11 fingerprint-borrowing rule, E-3's
record, E-2's narrowing) or found the next verb where the unchecked input is
refused (X-2). The next step is already visible, and it is worse than X-2:

- **O-1 is not a gap; it is a refusal, and it is the creator's.** In every verb
  `retie` (`seating.rs:1590-1616`) makes a plate-filled seat the card does not key
  **untied**, "whatever fingerprint it declares there". `member` and `address`
  refuse an untied seat without `--for-spend`, `--accept-unconfirmed-seeds` not
  lifting it (SPEC closeout L27042-27046; `seat.rs:911-949` `untied_refusal`).
  No value can tie an addendum's unused parent seat (not a seat of its check), and
  a parent value is checked "as a one-card run of that card checks it" (closeout
  L20760-20766), at the parent. So Alice's AT4 at A, run as printed
  (`fj1_add_at4_runs`: C's @1 and F's @2 plates of N), is refused at @1 and @2
  with a remedy no kit can satisfy ("give the `--seat-check` value your kit notes
  give for set <idA>, seat @1": none exists), and so is her AT4 at AP. Leaving the
  plates out is "seat @1, letter C: no seed and no plate given". **Under the
  texts as they stand, the creator cannot take an address from any addendum that
  leaves a parent seat unused**, unless she holds that seat's seed, which the
  creator by design does not. Row `fj1_add_at4_runs` pins exit 0 against this.
  Machine-checked at head: `jf7_i_1_other_family_plate_with_card_fingerprint_is_untied`
  (`jf7_importants.rs:276-298`) runs `address` on a fingerprinted card with plates
  alone and pins exit 1 with `untied_refusal`; `cargo nextest run --locked -p
  mr-cli -E 'test(/…is_untied$/)'`: PASS, 1 passed (`scratch-x2-fable/untied-test.txt`).
- (a) adds a record placeholder to AT4 on a no-TLV addendum. It fixes Carol's
  seed at AP's @2 and nothing else: Alice's and Carol's plates at @1 (and @2) stay
  untied in `address` on A and AP, so AT4 still fails as printed; the next round
  rules O-1.
- (b) exempts `member`/`address` from confirming a seed at an unused seat. To end
  the cascade it must also exempt them from the untied refusal (O-1), after which
  the input the empty-seat check still demands is pure ceremony: any plate at the
  path or any seed of the letter passes, unchecked. `verify` would still fail the
  same seed as "not confirmed" (E-2 and the bullet's else branch), so the two
  hand-out verbs and `verify` would hold two seating models of one card. The
  per-seat report for such a seat is undecided under (a) and (b) too: today's
  untied line embeds `sc:<x>`, and an unused seat has no seat check (*Its seat
  checks*), so an implementer must invent a line either way.
- (c) removes the root. Nothing is required at the seat, so nothing needs a
  confirmer, a tie or a placeholder, in any verb; the texts that borrowed the
  parent's fingerprint and the parent's plates stay useful as *refusals of a
  contradiction* and as the way the parent's used seats are filled. The walk
  (§4) shows every printed command of every holder passing at a kit exactly as
  `create` makes it, with no new placeholder. Beyond the bullet, (c) costs three
  one-line pointers, one new printed line (the per-seat form), one fixture (F′)
  and three rows.

### "A given input for it is …": decided

| input at an unused parent seat | seated how | checked how | reported |
|---|---|---|---|
| mk1 plate | by its origin path, as on any card | stub check and AT10 unchanged (a parent plate without the parent card meets AT10, used seat or not); never untied | per-seat "seat @<i>: in no shape of this card: not checked"; AT11 "sits in no shape of this card"; AT12 on the cards it fills |
| device record (`verify`) | by path | a seed of the seat's letter must agree with it (§5c (a)); never untied | the same |
| seed, addendum with the TLV, a card given uses the seat with an entry | by that card's fingerprint (the first card given, in order; equal on any chain `mr` made) | §5c (b), (e), `00000000` and their refusals unchanged: a wrong seed or passphrase is refused with the "no given seed has its fingerprint" tail | the same |
| seed, otherwise (the addendum alone, or no TLV) | by letter, as §5c (c) | nothing on the addendum; a plate or record at the seat (§5c (a)); the parent's `--seat-check` values, whose wallet half hashes the key (the chain rule) | the same; never "unconfirmed" or "not confirmed" |
| nothing | not required | the empty-seat check and `export`'s missing-seat test cover the seats the shapes use | no per-seat line, no AT11 line |

`member --for-spend` already behaves so (`filled_shape_descriptor`,
`seating.rs:1407-1440`, over the shape's seats; row
`fj1_add_seat_check_wallet_half`'s `--for-spend` run with two keys, exit 0).

## 2. Reach table (verb × addendum type)

A = addendum with the Fingerprints TLV (A, A2, AX, AH); AP = without it.
"Unchanged" means (c) changes neither text nor outcome there.

| verb | A, positional | AP, positional | an addendum given as `--card` |
|---|---|---|---|
| `verify` | empty-seat check over used seats; unused seat: seated by the chain fingerprint when a card given uses it, wrong seed refused; never "not confirmed"; plate there never untied, no "only filled" naming it; per-seat line "in no shape of this card: not checked"; AT11 "sits in no shape" | the same, seed by letter; the parent's values catch a wrong seed (row) | AT12 lines unchanged (r4 I-1: no line for a card whose shapes do not use the seat); "fills" as AT12's clause says, so an input that fills only such a seat of a `--card` is neither refused nor named (*Seating in a chain run*) |
| `member` hand-out | as `verify`, and no untied refusal at the seat; per-seat line as above | the same | not positional: unchanged |
| `member --for-spend` (incl. `--as policy`) | unchanged (shape's seats alone) | unchanged | unchanged |
| `address` | as `member` hand-out; `address` prints no per-seat report (`address.rs`, snapshot `address_oh`) | the same | unchanged |
| `export` | missing-seat test over the shapes' seats; a shape derives from the seats it uses (md-codec derives when every `@N` of the shape has an xpub) | the same | unchanged |
| `current`, `decode`, `child --check` | no seating: unchanged | unchanged | unchanged |
| `create --addendum-to` | unchanged (*Keys on a chain run*: keys for the seats its shapes use) | unchanged | n/a |
| kit sheets, AT4, AT5, AT53 | unchanged text; a parent plate at an unused seat is seated and not checked | the same | n/a |
| kit check line (§5c, co-signer and open heir) | not printed (A has the TLV, `kits.rs:2600`) | names the parent and the parent's plates (E-3's command, kept); the record where today's rule prints it, no unused-seat clause | n/a |
| `--seat-check` values | E-2 kept: a value confirms only a seat of the card it names whose key its wallet half hashes; nothing at an unused seat needs one | the same | a parent value is checked at the parent, as today |

## 3. The walk

Fixtures as TRACE's preamble (scratch TRACE L6094-6176): N (seats B, C, F; shape 0
`multi(2,@0,@1,@2)`, shape 1 `or_d(pk(@0),…)`), A = addendum of N with one shape
`multi(2,@0,@3)` (unused @1, @2), AX = addendum of N with `multi(2,@1,@2)`
(unused @0), NP = N without fingerprints, AP = A on NP. Kits: a kit holds the
seeds its role lists, every other seat's mk1 plate (the parent's from the
parent's kit, the new seat's from the addendum's sheet), and the values its notes
give: for the addendum, one per seat the check counts that the kit holds no seed
for (*Its seat checks*; closeout L16948); for the parent, its own. "Now" is the
close-out's text set; "(c)" is this pick.

| holder, card | printed command, run as printed | now | (c) |
|---|---|---|---|
| Alice (creator:B), A | **AT4** `address A --seeds B --keys C-plate F-plate G-plate <A @3 value, N @1 @2 values> --kits-updated <dA> --card N` (`fj1_add_at4_runs`) | **refused**: @1 and @2 untied (O-1); without the plates, "no seed and no plate given" | exit 0: @0 by A's fingerprint, @3 tied by her A value, @1 and @2 seated and not checked |
| Alice, A | **AT5** `member A --for-spend --as policy --seeds B --keys … --card N` (`fj1_add_at5_runs`) | exit 0 | exit 0, unchanged |
| Alice, A | **AT53** at her N kit `verify A --card N --seeds B --keys C-plate F-plate G-plate <N values>` | exit 0 (@1, @2 plates untied: "passed, but seats … are only filled", which `verify` allows) | exit 0, "verify: passed, but seat @3 is only filled" (no A value yet in her N notes); @1, @2 not named |
| Alice, AP | **AT4** `address AP --seeds B --keys C F G plates <AP @3, NP @1 @2 values> --card NP` | **refused** (O-1 at @1, @2) | exit 0: @0 confirmed by her AP @3 value (E-2: a seat of the check); @3 tied; @1, @2 not checked; NP values match at NP |
| Alice, AX | **AT4** `address AX --seeds B --keys C-plate F-plate <AX @1 @2 values, N values> --card N` | exit 0 if B fills @0 by N's fingerprint and the values tie @1, @2 (the agreed AT11 rule) | exit 0, the same; @0 seated by N's fingerprint, not checked |
| Carol (cosigner:F), A | **AT53 / order command** `verify A --card N --seeds F --keys B-plate C-plate G-plate <values>` (`fj1_add_order_commands_run`, `fj1_at11_unused_parent_seat_seed`) | exit 0 (F confirmed by N's fingerprint) | exit 0; F seated by N's fingerprint, "seat @2: in no shape of this card: not checked", AT11 and AT12 lines as pinned |
| Carol, A | **AT4** (if she takes an address) `address A --seeds F --keys B C G plates <values> --card N` | **refused** (@1 untied) | exit 0: @0 and @3 tied by her A values; @1, @2 not checked |
| Carol, AP | **check line** (E-3) `verify AP --card NP --seeds F --keys B C G plates <AP and NP values>` | exit 0 only with the record (E-2/E-3); without it "seat @2 is not confirmed" | exit 0 without a record; a wrong F′ is refused by her NP value ("a wrong seed or passphrase there"); @2 "still live on card <dNP>, in shape 0" (AT12) |
| Carol, AP | **AT4** (X-2) `address AP --seeds F --keys B C G plates <values> --kits-updated <dAP> --card NP` | **refused**: "seat @2 is unconfirmed" (X-2), and @1 untied (O-1) | exit 0, the address Alice's run prints |
| Carol, AX | her seat @2 is used by AX: today's rules | unchanged | unchanged |
| Dan (cosigner:G), A | **AT5** `member A --for-spend --as policy --seeds G --keys <@0, @1, @2 plates> <values> --card N` | exit 0 | exit 0, unchanged |
| Dan, AP | **check line** `verify AP --card NP --seeds G --keys <NP's @0, @1, @2 plates> <AP @0 value, NP's> ` | exit 0 (his @3 is used; G confirmed by his AP @0 value, E-2) | exit 0; @1, @2 not checked |
| Bob (open heir:C), A | **AT53** `verify A --card N --seeds C --keys B-plate F-plate G-plate <values>` | exit 0 (C by N's fingerprint) | exit 0; "seat @1: in no shape of this card: not checked"; AT12 "seat @1 (letter C): still live on card <dN>, in shapes 0 and 1" |
| Bob, AP | **check line** `verify AP --card NP --seeds C --keys B F G plates <AP @0 @3 values, NP @0 @2 values>` | needs the record (E-3) | exit 0; a wrong C′ refused by his NP values |
| every holder, A or AP | one-card `verify --digest <d>` | exit 0 | unchanged |
| the implicit one-card runs (`verify A --keys …` without N, rows `fj1_stub_*`) | AT10 at the lowest failing used or unused seat | unchanged | unchanged: the stub check and AT10 are not scoped |

Under (c) every printed command passes at a kit exactly as `create` makes it, and
no new placeholder is printed. The cascade's remaining consequences (X-2, O-1) are
closed by the one rule, and no verb is left demanding an input the addendum
cannot check; so no further step can arise from this root.

## 4. Funds-safety grades

The question: can an option let a wrong seed, a wrong passphrase or a wrong card
pass silently, or derive a wrong address?

**A wrong address: impossible under all three.** An unused parent seat's key
enters no descriptor of the addendum: `address` and `member` derive each shape
from the seats that shape uses (md-codec derives only when every `@N` of the
shape carries an xpub, §5c; `filled_shape_descriptor` over the shape's seats),
and *Its seat checks* already keeps the seat out of the wallet half. The row
pins Alice's and Carol's AT4 at AP printing one address.

**A wrong card: unchanged under all three.** The chain checks, the link lines and
AT10 are untouched by every option.

**A wrong seed or passphrase at an unused seat:**

| option | with the parent given (every printed command) | the addendum alone (no printed command) | grade |
|---|---|---|---|
| (a) | A: refused by the borrowed fingerprint. AP: refused by E-3's record in the check line, and by (a)'s record in AT4; without the record, "not confirmed" (a correct seed fails too). O-1 then refuses every AT4 anyway | A: "not confirmed" unless a record is given; with one, agreement checked | no silent pass, but the creator's AT4 cannot pass (O-1): an unmet guarantee, not a wrong result |
| (b) | `address`/`member`: a wrong seed passes silently at the exempt seat (no refusal, no line); `verify` as (a) | `verify` as (a); `address` silent | no wrong address; a silent pass in the hand-out verbs with nothing printed about it; the empty-seat check still demands the unchecked input |
| (c) | A: refused by the chain fingerprint (the AT11 rule kept as a refusal). AP: refused by the parent's `--seat-check` values when the kit gives them (every kit since journeys r7; row), since their wallet half hashes the seed's key at the parent; the check line prints no record and still catches F′. In every verb, the seat's line says "not checked" | seated by letter, exit 0, "seat @<i>: in no shape of this card: not checked" and AT11's "sits in no shape of this card": the run says in words that it checked nothing; `verify N --seeds <that seed>` is the check and refuses it | no wrong address; no refusal of a correct input; a wrong input is refused wherever any card given can tell, and where none can, the output says so (never "confirmed", never silent) |

(c) is the only option under which every correct printed command passes and every
wrong seed that any card given can detect is refused; its one deliberate "pass"
(the addendum alone, which cannot tell) is labelled on the line, so it is a
default, not a silence. (c) also keeps E-2, so no value ever "confirms" a seat
whose key it does not hash: the false PASS the ratify's I-1 found stays closed.

## 5. What (c) removes, keeps and changes

| agreed text | disposition |
|---|---|
| r4 I-1 consensus (AT12's replaced lines, *Seating in a chain run*, (33), rows `fj1_at12_replaced_*`) | **kept** verbatim: the base of my scratch |
| AT11 consensus §1a (the bullet) | **replaced** by (c)'s bullet: keeps the fingerprint-source rule and its refusals, the "first card given" order, the `00000000` clause, the else branch's fill by letter, §5c (a) agreement, AT11's "sits in no shape"; **removes** "seated, confirmed and refused", "is confirmed by it", "`verify` fails it with §7's 'not confirmed'", "`member` and `address` treat it as any unconfirmed seed-filled seat", "filled for the 'no seed and no plate given' check, which covers every card seat (review r3 I-2)"; **adds** the no-requirement and no-check rules, the per-seat line, the parent-values sentence |
| §1b AT11 pointer, §1c AT12 fill clause | **kept** verbatim |
| §1d Build impact (34), §1e FOLLOWUPS (34) | **replaced** |
| §1f row `fj1_at11_unused_parent_seat_seed` | **replaced**: runs 1 and 2 keep their pins; run 1 without seeds becomes exit 0; run 3 (AX alone) becomes exit 0 with the two lines, plus the B′ control and the B′-plus-record refusal |
| E-1 (the bullet's value parenthetical) | **moot**: the bullet says no value names, ties or confirms the seat |
| E-2 (§7 `--seat-check`) | **kept** verbatim |
| E-3 (the kit check line) | **changed**: the command, PARENT_CARD's and THEIR_KIT_MK1_PLATES's glosses kept; the "printed also where any of the holder's own seats is one no shape of the addendum uses" clause removed; the last sentence rewritten (a used parent seat without its plate is "no seed and no plate given"; the parent's values check the holder's unused seat) |
| (35), FOLLOWUPS (35) | **changed** to match |
| X-1 | **moot** (its clause is removed) |
| row `fj1_kit_addendum_check_line_names_parent` | **replaced**: Carol's and Dan's lines are the same form (no record: today's rule, her notes give values); the record-left-out run becomes the F′ run; the AT10 and empty-seat runs kept, the latter pinning that @1 is not "missing too" |
| rows citing review r3 I-2 (`fj1_stub_plate_passes_across_chain`, `fj1_stub_at10_then_runs`, `fj1_gate_missing_refused`, `fj1_gate_wrong_value_refused`, `fj1_add_seat_check_wallet_half`) | **commands unchanged**, the "(a key for every card seat of A, review r3 I-2)" parenthetical replaced (the extra plates are seated and not checked); no pin changes |
| rows `fj1_verify_at11_addendum_parent_seats`, `fj1_add_at4_runs`, `fj1_add_order_commands_run`, `fj1_at12_seat_lines_card_order`, `fj1_kit_at53_runs`, `fj1_add_at5_*`, `fj1_add_seat_check_wallet_half` (pins) | **unchanged**, and now derivable (`fj1_add_at4_runs`'s exit 0 was not, O-1) |
| new | fixture F′; row `fj1_add_unused_parent_seat_not_required`; pointers in §5c (`member`/`address` with `--seeds`), §7 `verify` (the empty-seat sentence and "Every seed-supplied seat must be confirmed"), §7 `member`/`address` |
| the r3 I-2 ruling | reversed, on the owner's decision; the r3 fold's TRACE changes stay harmless (every extra key is seated and not checked) |

The AT11 consensus §3 erratum stands (under option C of that must-decide the rows
would have failed), and is moot under (c) for the same reason the empty-seat
check no longer reaches those seats.

## 6. The exact texts

Applied by `scratch-x2-fable/apply_x2_c.py` on `design.r4i1/`, every replacement
asserted to match once; the byte-exact result is `x2c-<file>.diff`. Reproduced
here in full.

### 6a. SPEC §5d, the addendum bullet (scratch L19993-20046), inserted after *Its seat checks*

```
- **Its unused parent seats** (review r3 I-2's alternative, taken by the
  owner on the X-2 question, 2026-10-13; review r4 I-1, the AT11
  must-decide). A parent seat that no shape of the addendum uses
  repeats the parent's letter and round on the addendum but has no
  Fingerprints entry there, since each shape writes the entries of the
  seats it uses (§3 canonical rule 11), and its key reaches no address
  and no policy of the addendum. In every verb, such a seat is neither
  required nor checked on the addendum: the "no seed and no plate
  given" check and `export`'s missing-seat test cover, on an addendum,
  the seats its shapes use (as `member --for-spend` already fills the
  shape's seats alone, §7 `member`); a seed that fills it is never
  "unconfirmed" or "not confirmed" (§7 `verify`, `member`, `address`,
  and `--accept-unconfirmed-seeds` is not needed for it); a plate or
  record that fills it is never an untied seat (§5c: no "only filled"
  ending and no untied refusal names it); and no `--seat-check` value
  names, ties or confirms it (*Its seat checks*, above; §7
  `--seat-check`). An input given for it is seated as on any card, by
  its origin path for a plate or record, and for a seed as follows. On
  an addendum with the Fingerprints TLV, the seat takes the master
  fingerprint declared for seat @<i> by the first card given, in the
  order given (the positional card first, then each `--card` in
  order), whose seat @<i> has the same letter and is used by a shape of
  that card that carries a Fingerprints entry for it (the parent, a
  successor that kept the seat, or another addendum that uses it); on a
  chain `mr` made every such card declares the same fingerprint, since
  a letter names one seed within a chain (*Fresh letters*, AT15) and
  chain check 6 makes the live chain's entries equal, so "first" only
  fixes the choice on a chain that breaks this; the given seed of its
  letter with that fingerprint fills the seat, and §5c (b) and (e),
  `00000000` and their refusals apply unchanged, <card fp> in the tail
  of "seat @<i>, letter <L>: no given seed has its fingerprint" being
  that fingerprint: a wrong seed or passphrase is refused wherever a
  card given can tell, never seated in silence. When no card given has
  such a seat (the addendum alone, or with cards none of which gives
  seat @<i> that letter in a shape that uses it), or the addendum has
  no Fingerprints TLV, the given seed of its letter fills it as §5c (c)
  fills a lettered seat on a card without the TLV (two given seeds of
  its letter: as (c) says), and nothing on the addendum checks it; a
  seed of its letter must still agree with a plate or record given for
  the seat (§5c (a)), and a wrong seed given with the parent's
  `--seat-check` values is refused by them, since the parent's wallet
  half hashes its key there (*`--seat-check` in a chain run*, below).
  The per-seat report of every verb that prints one reads, for such a
  seat an input fills, "seat @<i>: in no shape of this card: not
  checked" in place of its confirmed, unconfirmed, filled or tied line,
  and has no line for one nothing fills; AT11 reports a filled one
  "sits in no shape of this card" (below), and AT12 reports what the
  input fills on the other cards given. The stub check and AT10 are
  unchanged: a parent seat's plate given without the parent card meets
  AT10 whether or not a shape of the addendum uses the seat. `create`
  and the kits are unchanged: `create --addendum-to` takes keys for
  the seats its shapes use (*Keys on a chain run*), and AT4, AT5 and
  AT53 give every mk1 plate the kit holds, a plate at such a seat being
  seated and not checked.
```

The fold replaces "taken by the owner on the X-2 question, 2026-10-13" with the
owner's ruling as given (here and in (34) and FOLLOWUPS (34)).

### 6b. AT11 pointer and AT12 fill clause

Verbatim the AT11 consensus text's §1b and §1c (scratch L20733-20735 and
L20748-20751).

### 6c. §7 `--seat-check` (E-2)

Verbatim the AT11 ratify's E-2 (scratch L23097-23103).

### 6d. *Kit notes and pages*, first bullet, after "carries AT1 or AT2 and AT54 only." (scratch L21186-21202)

```
  On an addendum, today's check line (§5c) names the parent too, and
  reads "your check: `mr verify MR1_CARD --card PARENT_CARD --network
  <net> --seeds "THEIR_OWN_SEED" --keys THEIR_KIT_MK1_PLATES
  "THEIR_DEVICE_RECORD" THEIR_KIT_SEAT_CHECKS`, MR1_CARD being this
  card's strings, PARENT_CARD the parent card's strings (one quoted
  value; a chunked card's strings together), THEIR_OWN_SEED your seed's
  words or its ms1 plate, THEIR_KIT_MK1_PLATES this kit's mk1 plates of
  this card and of its parent (one quoted value each), THEIR_DEVICE_RECORD
  your signer's record and THEIR_KIT_SEAT_CHECKS the `--seat-check`
  arguments this kit's notes give, each with its flag"; ` "THEIR_DEVICE_RECORD"`
  and `, THEIR_DEVICE_RECORD your signer's record` are printed where
  today's rule prints them. Without the parent, a parent seat's plate
  meets AT10, and without the plate of a parent seat its shapes use,
  that seat is "no seed and no plate given"; a holder whose own seat is
  one no shape of the addendum uses is checked there by the parent's
  values, which hash that seat's key, and by nothing on the addendum
  (*Its unused parent seats*; review r4 I-1, Fable architect N-2).
```

### 6e. Three pointers

§5c, `member` and `address` with `--seeds` (scratch L16915-16917): "and every
seed-supplied seat confirmed as above" gains "(on an addendum, a parent seat no
shape of it uses is neither required nor confirmed, §5d *Its unused parent
seats*)". §7 `verify` (scratch L26398-26400): "fails only on a seat with none of
these (" gains "on an addendum, only on a seat its shapes use, §5d *Its unused
parent seats*; " before the quoted text; and (L26437-26438) "**Every
seed-supplied seat must be confirmed**" gains "(on an addendum, every seat its
shapes use, §5d *Its unused parent seats*)". §7 `member`/`address` (scratch
L27067-27069): "supplied by a seed or a plate" gains "(on an addendum, every seat
its shapes use, §5d *Its unused parent seats*)". The quotes of rows
`m11_member_all_seats_supplied`, `jf_member_wrong_seed_refused` and
`jf_address_wrong_seed_refused` are preserved (gate: 0 new).

### 6f. Build impact (34) and (35) (scratch L9833-9861), replacing "> `fj1_at12_replaced_none_when_no_card_uses_the_seat`. (19), (20) and"

```
> `fj1_at12_replaced_none_when_no_card_uses_the_seat`;
> (34) an addendum's unused parent seats, neither required nor checked
> in any verb (review r3 I-2's alternative, owner 2026-10-13 on the X-2
> question; review r4 I-1, the AT11 must-decide): the "no seed and no
> plate given" check (mr-codec `seating.rs` `missing`, mr-cli `seat.rs`)
> and `export`'s missing-seat test (`export.rs`, `Enumerated::missing`)
> over the seats the addendum's shapes use; no "unconfirmed" or "not
> confirmed" at such a seat (`seat.rs` `unconfirmed_seed_seats`,
> `verify.rs`, `seating.rs` `SeatsUnconfirmed`) and no untied seat there
> (`seating.rs` `retie`, `verify.rs` `closing_line`, `seat.rs`
> `untied_refusal`); the per-seat line "seat @<i>: in no shape of this
> card: not checked" (`seating.rs` `confirmation_report`); a seed's fill
> of such a seat, on an addendum with the Fingerprints TLV by the
> fingerprint the first card given declares for it in a shape that uses
> it, with §5c's wrong-seed refusal, else by letter, §5c (a)'s agreement
> with a plate or record unchanged; AT11's and AT12's pointers to the
> rule (mr-codec `seating.rs`, mr-cli `verify`, `member`, `address`,
> `export`); rows `fj1_at11_unused_parent_seat_seed`,
> `fj1_add_unused_parent_seat_not_required`;
> (35) an addendum's kit check line (§5c) names the parent: "your check:
> `mr verify MR1_CARD --card PARENT_CARD --network <net> --seeds
> "THEIR_OWN_SEED" --keys THEIR_KIT_MK1_PLATES "THEIR_DEVICE_RECORD"
> THEIR_KIT_SEAT_CHECKS`", with PARENT_CARD's gloss and
> THEIR_KIT_MK1_PLATES glossed as this kit's mk1 plates of this card and
> of its parent, "THEIR_DEVICE_RECORD" printed where today's rule prints
> it; and a `--seat-check` value confirming only a seat of the card it
> names whose key its wallet half hashes, never an addendum's unused
> parent seat (§7 `--seat-check`; review r4 I-1, Fable architect N-2;
> mr-codec `kits.rs`, `seating.rs` `confirm_seeds_by_values`); row
> `fj1_kit_addendum_check_line_names_parent`. (19), (20) and
```

### 6g. FOLLOWUPS `mr-fold-j1-build`

Surfaced line: after "(33) by the review r4 I-1 fold,
`design/agent-reports/fold-j1-r4-i1-fold.md`" add "; (34) and (35) by the X-2
fold, `design/agent-reports/fold-j1-x2-fold.md`" (the controller fills in the
name). After the (33) line, the (34) and (35) lines as `apply_x2_c.py` writes
them (the Build impact texts, one line each, ending `: \`owed-to-build\``).

### 6h. TRACE

Fixture, after B′ (scratch TRACE L6141-6143): "**F′** is
`root_fixtures::own_seed('F', 5, "")`, a seed of letter F that is not F, standing
for F given without its passphrase (the X-2 question)." No `create` changes, so
nothing joins r4 I-2's `--hot-cold-seed` list.

The five parentheticals: "(a key for every card seat of A, review r3 I-2)" becomes
"(N's @1 and @2 plates at seats no shape of A uses: seated and not checked, *Its
unused parent seats*)" in `fj1_stub_plate_passes_across_chain`,
`fj1_stub_at10_then_runs` and `fj1_gate_missing_refused`, and "(… are seated and
not checked, …)" in `fj1_add_seat_check_wallet_half`; "(a first card given a
wrong value; review r3 I-2)" becomes "(a first card given a wrong value)" in
`fj1_gate_wrong_value_refused`. No command and no pin changes.

Rows (scratch TRACE L6240, L6241, L6351), verbatim:

```
| §5d | L20021 | "the given seed of its letter with that fingerprint fills the seat" | (review r4 I-1, the AT11 must-decide; the X-2 question, option (c)) Carol at her N kit when A reaches her (`fj1_add_order_commands_run`'s second run: THEIR_SEEDS her seed F; her kit holds no plate for seat @2, review r3 I-4; G-plate came with A): `mr verify A --network testnet --card N --seeds "<F words>" --keys B-plate C-plate G-plate`: exit 0; of the stdout lines containing "): sits in", exactly these, in this order: "seat @0 (letter B): sits in shape 0", "seat @1 (letter C): sits in no shape of this card", "seat @2 (letter F): sits in no shape of this card", "seat @3 (letter G): sits in shape 0" (seed F fills A's @2 with the fingerprint N declares for its seat @2, which N's shape 0 uses); of the stdout lines beginning "seat @1: " or "seat @2: ", exactly "seat @1: in no shape of this card: not checked" and "seat @2: in no shape of this card: not checked" (the per-seat report of a seat no shape of A uses, whatever fills it); the stdout line beginning "verify: passed" contains neither "@1" nor "@2" (no untied seat there; @0 and @3 are only filled, since the run gives no value); the same run with `--seeds "<F words>"` left out: exit 0, stderr holds no "no seed and no plate given", and no stdout line begins "seat @2: " (nothing fills A's @2, no shape of A uses it, and nothing is required there). Alice at AX, whose shape does not use seat @0 (letter B), with B given without its passphrase: `mr verify AX --network testnet --card N --seeds "<B′ words>" --keys C-plate F-plate`: exit 1, stderr holds a line beginning "mr: seat @0, letter B: no given seed has its fingerprint; seed 1 has this letter but fp <B′'s fp>, not the card's <B's fp>: a wrong seed or a wrong passphrase?" (AX's @0 takes N's @0 fingerprint: a wrong seed is refused where a card given can tell); with "<B words>" in place of "<B′ words>": exit 0, and stdout holds "seat @0 (letter B): sits in no shape of this card" and "seat @0: in no shape of this card: not checked". With no card given that uses @0: `mr verify AX --network testnet --seeds "<B words>" "<C words>" "<F words>"`: exit 0, stdout holds those same two @0 lines, and stderr holds no "not confirmed" (seed B fills AX's @0 by letter and nothing on AX checks it; AX's own fingerprints confirm C and F); with "<B′ words>" in place of "<B words>": exit 0 and the same two lines (nothing on AX can tell: the check is `mr verify N --network testnet --seeds "<B′ words>"`, runnable today, exit 1 with the "no given seed has its fingerprint" refusal); with `--keys "<B0r0>"` added to the run with "<B words>": exit 0 and the same two lines (the record fills @0 by its path and seed B agrees, §5c (a)); with `--keys "<B0r0>"` added to the run with "<B′ words>": exit 1, stderr holds "seed 1 and record 1 give different keys: a wrong record, a wrong seed or a wrong passphrase" (§5c (a): a seed of the seat's letter must agree with the record that fills it, on a seat no shape uses as on any other) | O | FJ1 | fj1_at11_unused_parent_seat_seed | |
| §5d | L20006 | "a plate or record that fills it is never an untied seat" | (run what you print; the X-2 question, option (c): X-2 and O-1) Alice's AT4 at A as `fj1_add_at4_runs` runs it (C's @1 and F's @2 plates of N at seats no shape of A uses, her A and N values): exit 0 (pinned there), and no line contains "nothing on this card ties" (no untied seat at @1 or @2: A's check has no value for them, *Its seat checks*, and none is needed; `address` prints no per-seat report); the same with `--keys <G's @3 plate>` alone: exit 0, the same address (nothing is required at @1 and @2). Carol's AT4 at AP (her kit: seed F, NP's @0 and @1 plates, AP's @3 plate, her AP and NP values): `mr address <AP's strings> --network testnet --epoch 0 --slot 0 --index 0 --seeds "<F words>" --keys <B's @0 and C's @1 plates of NP> <G's @3 plate of AP> <her AP and NP values, each with its flag> --kits-updated <dAP> --height H --time T --card <NP's strings>`: exit 0, one receive address, equal to the one Alice's AT4 at AP prints (the same flags with `--seeds "<B words>" --keys <C's @1 and F's @2 plates of NP> <G's @3 plate of AP> <her AP and NP values>`: exit 0): @2 is in no shape of AP, so seat @2's input enters no address, and AP's @0 and @3 values tie B's and G's plates (Carol) or confirm seed B and tie G's plate (Alice). `member` in its hand-out form, Alice at A: `mr member <A's strings> --network testnet --epoch 0 --slot 0 --seeds "<B words>" --keys <C's @1 plate> <F's @2 plate> <G's @3 plate> <her A and N values, each with its flag> --kits-updated <dA> --height H --time T --card <N's strings>`: exit 0, stdout holds "seat @1: in no shape of this card: not checked" and no line contains "nothing on this card ties"; the same with `--keys <G's @3 plate>` alone: exit 0, the same descriptor | O | FJ1 | fj1_add_unused_parent_seat_not_required | |
| §5d | L21186 | "On an addendum, today's check line (§5c) names the parent too" | (run what you print; review r4 I-1, Fable architect N-2; the X-2 question, option (c)) AP's kit sheets: Carol's (cosigner:F; seat @2 is in no shape of AP; her AP notes give values for @0 and @3, the seats AP's check counts and her kit holds no seed for, so today's rule prints no record) notes hold exactly one line beginning "your check: `mr verify", and it is exactly "your check: `mr verify MR1_CARD --card PARENT_CARD --network testnet --seeds "THEIR_OWN_SEED" --keys THEIR_KIT_MK1_PLATES THEIR_KIT_SEAT_CHECKS`, MR1_CARD being this card's strings, PARENT_CARD the parent card's strings (one quoted value; a chunked card's strings together), THEIR_OWN_SEED your seed's words or its ms1 plate, THEIR_KIT_MK1_PLATES this kit's mk1 plates of this card and of its parent (one quoted value each) and THEIR_KIT_SEAT_CHECKS the `--seat-check` arguments this kit's notes give, each with its flag"; Dan's (cosigner:G; @3 is in AP's shape; his AP notes give a value for @0) is the same line. Carol's line run at her kit, filled in (THEIR_KIT_MK1_PLATES B's @0 and C's @1 plates of NP, from her NP kit, and G's @3 plate of AP, from this sheet; THEIR_KIT_SEAT_CHECKS the values her AP and NP notes give, each naming its card's set id): `mr verify <AP's strings> --card <NP's strings> --network testnet --seeds "<F words>" --keys <B's @0 and C's @1 plates of NP> <G's @3 plate of AP> <her values>`: exit 0, and stdout holds "seat @2 (letter F): sits in no shape of this card", "seat @2: in no shape of this card: not checked" and "seat @2 (letter F): still live on card <dNP>, in shape 0" (NP's plates pass the stub check with NP given; F fills AP's @2 by letter, unchecked there, and NP's @2 by letter, which NP's shape 0 uses, AT12; her AP values tie @0 and @3, and her NP values match at NP with B's, C's and F's keys); with "<F′ words>" in place of "<F words>": exit 1, stderr holds "a wrong seed or passphrase there" (her NP value for @0 is checked at NP as a one-card run of NP checks it, *`--seat-check` in a chain run*: its key half matches B's plate and its wallet half, over NP's @0, @1 and @2 keys, differs with F′ at @2, §7 `--seat-check`; AP checks nothing at @2); today's line, the same run with `--card <NP's strings>` left out: exit 1, stderr holds "seat @0's plate carries no stub of this addendum's shapes: it was minted for the parent card; give the parent card with `--card`" (AT10); the same without `--card <NP's strings>` and without NP's two plates: exit 1, stderr holds "seat @0, letter B: no seed and no plate given" (@0 is in AP's shape: required) and no stderr line contains "letter C" (@1 is in no shape of AP: not required, not "missing too") | O | FJ1 | fj1_kit_addendum_check_line_names_parent | |
```

## 7. Producing lines, per pinned output (scratch SPEC)

**`fj1_at11_unused_parent_seat_seed`.**
- Run 1, exit 0 and the four AT11 lines: as the AT11 consensus derived them (B,
  C, G plates by path; F by N's fingerprint, L20011-20021; AT11's forms
  L20730-20738). The two per-seat lines: L20035-20038. The closing line names
  only @0 and @3: no untied seat at an unused seat, L20006-20008; @0 and @3 are
  plate-filled with no value, §5c L16631ff and `verify.rs:905-907`.
- Run 1 without seeds: exit 0 and no "no seed and no plate given", L19999-20003
  (the check covers the seats the shapes use) and §7 `verify` L26398-26400; no
  "seat @2: " line, L20038 ("no line for one nothing fills").
- Run 2, B′ with N: the refusal and its tail, L20021-20025 and §5c L16245-16255
  (`error.rs:5069ff` `seat_no_fp_seed_tail`); B with N: the two lines,
  L20035-20038 and AT11.
- Run 3, AX alone: by letter, L20026-20030; exit 0 and no "not confirmed",
  L19999-20004 ("never 'unconfirmed' or 'not confirmed'") and §7 `verify`
  L26437-26438; B′: the same, L20030 ("nothing on the addendum checks it"); the
  control `verify N --seeds B′` is today's §5c (b) refusal (`jf2_items.rs:946`).
- Run 3 plus the record: fill by path and agreement, L20031-20032 and §5c (a)
  L16279-16283; B′ plus the record: `SeedPlateDisagree`'s text
  (`error.rs:5055-5062`), pinned as a substring.

**`fj1_add_unused_parent_seat_not_required`.**
- Alice at A: exit 0 as `fj1_add_at4_runs` pins; no untied refusal, L20006-20008
  and §7 `address` L27067-27069; `address` prints no per-seat report
  (`address.rs`; snapshot `address_oh`). With G's plate alone: nothing required,
  L19999-20003; the same address, since @0 and @3 alone enter the descriptor
  (L19998-19999, §5c's derivation rule).
- Carol at AP: @0 B-plate and @3 G-plate tied by her AP values (*Its seat checks*
  L19978-19991; §7 `--seat-check` "ties the seat for the run"); @2 by letter,
  unchecked (L20026-20030); NP values match at NP (L20786-20792); the
  `--kits-updated` gate met (<dAP>); one address, equal to Alice's, whose @0 seed
  B is confirmed by her AP @3 value (E-2, L23097-23103) and whose @3 is tied.
- `member` hand-out at A: as `address`, plus the per-seat line (`member.rs:289`;
  L20035-20038).

**`fj1_kit_addendum_check_line_names_parent`.**
- Carol's and Dan's lines: L21186-21197 (the sentence), with the record clause
  absent where the notes give values (L21197-21198 "where today's rule prints
  them"; §5c L16750-16752; `kits.rs:2626-2638`, `kit_gives_values` at `kits.rs:3330`); Carol's values
  L16968-16970 and *Its seat checks*.
- The run as printed: stub check with NP given (L20655-20664); F fills AP's @2 by
  letter (L20026-20030) and NP's @2 by letter (AT12's clause, L20748-20751; NP has
  no TLV) in NP's shape 0: the still-live line (L20759-20764); the two @2 lines on
  AP (L20035-20038, AT11); her AP values tie @0 and @3, her NP values match
  (L20786-20792).
- F′: the chain value rule L20786-20792, the wallet-half mismatch text
  L17019-17025 (`jf6_items.rs`, `jf8_pr64.rs` pin today's form; row
  `fj1_add_at5_seat_checks_no_fingerprints` pins the same substring on NP).
- Without `--card`: AT10, L20655-20668. Without `--card` and the plates: @0
  required, L19999-20003 and §7 `verify` L26398-26400 (`seat.rs:826`); no "missing
  too" for @1 (`error.rs:4987-5001` lists only missing seats, and @1 is not
  missing).

**Each run can fail.** Run 1 without seeds and the empty-seat runs fail under the
r3 I-2 rule (exit 1); the per-seat line fails under today's `confirmation_report`
(which prints "unconfirmed" or the untied line); Alice's AT4 and the `member` run
fail under today's `retie` (untied refusal, machine-checked by
`jf7_i_1_other_family_plate_with_card_fingerprint_is_untied`); Carol's AT4 at AP
fails under E-2 alone ("seat @2 is unconfirmed"); the F′ run fails under a build
that checks a parent value only at the positional card (exit 0); run 3's exit 0
fails under the AT11 consensus text ("not confirmed"); the B′-plus-record run
fails under a build that exempts the seat from §5c (a) (exit 0); the AX+N B′ run
fails under a build that fills by letter without the chain fingerprint (exit 0).

## 8. Gate

```
$ cd /scratch/code/shibboleth/scratch-x2-fable
$ cmp design.r4i1/<f> ../scratch-r4i1-consensus/design/<f>   # all three: equal
$ cmp design.orig/<f> ../mr-fold-j1/design/<f>               # all three: equal to head
$ cmp scripts/trace-quote-{check.py,allowlist.txt} ../mr-fold-j1/scripts/…   # identical
$ python3 scripts/trace-quote-check.py        # design/ = design.r4i1 (before)
3859 rows with a Quote column: 3238 quote spec text, 621 cite none; 192 rows with a quote the spec does not hold (194 pieces: 0 new, 194 allowlisted); 0 stale allowlist entries; 0 unparsed
exit 0
$ python3 apply_x2_c.py                       # every replacement asserted once; quotes asserted unique
row lines 20021 20006 21186
$ python3 scripts/trace-quote-check.py        # after
3862 rows with a Quote column: 3241 quote spec text, 621 cite none; 192 rows with a quote the spec does not hold (194 pieces: 0 new, 194 allowlisted); 0 stale allowlist entries; 0 unparsed
exit 0
$ cmp scripts/trace-quote-allowlist.txt ../mr-fold-j1/scripts/trace-quote-allowlist.txt
identical (no allowlist entries)
$ grep -c J1-OPEN design/{SPEC_refugium_mr1,TRACE_mr_v0_1,FOLLOWUPS}.md
0 / 0 / 6 (head's 6)
$ grep -n 'review r3 I-2' design/TRACE_mr_v0_1.md     # none left
$ wc -l x2c-*.diff total-x2c-*.diff
SPEC 203 (vs r4 I-1) / 246 (vs head); TRACE 59 / 66; FOLLOWUPS 20 / 21
# machine check of O-1's mechanism, at head:
$ cargo nextest run --locked -p mr-cli -E 'test(/jf7_i_1_other_family_plate_with_card_fingerprint_is_untied$/)'
PASS [0.148s] mr-cli::cli_tests jf7_importants::jf7_i_1_other_family_plate_with_card_fingerprint_is_untied
Summary: 1 test run: 1 passed, 2615 skipped; exit 0      (untied-test.txt)
```

The three new rows' quotes are found (3238 → 3241 quoting spec text); no existing
quote is stranded; no allowlist entry. **Not covered by the gate:** every row
command (`--card`, addenda, A, AX, AP, F′ and the per-seat line are unbuilt;
`header.rs:1101` refuses the addendum flag), which the J1 build's RED step runs.

## 9. Residuals and observations

- **Owner's call.** (c) reverses r3 I-2. If the owner declines it, none of §6
  applies, and the next must-decide is O-1 as a refusal (§1), which (a) and (b)
  do not reach.
- **New printed text.** The per-seat line "seat @<i>: in no shape of this card:
  not checked" is one new form, pinned in three rows; it replaces an undecided
  case under every option (today's untied line embeds a seat check the seat does
  not have).
- **One new fixture**, F′, with the same form as B′; it lets Carol's own printed
  command pin the wrong-passphrase refusal on the no-TLV path.
- **O-2 (observation, outside this question, pre-existing from the r3 fold).**
  `fj1_gate_wrong_value_refused`'s last run, `mr address N … --keys B-plate
  C-plate F-plate --kits-updated <dN>`, pins exit 0 with plates alone and no
  value; `jf7_i_1_other_family_plate_with_card_fingerprint_is_untied` pins that
  `address` refuses such a run as untied (exit 1). The row needs a seed or the
  kit's values. Routed to the controller; not graded here.
- **Deferred minors of the close-out (M-1: three unqualified statements of the
  seat-check rule) stand**; under (c) they are moot where they concern an unused
  seat, and the three pointers of §6e put the scope where "every seat" is said.
