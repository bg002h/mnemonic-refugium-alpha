# Fold J slice J1, r1 stops: consensus critique (Opus on Fable)

Read-only on `spec/fold-j1` at `c867de9f`. Spec line numbers are unchanged
since `d1ed3e6f`, so both architects' line citations hold. Inputs: both
architect reports, the author's fold report, review r1 (I-1, I-4, I-7, I-9),
SPEC §3 *Shapes* and *Cards without the convention*, §5d, §7 `upgrade`
*Keys* and `member`, the `fj1_` TRACE rows and fixtures, and design note
§2.3. O3/O4 are not reopened.

Verdicts:

| point | verdict | gist |
|---|---|---|
| Q1 | MERGE | Opus D (rounds give the kind), and Fable's verify-needs-no-kind |
| Q2 | MERGE | Opus D (path form gives the round), and Fable's AT76 negative pin |
| Q3 | MERGE | Opus KIT_RECORDS, Fable's no-key negative, and the header re-pinned by code |
| Choice 6 | HOLD | Check 6 never sees the run's key: Fable's premise fails |

## Machine checks run

- `cargo build --locked`: ok. Chain verbs (`--supersedes`, `--room`,
  `--replace`, `--card`) are not built, so no chain run can be executed.
  Every chain case below is derived from the spec text, and each one says so.
- **Q2 premise** (a card with only some paths in the convention's form keeps
  its explicit paths). Settled by code: `crates/mr-codec/src/card.rs`
  `convention_form` (L844-864) returns `None` as soon as one seat's path is
  not `[270028', c', x']` with `x % 32 == i`. So a mixed md1 stays explicit,
  and no `upgrade` admission refuses a seat at the purpose number on an
  explicit card (grepped: `PURPOSE_NUMBER` appears only in convention
  builders and this test). The same function already reads a per-seat round
  as `x / 32`, which is exactly Opus D's reading.
- **Q3, the policy header.** `crates/mr-cli/src/member.rs` L420-458 prints
  "policy (for registration on a signer holding seat @<i>):" only when
  **exactly one** carried seat `counts`. `render.rs` L563-565 and `key_info`
  L991-1013 define `counts` as given with a known master fingerprint, and a
  kit's mk1 plate on a fingerprints card carries one. With keys for several
  seats it prints "… holding one of seats @0, @1, …:". This was run live:
  `cargo nextest run --locked -E 'test(/(^|::)m11_member_policy_signer_exact_xpubs$/)'`
  gave 1 passed, asserting "one of seats @0, @1" with a key for each seat.
- **Q3, the no-key text.** `m11_member_all_seats_supplied` gave 1 passed. It
  asserts "seat @1, letter B: no seed and no plate given" for a seat that
  nothing fills.
