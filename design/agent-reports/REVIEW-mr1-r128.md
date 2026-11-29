# REVIEW-mr1-r128 — journeys round 4, r127 re-check

## Scope

`git diff 3566bd89..350d4dee -- design/SPEC_refugium_mr1.md` (commit 350d4dee, the fold of r127), checked against every item of `design/agent-reports/REVIEW-mr1-r127.md`, then searched for new problems. Line numbers are those of the spec at 350d4dee.

Context read:
- The status entry and Build impact (L3536-3585).
- §2's J7 rule and record text (L4090-4135).
- §3's path convention and P⁺ rebuild (L4578-4632), and the `-tr` internal key and `member --as md1` (L5280-5300, L5563-5575).
- §5c (a0) seating (L7385-7410) and the extra plates (L7025-7070).
- §7 `--network`: the refusal, the hand-out warning, the other-coin-type set-aside, and the Pubkeys-TLV wrong-network paragraph (L10210-10320).
- `upgrade`'s keyed md1 rule (L11775-11815) and the kit notes' re-mint note (L11330-11395).
- *Kit plates* and *Extra plates* (L11515-11530), `member`'s card-only seat and seat check (L12235-12470), §7a step (1) (L13880-13885), and §9 Q35 (L14562-14578).

The owner has decided that a later fold will put the purpose number on the card. Nothing below argues that the warning will become obsolete.

## Verdicts

