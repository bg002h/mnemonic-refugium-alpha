# DRAFT — Refugium card rotation: successors, rotation in place, retirement

> **SUPERSEDED (2026-10-13) by fold J, slice J1** (`design/SPEC_refugium_mr1.md`
> §3 *Shapes* and §5d; design `design/DESIGN_fold_J.md`). Kept as a
> record; nothing below is normative, and its open r17 findings are
> moot, except the two lessons the design note keeps in its §2.6.

> **Status: OPEN DESIGN, not part of `mr1` v1.** Card rotation (successor
> cards on disjoint chains, rotation in place, the accepted predecessor
> stub, the horizon floor and its `--kits-updated` gate, the retirement
> rule, `--supersedes`, `--accept-stub*` and `--drop-accepted-stub`) has
> produced new Important findings in every review round from r9 to r17,
> so it was split out of `SPEC_refugium_mr1.md` on 2026-09-28 to let the
> core spec merge. `mr1` v1 has **one card per key set** (SPEC §4): any
> change to keys, template, table, deltas, horizon, marks, seat map or
> bundle list makes a new set, a new set on keys another set uses is
> refused, and the owner moves to new accounts. v1 **reserves** the
> successor presence flag and the horizon floor flag (SPEC §3): both must
> be 0, and a v1 decoder refuses a card with either set, as "needs a later
> version", so this design can land later without re-engraving any v1
> card. The accepted-stub flag lives inside the successor fields and is
> never read in v1. The card digest (SPEC §3) stays in v1 on its own merits
> (`verify --digest`); this note builds its `--kits-updated` use on it.
> **Must-have before v1.0** (owner, 2026-09-28): successor mode stays in
> this draft, but it must land before `mr1` v1.0 (SPEC §9 Q28).
>
> **Open findings from `REVIEW-mr1-r17.md`** (the last round; not folded):
> - **I1.** The `verify --seeds` step of the retirement rule runs only "in
>   every kit that holds every seed", which can be no kit when each kit
>   holds one seed; make it a per-bundle check over the seed plates the
>   kits will hold, brought together.
> - **I2.** The migration exception's "no key changed" branch sends a
>   disjoint-chain successor's migration to the successor, which a kit
>   holding only the predecessor never finds; migrate within the
>   predecessor's set until rule step 1 holds.
> - **M1.** A **removed** key's plate is not named as marked "old key
>   check" in step 1, so `verify <new> --keys <unmarked plates>` fails
>   with "extra plate".
> - **M2.** The old-card `verify --keys` check cannot pass once a kept
>   key's plate is re-minted with a new stub, and never ends on a no-key
>   change.
> - **M3.** The "longer horizon" mark is dropped at the next
>   re-engraving, which then destroys the longer engraving.
> - **M4.** The deposit trigger for bundle-listed siblings contradicts the
>   narrowed hand-out trigger; trigger only on the own and predecessor
>   sets and newly named entries.
> - **N1.** The r16 I2 vector's "deposits to all three wait for step 1"
>   needs "(a §7a migration excepted)".
> - **N2.** Say which wins when a horizon lowering is combined with a
>   harmful no-key change (keep the longer engraving, or destroy it).
> - **N3.** The r16 M1 vector says `create` "marks" an engraving; the tool
>   cannot mark one: "prints to mark it".
>
> **Sources.** The owner's bundle review (`SUMMARY_bundle.md`, B2 R1–R3)
> introduced rotation; it was folded in 719dbc9 and reviewed in
> `design/agent-reports/REVIEW-mr1-r9-bundle.md`, `REVIEW-mr1-r10.md`,
> `REVIEW-mr1-r11.md`, `REVIEW-mr1-r12.md`, `REVIEW-mr1-r13.md`,
> `REVIEW-mr1-r14.md`, `REVIEW-mr1-r15.md`, `REVIEW-mr1-r16.md` and
> `REVIEW-mr1-r17.md`. The text below is moved **verbatim** from
> `SPEC_refugium_mr1.md` as of c61f63c, except where marked
> *[split note]*. Section numbers (§2, §3, §5 …) in moved text refer to
> the spec, except §5d, which is the section of that name below. A moved
> paragraph that also held core text is quoted whole; the spec keeps a
> rewritten v1 form of it.

## How v1 leaves room for this design

- **Header.** The presence-flag order of SPEC §3 is unchanged: the
  successor flag stays in its place and the successor fields (below) stay
  between the horizon field and U, so the order remains parseable when a
  later version defines them. Inside the horizon field the floor flag stays
  one bit after the horizon. In v1 both flags must be 0.
- **Set id.** v1 keeps the successor flag in the set-id preimage (as a
  0 bit) and omits the horizon field, floor flag included. The set id is
  at least 64 bits, the predecessor id's width below.
- **Chains.** v1 chains are `c = 2·(S·e + s)` (epoch cards) and `c = 2s`
  (epoch-less cards), i.e. this note's formula with b = 0.
- **Card digest.** Unchanged; this note adds `--kits-updated <digest>`.

## §2 — accepted predecessor stub and the successor downgrade

*[split note]* The mk1-binding paragraph as it stood; v1 keeps it without
the `create --supersedes` clause.
**mk1 binding.** The mk1 plates of a set carry the **stub that
`mk encode --from-md1` mints from the (0, 0) md1 card**: md's template id
for a keyless card, its `WalletPolicyId` for a keyed one. That is exactly
what an upgraded md1 wallet's plates already carry, so upgrading never
invalidates a plate. `create` and `decode` print that stub in the form
`mk encode --policy-id-stub` accepts, and print the (0, 0) md1 card itself,
so the plates can be minted after the card with `--from-md1`.
*(default for the id's form; the binding to (0, 0) is the operator's.)* `mr` seats keys against member
(0, 0), checks the stubs there, then derives the requested member; it never
runs md's per-member stub check on another member, where every correct card
would warn. A stub mismatch at (0, 0) is a **refusal** in every verb that
emits a member or address (`create`, `upgrade`, `member`, `address`),
overridable with `--accept-stub-mismatch`, which prints the expected stub
and each card's stub; it is a loud warning in `export`, so an heir can
still try. The refusal is **downgraded to a loud warning**, printing the
same stubs, when something stronger than the stub confirms the keys: the
card's key check (§5c) reproduced by the plates' seating; a funded witness
that the member derives (`--funded-address <addr> --index I`); or, in
`create --supersedes` (§5d), plates whose stubs match the superseded
card's (0, 0) stub or the superseded card's own accepted predecessor
stub (below; plates kept through two template changes, r10 N1). This is
md's own disposition (a stub is a mix-up
guard, and md-cli warns on an unconfirmed stub).

