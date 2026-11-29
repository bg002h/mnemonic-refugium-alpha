# REVIEW-mr1-r114 — heir card modes, r113 Minor re-check

Counts (new findings): C / I / M / N = 0 / 0 / 2 / 2

Scope: `git diff 3a922b22..380350dd -- design/SPEC_refugium_mr1.md`
(commits c35e6598, 380350dd), read against §1a "Passphrases" and its
Exception (3750-3800), §5c *Heir card modes* (6820-6880), the
`--no-fingerprints` print (7660-7680), `verify --seat-lines` (11873-11895),
the status entry (3415-3480) and §1a's language search (3640-3672).
Line numbers are those of 380350dd.

## r113 verdicts

| Item | Verdict | Reason |
|---|---|---|
| M-1 `--no-fingerprints` print omits seat-key lines | resolved | 7673-7677 adds the heir-conditioned clause, with a pointer to §1a; no test added for it (see M-1 below). |
| M-2 language search on a fingerprint-less line | partly | 11888-11889 adds the xpub-at-origin-path fallback; no test vector added as asked, and §1a's search text (3646-3664) is unchanged. |
| M-3 rule and "4-byte" omit a Pubkeys-keyed card | resolved | Main rule 3758-3760 now names the Pubkeys TLV xpub; the Exception says "4 bytes from a fingerprint, the whole key from a Pubkeys TLV entry" (3771-3773). |
| M-4 note conditions under `--no-fingerprints` | partly | 3784-3794: note printed only for a card that "counts", seat-key-only wording otherwise; but the new cases are not in Build impact (7) and the no-note case is only implied. |
| N-1 two ragged lines | resolved | Both paragraphs reflowed (§1a Exception, 6820-6846); no line over 76 characters in the diff. |
| N-2 *default* parenthesis explains one condition | resolved | 6835-6838 now says a `--no-fingerprints` card's line leaves out the value, r112 M-1. |
| N-3 "seat check" used for two things | resolved | Rename complete: grep finds no "seat check:" line and no "seat-check" anywhere; every remaining "seat check" (1116-1167, 2769, 9773, 11739-11742, 12034, 12138-12183, 13406-13409) is §7's `sc:<20 hex>`, untouched. "seat key:" appears with matching hyphenation at 3424-3476, 3790-3796, 6825-6877, 7036, 7675, 9597, 11143, 11876-11892. |

## New findings

### Critical
None.

### Important
None. No contradiction with the owner rulings (sealed default, bag in the
kit, per-heir `--heir-card`, seed-only check, no card read by
`--seat-lines`).

### Minor

**M-1. Build impact (7) (3470-3476) has no test for three r113 folds.**
r113 M-2 asked for a vector and M-4 asked for its cases in (7). Missing:
(a) a `--seat-lines` run on a `--no-fingerprints` card with a non-English
`0x00` plate, matched by the line's xpub (11888-11889); (b) the note
wording for a sealed kit whose card does not count ("seat-key lines"
alone) and no note at all in an open or creator kit with no such card
(3784-3796); (c) the `--no-fingerprints` print's added heir clause
(7673-7677). Fix: add all three to the test list in (7).

**M-2. §1a's language-search text and §7 disagree on when the search
runs (11888-11889 vs 3646-3664).** §7 says the line's xpub stands in
"(§1a; r113 M-2)", but §1a says the search runs only when "some seat's
fingerprint is known" and lists the known fingerprints (card TLV, plate
or record origin fingerprints); it never mentions a seat-key line's
xpub. Fix: add to §1a at 3649-3651 and 3659-3661 "or, for `verify
--seat-lines`, a seat-key line's fingerprint or, without one, its xpub
at the line's origin path (§7)".

### Nit

**N-1. "a seat it fills" is ambiguous (3759).** "any card that carries its
fingerprint or, in its Pubkeys TLV, the xpub of a seat it fills": "it"
is the seed, but the nearest noun is the card. Fix: "of a seat that seed
fills".

**N-2. The Exception's "4 bytes ... whole key from a Pubkeys TLV entry"
(3771-3773) does not name the seat-key line, which gives the whole key
too.** The next sentences cover it, so this is only a completeness
point. Fix: append "or a seat-key line".
