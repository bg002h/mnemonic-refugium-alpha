# REVIEW-mr1-r129 — journeys round 4, r128 re-check

## Scope

This review covers `git diff 350d4dee..71193bc1 -- design/SPEC_refugium_mr1.md` (commit 71193bc1, the fold of r128). I checked it against every item of `design/agent-reports/REVIEW-mr1-r128.md`, then looked for new problems. Line numbers are those of the spec at 71193bc1.

Context read:
- Status entry R4-2 and R4-21, and Build impact (L3536-3590).
- §2's J7 rule (L4093-4140).
- §3 "On the card", the P⁺ rebuild and "Cards without the convention" (L4615-4685).
- §3's `-tr` internal key and the `member --as md1` rule (L5285-5300, L5566-5570).
- §5c: the partially keyed test vector (L7104-7139) and precedence (a0) (L7388-7452).
- §7 `--network`: the refusal, the provisional-Pr read refusal, the hand-out warning, the new keyed-card refusal and the Pubkeys-TLV wrong-network paragraph (L10213-10335).
- `upgrade`'s keyed md1 rule and *Keys* (L11789-11830).
- The kit notes' re-mint note (L11340-11395).
- `member`'s fully keyed and card-only seat text (L12248-12262, L12362-12390).
- §9 Q35 (L14573-14592).

The owner has decided that a later fold will put the purpose number on the card. Nothing below argues that any text will become obsolete because of it.

**Can a keyed card be read on mainnet at all? Yes.**
- `--network main` given "reads it as mainnet" (L10241-10242).
- Under the path convention, P⁺ is rebuilt with coin type 0' (L4625-4630).
- (a0) fills a keyed seat from the TLV with no network check, since the TLV carries none (L7388-7402, L10307-10309).
- A seed given for that seat derives at 0', does not match, and is refused (in `member`/`address`) or set aside (in `--for-spend`/`export`) (L7403-7414).
- A fully keyed card needs no inputs (L12250-12252), so `address` and `member` without `--for-spend` do reach a mainnet hand-out.

So the refusal is reachable and addresses a real hazard: a coin-type-1' key paired with a 0' origin. It does not conflict with the owner's ruling. That ruling (L10244-10248) is about the purpose number, and this refusal is about which keys the card holds, which is what the fold says (L10273-10275).

**Its scope is wrong in two ways (I-1, I-2), and one of its claims is false (M-2).**

## Verdicts

