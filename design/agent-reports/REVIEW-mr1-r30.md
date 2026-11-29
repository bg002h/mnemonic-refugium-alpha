# REVIEW-mr1-r30: adversarial review of the r29 fold

Target: `design/SPEC_refugium_mr1.md` at e244d56 ("Fold r29: --compromised on create/upgrade, --hot-on needs history"), diff against dc7b549.
Scope: verify r29's I-1, I-2, M-1 to M-3 and N-1 to N-6 are fixed, and walk the hot-child lifecycle end to end under the current rules. Fixed inputs, not flagged: the §9 owner rulings, stress-test C1 and I1 (held for the owner), and `design/DRAFT_refugium_rotation.md`.
Line numbers refer to e244d56.

(Written incrementally; sections below are appended as the review proceeds.)

## Verification of r29 findings

| r29 item | status | notes |
|---|---|---|
| I-1 `--hot-on` as its own history | **fixed as recommended, with a residual** | `--hot-on` is no history input of its own (l.3196-3211, 3292-3296), the stale-floor print is in place (l.3205-3207), the kit note reads "known to this create" (l.3409-3415), and §7a step (3) no longer relies on the premise: it gives every compromised card with `--compromised` plus `--retire-child` for unavailable cards (l.5396-5417). The r29 I-1 vector (l.3479-3491) traces correctly: floor max(0, 1) = 1 with 24/1 retired, takes 24/2 or higher. `mr` still cannot refuse `--hot-on S --sibling S` when a newer card exists (by design), and the stale card's kit note still tells later creates to use it. See M-1. The step (3) guarantee has a gap for a child whose card is not compromised. See M-2. |
| I-2 nothing refuses `--hot-on <compromised>` | **fixed** | `create`/`upgrade --compromised <set-id>` (l.3261-3278) retires the card's child, is a history input, refuses `--hot-on` to it with no override, and suppresses the hint (l.3384-3389). The §7a label names the flag (l.5330-5337). Both theft vectors pin the refusal and the absent hint (l.3430-3458). The at-floor rule also refuses `--hot-on` to an unflagged card sharing the stolen child once any flagged card retires that child ("no retired child … this child included"), which is a robust second guard. The hint condition has a small gap. See N-1. |
| M-1 unconfirmed foreign card as history | **fixed, with a contradiction** | The "is set <id> your own card …?" prompt (l.3373-3383) and the exclusions from history and from `--first-hot-child` are in place. "Blocks no `--hot-on`" contradicts the at-floor rule's "its index must equal the floor". See M-4. |
| M-2 reverse-order guardrail | **fixed when the card is given, but contradicts the BIP-85 child rule** | l.3143-3156. See M-3. |
| M-3 two sets in one first ceremony | **fixed** | The on-screen print (l.3306-3309) and the vector (l.3497-3504) are correct: V with `--sibling S` alone has floor 1 and takes 24/2 or higher. |
| N-1 history-only sibling print | **fixed, but it regresses the move-order print** | l.4374-4379. See M-5. |
| N-2 synced devices in destination (a) | **fixed** | l.5364-5366. Step (3)'s `--retire-child` clause still reads "the device's line" only. See M-2. |
| N-3 `--retire-child`'s extra effect | **fixed** | l.3329-3335, Q25 note (4). |
| N-4 device-line merge | **fixed** | l.3400-3404. |
| N-5 drop `--hot-on` on refusal | **fixed** | l.5414-5416. |
| N-6 Q25 "create or upgrade" | **fixed** | Q25 note (2). |

## Critical

None.

## Important

