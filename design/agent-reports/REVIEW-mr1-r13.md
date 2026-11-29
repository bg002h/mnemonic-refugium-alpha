# REVIEW mr1 r13: re-review of the r12 fold (commit eb57bc1)

Status: complete. **0 Critical, 1 Important, 4 Minor, 3 Nit.**

Scope: `git show eb57bc1` on `design/SPEC_refugium_mr1.md`, read in
context: §2 (mk1 binding, accepted stub, stub form), §3 (horizon, floor,
successor fields, versioning, bit packing, identity), §5 (template card),
§5c (`--no-mk1`), §5d (all of it), §6 (members beyond the heir's scan),
§7 (`create`, `upgrade` keyed note, `verify`, `member`), §9 Q1, Q21, Q23.
Facts about md-codec checked against source in
`/home/claude/descriptor-mnemonic/crates/md-codec/src/`: `bitstream.rs`
(`BitWriter` packs MSB-first; test `write_5_bits_msb_first`) and
`identity.rs` (`compute_wallet_descriptor_template_id` hashes the
use-site-path decl, tree and `UseSitePathOverrides` only, after
canonicalising placeholder indices; `WalletPolicyId` hashes origin paths,
fingerprints and xpubs).

Severity bar: Important only when it can lose funds, open a path early,
make recovery fail, or make two implementations diverge.

## Part 1: the r12 findings

| r12 | Verdict | Note |
|-----|---------|------|
| I1 successor that changes P but keeps the stub | **Fixed** | The rule is now keyed to stub equality (§2, §3, §5d, §3 Versioning, §7 `create`, Q21). Checked against md-codec: the template id excludes origin paths and the Fingerprints TLV, and a table or delta change keeps P, so every listed case lands in "own stub unchanged" on a keyless card. Copying never breaks the D rule (accepted ≠ own), since the own stub equals the predecessor's and the predecessor's accepted stub already differs from it. Both requested vectors are added. Keyed cards are handled correctly by the rule but not by its examples (M2 below). |
| M1 bit packing | **Fixed** | One §3 paragraph, referenced from §5c and Q1; matches md-codec's `BitWriter`. |
| M2 floor in the set-id preimage | **Fixed** | Both places now say the floor is omitted with the horizon field. |
| M3 `--no-mk1` waiver | **Fixed** | Only when no plate is given; plates given means the plate rule, stated or implied; the printout names both predecessor stubs. |
| M4 `--beyond-horizon` printout | **Fixed** | Points at `create --supersedes --horizon N`. The added `--bundle-card` warning rarely fires (N2). |
| M5 earliest deadline | **Fixed in intent; one inconsistency** | "Earliest" is said in both bullets, the Rules and §7. The keys-changed bullet now counts the Rules' first-deposit deadline, which by the same Rules text also applies in the no-key branch, where it would collapse every deadline to the next hand-out (M1 below). |
| M6 floor lifetime / flag reuse / scope | **Fixed** | Hint printed, both referents stated in §5d, §6 and §7, and `create --kits-updated` scoped. Two small gaps (M3 below). |
| N1 floor decode vectors | **Fixed** | Two vectors, plus the statement that no floor flag exists outside the horizon field. |
| N2 "one of the predecessor's two stubs" | **Fixed, but the new mismatch clause leaves one outcome open** | See I1 below. |
| N3 "at least this card's horizon" | **Fixed** | §3 and §6. After a floor drop the sentence is again not literally true (M4 below). |

## Part 2: new findings in the changed text

### Important

#### I1. Under `--accept-stub-mismatch`, a choose rule whose kept plates all mismatch has no stated result, so ports can mint different cards

The r12 N2 fold added to the choose rule's second case (the predecessor
already carries an accepted stub): "A plate bearing none of these three
stubs is §2's stub mismatch: it never decides the choice, and `create`
refuses (P) unless given `--accept-stub-mismatch`." It does not say:

- whether a mismatched plate satisfies "an mk1 plate for **each** kept
  key", and
- what `create` writes when, with the override, **every** kept plate is
  mismatched (or every one that is not left out as bearing the new own
  stub).

