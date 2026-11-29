# Fold J slice J1 spec, review r1 open questions: architect report (Fable)

Input: branch `spec/fold-j1` at `d1ed3e6f`; `design/SPEC_refugium_mr1.md`
§5d (L19814-21133) and §3 *Shapes* (L10590-10720); the `fj1_` TRACE rows;
`design/DESIGN_fold_J.md` §2.3, §2.4; `fold-j1-spec-r1.md` and
`fold-j1-spec-r1-fold.md`. Read-only; nothing committed. Checked by
running `cargo build --locked` (OK) and `mr create|member|address|decode|
verify|export --help` (every flag a text below prints and that exists
today is in those tables: `--seeds`, `--keys`, `--hot-record`, `--hot-key`,
`--retire-child`, `--compromised`, `--for-spend`, `--as`, `--seat-check`;
`--card`, `--supersedes`, `--room`, `--replace`, `--kits-updated` are
J1's, not built). An Opus architect answers the same questions in
parallel; this report was written without seeing its answers.

Spec line numbers are at `d1ed3e6f`.

Picks, one line each:

- **Q1: A′** — the reader rule, with "a shape for a chain shape" defined
  as field equality with the Fingerprints and Pubkeys TLVs left out, an
  honest text for a shape no chain shape given matches, and "a seat on
  no card given is a changed seat". No reopening of O3/O4. C is the only
  option whose kind is never misread, but under A′ no misread prints a
  wrong funds statement, so C's 1 bit buys a text difference on a
  contrived card.
- **Q2: A, plus one clause** — round 0 (the seat counts as round −1),
  and round 1 for a seat whose explicit path on the predecessor is its
  round-0 path. The clause closes a real but narrow key-reuse hole that
  the author's BIP 48 argument does not cover; if the owner prefers A
  as written, file the hole.
- **Q3: A** — `"HOT_RECORD"` on AT5, printed only when shape <k> uses the
  hot seat, "in place of seat @<h>'s mk1 plate when this kit holds none".
  The row uses a fixture whose signing kits hold one seed each, because
  a second I-1 residual (a kit holding two seeds of one shape) makes
  AT5 unrunnable at Alice's HN kit whatever Q3 decides; reported below,
  not folded.

Six choices: ACCEPT, ACCEPT, ACCEPT, ACCEPT, ACCEPT (the warning before a
step-10 refusal), ACCEPT (I-7's `--keys @0=`). Neither of the two the
brief points at is Important.

---

## A. The three stops

### Q1 (r1 I-4): how a reader tells a given successor's kind

**What a reader needs the kind for.** Only AT8/AT9 and `export`'s
"carried shape:" line (L20512-20529, L20597-20600). `verify`'s AT11/AT12
lines are per seat by letter, round and fingerprint (L20564-20576) and
never ask the kind; the gate, AT6, AT7, AT74 and the chain-wide checks do
not either. `create` knows the kind from `--room` and holds every addendum
(step 4), so the rule below binds readers only. The one dangerous misread
is a **false AT8** ("carried over, same addresses"): it tells an heir
that funds at the old addresses are "scanned on both cards" and tells the
owner not to sweep. A false AT9 costs a needless sweep and a wrong label;
it loses no funds.

**The author's claim, checked.** "Every matching rule in A and B misreads
a case" holds for the two rules as the reviewer wrote them:

- *By display id* (the room rule's matching applied to the carry-over
  test): S's shape 0 uses @2, which S seed-replaces; N carries the
  Fingerprints TLV (a first card writes it unless `--no-fingerprints`,
  L21127-21128), so S's shape 0 has another P_k and another display id
  (L20530-20535). "A shape for every chain shape" by id fails, S reads
  as a room successor, and its carried shape 1 prints AT9. Confirmed:
  the author's first case is real, and it breaks
  `fj1_decode_report_carried_and_swept`.
- *By σ position only* (option B): R2 (N's block 0 and a new
  `wsh(multi(2,@0,@1))`, `--room 16`, S_total 18 = N's) passes
  "S_total equal, first Σ S_k slots hold a shape at each chain σ
  range", so it reads as a carry-over and its shape 1 prints "replaces
  shape 1 of card <dN>: sweep its funds". Confirmed. **B also reaches the
  false AT8**: R3, a room successor of N whose <file> is block 0
  `wsh(multi(2,@3,@4))` (two added seats at fresh letters) and block 1
  N's block 0 (`--room 16`, S_total 18), passes B's test; its shape 0 at
  σ 0 uses only seats on no card given, which the carried test ("a seat
  whose letter or round differs between the predecessor and the
  successor", L20525-20527) does not call changed, so B prints "shape 0
  (id …): carried over, same addresses as card <dN>" for a shape that
  has no funds and shares no address with anything. The reviewer named
  this case; it is the reason B is the worst option, and it is why the
  rule below defines a seat on no card given as changed whatever else
  is chosen.
- *Option A* (match with the TLVs left out): the author's third case, RA
  — a room successor that keeps N's two shapes at their σ, appends one,
  and gives `--room 15` so S_total stays 18 — passes A's test and reads
  as a carry-over; its appended shape then prints the reviewer's "its
  chain card was not given" although every card was given. Confirmed as
  a misread of the **kind**. Its **consequence**, though, is only the
  text of that one line: every seat RA keeps has round 1 on RA and
  round 0 on N, so under the carry-over reading each of its kept shapes
  is "replaces shape k of card <dN>: sweep its funds" — exactly the line
  the room rule prints for a shape with the same display id — and
  nothing is reported carried. So A misreads the kind and still prints
  the right sweep lines; only the appended shape's text is wrong, and
  that text is the reviewer's, not a necessity. Giving that line an
  honest wording (below) leaves A with **no wrong statement**: the
  remaining difference is that a room successor with a seed-replaced
  seat whose shapes otherwise equal the chain's prints "replaces shape
  k … sweep" where the room rule would print "new on this card" plus
  "dropped by this card: sweep" — the same action, two labels.
- *Option C* (a kind bit in the successor link): the only option under
  which the kind itself is never misread. It changes O3's 128-bit link
  (design note §2.3 L668-670; the eight card flags are all used, and the
  floor flag is reserved for a version change, L10654-10656), so the
  owner must reopen O3/O4. Given that A′ never prints a wrong funds
  statement, I do not recommend reopening a frozen decision for a label
  on a contrived card.

**Why "field equality" and not a new hash.** A carry-over "adds no shape
and no seat, and changes no other field" (L19961-19966): its shape blocks
equal the chain's in fields (a) to (k) of §3 *Shape block k*
(L10624-10633) — shape 0 of the base card stays shape 0 (implicit
mapping), an addendum's shape 0 becomes shape k ≥ 1 and keeps its written
mapping — and its P_k equals the chain shape's except the Fingerprints
and Pubkeys entries of replaced seats (the convention omits paths, so no
round is in P_k; letters are in the seat map, not the shape). Field (l)
follows P_k's length and is left out. Comparing decoded fields needs no
new identity formula, which a stripped B_k would be.

**Edge the rule chooses conservatively.** Given a chain that fails the
contiguity check (an addendum the successor did not absorb, after AT74's
warning in `decode`/`export`), (ii) fails and a true carry-over reads as a
room successor: nothing is reported carried, a needless sweep is advised.
That is the safe side, and the chain already warned.

**Fold text.** Replace the marker at L20538 with a new bullet in *Reports*
(after "… never the display id alone." at L20537):

> - **How a reader tells the kind** (review r1 I-4; owner, on
>   J1-OPEN-R1 Q1). The kind is not on the card (design note O3, O4: the
>   link is `pred_digest` and `pred_set_id`), and `create` knows it from
>   `--room`. A reader (`decode`, `export`) given a successor and its
>   predecessor reads the successor as a **carry-over** when (i) its
>   S_total equals the predecessor's and (ii) for every chain shape given
>   (the predecessor's and its given addenda's, in σ order), the
>   successor's shape at the same σ range is **the same shape**: equal
>   in fields (a) to (k) of §3 *Shape block k* (the shape flags, delta
>   and anchor values, U, S_k, the preset or rows, the own-wallet field,
>   n_k and the mapping, as card seats) and in P_k with its Fingerprints
>   and Pubkeys TLV entries left out (a seed replacement changes those
>   two, and a carry-over changes nothing else); otherwise as a **room
>   successor**. In the carried test, a seat on no card given counts as
>   a changed seat. A successor shape at a σ range no chain shape given
>   holds (an absorbed addendum not given, or a room successor read as
>   a carry-over, next) prints, in place of AT8 or AT9, "shape <k> (id
>   <id>): matches no shape of the cards given: an addendum of card <d>
>   may be missing; give every card of this set with `--card`", <d> the
>   predecessor's digest, and `export` prints no "carried shape:" line
>   for it. A room successor that keeps every chain shape at its σ range
>   with the predecessor's S_total (`--room` lowered to the chain's
>   room) reads as a carry-over: every seat it keeps has a new round, so
>   each of its shapes is reported swept (AT9) and none carried, which is
>   its report under either reading; its lines name the chain shape at
>   the same σ where the room rule would name the shape with the same
>   display id. `verify` needs no kind: AT11 and AT12 are per seat.

At L20597-20598, old: "for each carried shape of a given carry-over
successor (AT8)"; new: "for each shape AT8 reports carried on a given
successor read as a carry-over (*Reports*, *How a reader tells the
kind*)".

**TRACE.** One row, CLI, `crates/mr-cli/tests/fj1_read.rs`:

| §5d | L20538 | "the successor's shape at the same σ range is **the same shape**" | fixtures RA: a room successor of N, `--supersedes N --no-other-addenda --room 15 --shapes RA.shapes --keys @0=B0r1 @1=C1r1 @2=F2r1` (roles as N), `RA.shapes` N's two blocks then block 2 `template wsh(multi(2,@1,@2))`, `slots none` (S_total 18 = N's); (a) `mr decode R --network testnet --card N`: stdout holds exactly, in this order, "shape 0 (id <idN0>): replaces shape 0 of card <dN>: sweep its funds" and "shape 1 (id <idN1>): replaces shape 1 of card <dN>: sweep its funds", and no "carried over" line (R reads as a carry-over; its lines equal the room rule's); (b) `mr decode RA --network testnet --card N`: the same two lines, then "shape 2 (id <idRA2>): matches no shape of the cards given: an addendum of card <dN> may be missing; give every card of this set with `--card`", no "carried over", no "new on this card", no "dropped"; (c) `mr decode SA --network testnet --card N` (A not given): "shape 0 (id <idS0>): replaces shape 0 of card <dN>: sweep its funds", "shape 1 (id <idS1>): carried over, same addresses as card <dN>", then shape 2's "matches no shape of the cards given" line naming <dN>; (d) `mr decode R2 --network testnet --card N`: the three lines of `fj1_decode_report_dropped_and_new` (R2's shape 1 is not N's shape 1, so R2 reads as a room successor); (e) `mr export RA --network testnet --card N --keys <RA's three round-1 plates from its kit sheets>` + tip: stdout holds "live card: <dRA> (set <idRA>)" and "retired card: <dN> (set <idN>), replaced by <dRA>" and no "carried shape:" line; exit 0 for each | O | FJ1 | fj1_succ_kind_read_by_shape_content | |

Existing rows stand: `fj1_decode_report_carried_and_swept` (S, SA with
A), `fj1_decode_report_dropped_and_new` (R2), `fj1_export_chain_lines`
(S). Expected exit code 0 throughout; `decode` warns and goes on.

### Q2 (r1 I-9): the round of a room successor of a card without the path convention

**Pick: A, with one clause.** The author's reason for A is right as far
as it goes: BIP 48 paths never equal `m/270028'/c'/(32·r + i)'`, and
"counts as round −1" keeps "a seat with no round gets round 0" uniform
with the added-seat rule (L20044-20045). B wastes round 0 for nothing. C
as written (refuse) dead-ends: `--round` is a conflict with
`--supersedes` (L20047-20049), so the refused user has no move.

**The hole A leaves.** §3 (L11289-11295) refuses a flag-clear card only
when **all** n paths have the convention's form, and `upgrade` converts
that card. A card with **some** seats at convention-form paths and others
at BIP 48 paths keeps its explicit paths with the flag clear. On its room
successor under A, a seat at `m/270028'/1'/i'` on the predecessor gets
round 0 and the **same path, the same key**. The sibling check does not
catch it: the `--supersedes` card is exempt from the collision test
(L20080-20085). So "changes every seat's round, so the keys … are new and
no key is reused" (L19947-19949) is silently false for that seat, and the
`--room` line's promise ("every seat gets a new round") too. Contrived
(a hand-mixed md1), but the fix is one clause and no refusal: that seat
takes round 1. The predecessor has one path per seat, so round 1 can
never collide with it.

**Fold text.** Replace the marker at L20046 with (continuing the bullet
*Changed seats and rounds*):

> A seat on a card without the path convention (an `upgrade` card at
> explicit paths, §3) has no round and counts as round −1, so on a room
> successor of such a card every seat gets round 0, the path
> `m/Pr'/coin'/i'`; a seat whose explicit path on that card is already
> that path gets round 1 instead (`(32 + i)'`), so the successor never
> reuses a key (such a card has some seats at the convention's paths
> and some elsewhere; one with every seat at the convention's paths is
> converted by `upgrade`, §3 *Cards without the convention*). (Review
> r1 I-9; owner, J1-OPEN-R1 Q2.)

**TRACE.** Change `fj1_succ_no_path_convention_then_runs` (TRACE L6257):
after "run as it says with `--room 16 --shapes` U's template", pin:
"`--keys @0=<seed A's record at m/270028'/1'/0'> @1=<seed B's record at
m/270028'/1'/1'>` (`record_at` over `upgrade-bip48`'s seeds, round 0):
exit 0, a room successor with the path convention, rounds flag clear
(every seat at round 0), and `mr decode` of it shows no rounds field;
the same run with the keys at round 1 (`/32'`, `/33'`): exit 1, AT76
'seat @0 (letter A): export its key at m/270028'/1'/0'' and 'seat @1
(letter B): export its key at m/270028'/1'/1'' on stderr, then today's
path refusal". Add one row, `fj1_succ.rs`:

| §5d | L20046 | "a seat whose explicit path on that card is already that path gets round 1 instead" | U2: `mr upgrade --network testnet` of a two-seat keyed md1 `wsh(multi(2,@0,@1))` whose seat 0 key is at `m/270028'/1'/0'` and seat 1 key at `m/48'/1'/1'/2'` (built as `m13b_upgrade_keyed_md1`'s card with those two paths; `upgrade` keeps the explicit paths, flag clear, since not every path has the convention's form): `--supersedes U2 --no-other-addenda --room 16 --shapes U2.shapes --keys @0=<seat 0's record at m/270028'/1'/32'> @1=<seat 1's record at m/270028'/1'/1'>` (roles as `upgrade-bip48`'s): exit 0; the card's rounds field holds seat @0 at round 1 and no other seat; with `@0=` the record at `m/270028'/1'/0'` (U2's own key) instead: exit 1, AT76 "seat @0 (letter <L>): export its key at m/270028'/1'/32'" then today's path refusal | P | FJ1 | fj1_succ_no_path_convention_collision_round_1 | |

### Q3 (I-1 residual): AT5 on a shape that uses the hot seat

**Pick: A.** AT5's line is per shape and per seat a signer holds; the
signer's `member --as policy` needs a key for every seat of shape <k>
(`member` takes `--keys` as its key source, §7 L26659-26661). §5c puts
the hot seat's mk1 plate "in every other kit", none in a kit that lists
the hot parent (L24553-24555), so at that kit the line as folded has no
key for `@<h>`. B (`--seeds "KIT_SEEDS"` to derive the child) assumes
`member` derives a hot child from a parent seed; the spec gives that
derivation to `create`'s `--hot-child` and `--hot-on` only (L24392-24394,
L29839-29840), so B would be a new rule with no row. C (no line at that
kit) leaves the hot parent's holder with no registration command. A
mirrors AT4's fold (L20654-20669) and adds no derivation.

**Fold text.** At L20682-20687, old:

> `--keys KIT_PLATES "SEAT_RECORD" <chain cards>`, KIT_PLATES this kit's
> mk1 plates and SEAT_RECORD the `[fingerprint/path]xpub` record this
> signer exports at <path>, seat @<i>'s path; for another member, …

new:

> `--keys KIT_PLATES "SEAT_RECORD" "HOT_RECORD" <chain cards>`,
> KIT_PLATES this kit's mk1 plates, SEAT_RECORD the
> `[fingerprint/path]xpub` record this signer exports at <path>, seat
> @<i>'s path, and HOT_RECORD the `[fingerprint/path]xpub` record the
> hot device exports at <hot path>, in place of seat @<h>'s mk1 plate
> when this kit holds none (a kit that lists the hot parent holds none,
> §5c); for another member, …

and after "<path> is seat @<i>'s path on the new card, printed filled."
at L20689-20690 add: "`"HOT_RECORD"` and its clause ("and HOT_RECORD the
… holds none, §5c)") are printed only when shape <k> uses the hot seat;
<hot path> is the hot seat's path on the new card, printed filled, as
AT4's."

**TRACE.** One row, `fj1_hot.rs`:

| §5d | L20684 | "HOT_RECORD the `[fingerprint/path]xpub` record the hot device exports at <hot path>, in place of seat @<h>'s mk1 plate when this kit holds none" | HN′: HN's command with `--role alice=creator:B --role dana=cosigner:D --role bob=heir:D` (Alice lists the hot parent B and holds no plate for @2; Dana holds B's @0 plate and the hot seat's @2 plate); HN1′: `fj1_hot_at80_flags_run`'s `--seeds` run over HN′ (`--supersedes HN′ --no-other-addenda --replace @2 --keys @0=B0r0 @1=D1r0 --hot-child B:24 --seeds "<B words>"`, roles as HN′): exit 0; its stdout holds, for shape 1 (uses @0, @1, @2), the AT5 line for seat @0 and for seat @1, each with `"HOT_RECORD"` and the clause ending "(a kit that lists the hot parent holds none, §5c)", <hot path> `m/270028'/1'/34'`, and for shape 0 (uses @0, @1) the lines for @0 and @1 with neither; no line for seat @2; (run what you print) Alice's shape-1 line as her kit fills it: `mr member <HN1′ strings> --network testnet --shape 1 --epoch 0 --slot 0 --for-spend --as policy --height H --time T --keys <D's @1 plate from her HN′ kit> "<B0r0>" "<X1's record at m/270028'/1'/34'>" --card <HN′ strings>`, H and T the tip: exit 0, stdout begins "policy (for registration on a signer holding seat @0):", no `--kits-updated` asked; Dana's shape-1 line (she holds the hot seat's plate, so HOT_RECORD is left out): `--keys <B's @0 plate> <the hot seat's @2 plate from HN1′'s sheet> "<D1r0>" --card <HN′ strings>`: exit 0, "… holding seat @1):"; Alice's line without `"<X1's record …>"`: exit 1, today's no-key text naming seat @2 | O | FJ1 | fj1_succ_at5_hot_shape_runs | |

**A second I-1 residual, found building this row (not folded; the
owner's call).** At HN as fixtured (alice=creator:B,D), shape 1 uses @0
and @1, both Alice's seeds; her kit holds no plate for either, and AT5's
line for seat @0 gives a record for @0 only, so `member --as policy`
lacks @1 whatever Q3 decides. AT5 is unrunnable at any kit that holds two
seeds of one shape. Two fixes, either one line: (a) "SEAT_RECORD the
record this signer exports at <path>, seat @<i>'s path, and the record
of each other seat of shape <k> whose seed this kit holds, at its path";
or (b) AT5 takes `--seeds "KIT_SEEDS"` as AT4 does and drops SEAT_RECORD
(`member` derives cold seats' keys from `--seeds`, §7; the policy header
then prints its "your seed" form, `member.rs:450`). (b) mirrors AT4 and
today's kit check line; (a) keeps the approved SEAT_RECORD wording. The
row above sidesteps it with HN′; a row at Alice's HN kit cannot reach
exit 0 until one is chosen.

---

## B. The six choices

1. **C-1 "every other seat" = every seat the main list does not already
   give.** ACCEPT. It is §5c's one rule (a plate for every seat the role
   does not hold) minus the plates already listed; the fixture's lists
   (Dan @0, @1, @2; Alice @1, @2; Bob @0, @2; Carol @0, @1) follow. The
   grammar rewording keeps the meaning.
2. **I-5 scope: `verify`, `member`, `address`; `export` keeps §7's
   several-cards rule.** ACCEPT. §7 (L22736-22746) already says `export`
   takes one value per seat per card named by its set id, and the folded
   sentence says the chain run of the three verbs "is not a run of
   several cards here". Consistent; `export --seat-check` exists
   (`--help`).
3. **AT4's `--seeds "KIT_SEEDS"` printed always.** ACCEPT. `address` takes
   `--seeds` as a key source (§7 L27171-27172), a creator role lists at
   least one letter (`--role <name=role:seeds>`), and AT4 goes to the
   creator; a kit that holds no seed (a helper's) never receives AT4.
4. **I-11: the positional-template refusal before "room successor without
   `--shapes`".** ACCEPT. Both are usage, exit 2; the template text
   already names `--shapes <file>`, so a user who gave a template and no
   `--shapes` is sent the right way by either order, and step 7's order
   (L21077-21080) is now explicit.
5. **The warning prints at the end of step 9; a step-10 refusal still
   happens.** ACCEPT; **not Important.** It is neither undecided (step 9,
   L21098-21102, decides it) nor a wrong output: the warning states a
   fact about the run's inputs ("seat @<h> keeps hot child …"), nothing
   in step 10 (keys, seeds, roles, the sibling question, guardrails,
   capacity, the chain-wide checks) changes whether the hot seat keeps
   the child, and the remedy it names is one the rerun will need too.
   Warning-before-refusal is this section's pattern already: the
   `--room` line and AT76 print in step 8 ahead of every refusal
   (L21087-21090). A refused run that also warns gives the user the
   theft fact one round earlier, before any card is engraved. No change.
6. **I-7 row: `--keys @0=` given although UK's Pubkeys TLV keys @0.**
   ACCEPT; **not Important.** The addendum rule is decided by its literal
   text: "`create --addendum-to` takes a key for every seat its shapes
   use" (L20099-20100) with no exception, while the successor's "…"
   grants one ("unless the predecessor's Pubkeys TLV keys it",
   L20812-20813). A Sonnet implementer meets a required key, not an
   undecided point, and the row follows the rule. A key that differs
   from the TLV is caught at step 10 by chain-wide check 6 with the new
   card in the chain. The asymmetry is a design oddity worth one
   optional clause when the owner approves wordings: "(a parent seat's
   key is given even when the parent's Pubkeys TLV keys it; check 6
   compares them)". Not a gate.

---

Checked and not folded here (outside the brief, one line each): under
Q2's text the spec refuses `--supersedes` of a no-convention card without
`--room` but says nothing of `--addendum-to` such a card, whose addendum
would need the convention flag (§3 rule 1) while repeating a parent that
has no rounds; a J2-or-now decision for the owner.