None. I walked every stage the brief lists (details under "Lifecycle walk" below). When the owner follows the printed instructions (the history refusal's text, each kit note, the §7a COMPROMISED label and step (3)), no path re-issues a stolen child and no path sends funds to a compromised card. Every path I found to either outcome first needs the owner to set aside a printed warning: the `--hot-on` stale-floor print, or a kit note's "give set <id> to every later `create`". Those paths are graded Minor below. M-1 is the most consequential and is worth fixing before the owner review.

## Minor

### M-1. A stale `--hot-on` card's kit note still tells every later `create` to use it as the whole history, so a later set re-issues a newer live child onto a second device, and that device's loss then leaves a compromised card receiving.
**Section:** §5c at-floor rule and the stale-floor print (l.3202-3207); "The retired list is an input" kit-note line (l.3409-3418); r29 I-1 vector (l.3479-3491).
**Defect:** r29 I-1's fix made §7a step (3) independent of the premise, but only after a theft. Outside a theft, the premise ("each create is given its newest predecessor") is still the only guard. A `--hot-on` create given an older card still writes a kit note that says the opposite of the truth:
- it reads "newest hot child of seed <L> known to this create: <len>/<i>, set <V>: give set <V> to every later `create` with `--hot-child <L>`";
- the spec never defines "newest" in the kit notes as the **highest index**, so an owner who reads the notes by date takes V's line, the last one written.

The on-screen warning also covers only a newer card the owner **holds**. When the newest card is lost, the kit notes' fallback is `--retire-child`, and the warning does not mention it. An owner who does not hold the newer card has nothing to give, and can pass `--hot-on` to a card below the floor without disregarding any on-screen text.
**Failure scenario:**
1. S (A/24/0, phone P). T, made with `--sibling S`, takes A/24/1 on tablet Q. T's card is later misplaced, but tablet Q is live.
2. Vault V for phone P: `--hot-on S --sibling S`. The owner holds no newer card, so they skip the warning's "give it too". V passes, and its kit note says "give set V to every later `create`".
3. Set W is made with `--sibling V`, as V's note says. The floor is 0, so W takes A/24/1 (T's live child) when that letter is free. The owner loads it on new device R, as `create` says ("a device that holds no other `mr` hot child"). Child 24/1 is now on Q and on R, and the lines for device Q and device R each list one set.
4. Tablet Q is stolen. Q's line lists only T. W is compromised too, since X fills its hot seat, but nothing names it, so it keeps receiving. The thief spends W's slot 0 with X. The step (3) replacement (T `--compromised`) is safe; W is not.

This is graded Minor because step 2 disregards the kit note T printed ("give set T … or, if that card is lost, `--retire-child A/24/1`"). That note, followed, makes `--hot-on S` refuse.
**Fix:**
- A `--hot-on` create prints no "give set <id> to every later `create`" line. Instead it prints "set <V> shares child <len>/<i> with set <S>; it is not a history record: for later creates keep using the card, or the `--retire-child`, of the **highest-index** 'newest hot child' line in your kit notes".
- State in §5c that the newest hot card of L is the one whose child has the highest index among the kit notes' lines, not the one written last.
- Extend the stale-floor print: "… if you hold a newer card, give it too; if your kit notes name a newer child whose card you lack, pass `--retire-child` for it".
- Add step 3 of the scenario to the r29 I-1 vector: W given V alone takes 24/1, which is why V prints no history line.

### M-2. §7a step (3)'s "every child that was on the device is then retired" is false for a lost child whose card is available but not compromised, and for a synced device's children.
**Section:** §7a step (3) (l.5396-5405); §5c "After a lost device this premise is not relied on" (l.3351-3355); Q25 note (6).
**Defect:** Step (3) retires a lost child in one of two ways:
- as the child of a card given with `--compromised`, which means a card on which X fills a seat;
- by `--retire-child`, but only "for any child on the device's line **whose card is unavailable**".

