# REVIEW mr1 r22: r21 fold + seat=letter flag, BIP-85 hot child, Q33, Q3 presets

Reviewer: adversarial single-agent review (Claude), 2026-09-28.
Scope: `git diff HEAD~1 -- design/SPEC_refugium_mr1.md` (0a84e0b) read in
context of the full spec, against `REVIEW-mr1-r21.md`. Owner rulings
(seat=letter flag, BIP-85 hot child, Q33, Q3 presets, and §9 closed
rulings) are taken as fixed. `DRAFT_refugium_rotation.md` is out of scope.

Severity rule as r21.

(Findings appended as the review proceeds.)

External facts verified:
- BIP 85 (upstream mediawiki, fetched 2026-09-28): BIP39 application
  `m/83696968'/39'/{language}'/{words}'/{index}'`, English = `0'`,
  entropy truncated to 128 bits (12 words) or 256 bits (24 words). The
  spec's child path and "letter = top nibble of the child entropy" are
  consistent with it.
- BIP 341 (upstream): NUMS example `H = lift_x(0x50929b74c1a04954b78b4b6035e97a5e078a5a0f28ec96d547bfee9ace803ac0)`.
  The spec's `50929b74…803ac0` is correct. (BIP 341 also recommends
  `H + rG` for privacy; the spec uses bare H, which md-codec encodes as
  its `is_nums` bit, `descriptor_route.rs` `is_nums_key`. Not a defect.)
- BIP 68 (`scripts/factcheck/sources/bip-0068.mediawiki`): 16-bit value
  field, mask `0x0000ffff`, so `older(65535)` is the block maximum.
  65,535 blocks = 455.1 days at 10 min, 409.6 at 9 min. Correct.
- rust-miniscript ff4732e harness (`r3proto`, `r21presets`, rerun by this
  review): all six preset strings are SANE (B, non-malleable) and pass
  `sanity_check()`; max satisfaction weights 177 / 364 / 545 WU (`wsh`)
  and 172 / 373 / 512 WU (`tr`) reproduce exactly. The `or_d` variant of
  preset (c) fails to type ("requires its left child be dissatisfiable").
  The spec's `or_i` choice is correct. `v:pkh` in `wsh` and `v:pk` in the
  tap leaves both type. For comparison, `multi(3,…)` in place of the
  `thresh` gives 460 WU in `wsh` (owner ruling chose `thresh`; not
  re-litigated).
- Status-block arithmetic: 1,260,000 − 968,788 = 291,212 blocks; 4.98 y
  at 9 min and 6.09 y at 11 min; 5 y at 11 min = 239,073 blocks; the
  largest value under that bound is 968,788 + 239,072 = 1,207,860.
  Correct figures (but see N1 on "minimal").
- Header flag count: deltas 2, anchors 2, horizon, successor, preset
  form, own-wallet, bundle list, path convention, rounds = 11, so
  seat = letter is flag bit 11, the twelfth. Correct. Seat-map cost
  5 + 4m = 17 (m = 3), 21 (m = 4). Correct. Set-id preimage: m and the
  map were already omitted, so clearing the flag keeps a flagged card and
  its (refused) written-out twin on one set id. Consistent.
- Bundle sizes: 34, 9, 14, 19; 4+34+34+19 = 91 (19 symbols), 57 (12),
  86 (18), 52 (11). Correct.

## 1. r21 findings: status

