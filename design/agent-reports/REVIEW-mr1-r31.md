# REVIEW mr1 r31 — C1 + I1 owner-ruling fold (764aba8)

Target: `design/SPEC_refugium_mr1.md` at 764aba8 ("Fold owner rulings C1 (extra mk1 plates) and I1 (migrate to same slot)").
Scope: the diff HEAD~1..HEAD and all text it touches; the fold agent's two flagged items.
Owner rulings C1 and I1 are fixed and not re-litigated.

Grading: Important = reachable by a user following printed instructions and causing lost funds, a re-issued stolen key, or failed recovery.

## Findings


### I-1 (Important) — §4 r18 M5 print, §7 `create`, §7a "Moving to a new set": old-set extra plates are told to be "replaced" and are covered by no keep rule

**Section:** §4 (r18 M5 bullet, "…and replace every extra plate"), §7 `create` print list (same string), §7a "Moving to a new set" steps (2) and (4).

**Defect.** An extra plate is by definition "not a kit plate" and "kept outside the kits" (§1a, §5c). "Moving to a new set" step (2) puts "the new card and its plates in every kit" and step (4) keeps "the old card and its plates in every kit … until `mr export` on the old card finds nothing". Neither step names extra plates, so neither covers them. Worse, the one print that does name them tells the creator to **replace** every extra plate, which reads as "swap the old ones for the new ones". The old set still holds funds after the new card is minted. Step (3) sweeps only once the new set is in every kit, and lock-up rows or long-sleep rows can stay in the old set for years. Old extra plates carry xpubs at the **old** origin paths, and a new extra plate is no substitute for one. The printed label ("extra plate, seat @j, seed <L>: keep away from seed <L>") names no set, so two generations of extras side by side cannot be told apart either.

**Failure scenario.** A creator-only 2-of-3 set S1 (`wsh(multi(2,@0,@1,@2))`, `creator:A,B,C`, the new C1 vector) holds a long-sleep UTXO at a lock-up row. The owner runs `create` for S2 on new rounds, and `create` prints "…and replace every extra plate". The owner engraves S2's three extras and destroys S1's. Two years later C's place burns, or C's passphrase is forgotten, before the S1 UTXO can be swept. A and B are present and satisfy the quorum, but C's xpub at S1's paths exists nowhere: not on a seed, not on an mk1 plate. `export` on S1 cannot derive any S1 member, so recovery fails and the funds are lost. This is exactly the loss C1 exists to prevent, reached by following the printed instruction.

**Fix.**
- Change the print to: "your kit gains no mk1 plate: engrave this card and put it in every kit before the first deposit; add this set's extra plates beside the old set's, and keep the old set's until `mr export` on the old card finds nothing".
- Print the "add" wording only when a `--sibling` or predecessor is given. On a first set, "replace" has nothing to refer to.
- Add "and its extra plates, at their places" to §7a "Moving to a new set" steps (2) and (4).
- Put the set id (or the card digest prefix) on each extra plate's printed label.

### M-1 (Minor): §7a "Migration, step by step" (2): under S′ = S, step (2) now meets refusals other than "open", and the steps handle only "open"

**Section:** §7a, migration step (2), read with §6's hand-out re-tests.

**Defect.** Step (2) runs `address --epoch E' --slot S` "with every receive guardrail on". It says what to do only when `address` refuses the member as **open**. Before the fold, every unmarked row went to slot 0, which never meets the row consents. Now every unmarked row goes to its own slot, where `address` may refuse for other reasons:
- A **lock-up** row needs `--lockup-slot` again at every hand-out (§6), and `--lockup-no-window` when the window is short.
- An unmarked row created with `--reorder-slot` is re-tested and refused without `--reorder-slot` (§6). This is §10's long-sleep positive-heir-shift row.

I1's own motivating case is a row that locks the hot path. When the hot path is slot 0's only lockless path, that row is by definition a lock-up row. So the ruling's main case always hits an unhandled refusal. A row that is both open and a lock-up (flagged item (a) below) may show the lock-up refusal first, depending on refusal order, and the user cannot tell that it is "open".

**Failure scenario.** The owner migrates a long-sleep row. Step (2) refuses with "needs `--reorder-slot`". The steps say "every receive guardrail on" and give only the "open" fallback. The owner either stalls while the relict's heir deadline approaches, or improvises a slot-0 destination, which undoes I1. No funds are lost, since the refusal names its flag.

