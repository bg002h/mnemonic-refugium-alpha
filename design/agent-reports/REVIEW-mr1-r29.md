# REVIEW-mr1-r29: adversarial review of the r28 fold

Target: `design/SPEC_refugium_mr1.md` at 0f80221 ("Fold r28: simplify hot-child history to one floor per parent"), diff against 3e5e584.
Scope: verify r28's I-1 to I-3, M-1 to M-5 and N-1 to N-7 are fixed, and walk the simplified hot-child model end to end. Fixed inputs, not flagged: the §9 owner rulings, stress-test C1 and I1 (held for the owner), and `design/DRAFT_refugium_rotation.md`.
Line numbers refer to 0f80221.

## Verification of r28 findings

| r28 item | status | notes |
|---|---|---|
| I-1 no history input | **fixed, with a residual** | The history input is mandatory (l.3188-3219), with `--first-hot-child` as a one-time attestation refused beside any other input. The vector is at l.3317-3323. For `--hot-on` the requirement is met by the `--hot-on` card itself (l.3197-3198), so it never forces the newest card. See I-1 below. An unconfirmed foreign card also satisfies it. See M-1. |
| I-2 `--hot-on` below the floor | **fixed for the given inputs** | `--hot-on` must name the child at the floor, with no override (l.3114-3137). "At the floor" is measured only against the cards given, so see I-1. Removing the `--retire-child` from §7a step (3) and the "never pass `--hot-on <id>`" kit-note line leaves no mechanical guard against `--hot-on` to a compromised card. See I-2. |
| I-3 two children on one device | **fixed** | The device-keyed recipe (l.5134-5151), destination (a) (l.5187-5190) and the device kit-note line (l.3268-3278) are in place. Destination (a) omits synced devices. See N-2. |
| M-1 length-switch vector | **fixed by removal** | The other-length rules are gone. The new length-switch vector (l.3336-3342) is correct: floor 5 gives 12/6, and then 24/7 or higher. |
| M-2 highest-only kit note | **fixed by removal** | There is no override left to guard. The same removal caused I-2. |
| M-3 no-cold-owner-key test | **fixed** | The test is per row with the hot path not `off`. It has two tiers: no owner-cold path, and all owner-cold paths locked (l.3463-3486). It matches §7a's destination rule. Both vectors trace correctly (see "Checks with no finding"). |
| M-4 TLV seating factor | **fixed** | n!/(n−k)! and k!/(k−n)! are correct as injection counts. The vectors 6/12/20/30 and 3/4/5 check, and §5c and §7 agree (l.2865-2883, l.4778-4785). |
| M-5 X on a cold seat | **fixed one way** | The compromised class and its kit-note line (l.3090-3093, l.5146-5150, l.5180-5183) are in place. The kit-note line and the guardrail fire only when the hot card is made after the cold card. See M-2. |
| N-1 Jade length bound | **fixed** | l.4132-4146. |
| N-2 reminder line | **fixed** | l.4567-4572. |
| N-3 parent confirmation (other length) | **fixed by removal** | |
| N-4 `--hot-on` and the other-length rule | **fixed by removal** | `--hot-on` needs a history input. |
| N-5 equal index | **fixed** | l.3131-3137. |
| N-6 attestation beside a floor | **fixed** | `--first-hot-child` is refused beside any history input (l.3203-3206). |
| N-7 `mr current` | **fixed** | l.4620-4624. |
| Stale references | **none outside the status history** | `--hot-on-lower` and `--no-retired-child` appear only at l.519-536 and l.599-604 (status history), and nowhere else in the repo but the agent reports. "other length" at l.3120/3124 is the at-floor rule's same-index case, and at l.3295, l.4295 and l.5501 it is exhaustion advice. Both are valid. Q25 note (4) contradicts §5c. See N-3. |

## Important

