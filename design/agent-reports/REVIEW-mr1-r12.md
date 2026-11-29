# REVIEW mr1 r12: re-review of the r11 fold (commit 523d7d2)

Status: complete. **0 Critical, 1 Important, 6 Minor, 3 Nit.**

Scope: `git show 523d7d2` on `design/SPEC_refugium_mr1.md`, read in
context: §2 (accepted stub), §3 (header, horizon, horizon floor, successor
fields, own-wallet warning, bundle list, versioning, identity, card digest),
§5c (seat map, key check, `--no-mk1`), §5d (all of it), §6 (members beyond
the heir's scan), §7 (`create`, `verify`, `decode`, `member`, `current`,
`export`), §9 Q1, Q21 and Q23.

Severity bar: a finding is Important only when it can lose funds, open a
path early, make recovery fail, or make two implementations diverge.

## Part 1: the r11 findings

| r11 | Verdict | Note |
|-----|---------|------|
| I1 digest preimage ambiguous | **Fixed** | Length-prefixed and padding-free. It is built from decoded content, and every header field has one canonical encoding (§3 canonical bytes), so a port that re-serialises and a port that reads the carried bits agree. The Lh ≡ 1 (mod 5) and the empty-pad vectors are the right ones. Two gaps remain: the bit-to-byte packing order is not stated (M1), and H's exact bits wait on Q1's header layout. |
| I2 table/delta successor drops the stub | **Fixed for "keeps P"; one gap** | A successor that changes P but not the (0, 0) stub is covered by neither rule as the text enumerates the cases. See I1 below. |
| I3 stub choice without plates | **Fixed** | A template change, or a drop, needs a plate for each kept key when the predecessor carries an accepted stub; records do not count. The retirement `verify --keys <every plate in the kit>` now applies to every card with plates. The r11 I3 scenario (Bob's plate re-minted in place) is now refused as "two different stubs". The `--no-mk1` waiver has a small edge (M3). |
| M1 over-broad 10-year gate | **Fixed** | The floor is written only by an in-place raise, is copied forward, and is dropped only under `create --kits-updated`. I traced raise/lower/raise chains, and the floor is always the minimum horizon of any engraving since the last drop, so the gate is sound. It has one bypass through a false sibling attestation, which the refusal text invites (M4). |
| M2 `--kits-updated` wording | **Fixed** | "Every kit holds this engraving"; destroying the old one is a separate step. |
| M3 bundle-list/seat-map rotation | **Fixed** | Has its own retirement branch. When several deadlines apply, the wording needs "the earliest" (M5). |
| M4 whole-range open-test decision | **Fixed** | The test now uses the reorder test's exact piecewise decision, plus a vector. |
| M5 warning needs a tip | **Fixed** | No tip: epochs 0 … E_s over each whole window. It is a superset of every range `create` and `upgrade` test. |
| M6 `held` advice | **Fixed** | The label hint is dropped, `held` covers every given seed even with no assignment, and the per-group advice is added and frozen. |
| N1 typed confirmation | **Fixed** | §6 and §7 say so. |
| N2 `--accept-stub` naming, revert | **Fixed** | Renamed `predecessor\|inherited`. On a revert, plates that bear the new card's own stub are left out of the choice. The P1 → P2 → P1 vector is consistent with the D rule (accepted ≠ own). |
| N3 `upgrade` epoch 0 | **Fixed** | §3 and §6. |

## Part 2: new findings

### Important

#### I1. A successor that changes P but keeps the (0, 0) stub falls under neither stub rule, so ports mint different cards and one sets the kept plates aside

§5d now has two stub rules:

- **Copy.** "Every supersede that keeps P copies the predecessor's accepted
  stub". Only a table- or delta-only change keeps P.
- **Choose.** "When the template changes and any key is kept", the stub is
  chosen from the predecessor's stubs or the plates.

The disjoint-chain bullet lists its triggers as "a table, template or
delta change, **or a key moved to another path**". It lists the path move
separately from "template change". Another case changes P and is listed
nowhere: a rotation on a keyless card minted with `--fingerprints`. The
new key's fingerprint changes the Fingerprints TLV, so P changes, and §5d
rules out "in place" for it ("no Fingerprints or Pubkeys TLV that names a
changed key").

In both cases P changes, but the (0, 0) stub does not. The keyless stub is
md's template id, which "excludes origin paths and the Fingerprints TLV"
(§2, "Stub form is pinned"). So neither rule clearly fires:

- The copy rule is scoped to "keeps P".
- The choose rule is scoped to "the template changes", and the text
  treats a path move as something other than a template change.
- The choose rule's first bullet writes a stub only "whenever it differs
  from the new card's own stub", and here it does not differ.

**Scenario.**
1. A single-owner 2-of-3 on seeds A, B, C has one mk1 plate per seat, and
   the card has fingerprints.
2. P1 → P2 is a template change. P2 accepts X = stub(P1). Plates B and C
   keep bearing X.
3. Seed A is compromised. The owner rotates A to A′ at the same path. The
   Fingerprints TLV changes, so P2 → P2′ is a successor on disjoint
   chains, and stub(P2′) = stub(P2).
4. The two ports now disagree:
   - Port 1 reads "template" as P, applies the choose rule, and writes X.
   - Port 2 sees neither "keeps P" nor "template change" and writes no
     accepted stub.
5. On Port 2's card, plates B and C (bearing X) match neither stub. Plate A
   stays in the kits, marked, until the old key set is swept (§5d), so an
   heir who holds it has extra plates. B and C are then set aside before
   seating, and A′'s plate alone cannot seat the card. `member` and
   `address` refuse on the stub.

The mandatory `verify --keys <every plate in the kit>` would fail on
Port 2's card, so an owner who follows the retirement steps re-mints
before the first deposit. Funds are therefore at risk only if that step
is skipped. But the two ports mint different cards (different digests)
from the same inputs, under a rule §3 Versioning now freezes. That meets
the divergence bar.

**Fix.** Key the rule to the stub, not to P or to a list of change kinds:

- When the new card's own (0, 0) stub **equals** the predecessor's own
  stub, it copies the predecessor's accepted stub, whether in place or
  not, P kept or not. No plates are needed, because every kept plate bears
  either the shared own stub or the accepted one.
- When the own stub **differs** and a key is kept, the choose rule applies
  (first bullet, or plates when the predecessor carries one).
- `--drop-accepted-stub` stays the only way to drop it.

Restate the frozen clause in §3 Versioning to match. Add test vectors:

- P1 → P2 (template change) → P2′ (a key moved to account 1′), and
- P1 → P2 → P2′ (a fingerprint change),

each writing X with no plates given, and with plates bearing X seated
with the warning.

### Minor

- **M1. The digest's bit-to-byte packing order is not stated.** The
  preimage concatenates bit strings (H ‖ P ‖ pad) after 16 whole bytes.
  Nothing in the spec says the first bit goes into the most significant
  bit of its byte (grep: no "MSB", "first bit" or "bit order"). The set
  id and the key check (§5c, "‖ P, zero-padded to a byte") have the same
  gap. md-codec and bech32 pack MSB-first, so a port built on them agrees,
  but a port that packs LSB-first gets a different digest for every card.
  The only guard is test vectors, which cannot exist until Q1 fixes the
  header layout. **Fix:** add one sentence to §3, used by all three
  hashes: "bit strings are packed into bytes most significant bit first;
  H's bits are in the order the card carries them (codex32 symbols
  MSB-first)". State that the digest vectors land with Q1.
- **M2. §3 contradicts itself on the floor in the set-id preimage.** The
  Identity bullet omits the horizon "with its floor flag and floor". The
  floor paragraph says "its flag **cleared** and its bits omitted with the
  horizon's". "Cleared" reads as a 0 bit left in the preimage. With the
  horizon flag cleared, that bit is one no decoder would read, and a port
  that writes it computes a different set id, which is a frozen value.
  **Fix:** in the floor paragraph, write "omitted together with the
  horizon field (the floor flag is part of that field)".
- **M3. The `--no-mk1` waiver is a *default*, and its trigger is
  ambiguous and blind to stale plates.**
  - *Ambiguous trigger.* §5c says `--no-mk1` "is implied" on a template
    where every path needs every label. Say a port treats the implied
    case as the waiver and the owner still passes `--keys` plates. That
    port writes the predecessor's own stub and refuses `--accept-stub`.
    Another port applies the plate rule and writes whatever the plates
    bear. The cards differ. Recovery is unaffected, since that template
    needs every seed and the plates are extra.
  - *Stale plates.* An owner who drops plates partway through a lineage
    (P1 with plates → P2 accepting stub(P1) → P3 with `--no-mk1`) leaves
    plates bearing stub(P1) in the kits. The waiver writes stub(P2), so
    those plates are set aside. That is within the owner's opt-out,
    whose price is already printed.

  **Fix:** apply the waiver only when no plate is given. When plates are
  given, the plate rule applies whatever the `--no-mk1` state. Make the
  waiver's printout say "destroy or re-mint any mk1 plate from earlier
  cards of this lineage", naming both of the predecessor's stubs.
- **M4. The `--beyond-horizon` refusal leads the owner to an ungated
  duplicate.** The owner-side refusal says "make a card with a longer
  horizon field". A plain `create` of the same template, table and keys
  with `--horizon 30` has the **same set id** (the horizon is outside it)
  and **no floor**, so it is never gated. If the owner answers the
  sibling question with `--no-other-cards-on-these-keys` (a false
  attestation, but the message invites the path), a kit that still holds
  only the 10-year engraving misses every hand-out beyond 10 years in the
  heir's default scan. This is r10 I1 again, by a path the r11 narrowing
  opened; the old gate fired on any horizon field. **Fix:** word the
  refusal as "re-engrave in place: `mr create --supersedes <this card>
  --horizon N`". Optionally, `create` could warn when its set id equals
  that of a card given in `--bundle-card`.
- **M5. When several retirement deadlines apply, "the earliest" is not
  said.** Take keys changed together with a horizon raise. The
  keys-changed bullet says the new engraving goes in "before the steps
  below require it". When a key check is present it also changed, so both
  "before the first hand-out beyond the floor's range" and "before the
  next hand-out" apply. §5d Rules separately says "before the first
  deposit to the successor". A port that prints only the horizon deadline
  lets the owner hand out under new keys within the floor's range. A kit
  holding only the old engraving then finds nothing, because
  `export --seeds` keeps only assignments whose key check matches.
  **Fix:** in both bullets, say "before the **earliest** of the deadlines
  that apply". For any key change on a card with a key check, that is the
  next hand-out.
- **M6. The floor's lifetime and the flag reuse are left to habit.**
  - *Lifetime.* Once written, the floor is copied by every later in-place
    re-engraving, so every hand-out beyond it needs `--kits-updated`
    until the owner re-engraves with `create --kits-updated
    <predecessor's digest>`. For the long-sleep cards that are the
    floor's reason to exist, the flag becomes routine again, which is the
    habit r11 M1 warned about.
  - *Flag reuse.* One flag name carries two referents. On `member` and
    `address` it takes this card's digest; on `create` it takes the
    predecessor's.
  - *Unscoped.* `create --kits-updated` on a disjoint-chain successor, or
    beside a predecessor with no floor, is not said to be refused, so
    ports may differ in whether they accept it (the CLI differs; the card
    does not).

  **Fix:** once the floor's range ends, `create` and `member` should print
  "drop this floor by re-engraving with `create --supersedes <card>
  --kits-updated <digest>`". Consider naming the `create` flag
  `--predecessor-in-every-kit <digest>`. Refuse it unless the result is
  in place and the predecessor carries a floor or the change is a raise.

### Nit

- **N1.** The floor has no decode test vectors. Add: a floor of 9
  (refused), a floor equal to the horizon (refused), and a floor flag on a
  card whose horizon flag is clear. That last one cannot occur, because
  the floor flag sits inside the horizon field; say so, so ports do not
  look for it.
- **N2.** In the template-change rule, "if the other kept plates all bear
  one stub, `create` writes it" should say "one of the predecessor's two
  stubs". As written, plates that all bear some third stub Z could be
  read as "write Z". The next clause calls such plates a stub mismatch,
  so say they are refused (P) there, or subject to
  `--accept-stub-mismatch`.
- **N3.** The §6 soundness sentence says "with no floor, the same
  horizon". After a lowering under `--beyond-horizon`, other engravings
  carry **longer** horizons. "At least this card's horizon" is the true
  (and sufficient) statement. The §3 sentence "every engraving of a set
  without an in-place raise carries the same horizon" has the same slip.

## Verified, no finding

- **Digest canonicality.** Every header field is either fixed-width or
  checked for canonical form by decode: varints are minimal, the preset
  form is canonical, S agrees with the preset, and padding bits are zero.
  Consent bits and unused deltas are carried as is. So re-serialisation
  is unique. u32be lengths after the 8-byte tag cannot collide. A digest
  truncated to 64 bits is ample for an identifier the owner holds.
- **Accepted-stub copy.** Copying in place or on a table or delta change
  never violates the D rule (accepted ≠ own), because P, and so the
  own stub, is unchanged. The in-place test stays independent of the
  inputs. The drop needs plates, so a drop cannot silently orphan a group.
- **Floor arithmetic.** Across raise → lower → raise chains (e.g. 20 →
  12 → 25 writes floor 12; 20 → 30 (floor 20) → 25 keeps 20; → 15 drops
  it), the floor always equals the shortest horizon of any engraving
  since the last drop, and a floor ≥ the new horizon is dropped, which is
  correct. Every gate e_hi(floor, tip − 180 d) is ≤ the heir's e_hi at a
  later tip + 180 d on every such engraving. A raise under `create
  --kits-updated` writes the predecessor's horizon, which is the correct
  floor given the statement.
- **Floor encoding.** Floor 10 … 30 sits in 5 bits as itself. floor <
  horizon ≤ 31 excludes 31. The floor lives inside the horizon field, so a
  card with no horizon field cannot carry one, and a lowering to 10 drops
  it.
- **Stub choice with plates (r11 I3 scenario).** Bob's re-minted plate
  (stub(P2)) beside Alice's and Carol's (X) gives two stubs, which is a
  refusal. The revert case, P1 → P2 → P1, writes stub(P2) and seats both
  groups.