*[split note]* The accepted-stub paragraph, whole; v1 keeps only its last
sentences (records, set-aside of extra plates) without the accepted stub.
**Accepted predecessor stub** (r9 I1, closing §9 Q21's stub question).
A successor with a new template (§5d) has a new (0, 0) stub, while the
plates it keeps carry the old one. So such a successor **carries the stub
it accepts** in its successor fields (§3): the 32-bit stub its kept plates
bear, written when the (0, 0) stub changes and a key is kept, by §5d's
rule (r10 I2), and copied by every later supersede whose own (0, 0) stub
equals its predecessor's (P kept or not: a rotation in place, a table or
delta change, and, on a keyless card, a key moved to another path or a
changed Fingerprints TLV), in place or on disjoint chains, unless
`--drop-accepted-stub` drops it (r11 I2, r12 I1). On a **keyed** card
the stub is its `WalletPolicyId`, which md-codec computes over origin
paths, fingerprints and xpubs, so a moved key, a changed Fingerprints
TLV and every key rotation change its own stub and take §5d's choose
rule instead (r13 M2); the rule is equality of the computed stubs, and
these examples only illustrate it. On a card that carries one, a plate bearing the accepted stub counts
as matching everywhere this section tests a stub, with a loud warning that
names both stubs ("plate minted for the predecessor's template; accepted
by this successor"): it is **not** set aside before seating (below), and
`member`, `address`, `export` and `verify --keys` seat it and warn instead
of refusing or failing. A plate whose stub matches neither is treated as
before. So a successor with a new template keeps plates whose xpubs did
not change, and its heir needs nothing but the kit. With a chain
base b > 0 (§5d), "(0, 0)" in this section means the set's template card
(§5). `[fingerprint/path]xpub` records carry no stub and prove nothing
about the plates, so they are accepted only by `create`, `upgrade`,
`decode` and `verify`; `member` and `address` require mk1 cards, or seeds
that reproduce the card's key check (§5c), so every address that receives
funds is derived from mk1 cards or from seeds the card confirms. Engrave those same
cards: the stub binds the (0, 0) card, not the xpub, so a card minted
from a wrong record still passes the stub check. When the heir holds extra
plates, a plate whose stub matches neither the card's (0, 0) stub nor its
accepted predecessor stub (above) is set aside before seating.
*(operator, 2026-09-27; the downgrade is the bundle review's, B2 F3; the
accepted stub is the operator's r9 decision)*

*[split note]* Since SPEC's journeys round 3 fold (2026-10-04), a keyed
card's stub check also accepts the template id (SPEC §2 "mk1 binding",
§9 Q40, the owner's ruling of 2026-10-04), so a plate carrying it is neither set aside nor flagged there;
the keyed-card cases of §5d (the rule keyed to the stub itself, the
`--from-md1` case and the keyed P1 → P2 case) are not yet re-read
against that.

*[split note]* Why the stub form matters for rotation; v1 keeps the pin.
**Stub form is pinned for Refugium plates** *(default, §9 Q19)*. The
keyless stub is md's template id, which excludes origin paths and the
Fingerprints TLV (md-codec `identity.rs`), so it survives every key
rotation. md-codec's open follow-up `stub-keyed-wallet-binding-at-mint`
would have mk mint xpub-sensitive stubs for keyless cards, which would
make every rotation stale every holder's plate. Until §9 Q19 is decided,
`create` and `upgrade` print the template-id stub for minting.

## §3 — successor fields, horizon floor, set id

*[split note]* The header-field list as it stood (v1 keeps the order, with
the successor flag and floor flag reserved as 0):
- **Header fields, in order:** a format version; a presence flag for each
  delta, each anchor, the horizon, the successor fields, the preset form,
  the own-wallet field, the seat map and the bundle list (one bit each, in
  that order); `delta_blocks`
  (present iff some slot produces a height `after()`, or the owner opted
  into epochs of that kind, §4; a slot produces one when the template has
  one, a to-deadline of a block `older()` exists, or an
  add-deadline-height exists); `delta_seconds` likewise for time;
  `anchor_height` / `anchor_time` (present iff that delta is present and
  the template has no `after()` of that kind, §5; each within its kind's
  range, a height 1 … 499,999,999, a time 500,000,000 … 2³¹ − 1, D, §4);
  when flagged, the **horizon** (5 bits, whole years, 11 … 31, below),
  then a floor flag (1 bit) and, when it is set, the **horizon floor**
  (5 bits, whole years, 10 … 30, below);
  when flagged, the **successor fields** (§5d): the chain base b (a
  varint), the predecessor id (64 bits, the first 64 bits of the
  superseded card's set id), a stub flag (1 bit) and, when it is set, the
  **accepted predecessor stub** (32 bits, §2); U, the unit count (5
  bits, 1…16: every template has at least one unit, §5a); S (5 bits,
  S − 1); a preset id or the S − 1 encoded
  rows (§5a, §5b); when flagged, the **own-wallet field**: the mark bits
  (S − 1 bits, one per row 1 … S − 1 in row order), then one
  **open-consent bit** per set mark bit, in the same order (§6); when
  flagged, m, the placeholder
  count (5 bits, m − 1, as md1 writes n), the seat map and the key check
  (§5c); and, when flagged, the **bundle list** (below), last. […]

The horizon floor and successor-field decode rules, whole:
  **Horizon floor (optional, r11 M1).** The shortest horizon that another
  engraving of the same set id may carry: the horizon an in-place raise
  replaced (§5d). It is written **only** by `create --supersedes` making
  a rotation in place that raises the horizon, as the predecessor's floor
  when it has one, else the predecessor's horizon (10 when it had none);
  a later re-engraving in place copies it (§5d); every other `create`, and
  `upgrade`, writes none. Decode rules (D): a floor of 0 … 9 is refused (a
  value is encoded as itself), and a floor not below the card's horizon is
  refused. The floor flag and floor are part of the horizon field, so a
  card whose horizon flag is clear cannot carry a floor flag at all, and
  a port does not look for one there. Decode test vectors (r12 N1): a
  floor of 9, refused; a floor equal to the card's horizon, refused.
  It moves no scan: the heir's default scan uses the horizon.
  It only gates the owner's hand-out: `member` and `address` refuse an
  epoch e > e_hi(floor, tip − 180 days) until `--kits-updated <this
  card's digest>` (§6), since an heir whose kit still holds only the
  replaced engraving scans only to the floor. **A card with no floor is
  never gated**: every kit holds an engraving whose horizon is at least
  this card's (r12 N3, r13 M4). An older, shorter engraving may still
  sit beside it in a kit, kept only for a sweep and marked "old key
  check" (§5d), which the gate does not guard against: it guards against
  a kit holding **only** a shorter one. It is outside the set id (omitted together
  with the horizon field, of which the floor flag and floor are part,
  r12 M2) and covered by the card digest.
  **Successor fields (optional, §5d).** Decode rules (D): b even, b ≥ 2,
  and `b + 2S − 1` ≤ 2²⁹ − 1, so every chain of epoch 0 fits md1's varint;
  the flag clear means b = 0. The predecessor id is any 64 bits; it is
  checked only against the predecessor card, when one is given (§5d). The
  accepted stub is any 32 bits, except that a stub equal to the card's own
  (0, 0) stub (the template card's, §5) is refused (D): it would accept
  nothing new, and each card has one encoding. The rule is keyed to the
  stub itself, not to P or to the kind of change (r12 I1): **every
  supersede whose own (0, 0) stub equals the predecessor's own (0, 0)
  stub copies the predecessor's accepted stub** (a rotation in place, a
  table- or delta-only successor and, on a keyless card, a key moved to
  another path and a changed Fingerprints TLV alike, r10 I2, I3, r11 I2;
  on a keyed card those change the `WalletPolicyId` stub, §2, r13 M2),
  with no plates
  needed; when the own stub differs and any key is kept, `create
  --supersedes` chooses it by §5d's rule. `--drop-accepted-stub` is the
  only way to drop it (§5d). It does not enter the set id; the card digest
  covers it (below).

*[split note]* Items of the frozen list (SPEC §3 "Versioning") that belong
to this design, quoted from it: "the branch formula `c = b + 2·(S·e + s)`";
"the successor fields' meaning and decode rules (§5d)"; "the horizon
floor's encoding, meaning and decode rules (r11 M1)"; and "the stub rule
(§5d, r11 I2, r12 I1): a supersede whose own (0, 0) stub equals the
predecessor's copies the predecessor's accepted stub, P kept or not, and
one whose own stub differs chooses it by §5d's rule, since two ports that
differ on it mint different cards from the same inputs."

The identity paragraph as it stood (v1 drops b, the predecessor id, the
accepted stub and the floor from it):
- **Identity:** a **set id** hashed over the canonical header re-encoded
  with the horizon, own-wallet, seat-map and bundle-list flags and the
  successor fields' stub flag cleared, and with the horizon field
  (including its floor flag and floor), the accepted
  predecessor stub, the own-wallet field, m, the seat map, the key check
  and the bundle list omitted (so b and the predecessor id enter it, and
  the accepted stub does not, r10 I3; the bundle list stays out so that
  two cards can name each other), plus the template as `u16be(total_bits)` ‖ P, zero-padded to a
  byte (as in the key check, §5c; P is the unadmitted re-serialisation
  above) (hash construction *open*), shown alongside the **epoch-0 slot-0 policy id**, which is the
  ordinary md1 `WalletPolicyId` of the embedded template. The set id names a
  template, its deltas, anchors, chain base, predecessor and slot
  table, not a user: two users with
  the same keyless template, deltas and table share it, and so do the old
  and new key sets of a rotation in place (§5d). It must be at least 64
  bits long, the predecessor id's width (§9 Q1). It is what
  distinguishes two cards with the same template and different deltas or
  tables, whose (0, 0) policy ids are equal. The seat map, key check,
  horizon, accepted stub, own-wallet field and bundle list are protected
  by the codex32 checksum; `verify --keys` or `--seeds` checks the key
  check itself. None of the new header fields enters the key check, whose
  preimage is unchanged (§5c).
  **The set id names a set, not an engraving.** Several engravings can
  share one set id and differ in the fields outside it (key check, seat
  map, horizon and floor, accepted stub, own-wallet field, bundle list),
  and `verify --set-id` passes on each.

*[split note]* From the card digest paragraph (the rest stays in v1):
"and `member` and `address` take it in `--kits-updated` (§6)."

Why the horizon, the accepted stub and the own-wallet field are outside
the set id, whole (v1 keeps them outside, with a shorter reason):
  **Why the horizon, the accepted stub and the own-wallet field are
  outside the set id** (r9 M3, r10 I3). None of them changes any member's
  script, branch, chain or seating: the horizon floor only gates the
  owner's hand-out (above), the horizon moves only the heir's
  default scan range (e_hi, §7) and the owner's matching guardrail, the
  accepted stub only which plates are seated with a warning rather than
  set aside (§2), and the own-wallet field only which §6 guardrails a
  row meets and where `current` and migration point. So a change of any
  of them is not a new set: it would otherwise force a disjoint-chain
  successor and a full sweep although no script changes, and, for the
  stub, would make the rotation-in-place test depend on which plates
  `create` was given (r10 I3). It is a **re-engraving in place** (§5d):
  the same set id, the same members, a new card digest, the new card in
  every kit and the old engraving destroyed. Checked against the set id's
  other uses: the predecessor id and bundle-list kind 0 name a set, which
  these fields do not change; the one-live-set rule (§4) still sees one
  set; distinctness of members is unaffected. What the set id no longer
  proves is these fields, so `verify --set-id` passing does not show the
  engraved horizon, stub or marks are the intended ones: `verify --digest`
  does. `verify` and `decode` print all three, `create` prints them
  beside the set id and the digest, and `export`'s "nothing found" causes
  include "a card whose horizon field is shorter than the one the owner
  funded under" (§7). A shorter horizon is the harmful case, and raising
  the horizon in place makes the **old** engraving the shorter one, so
  the raise writes the old horizon as the new card's **horizon floor**
  (above), §5d's retirement rule requires the new engraving in every
  kit before the next deposit or hand-out (at once when the set is
  funded, r15; a §7a migration never waits, r16 I2), and then the old
  one destroyed, and
  `member` and `address` refuse that hand-out until `--kits-updated
  <this card's digest>` (§6). §5d also refuses lowering the horizon in place without
  an override.

## §4 — one live set per key set, lineages

*[split note]* The rule as it stood; v1 restores "one card per key set".
- P: **One live `mr1` set per key set.** The harm is funds nobody can
  recover: a second set on keys already backed up tempts the user to skip
  engraving its card, and an heir holding the plates then never learns
  that set exists (operator, 2026-09-27). A second *independent* set
  therefore still needs a new account, which means new mk1 plates, which
  is the moment its `mr1` gets engraved too. A card that **supersedes**
  the live set on these keys (§5d) is the exception, because it is
  engraved in the same act and names its predecessor: either a rotation in
  place (the same set id and members; a re-engraved card when a key
check or another card byte changes, whose old engraving is then the
retired card, told apart by its card digest, §3, §5d) or a successor on disjoint
  chains. Two cards on shared keys are allowed only when they form one
  **lineage** (each later card supersedes the one before it); exactly one
  card of a lineage is **live** (the newest, which alone receives), and
  the others are **retired** (swept, and kept in every kit until
  `mr export` on each finds nothing, §5d). Two lineages that share a key
  are refused. Enforcement is in §7 `create` and `upgrade`, and is not
  optional.

## §5 — chain base b

*[split note]* The branch and fixed-table paragraphs as they stood:
**Branch.** A card declares S slots, 1 ≤ S ≤ 32 *(default for the cap:
the old table's scan budget)*. Member (e, s), 0 ≤ s < S, uses
`/<c;c+1>/*` with `c = b + 2·(S·e + s)`, where b is the card's chain
base: 0 unless the card is a successor (§5d). Slot 0 is always the
template as written, so with b = 0 epoch 0 slot 0 is `<0;1>` and an
ordinary md1 wallet is exactly member (0, 0), whatever S is. With b > 0,
member (0, 0) is at `<b;b+1>`, and the embedded md1 card is the set's
**template card**, not a member: every rule that binds or checks "the
(0, 0) md1 card" (the mk1 stubs, §2; the (0, 0) policy id shown beside
the set id, §3; `verify --against`, §7) then means the template card.
`upgrade` never issues b > 0. Chain values are capped at md1's varint limit
2²⁹ − 1, so the last epoch the index allows is ⌊(2²⁹ − b) / 2S⌋ − 1:
with b = 0, 8,388,607 at
S = 32 (member (8388607, 31) is `<536870910;536870911>`; md-codec encodes it
and refuses 2²⁹), 268,435,455 at S = 1. Members grow as `c` grows (up to
13 data symbols), so a large template's member may need a chunked md1 card
when a single string sufficed at `<0;1>`.

**The slot table is fixed for the life of the set.** S enters every
member's chain, so a card re-issued with one more row moves every member
of every epoch ≥ 1. A new slot needs a new set: a successor on the same
accounts (§5d), which costs one new card per kit, or an independent set on
new accounts (new mk1 plates and a new card); `create` says so when it
prints the table.

The epoch-less paragraph as it stood (v1: `c = 2s`, no successor vector):
**No epoch axis.** A card whose header carries no delta (§3, §4) has no
deadline function and exactly one epoch, e = 0. Its members are (0, s)
for 0 ≤ s < S, on chains `c = b + 2s` (the §5 formula at e = 0, so
b = 0 gives `c = 2s` and an epoch-less successor, §5d, starts at its
chain base); no member of an epoch e ≥ 1 exists,
and every verb refuses one with no override. Its last valid epoch is 0
and it never ends: no row can produce an `after()` without a delta
(to-deadline and add-deadline need a deadline function), so no lock
leaves its range. Every rule below that ranges over epochs, from the first
receivable to the last valid, ranges over epoch 0 alone. A card with
S = 1 and no delta describes exactly one wallet, member (0, 0), which is
its embedded md1 card: `create` says the card is just that md1 card plus
a header, suggests engraving the md1 card instead, and issues the `mr1`
card if asked (it does not refuse). Test vectors cover a lockless
`wsh(multi(2,@0,@1,@2))` with S = 1 and with add-wait rows, an
`older()`-only template with no delta, and an anchor-only card
(`--epochs`, §4) on the same template, each with the epochs `current`,
`export` and e_hi give; and an **epoch-less successor with b > 0** (an
epoch-less lockless 2-of-3 with S = 4 superseded by one with b = 8, whose
member (0, 0) is at `<8;9>` and member (0, 3) at `<14;15>`, never on the
predecessor's chains 0 … 7) (r9 I2).

## §5b — sizes of the rotation fields

*[split note]* From the size paragraph:
under the 3-bit opcode), so 8 custom rows add roughly 21–52 symbols; a seat map and key check (§5c) add 5 + 3m + 32 bits, about 9–11
symbols for three to six placeholders. The bundle fold's fields (§3) add
4 flag bits to every card and, when present: the horizon 5 bits; the
successor fields 71–102 bits (64 for the predecessor id, 1 for the
stub flag, and b as a varint: 6 bits for b = 2, 10 bits for b = 40,
29 bits for b near 2 M, 37 at most), about 15–21 symbols, plus 32 bits
(7 symbols) for an accepted predecessor stub after a template change
(§2); the b and predecessor-id part alone is 70–101 bits (r9 N1); the own-wallet field S − 1 bits plus one per marked row, at most 62; and the bundle list
about 10–20 symbols for a few entries (§3). That
pushes most cards into chunks. `create` prints the card's length in
symbols and chunks, and the heir's scan cost for S slots, before anything
is engraved (§9 Q1, Q11 fix the exact layout).

## §5d — moved in full
### 5d. Successor sets and rotation (optional)

A set's table, template and deltas are fixed (§5), and a key set may have
only one live set (§4). Rotation therefore replaces the live set with a
**successor** that names it, engraved in the same act (bundle review, B2
R1, R2). `create --supersedes <mr1>` makes one; the superseded card is
the **predecessor**, and the cards form a lineage (§4). There are two
forms:

- **Rotation in place.** When the new card's set id equals the
  predecessor's (the same template bytes P, header and table: only keys
  changed, each new key at its old key's origin path, and no Fingerprints
  or Pubkeys TLV that names a changed key; or only fields outside the set
  id changed: the horizon and its floor, the accepted stub, the own-wallet
  field, the seat map and key check, or the bundle list, §3), no new
  successor fields are written: the card keeps the predecessor's own b
  and predecessor id, if it has them, and the members are the same. P and
  so the own (0, 0) stub are kept, so by the stub rule (below, r12 I1) it
  **copies the predecessor's accepted stub** (§2, §3) whatever plates
  `create` is given, so the in-place test and the resulting card never
  depend on those inputs (r10 I3); `--drop-accepted-stub` (below) is the
  only way to drop it. It also **copies the predecessor's horizon floor**
  (§3), except that a raise of the horizon writes the floor as §3 says,
  and a lowering (under `--beyond-horizon`, below) keeps the floor only
  while it is below the new horizon. *(default)* Given `--kits-updated
  <the predecessor's digest>` (on `create` the flag takes the
  **predecessor's** digest, the engraving being replaced; on `member` and
  `address` it takes **this** card's, §6, r12 M6), the owner's statement
  that every kit holds the predecessor, `create` treats the predecessor
  as having no floor, so a re-engraving without a raise writes none and a
  raise writes the predecessor's horizon: no kit then holds only a
  shorter engraving. A value other than the predecessor's digest is
  refused, naming the predecessor's; a wrong digest is a typo, so no
  override accepts it (r13 M3, r14 N2). `create --kits-updated` is
  refused (P) **whenever it would change nothing** (r14 N2), that is
  unless the result is a rotation in place, the predecessor carries a
  floor, and the new horizon is above that floor. So a disjoint-chain
  successor, or an in-place re-engraving beside a predecessor with no
  floor, never takes it (r12 M6); a raise over a predecessor with no
  floor (which writes the predecessor's horizon either way, r13 M3) and
  a lowering under `--beyond-horizon` to a horizon at or below the
  predecessor's floor (which drops the floor anyway, above) are refused
  as no-ops, and the refusal says so.
  So that the floor does not make the flag routine, `create`, whenever
  it writes or copies a floor, and `member` and `address`, whenever the
  requested epoch lies beyond the floor's range, print "drop this floor
  by re-engraving with the same `mr create` as this card, plus
  `--supersedes <this card> --kits-updated <this card's digest>`, once
  every kit holds this engraving" (r12 M6, r13 N1). When
  no card byte changes (keys changed on a card with no key check), the
  engraved card stays in every kit as it is, and the new plates for each
  changed key still go into every kit under the **retirement rule**
  (below, r15 I2): a key change alone triggers it. When any card byte changes,
  the card is re-engraved with a new **card digest** (§3), and **the old
  engraving is the predecessor** (r9 I3): it shares the set id, and the
  bundle list names both by the same 32-bit prefix, so only the digest
  tells them apart; `create --supersedes` prints both digests, and each
  kit's record is updated to the new one. Then:
  - **Keys changed.** The old engraving stays in every kit, marked "old
    key check" and with its digest in the owner's words, until the old
    key set is swept, that is until `mr export` on the old card with the
    old seeds or plates finds nothing: `export --seeds` exports only the
    assignments whose key check matches, so the new card cannot find
    funds under the old key set, and only the old card's key check
    reproduces it. The new engraving and the new plates for each
    changed key go into every kit under the **retirement rule** (below,
    r15), whatever other fields changed with the keys. This matters most
    on a card with a key check: the key check changed too, so a kit
    holding only the old engraving finds nothing under the new keys,
    since `export --seeds` keeps only assignments whose key check
    matches. The old one, and every earlier engraving of the set id with
    the old keys, is kept for the sweep only, and destroyed when the
    sweep is proven (rule step 2, r15 M3).
  - **No key changed** (any field outside the set id changed, r11 M3: the
    horizon, the accepted stub, the own-wallet field, the seat map or key
    check, or the bundle list). There is no key set to sweep, and the old
    engraving is **harmful, not spare** (r10 I1, M6): after a horizon
    raise it is the shorter-horizon card, whose default scan misses what
    the owner funds beyond it; after an own-wallet change it may still
    carry a mark or consent bit the owner withdrew; after a stub change
    it sets aside other plates; after a seat-map change its labels are
    stale; and after a bundle-list change it hides a newly listed set or
    account from its heir. So **every kit must hold the new engraving**,
    checked by `mr verify --digest <new digest>` at each kit, under the
    retirement rule (below). **The predecessor engraving is then
    destroyed**, not kept (except after a horizon lowering, when it is
    the longer one, rule step 2, r16 M1), and so is every earlier engraving of this set
    id still in a kit whose keys equal this card's (r14 M3); an engraving
    whose keys differ stays, marked "old key check", until its sweep
    (rule step 2), even when it is older than the predecessor (r13 M4).
  `create --supersedes` prints these steps. It refuses (P) a lower
  horizon than the predecessor's, since funds may already lie beyond the
  new one, unless given `--beyond-horizon`. A
  one-seed swap on a card without a seat map costs **1 ms1 and 1 mk1 per
  kit**; with a seat map, one card per kit as well. The shared keys keep
  their chains, so the old and new key sets reuse those keys' child
  pubkeys in different scripts (a privacy link only, since at least one
  key of every script differs unless a row drops every changed key, when
  the two members are the same wallet).
- **Successor on disjoint chains.** Otherwise (a table, template or delta
  change, a key moved to another path, or a changed Fingerprints or
  Pubkeys TLV), the new
  card carries the successor fields (§3): the chain base b and the
  predecessor id. It costs **one new card per kit**, and no plate unless
  a key changed (the new plates for it, retirement rule below) or the
  stub rule below asks for plates.
  **The stub rule is keyed to the stub itself** (r12 I1), not to P or to
  a list of change kinds, in place or on disjoint chains alike:
  - **Own stub unchanged.** When the new card's own (0, 0) stub
    **equals** the predecessor's own (0, 0) stub, the new card **copies
    the predecessor's accepted stub** (r11 I2), whether P is kept or not:
    a rotation in place, a table- or delta-only change (which keep P),
    and, **on a keyless card**, a key moved to another path or a changed
    Fingerprints TLV (which change P but not the keyless stub, md's
    template id, which excludes origin paths and the Fingerprints TLV,
    §2). On a keyed card these, and every key rotation, change the
    `WalletPolicyId` stub and take the next case (r13 M2). No plates are needed and
    none change the result: every kept plate bears either the shared own
    stub or the accepted one. `--drop-accepted-stub` is the only way to
    drop it.
  - **Own stub changed.** A template change changes the (0, 0) stub; the
    successor then carries the stub its kept plates bear as its
    **accepted predecessor stub** (§2, §3), so the old plates stay valid
    for the set-aside, the stub refusal and `verify --keys` (each warns).
    When the new card's own stub **differs** from the predecessor's and
    **any key is kept** (compared as the sibling check compares keys, §7
    `create`), `create --supersedes` writes an accepted stub whenever it
    differs from the new card's own stub, by the choose rule below; when
    no key is kept, it writes none.
  The choose rule:
  - when the predecessor carries **no** accepted stub, it writes the
    predecessor's (0, 0) stub, which every plate minted for that set
    bears, **whether or not plates are given** (r10 I2): plates,
    `[fingerprint/path]xpub` records or `--seeds`;
  - when the predecessor **already carries** one, a kept plate may bear
    either the predecessor's own (0, 0) stub (minted after the last
    change) or its accepted stub (kept through two changes), and only the
    plates tell which (r11 I3). So `create` requires `--keys` holding an
    mk1 plate for **each** kept key (plates are public xpub material, in
    every kit), and refuses (P) without them, saying why and printing
    "mint an mk1 plate for each kept key from the predecessor's template
    card (`mk encode --from-md1`)" (r13 M2): a keyed card needs no plates
    to recover and may have none, so its owner meets this rule on every
    key rotation; records do not satisfy it. It reads their stubs. A plate whose stub equals the new
    card's own stub matches anyway (a template change that reverts to the
    template those plates were minted for, r11 N2) and is left out of the
    choice; if the other kept plates all bear one of the predecessor's
    two stubs (its own (0, 0) stub or its accepted stub), `create`
    writes it; if there are none, it writes none; if they bear both, it
    refuses (P) and says to re-mint one group with the new card's own
    stub. A plate bearing none of these three stubs is §2's stub
    mismatch: `create` refuses (P) unless given `--accept-stub-mismatch`
    (r12 N2). Under that override, and only then, a mismatched plate
    satisfies the requirement of a plate for its kept key, but it
    **never decides the choice** (r13 I1): the choice is made by the
    plates bearing one of the predecessor's two stubs, and when **no
    plate is left to decide** (every kept plate is mismatched or bears the
    new card's own stub), `create` writes **no** accepted stub and prints
    "no plate names a predecessor stub: plates bearing <predecessor's own
    stub> or <predecessor's accepted stub> will be set aside by this
    card". It never falls back to the predecessor's own stub here.
    Whenever `--accept-stub-mismatch` lets a mismatched plate meet the
    requirement, `create` also prints "the plates bearing <stub W> fail
    `mr verify <successor> --keys` in the retirement steps: re-mint them
    with this card's own stub <stub> before step 1 of the retirement
    rule can pass (no hand-out until then)" (r14 N3, r16 N1), since that
    step must pass.
    `--accept-stub predecessor|inherited` (the predecessor's
    own (0, 0) stub, or the accepted stub it inherited) is optional
    beside the plates: it names the stub the owner expects, and a value
    the plates contradict is refused. When **no plate decides** (every
    kept plate is mismatched or bears the new card's own stub), any
    `--accept-stub` value is refused (P), naming the result, "no accepted
    stub" (r14 M2). Without the plates it is refused too.
  - *(default)* The **`--no-mk1` waiver** applies **only when no plate
    is given** (r12 M3), on a successor made with `--no-mk1`, stated or
    implied by §5c (no kit is meant to hold an mk1 plate): the plate
    requirement cannot be met and is waived, `create` writes the
    predecessor's (0, 0) stub as in the first case, refuses
    `--accept-stub`, and prints "destroy or re-mint any mk1 plate from
    earlier cards of this lineage: a plate bearing <predecessor's own
    stub> or <predecessor's accepted stub> will be set aside by this
    card", naming both of the predecessor's stubs (one when it carries
    no accepted stub). When plates are given, the plate rule above
    applies whatever the `--no-mk1` state, stated or implied.
  **`--drop-accepted-stub`** (in place or on disjoint chains) drops the
  predecessor's accepted stub and prints "every plate still bearing
  <stub> will be set aside by this card: re-mint those plates with the
  card's own stub first". It has the same requirement (r11 I3): `--keys`
  holding an mk1 plate for each kept key (waived under `--no-mk1` only
  when no plate is given, as above, r12 M3), and it refuses (P) when any
  of them bears the stub. It is refused (P) when the predecessor carries
  no accepted stub (r13 N3). It combines with the "own stub changed"
  case: the choose rule still decides, the dropped stub is removed from
  the stubs it may write, and the drop adds only the refusal of any kept
  plate bearing that stub (r13 N3).
  Test vectors (r11 I2, I3, N2, r12 I1, r13 I1, M2, r14 M2): P1 → P2 (template change) → P2b (table
  change), with plates bearing stub(P1) seated by P2b with the warning;
  P1 → P2 (template change) → P2′ (a key moved to account 1′, disjoint
  chains) and P1 → P2 → P2′ (a rotation that changes the Fingerprints
  TLV, disjoint chains), each writing X = stub(P1) as the accepted stub
  with no plates given, and, with plates bearing X given, seating them
  with the warning;
  P1 → P2 → P3 with records only and `--accept-stub inherited`, refused
  for want of plates; P1 → P2 → P1 (a revert) with plates bearing
  stub(P1) and plates bearing stub(P2), accepted, writing stub(P2) as the
  accepted stub, both groups seated; P1 → P2 (template change, accepted
  X = stub(P1), own stub Y) → P3 (template change, own stub Z) keeping
  keys B and C, with plates for B and C that both bear a third stub W:
  without `--accept-stub-mismatch` refused, and with it writing **no**
  accepted stub and printing that plates bearing Y or X will be set
  aside (r13 I1), and with it and `--accept-stub predecessor` refused,
  naming "no accepted stub" (r14 M2); and on a **keyed** card, P1 → P2 (template change,
  accepted X = stub(P1)) → P2′ (a changed Fingerprints TLV, which changes
  the `WalletPolicyId` stub), which takes the choose rule: with no plates
  refused, printing the `mk encode --from-md1` hint, and with plates for
  each kept key bearing X, writing X (r13 M2).

**Chains stay disjoint.** A card's **highest chain** is
`b + 2·(S·E + S − 1) + 1`, where E is its set's last valid epoch (§5; 0
for an epoch-less card). `create` sets b to the smallest even value above
the **direct predecessor's** highest chain; only that card is required
(r9 M1). This suffices: the predecessor's own b already lies above every
earlier card's highest chain, and its highest chain is above its b. So an
owner who removed a swept, retired card from every kit, as the retirement
steps say, can still rotate. Earlier cards of the lineage, when given
(`--sibling`), are extra checks: `create` refuses (P) a b that does not
lie above each of them, which only a broken lineage can produce. Each
card's chains then lie strictly above those of every earlier card, and no
pubkey of a shared key is used at the same chain by two sets. Epochs of a
height set are bounded by the deadline range, so the cost is small: at
Δ = 16,384 and S = 32, a set anchored at 1,000,000 uses about 1.95 M
chains, 0.4 % of 2²⁹. `create` prints b and the successor's last valid
epoch under the index limit (§5).

**The retirement rule** (r15). One rule replaces the per-kind
retirement deadlines of earlier rounds (and r14's table). It applies to
every `create --supersedes` and so to every re-engraving of a set,
whatever changed: keys, in place or on disjoint chains; the horizon,
raised or lowered (r15 M1); the floor alone; the bundle list, seat map,
key check, own-wallet field or accepted stub; or any mix. **A key change
alone triggers it**, also on a keyless card with no key check where no
card byte changes (r15 I2). There is no per-kind deadline and no
"earliest applicable" one; every other mention of a retirement deadline
in this spec points here.

1. **Before the next deposit to any set or account the new card names
   or the old card named, or the next hand-out from the new card's own
   set or the predecessor's set, and at once if any of them is already
   funded:**
   - every kit holds the new engraving, checked by `mr verify --digest
     <the successor's digest>` at each kit, with that digest recorded
     in the kit (when no card byte changes, the engraving already there
     is the new one);
   - every kit that held a changed key's old ms1 or mk1 plate holds the
     new one **beside it** (the old one stays, marked "old key check",
     per step 2, r16 I1), and the new plates for each **added** key are
     placed as §5c places plates for a new card (r16 M3) (a kit is never
     given a seed it did not hold; no mk1 plate on a card that keeps
     none, §5c);
   - `mr verify <new card> --keys <every plate in the kit not marked
     "old key check">`, kept and new, passes in every kit, warning on
     each plate that bears the accepted stub, so a plate the new card
     would set aside is found while the owner can still re-mint it (r10
     I2, r11 I3); and, until the old key set is swept, `mr verify <old
     card> --keys <the old key set's plates>` passes too (for a key
     change with no card byte change, the same card twice, r16 I1). This
     applies to every card with plates (a plate-based card, or a
     seeds-only bundle that keeps mk1 plates per seat, §5c);
   - on a card with a key check, `mr verify <new card> --seeds <every
     seed in the kit>` passes in every kit that holds every seed (a
     seeds-only bundle, §5c, with or without mk1 plates), since that key
     check is how its heir finds the funds and a wrong new ms1 plate
     fails nowhere else (r16 I3).

   The sets and accounts "named" are the card's own set, the
   predecessor's set, and every set and account in either card's bundle
   list (§3). A **deposit** to any of them is a trigger; a **hand-out**
   (`mr member` or `mr address`, §6) is a trigger only from the card's
   own set or the predecessor's, since a hand-out from a bundle-listed
   sibling moves nothing this change touches (r16 I2). The sweep of §7a
   takes its destination from `mr address`, so it waits for step 1 too.
   A deposit already made to any of them makes step 1 due at once, also
   for a set or account the list newly names that is already in use
   (r15 I4). Given step 3, step 1 is in practice due at once in every
   case; "before the next deposit or hand-out" is only the hard stop
   while it is being carried out (r16 N3).

   **A migration (§7a) that must happen before a member's deadline
   always proceeds; the rule never delays it** (r16 I2). When no key
   changed, its destination is handed out as usual (the old engraving
   derives the same members, within its horizon). When keys changed and
   step 1 does not yet hold, it migrates under the **old** key set,
   which every kit's engraving and plates still find, and those funds
   are swept later with the rest.
2. **Only after step 1 holds in every kit may an older engraving be
   destroyed.** An engraving whose keys differ from the new card's
   stays, marked "old key check" and with its digest in the owner's
   words, until `mr export` on it with its old seeds or plates finds
   nothing; this covers every earlier engraving of the set id with the
   old keys, not only the predecessor (r15 M3), and each old key's plate
   stays, marked, with it. Every other older engraving of the set id is
   then destroyed (above), except after a horizon **lowering**: the
   predecessor is then the longer engraving, the only one whose default
   scan reaches the old horizon, so it stays, marked "longer horizon",
   until the owner confirms nothing was handed out beyond the new
   horizon, and `create` prints "the older engraving is the only one
   whose default scan reaches <old horizon>: keep it, marked 'longer
   horizon', until you know nothing was handed out beyond <new
   horizon>" (r16 M1). A predecessor on disjoint chains is another
   set: it stays until `mr export` on it finds nothing, whatever its
   keys.
3. **`create --supersedes` prints this one rule**, naming each set and
   account it covers (by set id and card digest, or by bundle-list
   entry). `create` is offline and cannot see funds, so it marks "due
   now" every one that may hold funds: all of them except the
   successor's own set on disjoint chains, from which nothing has yet
   been handed out (r16 N2). When any one is marked, step 1 is due now. `member` and `address` keep
   their existing `--kits-updated` gate beyond a horizon floor's range
   (§3, §6), a tool-enforced reminder of step 1, not a separate
   deadline.

A floor drop, a horizon lowering and a no-key re-engraving take this
rule like any other: none has a deadline of its own.

**Rules.** `upgrade` refuses `--supersedes` (its funds sit at `<0;1>`).
`create --supersedes` refuses (P) a predecessor that shares no key with
the new card, one that is itself already superseded by a card it is
given, and two lineages that share a key. It prints the retirement
steps, all under the retirement rule above:
1. engrave the successor and `mr verify --digest <the successor's
   digest>` it (none when no card byte changes);
2. record the successor's digest in every kit (r15 N3), and meet rule
   step 1 in every kit: the new engraving, the new plates for each
   changed or added key beside any old ones, `mr verify <successor>
   --keys <every plate in the kit not marked "old key check">` passing,
   and `mr verify <predecessor> --keys <the old key set's plates>`
   passing until the sweep (r16 I1), and, on a card with a key check,
   `mr verify <successor> --seeds <every seed>` passing wherever a kit
   holds every seed (r16 I3).

Then exactly one of these two alternatives (r15 N2):
- *(keys changed, or a disjoint-chain successor)* keep the predecessor
  beside it, marked "old key check" when in place, sweep every funded
  member of the predecessor into the successor (§7a) once rule step 1
  holds, and remove the predecessor, and every earlier engraving with
  its keys, from every kit only when `mr export` on it finds nothing
  (rule step 2). For a rotation in place it prints, in those words, that
  **the old card stays in every kit until its key set is swept** whenever
  the card is re-engraved (above, r9 I3), and the old key's plate plays
  its part too: it stays in every kit, marked, until the old key set is
  swept, and while both plates are there the §4 rule sees an extra plate
  and `--try-seatings` seats both key sets;
- *(no key changed, in place: any field outside the set id, the horizon,
  accepted stub, own-wallet field, seat map or key check, or bundle list,
  r11 M3)* it prints that **every kit must hold the new engraving**,
  **and that the predecessor engraving is then destroyed** (above, r10
  I1), with both digests (the predecessor kept, marked "longer horizon",
  after a lowering, rule step 2, r16 M1), together with every earlier
  engraving of this set id whose keys equal this card's (such as the one a floor drop left
  in some kits, whose digest the kit records hold and the tool cannot
  know, r14 M3), while an engraving whose keys differ stays, marked "old
  key check", until its sweep (rule step 2, r13 M4).

The tool cannot mark a card retired: from then on the owner hands out
only from the successor.

Test vectors (r15, one per r15 I1–I4 scenario):
- *(I1)* An in-place rotation of seed C on a 2-of-3 card with a key
  check that also adds `--bundle-account held:84:0`: `create
  --supersedes` prints the one rule, naming this set (both digests) and
  `held:84:0`, both marked "due now": the new engraving and the C′ ms1
  and mk1 plates in every kit, and `verify --keys` passing, now, since
  this set is funded, and not merely before the next deposit to
  `held:84:0` or the next hand-out from this set. The same with a
  disjoint-chain successor (a table change) names the predecessor's set
  and `held:84:0` "due now" and the successor's own set without the mark.
- *(I2)* A keyless 2-of-3 plate-based card with no key check, rotating C
  to C′ in place: no card byte changes, nothing is re-engraved, and
  `create --supersedes` still prints the rule, this set "due now": the
  C′ ms1 and mk1 plates beside the C plates wherever those were kept,
  the C plates marked "old key check"; `mr verify <card> --keys <A, B,
  C′ plates>` (every plate not so marked) and `mr verify <card> --keys
  <A, B, C plates>` (the old key set) both passing in every kit, now;
  the old C plates stay in every kit, marked, until `export --keys <A,
  B, C>` finds nothing (r16 I1). `verify --keys` over every plate in the
  kit, both groups, fails with "extra plate", as §4 says it must.
- *(I3)* E2 (floor F, horizon H) in kits A and B; a floor drop with
  `--kits-updated` makes E3, and `create` prints the rule, this set "due
  now", with no "no deadline" case: E3 in both kits now, and E2
  destroyed only after that. A later in-place rotation E3 → E4 prints
  the rule again and tells the owner to mark every engraving with the
  old keys, E3 and any E2 still in a kit, "old key check", each kept
  until `export` on it with the old keys finds nothing.
- *(I4)* A bundle-list-only re-engraving in place adding
  `--bundle-account held:84:0` for a hot wallet funded a year ago: the
  rule names this set and `held:84:0`, both "due now", so the new
  engraving goes into every kit now, not at the next deposit to the
  account.

Test vectors (r16):
- *(I2)* Sets A and B each name the other with `--bundle-card`; B has a
  funded relict member whose path opens in 3 weeks. A bundle-list-only
  re-engraving of A adding a hot wallet prints the rule naming A, B and
  the hot wallet "due now": deposits to all three wait for step 1,
  hand-outs only from A. `mr address` on B for the migration's
  destination is not held, and the migration proceeds before its
  deadline.
- *(I3)* A single-owner 2-of-2 seeds-only bundle (`--no-mk1` implied,
  key check present), rotating B → B′ in place (E1 → E2), where one kit
  receives a B′ ms1 plate from an aborted attempt: `create --supersedes`
  prints `mr verify <E2> --seeds <every seed>` in step 1, which passes
  in every other kit and fails ("no assignment matches the key check")
  in that one, so the owner re-makes that plate before any hand-out.
- *(M1)* E1 (horizon 25) with a member funded at year 20; E2 lowers the
  horizon to 15 under `--beyond-horizon`: `create` prints that E1 is the
  only engraving whose default scan reaches 25 years and marks it
  "longer horizon", kept after step 1 holds.

**Decode and verify.** A decoder checks only §3's rules for the fields.
`verify --predecessor <mr1>` and `export` given both cards also check the
lineage: the predecessor id equals the first 64 bits of the given card's
set id, and b lies above that card's highest chain; either failure is a
loud warning in `export` and a failure in `verify`.

**The heir's scan.** `export` scans a successor's members on their own
chains, exactly as any card, and prints "this set succeeds set <id>:
scan that card too if your kit holds it". Given several cards (`--card`
repeated), it scans each and prints the lineage. A predecessor cannot be
scanned without its card, since its members depend on its own header and
table; so the kit keeps it until the sweep is proven (above). **Cards
that share a set id are never merged** (r10 M5): after a rotation in
place the kit holds two engravings with the same set id and different
key checks or digests, and `export` treats each card with a distinct
digest as a separate card, scans each with the keys or seeds given (with
`--seeds`, each card's key check selects its own assignment), and labels
each result by set id, digest and key check. It never deduplicates by
set id. Two cards with the same digest are the same engraving and are
scanned once. Test vectors: two same-set-id cards with different key
checks and seeds for both key sets, where each card's funds are found;
and two with the same key check and different horizons, where each is
scanned at its own horizon.

**A kit holding only a stale predecessor** (r9 M5). A predecessor cannot
name its successor, which is made later, and the successor's chains lie
above every chain a scan of the predecessor derives. So a kit that holds
only the predecessor learns of the successor **only** through another
card's bundle list (§3) that names it, or through `mr current` (§7),
whose every answer says "only the live card of a lineage receives: if a
newer card on these keys exists, it supersedes this one" and which, once
a slot ends, says to move to a successor; nothing on the predecessor or
in its scan can. This is inherent, so
the spec guards it by practice: `export` on any card prints "an empty or
shrinking result can mean this set was superseded: look for a newer card
on the same keys"; the retirement steps (above) replace the card in every
kit under §5d's retirement rule; and an owner with several sets
names each live card in the others' bundle lists (`--bundle-card`) and
updates those lists when a set is superseded (a bundle-list-only
rotation in place, retired as above, r11 M3).

## §6 — the floor gate and supersede guardrails

*[split note]* From "Members beyond the heir's default scan":
- **Members beyond the heir's default scan.** `current`, `member` and
  `address` refuse any member of an epoch e > e_hi, where e_hi is computed
  by exactly the function `export` uses by default (§7) at the given tip
  **minus 180 days of blocks** (28,800 at 9 minutes; for time locks, 180
  days), the error the tip check lets pass unwarned. The heir's function
  already scans 180 days past its horizon (§7), so these cancel: an owner
  may fund any epoch whose earliest deadline is within the horizon of the
  real tip. The horizon is the card's horizon field when present (§3),
  else 10 years, and both sides use the same one, so the margins still
  cancel. `current --lead` up to that horizon (`10y` by default, `25y` on
  a card whose field is 25) stays inside the guardrail for any
  slot whose `after()`s are not moved earlier (a negative shift or
  to-deadline j): an open slot's own locks are at their minimum, but its
  branch still belongs to epoch e. For a slot with negative j, meeting the
  lead may need an epoch past e_hi; `current` then answers e_hi and prints
  the shorter lead achieved. **Beyond the floor's range, every kit must
  hold this engraving** (r10 I1, r11 M1): on a card with a **horizon
  floor** (§3), which only an in-place horizon raise writes, `member` and
  `address` refuse any member of an epoch e > e_hi(floor, tip − 180
  days), the e_hi the floor gives by the same function, unless given
  `--kits-updated <digest>`, where the digest must equal **this** card's,
  the card being read (§3); any other value is refused, naming this
  card's. (`create --kits-updated` instead takes the predecessor's
  digest, refusing any other value and any no-op, §5d, r12 M6, r13 M3,
  r14 N2.) **A card with no
  floor is never gated**: a card minted with its horizon, and a
  disjoint-chain successor, have no shorter engraving of their set id,
  and a successor's retirement steps already put it in every kit under
  §5d's retirement rule, before any deposit to it; a card whose floor was
  dropped by `create --kits-updated` was made only once every kit held
  its predecessor, whose horizon is at least its own (equal, or greater
  after a lowering under `--beyond-horizon`, r14 N1), so every kit holds an engraving whose
  horizon is at least this card's, though a shorter one kept for a sweep
  may sit beside it (r13 M4). The floor is the right threshold because it is the
  shortest horizon another engraving of the set id can carry (§3; §5d
  refuses lowering the horizon without an override), and the tool cannot
  read the old engraving's. The flag is the owner's statement that
  **every kit holds this engraving** (r11 M2); an older engraving may
  still sit beside it, kept only for a sweep and marked (§5d), since the
  harm the gate prevents is a kit holding **only** the shorter one.
  Destroying the old engraving is a separate retirement step. **It is a
  typed confirmation, not a check** (r11 N1): the tool computes the digest
  from the card it is reading and prints it in its own refusal, so it
  cannot and does not verify any kit; the check is `mr verify --digest`
  at each kit (§5d). The refusal prints "every kit must hold the card with
  digest <digest> (horizon N years) before this hand-out: an heir with an
  older engraving (horizon F years) scans only to its horizon". `current`
  answers as before and, for an answer beyond the floor's range, prints
  that the hand-out will need `--kits-updated`. Beyond the floor's
  range, `member` and `address` also print the floor-drop hint of §5d
  (r12 M6). Override `--beyond-horizon`, which
  prints: "an heir's default scan will not find this; tell them to use
  `--horizon` or `--exhaustive`, or re-engrave in place: `mr create
  --supersedes <this card> --horizon N`; a plain `create` given this card
  as `--sibling` is refused as a collision" (r12 M4, r13 N2). It does not suggest a
  new card: a plain `create` of the same template, table and keys with a
  longer horizon has the same set id and no floor, so its hand-outs are
  never gated while a kit may still hold only this engraving. The
  effective guard against that is the sibling check (§7 `create`):
  given this card as `--sibling`, such a `create` is a set-id collision
  and is refused unless made with `--supersedes` (r13 N2). *(default)*
  `create` also warns when its set id equals that of a card given in
  `--bundle-card` (r12 M4), which rarely fires, since that flag names
  other sets. An heir scanning at a later tip computes
  an e_hi at least as large, so the default scan covers every member the
  owner could fund without the override, provided the owner's tip was no
  more than 180 days ahead of the real one, and provided the heir holds
  the engraving the owner handed out from, which `--kits-updated` makes
  the owner confirm beyond the floor's range. The gate is sound: every
  kit holds an engraving whose horizon is at least the floor (or, with
  no floor, at least this card's horizon, r12 N3, r13 M4), and the owner's e_hi(floor, tip − 180 days)
  is at most the heir's e_hi at any later tip plus 180 days, so no
  hand-out it lets through is missed by any engraving's default scan. The §7 tip check refuses a
  tip whose height and time disagree with its anchor by more than 180
  days, but it cannot detect a consistent
  height and time that are both in the future; that is why every verb
  prints the tip it used with its date. For an epoch-less card (§5)
  e_hi = 0, every member is inside the heir's scan, and this guardrail
  never fires; `--beyond-horizon` cannot reach an epoch that does not
  exist.

The `upgrade` and "unengraved sets" bullets as they stood:
- **Upgrade and old md1 copies:** the old md1 still decodes as an ordinary
  wallet, and an heir holding only it recovers member (0, 0) and nothing
  else. `upgrade` output lists what to replace: every copy of the md1 card,
  with heirs, executors and other locations, and says to replace them with
  the `mr1` card **before** the first deposit to any member other than
  (0, 0). Retire the md1 only after `mr verify` passes. This is not a
  supersede (`upgrade` refuses `--supersedes`, §5d), so §5d's retirement
  rule does not apply: the md1 card's funds sit at member (0, 0), which
  the `mr1` card also finds, and the md1 card stays valid for them (r15
  M2). (Keep `upgrade`,
  operator 2026-09-27; an md-side hint is a follow-up for md.)
- **Unengraved sets.** `create` and `upgrade` end by printing the set id and
  "this set is unrecoverable until this card is engraved and `mr verify
  --set-id … --keys <the minted plates>` passes" (for a seeds-only
  bundle, `--seeds <every seed>`, §5c, and, when it keeps mk1 plates per
  seat, `--keys` as well); record the set id and the **card digest**
  (§3) in every kit, with the horizon and any floor, accepted stub and own-wallet marks
  printed beside them, which the set id does not cover, and check each
  kit's card with `mr verify --digest`.
  `verify --keys` is part of minting for every card, with or without
  fingerprints or a key check, since it is the step that checks the plates
  against the card (stubs, seating and, when present, the key check); for
  a successor, with every plate in the kit not marked "old key check",
  kept or minted, and the marked old key set's plates against the old
  card until its sweep (§5d, r11 I3, r16 I1).

## §7 — tool options

*[split note]* `create` as it stood (synopsis and the sibling / `--supersedes`
text):
- `mr create <template> [--epochs] [--delta-blocks N] [--delta-seconds S] --height H
  --time T --keys @j=… … (--sibling <mr1|md1> [--sibling-keys …] … |
  --no-other-cards-on-these-keys) [--fingerprints] [--min-lead L]
  [--accept-deadline] [--small-delta] [--accept-stub-mismatch]
  [--accept-tip] (--slots <file> | --preset none|classic)
  [--anchor-height A] [--anchor-time A] [--seat-map <labels> |
  --seat-map-from-fingerprints] [--same-seed] [--lockup-slot]
  [--lockup-no-window] [--reorder-slot] [--far-slot] [--open-slot] [--accept-set-end]
  [--accept-anchor] [--supersedes <mr1> [--accept-stub predecessor|inherited]
  [--drop-accepted-stub] [--kits-updated <digest>]] [--own-wallet <s,…>]
  [--single-owner [--no-seat-map] [--no-mk1]] [--seeds …] [--horizon <years>]
  [--bundle-card <mr1|md1> …] [--bundle-account <seed>:<purpose>:<n> …]`

  says so, with the S = 1 suggestion of §5 when it applies. Admission (§4) runs. The sibling question is mandatory:
  either pass every existing `mr1` or md1 card on these accounts, or attest
  there are none. A retired card removed from every kit after its sweep
  (§5d) need not be passed; with `--supersedes`, only the direct
  predecessor is required (§5d, r9 M1). Two cards collide when any key matches, compared by xpub
  when the sibling's keys are given (`--sibling-keys`), otherwise by
  (fingerprint, origin path) when both cards declare fingerprints; otherwise
  `create` refuses with "cannot tell whether these share keys; pass the
  sibling's keys with `--sibling-keys`". A collision is refused unless
  the card supersedes the colliding set with `--supersedes` and every
  other colliding card is a retired card of the same lineage (§4, §5d).
  `--supersedes` names the live card this one replaces (§5d) and prints
  whether the result is a rotation in place or a successor, b, any
  accepted predecessor stub (§2) and where it came from (the
  predecessor's (0, 0) stub, its accepted stub copied because the own
  (0, 0) stub is unchanged, r12 I1, or the stub the kept plates bear), any horizon floor and where it came
  from, the old and new card digests, and the retirement steps: `mr
  verify <successor> --keys <every plate in the kit not marked "old key
  check">`, and until the sweep `mr verify <predecessor> --keys <the old
  key set's plates>`, for every card with plates (r11 I3, r16 I1); on a
  card with a key check, `mr verify <successor> --seeds <every seed>`
  wherever a kit holds every seed (r16 I3); that the old card stays in
  every kit until its key set is swept; or, when no key changed, that
  the old one, and every earlier engraving of the set id whose keys
  equal this card's, is destroyed once the new engraving is in every kit
  (§5d, r11 M3, r14 M3, r16 M2), except the longer predecessor after a
  horizon lowering (r16 M1). In every case,
  including a key change with no card byte change, it prints §5d's one
  **retirement rule**, naming each set and account it covers and
  marking "due now" each that may already be funded (r15). `--accept-stub
  predecessor|inherited` and `--drop-accepted-stub` are §5d's (r10 I2,
  I3, r11 I2, I3, N2, r12 I1, r13 N3), as is the result under
  `--accept-stub-mismatch` when no kept plate bears a predecessor stub:
  no accepted stub, with any `--accept-stub` refused (r13 I1, r14 M2),
  and the printout that the mismatched plates must be re-minted before
  they can pass `verify --keys` (r14 N3); when the predecessor carries an accepted stub, a change of the own
  (0, 0) stub with a kept key, or a drop, needs `--keys` with a plate for
  each kept key, which `--no-mk1` waives only when no plate is given (r12
  M3). `--kits-updated <the predecessor's digest>` (here the
  **predecessor's** digest; on `member` and `address`, this card's) lets
  an in-place re-engraving drop the predecessor's horizon floor; a value
  other than the predecessor's digest is refused with no override,
  naming it, and the flag is refused (P) whenever it would change
  nothing, that is unless the result is a rotation in place, the
  predecessor carries a floor and the new horizon is above that floor
  (§5d, r12 M6, r13 M3, r14 N2). `--own-wallet` marks rows as their own wallets (§6).

From `create`'s printout: It also prints: whether the card must be re-engraved when a seed changes
  (yes with a seat map or a Fingerprints or Pubkeys TLV, §5d); the secrets

`upgrade`: "and `--supersedes` is refused (§5d)".
`verify`, `decode`, `member`, `address`, `current` as they stood:
- `mr verify <mr1> [--set-id ID] [--digest D] [--against <md1>] [--keys <mk1…|records>]
  [--seeds …] [--predecessor <mr1>]` —
  re-reads an engraved card and prints the set id, the card digest (§3)
  and (0, 0) policy id;
  with `--keys`, checks each mk1 card's stub against the (0, 0) stub (§2),
  runs the §4
  seating rule on the cards, and fails when any card lacks an origin
  fingerprint the card declares, the rule fails, or a key check (§5c) is
  present and the rule's seating does not reproduce it. With `--seeds`, it
  runs the §5c seeds search and passes only on exactly one match. On a
  successor that carries an accepted predecessor stub (§2), a plate
  bearing that stub passes `--keys` with a loud warning ("minted for the
  predecessor's template; accepted by this successor"), not a failure;
  a plate matching neither stub fails (r9 M6). `--set-id` fails on a
  mismatch; it is the check that proves the deltas (and b and the
  predecessor id, §3). It does not cover the horizon and its floor, the
  accepted stub or the own-wallet field (§3), which `verify` prints. `--digest` fails
  unless the card digest (§3) equals D: it is the check that proves
  **this engraving**, every byte of it, and is the one each kit runs
  against its recorded digest after a re-engraving in place (§5d, r10
  I1). `verify` warns on a consent bit that its open test finds
  unneeded, testing epochs 0 … E_s with no tip (§3, r10 N2, r11 M5). `--against` checks only
  that member (0, 0) (the template card, when b > 0) matches the md1
  card, which is equal for any deltas. `--predecessor` checks the lineage
  (§5d).
- `mr decode <mr1>` — template, deltas, anchors, set id, card digest
  (§3), (0, 0) policy id,
  each slot's last valid epoch (or "one epoch, never ends" for an epoch-less card, §5),
  the unit list, and the slot table: for each slot, its
  operation on each unit in words, the resulting lock values at epoch 0,
  which branches it removes and keys it drops, and whether it is open or a
  lock-up (§6), and whether it is marked as its own wallet. With a seat
  map, the labels per `@i`. With successor fields, b, the predecessor id,
  any accepted predecessor stub, and "keep the predecessor card until it
  is swept" (§5d). Each marked row shows whether its open-consent bit is
  set, with §3's warning for a bit this release finds unneeded, tested
  over epochs 0 … E_s with no tip (r10 N2, r11 M5). With a
  horizon field, the horizon and any horizon floor. With a bundle list, its checklist (§3).
- `mr member <mr1> --epoch E --slot S (--keys <mk1…> [@i=…] | --seeds …) --height H --time T
  [--as descriptor|md1|policy] [--open-slot] [--accept-deadline]
  [--beyond-horizon] [--for-spend] [--min-lead L] [--accept-stub-mismatch]
  [--accept-clamped] [--lockup-slot] [--lockup-no-window]
  [--accept-keycheck-mismatch] [--reorder-slot] [--accept-tip]
  [--kits-updated <digest>]` — one member, as a descriptor, an ordinary md1 card
  (chunked if needed), or a BIP 388 policy for signer registration. Named
  flags, not positional integers, because a swapped pair silently gives a
  valid, very different member. The output states the set id, the slot's
  row in words, every lock's effective value (marking lowered ones),
  removed branches and dropped keys with the `@i` map (§5a), and each
  deadline with its date. `--seeds` (ms1 cards or BIP-39 words, with plates
  for any labels no seed covers) seats by the card's seat map and key check
  (§5c). Without `--for-spend` it is accepted only on a card with a key
  check, with seeds for every label and exactly one match (a seeds-only
  bundle, §5c). The output also gives the spending cost and the minimum
  deposit (§6, §7 `create`). `--as descriptor` gives split-chain,
  checksummed descriptors (no `<M;N>` multipath spelling), the form Core
  versions without multipath support accept. On an epoch-less card only
  `--epoch 0` exists (§5). `--kits-updated` confirms, on a card with a
  horizon floor and beyond the floor's range, that every kit holds this
  engraving, and takes **this** card's digest (§6, r10 I1, r11 M1, M2,
  r12 M6); it is a typed confirmation, not a check of any kit (r11 N1),
  and beyond the floor's range the output prints §5d's floor-drop hint. A card with no floor never needs it, and
  `--for-spend` does not need it. The output prints the card digest.
- `mr address <mr1> --epoch E --slot S --index I (--keys <mk1…> [@i=…] |
  --seeds …) --height H
  --time T [--change] [--open-slot] [--accept-clamped] [--lockup-slot]
  [--lockup-no-window] [--min-lead L] [--accept-deadline]
  [--beyond-horizon] [--accept-stub-mismatch]
  [--accept-keycheck-mismatch] [--reorder-slot] [--accept-tip]
  [--kits-updated <digest>]` — read-only address
  derivation, to verify a receive or presigned-move destination before using
  it. Prints the set id and the minimum deposit (§6); warns when I is
  outside `export`'s default range. `--seeds` as in `member` without
  `--for-spend`; `--kits-updated` as in `member`.
- `mr current <mr1> --height H --time T --lead L [--slot S]
  [--beyond-horizon] [--accept-tip]` — the nearest epoch whose every absolute lock, in
  slot S (default 0), is at least L away, each kind in its own units. L is
  a duration (e.g. `2y`), converted to blocks at 9 minutes per block for
  height locks. Locks set by `open` are ignored, since no epoch moves
  them; a lock clamped by a negative j still counts, because at later
  epochs it leaves the clamp and grows. A slot whose member has no other
  absolute lock gets the nearest
  epoch whose deadline functions `D_k(e)` are at least L away, and says
  the epoch then changes only the branch (only kinds whose `D_k(e)` is in
  range count, §5). Without `--slot`, on a card with own-wallet rows, it
  also answers for each marked row (§6). Refuses when no valid member of
  the slot meets the lead ("this slot ends at <date>; move to a new set
  or a successor, §5d"). When the answer
  lies beyond e_hi (§6), it answers e_hi instead and prints the lead
  achieved ("lead 9.4 years: the most the heir's default scan covers"),
  unless given `--beyond-horizon`; on a card with a horizon floor, an
  answer beyond the floor's range also says that `member` and `address`
  will need `--kits-updated` (§6).
  Every answer also prints "only the
  live card of a lineage receives: if a newer card on these keys exists,
  it supersedes this one" (§5d). On an epoch-less card it answers
  epoch 0 for any lead, with "one epoch (no delta): every slot is at
  epoch 0"; there is no absolute lock for a lead to measure.

From `export`:
- `mr export <mr1> [--card <mr1> …] (--keys … | --seeds …) [--height H
  --time T [--horizon D] | --epochs a..b | --exhaustive] [--range N]
  [--try-seatings [K]]` — `--card` adds a predecessor or other card of the
  bundle, scanned with the same keys or seeds (§5d); the output begins
  with each card's bundle list as a checklist (§3). For a kind-2 entry

  that `held` covers at most 8 seeds (r10 M3). Without seeds it prints
  the checklist line with the child paths. Cards that share a set id are
  scanned separately and labelled by card digest and key check, never
  deduplicated (§5d, r10 M5). `--horizon` defaults
  to the card's horizon field, else 10 years. The

From "Recovery":
  no epoch past every E_k exists (§5). The scan skips each invalid member (e, s) and names the
  skipped ones. **Coverage under per-member validity:** the owner can fund
  (e, s) only when it is valid and e ≤ e_hi at the tip less 180 days
  (§6); validity depends only on the card, e_hi does not decrease as the
  tip grows, and the heir scanning with **the engraving the owner handed
  out from** uses its horizon, so every member the owner can fund from
  that engraving without an override is valid and inside the heir's
  default scan with it at any later tip (r10 I1). Several engravings of
  one set id may carry different horizons (§3); §5d's retirement rule
  puts the newest into every kit before the next deposit or hand-out
  (at once when funded), and only then destroys the older ones (r15 M2),
  keeping the longer one after a lowering (r16 M1),
  and `member` and `address` also hold any hand-out beyond the floor's
  range (the horizon floor an in-place raise writes, §3) until
  `--kits-updated` confirms it (§6, r11 M1). A card whose header carries no delta has no kind, so
  e_hi = 0: the default scan, `--epochs 0..0` (any other range is
  refused) and `--exhaustive` all scan exactly epoch 0's S slots, and
  `export` needs no tip: the group is optional there and defaults to
  `--epochs 0..0` (a tip given is still checked as below). The
  horizon converts to blocks at 9 minutes per block and
  365.25-day years: 10 years = 584,400 blocks, plus 28,800 for the 180
  days (58,440 blocks a year, so a 31-year horizon field is 1,811,640). Example: `after(952560)`, Δ = 26,280, tip 900,000 gives e_hi = 22:
  at S = 32, 23 epochs × 32 slots × 2 chains = 1,472 descriptors at range
  1000, i.e. 1.472 M scripts in two `scantxoutset` calls; at S = 6, 276
  descriptors in one call. Scan cost is linear in S.
- A default scan that finds nothing is not proof of absence: `export` says
  so every time, names the exhaustive range, and lists known causes,
  among them: the owner passed `--beyond-horizon`, gave a tip well ahead
  of the real one, funded a seating not tried, or funded under a card
  whose horizon field is longer than this one's (§3: "if this kit's
  recorded card digest differs from this card's, this is not the
  engraving the owner last recorded"); and "an empty or
  shrinking result can mean this set was superseded: look for a newer
  card on the same keys" (§5d).

## §7a — migration during rotation
  relict receive address. An epoch-less set (§5) has no later epoch to
  migrate to: a relative lock is restarted by spending to a fresh address
  of the same member, and anything else needs a successor (§5d) or a new
  set.

- **Migrate each member before its own earliest opening, not slot 0's.**
  A shifted, to-deadline or to-wait slot can open to heirs well before
  slot 0 of the same epoch. The deadline to migrate a relict member is the
  earliest opening time (§6) among its locked paths. For a path opened
  by absolute locks only, it is one date per member, and `decode` and
  `member` print it per member. For a path with an `older()`, the
  opening depends on each deposit's confirmation, which the tool never
  sees, so the deadline is **per UTXO** (r9 M4): `decode` and `member`
  print the relative wait and "deadline = each UTXO's confirmation +
  <wait>" (with the later of that and any absolute lock on the same
  path), and the owner tracks it per UTXO. A migration due before its
  deadline always proceeds, whatever §5d's retirement rule holds (r16
  I2): with no key change its destination comes from the old engraving
  as usual; with a key change whose rule step 1 does not yet hold, it
  migrates under the old key set, swept later with the rest.