"If there are none, it writes none" refers to "the other kept plates",
and mismatched plates are still kept plates, so the text reads both ways.

**Scenario.**
1. P1 → P2 (template change, accepted X = stub(P1)); P2's own stub is Y.
2. The owner changes the template again to P3 (own stub Z), keeping keys
   B and C. The plates for B and C in hand bear W: for instance, minted by
   an mk that has shipped md-codec's `stub-keyed-wallet-binding-at-mint`
   follow-up (§2, §9 Q19), or from a wrong md1 card.
3. The owner runs `create --supersedes P2 --keys B C
   --accept-stub-mismatch`. The ports now split:
   - Port A excludes both plates, finds "none", and writes **no**
     accepted stub.
   - Port B treats the plates as uninformative and falls back to the
     predecessor's own stub, as the first case and the waiver do, and
     writes **Y**.
   - Port C holds that a mismatched plate does not meet the per-key
     requirement, which the override does not waive, and refuses.
4. A and B mint different cards (different digests) from the same inputs,
   under a rule §3 Versioning freezes. A kit that also holds a B or C
   plate bearing Y (a duplicate minted after P2) seats it on Port B's
   card and sets it aside on Port A's.

**Fix.** Say it outright. The simplest rule: a mismatched plate satisfies
the per-key requirement only under `--accept-stub-mismatch`, never decides
the choice, and when no plate is left to decide, `create` writes none and
prints that plates bearing either of the predecessor's stubs will be set
aside. Add a vector: plates all bearing a third stub, with the override,
writing none; without it, refused.

### Minor

- **M1. The Rules' first-deposit deadline, now counted in the keys-changed
  branch, contradicts the no-key branch.** The r12 M5 fold says the new
  engraving goes in before the earliest of the per-field deadlines "and
  the Rules' first deposit to the successor, which in place is the next
  hand-out". The Rules paragraph says, for every successor, "replace the
  card in **every** kit before the first deposit to the successor", and
  only then "For a re-engraving in place in which no key changed ... it
  prints instead" the per-field deadlines. If the Rules' deadline applies
  in place, as the keys-changed bullet now says it does, then it applies
  to a horizon-raise-only or bundle-list-only re-engraving too, and the
  earliest deadline is always the next hand-out. The floor gate and the
  bundle-list deadline are then dead text. If it does not, the
  keys-changed sentence "for any key change on a card with a key check,
  that is the next hand-out" (repeated in §7) is the only reason the next
  hand-out applies, and on a card with **no** key check a keys-changed
  re-engraving with a horizon raise gets the floor deadline. Ports will
  print different deadlines. That is harmless for funds: without a key
  check, the old engraving still seats the new keys. **Fix:** in the
  Rules, scope "before the first deposit to the successor" to disjoint-
  chain successors and in-place rotations in which keys changed. In the
  keys-changed bullet, say the next hand-out applies to every such
  re-engraving (the key check sentence then explains why it matters most).
- **M2. The stub rule's examples are false for keyed cards, and keyed
  rotations now hit the plate requirement.** §2 and §3 list "a key moved
  to another path, a changed Fingerprints TLV" as cases whose own stub is
  unchanged. That holds only for a keyless card. A keyed card's stub is
  its `WalletPolicyId` (§2, §7 `upgrade`), which md-codec computes over
  origin paths, fingerprints and xpubs, so each of those changes its own
  stub. The operative rule is stub equality, so a port that computes the
  stub is right, but a port that follows the examples is not. Separately,
  every key rotation on a keyed card now changes the own stub and so
  enters the choose rule. When the predecessor carries an accepted stub,
  that rule requires an mk1 plate for each kept key. A keyed card needs
  no plates to recover, and `--no-mk1` exists only under
  `--single-owner`, so such an owner is refused until they mint plates
  from the predecessor's template card. That works, but nothing tells them.
  **Fix:** qualify the examples "on a keyless card", add a keyed vector (a
  Fingerprints change on a keyed card taking the choose rule), and make
  the refusal on a keyed card say "mint an mk1 plate for each kept key
  from the predecessor's template card (`mk encode --from-md1`)".
