# REVIEW-mr1-r28: adversarial review of the r27 fold

Target: `design/SPEC_refugium_mr1.md` at ff42557 ("Fold r27 findings"), diff against b0b983b.
Scope: verify r27's I-1, I-2, M-1–M-4 and N-1–N-9 are fixed, and review the new material adversarially. Fixed inputs, not flagged: the §9 owner rulings, stress-test C1 and I1 (held for the owner), and `design/DRAFT_refugium_rotation.md`.
Line numbers refer to ff42557.

## Independent checks performed

- **Jade limits (§7 presets l.3949-3971, Q4).** I re-read Jade master (`main/descriptor.h`, `main/descriptor.c`, `main/process/register_descriptor.c`), fetched raw from GitHub:
  - `#define MAX_DESCRIPTOR_SCRIPT_LEN 512` is at `descriptor.h` l.17. The registration reads the host's `descriptor` string with `rpc_get_string(..., sizeof(descriptor.script), ...)`, which leaves room for a terminator. Deserialisation refuses `script_len >= sizeof(script)` (`descriptor.c` l.666). So "limit 511" is right.
  - `MAX_DESCRIPTOR_ALLOWED_DEPTH = 12` is at `descriptor.c` l.36. It is enforced at l.228 with `*errmsg = "Descriptor/script too deep"` (l.231), after `wally_descriptor_get_depth`. **Matches.**
  - The string Jade measures is whatever the host sends as `descriptor`, with keys in `datavalues` when the host uses the policy form (`WALLY_MINISCRIPT_POLICY_TEMPLATE` only when `num_values` > 0, l.193-194). See N-1.
- **Use-site chain growth.** §5 l.1780-1790 (`c = 2·(S·e + s)`, up to `<536870910;536870911>`) shows that a member's template length also grows with `c`, not only with `after()` digits. See N-1.

## Verification of r27 findings

| r27 item | status | notes |
|---|---|---|
| I-1 compromised old card | **fixed** | Step (0) no longer contradicts step (1): no row of a compromised card is a destination. The destinations are (a) another card, (b) the new set, (c) a waypoint (l.4940-4990). "Migration, step by step" (l.4869-4875) and "Moving to a new set" (l.4888-4891) are qualified. `--compromised` on `member`/`address` (l.4370-4409). There is a residual gap when one device held several children. See I-3. |
| I-2 monotone retirement | **fixed for the search, with two holes** | The floor rule (l.3080-3107) and the vectors (l.3181-3196) are correct as far as they go. The "whole history" claim fails when no card is given (see I-1) and for a card made with `--hot-on`/`--hot-on-lower` (see I-2). The other-length vector contradicts its own rule (see M-1). |
| M-1 path-based warning | **fixed, with a residual** | l.3311-3334 and §7 l.4148-4153. "At any row" now conflicts with r27 I-1's ban on destinations. See M-3. |
| M-2 TLV factor | **fixed** | §7 l.4581-4585 and §5c l.2804-2812 agree. The per-seat product counts seatings the TLV rules out. See M-4. |
| M-3 Jade 512/depth | **fixed** | Source cites verified (above). The bound's stated reason is wrong and the host form is unstated. See N-1. |
| M-4 `--hot-on` refusal | **fixed** | Refusal plus `--hot-on-lower` (l.3041-3054), the kit-note line (l.3134-3136), and the vector. The kit note's "highest suffices" weakens the no-override case. See M-2. |
| N-1 to N-9 | **fixed** | N-1/N-2/N-3 l.1361-1389; N-4 l.4980-4983; N-5 l.3108-3124; N-6 l.3088-3091 and l.4936-4939; N-7 l.3093-3095; N-8 l.3157-3162; N-9 l.2739-2743. The Q1 wording is fixed (l.5119-5121). |

## Important