## Open questions moved from SPEC §9

*[split note]* Q1's pinned rotation fields, as it stood:
1. Header bit layout, set-id hash construction, chunk header for `mr1`.
   (The set id's and key check's preimage contents are now defined, §3,
   §5c; only the hash construction and the field widths remain. The
   bundle fold pins the new fields: horizon 5 bits (with a 1-bit floor
   flag and a 5-bit horizon floor, r11 M1), b a varint, the
   predecessor id 64 bits, the accepted-stub flag and 32-bit stub, one
   own-wallet bit per row plus one open-consent bit per marked row, and
   the bundle list's entries, §3; the set id must be at least 64 bits and
   excludes the horizon and own-wallet field, r9 M3, and the accepted
   stub, r10 I3, and the horizon floor, r11 M1. The card digest's
   preimage and width are defined, length-prefixed and padding-free, §3,
   r10 I1, r11 I1; every preimage packs bits MSB-first, r12 M1. The
   set-id, digest and key-check test vectors land with this layout.)

Q19 as it stood (v1 keeps it, without the rotation motive):
19. **md-codec follow-up `stub-keyed-wallet-binding-at-mint`** (§2).
    Landed as planned, mk would mint xpub-sensitive stubs for keyless
    cards, so every rotation would stale every holder's mk1 plate and
    §5d's costs would not hold. Decide before v1.0 (the operator's
    no-compatibility window): keep template-id stubs for Refugium plates,
    or have mk mint both stubs (a plate carries an any-of list of up to
    255). Template-id stubs are the working *default*.