| r21 | Status | Residue |
|---|---|---|
| I1 (child seating before plates) | **Fixed**: per-seat precedence (a)–(d), the 32-child search removed, vector. | (a) vs "scan both" and §7 `verify` wording (M2); (c)/(d) order for the hot seat (M3). |
| I2 (shared-letter `upgrade`) | **Fixed**: D-rule exception on differing TLV fingerprints, `C#<fp>` roles, per-seed kits, vector. | Same-seed guardrail still fires on the shared letter (M4); the "no kit holds seed" refusal is still per letter (M5); §7 `verify` text fails the vector's Bob kit (M2). |
| I3 (kit note suggests a cold seed) | **Fixed** for the note: `hot` role token, heir spend-today refusal, vector. | The spend-today test sets the hot seat aside even when an heir holds it through its parent (I2 below); the `hot` kit cannot restore the cheap wallet by any stated `export` rule (I3 below); the vector's template does not parse (M1). |
| I4 (unknown fingerprint) | **Fixed**: normative refusal with message and vector, in §5c and §7 (`create` and `upgrade`). | — |
| M1 (§10) | **Fixed**. | — |
| M2 (time bound D vs member) | **Fixed** in §3 and Q37. | — |
| M3 (fingerprint seating in every verb) | **Fixed** in §5c and `export`. | §7 `verify` sentence (M2). |
| M4 (policy id / re-mint) | **Fixed**. | — |
| M5 (kind-2 layout) | **Fixed**. | — |
| M6 (stale children text) | **Fixed** (§3, §7, Q25, Q34). | — |
| M7 (`held` and role letters) | **Fixed**. | — |
| M8 (hot/cold: child is its own seed) | **Fixed**, with vector. | — |
| N1–N8 | **Fixed**. | — |

The removed options (`--hot-seed`, `--hot-passphrase`,
`--accept-12-word hot`, `--hot-letter`, "X's letter" naming, `child 0`
default) survive only in the status history and in the "Removed" notes.
No synopsis or rule still uses them.

## 2. Findings

### Critical

None.

### Important

#### I1. The first-free child index lands on index 1, which §1a reserves by advice for a Lightning node, so the hot device and the cheap wallet can be the Lightning node's seed

**Where.** §5c "Hot seed from a BIP-85 child" and §7 `create` "Hot seed":
"`create` takes the first index i in 0 … 15 whose child's letter (word 1)
is free on the card, meaning no other seat and no lettered bundle entry
uses it". §1a BIP-85 convention: "the hot seed at the first index whose
child's letter is free on the card …, usually 0; by advice 1 a Lightning
node and the rest free, and never the hot seed's index for anything else".

**Defect.** The search does not skip index 1, and nothing tells `create`
which children are already in use. When child 0's letter is taken, the
search goes to index 1, the index §1a assigns to a Lightning node. The
advice "never the hot seed's index for anything else" can only speak to
children made later. It cannot move a Lightning node the owner already
runs at child 1, which is where §1a told them to put it. The "free"
test cannot catch the collision either. A Lightning seed that is a
BIP-85 child of A is covered by an entry such as `A:84:0`, and that
entry's letter is A, not the child's.

**Scenario.** The owner followed §1a and runs a Lightning node on child
24/1 of seed A. Later they run `create --hot-child A:24 --hot @3` on a
card with seats A, B, H. Child 24/0 has letter B (probability about 3/16
with three cold letters), so `create` takes i = 1 and prints the child's
words "to go on the device". The hot phone now holds the Lightning node's
seed. A thief of the phone takes the node's on-chain funds and its
identity. The cheap hot wallet `A/24/1:86:0` and the node's BIP 86
account 0, if the node uses one, are the same wallet. Across all
setups, i ≥ 1 happens whenever child 0's letter is taken: about 20–35 %
of cards, depending on the number of letters. In most of those cases
i = 1.

**Fix.** Search i in 0, 2, 3, … 15 (never 1), or make the reserved
Lightning index explicit in §1a and skip every index §1a reserves.
Better still, take `--hot-child <letter>:<len>[/<i>]` and print "child
<len>/<i> must not already be in use by another wallet" before the
words. Add a vector in which child 24/0 is taken and the search skips 1.

#### I2. An heir who holds the hot child's parent holds the hot path today, and neither heir refusal catches it

**Where.** §5c kits, heir role: "an heir whose kit would hold every seat
is refused …, counting the hot seat as held when the heir lists its
parent or `hot` (r21 N4), and so is an heir whose listed seeds, `hot`
aside, satisfy a spending path that is open at slot 0 at the tip (r21
I3 …)". §5c "The hot seat … counts as held by every kit that lists its
parent's letter". §7 `--hot-child <letter>` takes any seed in `--seeds`,
and §1a only advises "Never put a BIP-85 root on … an heir-alone key".

