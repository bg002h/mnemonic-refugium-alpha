# REVIEW-mr1-r126 — journeys round 4, R4-21 ruling and Minors fold

Scope: `git diff 1099244d..5c097517 -- design/SPEC_refugium_mr1.md`. The range has two commits:
- 2dae0e82 applies owner ruling R4-21. It replaces the mainnet hand-out refusal with a warning.
- 5c097517 folds r121's M1-M9 and N1-N7, and r125's M-1, N-1 and N-2.

Line numbers are those of the spec at 5c097517.

Context read:
- §3: the path convention, "On the card", *Cards without the convention*, the version field and the versioning rules (L4185-4205, L4568-4700).
- §2 J7 (L4085-4125). The fingerprint-disputed and foreign-plate rules (L5430-5515).
- §5c: the kit rule, *Heir card modes*, extra plates and the hot child label (L6640-6660, L6905-7100).
- §7 `--network` (L10200-10295), *Input and output* (L10406-10440), the kit notes and re-mint note (L11300-11372), and the *Kit plates* and *Extra plates* print lines (L11486-11505).
- `member` (L12195-12320), §7a (L13850-13860) and §9 Q35 and Q38 (L14536-14575).
- The status entry and Build impact (L3536-3580).

## Verdicts

| Item | Verdict | Note |
|---|---|---|
| R4-21 owner ruling (warn, not refuse) | **applied, but the text has errors** | The verbatim quote is intact (L10236-10240). The verbs now warn and never refuse (L10233-10235). The status entry (L3557-3560) and Build (6) (L3578) match the text. Two of the warning's factual answers are wrong or unsupported: see I-1 and I-2. |
| r121 M1 (the J7 print gives no plate remedy) | resolved | The print now ends with the `mk encode … --origin-fingerprint <fp>` remedy (L4103-4106). New M-3: in some runs no such line is printed. |
| r121 M2 (the plate case, the md1-declared case, the hot seat) | resolved | The rule now covers a "record or plate". An md1's declared `00000000` is kept as declared, and the hot seat is excluded (L4100-4113). The rule is gated on the Fingerprints TLV. |
| r121 M3 (Q38) | resolved | The parenthetical sits in the description, outside the closed ruling (L14571-14572). |
| r121 M4 (the refusal leaves `mr address --network main` as a dead end) | overtaken | The ruling removes the refusal. The explicit-path half is covered by "A card with explicit paths … gets no warning" (L10252-10254). |
| r121 M5 (the re-mint variant is chosen by verb) | resolved in §7, a residue in the status entry | The `upgrade` variant no longer claims `create` cannot rebuild the card. Its rationale is now scoped to cards with explicit paths (L11334-11337). The status entry still says "since `create` cannot rebuild an upgraded card" (L3540-3541): see M-6. |
| r121 M6 (consent flags) | resolved, a new Minor | The consent flags are added (L11346-11349). The list is open-ended: see M-5. |
| r121 M7 (re-mint versus the J7 fingerprint) | resolved, a new Minor | The note now asks for "the key of every seat as its kit mk1 plate" (L11325-11327). Some seats have no such plate: see M-4. |
| r121 M8 (passphrase texts) | resolved | The hot child label (L6650-6655), the kit note (L11076-11077) and §7a (L13857-13858) now agree. New N-3 covers `upgrade` runs. |
| r121 M9 (exit-code item settled without the owner) | *default* | The status entry says "(*default*; the fix list left code or manual to the owner)" (L3561-3563). That is accepted. |
| r121 N1, N2 | handled by r122-r124 | Checked: neither the `member` `--heir-holds-hot-path` wording nor "the owner's cold seed and the hot device spend at once" remains. |
| r121 N3 (stray substitution parenthetical; one-slot placement) | resolved | "with `create` reading `upgrade` in the quoted texts". The one-slot text now sits with the slot table. New N-1 covers the parenthesis this moved. |
| r121 N4 (`--sibling-keys`) | resolved | L11350-11351. |
| r121 N5 (checklist wording) | resolved | L4473-4474. |
| r121 N6 (typed numbering and TLV gate for J7) | resolved | L4100-4103. |
| r121 N7 ("given here") | resolved | |
| r125 M-1 (Build (5)'s second vector) | resolved | "at the first receivable epoch e ≥ 1, where its lock is D(e − 1)" (L3577-3578). |
| r125 N-1 ("changes another unit") | resolved | "e.g. `scale:-1` on an `older()`" (L3575). |
| r125 N-2 (the clamp case; "meets it") | resolved | "(and `--open-slot` where that lock clamps to its kind's minimum, which opens the path …)" and "meets the deadline guardrail" (L5786-5795). |

Warning claims checked and found sound:
- The `mr1` card does not record Pr. A path-convention card sets the flag, carries no origin path, and the decoder rebuilds the paths (§3 "On the card", L4604-4613).
- This release mints no mainnet card. `MainnetUntilPr` (L10214-10220) refuses it, so no mainnet mk1 plate line is ever printed.
- A test network's plates carry coin type 1' (L4575-4576).
- `mr member … --as descriptor` exists (L12201). Through P⁺ it carries the real paths (L4618-4624).
- A card with explicit paths needs no Pr warning. Its paths are on the card, and a flag-clear card whose paths are the convention written out is refused (L4656-4665).

Counts (new): 0 C / 2 I / 6 M / 3 N

## Critical

None.

## Important

### I-1. "No later step engraves that number" is false: the kit's mk1 plates and every kit's notes carry `<Pr>'`

- **Where:** L10242-10246.
- **Quoted text:** "No later step engraves that number for these mainnet keys: the `mr1` card records only that its keys follow the path convention, not the number, and this release mints no mainnet card or mk1 plate (a test network's plates carry coin type 1')."
- **Why it is wrong:** The card behind a mainnet hand-out was minted on a test network, the only kind this release mints, and its kits record the number:
  - Every kit mk1 plate is minted from the `mk encode … --origin-path "P"` line that `create` prints (L11490-11496), with P = `m/<Pr>'/1'/<32·r + i>'`.
  - Every kit's notes print "seat @<i> (letter <L>): origin path m/<Pr>'/<coin>'/<32·r + i>'" with "Pr's number written out" (L11365-11368).

  So the number is engraved by a step of this flow. What no step records is the mainnet path, coin type 0'. The qualifier "for these mainnet keys" makes the sentence literally defensible, but Brian asked "whether or not the purpose number is going to be engraved". The text tells a reader with an engraved kit that the number is nowhere, when it is on every one of their mk1 plates. It also omits the one way to engrave the mainnet paths themselves: `member --as md1`, read on mainnet, is an md1 card with explicit `m/<Pr>'/0'/…` origins (P⁺, L4618-4624), and `mk encode --from-md1` mints plates at those paths.
- **Fix:** Reword the first half. For example: "The number <Pr> is engraved only inside this card's test-network paths (its kit mk1 plates and the kit notes' origin-path lines, m/<Pr>'/1'/…). The card records no number, and nothing this release mints records these mainnet paths m/<Pr>'/0'/…". In the remedy, add "or engrave this member's md1 (`mr member … --as md1`), which carries those paths" beside the descriptor.

### I-2. "A release that adopts a registered purpose number derives other paths from this card" states a future rule the spec never states, and §9 Q35's freeze suggests the opposite

- **Where:** L10246-10248, against §9 Q35 (L14536-14538) and §3's version field (L4194-4197).
- **Quoted text:** Warning: "A release that adopts a registered purpose number derives other paths from this card and will not find coins sent here". Q35: "until then Pr is a placeholder and no mainnet card may be engraved, since Pr is frozen per version". §3: "this release writing **version 0**, the value of the format this spec calls v1".
- **Why it is wrong:** The spec never says what a release with the registered Pr does with a version-0 card.
  - If Pr is frozen per version, as Q35 says, any reader of a version-0 card applies version 0's Pr, the provisional one. A later release that writes a new version would then still derive these addresses, and "will not find coins sent here" is false.
  - If instead the registered release keeps writing version 0 (§3 calls version 0 "v1", and Q35 needs Pr "before v1"), then version 0's Pr is not frozen until registration. Every test-network card made now changes its keys, and that rule is stated nowhere. Test vectors and §3's frozen list need it too.

  This is the factual core of the answer to Brian's second question ("whether or not that is sufficient to spend funds should a formal purpose number be adopted"). It is asserted as fact without a governing rule. The error is on the conservative side (keep more), so funds are not directly at risk. But a builder or manual writer will copy the claim, and it may be false.
- **Fix:** Decide in §3 and §9 Q35. Recommended: "Pr's provisional value is not frozen: a release with the registered number reads every version-0 card with it, so a card made before registration gives other keys after it". This matches the no-mainnet-card rule. Cite that sentence from the warning. Otherwise soften the warning to "a release that adopts a registered purpose number may derive other paths from this card; nothing promises that it reads this card with <Pr>".

## Minor

### M-1. On a card whose Pubkeys TLV keys a seat, the warning's paths and premise are wrong

- **Where:** L10241-10252, against L10283-10287.
- **Why:** A path-convention card can carry a Pubkeys TLV, written by `upgrade` of a convention-form keyed md1 (L4659-4661). It was minted on a test network, so its keyed seats' xpubs are the coin-1' keys. Read as mainnet, the TLV "still derives the right scripts but origin paths with the other coin type" (L10283-10284):
  - The descriptor's `m/<Pr>'/0'/<k>'` for those seats names a path whose key is not the TLV's, so a signer refuses it.
  - On a fully keyed card the addresses do not depend on Pr at all, so "a release that adopts a registered purpose number … will not find coins sent here" fails there too.
- **Fix:** Scope the warning to seats the Pubkeys TLV does not key, and give a fully keyed card no Pr warning. Alternatively, add "(seats the card's Pubkeys TLV keys are at the coin type their keys were exported at, 1')".

### M-2. The warning's stream is unspecified, and "this mainnet address" fits only `address`

- **Where:** L10241 ("The warning, printed before the address: 'warning: this mainnet address …'").
- **Why:**
  - `member` without `--for-spend` hands out a wallet, `--as descriptor|md1|policy`, not an address.
  - The text says "before the address" with no stream. The spec has no general stderr rule for warnings (*Input and output*, L10406-10440), but its machine-read outputs are taken from stdout: `--as descriptor` JSON for `importdescriptors`, and an md1 string. A warning on stdout corrupts them.
- **Fix:** "printed on stderr before the output", and "this mainnet address or wallet uses …".

### M-3. The J7 print points at an `mk encode` line that `create` does not always print

- **Where:** L4103-4106 ("mint the seat's mk1 plate from the `mk encode` line printed here"), against L11490 ("one line per seat any kit holds") and §5c's extra plates (L7016-7024).
- **Why:** `create` prints a seat's plate line only when some kit holds that seat's mk1 plate, or when the creator lists every seed and extra plates are minted. Consider a seat whose seed every role lists, on a card where the creator does not list every seed and there is no helper. Example: creator lists A, B and the heir lists A, C. Seat A then gets no kit plate line and no extra plate. The J7 seat is exactly such a seat, filled by a given seed, so the print names a line that is not there.
- **Fix:** Print the `mk encode … --origin-fingerprint <fp>` line inside the J7 print itself. Alternatively, end it with "(the kit plate or extra plate line for seat @i, if one is printed)".

### M-4. "the key of every seat as its kit mk1 plate" names plates that may not exist and a key `--keys` does not take

- **Where:** L11325-11327, and the `upgrade` variant L11333-11334.
- **Quoted text:** "the key of every seat as its kit mk1 plate (`--keys`; a plate carries the fingerprint the card declares, and a seed never supplies a cold seat's key)".
- **Why:**
  - A seat whose seed every kit lists has no kit mk1 plate. On a creator-only card (the creator lists every seed) there are none at all, and that seat's only plate is an *extra* plate, which "is **not a kit plate**" (L7027).
  - The hot seat is in "every seat", but on a re-mint it is filled from the hot child, which is listed separately ("the hot child"), not from `--keys`.
  - On a `--no-fingerprints` card the plate is `--privacy-preserving`, so "a plate carries the fingerprint the card declares" is false there.
  - The note is printed in every kit, inside a sealed heir's bag too. That bag holds only the mk1 plates of the seats the heir does not hold (L6914-6916), so "keep with this kit" every seat's plate adds plates that the bag label's "<m> mk1 plates" does not count.
- **Fix:** "the key of every cold seat as an mk1 plate of this set (its kit plate, or its extra plate where no kit holds one; it carries the fingerprint the card declares, if any), from the kits that hold them". Alternatively, scope the sentence to the plates the kit holds, plus "the other seats' plates are in the other kits".

### M-5. The consent-flag list is open-ended

- **Where:** L11346-11349: "the consent flags the run was given (`--open-slot`, …, `--far-slot`, `--same-seed`, `--heir-holds-hot-path` and the others, listed by name)".
- **Why:** The build must decide which flags count. "and the others" leaves ports to disagree. The text does not say whether tip-dependent consents (`--accept-deadline`, `--accept-tip`, `--accept-stub-mismatch`) are listed. Those may also be needed, or not, at a re-mint tip, which differs from the original run's tip.
- **Fix:** Give the closed list. From the `create`/`upgrade` synopses (L10653-10669, L11620-11633) and r121 M6: `--open-slot`, `--far-slot`, `--same-seed`, `--small-delta`, `--accept-set-end`, `--accept-anchor`, `--accept-12-word`, `--accept-typed-letter`, `--accept-seed-language`, `--hot-cold-seed`, `--heir-holds-hot-path`, `--lockup-slot`, `--lockup-no-window`, `--reorder-slot`, `--check-all-epochs`, and the tip-dependent `--accept-deadline` and `--accept-tip` "(which a later tip may need, or not)".

### M-6. The status entry and Build impact (1) lag the fold

- **Where:** L3538-3541, L3551-3552, L3564-3565.
- **Why:**
  - The R4-2 status entry still says "since `create` cannot rebuild an upgraded card". That is r121 M5's over-general claim, now gone from §7.
  - The entry still lists only "roles, seat map, preset name and sibling flag". It misses the consent flags, the plate form of keys and `--sibling-keys`.
  - The J7 sentence still says "a `00000000` record" where §2 now says "record or plate". It does not mention the `mk encode` remedy or the md1 and hot-seat exclusions.
  - Build impact (1) and (4) do not name the consent-flag list, the plate wording or the J7 exclusions. The build thread implements from the status entry.
- **Fix:** Update the R4-2 and J7 sentences and Build impact (1) and (4) to match §2 and §7.

## Nits

### N-1. Misattached parenthesis in the re-mint list

L11337-11340: "the rest being the inputs the kit knows, with `create` reading `upgrade` in the quoted texts on an `upgrade` run (the epoch axis flags; …". The list's opening parenthesis now attaches to "an `upgrade` run". Fix: "the rest being the inputs the kit knows (the epoch axis flags; …), with `create` reading `upgrade` in the quoted texts on an `upgrade` run".

### N-2. "(`upgrade`'s, no path-convention flag)" reads as "every `upgrade` card"

L10252-10253. `upgrade` also writes flag-set cards from a convention-form md1 (L4659-4661). Fix: "A card with the path-convention flag clear (explicit paths, which only `upgrade` writes)".

### N-3. "as it was given to `create`" on an `upgrade` run

L6652-6654, L11076-11077, L13857-13858. `upgrade` prints the same hot child label and hot-wallet kit note, since its hot seat works "exactly as in `create`". On an `upgrade` run "given to `create`" names the wrong verb. Fix: "as it was given to `create` (`upgrade` on an `upgrade` run)". In §7a, "given at `create` or `upgrade`".
