# REVIEW mr1 r17: re-review of the r16 fold (commit 9aa5934)

Status: complete. **0 Critical, 2 Important, 4 Minor, 3 Nit.**

Scope: `git show HEAD` (9aa5934, "Fold round-16 findings on the
retirement rule"), read against `REVIEW-mr1-r16.md`. Read in full: §5d
(both forms, stub rule, chains, the retirement rule steps 1-3, Rules and
both alternatives, r15 and r16 vectors, heir's scan, stale predecessor),
and every changed place that points to the rule: header changelog
(l. 179-199), §3 horizon raise (l. 762-771) and floor (l. 455-475), §6
floor gate and "unrecoverable until" (l. 2425-2550), §7 `create`
(l. 2640-2670), §7 `verify` (l. 2765-2790), §7 `export` (l. 2953-2960),
§7a (l. 3040-3050), §9 Q23. Also §5c's seeds-only recovery (l. 1520-1600),
which the new `verify --seeds` step relies on.

Severity bar: Important only when it can lose funds, open a path early,
make recovery fail, or make two implementations derive different card
bytes or addresses.

## Part 1: the r16 findings

| r16 | Verdict | Note |
|-----|---------|------|
| I1 plate check vs kept old plate | **Fixed** | New plates go "beside" the old, which stay marked "old key check"; `verify <new> --keys` runs over the unmarked plates and `verify <old> --keys` over the old key set until the sweep. The I2 vector now states both commands and that the all-plates run fails with "extra plate". §6 (l. 2546) and §7 `create` (l. 2649) say the same. Two gaps remain in the new text: a **removed** key's plate is not named as marked (M1), and the old-card check cannot pass after kept plates are re-minted (M2). |
| I2 hand-out ban vs migration deadline | **Fixed for the in-place case** | The migration exception is in step 1, §3 and §7a, and the hand-out trigger is narrowed to the own and predecessor sets. But the "no key changed" branch assumes the old engraving derives the same members, which is false for a disjoint-chain successor (I2 below). The narrowed hand-out trigger also leaves the deposit trigger inconsistent (M4). |
| I3 no seed check for seeds-only | **Fixed where a kit holds every seed** | Step 1 adds `verify <new> --seeds <every seed in the kit>`; with the old seed kept beside the new, §5c's k > n search still passes on exactly one match, so the extra seed is fine. But the check is scoped to "every kit that holds every seed", which may be no kit (I1 below). |
| M1 lowering destroys the longer engraving | **Fixed for one step** | The predecessor is kept, marked "longer horizon". The mark is not carried to the next re-engraving (M3), and it applies even when the lowering is combined with a harmful change (N2). |
| M2 §7 `create` stale criterion | **Fixed** | "whose keys equal this card's" at l. 2657. The header's r14 changelog line (l. 154) still says "not marked 'old key check'", but it is history. |
| M3 added keys | **Fixed** | "placed as §5c places plates for a new card". |
| N1 "before step 1 is due" | **Fixed** | "before step 1 ... can pass (no hand-out until then)". |
| N2 two "due now" rules | **Fixed** | One offline rule. |
| N3 step 1 always due now | **Fixed** | Stated after the trigger list. |

## Part 2: new findings in the changed text

### Important

#### I1. The new `verify --seeds` check runs only "in every kit that holds every seed", which can be no kit

Step 1's new bullet: "on a card with a key check, `mr verify <new card>
--seeds <every seed in the kit>` passes in every kit that holds every
seed (a seeds-only bundle, §5c, with or without mk1 plates)". §7 `create`
(l. 2652) and the Rules list (l. 1979) say "wherever a kit holds every
seed". §5c's `--single-owner` says only that **the heir** will hold
every seed; it does not put every seed in one kit, and the threshold
advice (each mk1 plate "with a different seed's ms1 plate") assumes the
seeds sit in different places. An owner who stores one seed plate per
location, each with a copy of the card, has no kit that holds every seed,
so under the literal text the new check runs nowhere. That is the exact
gap r16 I3 closed.

**Scenario.**
1. Single-owner 2-of-2 seeds-only bundle, `--no-mk1` implied, key check
   present. Kit 1 (home safe) holds the card and the A ms1 plate; kit 2
   (bank box) holds the card and the B ms1 plate. The heir is told to
   collect both.
2. The owner rotates B -> B' in place (E1 -> E2). A B' plate from an
   aborted attempt goes into kit 2, beside the old B plate.
3. `create` prints step 1. No kit holds every seed, so no `verify
   --seeds` is printed as applying; `verify --keys` does not apply (no
   mk1 plates). `verify --digest` passes in both kits. Step 1 "holds".
4. The owner sweeps E1 into E2 using B' from his device (the correct
   one) and later destroys E1 and the old B plate once `export` on E1
   finds nothing. He dies.
5. The heir brings kit 1 and kit 2 together: `export --seeds <A, stray
   B'>` finds no assignment matching E2's key check. Every funded member
   of E2 is lost.

**Fix.** Make the check a per-bundle duty, not a per-kit one: "on a card
with a key check whose heir recovers from seeds (§5c), `mr verify <new
card> --seeds <every seed>` passes with the seed plates **the kits will
hold**, brought together for the check (or, where each kit holds every
seed, in each kit)". Same wording in the Rules list and §7 `create`.
Add to the r16 I3 vector a variant with the two seeds in different kits.

#### I2. The migration exception's "no key changed" branch misroutes a disjoint-chain successor

Step 1's new paragraph: "When no key changed, its destination is handed
out as usual (the old engraving derives the same members, within its
horizon)." That parenthetical is true only for a re-engraving **in
place**. A disjoint-chain successor with no key change (a table, delta
or template change) has members on its own chains, which the
predecessor's engraving does not derive (§5d "Chains stay disjoint";
"a kit that holds only the predecessor learns of the successor only
through another card's bundle list"). "As usual" after a supersede means
from the successor: "from then on the owner hands out only from the
successor" (§5d, after the alternatives). §7a (l. 3046-3049) says instead
"its destination comes from the old engraving as usual", i.e. the
predecessor's set. The two texts give different destinations; one of
them strands the funds.

**Scenario.**
1. Set P (plate-based 2-of-3) has a funded relict member whose heir path
   opens in 3 weeks. The owner makes successor S on disjoint chains (a
   table change, same keys) with `create --supersedes`.
2. S is engraved and in kit 1; kit 2 is abroad with the heir, holding
   only P, reachable in two months. Step 1 does not hold.
3. The migration must proceed. Reading §5d ("no key changed ... handed
   out as usual") together with "hands out only from the successor", a
   port prints `mr address S` for the destination, and the owner
   migrates into S. (§6's gate does not fire: S has no floor.)
4. The owner dies before kit 2 is updated; kit 1 is lost in the same
   event. The heir holds kit 2 (P only). `export` on P finds nothing for
   the migrated coins, and nothing on P names S. Recovery fails.

**Fix.** Key the branch on whether the old engraving derives the
destination, not on whether keys changed: "Until step 1 holds, it
migrates **within the predecessor's set under the old engraving**
(`mr address <predecessor>`), which every kit still holds and finds;
those funds are swept later with the rest. Once step 1 holds, it
migrates into the successor as usual." This covers the in-place no-key
case (same members either way), the keys-changed case, and the
disjoint successor. Say the same in §3 l. 767 and §7a l. 3046, and add a
vector for the disjoint-successor case.

### Minor

- **M1. A removed key's plate is not named as marked, so `verify <new>
  --keys <unmarked plates>` fails with "extra plate".** Step 1 marks the
  old plate of a **changed** key and places plates for an **added** key.
  A disjoint-chain successor may also **remove** a key (a 2-of-3 on A, B,
  C to a 2-of-2 on A, B; `create` only refuses a predecessor sharing no
  key). C's plates are neither changed nor added, so under the bullet's
  wording they stay unmarked and the new-card check sees an extra plate;
  step 2's "each old key's plate stays, marked" can be read to cover C,
  but step 1 does not say so. An owner resolving the failure by removing
  C's plates before the sweep leaves P's unswept members underivable
  (every xpub is needed, §5c). Minor because step 2 already says to keep
  and mark "each old key's plate" and the failure is loud. **Fix:** in
  step 1, "the plates of every key of the old key set that the new card
  does not use (changed or removed) stay, marked 'old key check'".
- **M2. The old-card check cannot pass once a kept key's plate is
  re-minted, and has no end on a no-key change.** (a) On a disjoint
  successor whose own stub changed, the spec tells the owner to re-mint
  kept plates with the new stub (`--drop-accepted-stub`, and the
  `--accept-stub-mismatch` hint l. 1803-1806). A re-minted plate bears a
  stub the predecessor does not accept, so `verify <old card> --keys <the
  old key set's plates>` fails (§7 `verify`: "a plate matching neither
  stub fails"); if the old-stub plate is kept unmarked beside it, the
  new-card check fails instead (a stub-mismatched plate). Under
  `--accept-stub-mismatch` the old plates bear W and already fail the
  old card. So step 1, and the sweep that waits for it, cannot be met.
  (b) On a no-key change there is no old key set to sweep, so "until the
  old key set is swept" never ends, yet §7 `create` prints the old-card
  check "for every card with plates". Minor: the failure is loud, a
  stub mismatch has an override in every verb (§2), and §7a's migration
  still proceeds. **Fix:** "a plate of a kept key that the successor
  re-minted is kept in its old-stub form beside the new one, marked
  'old key check', until the sweep; the old-card check runs over those";
  and print the old-card check only when a key changed.
- **M3. The "longer horizon" mark is dropped at the next re-engraving.**
  Step 2 keeps only "the predecessor" after a lowering. On the next
  no-key re-engraving (E1 horizon 25, member funded at year 20; E2
  lowers to 15; E3 adds a bundle account), step 2 and §7 `create`
  destroy "every earlier engraving of the set id whose keys equal this
  card's", which now includes E1, whose "longer horizon" mark nothing
  honours. The heir's default scan of E3 stops near 15.5 years. Minor for
  the reason r16 M1 was: `--exhaustive` or `--horizon` finds the coins.
  **Fix:** "an engraving marked 'longer horizon' stays through later
  re-engravings until its condition is met", and have `create` print it
  whenever the predecessor carries a floor below, or a lowering history
  above, its horizon (or simply: keep any engraving whose horizon exceeds
  the new card's).
- **M4. The deposit trigger for bundle-listed siblings contradicts the
  narrowed hand-out trigger.** A hand-out from sibling B is now allowed
  before step 1, but a deposit to B is still a trigger; deposits follow
  hand-outs at a payer's choosing, so the owner cannot honour the second
  after doing the first. The deposit adds no risk either when B is
  named by both the old and new bundle lists (the old engraving already
  shows B to its heir). Minor: no loss, a rule that cannot be followed.
  **Fix:** make a deposit a trigger for the own and predecessor sets and
  for entries the new list **newly** names (r15 I4's case), not for
  entries both lists name.

### Nit

- **N1.** The r16 I2 vector says "deposits to all three wait for step 1"
  and then that the migration into B proceeds, which is a deposit to B.
  Add "(a §7a migration excepted)".
- **N2.** The no-key alternative keeps the predecessor "after a
  lowering" whatever else changed with it, although step 2 argues the
  old engraving is "harmful, not spare" after an own-wallet, stub,
  seat-map or bundle-list change. Say which wins when a lowering is
  combined with one of those (e.g. keep it, and print which of its
  fields are stale).
- **N3.** The r16 M1 vector says `create` "marks it 'longer horizon'";
  the tool cannot mark an engraving ("The tool cannot mark a card
  retired"). Say "prints to mark it".

## Verified, no finding

- **Extra seeds in `verify --seeds`.** With the old seed kept beside the
  new one, §5c's k > n search (labels into seeds) passes on exactly one
  match against the new key check, and fails "No match" with a stray new
  plate, so the r16 I3 vector is right as written for a kit that holds
  every seed.
- **Old-key-set migration.** A keys-changed migration under the old key
  set uses `mr address <old card>` with the old plates or seeds; every
  kit still holds both, and §5c's "exactly one match" for a seeds-only
  owner selects the old assignment against the old key check.
- **§3 raise and §6 gate.** The added "a §7a migration never waits"
  does not reach the floor gate in practice: the migration destination
  is a current epoch, inside e_hi(floor, tip - 180 d) for any floor of
  10 or more years.
- **§7 `create`, §6 and the Rules list** state the same step 1 as §5d
  (subject to I1's scope and M2).
- **No card-byte or address divergence** from the fold: it changes kit
  duties and printed steps only.

Totals: **0 Critical, 2 Important, 4 Minor, 3 Nit.**