**Defect.** Nothing stops the hot child's parent from being the heir's
seed. A kit that lists the parent holds the hot seat. The spend-today
test sets the hot seat aside ("`hot` aside"), and the word `hot` can be
read either as the role token or as the hot seat however it is held. On
the second reading an heir who holds the hot seat through its parent is
never tested, and the print "this kit's hot child spends the hot path …
today" fires only when the role lists the token `hot`. Only the
every-seat rule counts the parent, and it bites only when the heir would
hold every seat.

**Scenario.** Template
`tr(NUMS,{pk(@0),{thresh(2,pk(@1),s:pk(@2),s:pk(@3)),and_v(v:pk(@4),after(1260000))}})`,
`--hot @0`, and seeds A, B, C for the quorum plus H for the heir, which
the creator made. The creator runs `--hot-child H:24`, either because H
was the seed at hand or because H is the only seed not in the quorum and
it looks "separate". Roles are `alice=creator:A,B,C,H` and `bob=heir:H`.
Guardrails:
- hot/cold: the child is its own seed, fills no cold seat, and sits in no
  quorum. Pass.
- same-seed: pass.
- every-seat: Bob holds H and the hot seat, not A, B, C. Pass.
- spend-today: the only path Bob's H satisfies is the heir leaf, closed
  until 1,260,000; the hot seat is "aside". Pass.

Bob's kit derives child 24/0 of H, and `pk(@0)` spends every member at
slot 0 today. That is every deposit to the set, years before the heir
deadline, with no print to the owner. The same holds with `wsh` and the
owner-heir-shaped templates, whenever the heir's seed is the parent.

**Fix.** In the spend-today test, set aside only the role token `hot`
(which prints its own warning), and count a hot seat held through its
listed parent as held. Or make `create` refuse, with no override,
`--hot-child <L>` when any heir role lists L, and print the same refusal
for a co-signer's letter unless that co-signer is meant to hold the hot
path. Add the scenario above as a refusal vector.

#### I3. A kit that lists `hot` has no stated rule by which `export` finds the cheap hot wallet, and on a card without a TLV the child can be declared an "extra seed"

