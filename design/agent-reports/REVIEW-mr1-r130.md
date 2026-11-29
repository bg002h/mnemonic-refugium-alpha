# REVIEW-mr1-r130 — journeys round 4, r129 re-check and sweep

## Scope

- **r129 re-check.** I checked commit 1463ecbb (`git diff 71193bc1..1463ecbb -- design/SPEC_refugium_mr1.md`) against every item of `design/agent-reports/REVIEW-mr1-r129.md`, then looked for new problems the diff introduced.
- **Whole-fold sweep.** I also read `git diff 413a4d93..1463ecbb -- design/SPEC_refugium_mr1.md`, the whole journeys round 4 fold (R4-2, R4-14, R4-17, J5, J7, R4-21, Q35, Q38), looking for anything Critical or Important that earlier rounds missed.
- **Status entry.** I compared the status entry with the body.
- **Line numbers** are those of the spec at 1463ecbb.

Context read:
- The status entry and Build impact (L3536-3591).
- §3's `-tr` / `member --as md1` rule (L5295-5297).
- `member --for-spend`'s `--as md1` refusal (L9686).
- §5c's partially keyed vector (L7116-7139) and precedence (a0) (L7395-7425).
- §7 `--network` (L10214-10330).
- The kit notes' network line (L11345-11346).
- The re-mint note (L11347-11398).
- `upgrade`'s witness rule (L11704-11710).
- §7 `member`'s R4-14 text (L12307-12330).
- §9 Q35 and Q38.

**Settled.** The owner ruled to warn, not refuse, about the provisional purpose number (L10246-10251). The keyed-card refusal is a separate *default*. A later fold will put the purpose number on the card; nothing below argues that any text will become obsolete because of that.

## Verdicts

| r129 item | Verdict | Note |
|---|---|---|
| I-1 (refusal not scoped to path-convention cards) | **resolved** | The refusal now reads "On a path-convention card whose Pubkeys TLV keys a seat" (L10267-10268). An explicit-path card is exempt: "A card with explicit paths keyed for mainnet … is never refused so" (L10279-10280). That sentence is narrower than the rule it states (new N-2). |
| I-2 ("whatever Pr's state") | **resolved** | "while Pr is provisional" is in the body (L10269), the status entry (L3567) and Build (6) (L3587-3589). §5c's partially keyed vector (L7130-7139) no longer conflicts once Pr is registered. |
| M-1 (`--as md1` condition cited §2 and was printed as a condition) | **resolved** | The quoted text is now "(`--as descriptor`[, or `--as md1`])" (L10263). The gloss says "the bracket only for a member whose md1 form §3 allows" (L10266-10267). §3 (L5295-5297) is the only rule that restricts `--as md1` on a hand-out; L9686 applies only to `--for-spend`, which is not a hand-out. |
| M-2 (false "no spend of coins sent here" on a partly keyed card) | **resolved** | The text now reads "can sign for those seats, and no spend that needs them can be built" (L10273-10274). The new wording keeps one inaccurate qualifier (new N-1). |
| M-3 (where the refusal runs) | **resolved** | The body says "before any seat is filled" (L10269-10270), and Build (6) says "before seating" (L3587). r129's secondary suggestion, to name a build error, was not taken. That is not a defect: the read refusal next to it names none either. |
| N-1 ("never stored with this one") | **resolved** | Present in both re-mint variants (L11360, L11369). |
| N-2 ("exported for a test network") | **resolved** | Now "xpubs derived at a test network's coin type 1'" (L10271-10272). |
| N-3 (which test network) | **resolved in intent; the fix introduced new M-1** | Now "use the card with `--network <net>`" (L10274-10275), with <net> glossed as "the kit notes' network". `mr` cannot know that value. |

Counts (new): 0 C / 0 I / 1 M / 3 N

## Critical

None.

## Important

None, from either the r129 diff or the whole-fold sweep.

The sweep covered the following, and each holds:
- R4-2's two re-mint variants against `upgrade`'s witness rule.
- J7's seed-fingerprint substitution against Q38 and the hot-seat and md1 exclusions.
- J5's epoch-0 text against §6.
- R4-14's twice-run heir test against §7a's "cannot be told" recipe.
- R4-17's passphrase wording at all four sites.
- R4-21's warning and refusal against the read refusal, (a0) and the TLV wrong-network paragraph.

I also confirmed that `export` is not a hand-out verb, so leaving it out of the refusal is consistent: hand-out verbs are `member` and `address` (L5722, L10244-10245).