A child whose only card is a **cheap-wallet-only** card (r27 N-6: X fills no seat, so the card is not compromised, and "only steps (2) and (3) apply") falls between the two. So does a card that is available but is simply not among the compromised ones. Its index is then covered only by the newest card, which is exactly the premise that r29 I-1 said step (3) must not rely on. The same holds for step (0)'s children "on any device or cloud backup synced with it", since step (3)'s `--retire-child` clause reads "the device's line" only (r29 N-2's residual).
**Failure scenario:**
1. S (A/24/0, phone P). W, a cheap-wallet-only card made with `--sibling S`, takes A/24/1 for the cheap wallet on tablet Q.
2. A stale V (`--hot-on S`, as in M-1) is the newest card by date.
3. Tablet Q is stolen, so X = A/24/1. There is no compromised card, and W's card is available, so no `--retire-child` is passed. The newest card given is V (floor 0), and the replacement takes 24/1, which is the thief's key.

Graded Minor because it needs M-1's stale card.
**Fix:** In step (3), pass `--retire-child <parent>/<len>/<i>` for **every** child on the lost device's line, and on the line of each device or backup synced with it, unless that child's card is given with `--compromised`. Or, more simply, pass it for every such child always, which costs nothing. Reword the claim to match, and add W to the two-theft or r29 I-1 vector.

### M-3. The reverse-order guardrail's `--hot-cold-seed` admits a BIP-85 child on a cold seat, which the owner ruling and a no-override refusal forbid.
**Section:** §5c hot/cold guardrail, reverse order (l.3143-3156); r29 M-2 vector (l.3492-3497); §5c BIP-85 children (l.3039-3049, "a child **never fills a cold seat**", r21 owner ruling); status block (l.170-171).
**Defect:** The r29 M-2 fold treats "a cold seed of this card that is the hot child a given card's child entry names" like the forward case: it is refused unless given `--hot-cold-seed`, and the override admits it. But:
- the r21 ruling says a child never fills a cold seat;
- §5c refuses, **with no override**, "a cold seat whose key … belongs to a child" whenever the parent is in `--seeds`;
- the reverse test itself proposes detection "with the parent given, by derivation", which is exactly when the no-override refusal fires.

So with the parent given, two rules give opposite answers. Without the parent given, `mr` still **knows** from the TLV fingerprint that the seed is a hot child, yet it admits it on an override. The forward case differs: there the offending seat is on an older card `mr` did not make. The residual r29 M-2 case is also still open: a vault C made without S given (it has no `--hot-child`, so no history input is needed) is never checked, and the device line never names C.
**Failure scenario:** The implementer follows the r29 M-2 vector. The owner makes vault C with seeds A and K, where K is the words of child A/24/0, with `--sibling S --hot-cold-seed`. The BIP-85 rule refuses with no override, and the vector says it passes. Whichever one ships, the other one's test fails, or a child sits on a cold seat against the owner's ruling.
**Fix:**
- Make the reverse match a **no-override refusal**: "seed <K> is set <id>'s hot child <len>/<i>: a BIP-85 child may fill only the hot seat". This is consistent with l.3045.
- Keep `--hot-cold-seed` and the device line for the forward case only.
- Fix the vector to match.

### M-4. "An unconfirmed card … blocks no `--hot-on`" contradicts the at-floor rule's "its index must equal the floor".
**Section:** §5c at-floor rule (l.3183-3203); floor definition (l.3243-3258); "Every card … at or above the floor of its inputs" (l.3337-3341); Q25 note (1).
**Defect:** The floor (i) includes every given card's child index, "an unconfirmed parent still sets the floor". The at-floor rule requires that the `--hot-on` card's "index must equal the floor of its parent". The r29 M-1 text says an unconfirmed card that is not the owner's own "raises the floor for the search but blocks no `--hot-on`". When such a card's index is higher than the `--hot-on` card's, both cannot hold:
- if "equal the floor" wins, a co-signer's card blocks a legitimate `--hot-on`, which is the case r29 M-1 set out to remove;
- if "blocks no" wins, the issued card is below its inputs' floor, and the stated invariant ("every card that `create` issues … has a child index at or above the floor of its inputs") is false as written.
**Failure scenario:** S (A/24/2, phone P). A spouse's cheap-wallet-only card Z, parent letter A, entry A/24/5, is given as `--bundle-card`, and the owner answers "no" to the own-card prompt. Vault V is made with `--hot-on S --sibling S`. The floor is 5 ≠ 2. The spec both refuses and admits.
**Fix:** Define the `--hot-on` floor, and the invariant's floor, over **history-counting** inputs only (confirmed or the owner's own cards, `--compromised` cards, `--retire-child`). Say that unconfirmed, not-own cards raise only the **search's** lower bound.

