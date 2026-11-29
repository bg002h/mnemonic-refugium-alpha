# Fold J1, the X-2 must-decide: architect report (Opus)

Branch `spec/fold-j1`, head `6b20b44d`, read-only except for this file. Nothing is
committed.

Gate: `/scratch/code/shibboleth/scratch-x2-opus/`. Built as `design.r4i1/` (head plus
the r4 I-1 consensus diffs, byte-equal to the close-out's `design.r4i1/`), then
`apply_at11.py`, `apply_at11_ratify.py` and `apply_at11_closeout.py` (the result is
byte-equal to `scratch-at11-closeout/design/`, kept as `design.closeout/`), then
`apply_x2_c.py`. SPEC line numbers below are that scratch's final `design/`.

## 1. The pick: (c)

**(c): on an addendum, a parent seat that no shape of the addendum uses (call it U)
is neither required, nor confirmed, nor tied, in any verb. Every refusal of a given
input still applies there.**

This reverses the owner's r3 I-2 ruling ("give every seat's key, no rule change"),
so **the owner decides**.

**Why not (a) or (b): the cascade is wider than X-2.** The close-out graded O-1 as an
observation. It is a failure, at every addendum, with or without the TLV:

- §7 `address` (L27102-27116) and §5c (L16925-16999) refuse an untied seat "unless a
  `--seat-check` (§7) gives its seat check".
- A plate at U is untied: every fixture card is keyless, and `seating.rs:1590-1616`
  `retie` marks every plate-filled seat that no seed agrees with.
- No value can exist for U. *Its seat checks* says U "is not a seat of the check".
  `create --addendum-to` takes no key for U (*Keys on a chain run*), so it cannot
  compute one, and `fj1_add_seat_check_wallet_half` pins A's sheet values as @0 and
  @3 only.
- r3 I-2 makes the run give a key at U: leaving it out is "no seed and no plate
  given".
- So `address` and `member` without `--for-spend` refuse **every** AT4 at an
  addendum, for every holder whose kit fills U with a plate.
- That includes `fj1_add_at4_runs`, Alice at A, which pins exit 0 with C's @1 and F's
  @2 plates at A's two unused seats. That row is wrong under the close-out texts.

A third member, X-3: AT53 at a holder's NP kit when AP arrives fails for Carol (F at
U @2) and for Bob (C at U @1).

- Her THEIR_KIT_SEAT_CHECKS name NP. In a chain run a value is checked "against the
  card its set id names" (L20826-20832), so nothing on AP confirms her seed.
- `verify` then fails it, L26473-26484.
- This was true before E-2 as well.

Each option against these failures:

- **(a)** fixes only X-2's unconfirmed part. Carol's AT4 at AP still fails at @1
  (untied C-plate).
- **(b)** as worded ("no confirmation") fixes X-2 alone. Widened to ties, it fixes
  every AT4, but AT53 at AP (`verify`) still fails.

Only an exemption that holds in every verb ends the cascade. That is (c).

**The root cause:** r3 I-2 checks a key that reaches nothing on the addendum, and
that nothing on the addendum can check:

- no address, because `filled_shape_descriptor`, `seating.rs:1407`, fills shape seats
  only;
- no policy;
- no seat check (the wallet half excludes U);
- no Fingerprints entry (canonical rule 11).

Every consequence step 1 to 5 and X-2 was a different verb meeting that same fact.

## 2. Reach table (option (c))

Columns: **TLV** is an addendum with the Fingerprints TLV (A, AX); **no TLV** is one
without it (AP). "U" is a parent seat no shape of the addendum uses.