- **Choice 6 precedent.** `m13b_upgrade_keyed_md1` gave 1 passed. A keyed
  seat needs no key, and a given key that differs is refused ("`@0`: the md1
  card carries this seat's xpub, and record 1 is another key: `upgrade`
  keeps the md1's keys"; SPEC §7 `upgrade` *Keys*, L25499-25502).

---

## Q1: how a reader tells a successor's kind. MERGE (Opus D, plus one Fable line)

**Fable's A′ tested on Opus's cases.**
- **R4/RA** (both architects built it): a room successor that keeps N's two
  shapes at their σ, appends `wsh(multi(2,@0,@1))` and uses `--room 15`, so
  S_total is 18. A′ reads it as a carry-over. Its kept shapes print "replaces
  … sweep", which is correct, but shape 2 prints "matches no shape of the
  cards given: an addendum of card <dN> may be missing; give every card of
  this set with `--card`".
  - Advice lens: the user gives every card, the line comes back unchanged,
    and they go looking for an addendum that was never made.
  - `create --supersedes` for the same card knows its kind from `--room` and
    prints "shape 2 (id …): new on this card". One card then gets two
    different reports, from `create` and from `decode`.
  - Under D both print "new on this card". **This is the decisive case.**
- **A no-convention predecessor.** A′ compares fields (a) to (k) of the
  shape block. A card without the convention has no shape block (canonical
  rule 2 refuses the shape-table flag without the path-convention flag). A′
  reaches "room" only by accident, because P_0 differs (§3 L11288: the card
  "keeps its explicit paths in P"). D's first clause states it.

**Opus D tested on Fable's cases.**
- R: room under D, and the lines equal A′'s, since the display ids are unchanged.
- R2: every seat's round rose, so D reads room, as `fj1_decode_report_dropped_and_new` needs.
- R3 (B's false AT8, shape 0 on added seats only): seats @0 to @2 rose, so D
  reads room and shape 0 prints "new on this card". No false AT8.
- SA without A: @0 and @1 are kept at round 0, so D reads carry-over and
  shape 2 prints "its chain card was not given". That is correct.
- Fable's contiguity edge (an addendum not absorbed): D does not depend on
  the shapes, so it is unaffected.
- D never gives a false AT8. AT8 needs the carry-over reading, so some
  predecessor seat kept its round. Room successors raise every seat they
  keep strictly above the predecessor, since the predecessor is always given
  (*Changed seats and rounds*), and that includes the kept hot seat ("at the
  computed round", L20215).

**Where A′ is better.** SC2, a carry-over that seed-replaces every seat on a
fingerprints card. A′ labels each shape "replaces … sweep". D prints "new" and
"dropped … sweep". Both give the same action, and SC (privacy replacements
only) is byte for byte R, so no rule can split them. I accept that label
cost.

**Taken from Fable.** `verify` never needs the kind: AT11 and AT12 are per
seat (L20553-20590). Opus's text listed `verify` as a reader, which would
send an implementer looking for a use that does not exist. It is dropped and
stated.

**Final spec text.**

*Location:* SPEC §5d *Reports*, L20524-20529. Remove the `J1-OPEN-R1 Q1`
marker (L20538).

*Old:*
> A carry-over successor's shape k
> replaces the chain's shape k in σ order (carried when it uses no
> changed seat: a seat whose letter or round differs between the
> predecessor and the successor; swept otherwise). A room successor's
> shape replaces the chain shape with its display id, and is new when no
> chain shape has it; a chain shape no successor shape has is dropped.

*New:*
> **Which kind a reader sees** (review r1 I-4). The card carries no
> kind (design note O3, O4). `decode`, `export` and `create --supersedes`
> read a successor as a **room successor** when its predecessor (the card
> given whose digest is its `pred_digest`) has no path convention, or when
> every card seat that both the predecessor and the successor have has a
> higher round on the successor than on the predecessor; otherwise as a
> **carry-over successor**. A room successor raises every seat's round
> (*Changed seats and rounds*) and a carry-over keeps each seat not in
> `--replace` at its round, so this is the kind `create` made, except for a
> carry-over whose `--replace` names every seat of its predecessor, which is
> read and reported as a room successor (with privacy replacements alone it
> is byte for byte the room successor with the same shapes); `create
> --supersedes` prints the lines this rule gives, never its run's own kind.
> `verify` prints no line that depends on the kind (AT11 and AT12 are per
> seat). Read as a carry-over, successor shape k replaces the chain shape
> whose first chain slot equals its own (Σ_{j<k} S_j on the successor;
> σ_base + Σ_{j<k} S_j for an addendum's shape k, Σ_{j<k} S_j for the base
> card's), carried (AT8) when it uses no changed seat, a seat whose letter
> or round differs between the card that holds the chain shape and the
> successor, and swept (AT9) otherwise; a successor shape whose first chain
> slot no chain shape given has prints "shape <k> (id <id>): its chain card
> was not given", and no AT8 or AT9. Read as a room successor, successor
> shape k replaces the chain shape with its display id (AT9, never AT8), and
> is new when no chain shape given has it. Either way, a chain shape given
> that no successor shape replaces is dropped. A carry-over that replaced
> every predecessor seat therefore reports no shape carried: a shape on its
> kept addendum seats alone is reported swept (a sweep not needed, which
> moves no funds out of reach), or, without that addendum given, new on this
> card.

*Location:* §5d *`export` on a chain*, L20597-20598.
*Old:* "and, for each carried shape of a given carry-over successor (AT8),"
*New:* "and, for each shape a given successor's report gives AT8 (*Which
kind a reader sees*, above),"

**TRACE.**
- New row, `crates/mr-cli/tests/fj1_read.rs`:
  `| §5d | L20524 | "read a successor as a **room successor** when its predecessor" | (review r1 I-4) R4: a room successor of N, `--supersedes N --no-other-addenda --room 15 --shapes N3.shapes --keys @0=B0r1 @1=C1r1 @2=F2r1` (roles as N), N3.shapes N.shapes plus block 2 `template wsh(multi(2,@0,@1))` `slots none` (S_total 18, the fixture asserts it): `mr decode R4 --network testnet --card N` exit 0, stdout holds in this order "shape 0 (id <idN0>): replaces shape 0 of card <dN>: sweep its funds", "shape 1 (id <idN1>): replaces shape 1 of card <dN>: sweep its funds", "shape 2 (id <idR42>): new on this card", and no "carried over" and no "its chain card was not given"; R4's own `create` run prints the same three lines; `mr export R4 --network testnet --card N --seeds "<B words>" --keys <C's @1 and F's @2 plates of N> <C's @1 and F's @2 plates of R4>` + tip: exit 0, stdout begins "live card: <dR4> (set <idR4>)", "retired card: <dN> (set <idN>), replaced by <dR4>", and holds no "carried shape:" line; SC: `--supersedes N --no-other-addenda --replace @0 --replace @1 --replace @2 --word1 @0=B1 --word1 @1=C1 --word1 @2=F1 --keys @0=B0r1 @1=C1r1 @2=F2r1` (roles as N): exit 0, SC's strings equal R's (the fixture asserts it), and `mr decode SC --network testnet --card N` prints exactly `mr decode R --network testnet --card N`'s report lines; SC2, SC with seed replacements (`--word1 @0=H1 --word1 @1=J1 --word1 @2=G1 --keys @0=H0r1 @1=J1r1 @2=G2r1`, roles naming H, J, G): `mr decode SC2 --network testnet --card N` and SC2's own `create` run each print, in this order, "shape 0 (id <idSC20>): new on this card", "shape 1 (id <idSC21>): new on this card", "shape 0 (id <idN0>) of card <dN>: dropped by this card: sweep its funds into a shape of this card", "shape 1 (id <idN1>) of card <dN>: dropped by this card: sweep its funds into a shape of this card" | O | FJ1 | fj1_decode_kind_from_rounds | |`
- Change `fj1_decode_report_carried_and_swept`: append "; `mr decode SA
  --card N` (A not given): exit 0, AT9 for shape 0, AT8 for shape 1, and
  "shape 2 (id <idSA2>): its chain card was not given", no other line for
  shape 2". The quote is unchanged.
- Run: `cargo nextest run --locked -E 'test(/(^|::)fj1_decode_(kind_from_rounds|report_carried_and_swept)$/)'`. Expected: 2 tests, pass.

---

## Q2: a room successor's round on a card without the convention. MERGE (Opus D, plus Fable's pin)

**Fable's clause (round 1 only when the explicit path *is* the round-0 path)
tested on a round ≥ 1 case.**
- UM3 is an `upgrade` md1 with seat @0 at `m/270028'/1'/96'` (seat 0's
  round-3 form) and @1 at `m/48'/1'/1'/2'`. It stays explicit
  (`convention_form` returns `None`).
- Under Fable: the first room successor gives @0 round 0. Later successors
  compute 1 + the highest round on the cards given, so they give 1, 2, and
  then 3, whose path `m/270028'/1'/96'` is UM3's @0 key. That reuses the key.
  Giving UM3 as a retired `--card` does not help, because Fable's rule reads
  no round from it.
- Under Opus D: UM3's @0 has round 3, so the first successor gives it round
  4, and the chain never returns to 3. It holds even when UM3 is not given
  later, because rounds only rise from 4.
- **This is the decisive case.** The rule text alone settles it; the chain
  verbs are not built.

**Opus D tested on Fable's cases.** On BIP 48 cards (the fixtures) D gives
round 0, which is A and Fable's result. On the round-0-form seat it gives
round 1, Fable's result too. D needs no refusal, so Fable's objection to C
(a dead end, since `--round` conflicts with `--supersedes`) does not apply.
The residual (one seed at two seats, cross-index) is uncaught by both. Opus
lists it for the owner.

**Taken from Fable.** Fable pinned the negative case in
`fj1_succ_no_path_convention_then_runs` (keys at round 1, refused with AT76
naming the round-0 paths). The reviewer asked for exactly this ("Pin the
expected AT76 paths"), and Opus's change pins only the positive case.

**Final spec text.**

*Location:* SPEC §5d *Changed seats and rounds*, L20040-20046. This replaces
the marker.

*Old:*
> `create --supersedes` sets each changed
> seat's round to 1 + the highest round that seat (by card seat number)
> has on any card given to the run with `--supersedes` or `--card`
> (retired cards included); a seat on no card given to the run (a seat
> a room successor adds) gets round 0.
>   <!-- J1-OPEN-R1 Q2: the round of a seat whose card has no path convention (review r1 I-9) -->

*New:*
> `create --supersedes` sets each changed
> seat's round to 1 + the highest round that seat (by card seat number)
> has on any card given to the run with `--supersedes` or `--card`
> (retired cards included); a seat with no round on any card given
> gets round 0 (a seat a room successor adds, or a seat of a card
> without the path convention at a path not in the convention's form).
> A card without the path convention (an `upgrade` card at explicit
> paths, §3, whose successor is always a room successor) has no rounds
> field; on it, seat @<i> has round r when its origin path is
> `m/270028'/<coin>'/(32·r + i)'`, <coin> the coin type of the run's
> network, and no round at any other path (review r1 I-9). So a room
> successor never gives a seat the path that seat has on such a card:
> §3 keeps a card at explicit paths when only some of its paths have the
> convention's form.

**TRACE.**
- Change `fj1_succ_no_path_convention_then_runs`. Old tail: "run as it says
  with `--room 16 --shapes` U's template: exit 0, a room successor with the
  path convention". New tail: "run as it says with `--room 16 --shapes` U's
  template and `--keys @0=<U's seat-0 seed's record at m/270028'/1'/0'>
  @1=<U's seat-1 seed's record at m/270028'/1'/1'>`: exit 0, a room
  successor with the path convention whose rounds field lists no seat (every
  seat at round 0), read by `fj1_common` from the card; the same run with
  the keys at round 1 (`m/270028'/1'/32'`, `m/270028'/1'/33'`): exit 1,
  stderr holds, in this order, "`--room` on `--supersedes` makes a room
  successor (a full move): every seat gets a new round and every funded
  member is swept; drop `--room` and `--shapes` to replace only the
  `--replace` seats", "seat @0 (letter <L0>): export its key at
  m/270028'/1'/0'", "seat @1 (letter <L1>): export its key at
  m/270028'/1'/1'", then today's path refusal (§7 `create`); <L0>, <L1> U's
  seat letters, read from `mr decode`".
- New row, `crates/mr-cli/tests/fj1_succ.rs`:
  `| §5d | L20046 | "seat @<i> has round r when its origin path is" | (review r1 I-9) UM3: `mr upgrade --network testnet` of upgrade-bip48's two-seat md1 with seat @0's origin path m/270028'/1'/96' and seat @1's m/48'/1'/1'/2' (built with `m13b_common::Paths::Divergent`; the fixture asserts UM3 has no path-convention flag); its room successor `--supersedes UM3 --no-other-addenda --room 16 --shapes UM3.shapes --keys @0=<seat-0 seed's record at m/270028'/1'/128'> @1=<seat-1 seed's record at m/270028'/1'/1'>` (UM3.shapes one block, UM3's template in card seats, `slots none`; roles as upgrade-bip48's): exit 0, its rounds field lists @0 at round 4 and no other seat; with `@0=` the record at m/270028'/1'/0' (round 0, the path a rule without this clause gives): exit 1, stderr holds the `--room` line, then "seat @0 (letter <L0>): export its key at m/270028'/1'/128'" (AT76), then today's path refusal; UM0, UM3 with seat @0 at m/270028'/1'/0': its room successor with `@0=<record at m/270028'/1'/32'>`: exit 0, @0 at round 1; with `@0=<record at m/270028'/1'/0'>` (UM0's own @0 key): exit 1, the `--room` line then "seat @0 (letter <L0>): export its key at m/270028'/1'/32'" then today's path refusal | P | FJ1 | fj1_succ_explicit_convention_path_round | |`
- Run: `cargo nextest run --locked -E 'test(/(^|::)fj1_succ_(no_path_convention_then_runs|explicit_convention_path_round)$/)'`. Expected: 2 tests, pass.

---

## Q3: AT5's keys. MERGE (Opus KIT_RECORDS, plus Fable's negative case, with the header re-pinned)

**Fable's A (HOT_RECORD only) tested on the spec's own fixture.**
- HN is `alice=creator:B,D`. Shape 1 (J4_SHAPE_1) uses @0, @1 and @2.
  Alice's kit holds no plate for any of them.
- Under A, her line for seat @0 gives B0r0 and the hot record, so @1 has no
  key, and `member` refuses with "seat @1, letter D: no seed and no plate
  given" (the text pinned by `m11_member_all_seats_supplied`). So r1 I-1
  ("AT5 cannot run at the kit it is printed for") stays open on the fixture
  the spec already uses.
- Fable concedes this and moves to HN′, which hides the case rather than
  closing it. **This is the decisive case.**

**Fable's alternative fix (b) for the residual** (`--seeds "KIT_SEEDS"` in
place of SEAT_RECORD). `member` takes no passphrase (`export.rs` L434
`NO_SEED_ON_LINE`: "`member` and `export` take no passphrase: leave such a
seed out"). A kit seed with a BIP-39 passphrase therefore cannot fill its
seat through `--seeds`, and the kit has no plate for it, so (b) dead-ends
where SEAT_RECORD and KIT_RECORDS (records from the signer, passphrase
applied) do not. Opus's generalisation stands.

**Opus's row tested against code.**
- Opus pins 'a "policy (for registration on a signer holding" line naming
  seat @0'. With three counted keys, `member.rs` L445-457 prints "policy (for
  registration on a signer holding one of seats @0, @1, @2):" (run above).
  Opus's wording is loose but not false, and it is now pinned exactly.
- Opus also states that `fj1_add_at5_runs` "is unchanged" and puts it in the
  run command. That row pins "policy (for registration on a signer holding
  seat @3):". Dan's keys fill @0 (B's plate, which carries a fingerprint)
  and @3 on A's shape 0 (`wsh(multi(2,@0,@3))`), so the code prints "one of
  seats @0, @3", and the row cannot pass as written. It is re-pinned below.
  This is a defect in the r1 fold's re-pin; it makes no difference to which
  rule is chosen.

**Taken from Fable.** The negative run: Alice's line without the hot record
must be refused, naming @2. This proves the hot-seat part of the clause is
needed.

**Final spec text.** This is Opus's text verbatim.

*Location:* SPEC §5d AT5, L20682-20692. Remove the `J1-OPEN-R1 Q3` marker.

*Old:*
> `mr member <card strings> --network <net> --shape <k> --epoch 0 --slot
>   0 --for-spend --as policy --height H --time T --keys KIT_PLATES
>   "SEAT_RECORD" <chain cards>`, KIT_PLATES this kit's mk1 plates and
>   SEAT_RECORD the `[fingerprint/path]xpub` record this signer exports at
>   <path>, seat @<i>'s path; for another member, ask the creator for its
>   `--epoch` and `--slot`. Registering to sign needs no `--kits-updated`"
>   (review r8 M-3: <chain cards> as AT4's; review r1 I-1: SEAT_RECORD,
>   since a kit holds no mk1 plate for the seats its seeds fill). <path>
>   is seat @<i>'s path on the new card, printed filled. Each co-signer's
>   kit notes repeat the lines for the seats their seeds fill.

*New:*
> `mr member <card strings> --network <net> --shape <k> --epoch 0 --slot
>   0 --for-spend --as policy --height H --time T --keys KIT_PLATES
>   "SEAT_RECORD" KIT_RECORDS <chain cards>`, KIT_PLATES this kit's mk1
>   plates, SEAT_RECORD the `[fingerprint/path]xpub` record this signer
>   exports at <path>, seat @<i>'s path, and KIT_RECORDS, one
>   double-quoted value each, the record of every other seat shape <k>
>   uses that this kit holds no mk1 plate for: for a seat whose seed this
>   kit holds, the record that seed's signer exports at the seat's path on
>   this card; for the hot seat, the record the hot device exports at <hot
>   path>; leaving KIT_RECORDS out at a kit that holds a plate for every
>   other seat of shape <k>; for another member, ask the creator for its
>   `--epoch` and `--slot`. Registering to sign needs no `--kits-updated`"
>   (review r8 M-3: <chain cards> as AT4's; review r1 I-1: SEAT_RECORD and
>   KIT_RECORDS, since a kit holds no mk1 plate for the seats its seeds
>   fill, nor, when it lists the hot parent or `hot`, for the hot seat,
>   §5c). `KIT_RECORDS` and its clause ("and KIT_RECORDS … other seat of
>   shape <k>") are printed only when a role of the run that lists seat
>   @<i>'s letter also lists the letter of another seat shape <k> uses,
>   or, when shape <k> uses the hot seat, lists <P> or `hot`; the clause's
>   hot-seat part ("for the hot seat, … <hot path>; ") only when shape
>   <k> uses the hot seat. <path> is seat @<i>'s path and <hot path> the
>   hot seat's path on the new card, each printed filled. Each
>   co-signer's kit notes repeat the lines for the seats their seeds
>   fill, with the same test run on that kit's role alone.

**TRACE.**
- New row, `crates/mr-cli/tests/fj1_hot.rs`:
  `| §5d | L20684 | "the record of every other seat shape <k> uses that this kit holds no mk1 plate for" | (run what you print; review r1 I-1 residual) HN1 (HN's successor of `fj1_hot_at80_flags_run`, its `--seeds` run; @0 and @1 kept at round 0, the hot seat @2 at round 1): its AT5 lines for `--shape 1` (J4_SHAPE_1: @0, @1, @2) are exactly two, seat @0 (letter B) and seat @1 (letter D), each printing `KIT_RECORDS` and "for the hot seat, the record the hot device exports at m/270028'/1'/34'"; its lines for `--shape 0` print `KIT_RECORDS` without the hot-seat part. Alice's kit (creator:B,D, no mk1 plate) fills seat @0's shape-1 line: `mr member <HN1's strings> --network testnet --shape 1 --epoch 0 --slot 0 --for-spend --as policy --height H --time T --keys "<B0r0>" "<D1r0>" "<X1's record at m/270028'/1'/34'>" --card "<HN's strings>"`, H and T the tip: exit 0, stdout holds "policy (for registration on a signer holding one of seats @0, @1, @2):", no `--kits-updated` asked; the same without "<X1's record …>": exit 1, "seat @2, letter <X1>: no seed and no plate given". Bob's kit (heir:D: B's @0 plate of HN and HN1's hot-seat @2 plate) fills seat @1's shape-1 line with KIT_RECORDS left out: `… --keys <B's @0 plate> <HN1's @2 plate> "<D1r0>" --card "<HN's strings>"`: exit 0, the same "one of seats @0, @1, @2" line | O | FJ1 | fj1_add_at5_hot_shape_runs | |`
- Change `fj1_add_at5_runs`. Old: "exit 0, "policy (for registration on a
  signer holding seat @3):" on stdout, no `--kits-updated` asked; Alice's
  line (seat @0, letter B) … : exit 0, the same header naming seat @0". New:
  "exit 0, "policy (for registration on a signer holding one of seats @0,
  @3):" on stdout (B's @0 plate and G3r0 each give a seat with a
  fingerprint, `member.rs`), no `--kits-updated` asked, and no
  `KIT_RECORDS` on any of A's AT5 lines (no role lists B or G with another
  letter of A's shape; the fixture asserts it); Alice's line (seat @0,
  letter B) … : exit 0, the same header". The quote is unchanged.
- Run: `cargo nextest run --locked -E 'test(/(^|::)fj1_add_at5_(runs|hot_shape_runs)$/)'`. Expected: 2 tests, pass.

---

## Choice 6: I-7, `--keys` on a seat a Pubkeys TLV already keys. HOLD (Opus OBJECT, Important)

**Fable's ACCEPT rests on one claim:** "A key that differs from the TLV is
caught at step 10 by chain-wide check 6 with the new card in the chain."
Under the folded text this is false.
- L21129-21130 writes a kept or parent seat's Pubkeys entry "as the chain
  has it", not from the run's key. Check 6 therefore compares UK's entry
  with a copy of itself and always passes. No §5d check compares a parent
  seat's given key with the chain (grepped §5d for "Pubkeys": only check 6,
  L20178, L20813 and the I-7 sentence).
