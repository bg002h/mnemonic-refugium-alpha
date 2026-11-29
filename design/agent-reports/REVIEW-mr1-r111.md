# REVIEW-mr1-r111 — heir card modes, Minor re-check

Counts (new findings): C / I / M / N = 0 / 0 / 0 / 3

Scope: `git diff 1f27be51..d8dc3a17 -- design/SPEC_refugium_mr1.md`,
read against §5c "Heir card modes", §7 (`create` notes, Order of the
run, Kit plates listing, `verify --seat-lines`), §6 "Upgrade and old
md1 copies" and "Unengraved sets", the status entry on owner rulings,
and §9 Q26. Added lines were checked for width: none exceeds 78
characters.

## Verdicts

| Item | Verdict | Reason |
|---|---|---|
| r109 M-1 seat/origin-path prefix, `<lines>` parsing | resolved | "seat check:" prefix; only those lines are read, others ignored, none found fails; file-or-text rule given. |
| r109 M-2 `--seat-lines` underspecified | resolved | (a) fingerprint picks among same-letter seeds; (b) language search keyed on the line's fingerprint; (c) card/`--keys`/`--digest`/`--set-id`/`--against` refused; (d) coin type checked; all marked *default*. |
| r109 M-3 "kits unchanged" vs notes | resolved | §5c now says plates are unchanged and notes gain the bag-serial and executor lines; status entry matches. |
| r109 M-4 leftover "every kit holds the card/mk1" | resolved | Qualified at §1a rule and "kit that holds a seed", hot-seat plate line, Kit plates listing and total, 13029 and Q26. |
| r109 M-5 credit and *default* marks | resolved | Per-heir choice credited to the owner's card; executor-is-helper and fingerprint-when-known marked *default* with reasons. |
| r109 M-6 `--heir-card` refusal placement | resolved | Checked with `--role` before stdin, added to Order of the run, malformed-value refusal first, five refusals in order. |
| r109 M-7 Build impact | resolved | Items (2)-(8) add tests, the §6 print, Kit plates listing and count, lifecycle prints and the md1-copy line. |
| r109 N-1 line wrap | resolved | The re-mint parenthetical is re-wrapped; no added line exceeds 78 characters. |
| r109 N-2 placeholders | resolved | The §6 print uses `THEIR_OWN_SEED`; the quoted `"THEIR_SEED"` at 6448 is the card form's own, which is correct there. |
| r109 N-3 re-mint parenthetical, executor note | resolved | "the re-mint lines only: printed, in this order, on a sheet in the bag"; executor note now "the card of another kit and, unless the card carries every seat's xpub, its plates". |
| r110 M-1 hot-child history print | resolved | The rule now adds the line to the hot-child history print as well. |
| r110 M-2 re-mint sheet in a move | resolved | New bag holds "card, its plates and its re-mint sheet"; an old card keeps its own plates and sheet. |
| r110 M-3 `upgrade` md1 bullet | resolved | "replace" qualified by kit mode; md1 copy and loose plates leave the heir at once, into the creator's keeping, and plates into the bag or the executor's kit. |
| r110 M-4 sealed heir as only holder | resolved | "from a sealed heir's kit by opening its bag, which the creator re-seals" added (cross-reference direction is Nit N-1 below). |
| r110 M-5 hot child matching, "watch and spend" | resolved | Hot seat's check line prints the child's letter and matches by it; warning reads "watch and spend". |
| r110 N-1 "above" cross-reference | resolved | Reworded to "which §5c's refusals below refuse with no override". |
| r110 N-2 blank lines, indent, 84-char line | resolved | Double blank gone, indent gone, §4 step (4) re-wrapped. |
| r110 N-3 parent branch at seat lines | resolved | The parent-letter branch and "its parent or" are dropped from the seat-check text. |

## New findings

### Critical
None.

### Important
None.

### Minor
None.

### Nit

**N-1. Wrong cross-reference direction (§5c extra plates, about 6921).**
"(from a sealed heir's kit by opening its bag, which the creator
re-seals, below)": the rule for re-sealing is *Moves, re-mints and
labels*, which sits above this paragraph, and it covers moves, not the
creator opening a bag to fetch an extra plate. Fix: write "(from a
sealed heir's kit, by opening its bag and re-sealing it with a new
serial, §5c *Moves, re-mints and labels*)".

**N-2. A clause that cannot occur (§5c seat-check lines, about 6798).**
"(*default*: a seat given to `create` as a bare xpub, with no seed and
no origin fingerprint, has none to print, and the xpub alone decides
the check)". A seat-check line is printed only for a seat the kit's own
seeds fill, so that seat always has a seed and a fingerprint, apart from
the `--privacy-preserving` case. Fix: drop the bare-xpub example, or
say "(*default*: fingerprints are omitted for a `--privacy-preserving`
card, and the xpub alone decides the check)".

**N-3. Ragged short lines left by the re-wrap.** A line of two words
"  When every role" (about 6924, extra plates), a short "  plates at
their places," (about 5476, §4 step 4) and "  letter-collision lines,
in a kit where" (about 11107) now break the 76-character wrap. Fix:
reflow each paragraph.
