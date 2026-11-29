# Fold J slice J1, r1 open questions: independent architect (Opus)

Read-only on `spec/fold-j1` at `d1ed3e6f`. Inputs: SPEC §5d, §3 *Shapes*
(identity, canonical rules, *Cards without the convention*), §5c/§7
hot-seat plate rule, the `fj1_` TRACE rows and fixtures, review r1, and
the author's fold report. Ran `cargo build --locked` (ok; the built
`mr create --help` has no `--supersedes`/`--replace` yet, so chain
commands below are spec-forward; `--word1` is a repeatable one-value
flag, `create.rs:156`, so repeated `--word1`/`--replace` are written as
separate flags).

Summary: Q1 → **D (new): the kind is read from rounds**, no wire change,
no reopening of O3/O4. Q2 → **D (new): an explicit path in the
convention's form counts as that round**; otherwise A. Q3 → **A,
generalised** to every seat the kit holds no plate for. Choices: 5
ACCEPT, 1 OBJECT (I-7 keys on a Pubkeys chain: **Important**).

---

## A. The three stops

### Q1 (r1 I-4): how a reader tells a successor's kind

**The author's claim, checked.** It holds for A and B as written.
- A (match by B_k without the TLVs): counter-case built. **R4**, a room
  successor of N: `--supersedes N --no-other-addenda --room 15 --shapes
  N3.shapes`, N3.shapes = N.shapes plus block 2 `template
  wsh(multi(2,@0,@1))`, `slots none`. Σ S_k = 3, S_total = 3 + 15 = 18 =
  N's. Its first two slots hold N's two shapes at N's σ ranges, so A
  reads it as a carry-over, and shape 2 prints "its chain card was not
  given" although every card was given. (N's shapes still print AT9,
  since every round rose, so the misread is that one line.)
- B (σ position only): R2 reads as a carry-over and its new shape 1
  prints "replaces shape 1 of card N", against
  `fj1_decode_report_dropped_and_new`. Confirmed.
- The flaw is the same in both: they read the kind from **shape
  structure**, which a room successor may copy exactly. The card
  already carries a field that the two kinds treat differently by
  definition: **rounds**.

**Pick: D, the rounds rule (no wire bit, O3/O4 untouched).**
- A room successor raises every seat's round to 1 + its highest round
  on any card given, and its predecessor is always given (`--supersedes`).
  So every predecessor seat it keeps has a strictly higher round on it.
- A carry-over keeps every seat not in `--replace` at its round.
- Seat @0 is on both cards (canonical rule 5; a successor drops only
  top seats). So the compared set is never empty.
- A predecessor without the path convention has only room successors
  and no rounds. The rule's first clause covers it.
- R, R2, R4 → room. S, SA, HN1 → carry-over. All of them read correctly,
  R4 included.

**D's one divergence from the run, and why it is benign.** A carry-over
whose `--replace` names **every** predecessor seat raises every round,
so D reads it as a room successor. Build it: **SC** = `--supersedes N
--no-other-addenda --replace @0 --replace @1 --replace @2 --word1 @0=B1
--word1 @1=C1 --word1 @2=F1 --keys @0=B0r1 @1=C1r1 @2=F2r1` (roles as
N). SC has N's shapes, letters B, C, F, every seat at round 1, S_total
18, N's horizon and bundle, and the same link. That is **byte for byte
R**. No rule can give SC and R different reports without a kind bit,
and the two cards should not get different reports, since they are
the same card. Where the outputs differ:
- With a seed replacement on a fingerprints card, the room reading
  prints "dropped" plus "new" where the carry-over reading prints
  "replaces". The spec already accepts that pair for room successors
  ("which sweeps the same funds").
- A shape that uses only kept addendum seats is reported as swept,
  never as carried. This is conservative: the sweep is not needed, but
  no funds are left behind. I keep AT8 out of the room reading on
  purpose. Applying the carried test there would let a room successor
  made without an addendum, on a card without fingerprints, claim
  "carried over, same addresses" for a shape at another seed's
  addresses. That is the dangerous direction, since the order of a
  successor then says not to sweep it.
- If that addendum is also not given to the reader, its shape reads
  "new on this card" where the run's kind would print "its chain card
  was not given". Neither line tells the reader to sweep, and AT1/AT2
  asks for every card.

C, the kind bit, is exact, but it needs the owner to **reopen O3/O4**
(design note §2.3). It buys only the conservative edge above. I do not
recommend it. If the owner reopens anyway, D's text is not needed.

**Fold text (SPEC §5d *Reports*).**

Old (L20524-20529):
> A carry-over successor's shape k
> replaces the chain's shape k in σ order (carried when it uses no
> changed seat: a seat whose letter or round differs between the
> predecessor and the successor; swept otherwise). A room successor's
> shape replaces the chain shape with its display id, and is new when no
> chain shape has it; a chain shape no successor shape has is dropped.