### I-1. A `--hot-on` create counts as its own history, so a stale index becomes the "newest card", and §7a step (3) re-issues the stolen child.
**Section:** §5c "The history input is mandatory" (l.3188-3219), "The latest card carries the whole history" (l.3228-3246), kit-note "newest hot child" line (l.3284-3289), `--hot-on` at-floor rule (l.3114-3137); §7a step (3) (l.5219-5231).
**Defect:**
- The history refusal is the fold's only mechanical guard for the premise "each create is given its newest predecessor".
- For `--hot-on` the guard is empty. The spec declares that "a `--hot-on` card is such a card, so `--hot-on` always has one" (l.3197-3198), but this is an assertion, not a check. The `--hot-on` card must be given as `--sibling` or `--bundle-card` anyway (l.3101), so `--hot-on S --sibling S` always passes the history refusal, however many newer children of the parent exist.
- The at-floor test then compares S only with the inputs given, so it passes too.
- The resulting card carries S's index, which is below the true floor. `create` then prints "newest hot child of seed <L>: <len>/<i>, set <id>" for it (l.3284-3286). So the kit notes' fallback line is overwritten with the stale index too.

This is r28 I-2's failure (a card issued below the history it was not shown), reached through the one input that the history refusal cannot check.

It becomes a theft at §7a step (3). That step no longer passes `--retire-child` for X, and no longer requires the old card. It gives "your newest card with a child of X's parent (the old card when it is the newest)", and asserts "the floor … is at or above X's index, so it never takes X". Both hold only under the premise.

**Failure scenario:**
1. Parent A. S, made with `--first-hot-child A`, takes A/24/0, on phone P.
2. T, made with `--sibling S`, takes A/24/1 on tablet Q (a device of its own, as the fold asks).
3. Vault V for phone P: `--hot-on S --sibling S`, with T not given. The history input is S. The floor is 0, and S is at it, so the create passes. V's child is A/24/0, and `create` prints "newest hot child of seed A: 24/0, set V". The owner files that line as the newest.
4. Tablet Q is stolen, so X = A/24/1 and T is compromised. Step (3): the newest card with a child of A is V, by date and by the kit notes. The floor is 0. The search takes the first index above 0 whose letter is free on the new card, which is 24/1 when its letter is free. That is the thief's key, now the new set's hot seat, and `pk(X)` spends slot 0 at once.

**Fix:**
- In §7a step (3), always give **every compromised card** (each card on which a child of the lost device fills a seat; they are kept in every kit, labelled, so they are always available) **plus** the newest card. Alternatively, pass `--retire-child` for every child the device's kit-note line lists: device lines are written once per issuance and never overwritten. Either way the floor is at X or above, whatever the "newest" card is.
- Drop the claim that `--hot-on` "always has one". Instead, with `--hot-on`, `create` prints "set <id>'s child <len>/<i> is used as the floor: if you hold a newer card with a child of seed <L>, give it too, or this set's index is stale". It prints the "newest hot child" kit-note line only as "newest known to this create".
- Add the four steps above as a vector: refused, or X not taken, once the compromised card T is given.

### I-2. After a theft, nothing refuses `--hot-on <compromised card>`, and `create` prints advice to pass it.
**Section:** §5c at-floor rule (l.3114-3137), floor-skip print (l.3262-3267); §7a step (3) (l.5219-5231); §7 `--compromised` (l.4560-4572); status block item (4) and "Removed" (l.568-604).
**Defect:** Before r28, three things made `--hot-on` to the stolen device's card impossible with no override:
- step (3)'s `--retire-child` for X;
- the kit-note line "set <id>'s hot child is retired: never pass `--hot-on <id>`";
- that `--retire-child` feeding the `--hot-on` refusal.

The fold removed the first two. The third now fires only when some `--retire-child` is given, which step (3) no longer asks for. In the usual case the compromised card is the newest card with a child of its parent, and step (3) gives it as the history input. Its child X is then exactly **at the floor**, which is what the new rule admits.

