# Fold J slice J1, r1 stops: consensus round, the Fable architect on the Opus report

Read-only on `spec/fold-j1` at `c867de9f`. Inputs: the two architect
reports (`fold-j1-r1-open-architect-opus.md`, below "report O";
`fold-j1-r1-open-architect-fable.md`, below "report F", my own), the
author's fold (`fold-j1-spec-r1-fold.md`), review r1, SPEC §5d, §3 and
§7, the `fj1_` TRACE rows, and the design note §2.3. Nothing committed.

Spec line numbers are at `c867de9f`; `git log d1ed3e6f..HEAD --
design/SPEC_refugium_mr1.md design/TRACE_mr_v0_1.md` is empty, so both
reports' line numbers still hold.

**Machine-settled before any judgement below.**
- `cargo build --locked`: ok, `mr 0.1.0-dev (c867de9f)`.
- Both reports assume `upgrade` keeps a *mixed* md1 (some paths in the
  convention's form, some not) at explicit paths with the flag clear.
  Settled by `crates/mr-codec/src/card.rs:844-865` (`convention_form`):
  any one path off the form returns `Ok(None)`, so `Admitted.convention`
  is `None` and the card is written at explicit paths; only a card whose
  every path has the form is converted (`upgrade.rs:231-233`). No
  refusal fires for a mixed card. Both reports' Q2 premise holds.
- Report F's choice-6 premise ("a key that differs from the TLV is caught
  at step 10 by chain-wide check 6") is **false**: the I-7 fold text
  (L21128-21131) writes a kept or parent seat's Pubkeys entry "as the
  chain has it", so the new card's entry equals the chain's and check 6
  compares equal entries. Nothing in §5d compares a given `--keys` for
  such a seat with the chain. (§7 does for `member`, `verify` and
  `address`, L26036-26037, L26697-26699, and `upgrade` does for the
  md1's own keyed seats, L25500-25502, built: `create.rs:2501`; neither
  is a `create --addendum-to`/`--supersedes` rule.)
- `verify` prints no AT8 or AT9 (L20544-20582: AT11 and AT12 are per
  seat, by letter, round and fingerprint). Report O lists `verify` among
  the readers that apply the kind; that is harmless but inexact, and the
  final Q1 text below drops it.

Verdicts: **Q1 CONCEDE, Q2 CONCEDE, Q3 CONCEDE, choice 6 CONCEDE.**
Report O's four answers each survive the counter-cases report F built,
and each of report F's answers fails one of report O's, or leaves open a
gap report O closes. The final texts are report O's, with the edits
marked below (one word trimmed in Q1; one second-generation clause added
to Q2's TRACE row).

---

## Q1 (r1 I-4): how a reader tells a successor's kind

**The two proposals.** F: A′, read a carry-over when S_total equals the
predecessor's and every chain shape given is *the same shape* at its σ
range (fields (a)-(k) and P_k with the Fingerprints and Pubkeys entries
left out). O: D, read a room successor when the predecessor has no path
convention, or when every predecessor seat the successor keeps has a
strictly higher round on the successor; else a carry-over.

**A′ on O's counter-case, R4** (= F's own RA: a room successor that
keeps N's two shapes at their σ, appends `wsh(multi(2,@0,@1))`, and gives
`--room 15` so S_total stays 18). A′ reads it as a carry-over; report F
conceded this and defended the outcome as "only the appended shape's
text". But the text A′ prints for shape 2 is "matches no shape of the
cards given: an addendum of card <dN> may be missing; give every card of
this set with `--card`", to a user who gave every card. That is a false
hint, and it sends the user hunting for a card that does not exist. A
room successor that copies the chain's shapes and lowers `--room` is
not contrived: it is the natural "roll over and add one shape" run. A′
fails here.

**D on F's counter-cases.**
- *S* (carry-over, `--replace @2`, Fingerprints TLV): @0 and @1 keep
  round 0 on both cards, so not every kept seat rose; D reads a
  carry-over. Shape 0 uses @2 (round 0 → 1): AT9. Shape 1 uses @0, @1:
  AT8. `fj1_decode_report_carried_and_swept` holds.
- *SA* (S with A given): the same; A's shape at σ 2 uses @0 and @3,
  neither changed: AT8 naming <dA>. Holds.
- *R2* (room, N's block 0 plus a new block, S_total 18): every kept seat
  rose; D reads a room successor; `fj1_decode_report_dropped_and_new`
  holds.
- *R3* (F's B-breaker: a room successor whose shape 0 at σ 0 uses only
  two added seats): every kept seat rose; room; shape 0 prints "new on
  this card", never AT8. D never prints AT8 on a room reading, so the
  one dangerous misread (a false "carried over, same addresses") is
  unreachable under D for any room successor, because a room successor
  always raises every kept seat (1 + the highest round on any card
  given, the predecessor always given) and its predecessor is identified
  by `pred_digest`, not by the reader's guess.
- *RA/R4*: room, correct (above).
- *A′'s contiguity edge* (a chain that fails AT74): D does not look at
  shapes, so a true carry-over stays a carry-over.

**D's one divergence, SC** (a carry-over whose `--replace` names every
predecessor seat), tested with the fixtures:
- Privacy replacements (`--word1 @0=B1 @1=C1 @2=F1`, keys at round 1): I
  checked each field against R's: shapes from the absorbed N, S_total 18
  (carry-over keeps it; R's is Σ S_k 2 + `--room` 16 = 18), every seat
  round 1, the same letters and seat map (N's `--seat-map B,C,F`,
  repeated on both), no horizon, no bundle list, the Fingerprints TLV of
  the same seeds, the same `pred_digest`/`pred_set_id`. Report O's
  "byte for byte R" holds, and its TRACE row asserts it, so the build
  checks it. Two identical cards must get one report, and under A′ they
  do too (A′ reads SC as a carry-over and prints AT9 for both shapes,
  the same lines D prints for R). No difference.
- Seed replacements at every seat on a fingerprints card (SC2): D prints
  "new" twice and "dropped … sweep" twice where the carry-over reading
  prints "replaces … sweep" twice. The same sweep, two labels; the spec
  already accepts that pair for room successors (L20533-20535).
- A kept addendum seat (`--supersedes N --card A --replace @0 @1 @2`):
  A's shape uses @0, a changed seat, so it is swept under either reading.
  For a hypothetical addendum shape on kept addendum seats only, D
  reports it swept (a sweep not needed, no funds out of reach); with
  that addendum not given, "new on this card", whose addresses the
  successor shares, so `export` on the successor finds the funds. Not
  worse than telling the user nothing.

**Implementation weight.** D compares two rounds fields. A′ needs an
implementer to strip the Fingerprints and Pubkeys entries out of each
P_k's TLV section and compare the rest field by field, a new comparison
path over md1 payload bits. Under the Sonnet-proof rule, D is the one a
Sonnet implementer cannot get wrong.

**Verdict: CONCEDE.** D is adopted. C (a kind bit) stays not
recommended, as both reports said: it needs O3/O4 reopened and buys only
SC2's labels.

**Final spec text** (report O's, with `verify` dropped from the reader
list since it applies no kind; one sentence added at the end for it).

Location: SPEC §5d *Reports*, L20524-20529.

Old:
> A carry-over successor's shape k
> replaces the chain's shape k in σ order (carried when it uses no
> changed seat: a seat whose letter or round differs between the
> predecessor and the successor; swept otherwise). A room successor's
> shape replaces the chain shape with its display id, and is new when no
> chain shape has it; a chain shape no successor shape has is dropped.

New:
> **Which kind a reader sees** (review r1 I-4). The card carries no
> kind. `decode`, `export` and `create --supersedes` read a successor as
> a **room successor** when its predecessor (the card given whose digest
> is its `pred_digest`) has no path convention, or when every card seat
> of the predecessor that the successor also has has a higher round on
> the successor than on the predecessor; otherwise as a **carry-over
> successor**. A room successor raises every seat's round (*Changed
> seats and rounds*) and a carry-over keeps each seat not in `--replace`
> at its round, so this is the kind `create` made, except for a
> carry-over whose `--replace` names every seat of its predecessor,
> which is read and reported as a room successor (with privacy
> replacements alone it is byte for byte the room successor with the
> same shapes); `create --supersedes` prints the lines this rule gives,
> never its run's own kind. Read as a carry-over, successor shape k
> replaces the chain shape whose first chain slot equals its own
> (Σ_{j<k} S_j on the successor; σ_base + Σ_{j<k} S_j for an addendum's
> shape k, Σ_{j<k} S_j for the base card's), carried (AT8) when it uses
> no changed seat, a seat whose letter or round differs between the card
> that holds the chain shape and the successor, and swept (AT9)
> otherwise; a successor shape whose first chain slot no chain shape
> given has prints "shape <k> (id <id>): its chain card was not given",
> and no AT8 or AT9. Read as a room successor, successor shape k
> replaces the chain shape with its display id (AT9, never AT8), and is
> new when no chain shape given has it. Either way, a chain shape given
> that no successor shape replaces is dropped. A carry-over that
> replaced every predecessor seat therefore reports no shape carried: a
> shape on its kept addendum seats alone is reported swept (a sweep not
> needed, which moves no funds out of reach), or, without that addendum
> given, new on this card. `verify` applies no kind: AT11 and AT12 are
> per seat.

Remove the `J1-OPEN-R1 Q1` marker at L20538.

Location: SPEC §5d *`export` on a chain*, L20597-20598.
Old: "and, for each carried shape of a given carry-over successor (AT8),"
New: "and, for each shape a given successor's report gives AT8 (*Which
kind a reader sees*, above),"