New:
> **Which kind a reader sees** (review r1 I-4). The card carries no
> kind. `decode`, `export`, `verify` and `create --supersedes` read a
> successor as a **room successor** when its predecessor (the card given
> whose digest is its `pred_digest`) has no path convention, or when
> every card seat of the predecessor that the successor also has has a
> higher round on the successor than on the predecessor; otherwise as a
> **carry-over successor**. A room successor raises every seat's round
> (*Changed seats and rounds*) and a carry-over keeps each seat not in
> `--replace` at its round, so this is the kind `create` made, except for
> a carry-over whose `--replace` names every seat of its predecessor,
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
> given, new on this card.

Remove the `J1-OPEN-R1 Q1` marker.

**`export` (L20597-20598).**
Old: "and, for each carried shape of a given carry-over successor (AT8),"
New: "and, for each shape a given successor's report gives AT8 (*Which
kind a reader sees*, above),"

**TRACE.**
- New row:
  `| §5d | L20524 | "read a successor as a **room successor** when its predecessor" | (review r1 I-4) R4: a room successor of N, `--supersedes N --no-other-addenda --room 15 --shapes N3.shapes --keys @0=B0r1 @1=C1r1 @2=F2r1` (roles as N), N3.shapes N.shapes plus block 2 `template wsh(multi(2,@0,@1))` `slots none` (S_total 18, the fixture asserts it): `mr decode R4 --card N` exit 0, stdout holds in this order "shape 0 (id <idN0>): replaces shape 0 of card <dN>: sweep its funds", "shape 1 (id <idN1>): replaces shape 1 of card <dN>: sweep its funds", "shape 2 (id <idR42>): new on this card", and no "carried over" and no "its chain card was not given"; SC: `--supersedes N --no-other-addenda --replace @0 --replace @1 --replace @2 --word1 @0=B1 --word1 @1=C1 --word1 @2=F1 --keys @0=B0r1 @1=C1r1 @2=F2r1` (roles as N): exit 0, SC's strings equal R's (the fixture asserts it), and `mr decode SC --card N` prints exactly `mr decode R --card N`'s report lines; SC2, SC with seed replacements (`--word1 @0=H1 --word1 @1=J1 --word1 @2=G1 --keys @0=H0r1 @1=J1r1 @2=G2r1`, roles naming H, J, G): `mr decode SC2 --card N` and SC2's own `create` run each print, in this order, "shape 0 (id <idSC20>): new on this card", "shape 1 (id <idSC21>): new on this card", "shape 0 (id <idN0>) of card <dN>: dropped by this card: sweep its funds into a shape of this card", "shape 1 (id <idN1>) of card <dN>: dropped by this card: sweep its funds into a shape of this card" | O | FJ1 | fj1_decode_kind_from_rounds | |`
- Change `fj1_decode_report_carried_and_swept`: append "; `mr decode SA
  --card N` (A not given): exit 0, AT9 for shape 0, AT8 for shape 1, and
  "shape 2 (id <idSA2>): its chain card was not given", no other line
  for shape 2". Quote unchanged.
- Run: `cargo nextest run --locked -E 'test(/(^|::)fj1_decode_kind_from_rounds$/)'` → 1 test, pass.

---

### Q2 (r1 I-9): the round on a room successor of a card without the convention

**Pick: D, a refinement of A.** An explicit path in the convention's
form counts as that round. Every other explicit path counts as round −1.

Why not plain A: §3 *Cards without the convention* (L11289-11293)
refuses an explicit card only when **all** n paths have the convention's
form. So `upgrade` keeps a mixed md1, say @0 at `m/270028'/1'/0'` and @1
at `m/48'/1'/1'/2'`, as an explicit card. Under A, its room successor
puts @0 at round 0, which is `m/270028'/1'/0'`, the same seed's same
key. That breaks the room successor's guarantee that no key is reused
(walk J-D2). C refuses that case, but the user has no remedy, since
`--round` is refused with `--supersedes`. D needs no refusal and no
new text. It is the existing "1 + highest round" rule applied to a
round the card states by its path. It also protects later successors
in the chain: a seat explicit at `(32·3 + i)'` makes a later
successor skip round 3 while the explicit card is given, and kits keep
it. For BIP 48 cards, the only kind in the fixtures, D gives round 0,
which is A.

Residual (not covered, for the owner): one seed at two seats of an
explicit card, where seat j's explicit path has seat i's convention
form. This needs hand-built paths and §5c's two-seats rule, and D
does not catch it.

**Fold text (SPEC §5d *Changed seats and rounds*).**

Old (L20040-20046):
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

