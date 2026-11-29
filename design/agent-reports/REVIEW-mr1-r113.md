# REVIEW-mr1-r113 — heir card modes, r112 re-check

Counts (new findings): C / I / M / N = 0 / 0 / 4 / 3

Scope: `git diff b5fe0836..3a922b22 -- design/SPEC_refugium_mr1.md` (the
r112 fold), read against §1a "Passphrases" and its Exception
(3754-3794), §1a "What each kit restores" (3533-3568), §5c *Heir card
modes* and *Moves, re-mints and labels* (6760-6880), the extra-plate
"by construction" line (7028-7032), the kit-note placement rule
(11126-11140), the closing checklist (9555-9595), `verify --seat-lines`
(11867-11895), §7 `member`'s seat check (12130-12175) and the status
entry with its Build impact (3415-3475). The whole fold
`git diff 7433a917..3a922b22` was re-read for Critical/Important
problems. Line numbers are those of 3a922b22.

## r112 verdicts

| Item | Verdict | Reason |
|---|---|---|
| I-1 bag rule contradicts the Exception and "Sealed in kit" | resolved | "(a sealed heir's bag included)" and the mandatory "store … this bag apart" note are gone (3756-3758, 6840-6845). The Exception now covers a sealed heir's card "in its bag" (3767-3769) and seat-check lines (3778-3783, *default*, r112 I-1), with one note per kit in its own wording (3784-3790). The bag stays in the kit, as the owner ruled. The author chose not to adopt r112's narrower "apart where it is the kit's only test" variant and accepts the test in all kits instead; that is within the Exception's existing v1 stance, but see M-1. |
| I-2 lines cannot be stored apart | resolved (moot) | No text still asks for the seat-check lines or the bag to be stored apart from an ms1 plate: the §5c note is replaced (6840-6845), *Moves* leaves the lines "outside" the bag, in the kit (6870-6873), and greps for "apart", "store … bag" and "seat-check … store" find nothing. The sealed and executor notes say only "never store it [the passphrase] with the kit" (3786-3790). |
| M-1 fingerprint on a `--no-fingerprints` card's lines | resolved, with a knock-on | ", fingerprint <fp>" now needs "the card carries fingerprints" (6827-6828), and §1a says so (3792-3794). Test added (3473). Knock-on: the language search (M-2 below). |
| M-2 "every kit that holds a seed holds the card" | resolved | The parenthesis "(a sealed heir's in its bag; an executor-mode heir's kit holds none …)" (3767-3769) qualifies it. The note is printed in kits that hold a seed "and carry the card", plus an executor-mode variant (3784-3790). |
| M-3 "by construction" claims | resolved | §1a adds "the mk1 part of the rule is not about them" (3783); 7030-7032 adds "(a seat-check line, which carries such a seat's xpub, falls under §1a's card exception instead)". |
| M-4 Pubkeys-keyed card is a test without fingerprints | partly | Added to the Exception's `--no-fingerprints` sentence (3790-3792). The main rule (3756-3758) still names only "any card that carries its fingerprint", and the Exception's opening still calls the test "4-byte" (3771). See M-3 below. |
| M-5 not marked or tested as the author's own | resolved | §1a clause marked *default* with its reason (3778-3782); the status entry says "a passphrase rule the author added" (3420-3421); Build impact (7) tests the note's wording in a sealed and an executor-mode kit and the fingerprint-less line (3471-3473). |
| N-1 over-long line 3759 | resolved | Reflowed (3760-3764). |
| N-2 ragged "> --seat-lines`" | resolved | Item (4) reflowed (3460-3461). The fold adds two new ragged lines (N-1 below). |
| N-3 "printed for every seed" | resolved (moot) | The per-seed note is removed; the remaining note is per kit. |

## New findings

### Critical
None.

### Important
None. The whole fold (7433a917..3a922b22) was re-checked against the
owner's rulings. "Sealed in kit" is the default with the bag in the kit
(6776-6800). "Executor holds" and "Open" are per heir via
`--heir-card` (6773-6775, 6801-6815). "Seed-only check" is honoured:
the lines show only the heir's own seats (6818-6838), and
`--seat-lines` reads no card (11867-11895). Recovery alone stays
possible by opening the bag (6789-6790, 3566-3568). No remaining text
contradicts the bag-in-kit placement.

### Minor