Q21 and Q23 as they stood (v1 keeps Q23's first sentence):
21. Successor details (§5d), all *default*s: the 64-bit predecessor id;
    b as the smallest even value above the lineage; no md1 predecessor
    (an md1 wallet is upgraded first); no separate `mr rotate` verb
    (`create --supersedes` covers rotation in place). The stub question
    is closed (operator, r9 I1): a successor with a new template carries
    the predecessor stub it accepts (B2 R3, §2, §3), used by the
    set-aside, `member`, `address`, `export` and `verify --keys`, each
    with a warning; §2's downgrade still covers `create --supersedes`
    itself. Since r10 (I2, I3) the stub is written on every template
    change that keeps a key, stays outside the set id and is inherited
    by a rotation in place. Since r11 (I2, I3, N2) `--drop-accepted-stub`
    alone drops it, and a template change or drop whose predecessor
    carries one needs a plate for each kept key (`--accept-stub
    predecessor|inherited`); the `--no-mk1` waiver is a *default*, and
    since r12 (M3) applies only when no plate is given. Since r12 (I1)
    the rule is keyed to the stub: every supersede whose own (0, 0) stub
    equals the predecessor's copies the accepted stub, P kept or not.
    Since r13 (I1, M2, N3) a mismatched plate counts only under
    `--accept-stub-mismatch` and never decides the choice (no plate left
    to decide writes none), the change-kind examples hold on a keyless
    card only, and `--drop-accepted-stub` without an accepted stub is
    refused. Since r14 (M2) `--accept-stub` is refused when no plate
    decides.
23. The horizon field's range, 11 … 31 years (§3), and whether a card may
    lower the horizon below 10 years. The horizon floor (r11 M1) and its
    drop by `--kits-updated <predecessor's digest>` on a later in-place
    re-engraving (§5d, *default*), refused outside one and printed as a
    hint once a hand-out passes the floor's range (r12 M6); since r13
    (M3, M4) refused with a wrong digest or when the predecessor has no
    floor; since r14 (N2) refused whenever it would change nothing.
    Since r15 a floor drop has no deadline of its own: it takes §5d's
    one retirement rule like every re-engraving, and its predecessor is
    destroyed only after the new engraving is in every kit.

## History: the spec's status block for the rotation folds

*[split note]* Moved from the spec's status block (bundle fold to r16 fold), verbatim:
> been re-reviewed**. **This revision also folds the bundle review** (the
> repo owner's second review of PR #1, "One bundle for a whole Bitcoin
> life", 2026-09-28: `SUMMARY_bundle.md`, `B1`–`B5`): successor sets and
> rotation in place with a chain base b, and "one live set per key set"
> (§4, §5d); own-wallet row bits (§3, §6); seeds-only recovery as the
> default for single-owner bundles (§5c, §7); validity per member and per
> kind (§5, §9 Q15); migration per funded member (§7a); the bundle list
> and horizon fields (§3, §7); spending cost and the minimum deposit (§6,
> §7, §10); a new §1a on what a bundle restores; and five corrections (§2
> stub mismatch, §6 2Δ wording, §7 fingerprints and template id, §9 Q4,
> §9 Q19). The bundle fold was re-reviewed in `REVIEW-mr1-r9-bundle.md`
> (0 Critical, 6 Important, 6 Minor, 2 Nit), whose findings are **all
> folded here**, on the operator's decisions: a successor with a new
> template carries the predecessor stub it accepts (I1, M6, §2, §3, §5d,
> §7 `verify`, closing Q21's stub question); epoch-less chains are
> `c = b + 2s` (I2, §5); the old card stays in every kit until its key
> set is swept (I3, §5d, §7 `create`); single-owner bundles keep one mk1
> plate per seat whenever losing a seed must be survivable, and seeds-only
> without mk1 is opt-in (`--no-mk1`, I4, §1a, §2, §5c); the open test runs
> at `create` for every row, and a marked open row needs `--open-slot`
> once there, recorded on the card (I5, §3, §6); `held` covers the
> conventional BIP-85 children (I6, §3, §7 `export`, §10); only the
> direct predecessor is required (M1); the hand-out reorder re-test of a
> marked row compares with slot 0 (M2); the own-wallet field and the
> horizon leave the set id (M3); relative-lock deadlines are per UTXO
> (M4); a stale predecessor learns of its successor only from the bundle
> list or `current` (M5); and N1, N2. The r9 fold was re-reviewed in
> `REVIEW-mr1-r10.md` (0 Critical, 3 Important, 6 Minor, 2 Nit), whose
> findings are **all folded here**, on the operator's decisions: a
> **card digest** over all card bytes, printed by `create`, checked by
> `verify --digest` and recorded in the kit, identifies an engraving
> where the set id cannot (§3); a horizon or own-wallet change in place
> puts the new engraving in every kit before the first hand-out beyond
> the 10-year range and then destroys the old one, and `member` and
> `address` refuse such a hand-out until `--kits-updated <digest>`
> confirms it (I1, M6, §3, §5d, §6, §7); a template change with kept keys
> writes the predecessor's stub whatever `create` is given, and asks for
> the plates or `--accept-stub old|older` when the predecessor already
> carries one (I2, §3, §5d); the accepted stub leaves the set id, and a
> rotation in place inherits it unless given `--drop-accepted-stub` (I3,
> §3, §5d); every bundle-list account entry covers its seed's
> conventional BIP-85 children (M1), which carry no passphrase of their
> own (M2), and `held` is bounded by the 8-seed cap (M3, §1a, §3, §7); the
> open-consent bit covers every receivable epoch, which `create` tests
> (M4, §3, §6); `export` never merges cards that share a set id (M5, §5d,
> §7); and N1 (§2), N2 (§3, §7). The r10 fold was re-reviewed in
> `REVIEW-mr1-r11.md` (0 Critical, 3 Important, 6 Minor, 3 Nit), whose
> findings are **all folded here**, on the operator's decisions: the card
> digest's preimage is length-prefixed and excludes all padding,
> `SHA-256("mr1/card" ‖ u32be(Lh) ‖ u32be(total_bits) ‖ H ‖ P ‖ pad)`, so
> a single-string and a chunked engraving of the same content share a
> digest (I1, §3); every supersede that keeps P copies the accepted stub,
> and `--drop-accepted-stub` is the only way to drop it (I2, §3, §5d);
> the retirement steps of every card with plates include `verify --keys
> <every plate in the kit>`, and a template change whose predecessor
> carries an accepted stub, like `--drop-accepted-stub`, needs a plate for
> each kept key (I3, §5d, §7); an optional **horizon floor**, written only
> by an in-place horizon raise, outside the set id and covered by the
> digest, replaces the 10-year gate: `member` and `address` refuse
> e > e_hi(floor, tip − 180 d) without `--kits-updated`, and a card with no
> floor is never gated (M1, §3, §5d, §6, §7); `--kits-updated` means
> "every kit holds this engraving" (M2) and is a typed confirmation (N1,
> §6); a bundle-list-only or seat-map-only rotation in place gets its own
> retirement steps (M3, §5d); `create`'s whole-range open test uses the
> reorder test's exact decision (M4, §6); the unneeded-consent warning
> tests epochs 0 … E_s with no tip (M5, §3, §7); the `held` hint no longer
> offers labels for non-seat seeds, and `export` derives `held` accounts
> from a seed group the search does not match (M6, §3, §7); `--accept-stub
> predecessor|inherited` replaces `old|older`, and a revert to an earlier
> template keeps both plate groups (N2, §5d, §7); and `upgrade`'s
> whole-range test covers epoch 0 (N3, §6). The r11 fold was re-reviewed
> in `REVIEW-mr1-r12.md` (0 Critical, 1 Important, 6 Minor, 3 Nit),
> whose findings are **all folded here**: the stub rule is keyed to the
> stub itself, so a supersede whose own (0, 0) stub equals the
> predecessor's copies the accepted stub with no plates, P kept or not
> (a key moved to another path, a changed Fingerprints TLV), and one
> whose own stub differs uses the choose rule, with vectors for both
> cases (I1, §2, §3, §5d, §7, §9 Q21); every hash preimage packs bits
> MSB-first (M1, §3, §5c, §9 Q1); the floor is omitted with the horizon
> field in the set id (M2, §3); the `--no-mk1` waiver applies only when
> no plate is given and names both predecessor stubs for destruction
> (M3, §5d, §7); the `--beyond-horizon` printout points at `create
> --supersedes --horizon N` (M4, §6); the earliest applicable retirement
> deadline governs and tools print it (M5, §5d, §7); `--kits-updated`
> takes this card's digest on `member` and `address` and the
> predecessor's on `create`, which refuses it outside an in-place
> re-engraving that has a floor to drop or raises the horizon, and a
> floor-drop hint is printed (M6, §3, §5d, §6, §7, §9 Q23); floor decode
> vectors (N1, §3), the choose rule's "one of the predecessor's two
> stubs" (N2, §5d) and "at least this card's horizon" (N3, §3, §6). The
> r12 fold was re-reviewed in `REVIEW-mr1-r13.md` (0 Critical,
> 1 Important, 4 Minor, 3 Nit), whose findings are **all folded here**:
> a stub-mismatched plate satisfies the per-key plate requirement only
> under `--accept-stub-mismatch` and never decides the choose rule, and
> when no plate is left to decide `create` writes no accepted stub, with
> a vector (I1, §5d, §7, §9 Q21); the Rules' first-deposit deadline is
> scoped to disjoint-chain successors and in-place rotations in which
> keys changed, where it is the next hand-out (M1, §5d, §7); the stub
> rule's change-kind examples hold "on a keyless card" only, a keyed
> vector is added, and the plate refusal says to mint plates from the
> predecessor's template card (M2, §2, §3, §5d); `create --kits-updated`
> refuses a digest other than the predecessor's and a no-op (M3, §5d,
> §6, §7, §9 Q23); the no-floor statement reads "every kit holds an
> engraving whose horizon is at least this card's", a floor drop alone
> sets no deadline, and an engraving kept for its sweep is not destroyed
> with the predecessor (M4, §3, §5d, §6, §7); the floor-drop hint names
> the same `create` plus the two flags (N1), the `--beyond-horizon`
> printout names the sibling check as the guard (N2, §6), and
> `--drop-accepted-stub` is refused without an accepted stub and its
> combination with the choose rule is stated (N3, §5d). The r13 fold was
> re-reviewed in `REVIEW-mr1-r14.md` (0 Critical, 1 Important, 3 Minor,
> 3 Nit), whose findings are **all folded here**: the scattered
> retirement deadlines are replaced by **one retirement deadline table**
> in §5d, one row per change kind (key change in place, disjoint-chain
> successor, horizon raise, floor drop, bundle-list change,
> seat-map/consent/stub-only change), the earliest applicable row
> governing and printed by `create`, so a bundle-list change's "first
> deposit to a newly named set or account" is no longer masked by a key
> change's "next hand-out", with a vector; every other mention points to
> the table (I1, §3, §5d, §6, §7, §9 Q23); the plate-verify step is due
> by the table's deadline, for a floor drop before the predecessor is
> destroyed (M1, §5d); `--accept-stub` is refused when no plate decides,
> naming "no accepted stub", with a vector (M2, §5d, §7, §9 Q21); a
> floor drop's predecessor is destroyed before the next re-engraving of
> the set id, and every no-key re-engraving destroys every earlier
> engraving of the set id not marked "old key check" (M3, §5d, §7); a
> dropped floor's predecessor has a horizon "at least" its own (N1, §6);
> `create --kits-updated` is refused whenever it changes nothing, and a
> wrong digest has no override (N2, §5d, §6, §7, §9 Q23); and
> `--accept-stub-mismatch` prints that the accepted mismatched plates
> must be re-minted before `verify --keys` can pass (N3, §5d, §7). The
> r14 fold was re-reviewed in `REVIEW-mr1-r15.md` (0 Critical,
> 4 Important, 3 Minor, 3 Nit). Four rounds in a row had found
> Important problems in the per-change-kind retirement deadlines, so
> after r15 **the retirement deadlines were simplified to one rule**
> (§5d): for every `create --supersedes`, key change or re-engraving,
> before the next deposit to or hand-out from any set or account the
> new or old card names, and at once if any is funded, every kit holds
> the new engraving and the new plates for each changed key and `verify
> --keys` passes; only then may an older engraving be destroyed, one
> whose keys differ staying marked "old key check" until its sweep; and
> `create` prints that one rule, marking "due now" what may be funded.
> The per-kind table, the "earliest applicable" deadline and the floor
> drop's "no deadline" are deleted. This closes I1 (no ordering of
> events), I2 (a key change with no byte change is covered, plates
> included), I3 (a floor drop has a real deadline), I4 (an already-funded
> newly listed account makes it due now), M1 (a horizon lowering takes
> the rule), M2 (§7 `export` points to the rule, and §6 `upgrade` is
> scoped out as not a supersede), M3 (every engraving with the old keys
> is kept, not only the predecessor), N1 (the "none never masks"
> parenthetical is gone with the table), N2 (the keys-changed and
> no-key steps are labelled as alternatives) and N3 ("the successor's
> digest"), with one vector per former I1–I4 scenario (§3, §5d, §6, §7,
> §9 Q23). The simplification was re-reviewed in `REVIEW-mr1-r16.md`
> (0 Critical, 3 Important, 3 Minor, 3 Nit), whose findings are **all
> folded here** (§3, §5d, §6, §7, §7a): new plates go **beside** the old
> ones, and step 1 runs `verify --keys` over the plates not marked "old
> key check" and, until the sweep, the old key set's plates against the
> old card, with the vector fixed (I1); a §7a migration due before its
> deadline always proceeds, under the old keys when a key change's
> step 1 does not yet hold, and hand-outs trigger the rule only from the
> set's own and predecessor's sets, deposits from every named entry
> (I2); on a card with a key check, step 1 adds `verify --seeds <every
> seed>` wherever a kit holds every seed, with a vector (I3); after a
> horizon lowering the longer predecessor is kept, marked "longer
> horizon", until the owner confirms nothing was handed out beyond the
> new horizon, and `create` prints why (M1); §7 `create` destroys
> engravings "whose keys equal this card's" (M2); step 1 covers added
> keys' plates (M3); "before step 1 can pass" (N1); one offline "due
> now" rule (N2); and step 1 is stated to be due at once in practice
> (N3). The r16 fold has **not been re-reviewed**.

