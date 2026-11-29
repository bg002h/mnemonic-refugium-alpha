# REVIEW mr1 r32 — r31 fold (58a5b34)

Target: `design/SPEC_refugium_mr1.md` at 58a5b34 ("Fold r31 findings (keep old extra plates, migration consents)").
Scope: verification of every r31 finding; the diff HEAD~1..HEAD and all text it touches.
Owner rulings C1, I1 and the rest of §9 are fixed and not re-litigated.

Grading: Important = reachable by a user following printed instructions and causing lost funds, a re-issued stolen key, or failed recovery.

## Part 1 — r31 findings: fixed?

The left column holds r31 ids. Each "See" points to an r32 finding in Part 2.

| r31 | Fixed? | Notes |
|---|---|---|
| I-1 | Yes in text; the print only partly | "replace" is gone. §4 "Order of a move", §7a "Moving to a new set" (2) and (4), §5c and §9 Q26 keep the old extras. Labels carry the set id. The printed "keep the old set's" line is gated on `--sibling` plus a creator-only set, and a normal move never has that combination. See M-1, N-4 and N-5. |
| M-1 | Yes, with gaps | The consents list, the open-refusal-first rule and "only the open refusal sends a row to slot 0" are all present. The list omits `--lockup-no-window`, and the "longer lead" rerun can loop forever. See M-2. |
| M-2 | Yes | `current` prints its two causes apart. "Ended" means a refusal at `--lead <--min-lead>`. `--accept-set-end` prints the new wording. See N-3 for the `--min-lead` wording. |
| M-3 | Partly | The post-I1 reasons are in place and hot-`off` rows have their own text. The reasons still leave out a row that keeps X's path unlocked. See M-3. |
| M-4 | Yes, with a gap | The warning is printed and recorded in Q22. The advice "a marked row" has no qualifier. See M-4. |
| M-5 | Text added; the check does not work | The printed recipe cannot catch the r31 failure scenario (a plate engraved from the wrong seat's line). See M-5. |
| N-1 | Decision taken; a defect was introduced | Skipping is keyed on "a Pubkeys TLV", which md-codec allows to be partial. See I-1. |
| N-2 | Yes | |
| N-3 | Yes | |
| N-4 | Yes, with a nit | See N-2. |
| N-5 | Yes | |
| N-6 | Yes in §5c and §9 Q26 | §1a still says "`create` also mints". See N-1. |
| N-7 | Yes | Every remaining use of "surplus plate" (§2, §4, §7 `export`) means a foreign or duplicate plate. |

Can create or upgrade actually produce a keyed card? `create` cannot: its synopsis (§7) has no input that writes a Pubkeys TLV, and §4 says `create` issues every key at the path convention from records, plates or seeds. Only `upgrade` of an md1 whose Pubkeys TLV is non-empty yields one ("embeds it keyed"). So §5c's "the command that mints it", §7 `upgrade` and §9 Q26 agree on *which command* can produce one. What they get wrong is what "keyed" means (I-1).

## Part 2 — Findings

### I-1 (Important): §5c "A keyed card", §7 `upgrade`, §9 Q26: extra plates are skipped on any Pubkeys TLV, but md1's Pubkeys TLV may be partial

**Section:** §5c, the new "A keyed card (xpubs in a Pubkeys TLV, §7 `upgrade`) mints no extra plate … prints 'this card carries every xpub: no extra plate'". Also §7 `upgrade` ("needs no mk1 plates to recover, mints no extra plate"), §5c survivability ("…or on a keyed card"), and §9 Q26 ("except on a keyed card, which carries every xpub").

**Defect.** md1's Pubkeys TLV is a **sparse** per-`@N` list. md-codec's wallet-policy predicate is "Pubkeys present and non-empty" (`encode.rs` `is_wallet_policy`). md-codec's own `design/SPEC_v0_13_wallet_policy.md` has an "Edge case — partial keys", and its test suite round-trips and derives such cards (`tlv.rs` `pubkeys_round_trip` with `[(0, A), (2, B)]` over three placeholders; `derive.rs` `derive_address_missing_pubkey_for_partial_keys`; `canonicalize.rs` `expand_fingerprints_and_pubkeys` with only `@2` keyed). §3's closed tag set admits 0x02 with no completeness rule, and `upgrade` refuses nothing on this ground. The fold keys the skip on the TLV being *present* ("xpubs in a Pubkeys TLV"), but its rationale is "the card already carries every seat's xpub". The rationale is true only when every placeholder has an entry.

**Failure scenario.** An owner has a 2-of-3 md1 `wsh(multi(2,@0,@1,@2))`, keyed for `@0` only. That is a normal md1 shape when one xpub was known at mint and the others were to be supplied on restore. The owner runs `mr upgrade … --role alice=creator:A,B,C`. The creator lists every seed, so the kit rule mints no mk1 plate. The card has a Pubkeys TLV, so `upgrade` mints no extra plate and prints "this card carries every xpub: no extra plate". The xpubs of `@1` and `@2` now exist only as their seeds. Seed C's place burns. A and B still hold the quorum, but `@2`'s xpub is on no plate and no card, so `export --seeds A,B` derives no member and recovery fails. This is the exact loss that C1 exists to prevent, and it is reached through a printed statement that is false.

**Fix.** Skip extras only when the Pubkeys TLV has an entry for **every** stored placeholder, a test on card bytes alone. Otherwise mint an extra plate for each seat the TLV does not key; minting one for every seat is also acceptable. Print "this card carries every xpub: no extra plate" only in the complete case. Apply the same "every placeholder" qualifier to `upgrade`'s "needs no mk1 plates to recover", to §5c's "or on a keyed card", and to Q26. Add a test vector: an `upgrade` of a partially keyed md1 with a creator listing every seed mints extras for the unkeyed seats. (Alternatively, `upgrade` could refuse a partially keyed md1, but that changes the upgrade scope, which is the owner's call.)

### M-1 (Minor): §4 r18 M5 print, §7 `create`: "keep the old set's extra plates" is printed only with a `--sibling`, which a normal move does not pass, and the §7 order-of-a-move print never names extra plates

**Section:** §4 "New origin paths mean new mk1 plates" (the `--sibling` clause); §7 `create` print list ("with, when given a `--sibling`, '; add this set's extra plates beside the old set's…'"); §7 `create`'s order-of-a-move print ("engrave, then every kit with `verify --digest` and `verify --keys`, then the sweep, then keep the old card marked") and the hot-child-history variant ("…then sweep").

**Defect.** A move is always on **new rounds** (§4, §7a "Moving to a new set" (1)). The sibling question asks only for cards "**on these origin paths**", meaning, under the path convention, "every card with a seat of the same number at the same round" (§7). So the predecessor of a move is never a required `--sibling`, and `--no-other-cards-on-these-paths` is a truthful answer. The old card arrives as `--sibling` only in two cases. The first is as hot-child history, when the new card has `--hot-child`, and that print ("…then sweep") names neither step (4) nor extras. The second is by the user's own choice. In the plain creator-only case r31 I-1 targeted (`wsh(multi(2,@0,@1,@2))`, `creator:A,B,C`, no hot child), `create` for S2 prints "your kit gains no mk1 plate: engrave this card and put it in every kit before the first deposit" and three new extra-plate lines naming the same ms1 places where S1's extras lie, and **nothing** about S1's extras. The same holds when the old set had extras and the new set is not creator-only (the r18 M5 line is keyed on the *new* set's shape). The keep rule survives only in spec prose (§4, §7a), which `current`'s "move to a new set … §4" points to but no command prints.

The fold did remove the harmful "replace" instruction, so following the printed output no longer destroys anything. What remains is an omission. A creator who meets S1's extra plate beside S2's new one, with nothing printed about S1's, may well treat S1's as superseded. S1's lock-up or long-sleep funds then depend on S1's extras for years (r31 I-1's scenario).

**Failure scenario.** This is r31 I-1's scenario with `--no-other-cards-on-these-paths` in place of `--sibling`. S1's extras are discarded as stale, C's place burns before S1's long-sleep UTXO is swept, and `export` on S1 cannot seat `@2`.

**Fix.** Key the printed line on inputs `mr` actually receives for a move. Either:
- (a) have every `create` or `upgrade` whose creator lists every seed print unconditionally "if this set replaces another, keep that set's extra plates at their places until `mr export` on the old card finds nothing (§4)"; or
- (b) add an optional `--replaces <old mr1>` that prints the full order of a move, including extras.

Also add "and its extra plates" to §7's printed order-of-a-move summary and to the hot-child-history variant, which currently omits step (4) entirely ("…then sweep").

### M-2 (Minor): §7a step (2) and §7 `address`: the "rerun (1) with a longer lead" loop has no exit, and `--lockup-no-window` is missing from the consents a destination repeats

**Section:** §7a "Migration, step by step" (2): "The destination repeats the row's own create-time consents … `--lockup-slot` for a lock-up row and `--reorder-slot` … When `address` refuses for a short lock-up window (`--lockup-no-window`), rerun (1) with a longer lead … every other refusal keeps S' = S"; §6 lock-up window test.

**Defect.** The window test compares the earliest-opening path with every other path locked at slot 0, for a deposit at the tip. Two of its inputs do not depend on the lead:
- When the paths involved are **relative** (the owner path's `older(v)` against another path's `older(w)` at slot 0, for example a lock-up row on a template whose heir path is relative), the window is w − v. No lead changes it. Such a row fails the test at `create` too, so it was **created with `--lockup-no-window`**. That is a create-time consent the row needs at every hand-out (§6: hand-out re-tests and "refuse unless given `--lockup-no-window`"), yet the fold's list of consents to repeat omits it.
- When the lead is already capped, a longer one does not exist. That happens after a lead refusal (step (1) already reran at the longest lead `current` prints) or at e_hi ("the most the heir's default scan covers").

In both cases step (2) sends the owner back to (1) indefinitely. The row is not "ended" by the new definition, because `current` at `--min-lead` answers. `--lockup-no-window` is neither listed nor forbidden, and "every other refusal keeps S' = S" rules out slot 0.

**Failure scenario.** The owner migrates a lock-up row made with `--lockup-slot --lockup-no-window`. The window refusal repeats at every lead the owner tries. With the relict's heir deadline approaching, the owner either stalls, and the heir path opens on the relict, or improvises with slot 0, which undoes I1 for a row that locks the hot path. No funds reach a stranger, and the refusal names the flag, so this is Minor.

**Fix.** Add `--lockup-no-window` to the repeated consents "for a row created with it". Limit the "longer lead" rerun to rows created **without** `--lockup-no-window`, and to leads below the longest one `current` offers. When no longer lead exists, pass `--lockup-no-window` and read the printed opening dates. Have `create` put in the creator's kit notes, per row, the hand-out consents that row needs (`--lockup-slot`, `--lockup-no-window`, `--reorder-slot`), since the card records none of them except the mark.

### M-3 (Minor): §7 `address --compromised` and §7a "No row of a compromised card is a destination": the rewritten reasons leave out rows that keep X's path as slot 0 has it, and the hot-`off` rationale is false for that row

**Section:** §7 `mr address` `--compromised` refusal text ("at slot 0 it spends at once, an open row's funds reach slot 0 by the next migration, and a row that only locks its path opens to it when the lock elapses"); §7a "Hot device lost or stolen" (the matching sentence, and "the card is **retired**, every seat X fills keeps X at every epoch and row"); §7a "Never on a compromised card".

**Defect.** The r31 M-3 fix replaced one incomplete reason with three, and the three still do not cover every row. They are "at slot 0", "an open row" and "a row that only locks its path". Any row other than slot 0 that is not open and leaves the hot path **unlocked** gets no reason, and at such a row X spends at once. Examples are a long-sleep row with a positive heir shift or to-deadline (§10), a pruning row that turns only the heir branch `off`, and a scale row that lengthens only the heir's wait. The second reason also assumes a migration that §7a forbids on a compromised card ("the card's own migration does not apply"). Separately, the hot-`off` rationale says "every seat X fills keeps X at every epoch and row", which is literally false for the very row it explains, since that row drops X. It also does not say which of the two refusal texts prints at a hot-`off` row. The refusal itself is unconditional, so the harm needs a user who drops the voluntary flag. But r31 M-3's premise was that a stated reason which does not fit the user's row invites exactly that, and this text recreates it for another class of row.

**Failure scenario.** A compromised card has a long-sleep row `keep shift:+2` (the hot path unchanged, the heir two epochs later). The owner reads the three printed reasons. The row is not slot 0, `address` without `--open-slot` does not call it open, and it locks nothing. The owner concludes the refusal does not apply there and runs `address` without `--compromised` to park funds for the long sleep. The thief, who holds X, spends them at once.

**Fix.** Lead with the reason that covers every row: "its hot key is the thief's at every epoch and row that keeps the hot path: where that path is unlocked (slot 0 and every row that keeps it so) X spends at once, and where a row locks it X spends when the lock elapses". Drop the migration clause, or reword it as "and this card is never migrated". For a hot-`off` row, print **only** the retired text, and replace "every seat X fills keeps X at every epoch and row" with "the card is retired: its xpubs are the thief's, and the recipe moves every fund off it". Key the "only the heir's path" addendum on the row's remaining paths (no owner cold key on any of them), not on the name `owner-heir`, which a card does not carry.

### M-4 (Minor): §7 `address` open-refusal warning, §7a step (2), §9 Q22: "move them to a marked row" does not say the row must keep that path locked or off

**Section:** the new `address` line "keep these funds off slot 0 by moving them to a marked row or another card"; §7a step (2) (same words); §9 Q22 ("§7a says to move such funds to a marked row or another card instead").

**Defect.** The purpose of the warning is to keep an open row's funds away from the path the row locked or switched off (the hot path, typically). "A marked row" is not such a place in general. The owner's own spending wallet is typically a marked row with its consent bit, and it keeps the hot path unlocked, often with shorter waits than slot 0. Funds moved there on this advice are as exposed to X as at slot 0. "Another card" has the same problem when it seats the same hot child (`--hot-on`) at an unlocked hot path. The advice also omits the steps for such a move: `current --slot <that row>` and `address` at that row with that row's consents.

**Failure scenario.** Travel coins sit at an open row with hot `off`. At migration, `address` warns and suggests "a marked row". The owner's only marked row is the phone wallet at slot 3, which keeps the hot path, and the owner moves the coins there. The hot device is later stolen, and the thief spends them at once. This needs a later theft, so it is Minor.

**Fix.** Word the advice as: "…by moving them to a row that is not open and keeps <keys>' path locked or `off` (a marked row qualifies only if it does), or to a card on which <keys> fills no seat; take that row's epoch from `mr current --slot <it>`". When the card has such a row, have `address` list it.

### M-5 (Minor): §5c, §6 "Unengraved sets", §7 `create`: the new extra-plate read-back cannot catch the failure it was added for

**Section:** §5c ("Minting reads every extra plate back … `mr verify --keys <every extra plate>` (with `--seeds` for the other seeds) … `verify` checks each one's stub and seat"); §6 "Unengraved sets"; §7 `create` closing checklist; §7 `verify`.

**Defect.** `verify` seats mk1 plates by §4's seating rule, by origin fingerprint and path. It takes no claimed seat, so it cannot compare a plate against its **label**. r31 M-5's failure is a plate engraved from the wrong seat's `mk encode` line, for example the plate labelled `@2` actually holding `@1`'s xpub. `verify` then seats that plate at `@1`. Whether the run fails depends on what "(with `--seeds` for the other seeds)" means, and for a single run over *every* extra plate at once, "the other seeds" is undefined. The natural reading is the creator's seeds, all of them. Then seat `@2` is filled and confirmed by seed C, the duplicate `@1` plate matches seed B's derivation, and `verify` **passes**. "Checks each one's stub and seat" promises a seat check that the verb has no input for. So the minting step reports success on exactly the defect it was added to find.

**Failure scenario.** This is r31 M-5's scenario. The creator runs the printed `mr verify --keys <3 extra plates> --seeds A,B,C`, which passes. Years later ms1 C is lost, and `export --seeds A,B --keys <plate labelled @2>` cannot seat `@2`. Recovery fails. It needs a mis-engraving as well as the loss, so it is Minor.

**Fix.** Make the check a rehearsal of the recovery each extra plate exists for. **Per seed L**: `mr verify --seeds <every seed but L> --keys <the extra plates labelled seed L>`. This passes only if those plates fill every seat of L's (with no L seed given, a missing seat fails as "no seed and no plate given"). Have `verify` print, per plate, the seat it filled ("plate 2 → seat @2"), so the label can be checked against it. Print one such command per seed in the closing checklist, and drop "each one's stub and seat" unless `verify` gains a `--seat` input.

### N-1 (Nit): §1a still says only `create` mints extra plates and omits the keyed-card exception

§1a "Extra plates": "`create` also mints one extra mk1 plate per seat". r31 N-6 was folded in §5c and Q26 but not here. §1a's "Restored" line ("survives on a seed or an mk1 plate (a kit plate or an extra plate)") also omits the (fully) keyed card, which §5c now counts. **Fix:** "`create` and `upgrade` also mint … (none on a card whose Pubkeys TLV keys every seat, §5c)", and add "or on a card that keys it" to "Restored".

### N-2 (Nit): §5c creator's kit note names one M for a seed that fills several seats

The note reads "give the extra plate of every seat its seed fills (stored with seed <M>'s ms1 plate)". When a seed fills several seats (a hot child through its parent, or `--same-seed`), each seat's extra goes to the next differing seat's seed, which can be a different M per seat. For example, with `@0`=A, `@1`=B, `@2`=A (a `--same-seed` seat, or the hot child counted as A), `@3`=C, `@0`'s extra goes with B and `@2`'s with C. The note names one M, so after losing ms1 A, the creator looks for both plates in one place. **Fix:** print one line per seed listing each seat and its place ("seed A: `@0`'s with B, `@2`'s with C").

### N-3 (Nit): §7 `current`: "a lead of at most <L'>" ignores the user's `--min-lead`

`current` takes no `--min-lead`, so its "still receivable" line may offer an L' below the owner's `--min-lead`. §7a step (1) says to rerun at L'. Step (2)'s `address` then refuses on the deadline guardrail, `--accept-deadline` is forbidden, and the owner must apply the separate "ended" test to see that the row has ended. Relatedly, for a slot with a large negative shift, `current` answers **e_hi** (not a refusal) with an achieved lead that can be below `--min-lead`. `address` then refuses on the deadline, and the ended test (`current --lead <--min-lead>`) also answers e_hi rather than refusing, which leaves no printed exit. **Fix:** give `current` `--min-lead` (default 30 days). Have it treat "the best lead within e_hi is below `--min-lead`" as "this slot ends within the heir's scan: move to a new set", and never print an L' below it.

### N-4 (Nit): §4 and §7: "add this set's extra plates **beside** the old set's" conflicts with each plate's own printed place

Each new extra plate's place follows the **new** card's seat order ("store it with the creator's copy of seed <M>'s ms1 plate, never with seed <L>'s"). If a move re-seats the seeds, for example a new template or a changed seed, the new plate for `@j` can belong to a different place from the old `@j`'s. That place can even be the old plate's place when that place is now seat `@j`'s own seed. Read literally, "beside the old set's" can therefore put a plate with its own seed. **Fix:** "add this set's extra plates at the places printed for each, which may differ from the old set's".

### N-5 (Nit): §7 `create`/`upgrade` print: the extras line can refer to plates that do not exist

The "; add this set's extra plates beside the old set's, and keep the old set's…" addendum is printed for any `--sibling`. That includes a hot-child-history sibling that is not being replaced, and an old set that minted no extras (keyed, or a creator who did not list every seed). Through `upgrade` ("roles and kits … exactly as in `create`") it can also be printed for a keyed card that mints none of its own. **Fix:** print the "add this set's" half only when this command minted extras, and the "keep the old set's" half only for an old card that the creator lists every seed of (the same test on its bytes and roles).

### N-6 (Nit): §10 travel row and §6 own-wallet bullet do not mention the M-4 alternative

§10 still says a travel row "is an open row, the only kind of row whose funds §7a's migration moves to slot 0". The paragraph that motivates the new warning (a travel row with hot `off`) does not mention it. **Fix:** add "; when it switched off the hot path, keep its funds off slot 0 (§7a step (2))".

## Items checked with no finding

- **Keyed cards can only come from `upgrade`.** `create`'s synopsis and §4 give it no way to write a Pubkeys TLV. So "the command that mints it", `upgrade`'s "mints no extra plate" and Q26 agree on the source. The defect is the meaning of "keyed" (I-1).
- **Two `current` refusals.** The wordings differ ("no epoch of slot S meets lead L; a lead of at most <L'> …" versus "this slot ends at <date> …"). §7a's "ended" test matches `current`'s own "none remains" case at the default `--min-lead`. `--accept-set-end`'s new print points to §7a. The only gap is N-3.
- **Open refusal first.** It is consistent between §7 and §7a. The open verdict is decided on the destination at E', so a row open at E but not at E' correctly keeps S' = S. A marked row with its bit set never meets the open test, so it keeps S'. A marked row without the bit takes the open refusal and goes to slot 0, as the ruling says.
- **Reorder consent in step (2).** A row that passed `create` without `--reorder-slot` never meets a hand-out reorder refusal, because the hand-out range lies inside `create`'s range. So "`--reorder-slot` for an unmarked row created with it" is complete.
- **Extra-plate lifecycle.** §4 steps (2) and (4), §7a "Moving to a new set" (2) and (4), §5c and Q26 all say to keep the old set's extras until `export` finds nothing. The labels carry the set id. A compromised old set's hot-seat extra holds only an xpub, so keeping it is harmless. The only gaps are M-1, N-4 and N-5.
- **§2 "surplus"** (N-7) is consistent with §4's and `export`'s "surplus plate".
- **§3 N-5 wording** is correct under S' = S.
- **N-2 and N-3 placements** (one-seed branch, "creator's copy") are consistent with the §5c vectors (`creator:A,B,H`, creator-only 2-of-3, owner-heir `creator:A,H`).

## Tally

Critical: 0, Important: 1, Minor: 5, Nit: 6