**Fix.** In step (2):
- State that the destination repeats the row's own create-time consents (`--lockup-slot`, `--reorder-slot`) and never takes `--open-slot`, `--accept-clamped`, `--accept-deadline` or `--beyond-horizon`.
- On a `--lockup-no-window` refusal, rerun (1) with a longer lead.
- Only the open refusal sets S′ = 0.
- Pin that `address` reports the open verdict before (or alongside) the lock-up and reorder refusals.

### M-2 (Minor): §7a step (1) and "row that has ended": a `current` lead refusal is read as the row having ended

**Section:** §7a migration steps; §7 `current`.

**Defect.** The fold defines "a row that has ended" as "`current --slot S` refuses". But `current` refuses whenever **no valid member of the slot meets the lead L** ("this slot ends at <date>; move to a new set"). That is also true for a slot that still has receivable epochs, just not ones L away. An owner who asks for `--lead 10y` on a row whose last valid epoch is 6 years out is sent to "Moving to a new set", which means a new card, new plates in every kit, and weeks of work. A shorter lead into the same slot would do. Separately, an ended row that is also open never reaches the open-row → slot 0 branch, because (1) refuses first. The fold's choice ("new set, not slot 0") is a design call, but the trigger is wrong.

**Failure scenario.** A row with `shift:+2` ends earlier than slot 0. At a routine migration the owner uses the lead from the closing checklist, `current` refuses, and the owner starts a full new set because of one row. No funds are lost, but the cost is large and avoidable. If the new set is not ready before the relict deadline, the heir path opens on those coins.

**Fix.** Treat a row as ended only when `current --slot S --lead <--min-lead>` refuses, meaning no receivable epoch remains. Otherwise retry step (1) with the longest lead the slot allows, which `current` should print in its refusal. Also have `create`'s `--accept-set-end` print say "funds at this row then leave by a new set, §7a".

### M-3 (Minor): §7 `address --compromised`: the printed refusal still gives the pre-I1 reason

**Section:** §7 `mr address`, `--compromised` refusal string (around line 5016).

**Defect.** The printed reason is "…since its hot key is the thief's and any later move within it reaches slot 0". Under S′ = S that is false for every row that is not open. The fold rewrote §7a's two rationales but missed this user-facing string. A user who reads that migration keeps the slot, and sees a row with the hot path `off`, can conclude the refusal is stale and run `address` without `--compromised`. The flag is voluntary: `mr` keeps no state.

**Failure scenario.** A compromised owner-heir card has a row with hot `off`. The owner drops `--compromised` to receive there because "migration keeps the slot now". §7a's destination rule already explains why this is wrong (in owner-heir that row leaves only the heir's path). The false printed reason is what invites the mistake.

**Fix.** Reword the string to: "…since its hot key is the thief's: at slot 0 it spends at once, an open row's funds reach slot 0 by the next migration, and a row that only locks its path opens to it when the lock elapses; take the destination from a new set or another card (§7a)". Also give a hot-`off` row its own reason (for example "the card is retired: its funds leave only by §7a's recipe"), rather than the circular "forbidden because migration is forbidden" now at §7a's "No row of a compromised card is a destination".

### M-4 (Minor): flagged item (a): an open row that locks the hot path migrates onto slot 0, where the hot path spends

**Section:** §7a migration S′ rule; §6 own-wallet bullet; §9 Q22; §10 travel.

**Judgment.** This follows from the ruling ("only open rows go to slot 0") and is no regression: before the fold every unmarked row went there. The fold's §6, §9 Q22 and §10 wording correctly limits the "never migrates onto it" claim to rows that are **not** open. The residual exposure is real, though. The natural travel row switches the hot path `off`, because the device travels and may be seized, and shortens the heir's wait. That row is open. Its funds, deliberately kept away from X, become spendable by X alone at the next migration, and nothing tells the owner.

**Failure scenario.** Travel coins sit at a row with `hot off` and heir 30 days. The owner migrates by §7a: `address` at S refuses as open, and the funds go to slot 0 of E'. The hot device is stolen a month later, and the thief spends them at once. The loss needs a later theft, so this is Minor.

**Fix.** No change to the rule. When step (2) falls back to slot 0, have `address` (or the step text) print "this row locked or switched off <keys' path>; at slot 0 that path spends: keep these funds off slot 0 by moving them to a marked row or another card". Record this as a known consequence in Q22.

### M-5 (Minor): §5c extra plates / §6 "Unengraved sets": extra plates are never verified

**Section:** §5c extra plates; §6 "Unengraved sets"; §7 `verify`.