**TRACE.**
- Change `fj1_succ_no_path_convention_then_runs`: replace "exit 0, a room
  successor with the path convention" with "exit 0, a room successor
  with the path convention whose rounds field lists no seat (every seat
  at round 0: @0 at m/270028'/1'/0', @1 at m/270028'/1'/1'), read by
  `fj1_common` from the card".
- New row:
  `| §5d | L20046 | "seat @<i> has round r when its origin path is" | (review r1 I-9) UM: `mr upgrade --network testnet` of the owner-heir md1 of `upgrade-bip48` (`scripts/fold-i-identity.py`; test seeds A, B of tag m13b, Fingerprints TLV) with seat @0's origin path m/270028'/1'/0' and seat @1's m/48'/1'/1'/2' (the fixture asserts UM has no path-convention flag); its room successor `--supersedes UM --no-other-addenda --room 16 --shapes UM.shapes --keys @0=<A's record at m/270028'/1'/32'> @1=<B's record at m/270028'/1'/1'>`: exit 0, @0 at round 1 and @1 at round 0 (rounds field lists @0 only); with `@0=<A's record at m/270028'/1'/0'>` (UM's own @0 key): exit 1, stderr "seat @0 … export its key at m/270028'/1'/32'" (AT76) then today's path refusal | P | FJ1 | fj1_succ_explicit_convention_path_round | |`
- Run: `cargo nextest run --locked -E 'test(/(^|::)fj1_succ_(no_path_convention_then_runs|explicit_convention_path_round)$/)'` → 2 tests, pass.

---

### Q3 (I-1 residual): AT5's key for the hot seat

**Pick: A, generalised.** The hot seat is one case of a wider gap.
AT5's `--keys KIT_PLATES "SEAT_RECORD"` gives the kit's plates and seat
@<i>'s own record. A kit holds no mk1 plate for **any** seat whose seed
it holds, and none for the hot seat when it lists <P> or `hot` (§7
L24551-24553). Fixture: HN1's shape 1 is J4_SHAPE_1 =
`wsh(or_d(pk(@0),or_i(and_v(v:pkh(@1),older(52560)),pk(@2))))`, which
uses @0, @1 and @2. Alice is creator:B,D and holds no plate. Her AT5
line for seat @0 lacks @2, as Q3 says, and also lacks @1. So A alone
still leaves the TRACE row unrunnable. AT5 needs one placeholder for
every other seat the kit holds no plate for.

Against B: putting seeds on the command line to register a policy is
what I-1 chose not to do, and a hot parent with a passphrase cannot
derive (§4, "`mr` takes none here"). Against C: the hot parent's
holder could then never register their own cold seat on the hot shape.
A must be conditional. A co-signer's kit holds the hot seat's plate
and has no hot device to export a record from, so an unconditional
`"HOT_RECORD"` cannot be run there.

**Fold text (SPEC §5d AT5).**

Old (L20682-20692):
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