### M-5. r29 N-1's "no move" print fires on the old card of an ordinary move, and on a compromised card in §7a step (3), because a move is always on new rounds.
**Section:** §7 `create` sibling paragraph (l.4374-4379); §5c history bullet (l.3286-3291); §4 "New accounts means new origin paths" (l.1843-1855); "Moving to a new set" (l.5251-5266); §7a step (4).
**Defect:** A move always makes "the new card on new rounds" (§4, l.5253). "These origin paths" means the same seat number at the same round (l.4358-4359), so the old card of a move is on **other** paths. r29 N-1 now prints the order of a move only "for a sibling on these origin paths". For any other sibling given as hot-child history, which is exactly the old card of a move whose set had a hot child, it prints "set <id> given as seed <L>'s hot-child history; **no move**". `mr` cannot tell "given only as history" from "given as the set I am leaving". So:
- the r18 I2 move-order print is lost for every real move;
- in §7a step (3), the compromised cards given as `--sibling` get "no move", against step (4) ("sweep the rest of each compromised card into the new set").
**Failure scenario:** After tablet Q's theft, the owner runs step (3) with `--sibling T --compromised T`. `create` prints "set T given as seed A's hot-child history; no move". The owner treats the new set as a parallel set and never sweeps T's UTXOs whose hot path opens later. When that opening passes, X spends them. Graded Minor because the COMPROMISED label and step (1)'s deadline text both still say to move them.
**Fix:**
- For a card given with `--compromised`, print "set <id> is compromised: move every funded member by §7a (deadline: its hot path's opening)".
- For any other sibling on other paths, print a neutral line: "set <id> given as seed <L>'s hot-child history. If you are moving from it, follow the order of a move: …, then sweep".
- Or print the move order for every `--sibling` (the pre-r29 behaviour) and add "if you are not leaving set <id>, skip the sweep".

## Nit

- **N-1 (§5c floor-skip hint, l.3384-3389).** The hint condition reads "no `--retire-child` reaches it and that set is not given with `--compromised`". It should read "no **retired** child reaches it". Take X shared by S1 and S2 through `--hot-on`, with only S1 flagged `--compromised`. S2's child is X, at the floor and retired by S1's flag, yet the text prints "pass `--hot-on S2`". The at-floor rule then refuses it, so this is not a safety issue, but `create` should not print advice that it will refuse.
- **N-2 (length-switch vector, l.3471-3478).** "A/24/5 is stolen; the replacement R is made with … the old card as `--sibling`" does not pass `--compromised`, against §7a step (3). Under the current text, that create prints the "pass `--hot-on <old>`" hint for the stolen card. Add `--compromised <old>` and "no hint".
- **N-3 (§5c `--compromised`, l.3261-3278; own-card prompt, l.3373-3383).** A `--compromised` card that is unconfirmed (a `--no-fingerprints` card without `--sibling-keys`) would get the own-card prompt, and "no" would make it "no history input … blocks no `--hot-on`". That contradicts "counts as a history input … cannot be named by `--hot-on`, with no override". Say that `--compromised` implies the owner's own card and skips the prompt.
- **N-4 (§7a label, l.5330-5337; §5c l.3266-3267).** The label says "pass `--compromised <id>` to every `mr create` or `mr upgrade` given it". But `create` refuses the flag without `--hot-child`, so an owner who lists a compromised card as `--bundle-card` on a later set with no hot seat is refused for following the label. Either accept it there as a no-op with a print, or say "… given it with `--hot-child`".
- **N-5 (own-card prompt, l.3373-3383).** "Is set <id> your own card" is ambiguous for a spouse's or co-owner's card held in the owner's bundle. Say what yes means: "yes only if this card's hot child was derived from the seed <L> you gave here, with this passphrase; yes makes it count as seed <L>'s history". The "no" print then offers `--first-hot-child` as a way out, next to a card that names the same parent letter. Say "`--first-hot-child` only if seed <L> truly never issued a hot child".
- **N-6 (§5c at-floor rule, l.3184-3186).** "`--hot-on` names must be a history input (… its parent confirmed)" differs from the history definition ("confirmed or the owner's own"). It is harmless, because the r22 M6 check refuses an unconfirmed `--hot-on` child anyway ("cannot confirm the hot child of set <id>"). Say so, so the two are not read as different rules.
- **N-7 (§7a step (3), l.5396-5398).** Step (3) allows a compromised card to be given as `--bundle-card`, which lists it on the new card's bundle for good (§3). Recommend `--sibling` for compromised cards, since the new card should not name a compromised card to the heir as part of its bundle.
- **N-8 (§5c `--compromised`, l.3270-3273).** A card compromised only through a cold seat (r28 M-5) whose own child entry names a **different, live** child of the same parent has that live child "retired", and the floor-skip print calls it "compromised set <id>'s hot child". This is harmless: it only raises the floor and blocks `--hot-on` to a compromised card. But the print is misleading. Print "… at or below the hot child of compromised set <id> (the lost child fills a cold seat there; this one may be live)".