**Where.** §5c kits: a role may list `hot`, and "that kit holds the
child's own ms1 plate … but never the parent". §5c "Separate cheap
wallet": "`export` restores it … from a kit that holds the parent or lists
the hot child (`hot`, r21 I3)". §7 `export`: "for an entry with the child
flag …, exactly that child of every given seed with the entry's
(parent's) letter". Also §7 "Restoring the cheap hot wallet": "derived
from the given parent A, or from the hot child itself when the kit lists
`hot`". §5c precedence (d): "On a card without a TLV a given seed of the
child's letter is then an extra seed, since the hot seat's seed is by
rule a child".

**Defect.** `export` sees seeds, not roles. The only derivation rule for
a child entry `A/24/i:86:0` derives from given seeds with letter A. The
heir gave the child, whose letter is K, and no seed A. Nothing on the
card links the entry to seat K: the card does not mark its hot seat, and
the entry carries no child fingerprint. The phrase "when the kit lists
`hot`" describes no input `export` can observe. The results:
1. A port that implements the §7 derivation rule derives nothing for
   the entry, and the cheap wallet, which the owner put in the heir's
   kit exactly so that it could be restored, is reported "none: no seed
   has letter A". A port that guesses, for example "derive the entry from
   every given seed that fills a seat whose letter no cold seat has",
   finds it. The two ports print different checklists and accounts.
2. On a card with `--no-fingerprints`, (d)'s sentence "a given seed of
   the child's letter is then an extra seed" does not say that it
   applies only when the parent is given. A port that applies it
   whenever a child entry exists turns the heir's given child into an
   extra seed. No parent is given, so (d) fills nothing, and the `hot`
   kit carries no mk1 plate for the hot seat (kit rule). The hot seat
   is then missing. An address needs every xpub (§1a), so **every member
   of the set becomes underivable from that kit**, including the heir's
   own path.

**Scenario.** A `--no-fingerprints` card with `--hot @3 --hot-child A:24`,
`bob=heir:H,hot`, as the kit note suggests. Bob runs
`export --seeds H,<child words> --keys <A,B plates>`. Port 1 reads (d)
literally: seat K is "missing", and `export` refuses or scans nothing.
Port 2 seats K by (c). In neither port is the cheap wallet found by rule.

**Fix.** (a) In (d), say "when the parent is given and the child derived
from it". A given seed whose letter equals a seat's letter and which is
not the parent then fills that seat by (b)/(c) as usual. (b) Give
`export` an explicit rule: a child entry is also derived from every
given seed that fills the seat whose letter the card's hot child has.
That seat is known when the TLV fingerprint matches, or when it is the
only seat filled by a seed whose letter no other entry's parent has.
Simpler: add a 1-bit "hot seat present" and a 5-bit seat index to the
child entry, or state that the heir restores the cheap wallet by hand
from the plate's label and that `export` prints that instruction. (c) Add
the `hot` kit, with and without a TLV, to the r21 I3 vector, stating
which accounts `export` prints.

### Minor

- **M1. The r21 I3 test vector's template is not a valid descriptor.**
  - **Where.** §5c kits, "Test vector (r21 I3):
    `tr(NUMS,{pk(@0),pk(@1),and_v(v:pk(@2),after(1260000))})`".
  - **Defect.** BIP 386 tap trees are binary: `{A,B,C}` is not
    `TREE`. rust-miniscript ff4732e refuses it ("taptree branch must have
    2 children, but found 3"), and md-codec's `TapTree` node is binary
    too.
  - **Scenario.** A port that builds its vector suite from the spec
    fails at parse and never exercises the kit-note and refusal
    behaviour the vector is meant to pin. A port that "fixes" it picks
    `{pk(@0),{pk(@1),…}}` or `{{pk(@0),pk(@1)},…}`. That choice changes
    no unit order (§5a flattens), but it gives two different expected
    card bytes.
  - **Fix.** Write `tr(NUMS,{pk(@0),{pk(@1),and_v(v:pk(@2),after(1260000))}})`.

- **M2. Plate precedence (a) is contradicted by the seed/plate-disagreement rule and by §7 `verify`'s failure list, and the latter fails the r21 I2 vector.**
  - **Where.** §5c precedence (a): "a seat that the §4 rule fills from a
    given mk1 plate is **filled by that plate** … a given seed of the
    seat's letter must agree with the plate". §5c "Nothing on the card
    checks a seed": "A seed and a plate that disagree on one seat are a
    loud warning in `export` and `member --for-spend`, which **scan
    both**". §7 `verify`: fails "on a seat of the given seeds' letter that
    no given seed's fingerprint matches (r21 M3, the same rule as `member`
    and `address`)".
  - **Scenario.** (1) An heir gives seed A with a mistyped passphrase and
    plate A. By (a) `export` seats the plate. By the later sentence it
    scans both seatings, which doubles the count and can push the job
    over K!. (2) The r21 I2 vector: Bob's kit runs `verify --seeds C2
    --keys <A plate, C1 plate>`. Seat C1 has letter C, which is the given
    seed's letter, and no given seed matches its fingerprint, so the §7
    sentence fails Bob's kit although the vector says it passes. §5c's
    own bullet says such a seat "is left to a plate".
  - **Fix.** In §7 `verify`, say "a seat of the given seeds' letter that
    no given seed's fingerprint matches **and no plate fills**". In §5c,
    make the disagreement sentence consistent with (a): either "the plate
    fills the seat; `export` also scans the seed's seating as a labelled
    candidate, counted under K!", or drop "scan both".

- **M3. The hot seat's precedence against (b)/(c) is not ordered, and "free" does not exclude the parent's own letter.**
  - **Where.** §5c precedence (c) "Without a TLV, a lettered seat takes
    the given seed of its letter"; (d) "… it fills the seat whose letter
    equals the child's own letter when (a) did not fill it …; On a card
    without a TLV a given seed of the child's letter is then an extra
    seed". The "free" definition: "no other seat and no lettered bundle
    entry uses it".
  - **Defect.** (1) The list reads as an ordered precedence, and (d)
    defers only to (a). On a no-TLV card, a port that runs (c) before
    (d) seats a given unrelated seed K′, whose letter equals the hot
    child's K, into the hot seat and then meets (d) for the same seat.
    The child's letter was checked free only on this card (§5c advice
    covers every seed the heir holds, but `create` cannot check that), so
    K′ from another card is plausible (1/16 per extra seed). (2) When the
    parent fills no seat (allowed: its letter is then named by the hot
    entry only), whether the hot entry itself counts as a "lettered
    bundle entry" at the moment `create` searches is unstated. If it
    does not, a child whose letter equals the parent's own letter can be
    chosen. Then by (c) the parent itself fills the hot seat on a no-TLV
    card, and two ports pick different i, so they write different card
    bytes.
  - **Fix.** State that (d) is decided first for the seat it names, and
    that (b)/(c) never fill that seat when the parent is given. Define
    "free" to exclude the parent's letter always.

- **M4. The same-seed guardrail refuses the shared-letter `upgrade` that r21 I2 now admits, and its override prints a false reason.**
  - **Where.** §5c same-seed guardrail: refuses "two placeholders with the
    same letter, or else the same origin fingerprint … inside one
    `thresh` or multi fragment … unless given `--same-seed`", which
    "prints why: one seed then supplies several of the signatures".
    §7 `upgrade` works "exactly as in `create`" apart from the listed
    exceptions.
  - **Scenario.** The r21 I2 vector, a BIP 48 2-of-3 whose seeds C1 and C2
    share letter C, is refused by the letter test. `--same-seed` gets
    past it, but the tool then tells the owner that one seed supplies two
    signatures, which is false, and trains owners to pass `--same-seed`.
    The vector does not mention the flag, so ports differ on whether the
    vector passes.
  - **Fix.** Test by fingerprint first when the TLV (or records) give
    both seats' fingerprints, and fall back to letters only when they do
    not. Mention the result in the I2 vector.

- **M5. The "no kit holds seed <letter>" refusal and the heir every-seat rule are still per letter on a shared-letter card.**
  - **Where.** §5c kits: "`create` refuses a seat whose letter no role
    lists"; kits are "per seed (r21 I2)".
  - **Scenario.** `upgrade … --role alice=creator:A,C#<C1> --role
    carol=heir:H`, with no role for C2. Letter C is listed, so nothing is
    refused, and C2's seed is in no kit. Every kit gets C2's mk1 plate, so
    addresses still derive, but no kit can sign with C2 and the owner is
    never told.
  - **Fix.** Apply the refusal per seed: "a seat whose seed no role
    lists", where a shared letter is identified by `letter#fingerprint`.
    Count the heir's every-seat rule the same way.

- **M6. `--hot-on` leaves the child's length, its parent and several `--hot-on` cards undefined.**
  - **Where.** §5c "One hot device on several sets" and §7 synopsis
    `--hot-child <letter>:<12|24> [--hot @j [--hot-on <set-id> …]]`:
    "With it, `create` does not search for a child index: it takes the
    child that card's hot entry names".
  - **Scenario.** The other card's entry is `A/24/3:86:0` and the owner
    types `--hot-child A:12`, or names a seed A that is not the other
    card's parent (letters are distinct only by advice). `--hot-on` may
    also be given twice, for cards whose entries name different children.
    `create` behaviour, and so the card bytes, are unspecified.
  - **Fix.** Refuse a `--hot-child` letter or length that differs from
    the other card's entry. Confirm that the derived child's xpub at the
    other card's hot seat equals that card's key (from `--sibling-keys`
    or its TLV fingerprint), and refuse otherwise. Refuse `--hot-on` cards
    that name different children.

- **M7. The heir "spends today" test leaves the epoch and the meaning of "open" undefined, and it has no override.**
  - **Where.** §5c heir role: "an heir whose listed seeds … satisfy a
    spending path that is open at slot 0 at the tip".
  - **Defect.** It does not say which epoch is meant (epoch 0, the first
    receivable epoch, or for `upgrade` epoch 0 as §6 does). It does not
    say whether "open" is §6's short-delay test (within 2016 blocks) or
    "opening time ≤ tip", or how a relative lock counts for a deposit at
    the tip.
  - **Scenario.** (1) The presets fix `after(1260000)`. From tip
    1,255,680 on (deadline minus `--min-lead`), epoch 0 is past or near.
    A port that tests epoch 0 refuses every heir kit of every preset, and
    a port that tests the first receivable epoch passes it. (2) `upgrade`
    of a funded inheritance md1 whose heir deadline has already passed,
    which is a main use case per §6: the heir path is open at (0, 0), so
    the heir's kit is refused with no override, and `upgrade` cannot
    produce the heir's kit at all. (3) A template whose heir alone has
    `older(144)`: under "opening time ≤ tip" that path is never open for
    a deposit at the tip, so the heir passes, though it spends every
    deposit a day after it confirms.
  - **Fix.** Define it as §6's open test (short-delay threshold) at the
    first receivable epoch for a deposit at the tip. For `upgrade`, test
    epoch 0 too, but only warn there, pointing to §6's sweep. Say whether
    an override exists.

- **M8. §1a's advice on BIP-85 roots conflicts with the owner-heir preset plus a hot seat, and the parent's role is not defined.**
  - **Where.** §1a: "Never put a BIP-85 root on a single-sig cold key or
    an heir-alone key". §5c/§7: the hot seed is a child "of a cold seed",
    with "`--hot-child <letter>` … the seed with that letter, which must be
    given in `--seeds`".
  - **Defect.** "Cold seed" is not defined: must the parent fill a cold
    seat of this card, or may it be an extra seed? The §1a advice is
    neither checked nor printed by `create`. With the `owner-heir` preset
    and a hot seat, the only seats are an owner single-sig and an
    heir-alone key, which are exactly the two cases §1a forbids. With
    `--hot @0` the hot key is the owner's only key. The parent would then
    be H (see I2; the every-seat rule refuses the heir kit here), or a seed
    that fills no seat, which the text neither allows nor forbids.
  - **Fix.** Say whether the parent may fill no seat. Have `create` print
    or refuse the §1a cases for the parent (refuse an heir-alone parent,
    per I2). Say what the owner-heir preset expects when a hot seat is
    wanted.

- **M9. "The preset writes nothing on the card beyond its template" contradicts the preset's default Δ.**
  - **Where.** §7 template presets: "with no delta given, a preset
    supplies the suggested Δ = 65,536 blocks", then "The preset writes
    nothing on the card beyond its template, and fixes no slot table".
    §7 elsewhere: "Each delta is required iff some slot produces that
    `after()` kind", and the table "is mandatory and explicit … there is
    no silent default".
  - **Scenario.** A port reads "writes nothing beyond its template" and
    "delta … required", and refuses `--template-preset owner-heir` without
    `--delta-blocks`. Another port writes `delta_blocks = 65,536`. The
    same command then gives a refusal in one port and a card in the other.
    The implicit Δ also enters the set id, which a user does not see
    typed.
  - **Fix.** Either require `--delta-blocks` with presets, or say "a
    preset writes its template and, unless given, `delta_blocks` =
    65,536, which `create` prints as a duration". Keep the "no silent
    default" statement consistent with that.

### Nit

- **N1.** Status block, Q3 note: "the minimal value under that bound at
  this tip would be `after(1207860)`". That is the **largest** value that
  stays under the bound: 968,788 + 239,072, since "239,073 blocks or
  more" trips it. The figure is right and the word is wrong.
- **N2.** Owner ruling 1 says the letter names the seed, not a seat. Some
  text still names seats by letter: §5c "this card's seat C is filled by
  one seed", the vectors "seats A, B, C, D in order" / "seats A, C, B, D",
  "`export --seeds A,B,H` seats K", "seat A, B and C from the plates". Use
  "the seats of letter C", "seeds A, B, C, D at `@0` … `@3`", and "seats
  the hot seat (letter K)".
- **N3.** The seat-letter size claims are gross figures. "Saves 17 bits
  for three seats" (§3, §5b) is against the written-out map on the same
  post-r21 header. Against the pre-r21 layout the net saving is 16 bits,
  and every non-identity card is one bit longer. The §5c vector compares
  the flagged card with "the same card with its map written out", which
  is itself a refused (D) encoding. Say "21 bits shorter than the
  written-out encoding, which decode refuses", and give the net figure.
- **N4.** §7 `decode` prints "the seat map, the letter per `@i`". Say that
  it marks an implied identity map ("seat = letter: A = `@0`, …"), so
  a reader can tell a flagged card from a written map.
- **N5.** The presets fix `after(1260000)`, which ages: at the 2026-09-27
  tip it is 5.0–6.1 years ahead, and from about 2031 epoch 0 is no longer
  receivable. `create` handles that (first receivable epoch), but the
  preset text reads as if the heir always waits about 5 years. Add "the
  heir's wait from a deposit is D(e) minus the deposit height, which
  shrinks as the tip approaches each deadline". The owner fixed the
  value, and this nit does not question it.
- **N6.** The `hot` kit note ("spends the hot path and this wallet
  today") could name the slots and say "every deposit at slots <s…> of
  this set", as the heir-role print does. In the r21 I3 vector the hot
  path `pk(@1)` spends every member at slot 0.

## 3. Checks that passed

- **Seat = letter flag:** bit position (flag bit 11, the twelfth, after
  rounds, before `delta_blocks`) is consistent in §3, §9 Q1 and the status
  block. m and the map are both omitted under the flag, and the decoder
  takes m from the payload's n. The D rules (flag with n > 16; written
  identity map) are listed in §3 and in §4's header-field D line. The
  set-id preimage clears the flag and omits m and the map, so the flag
  changes no set id. The card digest covers it through H. It is
  consistent with Q26's "every card carries a seat map" (§5c privacy
  note, §3 frozen list).