**Defect.** Minting ends with `mr verify --seeds … --keys <records or plates for every seat>`. For the creator, who holds every seed, the seats are covered by seeds and device records, so the extra plates, the only xpub copies C1 adds, are never read back. An extra plate that is mis-engraved, engraved from the wrong `mk encode` line, or filed under the wrong label is discovered only after an ms1 plate is lost, when nothing can re-mint it.

**Failure scenario.** Seat @2's extra plate was engraved from seat @1's `mk encode` line. Both labels read "extra plate". Years later ms1 C is lost, and `export --seeds A,B --keys <that plate>` cannot seat @2. Recovery fails. Reaching this requires an engraving mistake as well as the loss, so it is Minor.

**Fix.** Add to `create`'s closing checklist and §6 "Unengraved sets": "run `mr verify --keys <every extra plate>` (with `--seeds` for the other seeds) before storing them". `verify` then checks each extra plate's stub and seat.

### N-1 (Nit): flagged item (b): a keyed card mints extra plates it does not need

**Section:** §5c extra plates; §7 `upgrade` (a keyed md1 "needs no mk1 plates to recover").

**Judgment.** This is harmless. A keyed card already carries every xpub, so an extra plate adds no privacy exposure and no offline passphrase test that the card does not already give. It costs engraving and storage. Kit mk1 plates on a keyed card were already redundant before the fold, so this is not new in kind. Skipping extras when the card has a Pubkeys TLV would still depend only on card bytes and `--role`, so it keeps the scope decision's "plates depend on the inputs alone" property.

**Fix.** Either skip extras on a card with a Pubkeys TLV and print "this card carries every xpub: no extra plate", or state that they are minted anyway, for uniformity.

### N-2 (Nit): §5c placement: "a card with one seed" is not defined for a hot seat

A card whose seats are the hot child of A and A itself has one seed only if the child counts as its parent. The "differs" test says so, but the one-seed branch does not. A port that counts the child as a second seed finds no differing seat and has no rule. **Fix:** "one seed (the hot seat's counted as its parent's)".

### N-3 (Nit): §5c placement: "stored with seed <M>'s ms1 plate" when M is in two kits

In the `creator:A,B,H` + `heir:H` vector, seat @1's extra goes "with ms1 H", which exists in both Alice's and Bob's kit. **Fix:** "with the creator's copy of seed <M>'s ms1 plate".

### N-4 (Nit): §5c "Losing one participant's seed is survivable…" and the kit note say "that seat's"

One seed can fill several seats: the hot seat through its parent, or the `--same-seed` seats of `upgrade`. Losing it needs every such seat's extra plate. **Fix:** "every seat's xpub of that seed" in the survivability text. In the kit note: "give the extra plate of every seat that seed fills".

### N-5 (Nit): §3 "Why the horizon and the own-wallet field are outside the set id"

"…the own-wallet field only [changes] which §6 guardrails a row meets and where `current` and migration point." Under S′ = S the mark bit no longer changes where migration points. Only the open-consent bit does, indirectly, through the open test. **Fix:** "…where `current` points, and (by its consent bit) whether migration keeps the row".

### N-6 (Nit): §7 `upgrade` does not say it mints extra plates

`upgrade`'s roles and kits work "exactly as in `create`", which implies extras, but the C1 text says only "`create` mints". **Fix:** say "`create` and `upgrade`" in §5c and §9 Q26.

### N-7 (Nit): §2 "Records and extra plates" uses the term in a different sense

That heading and "When the heir holds extra plates, a plate whose stub does not match…" use "extra plates" to mean surplus or foreign plates. The fold now defines "extra plate" as a C1 plate. **Fix:** rename the §2 usage to "other plates" or "surplus plates".

## Items checked with no finding

- §1a kit rule and "Restored" line: consistent with §5c.
- The §4 r18 M5 premise ("only kit is the creator's" means the creator lists every seed): true under §5c's no-unlisted-seat refusal.
- Vectors: placements and counts check out for `creator:A,B,H` (@0→B, @1→H, @2→A; 2 kit + 3 extra), the creator-only 2-of-3 (@0→B, @1→C, @2→A; losing C's place leaves @2's extra at A's place, so `export --seeds A,B --keys <@2 extra>` recovers), and owner-heir `creator:A,H` (hot @0→H, @1→A).
- Marked row with consent bit keeps S′ = S: consistent with hand-out skipping the open test.
- §6 own-wallet bullet, §9 Q22, §10 travel: all correctly qualify "never onto slot 0" with "not open".
- Migrate-on-spend advice: consistent.
- The stress-2 and r26–r30 "stay held" lines are superseded by an explicit note.

## Tally

Critical: 0, Important: 1, Minor: 5, Nit: 7
