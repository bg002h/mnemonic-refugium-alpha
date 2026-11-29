# Fold J design note: pre-spec review r1

Artifact: `design/DESIGN_fold_J.md` at `4c0445bc` (branch `spec/fold-j`).
Normative context: `design/SPEC_refugium_mr1.md` in the same worktree (SPEC
line numbers below are at that head). Code cited is the branch's build.
Settled rulings (O28 = B, O29 = A, O30 = B, walk findings J-A..J-H) were
not relitigated.

**Counts: 1 Critical / 11 Important / 11 Minor / 5 Nit.**

The one question: the design is sound in its mechanism (card kinds, link
fields, the room signal, identity preimages, the gate, chain reading) and
can carry a J1 spec once C1 and the "implementer must choose" gaps I6, I7,
I8 and I11 are decided. The texts table is not yet safe to copy literally:
four approved commands or instructions cannot be run or followed as
printed (I1, I2, I3, I4), and two refusals mislead on a path they reach
(I5, I10).

---

## Critical

### C1. An addendum's σ_base may leave a gap, and a successor cannot absorb a gapped shape without moving its members

**Where.** §2.1 "Successor … absorbs … Shapes are listed in σ order, so
each absorbed shape keeps its σ (O1 = A)"; §2.3 grammar "σ_base 8 bits:
first chain slot this addendum uses, 1 … 255"; §2.3 "Addendum semantics:
σ = σ_base + Σ_{j<k} S_j + s"; §2.1 "chain slots σ in [σ_base, σ_base +
Σ S_k), inside [Σ parent S_k, S_total)"; §2.3 chain-wide checks "Overlapping
σ ranges … are also refused".

