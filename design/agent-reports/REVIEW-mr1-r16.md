# REVIEW mr1 r16: re-review of the one-rule retirement fold (commit 8aca827)

Status: complete. **0 Critical, 3 Important, 3 Minor, 3 Nit.**

Scope: `git show HEAD~1 HEAD` (cb36ee3 persists r15; 8aca827 replaces
§5d's per-kind retirement deadline table with **the retirement rule**),
read against `REVIEW-mr1-r15.md`. Read in full: §5d (both forms, stub
rule, "Chains stay disjoint", the retirement rule, Rules, the r15
vectors, heir's scan, stale predecessor), and every place that points to
the rule: §3 (horizon raise, l. 745-752; floor, l. 441-460), §5d's
key-change and no-key bullets (l. 1672-1711), §6 (floor gate, "a card
with no floor is never gated", `upgrade`), §7 `create` (l. 2560-2590),
§7 `verify` (l. 2680), §7 `export` (l. 2868), §7a (migration), §9 Q21,
Q23. Also §4's seating rule (l. 886-915) and §5c's seeds-only recovery
(l. 1520-1585), which the rule's plate steps depend on.

Severity bar: Important only when it can lose funds, open a path early,
make recovery fail, or make two implementations derive different card
bytes or addresses from the same inputs.

## Part 1: the r15 findings

| r15 | Verdict | Note |
|-----|---------|------|
| I1 "earliest applicable" not computable | **Fixed** | No ordering remains: step 1 is due before the next deposit to or hand-out from any named set or account, and `create` marks "due now" every named set but a disjoint successor's own, so an in-place change (always funded) is due now. The I1 vector expects exactly that. |
| I2 key change with no byte change has no deadline | **Fixed in scope, but the plate step it adds cannot be met as written** | "A key change alone triggers it"; step 1 now names the new plates. But step 1's `verify --keys <every plate in the kit>` fails on the old key's plate that step 2 keeps, and "holds the new one in its place" reads as replacing it (I1 below). |
| I3 floor drop "in any case before the next re-engraving" | **Fixed** | The floor drop takes the rule (due now), the predecessor is destroyed only after step 1, and the E3 → E4 vector marks E3 and any E2 "old key check". |
| I4 already-funded newly listed account | **Fixed** | "at once if any of them is already funded", and `create` marks every named entry "due now" (it cannot see funds). |
| M1 horizon lowering has no row | **Fixed as asked** | It takes the rule. But the rule then destroys the predecessor, which after a lowering is the longer engraving (M1 below). |
| M2 stray deadline mentions | **Fixed** | §7 `export` and §5d's stale-predecessor paragraph point to the rule; §6 `upgrade` is scoped out as not a supersede. One stale criterion remains in §7 `create` (M2 below). |
| M3 E2 never named by a key-change re-engraving | **Fixed** | Step 2 keeps "every earlier engraving of the set id with the old keys", and each old key's plate, until its sweep. |
| N1 "none never masks" | **Fixed** | Gone with the table. |
| N2 steps 4/5 read as a sequence | **Fixed** | "Then exactly one of these two alternatives". |
| N3 "its digest" | **Fixed** | "record the successor's digest". |

## Part 2: new findings

### Important

#### I1. Step 1's plate check cannot pass while step 2 keeps the old key's plate, and "in its place" reads as discarding it

Rule step 1 requires, before the next hand-out and "at once" on a funded
set:
- "every kit that held a changed key's old ms1 or mk1 plate holds the
  new one **in its place**", and
- "`mr verify <new card> --keys <every plate in the kit>`, kept and new,
  passes in every kit".

Rule step 2 and the keys-changed alternative keep the old key's plate
"in every kit, marked, until the old key set is swept", and the
alternative itself says "while both plates are there the §4 rule sees an
**extra plate**". §4's seating rule fails when "every key is used once"
does not hold, naming "extra plate", and `verify --keys` "fails when ...
the rule fails" (§7). So with C and C′ both in the kit (same origin
path, both satisfy C's slot, four keys for three slots) step 1's check
**always fails**. The sweep "waits for step 1 too" (it takes its
destination from `mr address`, and the alternative says "sweep ... once
rule step 1 holds"). The I2 vector silently resolves this by running
`--keys <A, B, C′ plates>`, which is not "every plate in the kit".

A port or an owner meets this in one of two ways, and both are bad:

**Scenario A (the plate is discarded).**
1. Keyless 2-of-3 plate-based card, no key check. Kit 1 holds A ms1 and
   the A, B, C mk1 plates; kit 2 holds B ms1 and the same mk1 plates;
   kit 3 holds C ms1 and the same mk1 plates. Seed C is suspected
   compromised; the owner rotates C → C′ in place (no byte change).
2. He reads "holds the new one in its place" as a replacement (it is the
   only reading under which step 1's `verify --keys <every plate>` can
   pass), swaps the C mk1 for the C′ mk1 in every kit and the C ms1 for
   C′ ms1 in kit 3. `verify --keys` passes; step 1 holds.
3. Before he sweeps, he dies. Every UTXO under A, B, C is now
   underivable from every kit: an address needs every xpub of the
   script (§5c), and C's xpub is on no plate any more. Kit 1 + kit 2
   hold A and B seeds (a spending quorum), yet the heir cannot even
   find the funds. Recovery of the unswept old funds fails.

On a seeds-only `--no-mk1` bundle the same reading destroys the only
C ms1, and the old key check's search has no seed for label C.

**Scenario B (the plate is kept).** The owner keeps the C plates as
step 2 says. Step 1 never passes, so by the rule he may neither hand out
from the set nor sweep it; a strict port prints a step list with no
order that can be completed. An owner who then skips the check loses
exactly what it was added for (a C′ plate the new card sets aside, or a
mis-minted C′, r10 I2, r11 I3).

Two ports reading the same text print different step-1 commands (every
plate, or every plate except the marked ones), so the owner's printed
duty differs by implementation.

**Fix.** In step 1, replace "holds the new one in its place" with
"holds the new one **beside it** (the old one stays, marked, per step
2)", and run the check over the new key set only: "`mr verify <new
card> --keys <every plate in the kit not marked 'old key check'>`
passes; and, until the sweep, `mr verify <old card> --keys <the old key
set's plates>` passes too" (for a no-byte-change rotation, the same card
twice). Make §7 `create` (l. 2568-2570) and §7 `verify`'s "for a
successor, with every plate in the kit" (l. 2468) say the same, and keep
the I2 vector's `<A, B, C′ plates>` as the stated rule rather than an
exception.

#### I2. The hand-out ban has no precedence over a migration deadline, so it can hold a relict member past its opening

Step 1 forbids "the next ... hand-out from any set or account the new
card names or the old card named" until every kit holds the new
engraving and plates, and step 3 makes it due now for every in-place
change. "Named" includes every set in **either** card's bundle list. A
hand-out is `mr member` or `mr address`, and §7a's migration takes its
destination from `mr address` (step 2 of the migration) and must finish
"before its own earliest opening". The rule applies to every change,
including those where the old engraving finds every member the new one
does (a floor drop, a seat-map label, an accepted-stub copy, an
own-wallet mark), and says nothing about which duty wins when they
collide. Distributing to every kit can take weeks (§5d costs one card
per kit, and kits sit with heirs and in boxes).

**Scenario.**
1. The owner has sets A and B, each naming the other with
   `--bundle-card`. B has a funded relict member whose heir path opens
   in 3 weeks; he plans to migrate it next week.
2. He adds a hot wallet to A's bundle list (a bundle-list-only
   re-engraving in place). `create` prints the rule naming A, B and
   the hot wallet, all "due now": no hand-out from B until A's new
   engraving is in every kit.
3. One kit is abroad with an heir and cannot be reached for a month.
   Following the printed rule, he does not run `mr address` on B, so the
   migration does not happen, and B's relict path opens to the heir keys
   before he moves the coins: exactly what §7a's deadlines exist to
   prevent. (Breaking the rule instead is safe here, but nothing tells
   him so.)

**Fix.** Add to step 1: "A migration (§7a) that must happen before a
member's deadline always proceeds; the rule never delays it. When no
key changed, its destination is handed out as usual (the old engraving
derives the same members, within its horizon); when keys changed and
step 1 does not yet hold, it migrates under the old key set, which every
kit's engraving and plates still find, and is swept later with the
rest." Also consider narrowing the hand-out
trigger to the set being re-engraved and its predecessor (a hand-out
from a bundle-listed sibling moves nothing the new card changes), while
keeping deposits to every named entry as a trigger.

#### I3. Step 1 has no seed check for a seeds-only bundle, whose key check changes on every key change

The plate check in step 1 "applies to every card with plates (a
plate-based card, or a seeds-only bundle that keeps mk1 plates per
seat, §5c)". A seeds-only bundle made with `--no-mk1` (opt-in on a
threshold template, implied on one where every path needs every label,
§5c) has ms1 plates only, which `verify --keys` does not take (it takes
mk1 plates or records, §7). So after a key change, nothing in the rule
checks the new ms1 plate against the new card's key check, although §6
makes `mr verify --seeds <every seed>` part of minting that very card
("unrecoverable until ... `--seeds <every seed>`"), and §5c's heir finds
the funds only through that key check ("the key check hashes every
key, so this card must be re-engraved, in every kit, whenever any seed
changes").

**Scenario.**
1. Single-owner 2-of-2 seeds-only bundle, `--no-mk1` implied, key check
   present; every kit holds the card and both ms1 plates.
2. The owner rotates B → B′ in place (`create --supersedes`, the key
   check changes, E1 → E2). He generates B′ twice (the first attempt
   was aborted) and one kit receives a plate from the discarded
   attempt. Step 1 as printed: E2 engraved and `verify --digest` passed
   in every kit, the "new" B′ plate in every kit; no `verify --keys`,
   since the card keeps no plates.
3. He hands out and funds under A, B′. In the kit holding the stray
   plate, `export --seeds` finds no assignment matching E2's key check
   ("No match"), so that kit's heir cannot find or spend the new funds,
   and, the template needing every label, no other plate helps.

The same gap covers a key **added** by a disjoint-chain successor on
such a bundle (M3 below): no step names its plate or checks it.

**Fix.** Add a third check to step 1: "on a card with a key check, `mr
verify <new card> --seeds <every seed in the kit>` passes in every kit
that holds every seed (a seeds-only bundle, §5c)", and make §7
`create`'s printed steps and the I2 vector's seeds-only variant say so.
Add a vector: 2-of-2 seeds-only bundle, B → B′, one kit given a wrong
B′ plate, `verify --seeds` fails there.

### Minor

- **M1. A horizon lowering destroys the longer engraving.** The rule
  now covers "the horizon, raised or lowered", and step 2 destroys
  "every other older engraving of the set id" once step 1 holds. After
  a lowering (under `--beyond-horizon`, which exists "since funds may
  already lie beyond the new one"), the predecessor is the **longer**
  engraving, the one whose default scan finds those funds, and it is
  not harmful when the horizon is the only change (r14's table said so
  for the floor drop). Scenario: E1 horizon 25, a member funded at year
  20; E2 lowers to 15; E1 is destroyed per step 2; the heir's default
  scan of E2 stops near year 15.5 and reports nothing, and only
  `--exhaustive` or `--horizon` finds the coins. Minor because the owner
  passed an override whose text names this risk and §7's "nothing found"
  causes point the heir to a wider scan. **Fix:** in step 2, "after a
  lowering whose only other changes are none, the predecessor is kept,
  marked 'longer horizon', and `create` prints so", or have
  `--beyond-horizon` on `create` print "the older engraving is the only
  one whose default scan reaches <old horizon>: keep it".
- **M2. §7 `create` still states the old destruction criterion.** L.
  2571-2573: "the old one, and every earlier engraving of the set id
  **not marked 'old key check'**, is destroyed". §5d now says "every
  earlier engraving ... **whose keys equal this card's**" (no-key
  alternative) and "an engraving whose keys differ stays" (step 2). They
  differ on an older engraving with the old keys that was never marked
  (the E2 of r15 I3 in a kit the E3 → E4 marking step missed): §7 has it
  destroyed, §5d kept until its sweep; a port printing §7's text tells
  the owner to destroy an unswept card. Minor because §5d's I3 vector
  tells the owner to mark it at E3 → E4. **Fix:** use §5d's wording in
  §7 `create`.
- **M3. Step 1 names plates only for a "changed" key.** "Every kit that
  held a changed key's old ms1 or mk1 plate holds the new one" gives no
  instruction for a key a disjoint-chain successor **adds** (a template
  change from 2-of-3 to 3-of-4): no kit held an old plate for D, so the
  bullet asks for no D plate anywhere. On a keyless plate-based card
  step 1's `verify --keys` fails with "missing plate", so the owner finds
  out; on a seeds-only `--no-mk1` bundle nothing does (I3). **Fix:**
  "the new plates for each changed or added key, placed as §5c places
  plates for a new card".

### Nit

- **N1.** §5d l. 1785: "re-mint them ... before step 1 of the retirement
  rule is due". For every in-place change step 1 is due at once, so
  "before it is due" cannot be met; say "before step 1 can pass (no
  hand-out until then)".
- **N2.** Step 3 says `create` "marks 'due now' each one that is already
  funded", then that it marks "every one that may hold funds: all of
  them except the successor's own set on disjoint chains". Only the
  second is computable offline and it is the one both ports must print;
  drop the first sentence's "that is already funded" so there is one
  rule for the mark.
- **N3.** Given step 3, step 1 is due now in **every** case (an in-place
  change's own set is marked, and a disjoint successor's predecessor
  set is marked). "Before the next deposit or hand-out" is then only the
  practical hard stop while "now" is being carried out. Saying so in one
  sentence would stop a reader hunting for a case where it is later.

## Verified, no finding

- **Every r15 scenario now resolves to "due now"** under step 3: I1
  (in-place rotation plus a new bundle account), I2 (no byte change;
  subject to I1 above for the plate check), I3 (floor drop, then E3 →
  E4 with E2 and E3 both kept), I4 (already-funded listed account).
- **Disjoint successor.** Its own set is the only unmarked entry; the
  sweep into it and any deposit to it wait for step 1, and §6's "a card
  with no floor is never gated ... before any deposit to it" matches.
- **Horizon raise and floor gate.** §3 l. 745-752 and §6 describe the
  `--kits-updated` gate as a tool-enforced reminder of step 1, as step 3
  says; the floor-drop precondition (every kit holds the predecessor)
  still makes "a card with no floor is never gated" true.
- **Old-key engravings.** Step 2 keeps every engraving whose keys differ
  (not only the predecessor), with its plates, until `export` on it
  finds nothing, each checked separately, so an older shorter-horizon
  old-key engraving cannot outlive or mask a longer one wrongly.
- **Revert of keys** (C → C′ → C): the E1 engraving becomes "keys equal"
  again and is destroyed after step 1; E3 derives the same members and
  key check, so nothing is lost.
- **Keyless, no key check, no byte change**: one engraving serves both
  key sets; with both plate groups kept, `--try-seatings` finds both
  (§4), so "destroy older engravings with equal keys" cannot drop old
  funds there.
- **§6 `upgrade`** is correctly scoped out (md1 funds sit at (0, 0),
  which the `mr1` card also derives).
- **No card-byte or address divergence.** The fold changes only kit
  duties and printed steps; nothing `create` writes or any verb derives
  changed.
