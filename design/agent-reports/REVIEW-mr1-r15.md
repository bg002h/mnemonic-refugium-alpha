# REVIEW mr1 r15: re-review of the r14 fold (commit 07fe192)

Status: complete. **0 Critical, 4 Important, 3 Minor, 3 Nit.**

Scope: `git show 07fe192` on `design/SPEC_refugium_mr1.md`, read in
context: §5d in full (both forms, the stub rule, "Chains stay disjoint",
the new **Retirement deadlines** table, the numbered Rules, the r14
vector, "A kit holding only a stale predecessor"), and every place that
now points to the table: §3 (horizon raise, l. 715-731), §6 (floor gate,
"a card with no floor is never gated"), §7 `create`, §9 Q21 and Q23. Also
checked for deadline mentions that do not point to the table: §3 floor
(l. 431), §6 "Beyond the floor's range" (l. 2272), §6 `upgrade` (l.
2368), §7 `export` coverage (l. 2786), §7a migration (hand-out = `mr
address` / `mr member`).

Severity bar: Important only when it can lose funds, open a path early,
make recovery fail, or make two implementations derive different card
bytes or addresses from the same inputs.

## Part 1: the r14 findings

| r14 | Verdict | Note |
|-----|---------|------|
| I1 keys-changed deadline masks the bundle-list deadline | **Not fixed: inverted** | The table gives the bundle-list change its own row, so it is no longer dropped. But "the earliest applicable deadline governs, and `create` prints it, naming the row that set it" asks the tool to order events it cannot order (a hand-out from this set vs. a deposit to another account), and the new vector pins the answer the wrong way round: it prints the bundle row "as the one that governs, **not** the key-change row's next hand-out". That is r14 I1 with the roles swapped (I1 below). |
| M1 plate-verify deadline unscoped | **Fixed** | Step 2 is due "before the table's deadline (for a floor drop, which has none, before the predecessor is destroyed)". One case left without any deadline: an in-place key change with no card byte change (I2 below). |
| M2 `--accept-stub` when no plate decides | **Fixed** | Refused, naming "no accepted stub"; vector added; §7 and Q21 match. |
| M3 floor-drop predecessor outlives the next re-engraving | **Fixed as asked, but the row's wording creates a gap** | Step 5 now destroys every earlier non-"old key check" engraving of the set id. The table row adds "in any case before the next re-engraving of this set id is made", while the new engraving has no deadline, so a kit can be left with no card of the set (I3 below). A key-change re-engraving after a floor drop still names neither E2's destruction nor its marking (M3 below). |
| N1 "whose horizon equals its own" | **Fixed** | "at least its own (equal, or greater after a lowering under `--beyond-horizon`)". |
| N2 no-op / wrong-digest `--kits-updated` | **Fixed** | Refused whenever it changes nothing (in place, predecessor floor, new horizon above it, else refused); wrong digest has no override; §5d, §6, §7 and Q23 agree. Checked against §3's floor-writing rule: a raise over a predecessor with no floor writes its horizon either way, and a lowering to or below the floor drops it either way, so both are true no-ops. |
| N3 `--accept-stub-mismatch` re-mint printout | **Fixed** | Printed in §5d and §7. |

## Part 2: table completeness and new findings in the changed text

### Important

#### I1. "The earliest applicable deadline" is not computable, and the vector picks the later one

The table's rows are **events**, not dates: "the next hand-out from this
set", "the first deposit to the successor", "the first deposit to any set
or account the list newly names". `create` cannot know which comes first
when two rows name different events. Only one ordering is provable: the
horizon-raise row (first hand-out beyond the floor's range) is never
earlier than "the next hand-out", because it is itself a hand-out from
this set. Yet the text says `create` prints **one** deadline, "naming the
row that set it" (§5d, repeated in §7 `create`), and the r14 vector fixes
the choice: an in-place key rotation plus `--bundle-account held:84:0`
prints the bundle row "as the one that governs, **not** the key-change
row's next hand-out"; the disjoint-chain variant prints the bundle row
over "first deposit to the successor" the same way.

**Scenario** (the r14 I1 harm, reversed).
1. Card with a key check, 2-of-3. The owner rotates seed C in place and,
   in the same `create --supersedes`, adds `--bundle-account held:84:0`
   for a hot wallet he plans to fund later.
2. Following the vector, `create` prints one deadline: "before the first
   deposit to held:84:0". The owner does not fund the hot wallet for
   months and leaves the new engraving undistributed.
3. Meanwhile he hands out from the rotated set (or sweeps the old key set
   into it with `mr address`, §7a), and funds arrive under the new keys.
   Every kit holds only the old engraving, marked "old key check".
4. He dies. `export --seeds` keeps only assignments whose key check
   matches (§5d), so the old engraving finds nothing under the new keys;
   with plates, a kit that got the new C′ plate but not the new card
   still fails the key check. The funds under the new keys are not found.

A second port, reading "earliest" as "whichever happens first", prints
both events; the two ports' printouts differ from the same inputs (CLI
only, so this alone would be Minor, but the printed deadline is what the
owner acts on).

