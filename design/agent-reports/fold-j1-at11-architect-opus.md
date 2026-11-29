# Fold J1, the AT11 must-decide: architect (Opus)

Branch `spec/fold-j1`, head `64f30a77`, read-only. Inputs:
`fold-j1-r4-i1-consensus-text.md` §3, `fold-j1-r4-i1-consensus-ratify.md`
§5(b) (M-1), `fold-j1-r4-i1-architect-{opus,fable}.md`, `fold-j1-spec-r3.md`
I-2 and `fold-j1-r3-fold.md` (owner: "give every seat's key"). SPEC and
TRACE line numbers are head's unless marked "scratch". Nothing is
committed.

## 1. The owner's challenge: it occurs, on a printed command

**It occurs.** The moment is Carol running her kit's printed AT53
command when addendum A reaches her. The answer decides that run's exit
code. Two existing rows already pin the run, and they derive only under
one of the options.

**Who holds what.** Fixtures as in TRACE L6100-6170.
- Carol is `cosigner:F` on N, and A's command repeats her role.
- Her N kit holds:
  - card N;
  - seed F's words;
  - B-plate and C-plate, N's round-0 plates for @0 and @1;
  - her seat checks, which name set <idN>.
- Her kit holds no mk1 plate for @2, the seat her own seed fills (review
  r3 I-4; TRACE L6343 "THEIR_KIT_MK1_PLATES her kit's (`--keys <B's @0
  and C's @1 plates of N>`)").
- G-plate came with A.

**What she types.** This is AT53 step 1 (SPEC L21054-21066) with
NEW_CARD A, MR1_CARD N and THEIR_SEEDS F:

```
mr verify A --card N --network testnet --seeds "<F words>" --keys B-plate C-plate G-plate [her --seat-check values]
```

**Flags.** I checked `cargo run --locked -q -p mr-cli -- verify --help`
at head:
- `--network`, `--seeds`, `--keys` and `--seat-check` exist.
- `--card` is J1-new (Build impact (7), SPEC L9691).

**Spec lines that bring the run to the question.**
1. *Seating in a chain run* (L20674-20678): `verify` runs today's
   checks, "the "no seed and no plate given" check" among them, "on the
   positional card", which is A.
2. That check covers every card seat, A's unused parent seats @1 and @2
   included. Review r3 I-2 found this (`seating.rs:1348-1356`,
   `missing()` over `0..seats.len()`, for Verify, Member and Address).
   The owner ruled "give every seat's key", with no exemption
   (`fold-j1-r3-fold.md` L5-7).
3. B-plate, C-plate and G-plate fill A's @0, @1 and @3:
   - by origin path, since A repeats N's letters and rounds (L19940-19944);
   - the chain-wide stub check passes them, since N is given
     (L20555-20561).
4. Nothing but seed F can fill A's @2.
5. A writes no Fingerprints entry for @2. The TLV is per shape (P_k,
   L20623-20624; canonical rule 11, L10722-10727), and A's only shape,
   `multi(2,@0,@3)`, does not use @2. Canonical rule 5 allows that seat
   on an addendum only (L10714-10716).
6. So whether seed F "fills" A's @2 decides whether the run passes:
   - **AT11.** Does it print "seat @2 (letter F): sits in no shape of
     this card" (L20636-20644)?
   - **The empty-seat check.** Does the run instead fail "seat @2,
     letter F: no seed and no plate given"?
   - **Confirmation.** Is the fill confirmed? §7 `verify` (L26307-26313)
     says "**Every seed-supplied seat must be confirmed**, by the card's
     fingerprint, … `verify` fails otherwise".

**Rows that already pin this run at exit 0.**
- TRACE L6284 `fj1_add_order_commands_run`: the same command without
  seat checks.
- TRACE L6343 `fj1_kit_at53_runs`, addendum case: the same command with
  her seat checks.

**The run is not refused earlier.**
- AT10 cannot fire: N is given (L20562-20565).
- The chain checks pass for N with A (rows L6237 and L6284 run this
  chain).

**Correction to the must-decide's framing** (consensus §3 and the
ratify's (b)). This changes the decision:
- **(C) is wrong to say "a chain run with N given is unaffected,
  because F fills N's @2".** F filling N's @2 only exempts the seed from
  refusal. A's @2 is still empty, so Carol's AT53 run exits 1, and rows
  L6284 and L6343 fail.
- **(A) literally is wrong too.** A fill "by letter alone" is not
  "confirmed by the card's fingerprint". A declares none for @2, so §7
  fails the same run: "seat @2 is not confirmed: …".
- **The one-card claims are wrong.** Consensus (A) says a one-card
  `verify A --seeds "<F words>"` "seats F and does not refuse it", and
  the ratify's B erratum says a one-card run "behaves as (A)". That run:
  - fails "no seed and no plate given" for @0, @1 and @3;
  - would leave @2 unconfirmed under §7 anyway.

  With Carol's N plates it is AT10 that refuses first: B-plate carries
  no stub of A's shapes (row L6232).

**Divergence walk** (classification as in the global rule):

| moment | (A) letter alone | (B) chain fp, else letter | (C) never | right outcome |
|---|---|---|---|---|
| M1 Carol's AT53 run above | exit 1 "not confirmed" (literal), or exit 0 only if N's fp confirms it (that is B) | exit 0, AT11 "sits in no shape" | exit 1 "seat @2, letter F: no seed and no plate given" | exit 0 |
| M1′ same, a wrong F-letter seed (another wallet's, or F without its passphrase) | exit 0 if letter fill counts as confirmed: a false PASS of AT53's own seed check | exit 1, §5c's wrong-seed text with N's fp | exit 1, "no seed and no plate given" plus the seed refused | refusal naming a wrong seed or passphrase |
| M2 Carol leaves out `--card N` | AT10 at @0 (all options) | same | same | AT10's remedy |
| M3 one-card run, seeds only for the unused seat (a holder of several seeds, no parent plate) | exit 0 on a letter-only check, contrary to §7's "a letter check alone passes on a swapped seat map" (L26320-26321) | "not confirmed" under §7, if §7 applies; the ratify's text says exit 0 | the right seed refused as "a wrong seed, … another card's seed" | §7's "not confirmed", remedied by a record or by `--card` |

Only (B) gives the right outcome at M1 and M1′. M3 is decided by §7 once
(B)'s one-card branch is stated to leave the seat unconfirmed.

## 2. Verdict: D, which is (B) with its one-card branch corrected

**The rule, D.**
- On an addendum with the Fingerprints TLV, an unused parent seat takes
  the master fingerprint declared for that seat by the first card given
  (in the order given) whose seat there has the same letter and whose
  shapes use it.
- It is then seated, confirmed and refused exactly as a seat that
  declares that fingerprint.
- When no such card is given, the seed of its letter fills it by letter,
  as §5c (c) does, and the seat is **unconfirmed**. §7's existing "not
  confirmed" failure applies; it is not an exit-0 pass.

**Why, from what the holder needs.**
- **Right answer at the printed command (M1).** Carol's own seed passes
  AT53 on A. Rows L6284 and L6343 then derive, where today they rest on
  an undecided point. Both (A) literal and (C) break them.
- **No wrong seat binding (M1′).** A wrong F-letter seed is refused with
  the existing wrong-seed-or-passphrase text, as `verify N` alone
  refuses it. This holds because the chain itself carries the evidence:
  - within a chain one letter is one seed, *Fresh letters* (L20831-20833
    and AT15);
  - chain check 6 makes the declared entries agree (L20537-20542).

  Under (A), AT53's seed check passes a seed that spends nothing.
- **No new exemption (M3).** With no card that declares the fingerprint,
  nothing ties the seed. §7's standing rule (r19 I1, E50) makes such a
  seat unconfirmed, and its remedies work:
  - a device record confirms it;
  - a plate leads, through AT10, to `--card <parent>`, which confirms it
    by fingerprint.

  (C) would instead call the right seed "a wrong seed … or another
  card's seed".
- **The ratify's cost line for B mostly goes.** No run passes a wrong
  seed:
  - the one-card run is "not confirmed";
  - the chain run refuses it.

  What still changes with the cards held is the failure text: "not
  confirmed" without the parent, the wrong-seed text with it. That is
  documentation only.
- **`00000000` is not a precedent for C.** A declared `00000000` "decides
  nothing, and only a plate … seats the seat" (§5c (e), L16316-16318;
  `SeatZeroFingerprint`). That is a seat whose fingerprint the card
  declares unknown. Here the fingerprint is known on the chain and is
  just not repeated on the addendum.

AT12's lines and the consensus rows are unchanged, as consensus §3
showed: AT12 never asks about a card that does not use the seat.

## 3. Exact texts

### 3a. SPEC §5d, a new addendum bullet

Insert it right before "- Shape 0 of an addendum carries an explicit
mapping (fields (j) and" (head L19952; scratch L19963). That puts it
after the *Its seat checks* bullet.

```
- **Its unused parent seats** (review r4 I-1, the AT11 must-decide). A
  parent seat that no shape of the addendum uses repeats the parent's
  letter and round on the addendum but has no Fingerprints entry there,
  since each shape writes the entries of the seats it uses (canonical
  rule 11). On an addendum with the Fingerprints TLV, seating (§5c)
  gives such a seat @<i>, in every verb, the master fingerprint that the
  first card given, in the order given, declares for its seat @<i> when
  that seat has the same letter and some shape of that card uses it
  (the parent, a successor that keeps the letter, or an addendum that
  uses the seat; within a chain one letter is one seed, *Fresh
  letters*), and seats it as a seat that declares that fingerprint: the
  given seed of its letter with that fingerprint fills it and is
  confirmed by it (§7 `verify`), and §5c (b) and (e) and their refusal
  texts apply unchanged, <card fp> in them being that fingerprint. When
  no card given has such a seat (a one-card run of the addendum, or a
  chain run whose other cards give seat @<i> another letter or do not
  use it), the seat has no fingerprint: the given seed of its letter
  fills it as §5c (c) fills a seat on a card without the Fingerprints
  TLV (two given seeds of its letter: (c)'s refusal), and a seat a seed
  so fills is unconfirmed: `verify` fails it with §7's "seat @<i> is
  not confirmed: …" unless a plate or device record for it is given,
  and `member` and `address` refuse it as they refuse any unconfirmed
  seat (§5c). A plate or record fills such a seat by its origin path,
  as on any seat (§4; AT10). AT11 reports a seat so filled "sits in no
  shape of this card".
```

### 3b. AT11 (head L20640-20642)

Replace:

```
  (letter <L>): sits in shapes <list>" when several do, and, on an
  addendum whose shapes do not use that parent seat, "seat @<i> (letter
  <L>): sits in no shape of this card".
```

with:

```
  (letter <L>): sits in shapes <list>" when several do, and, on an
  addendum whose shapes do not use that parent seat (a given seed fills
  it as *Its unused parent seats* says), "seat @<i> (letter <L>): sits
  in no shape of this card".
```

The *Seating in a chain run* text needs no change, in either the head
form or the consensus form: a seed that fills an unused parent seat of
the positional card fills a seat of it, so AT11 names it.

### 3c. Build impact (34)

This goes after the consensus's (33). Replace
"`fj1_at12_replaced_none_when_no_card_uses_the_seat`. (19), (20) and"
with:

```
> `fj1_at12_replaced_none_when_no_card_uses_the_seat`;
> (34) an addendum's unused parent seats: on a card with the
> Fingerprints TLV, the fingerprint the first card given whose seat
> has the same letter and is used by its shapes declares, by which the
> seed of its letter fills and confirms the seat; with no such card, a
> fill by letter that leaves the seat unconfirmed; and AT11's pointer
> to the rule (review r4 I-1, the AT11 must-decide; mr-codec
> `seating.rs`, mr-cli `verify`, `member`, `address`); row
> `fj1_at11_unused_parent_seat_seed`. (19), (20) and
```

### 3d. FOLLOWUPS `mr-fold-j1-build`

- **Surfaced line.** After the consensus's "; (33) by the review r4 I-1
  fold, …", add "; (34) by the AT11 must-decide fold,
  `design/agent-reports/fold-j1-at11-fold.md`". The controller
  substitutes the real report name.
- **After the (33) line, add:**

```
  - **(34)** (review r4 I-1, the AT11 must-decide) an addendum's unused parent seats: on a card with the Fingerprints TLV, the fingerprint the first card given whose seat has the same letter and is used by its shapes declares, by which the seed of its letter fills and confirms the seat; with no such card, a fill by letter that leaves the seat unconfirmed; and AT11's pointer to the rule (mr-codec `seating.rs`, mr-cli `verify`, `member`, `address`); row `fj1_at11_unused_parent_seat_seed`: `owed-to-build`.
```

### 3e. TRACE row

Insert it after `fj1_verify_at11_addendum_parent_seats` (head L6237).

```
| §5d | L19963 | "the given seed of its letter with that fingerprint fills it and is confirmed by it" | (review r4 I-1, the AT11 must-decide) Carol at her N kit when A reaches her, AT53's command (THEIR_SEEDS her seed F; her kit holds no plate for seat @2, review r3 I-4; G-plate came with A): `mr verify A --network testnet --card N --seeds "<F words>" --keys B-plate C-plate G-plate`: exit 0; AT11's lines are exactly "seat @0 (letter B): sits in shape 0", "seat @1 (letter C): sits in no shape of this card", "seat @2 (letter F): sits in no shape of this card", "seat @3 (letter G): sits in shape 0", in that order; no line contains "is not confirmed", "no seed and no plate given" or "no given seed has its fingerprint" (seed F fills A's @2 by the fingerprint N declares for its @2, which N's shape 0 uses). Alice at AX with B given without its passphrase (B′): `mr verify AX --network testnet --card N --seeds "<B′ words>" --keys C-plate F-plate`: exit 1, and stderr's "mr: " line is byte for byte the one `mr verify N --network testnet --seeds "<B′ words>" --keys C-plate F-plate` prints (one card, runnable today; AX's @0 takes N's @0 fingerprint, so the two runs seat alike); the same AX run with "<B words>": exit 0, and "seat @0 (letter B): sits in no shape of this card" is printed. With no card given that uses @0: `mr verify AX --network testnet --seeds "<B words>" "<C words>" "<F words>"`: exit 1, stderr holds "mr: seat @0 is not confirmed: give its device record or mk1 plate with `--keys`, or your kit notes' `--seat-check` values" (seed B fills AX's @0 by letter, unconfirmed; AX's own fingerprints confirm C and F); the same run with `--keys B0r0` added: exit 0, and "seat @0 (letter B): sits in no shape of this card" is printed | O | FJ1 | fj1_at11_unused_parent_seat_seed | |
```

**Fixtures.** Only existing ones are used:
- the cards N, A and AX;
- the seeds B, C, F and B′;
- the plates B-plate, C-plate, F-plate and G-plate;
- the record `B0r0` (TRACE L6100-6170).

AX (`multi(2,@1,@2)`) is the existing addendum whose unused parent seat
is @0, of letter B. B′ is the existing seed "of letter B that is not B,
standing for B given without its passphrase". So the wrong-seed control
needs no new F-letter seed, and nothing joins r4 I-2's `--hot-cold-seed`
list. AX's only shape has no seat that spends alone.

**Producing lines for each pin** (SPEC head, plus the new bullet,
"bullet"):

- **Run 1, exit 0.** Every card seat of A is filled, so the empty-seat
  check passes (L20674-20676):
  - @0 by B-plate and @1 by C-plate: by path, since A repeats N's letters
    and rounds (L19940-19944), and the chain stub check passes them
    (L20555-20561);
  - @2 by seed F, through the bullet: N is given, N's @2 has letter F,
    and N's shape 0 uses it;
  - @3 by G-plate.

  Seed F is confirmed by that fingerprint (bullet; §7 L26307-26311).
- **Run 1, the four AT11 lines.** AT11's forms and ascending order
  (L20636-20644). @1 and @2 take the "sits in no shape of this card"
  form, because A's only shape uses @0 and @3 (TRACE L6106-6108).
- **Run 1, no "not confirmed" and no empty-seat text.** As above.
- **Run 2, B′.**
  - AX's @0 takes N's @0 fingerprint (bullet).
  - AX's own @1 and @2 entries equal N's, by chain check 6
    (L20537-20542).
  - So the seating is N's: the same letters, fingerprints and plate
    paths, at round 0.
  - B′ fills no seat of AX or N, so *Seating in a chain run* does not
    exempt it, and §5c (b) and §7's refusal give the same line
    (L16252-16260, L26275-26283).
  - The comparison run, `verify N` alone, runs at head, which grounds
    the exact bytes.
- **Run 2, B.** Seed B fills AX's @0 by N's fingerprint (bullet), and
  AT11 prints the no-shape form.
- **Run 3, seeds only.**
  - No card given uses @0, so the bullet's second sentence applies:
    seed B fills @0 by letter, and the seat is unconfirmed.
  - §7 fails it (L26311-26313). The text is built in
    `crates/mr-cli/src/verify.rs:796-827`. Its ", exported at …" clause
    is only for a card without the TLV (verify.rs:808-816); AX has the
    TLV.
  - Seeds C and F are confirmed by AX's own entries.
  - No plate is given, so AT10 (a plate test, L20565-20574) cannot fire.
- **Run 3 with `--keys B0r0`.** A device record confirms the seat (§7
  L26308-26309). Records are keys in `verify` (L10410-10412). Seed B
  derives `B0r0`'s xpub, so the two agree (§5c (a)).

**Each run can fail against the other options.**
- Run 1 fails under (C), with an empty @2, and under (A) literal, with
  "not confirmed".
- Run 2's B′ run fails under (A): B′ is seated by letter, so a different
  line or exit 0. It also fails under (C), whose refusal has no
  fingerprint tail, since the seat has no fingerprint (`seating.rs`
  `no_fingerprint_seed`, L4224-4290).
- Run 3 fails under (C), whose seed B fills nothing, and under the
  ratify's B-as-(A), which gives exit 0.

## 4. Evidence: the code

- **Addenda are unbuilt.** `crates/mr-codec/src/header.rs:1100-1101`
  refuses the addendum flag as reserved, and `--card` is absent from
  `verify --help`. So the behaviour does not exist yet.
- **A card's per-seat fingerprints** come from its shapes:
  `card.rs:1702-1722`, where a seat no shape uses stays `None`.
- **Today's seating on a fingerprinted card behaves as (C).**
  - `has_fingerprints()` is `any(Some)` (`seating.rs:210-212`).
  - `would_fill` (`seating.rs:2508-2512`) seats a seed only when
    `Some(fp) == seat_fp[i]`.
  - So a `None` seat is never seat-filled. It ends in `fp_candidates`
    and then `no_fingerprint_seed` (L3942-3970, L4224-4290): "seat @2,
    letter F: no given seed has its fingerprint", with no tail. Or it
    ends in `missing()`.
  - A J1 build that reused seating unchanged would therefore fail
    Carol's AT53 run.
- **What D needs (Build impact (34)).**
  - Before seating the positional addendum, fill each `None` entry of an
    unused parent seat from the first given card whose same-letter seat
    some shape uses.
  - Otherwise, fill that seat by letter with `fill_seed(.., by_fp:
    false)`. `seat::unconfirmed_seed_seats` (`seat.rs:1054-1065`) then
    reports it unconfirmed, and verify's existing failure
    (verify.rs:796-827) prints the run-3 text.

## 5. Gate (scratch)

**Setup.** A scratch copy of SPEC, TRACE, FOLLOWUPS and
`scripts/trace-quote-check.py` plus its allowlist, from head
(`.../scratchpad/at11/`). I applied 3a, 3b, 3e, and (34) after a
stand-in (33), using `.../scratchpad/apply_at11.py`. Each replacement is
asserted unique.

```
before: 3856 rows with a Quote column: 3235 quote spec text, 621 cite none; 192 rows with a quote the spec does not hold (194 pieces: 0 new, 194 allowlisted); 0 stale allowlist entries; 0 unparsed   (exit 0)
after:  3857 rows with a Quote column: 3236 quote spec text, 621 cite none; 192 rows with a quote the spec does not hold (194 pieces: 0 new, 194 allowlisted); 0 stale allowlist entries; 0 unparsed   (exit 0)
```

- The new row's quote is found, and no quote is stranded. No allowlist
  entry is needed.
- `cargo run --locked -q -p mr-cli -- verify --help` at head exits 0. It
  lists `--network`, `--keys`, `--seeds` and `--seat-check`, and no
  `--card` (J1-new).

**Not covered.** The row's commands cannot run at head: `--card`,
addenda and the AX and A cards are unbuilt. The one-card comparison
`mr verify N … "<B′ words>" …` can run today; the J1 build's RED step
runs it.

## 6. Residual (not blocking)

- **N-1.** §7's "not confirmed" remedy also offers "your kit notes'
  `--seat-check` values". No value can confirm an unused parent seat:
  such a seat is not a seat of the addendum's check (L19946-19951), and
  a value naming the parent's set is checked only when the parent is
  given. The other two remedies, a record or a plate (which leads to
  AT10's `--card`), work. Documentation only.
- **N-2.** Under D, the wrong-seed text in a chain run says "not the
  card's <card fp>", where <card fp> is the parent's fingerprint. The
  bullet binds <card fp> to it. The wording is harmless.