| verb / text | TLV (A, AX) | no TLV (AP) |
|---|---|---|
| `verify`, positional addendum | U skips the empty-seat check (r3 I-2 reversed), the "not confirmed" failure and the "passed, but … only filled" ending. Report line: "seat @<i>: in no shape of this card, which needs no key there; check this seat's seed or plate with a card that uses it", or "confirmed by …" when the seed matches the fingerprint taken from a source card (AT11 rule, kept). A seed of U's letter without that fingerprint is still refused. | Same, but U has no fingerprint ever: a seed fills by letter and is confirmed only by a record or plate given. |
| `verify`, addendum as `--card` | unchanged (not seated: *Seating in a chain run*) | unchanged |
| `member` (hand-out) | U not needed supplied, never refused as unconfirmed or untied; input refusals kept | same |
| `member --for-spend` (incl. `--as policy`) | already shape seats only (`filled_shape_descriptor`). Change: no untied, disputed or "missing" line, and no "nothing on this card checks" warning, for U | same |
| `address` | as `member` hand-out; the address is unchanged (U never in a descriptor) | same |
| `current` | no seating: unchanged | unchanged |
| `export` | each addendum it seats: no missing, untied or disputed line at U; no refusal existed | same |
| `--seat-check` value naming U | ignored with "`--seat-check` value <p> names seat @<i>, which no shape of this card uses, so it checks nothing" | same |
| E-2 (§7, values confirm only hashed seats) | kept, now harmless | kept |
| `create` / kit pages: check line (E-3) | not printed (TLV) | names the parent (N-2, kept). Record only where today's rule prints it: E-3's unused-own-seat clause and X-1 removed |
| AT4 | runs with or without plates or seeds at U | same |
| AT5 | unchanged (for-spend, shape seats) | unchanged |
| AT53 | runs; AT12 lines unchanged | runs: X-3 closed |
| new-kit "if new to this set" plate lines (L21313-21330) | unchanged (they keep the chain's kit complete; not used by any addendum check) | unchanged |

## 3. The walk

Kits are as `create` makes them:
- Alice (creator:B) holds seed B, the @1 and @2 plates of the parent, and the @3 plate
  of the addendum.
- Carol (cosigner:F) holds seed F, the @0 and @1 plates of the parent, and the @3
  plate of the addendum; she holds no plate for @2 (r3 I-4).
- Values: A and AP give values only at @0 and @3, AX only at @1 and @2, each for the
  seats the kit holds no seed for.
- Alice's creator kit prints no check line and so no AT53 (`kits.rs:2600`, Cosigner
  or Heir only), so she has none to run.

**Abbreviations.**
- "untied" means the seat is refused because no value can exist.
- "unconf" means a seed-filled seat is refused or failed as unconfirmed.
- *Closeout* is the closeout text set (head + r4 I-1 + AT11 + E-1..E-3 + X-1).
- "RED" in a cell means the printed command fails at a correct kit.