**Fix.** Define the deadline as "before **whichever comes first** of"
every applicable row's event, and have `create --supersedes` print every
applicable event, dropping only a row provably implied by another (the
horizon-raise row whenever the key-change or next-hand-out row also
applies). Rewrite the r14 vector to expect "before the next hand-out
from this set or the first deposit to held:84:0, whichever comes first"
(disjoint variant: "the first deposit to the successor or to
held:84:0"). Change "naming the row that set it" in §5d and §7 to
"naming each row".

#### I2. An in-place key change with no card byte change has no row, so the new plates have no deadline

The table covers only supersedes that re-engrave, and the paragraph after
it says: "When keys changed in place on a card with no key check and no
other field changed, no card byte changes, nothing is re-engraved and no
row applies; the new plates still take the plate step below." Step 2 is
due "before the table's deadline", which here does not exist, and §7
`create` says "In every case it prints the deadline", which here it
cannot. Yet this is exactly the case where the **plates** are the only
thing that changed, and on a keyless plate-based card the heir derives
every address from the plates: a kit holding the old plate for the
rotated key derives the old key set's scripts only.

**Scenario.**
1. Keyless 2-of-3 plate-based card, no key check. Seed C is compromised;
   the owner rotates C → C′ in place (`create --supersedes`: no byte
   change, "no row applies", no deadline printed).
2. He mints the C′ ms1 and mk1 plates and puts them in kit A only, then
   hands out from the set and funds it under A, B, C′.
3. Kit B still holds the card, the A and B plates and the old C plate.
   `export --keys A B C` derives only the old scripts; without C′'s xpub
   the heir cannot even form the new scripts, let alone spend, although
   A's and B's seeds are in the kit. Kit B's recovery fails.

The same gap exists for the new plates on a card that **is** re-engraved:
every row speaks only of "the new engraving", never of the new mk1/ms1
plates for a changed key, although §5d prices the swap at "1 ms1 and 1
mk1 per kit".

**Fix.** Scope the table to every supersede that changes keys or card
bytes, and read its column as "the new engraving **and the new plates
for every changed key** are in every kit, and step 2 passes, before".
Add a row "Key change in place, no card byte change (keyless card, no
key check): the **next hand-out** from this set", or fold it into the
key-change row by dropping "same set id" wording that implies a
re-engraving. Delete "no row applies" and make §7's "in every case" true.
Add a vector: keyless 2-of-3, no key check, in-place rotation, prints
"new plates for C′ in every kit before the next hand-out".

#### I3. The floor-drop row orders the predecessor destroyed before the next re-engraving, while its successor has no deadline

The row reads: deadline **none**; the predecessor "is destroyed once the
new engraving is in every kit, and in any case before the next
re-engraving of this set id is made (r14 M3)". The two clauses conflict
whenever the new engraving is not yet in every kit when the owner wants
to re-engrave again, and the second is the one a port prints as a step
with a trigger ("before `create --supersedes` again, destroy <E2>"). It
also contradicts step 5 of that next re-engraving, which destroys earlier
engravings only "then", after the newer one is in every kit.

**Scenario.**
1. E2 (floor F, horizon H) is in kits A and B. The owner drops the floor
   with `--kits-updated`, making E3 (no floor). No deadline is printed;
   he places E3 in kit A only.
2. A year later he wants to rotate a key in place (E4). The E3 row told
   him E2 is destroyed "in any case before the next re-engraving", so he
   destroys E2 in kit B before running `create` for E4.
3. Kit B now holds no card of the set until E4 reaches it (deadline: the
   next hand-out). E3, the old-key card E4's sweep needs (step 4), was
   never in kit B. If he dies in that window, kit B recovers nothing of
   the set: neither the funds under the old keys (no card) nor, later,
   the unswept ones.

**Fix.** Give the floor-drop row a real deadline: "the new engraving is
in every kit **before the next re-engraving of this set id is made**;
the predecessor is destroyed only after that" (so "none" becomes a
deadline with no hand-out gate). Then step 5 (or step 4, see M3) of the
next re-engraving can name E2 as a fallback without conflict.

#### I4. The bundle-list row's deadline has already passed when the newly named account or set is funded

"The first deposit to any set or account the list newly names" reads as
a future event. The common way to meet that row is the opposite: the
owner adds an **existing** wallet to the list, a hot wallet already in
use (§10, `--bundle-account`, which has no card and is known to the heir
only through the list, §1a), or a sibling set already funded
(`--bundle-card`, which §5d's stale-predecessor paragraph tells owners
to keep current). Its first deposit lies in the past, so the deadline is
**now**, but `create` prints "before the first deposit to held:84:0",
which invites the owner to treat it as not yet due, and the table has no
way to say otherwise.

**Scenario.** The owner has funded a hot wallet `held:84:0` for a year.
He adds it with a bundle-list-only re-engraving in place. `create`
prints "before the first deposit to held:84:0"; he reads that as "before
I next fund it" and distributes the new engraving at his next kit visit,
months later. He dies in between. Every kit holds only the old
engraving, whose list does not name the account, and the heir never
looks for it. (The risk existed before the change, but the change was
made to close it, and the printed deadline keeps it open.)