### I-1. The floor exists only when the owner happens to give a card, so with no card a stolen child is re-issued from index 0.
**Section:** §5c retired-index rule and "The other length" (l.3080-3156); §7 create l.4097-4113; §9 Q25 note (l.5291-5311); the sibling question (§7 l.4013-4031).
**Defect:** The floor's sources are:
- `--retire-child`, which comes from a kit note;
- a card given with `--sibling` or `--bundle-card`.

Nothing requires either. The sibling question is mandatory, but it asks about cards **on these origin paths** and can be answered with `--no-other-cards-on-these-paths`. A new set on new paths or rounds answers it truthfully with no card. `--bundle-card` is optional. So:
- The "latest card carries the whole history" and "a later `create` given only that card as `--sibling` passes over every child stolen before it" claims (l.3095-3099; Q25) hold only if the owner remembers to give that card, even though no rule asks for it.
- The r27 other-length refusal (l.3146-3156) fires only when *some* card of the other length is given. The same failure with no card at all is left open.

This is the r26/r27 kit-note-lost scenario again, and it is the likelier variant, since the owner does not have to pick the wrong card, only to give none.
**Failure scenario:**
1. Parent A. Set S1's hot child A/24/0 is stolen. The replacement R1 takes A/24/1, and the kit note naming 24/0 is later lost.
2. Years later, the owner makes a new, unrelated vault on fresh rounds. They answer the sibling question with `--no-other-cards-on-these-paths`, which is true, and give no `--bundle-card`.
3. The floor is empty. Child 24/0's letter is free on the new card, so the search takes 24/0. That is the thief's key, now the vault's hot seat and cheap wallet, and `pk(X)` spends slot 0 at once. `create` prints nothing about retirement.

**Fix:** Make the hot-child history a mandatory question, like the sibling question. It generalises and replaces the other-length refusal. For every `--hot-child <L>:<len>` search, `create` refuses unless at least one of these holds:
- a floor source at this parent and length exists (a given card whose child entry names `<L>` at `<len>`, confirmed or unconfirmed per N-5, or a `--retire-child <L>/<len>/…`);
- `--no-retired-child <L>/<len>` attests that no child of seed L at this length was ever issued to an `mr` hot seat or retired.

The refusal says "give your newest card with a hot child of seed <L> (`--bundle-card`), or `--retire-child` from your kit notes, or attest `--no-retired-child <L>/<len>`". The first set on a parent then pays one attestation, and every later set must name its history. Add the vector above: refused with no card, passes with `--bundle-card R1` and takes 24/2 or higher.

### I-2. A card made with `--hot-on` (above all with `--hot-on-lower`) carries an index below the floor, so the "latest card" can again re-issue a stolen child.
**Section:** §5c `--hot-on` (l.3036-3054) and floor rule (l.3093-3107); Q25 note.
**Defect:** With `--hot-on` there is no search (l.3093-3095). The new card's child entry is therefore the `--hot-on` card's index, whatever the floor was. `--hot-on-lower` exists precisely to issue a card whose index is **at or below** another given card's child index or a **retired** index. That card is the newest card, the one the owner is most likely to give alone later, yet its 4-bit index does not cover the history the tool was just shown. The monotone guarantee holds only for cards the search made. The spec states it without that condition (l.3095-3099, "the latest card carries the whole history"; Q25 "by construction"), and nothing is printed to warn that the new card is an unsafe floor source.
**Failure scenario** (the r27 I-2 vector, extended):
1. T's hot child A/24/2 is live on phone P2. P1's A/24/5 is stolen. U is made with `--sibling T --retire-child A/24/5` and takes 6 or higher.
2. The owner then makes vault V on phone P2: `--hot-on T --hot-on-lower T`, with `--sibling U` and `--retire-child A/24/5` given. The retired-index refusal is overridable here, since the index at issue, 2, is only *at or below* a retired one. V's child entry is A/24/2.
3. The kit note is lost. Years later the owner makes W with `--sibling V` alone ("my newest card"). The floor is 2, so the search takes 3, 4 or **5**. If 3's and 4's letters are taken on W, it takes 5: the stolen P1 key.