| r127 item | Verdict | Note |
|---|---|---|
| I-1 (a keyed seat is not spent at m/<Pr>'/0'/<k>') | **partly resolved; the new text is wrong in another way** | The fold now says a keyed seat's key is at m/<Pr>'/1'/<k>' (L10262-10267), which is correct. But it tells the user that such keys are "spent at m/<Pr>'/1'/<k>'". No mainnet route in `mr` does that, and §7 itself says signers refuse it. On a fully keyed card the warning also says the descriptor spells out 1', but it spells 0'. See new I-1. |
| I-2 (the re-mint note tells every kit to keep a seed) | **resolved; a Minor remains** | The seed item is gone. A J7 seat is kept "by its mk1 plate minted with that fingerprint" (L11343-11345, L11352-11354; status L3539-3540). That plate does not always exist, and r127's fallback (the record with the seed in `--seeds`) was dropped. See M-1. |
| M-1 (Q35 recorded no open question) | **resolved; a Minor remains** | Q35 now has an "Open with it" sentence (L14574-14578). In the same sentence it says the question is settled. See M-2. |
| M-2 ("engraved … kit mk1 plates") | resolved; Nit | Now "this card's mk1 plates (kit and extra) and written in its kits' origin-path lines" (L10250-10252). Some cards still have no mk1 plate: see N-2. |
| M-3 (md1 remedy without conditions) | **partly resolved** | "which can be engraved" is gone. The condition was added as "where the template allows it" (L10259), but the `-tr` rule depends on the member, not the template (see M-3). Q35's rule against engraving a mainnet card is still not scoped (N-3). |
| M-4 (`upgrade` variant's "as above" and its J7 clause) | resolved | The `upgrade` variant now spells out its own key text and J7 clause (L11350-11354). |
| M-5 (`--accept-stub-mismatch`, `--check-all-epochs`) | resolved; Nit | Both were added (L11370-11374). `--check-all-epochs` sits inside the consent-flag list, though it is not a consent: see N-4. |
| M-6 (status entry) | resolved for the listed residues | R4-2, J7's exclusions, R4-21's keyed-seat clause and Build (1) now match the body (L3538-3572). The keyed-seat clause inherits the body's flaw (I-1), and the "not decided" summary disagrees with Q35's "settles this" (M-2). |
| N-1 (misattached parenthesis) | resolved | "with `create` reading `upgrade` in the quoted texts on an `upgrade` run" now follows the list (L11380-11381). |
| N-2 (§7a "given at `create`") | resolved | §7a now reads "when this card was made" (L13883-13884), and the status entry quotes it (L3552-3553). |
| N-3 (unparsable parenthesis) | resolved | "(no path-convention flag: an md1 whose paths were not the convention's, upgraded)" (L10268-10269). |

Counts (new): 0 C / 1 I / 3 M / 4 N

## Critical

None.

## Important

### I-1. The keyed-seat clause names no real way to spend, and on a fully keyed card it misstates what the descriptor holds

- **Where:** L10262-10267, together with L10257-10261. The status entry repeats it at L3565-3566.
- **Quoted:** "On a card whose Pubkeys TLV keys a seat, that seat's key is the card's xpub, a test network's key at m/<Pr>'/1'/<k>', which signs only at that path; the warning then adds "seats @i, …: their keys are this card's test-network xpubs, spent at m/<Pr>'/1'/<k>', not 0'", and on a card that keys every seat it names that path in place of m/<Pr>'/0'/<k>'".
- **What is right:** a Pubkeys TLV on a path-convention card comes only from `upgrade` of a keyed convention-form md1 (L11778-11779). That run cannot be on mainnet (`MainnetUntilPr`, L10221-10227), and an md1 written for the other coin type is refused (L10316-10317). So the key is the one at m/<Pr>'/1'/(32·r + i)'.
- **Why the rest is wrong:**
  - **The descriptor spells 0', not 1'.** On `--network main`, P⁺ is rebuilt with coin type 0' (L4582, L4622), and every hand-out reads P⁺ (L4627-4632). The mainnet descriptor therefore pairs the keyed seat's coin-1' key with the origin [fp/<Pr>'/0'/<k>'] (L12379-12381: "the origin path the card resolves for it (§3's path convention)").
    - On a fully keyed card, the warning's remedy sentence ("this member's descriptor … which spell out m/<Pr>'/1'/<k>' for each key") would be false.
    - On a partly keyed card, the warning tells the user to keep a descriptor whose origin for those seats is the one the clause itself says is wrong ("not 0'").
    - `--as md1` carries no key TLVs (L5563-5564). A wallet that rebuilds from it with the seeds derives the 0' keys: another wallet.
  - **`mr` spends no such coin on mainnet.**
    - In `member --for-spend` and `export`, a seed for a keyed seat derives at the rebuilt 0' path. It does not match the card's xpub, so it is set aside, not seated (L7400-7408).
    - The seat's own mk1 plate, at m/<Pr>'/1'/<k>', is set aside on mainnet as "no seat of this card with `--network main`" (L10274-10280).
    - So "keep this release of `mr`" does not spend these coins either.
  - **The spec says signers refuse that path.** "On a card with a Pubkeys TLV the wrong network still derives the right scripts but origin paths with the other coin type, which signers refuse" (L10298-10300). A route "spent at m/<Pr>'/1'/<k>'" on mainnet needs a hand-written descriptor with a 1' origin in a wallet that ignores coin type (Core). `mr` prints no such descriptor, and the coordinators and signers the spec relies on refuse it.
  - **"test-network xpubs" misdescribes them.** The TLV carries no network (L10300-10301), and on mainnet `member` serialises these keys as `xpub` (L12373-12374). They are keys derived at the test networks' coin type, which is a different statement.
- **Why Important:** this is a mainnet hand-out on which the user may send real coins. The warning describes a remedy that neither `mr` nor the spec's signers can carry out.
- **Fix:** give the keyed case honest text, or a ruling.
  - (a) Default text: "seats @i, …: this card carries their keys, derived at the test networks' coin type, m/<Pr>'/1'/<k>'; this hand-out gives them the origin m/<Pr>'/0'/<k>', which their seeds do not derive, and `mr` builds no mainnet spend for them. Coins sent here can be spent only by a wallet given those keys with origin m/<Pr>'/1'/<k>' on mainnet, which signers that check the coin type refuse (§7)." On a fully keyed card, drop the descriptor/md1 remedy rather than rewriting its path.
  - (b) Ask the owner whether a mainnet hand-out from a keyed path-convention card should be refused rather than warned. The 2026-10-04 ruling covered the purpose-number warning, not a wrong coin type. §7 already treats wrong-network origins on a keyed card as something signers refuse.
  - Update R4-21 in the status entry (L3565-3566) to match.

## Minor

### M-1. The re-mint note's J7 clause names a plate that may never have been minted, and the fallback was dropped

- **Where:** L11343-11345 (`create` variant), L11352-11354 (`upgrade` variant) and the status entry at L3539-3540.
- **Quoted:** "a seat whose declared fingerprint came from its seed, §2, by its mk1 plate minted with that fingerprint".
- **Why:**
  - `create` prints a kit plate line only "for each seat any kit holds" (L11515-11517). It mints extra plates only when the creator's role lists every seed (L7025-7034).
  - A J7 seat (a `00000000` record plus a given seed, L4106-4116) can therefore have no minted plate.
  - The note's general fallback, "else its key record", gives the record's `00000000`. A re-mint from it declares a different fingerprint, so it gives a different card, not set id S.
  - J7's print forbids minting from the record ("never from the record", L4112).
  - r127 I-2's fix carried the fallback ("or its record given with that seed in `--seeds`, from the kit that holds it, never stored with this one"), and the fold dropped it.
- **Fix:** "… by its mk1 plate minted with that fingerprint, else its record with that seed given in `--seeds` at the re-mint, from the kit that holds it (never stored with this one)". Mirror it in the status entry.

### M-2. Q35 calls the question open and settled in one sentence, and "at that number" is ambiguous

- **Where:** L14574-14578. Also L10255-10256 and status L3563-3564.
- **Quoted:** "Open with it: whether a release with a registered number still reads a card made under the provisional one at that number (§7's mainnet hand-out warning says it may not; r127 M-1). The owner has since chosen to write the purpose number on the card itself (2026-10-05, a later fold), which settles this."
- **Why:**
  - "Open" and "which settles this" contradict each other. The warning cites Q35 for "may not" (L10255-10256), and the status entry summarises it as "not decided" (L3563-3564). A reader who follows the citation finds the question settled.
  - Settling it also overstates the case. Writing the number on the card is a design choice that a later fold has not yet specified. Whether a later release then reads a card at that written number remains that release's rule.
  - "at that number" can refer to the registered number or the provisional one. r127's suggested text named both.
- **Fix:** "Open with it: whether a release with a registered number reads a card made under the provisional number at the provisional <Pr>' or at the registered one (§7's mainnet hand-out warning says it may not read it at <Pr>'; r127 M-1). The owner has chosen (2026-10-05) to write the purpose number on the card, to be specified in a later fold; this question is open until then."

### M-3. "`--as md1` where the template allows it": the `-tr` rule depends on the member, not the template

- **Where:** L10258-10259, against L5292-5294.
- **Why:**
  - `member --as md1` refuses for a `UNSPENDABLE(liana)` template's members other than (0, 0), and works at (0, 0) of the same template.
  - "where the template allows it" reads as all-or-nothing per template. A `-tr` card's owner handed out (E, 1) is still told `--as md1`, which then refuses.
  - The warning is printed per hand-out, so it knows the member.
- **Fix:** Print "or `--as md1`" only when that call would succeed for this member, as r127 M-3 asked. In the spec's description: "(`--as md1` too, for a member it encodes: not a `-tr` template's members other than (0, 0), §3)".

