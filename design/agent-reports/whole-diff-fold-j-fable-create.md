# Fable whole-diff review, fold J, slice `create`

Head: cae95c26 (merge of PR #100). Base: 29d99ab8. Date: 2026-10-18.
Probes: `/scratch/code/shibboleth/review-fj-create` (detached worktree at
cae95c26), `crates/mr-cli/tests/fable_create.rs` (probe file, not a TRACE
row; registered in that worktree's `tests/all.rs` only). Run logs there:
`target-probe-2.log`, `target-probe-3.log`.

Counts: 0 C / 1 I / 2 M / 0 N.

Read: `create/chainrun.rs` whole; `create.rs` chain-run sites (`seat_keys`,
rounds, numbering, slot layout and `with_chain`, carried rows, step 10's
chain re-check, AT77/AT89 report lines, keyed/untied seat filters);
`address.rs`, `member.rs`, `child.rs`, `upgrade.rs`, `create/rootrun.rs`,
`create/kitrun.rs`, `create/sibling.rs`, `create/policy.rs`,
`create/shapes.rs` diffs; `mr-codec` `Chain::read_all`, `layout`,
`addenda_of`, `report`; spec §5d *Dropping a seat*, *Changed seats and
rounds*, *Keys on a chain run*, *Fresh letters*, *Kit sheets of a later
card*, the `create` usage block (L26650-26657) and step list
(L21990-22006).

## Probe results (executed)

| probe | result |
| --- | --- |
| P1 room successor R of N drops @2; addendum of R adds @2 with seed F (N's @2 seed), N not given | exit 0; new @2 xpub == N's @2 xpub (same seed, path m/270028'/1'/2', fp c022b94b). **See I-1** |
| P1b same addendum with `--card N` | exit 1, AT15 "seed letter F at seat @2 is already used by card f79525197a3787c2" (correct) |
| P2 addendum of carry-over SA (A absorbed), shape over kept @2 (H r1), @3 (G r0); `mr address` (0,0,0) with seeds and `--kits-updated` | Rounds TLV {(2,1)}; sigma_base 3, S_total 18; address equals an independent derivation at chain index 2·σ = 6: tb1q6dhwxw3jhl5fztxheevh70r5gjf6kegxg268f2sd3ymv09r0yl3qxu7qc0. PASS |
| P3 carry-over S2 of carry-over S1 (N not given), `--replace @2` | S2's round at @2 = 2 (from S1's 1); a round-1 key refused with the path text. PASS |
| P4a addendum of SA (fingerprint chain), seed F's key at kept seat @2 (H) | exit 1, text "malformed: seat @2's Fingerprints entry differs between shape 0 of card … and shape 0 of card …". **See M-1** |
| P4b addendum of NP (no Fingerprints TLV), seed K's key at kept seat @0 (B), `--accept-typed-letter @3` | exit 0. **See M-2** |

## Important

### I-1 [spec gap; build conforms] A dropped seat re-added on the chain silently reuses the retired card's key when the retired card is not given

Repro: P1 (`fable_create_dropped_seat_readded_with_old_seed`). N has @2 =
seed F at round 0. Room successor R keeps @0, @1 only (AT89 "dropped"
line). An addendum of R adds @2 (a new seat is numbered above R's highest,
so @2 again), `--word1 @2=<F's word>`, F's round-0 key, N not given with
`--card`. `create` exits 0, and the addendum's @2 is N's @2 key: same
xpub, same path, same letter. With `--card N`, AT15 refuses it.

Cause: freshness (*Fresh letters*: "no card given to the run … names it")
and rounds (*Changed seats and rounds*: "the highest round that seat has
on any card given") are both defined over the cards given. The `create`
usage makes retired cards optional: `--card` gives "each addendum of the
live base card and any retired card", and only addenda have an
attestation (`--no-other-addenda`, step 4). R's header carries no letter
or round for a seat it dropped (`Chain::layout`'s `next_seat` is the max
`m` over the live base card and its addenda), so nothing on the cards a
run must be given names F at @2.

Consequence: one key on two policies of one chain (N's retired shapes
keep late deposits, *Heirs*). The spec says this never happens: AT15's
"a letter is never reused within a chain while its plates are kept", and
§7's collision rule "one key on two cards". R's kit sheets already give
every kit N's @2 plate (letter F, round 0) under "if this kit is new to
this set", so kits end up with two plates for one key, with different
stubs. No wrong address is printed (each policy's addresses are its own),
so not Critical. It fails open (no refusal, exit 0), so likelihood-test
condition (1) does not hold and it cannot be graded Minor. Conditions on
the path: a room successor drops a seat; a later addendum re-adds a seat
for the same person's seed; the creator leaves out the retired card,
which the usage permits and nothing prompts against.

Same root cause, not probed: a room successor of R that adds a seat with
N not given would also number it @2 and compute round 0.

For the owner or spec: options include requiring every retired card with
an attestation, as for addenda, or carrying the dropped seats' letters
and rounds on the room successor. As the spec reads, this is not a build
defect.

## Minor

### M-1 A kept seat given another seed's key on an addendum is refused as "malformed"

P4a. Fails closed (exit 1), but the text "malformed: seat @2's
Fingerprints entry differs between shape 0 of card 5a0f4d608707cc29 and
shape 0 of card 2370b6b185eacb54" blames card data, names the digest of
the card being made, and gives no remedy. A successor gets AT89 ("seat
@<i>: this key's fingerprint <fp> is not seed <L>'s …"). On an addendum,
`seat_keys` skips that check (`ch.kind != chainrun::Kind::Addendum`,
`create.rs` L1406), so the error comes from step 10's whole-chain decode.
Conditions: a wrong signer's record at a kept seat's path on an addendum
of a fingerprint chain.

### M-2 An addendum of a no-fingerprint chain takes any key at a kept parent seat

P4b. Seed K's key at kept seat @0 (letter B) is accepted, exit 0. This
matches the no-fingerprint design: nothing on the card ties a key to a
letter, a first card behaves the same, and the closing checklist's
`mr verify --seeds` catches it before the first deposit. Recorded only.
Conditions: no Fingerprints TLV, no Pubkeys TLV, a wrong record at a kept
seat, and the checklist not followed.

## Checked, no finding

- Rounds on a carry-over of a carry-over without N (P3): computed
  correctly, and a stale-round key is refused with the path text.
- Addendum σ_base and S_total on a carry-over chain, and the resulting
  address (P2), against an independent derivation.
- `sibling.rs` collision and letter-reuse texts now use `card_seat`, not
  the index among new seats. Addendum and successor remedies no longer
  print `--round`, which is an argument conflict on those runs.
- `seat_keys` refuses a key given for an unused parent seat.
  Placeholders stand in for unused parent seats and are never printed
  (kit `xpub` is `None`).
- The `member --for-spend` tail keeps each chain card's own set id on
  `--seat-check` and skips duplicate cards.