Plain `--hot-on` without `-lower` does the same whenever the owner gave no higher card (see I-1).
**Fix:** Pick one of these.
- (a) Refuse `--hot-on-lower` whenever the floor comes from a `--retire-child` above the `--hot-on` child, with no override. A known theft above a live device means that device must move to a new child above the floor.
- (b) Keep the override, but have `create` print on screen and into the kit notes: "set <new id>'s hot child <len>/<i> is below the floor <f> of seed <L>: never give this card alone as a history source; give set <floor card id>, or `--retire-child <L>/<len>/<f>`".

In both cases, qualify the "whole history" claims in §5c and Q25 with "for a card whose child the search chose". Add a vector with steps 1-3.

### I-3. The lost-device recipe assumes one hot child per device. A second child on the same device makes destination (a) a thief-spendable card.
**Section:** §7a "Hot device lost or stolen" (l.4931-4990), destination (a) (l.4973-4975); §5c "One hot device on several sets" (l.3027-3035).
**Defect:** The recipe says "treat the hot child X as the thief's", singular. It defines compromised cards as those "on which X fills the hot seat". Destination (a) is "a member of another card already in every kit, where X fills no seat". Nothing in `mr` stops an owner from loading a **second** hot child on the same phone. Every set made without `--hot-on` gets its own child by the search, and phone wallet apps hold several wallets. The floor print (l.3122-3124) only *suggests* `--hot-on`, and only when an index is skipped. The kit notes record which sets share a device only for `--hot-on` sets (l.3032-3033). So after the loss, the recipe neither labels that other card compromised nor excludes it as a destination.
**Failure scenario:**
1. The owner has spending set S (child A/24/0) and vault V (child A/24/1). They were made separately, without `--hot-on`, and both children are loaded as two wallets on one phone.
2. The phone is stolen. The owner follows §7a for X = A/24/0. S is labelled COMPROMISED. V is "another card already in every kit, where X fills no seat", so it is destination (a).
3. `mr address` on V gives slot 0 with every guardrail green. The funds land where `pk(A/24/1)` spends. The thief holds that child too, and takes them.

**Fix:**
- In step (0), read "every hot child whose words were ever on the lost device (or on any device or cloud backup synced with it)", not "X", and apply the compromised definition and step (3) to each.
- Destination (a) requires that the card's hot child was never on the lost device.
- `create` prints beside the child's words "load this child on a device that holds no other `mr` hot child; to share a device between sets use `--hot-on`", and asks for a device name that it prints into the kit notes per child ("child A/24/1 is on device <name>"). The recipe can then list every child on the lost device from the kit notes.

## Minor

### M-1. The other-length vector contradicts the rule it tests: the length-switching replacement R is itself refused.
**Section:** §5c "The other length" (l.3137-3156) and its vector (l.3187-3196); §7a step (3) (l.5004-5010).
**Defect:** §7a step (3) makes every replacement "with the old card as `--sibling`". The second other-length rule refuses a `create` whose `--hot-child <L>:<len>` has no floor source at `<len>` "while some given card's child entry names <L> at the other length". R is `--hot-child A:12 --retire-child A/24/5`, with the old 24-word card given. It has no floor source at 12, since a `--retire-child` of the other length is not one, and the old card names A at 24. So R is **refused**. The vector says R "takes 12/0". In practice, every length-switching replacement, the case the rule was written for, hits a refusal whose text ("a 12-word child of seed A may have been retired") does not fit a first 12-word child. The only way through is `--no-retired-child A/12`, which the vector never mentions.
**Failure scenario:** One port implements the rule as written and fails the vector. Another passes the vector by exempting `create` when a `--retire-child` of the other length is present, and so skips the refusal in the case where the old 12-word history really was lost.
**Fix:** Give R `--no-retired-child A/12` in the vector (and in the §7a step (3) text for a length switch), and pin the refusal without it. Alternatively, adopt I-1's general rule, under which this case is simply "no floor source at 12, attest or give one".