- **Removed options:** no synopsis or rule still takes `--hot-seed`,
  `--hot-passphrase`, `--accept-12-word hot` or `--hot-letter`. `--hot`
  requires `--hot-child` in the synopsis nesting and in the text. §10 and
  Q25/Q34 use `A/24/i:86:0`.
- **Unknown-fingerprint refusal (r21 I4):** normative in §5c, §7
  `create` and `upgrade`, with a message and a vector, and consistent
  with §4's "a card that declares fingerprints can only be seated from
  plates that carry them". The hot seat's fingerprint comes from the
  derived child.
- **Relaxed D rule (r21 I2):** the exception depends only on card
  content (TLV entries), so it stays a decode rule. The BIP 48 vector's
  shared origin path is then a §4 warning, and §4 step (1) seats the
  plates by fingerprint. Consistent, apart from M2, M4 and M5.
- **Time-value validity (r21 M2):** §3, §4 (anchor range), §5 (member
  validity, epoch-0 D rule) and Q37 now agree. A member past 0x7FFF_FFFF
  is invalid, and only `anchor_time` and epoch 0 are D.
- **Presets:** strings, units (a: owner/heir; b: quorum/heir; c:
  quorum/heir 1/heir 2, since `thresh` is not entered by the §5a walk and
  the tap tree is flattened), `or_i` justification, NUMS, BIP 68 maximum,
  weights, and the `classic` + (c) `--reorder-slot` note (deposits in
  (D − 65,535, D − `--min-lead`] open heir 2 first at slot 0 and heir 1
  first under the scale rows). All verified. `after(1260000)` and
  `older(65535)` are both block-based, so there is no BIP 379 kind mix.
- **§9:** Q3, Q25, Q33 closed consistently with the body. Q30 is reworded
  as the ground seat tag and kept on the mandatory list. Q23 and Q37
  wording matches §3 and §7. The Q24 / `upgrade` synopsis (no
  `--min-deposit`) matches §6.
- No text contradicts the four owner rulings, apart from the wording
  in N2.

Critical: 0, Important: 3, Minor: 9, Nit: 6
