# REVIEW-mr1-r127 — journeys round 4, r126 re-check

## Scope

`git diff 5c097517..3566bd89 -- design/SPEC_refugium_mr1.md`, which is one commit: 3566bd89, "Spec journeys r4: fold r126 findings". It is checked against every item of `design/agent-reports/REVIEW-mr1-r126.md`. Line numbers are those of the spec at 3566bd89.

Context read:
- The status entry and Build impact (L3536-3582).
- §2 J7 (L4095-4125). §3 P⁺ (L4618-4630). The `-tr` internal key and `member --as md1` (L5282-5295, L5555-5570).
- §5c extra plates (L7025-7060).
- §7 `--network` and the hand-out warning (L10200-10310).
- `create`'s synopsis and `--keys` (L10658-10715). The kit notes and re-mint note (L11300-11395). The *Kit plates* and *Extra plates* print lines (L11503-11517). `upgrade`'s synopsis (L11630-11655).
- §7a step (1) (L13862-13876) and §9 Q35 (L14550-14560).

The owner has decided that a later fold will put the purpose number on the card. Nothing below says the warning will become obsolete.

## Verdicts

| r126 item | Verdict | Note |
|---|---|---|
| I-1 ("no later step engraves that number") | **resolved** | The warning now says the number is on the kit mk1 plates and in the origin-path lines with coin type 1', and that nothing engraved records the mainnet paths. It names `--as md1` (L10246-10257). New M-2 and M-3 cover its wording. |
| I-2 (a future rule asserted as fact) | **resolved, a Minor remains** | "Whether a release that adopts a registered purpose number still reads this card at <Pr>' is not decided (§9 Q35)" (L10251-10253) no longer asserts the rule. But Q35 says the opposite ("Pr is frozen per version", L14552) and records no open question: see M-1. |
| M-1 (a keyed seat's paths) | **not resolved; the added reasoning is wrong** | "signing with a seed still derives each key at m/<Pr>'/0'/<k>'" (L10258-10261) names a key that is not the card's. See I-1. |
| M-2 (stderr; "this mainnet address") | resolved | "on stderr before the address or wallet", "this mainnet hand-out" (L10244-10245). Build (6) says "on stderr" (L3581). |
| M-3 (J7 print points at a line not printed) | resolved | "mint any mk1 plate of this seat with `mk encode --origin-fingerprint <fp>`, as the `mk encode` lines printed here do" (L4107-4109) no longer points at a line that may be missing. |
| M-4 (re-mint keys) | **partly resolved; new problems** | "every cold seat", "its mk1 plate where one was minted, else its key record" and "the hot seat's comes from the hot child" fix the four r126 points (L11334-11337). The added "the seed of each seat whose declared fingerprint came from it" tells every kit to keep a seed with it: see I-2. The `upgrade` variant's "as above" dangles, and that variant omits the J7 seed: see M-4. |
| M-5 (open consent-flag list) | **resolved, one flag missing** | The list is now closed (L11356-11363). All 16 named flags appear on both synopses: `create` L10662-10678 and `upgrade` L11634-11647. `--accept-stub-mismatch`, a consent on both synopses whose refusal `create` and `upgrade` raise (L4023-4026), is missing: see M-5. |
| M-6 (status entry lags) | **mostly resolved** | R4-2 now names the plate or record, the consent flags and the sibling flag, and the `create` claim is scoped to explicit paths. J7 says "record or plate". Build (1) and (4) are updated. Residues are in M-6 below. |
| N-1 (misattached parenthesis) | **not resolved** | L11348-11350 still read "with `create` reading `upgrade` in the quoted texts on an `upgrade` run (the epoch axis flags; …". The diff does not touch it. See N-1. |
| N-2 (`upgrade`'s flag-clear cards) | resolved | "(no path-convention flag, as an `upgrade` of an md1 off the convention issues)" (L10261-10263). See N-3 for its syntax. |
| N-3 ("as it was given to `create`") | **partly resolved** | The hot child label (L6655-6656) and the kit note (L11085-11086) now say "as it was given when this card was made". §7a still says "with the passphrase it was given at `create`, if any" (L13871-13872), and the status entry quotes it (L3550-3551). See N-2. |

Counts (new): 0 C / 2 I / 6 M / 3 N

## Critical

None.

## Important

### I-1. The new M-1 sentence is wrong: a seat the Pubkeys TLV keys is not spent at m/<Pr>'/0'/<k>'. For such seats, the warning's remedy fails.

- **Where:** L10258-10261, against L10287-10289 and the remedy at L10253-10257.
- **Quoted:** "The warning stands on a card whose Pubkeys TLV keys some or every seat: the addresses then come from the card's xpubs, but signing with a seed still derives each key at m/<Pr>'/0'/<k>' (r126 M-1)."
- **Why it is wrong:**
  - A Pubkeys TLV on a path-convention card was written by `upgrade` of a convention-form keyed md1. `MainnetUntilPr` refuses a mainnet run, and an md1 that writes out the convention for the other coin type is refused (L10310). So the TLV's xpubs are always the keys at m/<Pr>'/1'/<k>'.
  - Read with `--network main`, the addresses come from those xpubs, so coins sent there are locked to the coin-1' keys. A seed at m/<Pr>'/0'/<k>' derives a different key, which cannot sign for them.
  - The spec says so itself: "On a card with a Pubkeys TLV the wrong network still derives the right scripts but origin paths with the other coin type, which signers refuse" (L10287-10289).
  - For such seats the warning's remedy is therefore false:
    - `--as descriptor` pairs a coin-1' xpub with a 0' origin, which signers refuse.
    - `--as md1` drops key TLVs ("no added fingerprint or key TLVs", L5559-5560). A wallet that rebuilds from it with the seeds derives the 0' keys, which is another wallet that never sees these coins.
  - "nothing engraved records these mainnet paths" is also misleading for such seats. The path that actually holds their keys, m/<Pr>'/1'/<k>', is on their plates.
  - On a fully keyed card, the user is told that a descriptor "lets any wallet holding the seeds sign", and no wallet can sign with it.
- **Fix:** Revert the reasoning and give keyed seats their own clause. The owner's ruling to warn, not refuse, still holds. For example:

  "On a card whose Pubkeys TLV keys a seat, that seat's key is the coin-1' key at m/<Pr>'/1'/<k>', the path its plate carries. The warning then adds 'seat @k's key is the card's, at m/<Pr>'/1'/<k>' (its mk1 plate): sign for it there; this hand-out's m/<Pr>'/0'/<k>' for it is refused by signers'. On a fully keyed card, that clause replaces the descriptor and md1 remedy."

  Alternatively, have `member` and `address` give keyed seats their true 1' origin on mainnet. That is a design change, so it needs a ruling.

### I-2. The re-mint note now tells every kit to keep a seed with it

- **Where:** L11334-11338.
- **Quoted:** "so keep with this kit … the key of every cold seat (…), the seed of each seat whose declared fingerprint came from it (§2) and these: …".
- **Why:**
  - The note is printed in every kit: in a cosigner's kit, and on the sheet inside a sealed heir's bag (L11326-11329).
  - Read literally, it tells the holder to store, with their kit, the seed (ms1 plate) of every J7 seat. That puts one role's secret in another role's kit, against the kit rule and §1a's "plates that must not be stored together". It can hand a heir or cosigner signing power the template denies them.
  - It is also unnecessary. The J7 print directs every mk1 plate of that seat to be minted with `--origin-fingerprint <fp>` (L4107-4109). A re-mint given that plate declares <fp> directly, so it needs no seed. Only a re-mint from the `00000000` record needs the seed, and then through `--seeds` from the kit that holds it.
  - The status entry says "(its mk1 plate or record, never a seed)" (L3538-3539). It contradicts the body and does not mention the seed item.
- **Fix:** Replace the clause with: "for a seat whose declared fingerprint came from a seed (§2), its mk1 plate minted with that fingerprint, or its record given with that seed in `--seeds`, from the kit that holds it, never stored with this one". Update the status entry to match.

## Minor

### M-1. The "not decided" warning cites §9 Q35, which says Pr is frozen per version and records no open question

- **Where:** L10251-10253, against L14550-14552.
- **Why:** The warning sends the reader to Q35 for an undecided question. Q35 says "no mainnet card may be engraved, since Pr is frozen per version", which reads as decided (r126 I-2's point). A builder or manual writer who follows the citation finds a rule, not an open question.
- **Fix:** Add the open question to Q35: "Open: whether a release with the registered number reads a version-0 card at the provisional <Pr>' or at the registered one." Alternatively, drop "(§9 Q35)" from that sentence.

### M-2. "Engraved … on this card's kit mk1 plates and in its kits' origin-path lines": the kit notes are printed, not engraved, and some cards have no kit mk1 plates

- **Where:** L10246-10248.
- **Why:**
  - The origin-path lines are kit notes (L11379-11383). They are printed sheets, not engravings.
  - On a creator-only card, "the creator's kit still holds no mk1 plate" (L7031-7032). The number is then only on the *extra* plates, which "are not kit plates" (L7031).
  - An executor-mode heir's kit holds none either (L11508-11509).
- **Fix:** "The number is engraved on this card's mk1 plates (kit and extra plates) and written in its kits' origin-path lines, but with …".

### M-3. The md1 remedy is named without conditions: it refuses on some members and is a mainnet card the spec forbids engraving

- **Where:** L10254-10256.
- **Quoted:** "this member's md1 card (`mr member … --as md1`, which can be engraved)".
- **Why:**
  - `member --as md1` refuses for a `-tr` preset's members other than (0, 0) (L5288-5290). On those hand-outs the warning names a command that fails.
  - "which can be engraved" invites engraving a mainnet md1 at the provisional Pr. The spec says "no mainnet card may be engraved while Pr is unregistered (§9 Q35)" (L12011, L14551-14552) without limiting that to `mr1` cards.
- **Fix:**
  - Print the md1 alternative only when `--as md1` would succeed for this member. Otherwise print "(descriptor only for this member)".
  - Scope Q35's rule to `mr1` cards, or say in the warning why an md1 hand-out record is exempt.

### M-4. The `upgrade` variant's "(`--keys`, as above)" dangles, and that variant omits the J7 seed

- **Where:** L11344-11345.
- **Why:**
  - Each run prints one variant. On an `upgrade` run the `create` text is not printed, so "as above" refers to nothing the reader holds.
  - J7 applies to `upgrade` too ("`create` and `upgrade` print …", L4106). The `upgrade` variant has no counterpart to the `create` variant's J7 clause, so the two variants disagree.
- **Fix:** Spell the parenthesis out in the `upgrade` variant: "(`--keys`: its mk1 plate where one was minted, else its key record)". Add the J7 clause in its I-2-fixed form.

### M-5. The closed consent list leaves out `--accept-stub-mismatch`

- **Where:** L11356-11363.
- **Why:** `--accept-stub-mismatch` is on both synopses (L10662, L11634). It overrides a refusal that `create` and `upgrade` raise at (0, 0) (L4023-4026). A run that needed it is refused again at a re-mint from the same plates without it. The list was made closed, so the omission is now normative.
  - `--check-all-epochs` (L10667, L11640) is not a consent, but it changes the kit notes' "checked to epoch <c>" lines (L11310-11314). A re-mint without it prints different notes.
- **Fix:** Add `--accept-stub-mismatch` to the list. Either add `--check-all-epochs` among the inputs to keep, or say the re-mint's kit notes may differ in those lines.

### M-6. Status entry residues

- **Where:** L3538-3539 and L3551-3553.
- **Why:**
  - R4-2 says "never a seed", but the body adds the J7 seed (I-2).
  - The J7 sentence still lacks the exclusions that r126 M-6 asked for: an md1's declared `00000000` is kept, and the hot seat is excluded (body L4111-4115).
  - The R4-21 sentence says nothing of the keyed-card clause (L10258-10261) that the body added.
  - Build impact (1) does not name the J7 seed or plate item.
- **Fix:** After I-1 and I-2 are fixed, align R4-2, J7, R4-21 and Build (1) with the body.

## Nits

### N-1. r126 N-1 is still open: the misattached parenthesis

L11348-11350: "with `create` reading `upgrade` in the quoted texts on an `upgrade` run (the epoch axis flags; …". The fix is r126's: "the rest being the inputs the kit knows (the epoch axis flags; …), with `create` reading `upgrade` in the quoted texts on an `upgrade` run".

### N-2. §7a still says "the passphrase it was given at `create`"

L13871-13872. A compromised card that `upgrade` minted got its passphrase at `upgrade`. Match the label and kit note: "with the passphrase it was given when the card was made, if any". Update the status quote at L3550-3551 too.

### N-3. "as an `upgrade` of an md1 off the convention issues" is hard to parse

L10262-10263. "issues" ends the clause as a verb and reads as a noun. Fix: "(no path-convention flag: a card that `upgrade` issues from an md1 off the convention)".