**TRACE.** New row:
`| §5d | L20684 | "the record of every other seat shape <k> uses that this kit holds no mk1 plate for" | (run what you print; review r1 I-1 residual) HN1 (HN's successor of `fj1_hot_at80_flags_run`, its `--seeds` run; @0 and @1 kept at round 0, the hot seat @2 at round 1): its AT5 lines for `--shape 1` (J4_SHAPE_1: @0, @1, @2) are exactly two, seat @0 (letter B) and seat @1 (letter D), each printing `KIT_RECORDS` and "for the hot seat, the record the hot device exports at m/270028'/1'/34'"; its lines for `--shape 0` print `KIT_RECORDS` without the hot-seat part. Alice's kit (creator:B,D, no mk1 plate) fills seat @0's shape-1 line: `mr member <HN1's strings> --network testnet --shape 1 --epoch 0 --slot 0 --for-spend --as policy --height H --time T --keys "<B0r0>" "<D1r0>" "<X1's record at m/270028'/1'/34'>" --card "<HN's strings>"`: exit 0, a "policy (for registration on a signer holding" line naming seat @0, no `--kits-updated` asked. Bob's kit (heir:D: B's @0 plate and HN1's hot-seat plate) fills seat @1's shape-1 line with KIT_RECORDS left out: `… --keys <B's @0 plate> <HN1's @2 plate> "<D1r0>" --card "<HN's strings>"`: exit 0, the same line naming seat @1 | O | FJ1 | fj1_add_at5_hot_shape_runs | |`
Run: `cargo nextest run --locked -E 'test(/(^|::)fj1_add_at5_(runs|hot_shape_runs)$/)'` → 2 tests, pass. (`fj1_add_at5_runs` is unchanged: A's shapes and Dan's/Alice's kits print no KIT_RECORDS, since no role lists B or G together with another letter of A's shape. The fixture asserts this.)

A note outside the question, one line: AT4's `"HOT_RECORD"` has the same
co-signer problem only if a creator role does not list <P> (then that
kit holds the hot plate). The same "printed only when the role lists
<P> or `hot`" test would close it. Owner's call.

---

## B. The six choices

1. **C-1 "every other seat" → ACCEPT.** "Every seat the main list does
   not already give" is the only reading that fits the main list plus
   the heading. "As §5c's rule gives it" already leaves out the hot
   seat at a kit that lists <P>.
2. **I-5 scope (verify, member, address; export unchanged) → ACCEPT.**
   §7 L22736-22740 keeps export's prefixed-value rule. Every kit note
   prints `--seat-check <set id>:@<i>=…` (prefixed), so no printed
   `export` command meets the usage error.
3. **I-1 AT4 `--seeds "KIT_SEEDS"` always printed → ACCEPT.** A creator
   role always lists letters (§5c L15068, "creator: letters
   mandatory"), so the creator's kit always has a value. See the AT4
   note under Q3 for the hot record.
4. **I-11, template refusal before missing-`--shapes` → ACCEPT.** The
   order is decided in step 7, and the text it prints names the fix
   (`--shapes`) anyway.
5. **Warning at step 9, then a step-10 refusal → ACCEPT. Not an
   Important.** The order is decided, so nothing is left open. The
   warning stays true in a refused run, because the command as typed
   keeps the child. Its remedy is still correct on the rerun, where
   `--retire-child` leads to AT85 at step 9, before step 10. It follows
   the pattern AT76 already sets: stderr guidance printed ahead of a
   later refusal. Printing it only on success would hide the theft
   prompt from someone who fixes the refusal first and then stops. A
   possible Minor, not folded: pin one refused-run case in
   `fj1_hot_room_keeps_child_warning` (the warning, then "mr: …").
6. **I-7, `--keys @0=` on an addendum of a Pubkeys card → OBJECT,
   Important (undecided, and it can give a wrong output; the defect
   comes from the [fold]).**
   - Undecided: *Keys on a chain run* says `create --addendum-to`
     "takes a key for every seat its shapes use" and `--supersedes` "a
     key for every seat". For the successor, the decided composed
     command omits each kept seat's `--keys` "unless the predecessor's
     Pubkeys TLV keys it" (L20813), and L20178 takes a kept key "from
     the predecessor's Pubkeys TLV or the `--keys` given". So "takes"
     cannot mean "requires" for successors, and nothing tells an
     implementer whether it means "requires" for addenda.
   - Wrong output: the I-7 fold writes a kept or parent seat's Pubkeys
     entry "as the chain has it", not from the run's key. The I-6 fold
     computes the addendum's seat checks "each with the key that fills
     it in the run". Take a pasted record that carries the right
     fingerprint and path but another xpub (no addendum check compares
     a parent seat's key with the chain). Then the card gets the
     chain's xpub, chain check 6 passes, and the kit sheets'
     `--seat-check` values hash the other key. Every later `address` at
     the kits then fills that seat from the card's xpub and is refused
     by the seat check. Before the fold, the card would have taken the
     run's key and check 6 would have refused at `create`.
   - Fix text. Append after "…; it writes none otherwise (review r1 I-7:
     chain-wide check 6)." at L21131:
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
     In *Keys on a chain run* (L20099-20100), after "takes a key for
     every seat its shapes use", insert "(but a seat a card given keys
     in its Pubkeys TLV, *What J1's `create` refuses until J2*)".
   - TRACE: extend `fj1_later_card_pubkeys`: "AK's command with `--keys
     @3=G3r0` alone: exit 0, AK's strings equal those of the run with
     `@0=B0r0`; AK's command with `@0=` the record `[<B's fp>/270028'/1'/0']<K0r0's
     xpub>`: exit 1, exactly "mr: seat @0: this key is not the xpub card
     <dUK> carries for seat @0: give that seat no `--keys` (`mr` takes
     the card's), or its key from seed B's signer at m/270028'/1'/0'"".
     Run: `cargo nextest run --locked -E
     'test(/(^|::)fj1_later_card_pubkeys$/)'` → 1, pass.

(The seventh bullet, "fixture risks", is a note to the build, not a
choice. No objection.)

## Severity tally of this report

| item | grade |
|---|---|
| Q1 (A/B misread; D proposed) | Important as stopped (r1 I-4); D closes it |
| Q2 (A reuses a key on a mixed explicit card) | Important as stopped (r1 I-9); D closes it |
| Q3 (A alone leaves AT5 unrunnable at a multi-seed kit) | Important as stopped (r1 I-1); A generalised closes it |
| Choice 6 (I-7 keys on a Pubkeys chain) | **Important**, new, [fold] origin |
| Choice 5 (warning in a refused run) | none (optional Minor: pin a refused-run case) |
| AT4 hot-record note | not graded (outside the question) |