**TRACE** (report O's, unchanged; `crates/mr-cli/tests/fj1_read.rs`).
- New row:
  `| §5d | L20524 | "read a successor as a **room successor** when its predecessor" | (review r1 I-4) R4: a room successor of N, `--supersedes N --no-other-addenda --room 15 --shapes N3.shapes --keys @0=B0r1 @1=C1r1 @2=F2r1` (roles as N), N3.shapes N.shapes plus block 2 `template wsh(multi(2,@0,@1))` `slots none` (S_total 18, the fixture asserts it): `mr decode R4 --card N` exit 0, stdout holds in this order "shape 0 (id <idN0>): replaces shape 0 of card <dN>: sweep its funds", "shape 1 (id <idN1>): replaces shape 1 of card <dN>: sweep its funds", "shape 2 (id <idR42>): new on this card", and no "carried over" and no "its chain card was not given"; SC: `--supersedes N --no-other-addenda --replace @0 --replace @1 --replace @2 --word1 @0=B1 --word1 @1=C1 --word1 @2=F1 --keys @0=B0r1 @1=C1r1 @2=F2r1` (roles as N): exit 0, SC's strings equal R's (the fixture asserts it), and `mr decode SC --card N` prints exactly `mr decode R --card N`'s report lines; SC2, SC with seed replacements (`--word1 @0=H1 --word1 @1=J1 --word1 @2=G1 --keys @0=H0r1 @1=J1r1 @2=G2r1`, roles naming H, J, G): `mr decode SC2 --card N` and SC2's own `create` run each print, in this order, "shape 0 (id <idSC20>): new on this card", "shape 1 (id <idSC21>): new on this card", "shape 0 (id <idN0>) of card <dN>: dropped by this card: sweep its funds into a shape of this card", "shape 1 (id <idN1>) of card <dN>: dropped by this card: sweep its funds into a shape of this card" | O | FJ1 | fj1_decode_kind_from_rounds | |`
- Change `fj1_decode_report_carried_and_swept` (TRACE L6192): append
  "; `mr decode SA --card N` (A not given): exit 0, AT9 for shape 0, AT8
  for shape 1, and "shape 2 (id <idSA2>): its chain card was not given",
  no other line for shape 2". Quote unchanged.
- Run: `cargo nextest run --locked -E 'test(/(^|::)fj1_decode_(kind_from_rounds|report_carried_and_swept)$/)'` → 2 tests, pass.

Report F's row `fj1_succ_kind_read_by_shape_content` is withdrawn.

---

## Q2 (r1 I-9): the round on a room successor of a card without the convention

**The two proposals.** F: A plus one clause: such a seat counts as round
−1 (round 0 on the successor), except a seat whose explicit path is
already its round-0 path, which gets round 1. O: D: a seat of such a
card has round r when its origin path is `m/270028'/<coin>'/(32·r+i)'`
(the run's coin), else no round; the existing "1 + highest" rule does
the rest.

**Both on the agreed hole** (UM: @0 at `m/270028'/1'/0'`, @1 at
`m/48'/1'/1'/2'`, kept explicit by `card.rs:844-865`). F: @0 gets round
1 by the clause. O: @0 reads round 0, so 1 + 0 = 1. Same card, same
AT76.

**F's clause on O's wider case, UM2** (@0 at `m/270028'/1'/32'`, the
round-1 form; @1 BIP 48). First room successor: F gives @0 round 0
(path `0'`, no reuse yet); O reads @0 as round 1 and gives round 2
(`64'`). Second room successor, `--supersedes <first> --card UM2
--no-other-addenda --room 16`: under F, @0's highest round on any card
given is 0 (UM2's @0 has none), so round 1, path `32'`, **UM2's own
key**, while UM2 is given and the kits keep it. Under O, 1 + max(2, 1)
= 3, path `96'`. F's clause protects one generation at one round; O's
rule protects every generation at every round the explicit card
states. Decisive against F.

**O's rule on F's cases.** The BIP 48 card U (`upgrade-bip48`): no path
in the form, every seat round 0, as F's A. The coin-mismatch card (an
explicit `m/270028'/0'/0'` on a testnet run): O gives no round, round 0,
path `m/270028'/1'/0'`, another coin, so another key; no reuse, and the
same result as F's clause (that path is not "already that path").

**Residual, the same under both** (report O named it): one seed at two
seats of an explicit card where seat j's path has seat i's form. Not
folded by either; owner's note.

**Verdict: CONCEDE.** D is adopted; its text needs no refusal and no new
flag, and it is the existing rounds rule applied to a round the card
states by its path.

**Final spec text** (report O's, unchanged).

Location: SPEC §5d *Changed seats and rounds*, L20040-20046.

Old:
> `create --supersedes` sets each changed
> seat's round to 1 + the highest round that seat (by card seat number)
> has on any card given to the run with `--supersedes` or `--card`
> (retired cards included); a seat on no card given to the run (a seat
> a room successor adds) gets round 0.
>   <!-- J1-OPEN-R1 Q2: the round of a seat whose card has no path convention (review r1 I-9) -->

New:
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

**TRACE** (`crates/mr-cli/tests/fj1_succ.rs`; report O's rows, the new
row extended by the second-generation clause that decides this point).
- Change `fj1_succ_no_path_convention_then_runs` (TRACE L6257): replace
  "exit 0, a room successor with the path convention" with "exit 0, a
  room successor with the path convention whose rounds field lists no
  seat (every seat at round 0: @0 at m/270028'/1'/0', @1 at
  m/270028'/1'/1'), read by `fj1_common` from the card".
- New row:
  `| §5d | L20046 | "seat @<i> has round r when its origin path is" | (review r1 I-9) UM: `mr upgrade --network testnet` of the owner-heir md1 of `upgrade-bip48` (`scripts/fold-i-identity.py`; test seeds A, B of tag m13b, Fingerprints TLV) with seat @0's origin path m/270028'/1'/0' and seat @1's m/48'/1'/1'/2' (the fixture asserts UM has no path-convention flag); its room successor `--supersedes UM --no-other-addenda --room 16 --shapes UM.shapes --keys @0=<A's record at m/270028'/1'/32'> @1=<B's record at m/270028'/1'/1'>`: exit 0, @0 at round 1 and @1 at round 0 (rounds field lists @0 only); with `@0=<A's record at m/270028'/1'/0'>` (UM's own @0 key): exit 1, stderr "seat @0 … export its key at m/270028'/1'/32'" (AT76) then today's path refusal. UM2: UM with seat @0's path m/270028'/1'/32' (the fixture asserts no path-convention flag); its room successor UM2S with `@0=<A's record at m/270028'/1'/64'> @1=<B's record at m/270028'/1'/1'>`: exit 0, @0 at round 2; UM2S's room successor, `--supersedes UM2S --card UM2 --no-other-addenda --room 16 --shapes UM.shapes --keys @0=<A's record at m/270028'/1'/96'> @1=<B's record at m/270028'/1'/33'>`: exit 0, @0 at round 3 and @1 at round 1 (never @0 at m/270028'/1'/32', UM2's key); with `@0=<A's record at m/270028'/1'/32'>`: exit 1, AT76 "seat @0 … export its key at m/270028'/1'/96'" then today's path refusal | P | FJ1 | fj1_succ_explicit_convention_path_round | |`
- Run: `cargo nextest run --locked -E 'test(/(^|::)fj1_succ_(no_path_convention_then_runs|explicit_convention_path_round)$/)'` → 2 tests, pass.

Report F's row `fj1_succ_no_path_convention_collision_round_1` is
withdrawn.

---

## Q3 (I-1 residual): AT5's key for the hot seat

**The two proposals.** F: `"HOT_RECORD"` on AT5, printed when shape <k>
uses the hot seat, "in place of seat @<h>'s mk1 plate when this kit
holds none"; the row moves to HN′ (one seed per signing kit) because a
second residual, a kit holding two seeds of one shape, leaves AT5
unrunnable at Alice's HN kit whatever Q3 decides; reported, not folded.
O: the same A, generalised to `KIT_RECORDS`: the record of every other
seat of shape <k> this kit holds no mk1 plate for (a seat whose seed
the kit holds, or the hot seat at a kit that lists <P> or `hot`), with
an explicit print condition.

**F on O's case** (HN as fixtured, `alice=creator:B,D`, shape 1
`J4_SHAPE_1` over @0, @1, @2): report F already conceded it. Alice's
AT5 line for seat @0 carries `"<B0r0>"` and, under F, `"HOT_RECORD"`;
it still lacks @1 (D, her own seed, no plate). `member --as policy`
refuses. Unrunnable, with the residual left to the owner.

**O on F's case** (HN′, `alice=creator:B`, `dana=cosigner:D`): Alice
lists B = <P>, shape 1 uses the hot seat → KIT_RECORDS printed with the
hot-seat part; no other seat letter of shape 1 is hers, so KIT_RECORDS
holds the hot record alone, which is exactly F's `"HOT_RECORD"`. Dana
(D only, not <P>, not `hot`) holds B's @0 plate and the hot seat's @2
plate (§5c L24551-24553, "the hot seat's mk1 plate in every other kit"):
KIT_RECORDS is left out at her kit, as F's row had it. O's rule gives
F's output on F's fixture and also runs on O's.

**O's print condition, checked on the unchanged row.**
`fj1_add_at5_runs` (A's shape over @0 = B and @3 = G; roles alice:B,
dan:G, bob:C, carol:F): no role lists two letters of that shape and it
has no hot seat, so no `KIT_RECORDS` prints; report O's claim that the
row is unchanged holds. On HN1 (shape 0 over @0, @1; shape 1 over @0,
@1, @2): alice lists B and D, so both shapes' lines print KIT_RECORDS,
shape 1's with the hot-seat part. The per-kit repeat ("the same test
run on that kit's role alone") keeps Bob's kit notes free of it.

**Verdict: CONCEDE.** O's text is F's A plus the one clause F itself
offered as fix (a) for the second residual, and it closes both in one
edit. The only objection I weighed is length; the condition is explicit
and decidable from the roles, which the Sonnet-proof rule asks for.

**Final spec text** (report O's, unchanged).

Location: SPEC §5d AT5, L20682-20692.

Old:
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
>   <!-- J1-OPEN-R1 Q3: … -->

New:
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

Remove the `J1-OPEN-R1 Q3` marker.

**TRACE** (report O's row, unchanged; `crates/mr-cli/tests/fj1_add.rs`
beside `fj1_add_at5_runs`, or `fj1_hot.rs`; the build picks one and
lists it in `all.rs`).
`| §5d | L20684 | "the record of every other seat shape <k> uses that this kit holds no mk1 plate for" | (run what you print; review r1 I-1 residual) HN1 (HN's successor of `fj1_hot_at80_flags_run`, its `--seeds` run; @0 and @1 kept at round 0, the hot seat @2 at round 1): its AT5 lines for `--shape 1` (J4_SHAPE_1: @0, @1, @2) are exactly two, seat @0 (letter B) and seat @1 (letter D), each printing `KIT_RECORDS` and "for the hot seat, the record the hot device exports at m/270028'/1'/34'"; its lines for `--shape 0` print `KIT_RECORDS` without the hot-seat part. Alice's kit (creator:B,D, no mk1 plate) fills seat @0's shape-1 line: `mr member <HN1's strings> --network testnet --shape 1 --epoch 0 --slot 0 --for-spend --as policy --height H --time T --keys "<B0r0>" "<D1r0>" "<X1's record at m/270028'/1'/34'>" --card "<HN's strings>"`: exit 0, a "policy (for registration on a signer holding" line naming seat @0, no `--kits-updated` asked. Bob's kit (heir:D: B's @0 plate and HN1's hot-seat plate) fills seat @1's shape-1 line with KIT_RECORDS left out: `… --keys <B's @0 plate> <HN1's @2 plate> "<D1r0>" --card "<HN's strings>"`: exit 0, the same line naming seat @1 | O | FJ1 | fj1_add_at5_hot_shape_runs | |`
Run: `cargo nextest run --locked -E 'test(/(^|::)fj1_add_at5_(runs|hot_shape_runs)$/)'` → 2 tests, pass.

Report F's row `fj1_succ_at5_hot_shape_runs` (HN′) is withdrawn; HN′ is
not needed once the two-seed kit runs.

Report O's note on AT4's `"HOT_RECORD"` at a kit that holds the hot
plate (a creator role not listing <P>) is outside the question; I agree
it is a real gap and the same role test closes it. Owner's call, as O
said.

---

## Choice 6 (I-7): `--keys @0=` on a seat the chain's Pubkeys TLV keys

**The two positions.** F: ACCEPT, not Important: "takes a key for every
seat its shapes use" is literal, so a Sonnet implementer meets a
required key; a differing key is caught by chain-wide check 6. O:
OBJECT, Important: undecided (the successor's "…" excuses a kept seat
the Pubkeys TLV keys, L20812-20813, so "takes" cannot mean "requires"
there, and nothing says it means "requires" on an addendum), and a
wrong output: the I-7 fold writes a kept or parent seat's entry "as
the chain has it" while the I-6 fold computes the addendum's seat
checks "each with the key that fills it in the run", and no check
compares the two.

**F's premise, tested.** False (machine-settled above): the new card's
entry equals the chain's by construction, so check 6 passes whatever
record the run was given for that seat. F's ACCEPT rested on a check
that cannot fire.

**O's wrong-output case, walked.** `create --addendum-to UK --keys
@0=[<B's fp>/270028'/1'/0']<another xpub> @3=G3r0`. Step 10: the key is
at its path (no path refusal); UK has B's fingerprint (a keyed md1 of
`m13b_upgrade_keyed_md1`'s kind carries both TLVs), and the record's
fingerprint matches, so no fingerprint refusal; no spec text compares
the xpub with UK's entry. The card writes UK's xpub for @0 (correct
card), the kit sheets' `--seat-check` values hash the other xpub (I-6's
"the key that fills it in the run"), and every later `address`,
`member` and `verify` fills @0 from the Pubkeys TLV "in every mode"
(L26697) and compares the sheet's value against it: the sheet is wrong
for life, and the holder is told a key may be forged. `create` printed
a kit sheet it cannot stand behind. That is a wrong output of the kind
that still gates (CLAUDE.md: "defects in what a tool *claims* to have
done"). The trigger needs a record with the right fingerprint and path
and another xpub, which is a cross-pasted record, not a typo; narrow,
but reachable, and the fix is three sentences that also settle the
undecided point.

**O's fix, checked against the rest of §5d.** It mirrors `upgrade`'s
own rule for the md1's keyed seats (L25500-25502, built,
`create.rs:2501`: a `--keys @i=` for a keyed seat must be the md1's
key) and `member`/`verify`/`address`'s (L26036, L26697), so `create` on
a chain stops being the one verb that takes a differing key for a
keyed seat without a word. It agrees with the successor's "…" rule
(L20812-20813) and with the kept hot seat's "from the predecessor's
Pubkeys TLV or the `--keys` given" (L20177-20178). A room successor's
kept seats are at new rounds, so no chain entry is "at its path on the
new card" and they still need `--keys`, as the room successor's "…"
says. The existing row's `@0=B0r0` equals UK's entry, so it stays
exit 0.

**Verdict: CONCEDE.** Important, [fold] origin (the I-7 fold text made
the card's entry independent of the run's key without saying what a
given key is checked against). O's fix text and TRACE extension are
adopted.

**Final spec text** (report O's, unchanged).

Location: SPEC §5d *What J1's `create` refuses until J2*, append after
"…; it writes none otherwise (review r1 I-7: chain-wide check 6)." at
L21131:
> A seat whose key at its path on the new card is a Pubkeys entry of
> a card given to the run (a parent seat on an addendum, a kept seat
> on a carry-over successor) needs no `--keys`: `create` takes that
> entry as its key, the no-key texts of *Keys on a chain run* leave
> that seat out, and its seat checks use that entry. A key given for
> such a seat must equal the entry, else it is refused, exit 1, in
> step 10 right after the seat's key is read: "seat @<i>: this key is
> not the xpub card <d> carries for seat @<i>: give that seat no
> `--keys` (`mr` takes the card's), or its key from seed <L>'s
> signer at <path>", <d> the first card given that carries the
> entry, <L> the seat's letter and <path> its path on the new card,
> printed filled (review r1 I-7, owner choice 6).

Location: SPEC §5d *Keys on a chain run*, L20099-20100, after "takes a
key for every seat its shapes use", insert "(but a seat a card given
keys in its Pubkeys TLV, *What J1's `create` refuses until J2*)".

**TRACE.** Extend `fj1_later_card_pubkeys` (TRACE L6233), appending:
"AK's command with `--keys @3=G3r0` alone: exit 0, AK's strings equal
those of the run with `@0=B0r0`; AK's command with `@0=` the record
`[<B's fp>/270028'/1'/0']<K0r0's xpub>`: exit 1, exactly "mr: seat @0:
this key is not the xpub card <dUK> carries for seat @0: give that seat
no `--keys` (`mr` takes the card's), or its key from seed B's signer at
m/270028'/1'/0'"". Quote unchanged.
Run: `cargo nextest run --locked -E 'test(/(^|::)fj1_later_card_pubkeys$/)'` → 1 test, pass.

---

## Choices 1-5

Both reports ACCEPT all five with the same reasons. AGREED, nothing to
add. On choice 5, report O's optional Minor (pin one refused-run case,
the warning then "mr: …", in `fj1_hot_room_keeps_child_warning`) is a
fair FOLLOWUPS line, not a fold.

## Tally

| point | verdict | decisive case |
|---|---|---|
| Q1 | CONCEDE (D, rounds) | A′ misreads R4 and prints a false "an addendum may be missing"; D never prints a false AT8 and never misreads a room successor; SC is byte for byte R |
| Q2 | CONCEDE (D, round from the path's form) | UM2 (@0 at the round-1 form): F's clause reuses UM2's key at the second successor; D never does |
| Q3 | CONCEDE (KIT_RECORDS) | At HN as fixtured, F's A leaves Alice's AT5 line without @1; O's rule gives F's output on HN′ and runs on HN1 |
| choice 6 | CONCEDE (OBJECT, Important, [fold]) | F's "check 6 catches it" is false: the entry is written from the chain; the kit sheet's seat check then hashes the other key for life |

Markers to remove: all three `J1-OPEN-R1` comments (L20046, L20538,
L20692). Rows withdrawn from report F: `fj1_succ_kind_read_by_shape_content`,
`fj1_succ_no_path_convention_collision_round_1`,
`fj1_succ_at5_hot_shape_runs`. Rows adopted: `fj1_decode_kind_from_rounds`,
`fj1_succ_explicit_convention_path_round` (extended),
`fj1_add_at5_hot_shape_runs`; changed: `fj1_decode_report_carried_and_swept`,
`fj1_succ_no_path_convention_then_runs`, `fj1_later_card_pubkeys`.
