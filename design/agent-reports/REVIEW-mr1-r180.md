# REVIEW-mr1-r180: re-check of the r179 fold, §7 build texts

C / I / M / N = 0 / 0 / 0 / 1

## Scope

`git diff HEAD~1 -- design/SPEC_refugium_mr1.md`, the fold of
`REVIEW-mr1-r179.md` (0 / 0 / 2 / 2): the §4 status entry "Two
build texts quoted, §7" (L4445-4471), the re-mint note's
heir-card-modes item (L13351-13362) and the `export` spend-line
header (L15307-15324). Checked against the build at
`/home/claude/mr-build/crates/mr-codec/src/kits.rs`
(`RemintInputs::heirs` L690-692; `remint_note` L2340-2356, the
item pushed only under `if inputs.heirs`). Added lines checked
for length (`awk 'length>75'` on the added lines: none), balanced
quotes, backticks and parentheses, and gendered pronouns (none).

## Status of r179 findings

- M-1 fixed. Both sites now read "a run with an heir role and no
  `--heir-card`", which matches `inputs.heirs` with an empty
  `heir_cards`. The optional scoping of the item's own given-values
  wording was not taken (see N-1); not required.
- M-2 fixed. L15310 "that header's no-seed clause reads" and L15315
  "the clause reads"; the quoted strings are the clause, as built.
- N-1 fixed. L15322 "`export` prints its multiplied script count".
- N-2 fixed. Status item (1) now says the no-seed clause "now
  quotes the build's two texts in full, one per case", each case
  named with its constant.

The status entry's Reviews line now cites r179 as 0 / 0 / 2 / 2,
folded; the counts match that report.

## Findings

### N-1 (Nit): the fold left ragged short lines

The re-wrap was done by edit in place, not reflowed: L4450 holds
only "recipe", L13358-13359 are "not named is" and "sealed)" (the
quote broken after two words), and L15311-15312 and L15317 end
mid-clause ("adds their", "with `--seeds"). Nothing is wrong in
meaning, quotes or limits; the paragraphs read ragged in source.
Fix: reflow those paragraphs to the 74-character limit.