## Nits

### N-1. "which signs only at that path" is loose

L10264. A key does not sign "at a path". The seed derives it only at that path. Fix: "which its seed derives only at that path". This folds into I-1's rewrite.

### N-2. "engraved on this card's mk1 plates (kit and extra)" assumes some exist

L10250-10251. An executor-mode heir's kit holds none (L11519-11520). A fully keyed card mints no extra plate (L781, L11779-11781). A card whose roles hold no seat plate and whose creator does not list every seed has neither kind. Fix: "engraved on any mk1 plate minted for this card".

### N-3. r127 M-3's second bullet: Q35's rule is still unscoped

Q35 says "no mainnet card may be engraved" (L14563-14564). The warning tells the user to "keep" a mainnet md1 hand-out (L10258-10259). The spec still does not say whether a mainnet md1 at the provisional <Pr>' counts as such a card. Fix: scope Q35 to `mr1` cards, or say in the warning that the md1 is kept as a record, not engraved.

### N-4. `--check-all-epochs` is listed inside the consent flags

L11362-11374: "the consent flags the run was given, of `--open-slot` … and `--heir-holds-hot-path`, each with its values, and `--check-all-epochs`, which changes the kit notes' checked-to lines". Grammatically it falls inside "the consent flags … of". It is not a consent, and it does not change the card or set id S. Fix: move it after the list ("; and `--check-all-epochs` if given, which changes only the kit notes' checked-to lines"). Build impact (1) (L3570-3572) could also name it on `KitCard`.

## Status-entry consistency pass

- R4-2 (L3538-3541) matches the body, including M-1's gap.
- R4-17 and J7 (L3549-3556) match §2 and §7a.
- R4-21 (L3560-3566) inherits I-1 and disagrees with Q35 (M-2).
- Build impact (1) and (6) match the body. N-4 notes one omission.
- No other drift found.
