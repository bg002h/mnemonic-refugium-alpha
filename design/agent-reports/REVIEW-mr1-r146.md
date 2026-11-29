# REVIEW-mr1-r146 — the r145 fold

## Scope

- **The fix.** I read `git diff 77564bf0..HEAD --
  design/SPEC_refugium_mr1.md` (HEAD 4fd9f39f) against every r145 item
  and its proposed fix.
- **Consistency.** I checked the new texts against §1a's
  `--seed-language` kit note (L3984-3996), the status entry's Build
  impact (L3812-3820) and §7 `create`'s ms1 restore note
  (L11905-11938) with its sibling bullets.
- **Word loss.** `git diff --word-diff=porcelain -U0` over the diff
  shows the only changed words are "he" to "*The", the added "that
  `create` and `upgrade` add", and the added "or, for 12" / "24
  words,". The rewraps drop and reorder nothing.
- **Attribution.** The added lines contain no "owner", "ruling" or
  "operator" and no model ID (grep over added lines). Claude's choices
  keep *default*.
- **Line lengths.** Longest added line is 78 characters (counted in
  characters by script).
- **Line numbers** are those of the spec at HEAD.

## Verdict on r145

| r145 | Verdict | Where at HEAD |
|------|---------|---------------|
| M-1 | Fixed: the bullet opens `  - *The ms1 restore note* (§9 Q45, *default*; …`. The italic pairs, `*default*` pairs, and the quote opens at "to put a seed" (L11909) and closes at `0012)."` (L11938). | L11905 |
| N-1 | Fixed: the §1a text now runs "fingerprint that no seat has, and some seat's fingerprint is known (the card's Fingerprints TLV, … plate or device record), `mr` derives …", reflowed to full lines. | L3990-3996 |
| N-2 | Fixed: "(2) the `--seed-language` kit note that `create` and `upgrade` add (§1a) names the plate's letter". | L3815-3816 |
| N-3 | Fixed: "or, for 12 or 24 words, give a SeedSigner's Calc final word those bits". | L11934-11935 |

## Checks asked for

- **Restore-note bullet.** Markers and indentation (`  - ` with a
  4-space continuation) match the sibling bullets above and below
  (*Kits.* at L11940). The quote and italics are balanced. The trailing
  "A kit holding only K-of-N shares" paragraph is unchanged.
- **Rewraps.** The status entry's Build impact, the §1a paragraph and
  the restore note's last-word and SeedQR sentences were reflowed; no
  word was lost.
- **Last-word sentence.** It now says 12 or 24 words for the
  SeedSigner tool; the Coldcard clause before it stays general.
  Reads correctly.
- **Attribution, line lengths.** Clean.

## Critical

None.

## Important

None.

## Minor

None.

## Nits

### N-1. A short ragged line remains in the same §1a paragraph

- **Where:** L3999-4001: "with `…`">; …; name / the list the plate was
  made in]; read in / English, …". The line "the list the plate was
  made in]; read in" (L4000) is 40 characters, and "with `…`">; …; name" (L3999) is 24. It is not in the fold's diff
  (it predates it), so it is outside r145 N-1's scope.
- **Fix:** Reflow "name the list the plate was made in]; read in
  English, the default for a `0x00` ms1 plate, …" to 78 characters.
  Optional.

Counts (new findings): C / I / M / N = 0 / 0 / 0 / 1