**M-1. `--no-fingerprints`'s printed consequences and the fingerprint
cost line don't say that seat-check lines still give the test (3789-3794
vs 7656-7670).**
`create`'s cost print says fingerprints "give an offline test of each
seed's passphrase to whoever holds the card and that seed's plate".
`--no-fingerprints` lists only what the card no longer confirms. A
creator might pick `--no-fingerprints` to remove the offline test from
kits. Under the default `sealed` mode, every heir kit that holds a
passphrase seed still carries that seat's full xpub in its seat-check
lines, which is a stronger test than 4 fingerprint bytes. §1a now
accepts this (3789-3794), and the kit note discloses it. The run's own
`--no-fingerprints` print, where the choice is made, does not.
Fix (*default*): add to `--no-fingerprints`' consequences, when the run
has a sealed or executor-mode heir, "seat-check lines in heir <names>'
kits still carry each of their seats' xpub, an offline test of a
passphrase seed's guesses (§1a)". Optionally put the r112 alternative
to the owner: should seat-check lines be kept apart from the ms1 plate
on a `--no-fingerprints` card and in executor-mode kits, where they
are the kit's only test?

**M-2. On a `--no-fingerprints` card, the seat-check language search has
nothing to search with (11880-11882; §1a 3646-3664).**
`--seat-lines` searches a `0x00` plate whose language is not recorded
"with the line's fingerprint in place of the card's". §1a's search runs
only when "some seat's fingerprint is known". After the M-1 fold, a line
on a `--no-fingerprints` card carries no fingerprint. A non-English
`0x00` plate then fails with "derives another xpub: a wrong seed or
passphrase, or a line copied wrong" and gets no language hint, even
though the line's xpub could decide the match.
Fix (*default*): "with the line's fingerprint, or, when it gives none,
the xpub at the line's origin path, in place of the card's". Add a test
vector.

**M-3. The main storage rule and the Exception's "4-byte" still leave out
a Pubkeys-keyed card (3756-3758, 3770-3772; r112 M-4 remainder).**
- The rule reads "apart … from any card that carries its fingerprint".
  The Exception now (3790-3792) treats a card whose Pubkeys TLV keys the
  seat as a test even without fingerprints, so the main rule and the
  creator's printed "plates stored apart" line (11129-11131) under-state
  it.
- "an offline 4-byte test" is wrong for a keyed seat, where the test is
  the full xpub.

Fix:
- Change the rule to "any card that carries its fingerprint or, in its
  Pubkeys TLV, the xpub of a seat it fills".
- Change "4-byte test" to "offline test (4 bytes from a fingerprint,
  the whole key from a keyed seat or a seat-check line)".

**M-4. The note's printing conditions are unclear under
`--no-fingerprints` (3784-3794).**
- The note "this kit's card lets a thief … test" is printed in "every
  kit that holds a seed and carries the card". The `--no-fingerprints`
  sentence then says the card's part "does not arise", but not whether
  the note is left out. Read literally, an open kit on a
  `--no-fingerprints` card with no keyed own seat prints a false note.
- A sealed kit on such a card would print "this kit's card (in the bag)
  and seat-check lines …", although only the lines give the test.

Fix (*default*):
- The card clause is printed only when the card carries fingerprints or
  keys a seat the kit's seeds fill.
- A sealed kit's note otherwise uses the executor-mode wording
  ("seat-check lines" alone).
- An open or creator kit with no such card prints no note.
- Add these cases to Build impact (7).

### Nit

**N-1. Two new ragged lines.** These are "  modes*). So each such
kit," (3769, 28 characters) and "  (*default*: a seat whose seed
`create`" (6829, 40 characters). Fix: reflow both paragraphs.

**N-2. The *default* parenthesis at 6829-6831 now explains only one of
the two conditions.** It explains why a line can lack a fingerprint
when `create` was not given the seed, but not the new "card carries
fingerprints" condition. Fix: add "and a `--no-fingerprints` card
prints none, as its owner chose (§1a, r112 M-1)".

**N-3. The name "seat check" is used for two things (6820-6833, 11132,
11867 vs 12130-12150, 13398).** §7 `member` and `verify --keys` already
define a seat's **seat check** as `sc:<20 hex>`, an 80-bit tagged hash.
The new kit-note "seat check:" line carries the full xpub, not the
`sc:` value. An heir comparing an `sc:` printed by `verify --keys`
with their "seat check" line will find no match. The line must carry
the xpub, since a passphrase holder compares the signer's xpub text
(6838-6840). Fix: rename the line, for example "seat key: seat @<i> …",
with `--seat-keys`. Or keep the name and add the seat's `sc:` value to
each line, with one sentence saying that the line's xpub and its `sc:`
are the same key in two forms.