**Fix.** Make the row read "the first deposit to any set or account the
list newly names, **or at once when it is already funded**", and have
`create` print "if <held:84:0> already holds funds: now". Add that case
to the r14 vector.

### Minor

- **M1. The table has no row for a horizon lowering in place.** A
  lowering under `--beyond-horizon` re-engraves (the horizon field
  changes, and the floor is dropped when at or below the new horizon),
  so it is a supersede that re-engraves, yet none of the six rows
  describes it: it is not a raise, and the floor-drop row requires the
  floor to be "the only changed field". The table says the deadline is
  "taken from this table and from nowhere else", so one port prints no
  deadline and another the next hand-out. No funds are at risk from the
  deadline itself (the predecessor is the longer engraving), hence
  Minor. **Fix:** add a row "Horizon lowering in place (under
  `--beyond-horizon`, with or without the floor dropped): the next
  hand-out from this set", or "none, as a floor drop", and say which.
- **M2. "Every other mention of a retirement deadline points here" is
  not yet true.** §7 `export` (l. 2786-2789) still says "§5d puts the one
  handed out from into every kit before any hand-out beyond the floor's
  range", the horizon row only, which is never the governing row when a
  key or bundle list also changed; and §7 `create` says "In every case it
  prints the deadline", false in the no-row case (I2). §6 `upgrade`'s
  "before the first deposit to any member other than (0, 0)" is a
  different retirement (md1 → mr1, no `--supersedes`) and is fine, but
  the table's sentence should then say "every other mention of a
  **supersede's** retirement deadline". **Fix:** point l. 2786 to the
  table ("by the deadline of §5d's table"), and scope the sentence.
- **M3. A key-change re-engraving after a floor drop never names E2.**
  After E2 → E3 (floor drop, no deadline), a key change in place E3 → E4
  takes step 4: "the predecessor" (E3) is marked "old key check" and
  kept until the sweep; the r14 M3 clause ("every earlier engraving of
  this set id not marked 'old key check'") is in step 5 only. E2, which
  has the same keys and key check as E3 and may be the only old-key card
  in a kit E3 never reached, is neither marked nor protected; a later
  no-key re-engraving E4 → E5 then destroys it under step 5 while the
  old key set is still unswept. If that kit held E2 and not E3, the
  old-key funds lose their only card in that kit. Mostly closed by I3's
  fix (E3 in every kit before E4); without it this would be Important.
  **Fix:** in step 4, "mark the predecessor, and every earlier
  engraving of this set id with the same key check, 'old key check'".

### Nit

- **N1.** "Only rows that apply count: a floor drop's 'none' never masks
  another row's deadline" is vacuous: the floor-drop row applies only
  when the floor is the only changed field, so it never combines with
  another row. Drop the parenthetical, or keep it only if I3's fix gives
  the row a real deadline.
- **N2.** Steps 4 and 5 are alternatives, not a sequence, but the
  numbered list reads as five consecutive steps, and step 5 still says
  "it prints **instead**". Say "4. (keys changed) … 5. (no key changed)
  …" or un-number them.
- **N3.** Step 3 "record its digest in every kit": "its" follows step 2's
  plates; say "the successor's digest".

## Verified, no finding

- **Hand-out covers the sweep.** §7a's migration gets its destination
  from `mr address` (step 2), a hand-out verb (§6), so for an in-place
  key change the "next hand-out" row does precede the sweep's deposit,
  and the key-change row's event equals "first deposit under the new
  keys". (Only the ordering against other rows' events is the problem,
  I1.)
- **Horizon-raise row vs. gate.** The row's event is exactly what
  `member`/`address` refuse until `--kits-updated <this card's digest>`
  (§3 l. 431, §6), so the one tool-enforced deadline matches its row.
- **Seat-map / key-check / own-wallet / accepted-stub rows.** None of
  these changes moves an address; the old engraving still finds every
  funded member, and the harms listed in the no-key bullet (stale label,
  withdrawn consent bit, stub set-aside) act at the owner's next hand-out
  or at plate seating, so "the next hand-out" is a sufficient deadline.
  Consent bits are read only by `member`/`address` (§6), which the owner
  runs on the new card.
- **Disjoint-chain row.** The successor's chains lie above every
  predecessor chain, so nothing can be deposited to it before a
  hand-out from it; "first deposit to the successor" is right, and §6's
  "never gated" for a successor with no floor holds.
- **Cross-listed supersede.** When set A goes to a disjoint successor A′,
  the bundle-list re-engraving of set B that names A′ gets the same
  event (first deposit to A′) as A′'s own row, so B's kits and A′'s agree.
- **`--kits-updated` no-op rule** matches §3's floor-writing rule in all
  four cases (raise with/without floor, lowering above/at-or-below the
  floor).
- **No card-byte divergence.** Nothing in the fold changes what bytes
  `create` writes; every finding above is about kit contents and
  printed steps.