## Lifecycle walk (current rules)

Each stage below states the result under the printed instructions.

- **First child.** `--first-hot-child A` is refused beside any confirmed or own card of A, or beside a `--retire-child` of A. Its floor is empty apart from unconfirmed cards, and it takes the first free index. The M-3 on-screen print and the kit note tell the owner to give this card next time. Safe.
- **Second set on the device (`--hot-on`).** It needs its card given as history, confirmed (r22 M6), at the floor, and nothing given higher. It shares the child. The device line is rewritten, and the merge instruction is printed. Safe.
- **Stale `--hot-on`.** It is admitted, since `mr` cannot see the newer card, and it prints the stale-floor warning. Its only lasting harm is the kit note it leaves behind. See M-1.
- **Theft.** Step (0) finds the compromised cards from the device lines (including M-2's reverse-order line, when that card was given). Step (3) gives each compromised card with `--compromised`, so every hot-seat X is retired and its `--hot-on` is refused with no override, even with an unflagged sibling sharing X (the "this child included" clause). No hint is printed for a flagged card. The r29 I-1 and two-theft vectors trace correctly. **No stolen hot-seat child can be re-issued, and no `--hot-on` to it passes.** The remaining gaps are a cheap-wallet-only lost child and synced devices when the newest card is stale (M-2), and the "no move" print (M-5).
- **Replacement serving several sets.** The first new set takes X′ by the search. Each later one uses `--hot-on <first new set>` beside the same `--compromised` inputs, and X′ is at the floor, above every retired child. If a newer card exists it is refused, and N-5's fallback applies. Safe.
- **Later unrelated set.** Given the highest card, or its `--retire-child`, the floor covers every child issued, including stolen ones, since each replacement is above them. Safe under the premise. M-1 is the way the premise breaks.
- **Length switch.** The shared floor holds with `--compromised` too: a retired 24/5 gives 12/6 or higher. Safe. The vector needs N-2's update.
- **Newest card unavailable.** `--retire-child` from the kit note raises the floor and blocks `--hot-on` at or below it (r29 N-3). Safe. The stale-floor warning does not mention this fallback (M-1).
- **Reverse-order guardrail.** It works when the hot card is given, but it contradicts the BIP-85 child rule (M-3). It never runs when the vault is made without that card.
- **Unconfirmed foreign card and the own-card prompt.** "No" keeps it out of history, `--first-hot-child` and the `--hot-on` checks, but not out of the at-floor equality (M-4). "Yes" to a co-owner's card reopens r29 M-1's case, which needs a wrong answer (N-5).
- **Heir recovery.** No r29 change touches decoding, export or the child discovery scan. `--compromised`, the prompt, the device lines and the stale print are all `create`/`upgrade`-only. A compromised card still exports and scans X's accounts. A child re-issued onto two devices (M-1) is still found by the 0 … 15 scan on each card. No regression.

## Checks with no finding

- The r29 I-1, two-theft, r28 I-1, r27 I-2 and M-3 vectors are arithmetically correct under the current text: floors, retired sets and taken indexes. The r27 I-2 vector's `--hot-on T` needs T given as `--sibling` as well, as the rule says. It is refused either way.
- The status block, the §7 flag summary and Q25 notes (1) to (7) agree with §5c, apart from the items above.
- No wire change. The 4-bit index and the 0 … 15 scan are unaffected.

Critical: 0, Important: 0, Minor: 5, Nit: 8