- I-6 (L19902-19904) computes the addendum's seat checks "each with the key
  that fills it in the run".

**Decisive case.** Run AK (A's command with `--addendum-to UK`) with `--keys
@0=[<B's fp>/270028'/1'/0']<K0r0's xpub>`.
- The fingerprint and path are right and the xpub is another seed's, so no
  fingerprint or path test fires.
- AK gets UK's @0 xpub, check 6 passes, and the kit sheets' `--seat-check`
  values hash K's key.
- Every later `address` at those kits then fills @0 from the card and is
  refused by its own seat check. The output is wrong in a printed artifact,
  and no refusal is given at `create`.
- Before the I-7 fold, check 6 would have refused it.
- This follows from the folded text alone, without a run.

**Fable's literal reading** ("takes a key" means required) also clashes
with the successor's text in the same section, which omits a keyed kept
seat's key (L20813, L20178). §7 `upgrade` *Keys* already settles this
pattern: a keyed seat takes the TLV's xpub, and a given key must be the same
(run above: `m13b_upgrade_keyed_md1` passes). Opus's fix applies that
pattern to chains.

**Final spec text.** This is Opus's text, with one tightening: the seat's
path must match. A room successor's kept seat is at a new round, so no entry
covers it and it still needs a key.

*Location:* SPEC §5d *What J1's `create` refuses until J2*, after "…; it
writes none otherwise (review r1 I-7: chain-wide check 6)." (L21131).
*Old:* (none; appended)
*New:*
> A seat whose path on the new card is its path on a card given to the run
> whose Pubkeys TLV keys it (a parent seat on an addendum, a kept seat on a
> carry-over successor) needs no `--keys`: `create` takes that entry as its
> key, the no-key texts of *Keys on a chain run* leave that seat out, and
> its seat checks use that entry. A key given for such a seat must equal the
> entry, else it is refused, exit 1, in step 10 right after the seat's key
> is read: "seat @<i>: this key is not the xpub card <d> carries for seat
> @<i>: give that seat no `--keys` (`mr` takes the card's), or its key from
> seed <L>'s signer at <path>", <d> the first card given that carries the
> entry, <L> the seat's letter and <path> its path on the new card, printed
> filled (review r1 I-7, owner choice 6; as §7 `upgrade` *Keys* keeps an
> md1's keyed seats).

*Location:* §5d *Keys on a chain run*, after "…, or kept by a room
successor)." (L20104).
*Old:* (none; inserted)
*New:*
> Neither takes a key for a seat a card given keys in its Pubkeys TLV at
> the seat's path on the new card (*What J1's `create` refuses until J2*).

**TRACE.** Extend `fj1_later_card_pubkeys`: "AK's command with `--keys
@3=G3r0` alone: exit 0, AK's strings equal those of the run with
`@0=B0r0`; AK's command with `@0=` the record `[<B's fp>/270028'/1'/0']<K0r0's
xpub>`: exit 1, exactly "mr: seat @0: this key is not the xpub card <dUK>
carries for seat @0: give that seat no `--keys` (`mr` takes the card's), or
its key from seed B's signer at m/270028'/1'/0'"; SK's command with `@0=`
that record: exit 1, the same text". Run: `cargo nextest run --locked -E
'test(/(^|::)fj1_later_card_pubkeys$/)'`. Expected: 1 test, pass.

---

## Notes outside the four points (one line each, not folded)

- Opus's AT4 hot-record note (co-signer roles without <P>) is unchanged here and is the owner's call.
- Fable's note on `--addendum-to` of a no-convention card (the rounds of a repeated parent seat) is a real undecided cell. File it for J2 or now; D's per-path reading would decide it the same way if the owner extends it.

## Severity

| item | grade |
|---|---|
| Q1, Q2, Q3 | each Important as stopped (r1 I-4, I-9, I-1); closed by the texts above |
| Choice 6 | **Important**, [fold] origin (the I-7 fold's "as the chain has it" with I-6's "the key that fills it in the run") |
| `fj1_add_at5_runs` header pin | Important as a TRACE defect (the row cannot pass against `member.rs`), [fold] origin (r1 I-1 re-pin); re-pinned under Q3 |
