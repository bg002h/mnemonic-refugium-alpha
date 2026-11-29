# REVIEW mr1 r14: re-review of the r13 fold (commit 3c2eb26)

Status: complete. **0 Critical, 1 Important, 3 Minor, 3 Nit.**

Scope: `git show 3c2eb26` on `design/SPEC_refugium_mr1.md`, read in
context: §2 (mk1 binding, accepted stub, stub form), §3 (horizon floor,
successor fields), §5d (all of it, including the Rules), §6 (floor gate,
`--beyond-horizon` printout), §7 `create`, §9 Q21, Q23. md-codec facts
checked against `/home/claude/descriptor-mnemonic/crates/md-codec/src/identity.rs`:
`compute_wallet_policy_id` hashes the canonical tree plus, per `@N`, the
origin path, use-site path, a presence byte, the fingerprint and the
xpub, so a changed Fingerprints TLV, a moved key or a rotated key on a
keyed card changes its stub (as the fold says).

Severity bar: Important only when it can lose funds, open a path early,
make recovery fail, or make two implementations diverge.

## Part 1: the r13 findings

| r13 | Verdict | Note |
|-----|---------|------|
| I1 all kept plates mismatched under `--accept-stub-mismatch` | **Fixed** | §5d now says a mismatched plate meets the per-key requirement only under the override, never decides, and "no plate left to decide" writes none, with "never falls back to the predecessor's own stub". Mixed sets (one plate bearing Y, one bearing W) resolve to Y, so the result is deterministic. Vector added (P1 → P2 → P3, plates bearing W). One loose end with `--accept-stub` (M2 below). |
| M1 Rules' first-deposit deadline vs. the no-key branch | **Fixed in scope, but the fold added a false claim** | The Rules now scope the first-deposit deadline to disjoint-chain successors and keys-changed rotations in place. The keys-changed bullet, though, now says the per-field deadlines "are never earlier" than the next hand-out. That is false for a bundle-list change (I1 below). |
| M2 stub examples false for keyed cards | **Fixed** | Qualified "on a keyless card" in §2, §3 and §5d; the keyed statement matches md-codec's `WalletPolicyId` preimage; keyed vector added; refusal prints the `mk encode --from-md1` hint. Keyed rotations are never in place (a Pubkeys TLV names every key), so the §5d in-place text ("P and so the own stub are kept") stays true. |
| M3 `create --kits-updated` digest check and no-op | **Fixed** | Wrong digest refused, naming the predecessor's; a predecessor with no floor refuses the flag. The no-op is refused for a raise only (N2 below). |
| M4 floor-drop wording | **Fixed** | §3 and §6 say "every kit holds an engraving whose horizon is at least this card's"; floor drop alone sets no deadline; "the predecessor engraving is then destroyed" and the "old key check" exception are stated in §5d and the Rules. §6's "whose horizon equals its own" is slightly off (N1 below), and the optional destruction leaves a gap (M3 below). |
| N1 hint command | **Fixed** | "the same `mr create` as this card, plus ...". |
| N2 `--bundle-card` warning | **Fixed** | §6 names the sibling check as the guard. |
| N3 `--drop-accepted-stub` scope | **Fixed** | Refused without an accepted stub; combination with the choose rule stated. |

## Part 2: new findings in the changed text

### Important

#### I1. The keys-changed deadline now ignores a bundle-list change, so a newly listed account can be funded while every kit still hides it

The r13 M1 fold rewrote the keys-changed bullet (§5d): the new engraving
goes into every kit before the earliest deadline, "which for **every**
re-engraving in which keys changed is the Rules' first deposit to the
successor, in place the **next hand-out** (r13 M1); the per-field
deadlines of the next bullet are never earlier." The Rules repeat "the
earliest applicable deadline, which is the next hand-out" and §7
`create` says "the next hand-out, which any key change makes the
deadline". Before the fold the bullet took the earliest of the
per-field deadlines *and* the next hand-out.