**Literal failing case.** Parent: shape 0 with S_0 = 4, S_total = 20. An
addendum written with σ_base = 6 (inside [4, 20), overlapping nothing: the
design's rules accept it) and one shape of S = 3 has members at σ = 6, 7,
8, so c = 2·(20·e + 6 + s) (SPEC:12470-12474). A carry-over successor
"writes the predecessor's S_total" and lists shapes "in σ order, first the
base card's, then each addendum's"; a base card has no σ_base field, so its
shape 1 sits at base_1 = Σ_{j<1} S_j = 4 (SPEC:10239-10242), members at
σ = 4, 5, 6: c = 2·(20·e + 4 + s). Every member differs, at epoch 0
included (c = 2σ). The design's carried test ("a shape is carried when it
uses no changed seat") marks the shape carried, so `create` and `decode`
print AT8 "shape 1 (id …): carried over, same addresses as card <pred
digest>", nobody sweeps it, and the successor's hand-out gives addresses on
which nothing is funded. The funds stay on the addendum's addresses, which
only the retired addendum lists; AT14's keep rule ("keep until `mr export`
with the whole chain finds nothing in its swept shapes") never counts this
shape, so the card that finds them may be discarded. A wrong "same
addresses" claim plus a retired card that the rule lets go is a funds-loss
path.

**Fix.** Decide contiguity in J1, in the wire rules: an addendum's σ_base
must equal the chain's next free slot, Σ S over every live shape of the
chain (parent and every earlier addendum), and `create --addendum-to`
computes it; the chain-wide checks (§2.3) refuse any other value as "σ_base
<x> is not the chain's next slot <y>" and a successor refuses to absorb a
chain whose σ ranges are not contiguous from 0. Then "listed in σ order"
preserves every σ by construction, and the 8-bit field is a check, not a
choice. State in §2.1 that a carried shape keeps its σ *because* chains are
contiguous. (The alternative, keeping gaps and treating a gapped shape as
swept, contradicts R-Q7's "only the replaced seats change" and is worse.)

---

## Important

### I1. AT4's `mr address` command cannot run as printed (owner-changed row)

**Where.** §7.2 AT4: "take addresses with `mr address <card strings>
--network <net> --shape <k> --kits-updated <d> --height H --time T`".

**Failing case.** `address` requires `--epoch E`, `--slot S` and `--index
I` (`crates/mr-cli/src/address.rs:21-33`, none optional): clap exits with a
usage error before any card is read. On a keyless card, the default kind
(no Pubkeys TLV; AT5 itself hands co-signers `--keys KIT_PLATES`), the run
then needs `--keys KIT_PLATES` (SPEC:21335, E48) and refuses every untied
seat without `--seat-check` (`crates/mr-cli/src/seat.rs:894-897`;
SPEC:9996). A creator following AT4 literally on the first hand-out after a
kit round gets three refusals in a row, none naming `--kits-updated`.

**Fix.** Print the full form, in the kit notes' placeholder convention
(`crates/mr-codec/src/kits.rs:2627-2735`): "`mr address <card strings>
--network <net> --shape <k> --epoch E --slot S --index I --keys KIT_PLATES
KIT_SEAT_CHECKS --kits-updated <d> --height H --time T`, E and S from `mr
current`, I the next unused index, KIT_PLATES this kit's mk1 plates and
KIT_SEAT_CHECKS the `--seat-check` arguments this kit's notes give". Keep
the getblockchaininfo clause (`blocks` and `mediantime` are
`getblockchaininfo` fields; SPEC:21292 uses the same words). The
illustrative filled example must gain the same flags.

### I2. AT47 says the new seed's words replace a key export; the spec says a seed never supplies a cold seat's key

**Where.** §7.2 AT47 (lost-or-stolen, next command): "give the new seed's
words to `create` with `--seeds`, and no device export of its key is
needed".

**Failing case.** SPEC:21698-21701: "A seed never supplies a cold seat's
key: `--keys` is mandatory with `--seeds` too, since §5c's check compares
the signer's key with the seed (only the hot seat's key is derived …)".
`create --supersedes … --replace @2 --seeds G` with no `--keys @2=` is
refused ("typed @j (stored @i) has no key: give it as `--keys @j=KEY` …",
SPEC:21706-21710). Mid-emergency, the runner is told the one thing they
need not do is the thing `create` then demands; worse, a runner may read
it as licence to type the words into `mr` on the offline computer instead
of loading them on a clean signer.

**Fix.** Replace the clause with: "load the new seed's words on a clean
signer (never one that was at the scene), export its key at <path>, and
give it as `--keys @<i>=KEY` with its letter in `--seeds`; `mr` never
derives a cold seat's key from words". Mirror this in §3.2 "Replacing a
seat" and procedure 2 step 4.

### I3. AT42's `signer@<i>` branch is unrunnable for a root-made creator seed

**Where.** §7.2 AT42, `signer@<i>`: "restore a new signer from <L>'s ms1
plate".

**Failing case.** In root mode the creator's seeds have no ms1 plate: the
root plate backs them and the restore route is `mr child --network <net>
--letters <L> MR1_CARD` with the root plate at the prompt (the J11 line,
SPEC:21977-21987; "Restoring from the root plate", SPEC:19046-19048).
Alice, who lost the signer holding B and is "certain no one has it",
follows AT42 and looks for a plate of B that does not exist. The verb
cannot tell whether seat i is root-made (the card does not record it; that
is O29's reason), so it cannot print the right branch alone.

**Fix.** AT42 `signer@<i>`: "restore a new signer from <L>'s ms1 plate, or,
if root <n> made <L> (your kit notes' line "root <n> made letters …"), from
the root plate on the offline computer: see "Restoring from the root
plate"". The same hedge belongs in the threat table's signer row (§4.1) and
procedure 5's "Signer: restore a new signer from the plate".

### I4. AT53 step 1 promises a seat verdict its command cannot produce

**Where.** §7.2 AT53: "1. Run `mr verify NEW_CARD --card MR1_CARD --network
<net>`: it must say the new card belongs to your set, and whether your seat
is still live on it."

**Failing case.** AT11 and AT12 are printed "per seat a given seed or plate
fills" / "per filled seat". With no `--keys` or `--seeds`, `verify` fills
no seat (its seat lines come from seating, `crates/mr-codec/src/seating.rs:
428-436`), so Bob gets the link line and no "still live" or "replaced"
line, and AT53's "it must say … whether your seat is still live" is a
check he cannot complete. He may read silence as "not live".

**Fix.** Print the co-signer form the kits already use (kits.rs:2627):
"`mr verify NEW_CARD --card MR1_CARD --network <net> --seeds
\"THEIR_OWN_SEED\" --keys THEIR_KIT_MK1_PLATES THEIR_KIT_SEAT_CHECKS`"; and
state in §2.4 that AT12's per-seat lines need the seat filled.

### I5. AT12's "unlinked" refusal is wrong for an indirect link

**Where.** §2.4 "Live card … the base card that no given successor names
(by `pred_digest`), plus the addenda that name it (by `parent_set_id`)";
§7.2 AT12 refusal: "card <d new> does not name card <d old>: it is not a
later card of this set; ask the sender".

**Failing case.** Chain FIRST → SUCC → ADD (an addendum of the successor).
Bob's kit holds FIRST and SUCC; the new card is ADD. AT53 tells him to run
`mr verify ADD --card MR1_CARD` with his kit's card. ADD names SUCC's set
id, not FIRST's digest; if he gives FIRST (the card AT53 calls MR1_CARD)
the refusal says ADD "is not a later card of this set", which is false.
The design never says linkage is transitive over the given cards, so an
implementer may compare only the two cards named. A co-signer told a
legitimate card is foreign may leave it out of his kit, which is the harm
the gate exists to prevent.

**Fix.** Define in §2.4: a card is linked to the given set when it is
reachable from a given card through `pred_digest` and `parent_set_id`
links over the cards given. Split the refusal: "card <d new> names card
<x>, which was not given: give every card of this set with `--card`" when
it names something; "card <d new> names no card given: it is not a later
card of this set; ask the sender" otherwise. AT53 step 1 says "with every
card in this kit as `--card`".

### I6. Rounds and export paths for a room successor and a privacy replacement are left to the implementer

**Where.** §2.1 "A room successor … new rounds on every seat"; §3.2 "for a
privacy-only change, a new round on the same seed"; O2 "a replaced seat
with a new seed also gets a new round, above every round that seat had
anywhere in the chain"; AT18's command "`mr create --supersedes <card
strings> <chain flags> --room 16 …`".

**Failing case.** `create` takes keys, not seeds, at the path
`m/Pr'/coin'/(32·r + i)'`, and "a key at any other path is refused, naming
its path and the seat's" (SPEC:21683-21686). So every signer must export
at the new round *before* `create` runs, and someone must tell each holder
the round. Nothing in the design does for the room successor or the
privacy change (AT47 does it only on the theft path), and the design does
not say whether `create` computes r_new or the user types `--round`. A
user following AT18 types the printed command with the kit's existing
plates and is refused on every seat with a path message that never
mentions rounds or `--room`. Also undecided: how `create` tells a
privacy-only `--replace @i` (same letter, new round) from a new-seed
replacement (new letter); `--replace @i` alone carries no kind.

**Fix.** Decide in J1/J2: (1) `create --supersedes` computes each changed
seat's round as 1 + the highest round that seat has on any given card, and
refuses a key not at that path, naming the path; (2) the no-room refusal
(AT18), the "Replacing a seat" page and lost-or-stolen's AT47 print, per
seat to change, "seat @<i> (letter <L>): export its key at <path>" before
the command; (3) a privacy replacement is `--replace @i` with the same
letter in the seat map (new round), a seed replacement `--replace @i` with
a fresh letter, and `create` says which it read.

### I7. Whether a successor may add shapes or seats is unstated, and AT21's option (2) does not add the new person

**Where.** §2.1 successor: "only the replaced seats change"; §2.1 room
successor: "a full move: new rounds on every seat, nothing carried over";
§7.2 AT21 option (2): "a new root for the whole set: a successor that
replaces every seat root <n> made (<seats>) … `mr create --supersedes
<card strings> <chain flags> --root - --root-first-card --replace @<i> …
--replace @<j>`".

**Failing case.** Alice wants to add Gina. AT21 fires (root on an
addendum). Option (2) as printed replaces B, C and D with a new root's
children and adds no seat: after it, Gina still has no seat, and whether
the next step is `--addendum-to SUCC` or whether the successor itself may
take `--shapes gina.shapes` is undefined, because the design never says
whether a carry-over or a room successor may add shapes in room or new
seats. Today's "Moving to a new set" lets the new card change anything
(SPEC:26927-26929), which argues a room successor may; a carry-over
successor is defined by what it keeps.

**Fix.** State it: a room successor is a full move and may change anything
an addendum or a first card may (shapes, seats, horizon, room); a
carry-over successor changes only replaced seats, and any addition goes on
an addendum of the successor. Then AT21 (2) ends: "… then add the new
person with `mr create --addendum-to` on the successor", or lets option
(2) carry `--shapes` if the room successor is the chosen vehicle.

### I8. The chain-wide stub check reads "live card" where it must read "given card"

**Where.** §2.5: "a plate passes when it carries any stub of any live
card's shape".

**Failing case.** A room successor drops shape 1 (O10: "dropping a seat or
shape is a room successor"). Shape 1's funds may still be on the retired
card for years (AT13, AT56, AT72 all say so). The heir runs `mr export
RETIRED --card SUCC … --keys KIT_PLATES` (procedure 7). The old plates of
shape 1's seats carry shape 1's stub, which is on no live card's shape, so
under §2.5 as written they fail the stub check and are set aside; the
retired card's shape 1 is unseated and its late deposits are not found,
unless the heir knows `--accept-stub-mismatch`. Recovery blocking on a
stub rule is what SPEC:10173-10178 ("the stub check passes a plate when any
stub it carries is any shape's") avoids.

**Fix.** "any stub of any shape of any card given to the run, retired
cards included"; the surplus-plate test likewise.

### I9. §3.2 claims AT19 carries the J-D3 warning; AT19 does not (confirmed)

**Where.** §3.2 "A new first card from the same seeds (walk J-D3) … the
warning lives in text: AT18 and AT17 end with it, and the `--room` help
(AT19) and the manual's new-set entry say it." §7.2 AT19 (owner-changed)
has no sentence about a new first card at round 0.

**Failing case.** The J2 spec author copies §3.2's claim into the spec's
rule for `--room`'s help and the build's AT19 text contradicts it; or the
author trusts AT19 and the one reader who most needs the warning, the
person who chose `--room 0` and later wants a change, is never told that
"a new first card from these seeds at round 0 repeats this set's keys"
(SPEC:12376-12388).

**Fix.** Either (a) add to AT19 after "needs a full move (a room
successor": "; never a new first card from these seeds at round 0, which
repeats this set's keys)", keeping every other owner-approved word; or (b)
strike "(AT19)" from §3.2's list and leave the warning to AT17, AT18 and
the manual. (a) is recommended, because `--room 0` is where that reader
starts.

### I10. AT23 steers a permitted new-root successor to "ordinary seeds"

**Where.** §7.2 AT23 (usage refusal, `--root` without `--root-first-card`),
last sentence: "To add to or change an existing set, use `mr create
--addendum-to` or `--supersedes`, with ordinary seeds". §3.3 (O22):
`create --supersedes … --root -` is allowed with `--root-first-card` when
the successor replaces every root-made seat.

**Failing case.** Alice (J-E step 3) runs `mr create --supersedes CARD
--root - --replace @0 --replace @1 --replace @3 …` and forgets
`--root-first-card`. AT23 fires and its last sentence tells her the way
to change an existing set is ordinary seeds, so she abandons the new root
she already made by dice and makes three ordinary seeds, or wonders which
text is right. The refusal's own remedy (type `--root-first-card`) is
correct, and its closing contradicts it.

**Fix.** End AT23 with: "To add to an existing set use `mr create
--addendum-to` with ordinary seeds; a new root joins a set only on a
successor that replaces every seat the old root made (`--supersedes
--root - --root-first-card --replace …`)".

### I11. The hot device is missing from `mr lost-or-stolen`'s item vocabulary

**Where.** §4.5 ITEM table (`@<i>`, `ms1@<i>`, `signer@<i>`, `root`,
`mk1@<i>`, `card`, `journal`); §4.3 "The hot-device recipe (SPEC:27108-
27249) … J3 rewrites it to work per shape (O14)"; §4.1 "the hot child …
when the compromised seed is the hot parent"; J-F divergence "Alice's
signer was also the hot device"; AT61.

**Failing case.** Alice's phone is stolen. The verb's manual entry (AT57)
says "name the item"; no item names a phone. `signer@<hot seat>` is the
nearest, but the table does not say so, and the two cases differ: a
stolen phone compromises the hot seat only (its words are a BIP-85 child;
the parent is not on the phone), while a stolen *parent* compromises the
hot seat too (§4.1). An implementer must choose both the spelling and the
spread; a user who names the parent's seat instead of the phone gets a
verdict that compromises every shape the parent sits in.

**Fix.** Add a row: `hot` (or `signer@<i>` with i the hot seat) = "the hot
device, or any device or cloud backup synced with it" (SPEC:27113-27118),
plain = "the hot seat is compromised; its parent is not"; `--destroyed` =
"that carrier is gone; the hot child is re-derived from its parent". State
in "What it computes" that `hot` adds the hot seat alone, and that a plain
item naming the parent adds the hot seat as well (AT40).

---

## Export-gate recommendation (lens 3)

**Recommendation: do not gate `export`.** Fix the two texts instead.

1. **Protocol fact.** `mr export`'s `importdescriptors` entries are
   written with `"active": false` (`crates/mr-codec/src/export.rs:91-99`,
   "no label"). In Bitcoin Core a descriptor imported inactive is watched
   and scanned but is never the source of `getnewaddress` or
   `getrawchangeaddress` (RPC `importdescriptors`, `active`: "Set this
   descriptor to be the active descriptor for the corresponding output
   type/externality", default false). So a watch-only wallet built from
   `mr export` hands out nothing; SPEC:21135's parenthesis "(whose
   descriptors a watch-only wallet imports and hands out from)" overstates
   what the build does, and it is the only ground for the lean. The spec
   nowhere points a user at `deriveaddresses` (no hit in SPEC, mr-codec or
   mr-cli).
2. **The heir.** `export` is the heir's tool (AT56, procedure 7). An heir
   can never satisfy the gate's condition ("every holder has told you that
   `mr verify --digest <d>` passed"), and the spec's standing rule is that
   `export` and `--for-spend` never block recovery (SPEC:24962-24965,
   "recovery never blocking on it"). A refusal on `export` blocks the one
   reader who must not be blocked, to stop a reader who is not stopped by
   a typed confirmation anyway.
3. **The gate is a confirmation, not a check** (§2.2, DRAFT:893-901). A
   user who copies a descriptor out of the export and derives addresses by
   hand is bypassing deliberately; a flag they type themselves does not
   change that.

**What to do instead.** On an addendum or a successor, `export` prints one
line after AT13: "these descriptors are imported inactive: your node hands
out no address from them; take addresses only with `mr address …
--kits-updated <d>`". AT3's watch-only sentence becomes: "To watch this
card's funds, import the descriptors `mr export` prints, given every card
of this set with `--card`: your node hands out no address from them, so
that needs no `--kits-updated`". (The current AT3 wording, "take no address
from that wallet", teaches the reader that the wallet can hand out; Minor
M9.)

If the owner still wants `--kits-updated` on `export`, the only safe form
is optional and never required, which gates nothing; so the answer stays
no.

---

## Author choices (lens 4)

- **J3 is one read-only verb.** Sound. It matches "`mr` keeps no state",
  reuses `member`'s path analysis, and its refusals (AT33, AT34, AT35) each
  print the exact re-run. Gap: I11 (hot device).
- **`--held` is required.** Sound; the default `none` would print AT48 to
  the creator, which is worse than one refusal that prints the flag. Keep.
  Refine AT50 so a held seat that has its own plate is not told "engrave a
  plate now" (M5).
- **`--supersedes` + `--room` = room successor.** Acceptable only with a
  guard: `--room` on `--supersedes` turns a seat replacement into a full
  move (every seat on a new round, every funded member swept), and the
  only symptom a user who typed `--room 16` "to keep room" sees is a
  key-path refusal per seat (I6). Either keep the overload and lead the
  key-path refusal with "`--room` on `--supersedes` makes a room successor
  (a full move): drop `--room` to replace seats only", or spell the kind
  (`--move`, with `--room` optional on it). The walk's one-command refusal
  (AT18) works either way (M8).
- **Item vocabulary.** Sound; `@<i>` as "some carrier" with `--destroyed`
  refused is the right asymmetry. Add `hot` (I11); say what `--root-letters`
  does with a letter the card does not name (M11).

---

## Minors (recorded, not gating)

- M1. AT15 says "already used by card <d> of this set's chain"; O11 counts
  every card given to `create`, `--sibling` cards included. Say "by card
  <d> given to this run".
- M2. AT59's no-`mr` branch compares "the set id on the card's face"; no
  rule engraves a set id on the card (the engraving is the mr1 strings;
  SPEC:11396 the set id names a set, not an engraving). Compare the first
  8 characters of the card's first string instead. Also `verify --digest`
  prints "card digest: <value>" and then "card digest: matches"
  (`verify.rs:626, 683`); say "the first "card digest:" line".
- M3. AT17 and AT32 still use O30's form A ("see "…" in `mr --help`"); O30 is
  ruled B, so they read "see `mr procedure <name>`" (and AT57, AT66, AT68
  may point by name).
- M4. AT1's "<r> slots of room are free" on a base card given with its
  addenda: say whether r is the card's own or the chain's remaining room.
- M5. AT50 "<L> now exists only on your signer: engrave a plate now" keys on
  `--held`; a creator who holds an heir's plate for D is told to engrave one
  that exists. Say "unless you hold its plate".
- M6. §2.1: a `--supersedes` of an explicit-path (`upgrade`) card without
  `--room` is "always a room successor"; say it is refused with "give
  `--room`", not silently promoted.
- M7. §2.6 step 2 "the new lines made current": name the seat-check lines
  (`--seat-check <new set id>:@<i>=…`, kits.rs:3262), since every hand-out
  on the successor refuses untied seats without them.
- M8. The `--room`-on-`--supersedes` guard line (lens 4 above).
- M9. AT3's watch-only sentence (lens 3 above).
- M10. The privacy-only `--replace @i` form (same seed, new round) has no
  stated spelling (I6 item 3 covers it if decided there).
- M11. `--root-letters` with a letter no seat of the chain carries:
  refuse, or ignore with a line; unspecified.

## Nits

- N1. AT48 "you cannot make a successor": `create` takes keys, which the
  kit's plates give; what the heir cannot do is sweep into one. Say that.
- N2. Display ids are equal across a chain for carried and swept shapes
  alike (B_k has no S_total, round or letter; SPEC:10337-10341), so AT8 and
  AT9 rightly key on the predecessor's digest; note it so nobody "fixes"
  it.
- N3. AT57, AT66 and AT68 give `mr lost-or-stolen` without `--held`,
  `--root-letters` or the tip; the refusals complete them, so this is by
  design, but AT68 (page 1, read in panic) could carry `--held none` for an
  heir.
- N4. AT3 "an heir whose kit lacks it never finds these funds" is over-broad
  for a carry-over successor's carried shapes, which the old card finds;
  conservative, keep.
- N5. T21 on an addendum (O24) takes the root plate out for a card that
  changes no root-made seat; a cost only, owner-ruled.

---

C / I / M / N: 1 / 11 / 11 / 5