### M-2. "The highest of each length suffices" in the kit notes drops the no-override guard for lower stolen children.
**Section:** §5c kit notes (l.3131-3134); `--hot-on` refusals (l.3036-3054); §7a step (3).
**Defect:** `--hot-on` to a child that `--retire-child` **names** is refused with no override. One merely **at or below** a retired index is overridable with `--hot-on-lower`. The kit notes tell the owner to pass only the highest retired child per length. After two thefts (24/0, then 24/1), the owner passes only `--retire-child A/24/1`. `--hot-on S1` (S1's child is 24/0, the first thief's key) then falls into the overridable case, and its override message says "if that device is live and in your hands, pass `--hot-on-lower`". The r27 M-4 "never pass `--hot-on S1`" line is printed only when S1 is given *and* its child is named retired, which it no longer is.
**Failure scenario:** The owner, sure that "the phone of S1" is the one they still use (the two thefts were years apart), follows the override text. The new set's hot seat is the first thief's key.
**Fix:** Tell the owner to pass **every** retired child. The floor needs only the highest, but the no-override `--hot-on` guard and the "never pass `--hot-on <id>`" line need each one. Alternatively, make `--hot-on` to any child at or below a *retired* index (as opposed to a sibling's live index) a refusal with no override.

### M-3. The no-cold-owner-key warning tests "any row" and admits short locks, so it passes sets where r27 I-1's own rules leave only a race.
**Section:** §5c l.3311-3334; §7 l.4148-4153; against §7a destination rule (l.4955-4990).
**Defect:** The warning is suppressed when some non-hot path, **at any row**, is satisfiable by owner cold seeds with no lock beyond the short-delay threshold (about 2016 blocks). Two problems:
1. **Any row.** Since r27 I-1, no row of a compromised card is a destination. A cold path that exists only at a hot-off row therefore helps only UTXOs already at that row. It cannot sweep a slot-0 UTXO, whose member lacks it, and it is no longer a place to sweep to. The test must be per row with the hot path on: that row itself needs an owner-cold path.
2. **Short locks.** A cold path under `older(1000)` does not beat `pk(X)`, which spends now. For a UTXO younger than the lock, the only recovery is again a race. The warning text says "no cold owner key you can use alone **now**", which a short lock contradicts. For `after()`, "beyond the short-delay threshold" has no stated reference point, since the value is absolute.

**Failure scenario:** A template in which slot 0 turns the cold owner branch off (the hot path and the heir's only), and slot 3 has the cold branch. Alternatively, a template whose only owner-cold branch is `and_v(v:pk(A),older(1000))`. The warning is silent. After a theft, every young slot-0 UTXO can only be raced for.
**Fix:** Test each row where the hot path is on. Warn unless that row has a path of owner cold seeds with **no** lock. If short locks stay admitted, add a separate softer warning: "your cold path opens <n> blocks after each deposit: younger deposits can only be raced for". Define the `after()` reference (the row's receivable start). Add vectors for both cases.

### M-4. The TLV-card seating factor counts per seat, which includes seatings the TLV rules out, so the K! refusal fires early.
**Section:** §5c l.2804-2812; §7 l.4581-4585.
**Defect:** The factor is "for each seat … the number of given seeds of its letter whose fingerprint is no seat's", multiplied **per seat**. The TLV says whether two such seats share a seed:
- **Equal fingerprints at seats 3 and 4** mean one seed. §7 notes that three seeds may fill ten placeholders, so this is allowed. Only 3 seatings are possible.
- **Different fingerprints** mean two different seeds. Only 3 × 2 = 6 seatings are possible.

9 is never the true count. The spec already trusts fingerprints for exclusion here ("a seed whose fingerprint is another seat's is no candidate"), so trusting them for this equal-or-distinct relation is consistent.
**Failure scenario:** An heir with 5 candidate seeds for two C seats with distinct TLV fingerprints has 20 possible seatings, under the default bound of 24. `export` counts 25 and refuses, telling the heir to raise K. That is needless friction in the recovery path, and two ports that count differently disagree on refusal.
**Fix:** Count per letter, by TLV fingerprint class. For k distinct unmatched fingerprints of one letter and n candidate seeds, the count is n!/(n−k)!, and seats sharing a fingerprint share a seed. Revise the vector:
- distinct fingerprints: 6, then 12, then 20 (emitted), then 30 (refused);
- equal fingerprints: 3, 4 and 5.

### M-5. A card where X fills a *cold* seat (`--hot-cold-seed`) is neither compromised nor swept by the recipe.
**Section:** §7a "Hot device lost or stolen" (l.4931-4955); §5c hot/cold guardrail (l.3008-3026).
**Defect:** `--hot-cold-seed` admits a hot seed on a seat of another given card, where "compromise of this device lowers every quorum it sits in". The recipe treats only cards where X fills the **hot seat** as compromised, plus cheap-wallet-only cards (steps 2-3). A card where X fills a cold seat is excluded as destination (a), which is correct, but nothing tells the owner to move its funds. Its quorum has just dropped by one key, for example 2-of-3 to 1-of-2 against the thief plus any one other compromise.
**Failure scenario:** After the theft, the owner sweeps the hot-seat cards and leaves a 2-of-3 cold vault in which X fills one seat (made with `--hot-cold-seed`). A later compromise of any single other seat empties it.
**Fix:** Add a class to step (0): "a card on which X fills any other seat is **degraded**: move its funds, by a path that does not need X, to a destination per step (1) before its next deadline". Also have `create` print, beside the `--hot-cold-seed` warning, a kit-note line naming that card so the recipe can find it.

## Nit

- **N-1 (§7 presets l.3960-3964; Q4).** "A template's length changes across epochs only with an `after()` value's digit count" is false. Every placeholder carries the member's `/<c;c+1>/*` with `c = 2·(S·e + s)` (§5 l.1780-1790), so length also grows with e and s. The bound still holds, because `c` is monotone in e and every slot is checked at the last epoch. Give that reason. Also state the form measured: Jade measures whatever `descriptor` string the host sends (`register_descriptor.c`, `rpc_get_string` into `script[512]`). `mr`'s figure assumes the policy form with keys in `datavalues`. A host that inlines xpubs reaches 512 at about four keys. Say so in the warning ("as a BIP 388 policy with keys passed separately").
- **N-2 (§7 l.4376-4381, l.4407-4409).** The "if the hot device of child <len>/<i> … was ever lost … rerun with `--compromised`" reminder prints on **every** `member`/`address` run on every hot-seat card. That includes the replacement set's cards that §7a step (1)(b) and step (4) send the owner to, while the owner is mid-recovery. A line that always prints is soon ignored. Print it once per run as a single short line, and not at all when the run's output is a destination for a sweep in progress (for example, with a new `--sweep-destination` acknowledgement). Alternatively, put it only in the kit notes and the card label.
- **N-3 (§5c l.3146-3156).** The other-length refusal fires on "some given card's child entry names <L> at the other length", without N-5's parent confirmation. A co-signer's card whose child entry is another seed of letter A, which confirmation can disprove, triggers a spurious refusal. Apply N-5: a disproved entry does not trigger it, and an unconfirmed one does, with the unconfirmed print.
- **N-4 (§5c l.3093-3095, l.3146).** "With `--hot-on` there is no search, so neither rule applies" leaves open whether the other-length refusal (a `create` rule, not a search rule) applies to a `--hot-on` create. State it. It should not apply, since `--hot-on` takes an existing child.
- **N-5 (§5c l.3036-3054).** The `--hot-on` refusal counts "at or below" a given card's index, **including equal**. A second card already sharing the same child through an earlier `--hot-on`, given as `--sibling` but not named by `--hot-on`, triggers "at or below set <id′>'s hot child" and "this is the thief's key" for the same live key. Treat an equal index of the same child as "name it with `--hot-on` too", with its own message.
- **N-6 (§5c l.3153-3156).** `--no-retired-child <L>/<len>` beside a given card whose child entry names `<L>` at `<len>` has no meaning, since a floor exists. Say it is refused (like beside `--retire-child`), so the kit notes never record an attestation that contradicts a card.
- **N-7 (§7 `mr current`).** `current` suggests a receiving epoch, but it has no `--compromised` and no reminder. On a compromised card, that suggestion is the first step toward a receive address. Add it to the verbs that print the reminder, or state that `current` prints no address and so needs neither.

## Checks with no finding

- **Compromised-card destination order.** The sequence (a) another card, (b) the new set once in every kit, (c) a waypoint is consistent with "Moving to a new set" (l.4888-4891) and "Migration, step by step" (l.4869-4875). The "race goes to (a) or (c)" rule matches r27 N-4. `export`'s `importdescriptors` output is already `"active": false` (l.3688, l.4666), so a watch-only wallet made from a compromised card hands out no receive addresses.
- **`--compromised` surface.** `member` refuses without `--for-spend` and runs as a sweep source with it. `address` refuses every row. Both synopses list the flag, and step (0)'s label names it. It needs no wire change and keeps "`mr` keeps no state".
- **Floor rule vectors.** In the two-theft vector (floor 1, takes ≥ 2) and the r27 I-2 vector (floor 5, U ≥ 6, W never 5), I traced the arithmetic under the new rule and it is correct. The `--hot-on S1` / `--hot-on-lower S1` illustration in the two-theft vector follows the refusal text.
- **Several `--hot-on` sets after a theft** (l.5017-5021). A later replacement's `--hot-on <first new set>` names X′, which is above X, so the refusal does not fire, as the text says. `--retire-child X` keeps X refused.
- **Jade constants.** Verified against Jade master, above.
- **Status block** (l.496-546). It lists every r27 item and marks the fold "not re-reviewed". C1 and I1 are untouched, as held.

## Simplification (not a finding)

The flags interact because the design has two index sources (search, `--hot-on`), two lengths, two history sources (cards, kit notes) and an override for each seam. A smaller design that keeps the owner rulings (a BIP-85 child of a cold seed, the first free-letter index in 0 … 15, no extra ms1 plate):
1. **One index space per parent, across both lengths.** The floor is the highest child index that any given card or `--retire-child` names for seed L, **at either length**. The search takes the first free-letter index above it, at the requested length. That removes the other-length rules, the unrecorded-length kit note and the other-length vector. The cost is at most 16 hot children per parent in total, not 32, and exhaustion still means another parent.
2. **Mandatory history question** (I-1): every `--hot-child` search needs a floor source (`--bundle-card <newest hot card of L>` or `--retire-child`) or the one-time attestation `--first-hot-child L`. `--no-retired-child` goes away.
3. **`--hot-on` may name only a card whose child is at the floor**, meaning the highest known for L. Anything lower is refused with no override: a live lower device moves to a new child. `--hot-on-lower` goes away, and every card the tool issues has index ≥ its inputs' floor, so "the newest card carries the whole history" becomes true (I-2).
4. **Retirement = issuance.** With 1-3, every earlier child is below the newest card's index, so `--retire-child` is needed only when the newest card itself is unavailable. Keep it as the rare fallback, and state that it and the card are the same kind of input.
5. **One device, one child** (I-3): the kit notes record a device name per child, and the lost-device recipe keys on the device: every child on it, and every card any of them fills (hot seat means compromised; another seat means degraded).
6. Keep `--compromised` as the single post-loss declaration. `--child`, `--word1` and `--accept-typed-letter` are export and seat-letter plumbing, not hot-child machinery, and stay as they are.

The net hot-child surface is `--hot-child`, `--hot`, `--hot-on`, `--retire-child` (fallback), `--first-hot-child` and `--compromised`. `--hot-on-lower`, `--no-retired-child` and both other-length rules go away, and the monotone claim holds without qualification.

Critical: 0, Important: 3, Minor: 5, Nit: 7