"Never earlier" holds for the horizon raise (the first hand-out beyond
the floor's range is itself a hand-out from this set). It does not hold
for the bundle-list deadline, "the first deposit to any set or account
it newly names". That deposit goes to **another** set or to a cardless
account, and is not a hand-out from this set, so it can come first.

**Scenario.**
1. The owner rotates one seed in place (keys changed, card with a key
   check) and, in the same `create --supersedes`, adds
   `--bundle-account held:84:0` for a new hot wallet (§10: the hot wallet
   has no card, and the bundle list is how the heir learns of it, §1a).
2. `create` prints the deadline the text now gives: the next hand-out
   from this set. The owner plans no hand-out from the cold set for
   months, so the engraving is not yet distributed.
3. The owner funds the hot wallet the next day. Every kit still holds
   only the old engraving, whose bundle list does not name the account.
4. The owner dies. The heir runs `export` on the cards in the kit and is
   never told to check `held:84:0`. The hot wallet's funds are not
   recovered, the harm the no-key bullet itself names ("after a
   bundle-list change it hides a newly listed set or account from its
   heir").

A port that follows the text literally prints "next hand-out"; one that
still computes per-field deadlines prints the earlier bundle deadline.
The same gap exists for a disjoint-chain successor whose bundle list
names a new account: the Rules give only "before the first deposit to
the successor".

**Fix.** In the keys-changed bullet and the Rules, say the deadline is
the earliest of the next hand-out (in place) or the first deposit to the
successor (disjoint chains) **and**, for a bundle-list change, the first
deposit to any set or account it newly names. Drop "never earlier", or
limit it to the horizon deadline. Update §7 `create` to match. Add a
vector: an in-place key rotation with a new `--bundle-account`, printing
the bundle deadline.

### Minor

- **M1. The Rules' plate-verify deadline still reads "in place, before
  the next hand-out" for every in-place re-engraving.** The fold scoped
  the kit-replacement deadline (r13 M1) and gave a floor drop "no
  deadline" (r13 M4), but the preceding step, `mr verify <successor>
  --keys <every plate>` "before the first deposit to the successor (in
  place, before the next hand-out)", was left unscoped. For a floor drop
  it sets a deadline the bullet says does not exist. Harmless (the check
  is cheap, and for a stub drop the next hand-out is right), but a port
  printing the retirement steps will print both. **Fix:** "before the
  kit-replacement deadline below (for a floor drop, before the
  predecessor is destroyed)", or scope it as the replacement deadline is.
- **M2. `--accept-stub` has no stated outcome when no plate decides.**
  The value is "refused" only when "the plates contradict" it. Under
  `--accept-stub-mismatch` with every kept plate mismatched (the r13 I1
  case), or when every kept plate bears the new own stub, no plate
  contradicts `--accept-stub predecessor`, yet the result is no accepted
  stub, which contradicts the owner's stated expectation. One port
  accepts silently, another refuses. Card bytes do not diverge ("never
  falls back" pins none), so this is CLI behaviour only. **Fix:** "when
  no plate decides, `--accept-stub` is refused (P), naming the result
  (no accepted stub)".
- **M3. A floor drop's predecessor may outlive the next re-engraving.**
  After a floor drop the predecessor "may be destroyed once the new
  engraving is in every kit", with no deadline. At the next re-engraving
  in place (E3 → E4), "the predecessor engraving is then destroyed"
  names E3 only; E2, still in some kits, is neither the predecessor nor
  marked "old key check", so no step says to destroy it. If E4 withdraws
  a consent bit, drops the accepted stub or changes the seat map, E2
  keeps the stale value beside E4, exactly what the no-key bullet calls
  harmful. Not a funds issue (kits also hold E4, and the owner hands out
  from E4), hence Minor. **Fix:** "the predecessor is destroyed once the
  new engraving is in every kit, and in any case before the next
  re-engraving of this set id"; or have `create --supersedes` print, for
  a predecessor made by a floor drop, "destroy <E2 digest> too".

### Nit

- **N1.** §6: "a card whose floor was dropped ... was made only once
  every kit held its predecessor, whose horizon equals its own". Under
  `--beyond-horizon`, a lowering with `--kits-updated` also writes no
  floor, and there the predecessor's horizon is greater. Say "at least
  its own".
- **N2.** The no-op refusal covers only "a raise over a predecessor with
  no floor". A lowering whose new horizon is at or below the
  predecessor's floor drops the floor anyway (§5d keeps it "only while it
  is below the new horizon"), so the flag is a no-op there too and is
  accepted. Either refuse every no-op or say only the raise is refused.
  Separately, the wrong-digest refusal on `create` is marked (P) while
  §6's on `member`/`address` is not; a wrong digest has no override to
  name, so drop the (P) or say what overrides it.
- **N3.** Under `--accept-stub-mismatch`, the create printout warns that
  plates bearing the predecessor's stubs will be set aside, but not that
  the mismatched plates it accepted (bearing W) still fail the Rules'
  `mr verify <successor> --keys` step, which "must pass". The owner then
  has to re-mint those plates with the new own stub anyway; saying so at
  `create` avoids the surprise.

## Verified, no finding

- **Keyed stub against md-codec.** `compute_wallet_policy_id` hashes the
  canonical tree and per-`@N` records (origin path, use-site path,
  presence byte, fingerprint, xpub), so the keyed claims in §2, §3 and
  §5d hold; placeholder canonicalisation does not remove fingerprints or
  xpubs.
- **Keyed rotation never in place.** §5d's in-place definition excludes
  any Fingerprints or Pubkeys TLV naming a changed key, and a keyed card
  names every key, so the in-place text's "the own stub is kept" is not
  contradicted by the keyed examples.
- **Choose rule determinism after the fold.** Mixed plates (one bearing a
  predecessor stub, one mismatched, with the override) choose the
  predecessor stub; all mismatched or new-own write none; plates bearing
  both predecessor stubs are refused. `--drop-accepted-stub` in the
  changed-stub case only adds a refusal, since plates bearing the dropped
  stub are refused before they could decide.
- **Keyed vector.** P2 (own Y, accepted X) → P2′ with plates bearing X
  writes X; plates minted per the new hint (from P2's template card) bear
  Y and would write Y. Both are deterministic from the inputs.
- **`--kits-updated` scope.** "Rotation in place and the predecessor
  carries a floor" is now the whole condition; the raise-over-no-floor
  sentence is a restatement, consistent with it.
- **Floor gate soundness after a floor drop.** E3 (no floor) is made only
  on the owner's statement that every kit holds E2, whose horizon is at
  least E3's, so an ungated hand-out from E3 is within every kit's
  default scan.