- **M3. `create --kits-updated` has no digest check and accepts a
  no-op.** §6 says that on `member` and `address` a value other than this
  card's digest is refused. §5d and §7 say `create` takes the
  predecessor's digest but do not say a wrong value is refused. One port
  refuses and another accepts, which is CLI behaviour only, not card
  bytes. The scope admits a raise when the predecessor has no floor, where
  the flag changes nothing (the raise writes the predecessor's horizon
  either way). **Fix:** "a value other than the predecessor's digest is
  refused, naming it". Either refuse the no-op case or say it is accepted
  and ignored.
- **M4. The floor-drop path the hint invites is described loosely.**
  - *Rationale.* After a drop (E1 horizon 10 → E2 horizon 25, floor 10 →
    E3 horizon 25, no floor), E1 can still be in every kit, marked "old
    key check", when E2 was a keys-changed raise and the sweep is
    pending. So §3's "every other engraving of its set id carries a
    horizon at least this card's" and §6's matching sentence are false
    for E3. The gate stays sound, because the owner has stated that
    every kit holds E2, and a kit holding **only** E1 is what the gate
    guards against. **Fix:** say "every kit holds an engraving whose
    horizon is at least this card's".
  - *Deadline.* The drop is a no-key re-engraving whose only changed field
    is the floor. It falls under "any other change", so E3 must reach
    every kit before the next hand-out, although E2 (same horizon) is not
    harmful. **Fix:** give the floor drop its own entry: no deadline, and
    E2 may be destroyed once E3 is in every kit.
  - *Destruction.* In the same step, "each old engraving is then
    destroyed" could be read to include E1, which must stay until its sweep
    ("with both digests" points at E2 only). **Fix:** "the predecessor
    engraving is then destroyed; an engraving marked 'old key check' stays
    until its sweep".

### Nit

- **N1.** The hint's command `mr create --supersedes <this card>
  --kits-updated <this card's digest>` leaves out arguments that `create`
  requires (template, `--keys`, the sibling question and so on). Say "the
  same `create` as this card, plus `--supersedes` and `--kits-updated`".
- **N2.** The r12 M4 warning fires only when the same-set-id card is
  passed with `--bundle-card`, which names *other* sets, so it will
  almost never fire. The effective guard is the sibling check (passing the
  10-year card as `--sibling` is a collision). The printout could say
  that instead.
- **N3.** `--drop-accepted-stub` on a predecessor that carries no accepted
  stub is not said to be refused. It is also unclear whether it combines
  with the "own stub changed" branch; there, the choose rule already
  decides and the drop only adds the refusal for plates bearing that stub.

## Verified, no finding

- **Stub-keyed copy on a keyless card.** md-codec's template id covers the
  use-site path decl, tree and overrides only, and it canonicalises
  placeholder indices. So a path move, a Fingerprints change, a table or
  delta change and even a pure placeholder permutation all keep the own
  stub. The copy is then always right: every kept plate bears the shared
  own stub or the accepted one, since any other plate was already set
  aside by the predecessor.
- **Revert under the waiver.** P1 → P2 (accepts stub(P1)) → P1 with
  `--no-mk1` and no plates writes stub(P2) ≠ own stub(P1), so the D rule
  holds.
- **Keyless ↔ keyed transitions.** Adding or removing the Pubkeys TLV
  changes the own stub (template id ↔ `WalletPolicyId` prefix). The first
  choose case writes the predecessor's own stub, which is the stub kept
  plates bear.
- **Waiver only without plates.** A partial plate set under `--no-mk1` is
  refused for want of plates, and removing the plates falls back to the
  waiver. The result is deterministic.
- **Bit packing.** md-codec's `BitWriter` packs MSB-first, so "P's are
  md-codec's" and the MSB-first rule agree. H in codex32 symbol order,
  each MSB-first, is unambiguous.
- **`--kits-updated` scope parse.** "In place and (floor or raise)" is
  disambiguated by the following clause ("a disjoint-chain successor ...
  never takes it").
- **Floor soundness under the create flag.** Lowering under
  `--beyond-horizon` with the flag writes no floor, and every kit then
  holds the predecessor, whose horizon is at least the new one. A raise
  with the flag writes the predecessor's horizon. Both are sound.