| r128 item | Verdict | Note |
|---|---|---|
| I-1 (keyed-seat warning names no real spend; wrong on a fully keyed card) | **resolved in substance; the replacement is mis-scoped** | The misleading warning clause is gone, replaced by a refusal (L10265-10275). For a path-convention card while Pr is provisional, that is correct and justified. As written, though, the refusal also covers keyed cards with explicit paths, whose keys are what the card says (new I-1), and applies "whatever Pr's state", including after registration (new I-2). One claim in its text is false for a partly keyed card (new M-2). |
| M-1 (J7 re-mint fallback dropped) | resolved; Nit | "else by its record with that seed given in `--seeds` from the kit that holds it" appears in both variants (L11352-11353, L11361-11362) and in the status entry (L3540-3541). r128's "(never stored with this one)" was not carried (new N-1). |
| M-2 (Q35 open and settled in one sentence) | resolved | "is not decided here … a later fold that will settle it" (L14585-14589), naming "the provisional number" both times. This matches the warning (L10259-10260) and status (L3564-3565). |
| M-3 (`--as md1` condition depends on the member) | **partly resolved** | The condition is now per member: "where §2 allows it for this member" (L10262). Two problems remain. The rule is in §3 (L5295-5297), not §2. And the text is printed to the user as a condition, when r128 asked for the alternative to be printed only when it applies (new M-1). |
| N-1 (loose "signs only at that path") | resolved | The sentence was removed with the rewrite. |
| N-2 ("this card's mk1 plates (kit and extra)") | resolved | Now "on this card's mk1 plates, where any were minted" (L10254). |
| N-3 (Q35's rule unscoped) | resolved | Now "no mainnet `mr1` card or mk1 plate may be engraved" (L14574-14575). §7 still paraphrases it as "no mainnet card may be engraved" (L10228-10229). That is consistent enough, so no finding. |
| N-4 (`--check-all-epochs` inside the consent list) | resolved | It now follows the list: "`--check-all-epochs` when given, not a consent but it changes the kit notes' checked-to lines" (L11383-11385). Build (1) names it (L3574). |

Counts (new): 0 C / 2 I / 3 M / 3 N

## Critical

None.

## Important

### I-1. The keyed-card refusal is not scoped to path-convention cards, so it refuses explicit-path cards whose keys are genuine and correctly pathed

- **Where:** L10265-10275, and the next sentence, L10275-10278.
- **Quoted:** "On a card whose Pubkeys TLV keys a seat, `address` and `member` **refuse** a mainnet hand-out, exit 1, whatever Pr's state: "no mainnet hand-out from this card: seats @i, … are keyed on it with xpubs exported for a test network (coin type 1'), while on mainnet `mr` derives their seeds at coin type 0' …"". This is followed by: "A card with explicit paths (no path-convention flag …) gets no warning: its paths are on the card".
- **Why the scope is wrong:**
  - The sentence's only condition is "a card whose Pubkeys TLV keys a seat". The surrounding paragraph's subject, "a path-convention card", is attached to the warning, not to this sentence.
  - `upgrade` writes keyed cards with explicit paths:
    - A keyed md1 "may be upgraded; the resulting `mr1` embeds it keyed" (L11789-11790).
    - A non-convention md1 such as a BIP 48 wallet keeps its explicit paths (L4663-4665).
    - An md1 whose explicit paths carry coin type 0' is upgraded on a test network with a warning and "keeps the md1's paths as written" (L10324-10328). That is the only way to upgrade it while `MainnetUntilPr` holds.
  - On such a card, P is read as written, not rebuilt. The TLV key (from m/48'/0'/0'/2', say) sits at its true origin, and `--network main` is the correct network for it. Its owner's mainnet hand-out has a working spend.
  - The refusal blocks it anyway, and its text is false there:
    - The keys were not "exported for a test network (coin type 1')".
    - `mr` does not derive these seeds at 0' "while on mainnet". It derives them at the card's explicit path.
  - The same card is the one the next sentence exempts from the warning because "its paths are on the card". That reason applies to the refusal too.
- **Fix:** "On a path-convention card whose Pubkeys TLV keys a seat, while Pr is provisional, …" (see I-2 for the second condition). Add: "A card with explicit paths is not refused: its keys sit at the paths it carries, and §7's coin-type warning (below) covers a mismatch."

### I-2. "whatever Pr's state" keeps the refusal after Pr is registered, when keyed mainnet cards are legitimate

- **Where:** L10267 ("whatever Pr's state") against its own justification at L10272-10273 ("this release mints no mainnet card, so the card's keys are a test network's"). The status entry (L3566-3568) gives no Pr condition.
- **Why:**
  - The spec describes behaviour after registration: "Once Pr is registered, a read with no `--network` is a mainnet read again" (L10279-10281). From then on `MainnetUntilPr` no longer blocks `upgrade` on mainnet.
  - A keyed convention md1 upgraded on mainnet then carries 0' keys. They match the rebuilt 0' origins, so its hand-outs are sound.
  - The TLV carries no network (L10307-10309), so `mr` cannot tell such a card from a provisional-era test card. "whatever Pr's state" therefore refuses every mainnet hand-out from every keyed card, permanently.
  - The fold's only reason for the refusal is "this release mints no mainnet card", which holds only while Pr is provisional.
  - §5c's partially keyed vector (L7116-7139) runs the card "and its signet twin", so the first card is mainnet. Its "`member` and `address` refuse the same way (r34 M-3)" expects the fingerprint refusal. Once Pr is registered and that vector can be minted, the new refusal would replace that text.
- **Fix:** replace "whatever Pr's state" with "while Pr is provisional (this release mints no mainnet card, so every keyed path-convention card's keys are at a test network's coin type)". If the intent was "even though the purpose-number warning is only a warning", say that instead. Mirror the condition in R4-21 (L3566-3568).

## Minor

### M-1. The `--as md1` condition cites §2 and is printed to the user as a condition

- **Where:** L10262 (inside the quoted warning text). The rule is at L5295-5297, which is in §3 (§3 runs L4173-5135).
- **Quoted:** "(`--as descriptor`, or `--as md1` where §2 allows it for this member)".
- **Why:**
  - §2 holds no such rule. The `-tr` restriction ("md1 refuses this internal key on any use site but `<0;1>`, so `member --as md1` refuses for such a template's members other than (0, 0)") is in §3.
  - This is the printed warning. `mr` knows the member and the template, so asking the user to look up a spec section is unnecessary. r128 M-3's fix asked for the alternative to be printed only when it applies.
- **Fix:** in the quoted text, "(`--as descriptor`[, or `--as md1`])". After the quote: "the bracketed alternative printed only for a member `--as md1` encodes (not a `UNSPENDABLE(liana)` template's members other than (0, 0), §3)".

### M-2. "`mr` could build no spend of coins sent here" is false on a partly keyed card

- **Where:** L10268-10270, and the rationale at L10273-10274 ("coins sent to them on mainnet would have no spend `mr` or a signer checking coin type can build").
- **Why:**
  - On a partly keyed card, only the keyed seats' keys are unspendable on mainnet. The unkeyed seats are seated from seeds at 0'.
  - §5c's own vector, `wsh(multi(2,@0,@1,@2))` keyed for `@0` only (L7116-7139), shows `@0` filled from the TLV and `@1`, `@2` from B and C. On mainnet, B and C alone satisfy the 2-of-3. `export` and `member --for-spend` seat them and sign.
  - The same holds for any policy branch (a timelocked recovery path, say) that uses no keyed seat.
  - The refusal is still a sound default. Part of the wallet would be unspendable and its descriptor misstates origins (r128 I-1). But the reason the user is shown is wrong.
- **Fix:** "… so `mr` could build no signature for those seats, and a spend that needs any of them could not be made; use the card on the network its kit notes name". In the rationale: "coins sent here would be spendable only on branches that use no keyed seat".

### M-3. The refusal's place in the run order is not stated, so (a0)'s "wrong seed" refusal can preempt it

- **Where:** L10265-10267, against (a0) at L7403-7408.
- **Why:**
  - With `--seeds` given, (a0) compares the seed's key at the rebuilt 0' path with the TLV's 1' key. It refuses with "a wrong plate, a wrong seed or a wrong passphrase; drop it or fix it".
  - The seed and passphrase are correct; only the network is wrong. The text says nothing on when the new refusal runs, while the provisional read refusal beside it says "before any output and before its paths are read" (L10235-10236).
  - The new refusal needs only the card and `--network`, so it can run before seating.
- **Fix:** add "before any seat is filled (so before (a0)'s comparison, §5c)". Also name a build error (as `MainnetUntilPr` is named, L10226) in Build (6) (L3587-3588).

## Nits

### N-1. The J7 fallback lost "never stored with this one"

- **Where:** L11352-11353 and L11361-11362: "else by its record with that seed given in `--seeds` from the kit that holds it".
- **Why:** the sentence begins "keep with this kit …". r128 M-1's text added "(never stored with this one)", which guards r127 I-2's original hazard: a kit note that leads a kit to keep a seed. "from the kit that holds it" implies this, but does not forbid copying the seed.
- **Fix:** add "(never copied into this one)".

### N-2. "xpubs exported for a test network" still describes the keys by a network the TLV does not carry

- **Where:** L10268-10269.
- **Why:** r128 I-1's last bullet noted that the TLV carries no network (L10307-10309). The fact that matters is the derivation coin type.
- **Fix:** "are keyed on it with xpubs derived at a test network's coin type 1'".

### N-3. "use the card on its test network" does not say which one

- **Where:** L10270.
- **Why:** the card does not record its network (L4636-4638). The kit notes do ("network: <net>", L11340-11341).
- **Fix:** "use the card on the network its kit notes name (`--network signet`, `testnet` or `regtest`)".

## Status-entry consistency pass

- **R4-2 (L3538-3545):** matches the body, including the J7 fallback.
- **R4-21 (L3561-3572):**
  - The warning summary matches the body.
  - The refusal clause ("a card whose Pubkeys TLV keys a seat is refused a mainnet hand-out instead, since its keys are a test network's") is narrower than the body. "instead" ties it to path-convention cards while Pr is provisional. The body has neither condition and says "whatever Pr's state".
  - Fixing I-1 and I-2 in the body brings the two into agreement. The status entry should then add the explicit-path exemption.
- **Build impact (1) and (6) (L3573-3590):** they match the body. M-3 suggests naming an error.
- No other drift found.