| # | card | who | command, as printed and filled | closeout | (a) | (b) | **(c)** |
|---|---|---|---|---|---|---|---|
| 1 | A | Alice | AT4: `address A … --seeds B --keys C@1 F@2 (N) G@3 (A) <values> --kits-updated <dA> --card N` | RED, untied @1, @2 | RED | RED (unless widened to ties) | 0 |
| 2 | A | Alice | AT5 @0 (`member --for-spend --as policy`) | 0 (untied lines) | 0 | 0 | 0 |
| 3 | A | Carol | AT4: `--seeds F --keys B@0 C@1 (N) G@3 (A)`; F at U @2 takes N's fingerprint | RED, untied @1 | RED | RED (unless ties) | 0 |
| 4 | A | Carol | AT53 at the N kit (`verify A --card N --seeds F --keys B@0 C@1 G@3 <N values>`) | 0, "passed, but" naming @1, a value that cannot exist (advice lens) | same | same | 0, @1 dropped from "passed, but" |
| 5 | A | Carol | AT5 | none (seat unused) | – | – | – |
| 6 | AP | Alice | AT4: `address AP … --seeds B --keys C@1 F@2 (NP) G@3 (AP) <values> --card NP`; B confirmed by her AP @3 value (E-2, @0 hashed) | RED, untied @1, @2 | RED | RED (unless ties) | 0 |
| 7 | AP | Alice | AT5 @0 (`fj1_add_at5_seat_checks_no_fingerprints`) | 0 | 0 | 0 | 0 |
| 8 | AP | Carol | AT4: `--seeds F --keys B@0 C@1 (NP) G@3 (AP) <values> --card NP` | RED, unconf @2 (X-2) and untied @1 | RED, untied @1 | RED unless ties | 0 |
| 9 | AP | Carol | check line (E-3): `verify AP --card NP --seeds F --keys B@0 C@1 G@3 <values>` | 0 only with the record placeholder, then "passed, but @1" (unrunnable advice) | same | same | 0, "verify: passed", no record printed |
| 10 | AP | Carol | AT53 at the NP kit: `verify AP --card NP --seeds F --keys B@0 C@1 (NP) G@3 (AP) <NP values>` | RED, unconf @2 (X-3) | RED | RED | 0 ("passed, but @0, @3": the AP sheet's values, runnable) |
| 11 | AX | Alice | AT4: `address AX … --seeds B --keys C@1 F@2 (N) <values> --card N`; B at U @0 takes N's fingerprint | 0 | 0 | 0 | 0 |
| 12 | AX | Alice | AT5 | none (@0 unused) | – | – | – |
| 13 | AX | Carol | AT4: `--seeds F --keys B@0 C@1 (N) <values> --card N` | RED, untied @0 | RED | RED (unless ties) | 0 |
| 14 | AX | Carol | AT5 @2 (for-spend) | 0 | 0 | 0 | 0 |
| 15 | AX | Carol | AT53 at the N kit | 0, "passed, but @0 …" unrunnable | same | same | 0 |

**Every printed command runs at a correct kit under (c). Why the cascade ends there:**

- At U, the checks left in force are refusals of a given input:
  - wrong fingerprint;
  - seed against plate or record (§5c (a));
  - two seeds of one letter with no fingerprint;
  - stub check and AT10.
- A kit as `create` makes it holds only the right seed and the parent's own plates.
- Every printed addendum command gives the parent:
  - AT4 and AT5: `<chain cards>`;
  - AT53: every card in the kit;
  - the check line: PARENT_CARD.
- So none of these refusals can fire on a correct kit.
- Every other check at U is gone, so no further verb can meet U.
- Seats a shape uses, and every non-addendum card, are unchanged.

## 4. Funds-safety grades

| option | wrong seed or passphrase passes silently? | wrong card? | wrong address? | grade |
|---|---|---|---|---|
| (a) | no change | no | no | safe; does not end the cascade |
| (b) | `member` and `address` take a wrong or unconfirmed seed at U, but its key is in no descriptor, so the address is right | no | no | safe; does not end the cascade (AT53, `verify`) |
| (c) | `verify` of an addendum passes a wrong-passphrase seed at U, but only when no source card's fingerprint and no record or plate is given (pinned: `verify AX --seeds B′ C F`). It is not silent: the report line says the card needs no key there and to check the seed with a card that uses it. The seed's check lives on the cards that use the seat: the parent's check line, `verify`, and AT53 for a successor. With the parent given (every printed command), a wrong seed at U is still refused by fingerprint (AT11 run 2, kept). | no: set id, digest, links, contiguity, stubs and AT10 unchanged | no: U is in no descriptor, policy or seat check | safe |

**What (c) gives up.** An addendum's `verify` no longer fails a kit that is missing
a parent-only plate, or that holds a no-TLV seed confirmed by nothing. The
parent's own checks cover both, and no wrong result follows.

## 5. Agreed texts under (c)

| text | under (c) |
|---|---|
| r4 I-1 consensus (AT12 1a, *Seating in a chain run* 1b, (33), FOLLOWUPS (33), three rows) | **kept** unchanged |
| AT11 §1a *Its unused parent seats* | **changed**. The fingerprint rule, "first card given" and the refusals are kept. In the else branch, "`verify` fails it … and `member` and `address` treat it as any unconfirmed seed-filled seat" goes, and so does the sentence "filled for the 'no seed and no plate given' check, which covers every card seat … (review r3 I-2)" |
| AT11 §1b (AT11 pointer), §1c (AT12 fill clause) | **kept** |
| AT11 §1d (34) and §1e FOLLOWUPS (34) | **changed** (the two clauses above drop) |
| AT11 §1f row `fj1_at11_unused_parent_seat_seed` | **changed**. Run 1, run 2 (B′ and B) and the run-3-plus-record exit are kept. The no-seed run goes from exit 1 to exit 0; run 3 goes from exit 1 to exit 0; a B′ one-card run is added; the record run pins "confirmed by" |
| AT11 §3 erratum (fold report only) | kept; its "only under the AT11 rule" also holds under (c) (no file line) |
| E-1 (the bullet's parenthetical) | **kept** verbatim |
| E-2 (§7 `--seat-check`) | **kept** verbatim |
| E-3 (check line names the parent) | **changed**. The parent part is kept. The record clause "and also where any of the holder's own seats is one no shape of the addendum uses …" goes, and the closing sentence is narrowed to used seats |
| (35) and FOLLOWUPS (35) | **changed** (the record clause goes; E-2's value clause is kept) |
| X-1 | **removed** (the text it fixed is gone) |
| row `fj1_kit_addendum_check_line_names_parent` | **changed**. Carol's line equals Dan's form; the printed run passes; it pins E-2 through the report line |
| new: bullet *Its unused parent seats need no key*, (36), FOLLOWUPS (36), row `fj1_x2_unused_parent_seats_need_no_key` | **added** |
| r3 I-2's TRACE edits (L6231, L6232, L6254, L6292: "a key for every card seat of A, review r3 I-2") | kept. Extra keys are valid inputs and each run's outcome holds; the parenthetical now just describes the run |
| `fj1_add_at4_runs` | unchanged; its exit 0 becomes true (it is false under the close-out texts) |

## 6. Exact texts (applied by `apply_x2_c.py`)

### SPEC §5d, *Its unused parent seats*: the else branch's tail

Replace, from "and a seat a seed so fills" to the bullet's end, with:

```
  given seeds of its letter: as (c) says), and a seat a seed so fills
  is unconfirmed unless a plate or device record for it is given (a
  `--seat-check` value cannot confirm it: it is not a seat of the
  addendum's check, above, and a value confirms only a seat whose key
  its wallet half hashes, §7 `--seat-check`); nothing requires it to be
  confirmed (*Its unused parent seats need no key*, below). A plate or
  record fills such a seat by its origin path, as on any card. AT11
  reports a seat a seed fills by this rule "sits in no shape of this
  card".
```

### SPEC §5d: new bullet, right after it

```
- **Its unused parent seats need no key** (the X-2 must-decide,
  revisiting review r3 I-2). The key at a parent seat that no shape of
  the addendum uses reaches no address, policy or seat check of the
  addendum (*Its seat checks*, above), and no `--seat-check` value can
  tie a plate or confirm a seed there. So wherever `mr` seats an
  addendum (the positional card of any verb, and each card `export`
  reads), with or without the Fingerprints TLV, such a seat is in every
  verb neither required nor confirmed nor tied:
  - `verify`'s "no seed and no plate given" check, and the need of
    `member` and `address` (without `--for-spend`) for every seat
    supplied, skip it, and `export` and `member --for-spend` report no
    missing seat there;
  - a seed that fills it and that nothing confirms is not failed or
    refused for that: `verify`'s "seat @<i> is not confirmed: …" and the
    "seat @<i> is unconfirmed: …" refusal of `member` and `address` (§5c)
    leave it out, as do the "seeds not confirmed against any key" and
    "nothing on this card checks these seeds" warnings, and
    `--accept-unconfirmed-seeds` is not needed for it;
  - a plate or record that fills it is not an untied seat (§5c): `member`
    and `address` do not refuse it, `verify` does not end "passed, but
    seat @<i> is only filled" for it, and `export` and `member
    --for-spend` print no untied or fingerprint-disputed line for it;
  - every verb's per-seat report gives it the line "seat @<i>: in no
    shape of this card, which needs no key there; check this seat's seed
    or plate with a card that uses it", in place of any other line for
    that seat but "seat @<i>: confirmed by …", which it keeps where
    something confirms the seed there (the fingerprint the seat takes,
    above, or a plate or record the seed agrees with), and a seed line at
    it carries no seat check;
  - a `--seat-check` value naming it checks nothing and is ignored with
    the warning "`--seat-check` value <p> names seat @<i>, which no
    shape of this card uses, so it checks nothing", <p> as in the
    warning for a value naming no card given (§7 `--seat-check`).
  A given seed, plate or record still fills it as the bullet above says,
  and every refusal of a given input applies unchanged: a seed of its
  letter without the fingerprint the seat takes ("seat @<i>, letter <L>:
  no given seed has its fingerprint"), a seed that does not derive the
  key of a plate or record that fills it (§5c (a)), two given seeds of
  its letter at a seat with no fingerprint (§5c (c)), and a plate's stub
  check and AT10. So a run needs nothing at such a seat, a kit that gives
  what it holds runs as before, and every command printed for an
  addendum's kit (AT4, AT5, AT53 and the check line, each with the parent
  given) needs keys only at the seats the addendum's shapes use. Every
  seat a shape of the addendum uses, and every seat of a card that is not
  an addendum, is checked as before. (Review r3 I-2 had kept every card
  seat checked; with no value able to tie a plate or confirm a seed at
  such a seat, `member` and `address` then refused every kit's plate
  there as untied, and, on an addendum without the Fingerprints TLV, a
  holder's own seed there as unconfirmed: the AT11 close-out's X-2 and
  O-1.)
```

### SPEC *Kit notes and pages* (E-3 as X-1 left it): its last five lines become

```
  and `, THEIR_DEVICE_RECORD your signer's record` are printed where
  today's rule prints them and nowhere else: a holder's own seat that no
  shape of the addendum uses needs no confirmation (*Its unused parent
  seats need no key*). Without the parent, a parent seat's plate meets
  AT10, and without its plates a parent seat a shape of the addendum
  uses is "no seed and no plate given" (review r4 I-1, Fable architect
  N-2; the X-2 must-decide).
```

### Build impact

**(34).** Replace "letter fills it by letter and the seat is unconfirmed (`verify`
fails it with §7's "not confirmed" text on the positional card); a seat so filled
counts for the "no seed and no plate given" check; AT11's and" with "letter fills it
by letter, unconfirmed; AT11's and".

**(35).** Replace ""THEIR_DEVICE_RECORD" printed also where any of the holder's own
seats is one no shape of the addendum uses; and a" with ""THEIR_DEVICE_RECORD"
printed only where today's rule prints it; and a".

**(36)**, after (35):

```
> (36) an addendum's unused parent seats need no key: wherever `mr`
> seats an addendum, a parent seat no shape of it uses is skipped by
> the "no seed and no plate given" check, by `member`'s and `address`'s
> need for every seat supplied, by the missing-seat warnings of
> `export` and `member --for-spend`, by
> the unconfirmed-seed failure, refusal and warnings, and by the
> untied-seat refusal, ending and lines; the per-seat report gives it
> "seat @<i>: in no shape of this card, which needs no key there; check
> this seat's seed or plate with a card that uses it" unless something
> confirms the seed there; a `--seat-check` value naming it is ignored
> with "`--seat-check` value <p> names seat @<i>, which no shape of this
> card uses, so it checks nothing"; every refusal of a given input is
> kept (the X-2 must-decide, revisiting review r3 I-2; mr-codec
> `seating.rs` `missing`, `retie`, `confirmation_report`,
> `apply_seat_checks` and the unconfirmed-seed check; mr-cli `verify`,
> `member`, `address`, `export`); rows
> `fj1_x2_unused_parent_seats_need_no_key`,
> `fj1_at11_unused_parent_seat_seed`,
> `fj1_kit_addendum_check_line_names_parent`.
```

### FOLLOWUPS `mr-fold-j1-build`

- **(34) and (35):** the same two replacements as Build impact.
- **(36):** a line mirroring Build impact (36) word for word, ending ":
  `owed-to-build`".
- **Surfaced line:** append "; (36), and (34) and (35) as amended, by the X-2
  must-decide fold, `design/agent-reports/fold-j1-x2-fold.md`" (the controller fills
  in the real name).

### TRACE rows

The scratch's `design/TRACE_mr_v0_1.md` holds the full final text.

**`fj1_at11_unused_parent_seat_seed` (L20016), changed runs:**

> the same run with `--seeds "<F words>"` left out: exit 0, no stdout line contains
> "seat @2 (letter F)", and stdout holds "seat @2: in no shape of this card, which
> needs no key there; check this seat's seed or plate with a card that uses it"
> (nothing fills A's @2, and nothing requires it, *Its unused parent seats need no
> key*; the X-2 must-decide, revisiting review r3 I-2). … With no card given that
> uses @0: `mr verify AX --network testnet --seeds "<B words>" "<C words>" "<F
> words>"`: exit 0, and stdout holds "seat @0 (letter B): sits in no shape of this
> card" and "seat @0: in no shape of this card, which needs no key there; check this
> seat's seed or plate with a card that uses it" (seed B fills AX's @0 by letter,
> unconfirmed, and nothing requires it; AX's own fingerprints confirm C and F); the
> same with "<B′ words>" in place of "<B words>": exit 0 and the same two lines (with
> no card given that uses @0, nothing tells B′ from B there, and that seat's key
> reaches no address of AX; the B′ run with `--card N` above is refused); the B run
> with `--keys "<B0r0>"` added: exit 0, stdout holds "seat @0 (letter B): sits in no
> shape of this card" and a line beginning "seat @0: confirmed by", and no line "seat
> @0: in no shape of this card, which needs no key there; check this seat's seed or
> plate with a card that uses it"

**`fj1_kit_addendum_check_line_names_parent` (L21224), rewritten:**

```
| §5d | L21224 | "On an addendum, today's check line (§5c) names the parent too" | (run what you print; review r4 I-1, Fable architect N-2; the X-2 must-decide) AP's kit sheets: Carol's (cosigner:F; seat @2 is in no shape of AP; her AP notes give values for @0 and @3, the seats AP's check counts and her kit holds no seed for) and Dan's (cosigner:G; @3 is in AP's shape; his AP notes give a value for @0) notes each hold exactly one line beginning "your check: `mr verify", and it is exactly "your check: `mr verify MR1_CARD --card PARENT_CARD --network testnet --seeds "THEIR_OWN_SEED" --keys THEIR_KIT_MK1_PLATES THEIR_KIT_SEAT_CHECKS`, MR1_CARD being this card's strings, PARENT_CARD the parent card's strings (one quoted value; a chunked card's strings together), THEIR_OWN_SEED your seed's words or its ms1 plate, THEIR_KIT_MK1_PLATES this kit's mk1 plates of this card and of its parent (one quoted value each) and THEIR_KIT_SEAT_CHECKS the `--seat-check` arguments this kit's notes give, each with its flag" (today's rule prints no record where the notes give values, and Carol's own seat, in no shape of AP, adds none). Carol's line run at her kit, filled in (THEIR_KIT_MK1_PLATES B's @0 and C's @1 plates of NP, from her NP kit, and G's @3 plate of AP, from this sheet; THEIR_KIT_SEAT_CHECKS the values her AP and NP notes give, each naming its card's set id): `mr verify <AP's strings> --card <NP's strings> --network testnet --seeds "<F words>" --keys <B's @0 and C's @1 plates of NP> <G's @3 plate of AP> <her values>`: exit 0, the last stdout line is exactly "verify: passed", and stdout holds "seat @2 (letter F): sits in no shape of this card", "seat @2: in no shape of this card, which needs no key there; check this seat's seed or plate with a card that uses it" (F fills @2 by letter; her AP values tie @0 and @3 and confirm no seat whose key their wallet half does not hash, §7 `--seat-check`; her NP values confirm NP's seats only) and "seat @1: in no shape of this card, which needs no key there; check this seat's seed or plate with a card that uses it" (C's plate fills @1 and is not untied); the same with her record at m/270028'/1'/2', "<F2r0>", added to `--keys`: exit 0, and stdout holds a line beginning "seat @2: confirmed by" (the record fills @2 by its path and seed F agrees, §5c (a)); the same as the first run with `--seat-check <idAP>:@2=sc:<her AP @0 value's hex>` added: exit 0, and stderr holds "`--seat-check` value <p> names seat @2, which no shape of this card uses, so it checks nothing", <p> that value's position; today's line, the first run with `--card <NP's strings>` left out: exit 1, stderr holds "seat @0's plate carries no stub of this addendum's shapes: it was minted for the parent card; give the parent card with `--card`" (AT10); the same without `--card <NP's strings>` and without NP's two plates: exit 1, stderr holds "seat @0, letter B: no seed and no plate given" (@0 is in AP's shape) | O | FJ1 | fj1_kit_addendum_check_line_names_parent | |
```

**New row `fj1_x2_unused_parent_seats_need_no_key`, after it:**

```
| §5d | L20041 | "such a seat is in every verb neither required nor confirmed nor tied" | (the X-2 must-decide, revisiting review r3 I-2; run what you print) AT4 at AP's kits as each fills it, H and T the fixture tip. Carol's (cosigner:F; seed F fills only @2, which no shape of AP uses; B's @0 and C's @1 plates of NP, from her NP kit, G's @3 plate of AP; the values her AP and NP notes give): `mr address <AP's strings> --network testnet --shape 0 --epoch 0 --slot 0 --index 0 --seeds "<F words>" --keys <B's @0 and C's @1 plates of NP> <G's @3 plate of AP> <her values> --kits-updated <dAP> --height H --time T --card <NP's strings>`: exit 0, one receive address, and stderr holds no "is unconfirmed" and no "nothing on this card ties"; Alice's (creator:B; C's @1 and F's @2 plates of NP, G's @3 plate of AP; her values) `mr address <AP's strings> --network testnet --shape 0 --epoch 0 --slot 0 --index 0 --seeds "<B words>" --keys <C's @1 and F's @2 plates of NP> <G's @3 plate of AP> <her values> --kits-updated <dAP> --height H --time T --card <NP's strings>`: exit 0, the address Carol's run prints; Carol's run with C's @1 plate and her NP values left out: exit 0, the same address; with `--seeds "<F words>"` left out too: exit 0, the same address; Carol's run with G's @3 plate left out instead: exit 1, stderr holds "seat @3, letter G: no seed and no plate given" (AP's shape uses @3); Carol's first run with `mr member` in place of `mr address` and `--index 0` left out: exit 0. AX (with the Fingerprints TLV; @0, letter B, in no shape of AX): Carol's AT4 at her AX kit, `mr address <AX's strings> --network testnet --shape 0 --epoch 0 --slot 0 --index 0 --seeds "<F words>" --keys <B's @0 and C's @1 plates of N> <her AX and N values> --kits-updated <dAX> --height H --time T --card <N's strings>`: exit 0, one receive address; the same with B's @0 plate and her N values left out: exit 0, the same address; Alice's AT4 at her AX kit with "<B′ words>" in place of her seed, `mr address <AX's strings> --network testnet --shape 0 --epoch 0 --slot 0 --index 0 --seeds "<B′ words>" --keys <C's @1 and F's @2 plates of N> <her AX values> --kits-updated <dAX> --height H --time T --card <N's strings>`: exit 1, stderr holds "seat @0, letter B: no given seed has its fingerprint" (a given input is still refused: AX's @0 takes N's fingerprint, *Its unused parent seats*); with "<B words>": exit 0. A: `fj1_add_at4_runs`'s Alice run (C's @1 and F's @2 plates at seats no shape of A uses) exit 0 as that row pins. AT53 at Carol's NP kit when AP reaches her: `mr verify <AP's strings> --card <NP's strings> --network testnet --seeds "<F words>" --keys <B's @0 and C's @1 plates of NP> <G's @3 plate of AP> <her NP values>`: exit 0, stderr holds no "is not confirmed", and stdout holds "seat @2 (letter F): still live on card <dNP>, in shape 0" | O | FJ1 | fj1_x2_unused_parent_seats_need_no_key | |
```

**Fixtures:** none new. Rows use N, NP, A, AP, AX, B′, F2r0, B0r0 and the existing
plates. Nothing joins r4 I-2's list.

### Producing lines (scratch SPEC unless marked), and how each pin can fail

- **U exempt:** the new bullet, L20034-20083.
  - Each exit-0 run with a plate or unconfirmed seed at U fails under the close-out
    texts. The untied refusal is §7 L27102-27116 and §5c L16925-16999; the
    unconfirmed failure is L26473-26484; the empty-seat check is AT11's old sentence.
  - The same runs fail under today's build: `seating.rs:4835-4950` and `retie`
    L1590-1616.
- **The report line text** is the bullet's fourth sub-bullet. It fails under today's
  `confirmation_report` (`seating.rs:1492-1560`), which prints "missing", "unconfirmed"
  or the untied form.
- **The check-line run's report line at @2** also pins E-2 (§7 L23136-23143). Under
  today's `confirm_seeds_by_values` (`seating.rs:1711-1720`) it reads "confirmed by
  `--seat-check` value 1".
- **"verify: passed" as the last line:** §7 `verify` (L26497ff: "passed, but" only
  with an untied seat) and `verify.rs:892-909`.
  - @0 and @3 are tied by her AP values (§5c L16682).
  - @1 is exempt. It fails under a build without the tie exemption, which ends
    "passed, but seat @1 is only filled".
- **"confirmed by" with a record:** §5c confirmers ("the device-exported record …
  when one is given") and the bullet's "which it keeps". Format:
  `seating.rs:1553-1560`.
- **The value warning:** the bullet's last sub-bullet. It fails under a build that
  computes or refuses a value at U.
- **AT10:** L20697-20701, unchanged.
- **Missing @3 and missing @0** (used seats): §5c L16925, `error.rs:4920-4925`.
- **B′ refused at AX with N:** AT11 bullet L20005-20015 and `error.rs:2017`. It fails
  under a build that applies the exemption to input refusals.
- **The same address across Alice's and Carol's runs:** `filled_shape_descriptor`
  (`seating.rs:1407-1440`), with shape-0 seats @0 and @3 only. B is confirmed by
  Alice's AP @3 value (E-2: @0 is hashed).
- **The AT53 still-live line:** AT12 (L20798-20800). F fills NP's @2 by letter (no
  TLV), and NP is live with shape 0 using @2.
- **Check-line kit text:** E-3 as amended (L21224-21243). Today's record rule is §5c
  L16765 and `kits.rs:2632-2638` (`record = !kit_gives_values`). It fails under the
  close-out's E-3, which printed the record for Carol.

**Not covered by the gate:** every row command. `--card`, addenda, `--kits-updated`
and the new texts are unbuilt (`header.rs:1101` refuses the addendum flag), so the J1
build's RED step runs them.

## 7. Gate output

```
$ cd /scratch/code/shibboleth/scratch-x2-opus
$ cmp design.orig/<f> <head>/design/<f>                       # SPEC, TRACE, FOLLOWUPS: equal (head 6b20b44d)
$ cmp design.r4i1/<f> ../scratch-at11-closeout/design.r4i1/<f>   # equal
$ cp design.r4i1/*.md design/ && python3 apply_at11.py && python3 apply_at11_ratify.py && python3 apply_at11_closeout.py
row line 19987
row line 21160
applied: SPEC E-3, SPEC (35), FOLLOWUPS (35); SPEC line count unchanged
$ cmp design/<f> design.closeout/<f>                           # all three equal (= scratch-at11-closeout/design/)
$ python3 scripts/trace-quote-check.py                         # close-out state
3861 rows with a Quote column: 3240 quote spec text, 621 cite none; 192 rows with a quote the spec does not hold (194 pieces: 0 new, 194 allowlisted); 0 stale allowlist entries; 0 unparsed
exit 0
$ python3 apply_x2_c.py                                        # every replacement asserted unique; L-columns recomputed from quotes
fj1_at11_unused_parent_seat_seed: L20016
fj1_kit_addendum_check_line_names_parent: L21224
fj1_x2_unused_parent_seats_need_no_key: L20041
applied: SPEC bullet, new bullet, E-3, (34), (35), (36); FOLLOWUPS; TRACE 2 rows changed, 1 added
$ python3 scripts/trace-quote-check.py
3862 rows with a Quote column: 3241 quote spec text, 621 cite none; 192 rows with a quote the spec does not hold (194 pieces: 0 new, 194 allowlisted); 0 stale allowlist entries; 0 unparsed
exit 0
$ cmp scripts/trace-quote-allowlist.txt <head>/scripts/trace-quote-allowlist.txt   # identical: no allowlist entries
$ cmp scripts/trace-quote-check.py <head>/scripts/trace-quote-check.py             # identical
$ grep -c J1-OPEN design/{SPEC_refugium_mr1,TRACE_mr_v0_1,FOLLOWUPS}.md            # 0 / 0 / 6 (head's 6)
# replay on a fresh copy (replay/): the four scripts in order -> all three files identical to design/; quote check: same counts, exit 0
```

**Diffs** (all saved in the scratch):
- against the close-out state, `x2-<file>.diff`: SPEC 141 lines, TRACE 21,
  FOLLOWUPS 23;
- against head + r4 I-1, `total-r4i1-<file>.diff`: 201 / 19 / 21;
- against head, `total-head-<file>.diff`: 244 / 29 / 22.

## 8. Residuals and observations

**Seen in passing, outside this question, not reviewed:**
- **O-2.** AT53 at a no-TLV kit for a no-TLV *successor* that keeps the holder's seat
  (a used seat) fails the same way as X-3:
  - THEIR_KIT_SEAT_CHECKS names only the kit's old card, and nothing confirms the
    seed on the new card;
  - no option here touches it.
- **O-3.** Row `fj1_gate_wrong_value_refused` pins `mr address N … --keys B-plate
  C-plate F-plate --kits-updated <dN>` exit 0 with no `--seat-check` values. N is
  keyless, so the three plates are untied, and §7 refuses them.

**Minor, deferred-minor:**
- **M-1.** The build-only R7-16 kit note ("your own seat is confirmed only by your
  device record …", `kits.rs` near L2610) still prints at Carol's AP kit for her
  unused @2. Following it still works (the record run passes), but it is now
  unneeded.
- **M-2.** As the close-out's M-1 already notes, §7's own statements of the
  confirmation, empty-seat and untied rules carry no back-pointer to the new
  bullet. Build impact (36) names the code sites.

**If the owner keeps r3 I-2,** no option ends the cascade without all of these:
1. (b) widened to ties in `member` and `address`, which covers O-1 at every addendum;
2. `verify`'s untied ending skipping U;
3. a record placeholder in AT53 for no-TLV later cards (X-3), which AT53 cannot print
   conditionally, since it is printed before the new card exists;
4. E-3's record clause, kept.

**Counts:**
- 0 Critical.
- Pick (c) needs the owner, because it reverses r3 I-2.
- It closes:
  - X-2;
  - O-1, promoted to Important: every addendum's AT4 is refused, and
    `fj1_add_at4_runs` is false under the close-out texts;
  - X-3, new, Important: AT53 at a no-TLV addendum.
- 2 Minor, 2 observations.