## Minor

### M-1. `<net>`, "the kit notes' network", is a value `mr` cannot fill

- **Where:** L10274-10275. The quoted text is "use the card with `--network <net>`", glossed as "(<net> the kit notes' network; …".
- **Why:**
  - In this paragraph, angle-bracket placeholders are filled by `mr`. For example, <Pr> is "the release's provisional number" (L10265-10266).
  - Read the same way, <net> asks `mr` to print the network from the kit notes ("network: <net>", L11345-11346).
  - `mr` never reads the kit notes. The card records no network (L12394: "the card has no network, §3"), and neither does the Pubkeys TLV (L10313).
  - So the build cannot produce this text. It will either print a literal "<net>" or guess a network. A guess of signet for a regtest card would send the user to a run that sets every plate aside.
  - r129 N-3's fix was a printed instruction to the user, not a filled value.
- **Fix:** in the quoted text, "use the card on the network its kit notes name (`--network signet`, `--network testnet` or `--network regtest`)". Then drop "<net> the kit notes' network;" from the gloss.

## Nits

### N-1. "a signer checking coin type" implies that other signers could sign

- **Where:** L10272-10274. The text is "so neither `mr` nor a signer checking coin type can sign for those seats".
- **Why:**
  - On mainnet, the keyed seat's origin is rebuilt at m/<Pr>'/0'/<k>', but its key is the TLV's 1' key.
  - A signer holding the seed derives at the stated origin, gets a different key, and does not sign, whether or not it checks coin type. The spec's own TLV paragraph says so: "origin paths with the other coin type, which signers refuse" (L10311-10312).
  - The qualifier wrongly implies that a signer which does not check coin type could sign.
- **Fix:** "so neither `mr` nor any signer given this card's descriptor can sign for those seats".

### N-2. "explicit paths keyed for mainnet" understates the exemption

- **Where:** L10279-10280. The text is "A card with explicit paths keyed for mainnet, as an upgraded md1 may be, is never refused so."
- **Why:**
  - The refusal is scoped to path-convention cards (L10267). So no explicit-path card is refused, whatever its keys. That includes a card whose explicit paths and keys carry coin type 1', read on mainnet.
  - That case gets the coin-type warning instead (L10318-10323).
  - "keyed for mainnet" suggests that a test-keyed explicit-path card might be refused.
  - The sentence also repeats the next one's subject ("A card with explicit paths … gets no warning").
- **Fix:** merge the two sentences: "A card with explicit paths (no path-convention flag: an md1 whose paths were not the convention's, upgraded) is neither warned nor refused so, whatever its keys: its paths are on the card, and the coin-type warning below covers a mismatch (r126 N-2, r127 N-3, r129 I-1)."

### N-3. Re-mint note: "a witness of the wallet when it has such a seat" has an ambiguous antecedent

- **Where:** L11364-11371, the `upgrade` variant: "… the key of every cold seat that md1 does not key (`--keys`: …; a seat whose declared fingerprint came from its seed, §2, by its mk1 plate …, never stored with this one), a witness of the wallet when it has such a seat".
- **Why:**
  - The nearest "seat" is the parenthetical's "a seat whose declared fingerprint came from its seed". But the witness rule is about a seat the md1's Pubkeys TLV does not key (L11704-11708: "for any md1 with a seat its Pubkeys TLV does not key").
  - A reader of the printed note could conclude that no witness is needed unless the J7 case applies. The re-mint would then be refused.
- **Fix:** "a witness of the wallet when the md1 leaves any seat unkeyed (`--witness-md1`, …)".

## Status-entry consistency pass

- **R4-2 (L3538-3545):** matches the body. "never stored with this one" is not mentioned there, which is acceptable at summary level.
- **R4-14, R4-17, J7, J5:** match the body.
- **R4-21 (L3561-3571):**
  - The warning summary matches the body.
  - The refusal clause ("a card whose Pubkeys TLV keys a seat is refused a mainnet hand-out instead while Pr is provisional") is tied to path-convention cards only by "instead". It does not state the explicit-path exemption, which r129's status pass asked for.
  - This is a Nit and is not counted separately. Fix: "a path-convention card whose Pubkeys TLV keys a seat is refused …; an explicit-path card never is".
- **Build impact (1)-(8) (L3572-3590):** match the body. Build (6) carries the path-convention scope, the Pr condition and "before seating".
- **Q35 (L14579-14596):** consistent with §7's warning ("may not", L10258-10259) and with the status entry.