Worse, the replacement create meets the conditions of the floor-skip hint (l.3264-3267): the floor passes over index X, "that set's child is the one at the floor", and "no `--retire-child` reaches it". So `create` itself prints "to keep set <old id>'s live hot device on this set, pass `--hot-on <old id>`". `--compromised` exists only on `member` and `address`, so `create` cannot be told the card is compromised. The only remaining guard is step (3)'s prose "no `--hot-on` for any card whose child was on the lost device".

The two-theft vector (l.3302-3315) and the r28 I-1 vector (l.3316-3323) are both replacements after a theft given the stolen card as `--sibling`. Under the text as written both print this hint, and neither vector pins its absence.
**Failure scenario:**
1. S's phone (child A/24/0) is stolen, and S is the newest card with a child of A.
2. The owner runs `create --sibling S --hot-child A:24 --hot @0 …` for the replacement, as step (3) says. The floor is 0, and `create` prints "indexes ≤ 0 … skipped: at or below set S's hot child 24/0" and "to keep set S's live hot device on this set, pass `--hot-on S`".
3. The owner, rebuilding a set for their "spending phone" setup under stress, reruns with `--hot-on S`. S's child is at the floor, the history input is S, and the create passes. The new set's hot seat is the thief's key.

With several `--hot-on` sets on the lost device (step (3)'s "first new set" case), confusing "the first new set" with the first old set gives the same result.
**Fix:** Give `create` the post-loss declaration the label already names.
- `create --compromised <set-id>` (repeatable; the §7a label reads "pass `--compromised <id>` to every `mr` verb given this card") keeps the card as a floor source.
- It refuses `--hot-on` to that card, or to any card whose child entry names the same child, with no override.
- It suppresses the floor-skip `--hot-on` hint for it.

Alternatively, restore `--retire-child` for every child on the lost device in step (3). That uses existing machinery: it makes the at-floor rule refuse, and it suppresses the hint. In either case:
- print the hint only when the owner confirms that the device is live;
- add to both vectors "prints no `--hot-on S1` hint, and `--hot-on S1` is refused".

## Minor

### M-1. An unconfirmed foreign card satisfies the mandatory history input, so r28 I-1's refusal can be silenced by a co-signer's card.
**Section:** §5c history input (l.3188-3219), parent confirmation (l.3247-3261); `--first-hot-child` refusal (l.3203-3206).
**Defect:** A card whose child entry is only unconfirmed still counts as a history input. The refusal names only a *disproved* card as "no history input" (l.3212-3213). Parent confirmation disproves a foreign card with a hot seat and a TLV. It cannot disprove, 1 time in 16, a foreign cheap-wallet-only card, since the child letter is the only evidence there. The same holds for a foreign `--no-fingerprints` card whose `--sibling-keys` are not given.

Such a card:
- meets the mandatory requirement with someone else's index, so the owner who forgot their own newest card (the exact r28 I-1 case) is not stopped;
- blocks a true `--first-hot-child` ("confirmed or unconfirmed");
- can block a legitimate `--hot-on` with no override (l.3122-3124) when its index is higher.

The unconfirmed print says only "its index <i> is used as a floor", not that it is standing in for the owner's history.
**Failure scenario:** The owner's A/24/3 was stolen, and the newest card R (A/24/4) is not given. A spouse's cheap-wallet-only card, with parent letter A and child letter matching, entry A/24/0, is given as `--bundle-card`. The history refusal passes, and the floor is 0. The search takes 1, 2, or 3 when 1's and 2's letters are taken. 3 is the stolen key.
**Fix:**
- Count only a **confirmed** card, or a card the owner marks as their own, as a history input. An unconfirmed card still raises the floor.
- Add to the unconfirmed print "this card does not count as seed <L>'s history: give your own newest card, `--retire-child`, or `--first-hot-child`".
- Let `--first-hot-child` stand beside an unconfirmed (not a confirmed) card, and let an unconfirmed card's index not block `--hot-on`.

### M-2. The hot/cold guardrail and the r28 M-5 kit-note line run only when the hot card is made after the card whose cold seat the child fills.
**Section:** §5c hot/cold guardrail (l.3078-3099); §7a step (0) compromised class (l.5144-5150).
**Defect:** The guardrail tests "a hot seed that fills a seat of any card given". That runs in the create that issues or reuses the hot child. Nothing in a later `create` checks whether one of its `--seeds` (by letter and fingerprint) is the hot child that a given card's child entry names. The device kit-note line ("set <id>, seat @j: this hot child fills it") is printed only in the first order, and the recipe "reads these lines" to find the cold-seat cards.
**Failure scenario:**
1. Spending set S has child A/24/0, letter K, on phone P.
2. A year later the owner makes a 2-of-3 cold vault C and, reusing a backup, gives the phone's words as seed K. S is given as `--sibling`, and nothing refuses or prints.
3. P is lost. The owner reads device P's line (sets S only), sweeps S, and treats C as untouched, even as destination (a). C is now 1-of-2 against the thief, and a deposit sent there as destination (a) sits behind a quorum the thief holds half of.

**Fix:** Run the guardrail both ways. `create` refuses, unless given `--hot-cold-seed`, a seed of this card whose letter and master fingerprint match the child that a given card's child entry names; the fingerprint comes from the TLV or `--sibling-keys`, or, with the parent given, from derivation. Add a vector for the reverse order. With `--hot-cold-seed` it prints the same device line ("device <name>: … set <new id>, seat @j").

### M-3. `--first-hot-child` is uncheckable on the day it is most likely to be misused: two sets made in one first ceremony.
**Section:** §5c `--first-hot-child` (l.3201-3211); "latest card" premise (l.3233-3243).
**Defect:** The attestation is refused only beside another input for L. A first ceremony that makes a spending set and a vault in two `create` runs will, if the command line is reused, attest twice. The kit-note line "never pass `--first-hot-child <L>` again" is read after the fact. Either:
- both sets take the same child (when its letter is free on both), without `--hot-on`, the device line, or the sibling collision test ever seeing the pair; or
- the second takes a lower index than the first (when the first skipped index 0 for its letter), and the "newest card" is then stale from day one: the I-1 path.

**Failure scenario:** S takes 24/1 (0's letter was taken on S), and V, made next with `--first-hot-child A`, takes 24/0. V is the newest card. Later, when the device holding 24/1 is lost, a replacement given V has floor 0 and can take 24/1.
**Fix:**
- On screen, before the words, `create` with `--first-hot-child` prints "if you make another set with a hot child of seed <L> now, give it this card (set <id>) as `--sibling` or `--bundle-card`; never repeat `--first-hot-child`".
- Add a two-set vector: the second run with `--first-hot-child` and the first card given is refused.
- I-1's fix to §7a step (3) (give every compromised card) also bounds this.

## Nit

- **N-1 (§7 l.4209-4212; §5c l.3194-3197).** A card on other origin paths may now be given as `--sibling` "for this alone", meaning history. But "whenever it is given a `--sibling`, `create` prints the **order of a move**" (engrave, verify, sweep, keep the old card marked). For an unrelated new set, that tells the owner to sweep and retire a live card. Print the move order only for a sibling on these paths. For a history-only sibling print "set <id> given as seed <L>'s hot-child history; no move".
- **N-2 (§7a destination (a), l.5187-5190).** Step (0) treats as the thief's every child on the lost device "or on any device or cloud backup synced with it", but destination (a) excludes only a card where "no child that was ever on the lost device" fills a seat. Say "on the lost device or anything synced with it" there too, since the two lists must be the same.
- **N-3 (§5c l.3221-3227; Q25 note (4) l.5526-5527).** `--retire-child` is described as "the same kind of input as a card … no other effect" and "raises the floor, nothing else". Yet at the same index it has an effect a card lacks: a card whose child is at index i puts a `--hot-on` card at i "at the floor", while `--retire-child …/i` makes it refused with "… this is the thief's key". The kit notes now tell the owner to pass `--retire-child` for the **newest** child when its card is lost, which may be a live device, so the printed "retired child" and "thief's key" wording is wrong there. State the extra effect (deliberate: a stolen index must block `--hot-on`), and word the prints "at or below child <len>/<i> named by `--retire-child`".
- **N-4 (§5c l.3272-3278).** Each `create` prints its own "device <name>: child …; sets …" line, listing only the sets it was given. A later `--hot-on` create does not know sets on that device that it was not shown. Say that the line **replaces** the earlier line for that device name, and that the owner merges the set lists. Otherwise the recipe, which "reads these lines", can miss a set.
- **N-5 (§7a step (3), l.5227-5231).** "Each later replacement is made with `--hot-on <first new set>` (now the newest card …)" fails if any newer card with a child of that parent exists by then. The at-floor rule then refuses with no override, and the recipe gives no next step. Add "if `create` refuses because a newer card exists, drop `--hot-on`: this replacement takes its own child and its own device".
- **N-6 (Q25 note (2), l.5517-5518).** It says the history input is mandatory "on every `--hot-child` create". §5c and §7 say "`create` or `upgrade`". Align them.

## Checks with no finding

- **M-4 formula and vectors.** k distinct classes and n seeds give n!/(n−k)! injections for n ≥ k, and k!/(k−n)! for n < k, with classes left empty. Distinct fingerprints: n = 3, 4, 5, 6 give 6, 12, 20 (all ≤ 24, emitted) and 30 (> 24, refused). Equal fingerprints (k = 1): 3, 4, 5. §5c and §7 state the same rule and vector.
- **M-3 against §7a's destination rule.** "Open at once" (no `older()`, every `after()` at or below the tip, at the first receivable epoch) is the same test as the destination's "a path of your own cold keys open from the moment the funds arrive". The per-row scope matches "no row of a compromised card is a destination" and "a UTXO … can be swept only by this member's own paths". The first vector warns at slot 0 (`pk(@0)` off, hot `@1` on, the only other path the heir's), and the second (`and_v(v:pk(@0),older(1000))`) gets only the softer warning at every row. Both are consistent with the rule. The §7 summary (l.4334-4344) agrees with §5c.
- **Lifecycle under the premise.** I traced:
  - first child (`--first-hot-child`, floor empty, takes the first free index);
  - a second set sharing the device (`--hot-on` of the newest card, at the floor, the same child, one device line);
  - device loss (the device line gives every X, and every card with X on any seat is compromised);
  - replacement (given the compromised card, floor ≥ X, takes above X);
  - a later unrelated set (the history refusal forces the newest card or the attestation);
  - a length switch (shared floor; the vector is correct);
  - the newest card unavailable (`--retire-child` from the kit note).

  With every create given its newest predecessor, the newest card's index is the maximum of every child issued or retired, since the search is strictly above the floor and `--hot-on` is at it. The claim holds as stated. I-1 and I-2 are where the premise is unenforced at the point that matters.
- **Heir at each stage.** None of the r28 changes touches recovery:
  - the child entry still names `<parent>/<len>/<i>`;
  - the child discovery scan still covers 0 … 15 at both lengths;
  - the floor, the device lines and the history input are `create`-only.

  A compromised card still exports (its label tells the heir, and `export` scans X's accounts). The waypoint (c) invisibility is pre-existing and stated.
- **Exhaustion text.** It names the other length only when the floor is below 15, and states the cause (l.3292-3299).
- **N-1 Jade bound.** Monotone in e through both c and the `after()` digits. The policy form is stated.

Critical: 0, Important: 2, Minor: 3, Nit: 6
