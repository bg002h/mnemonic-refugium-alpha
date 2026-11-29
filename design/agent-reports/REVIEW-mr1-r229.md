# REVIEW-mr1-r229 — Sonnet re-check of the r228 fold (a036032b)

Scope: `git diff a0ae68f4 a036032b -- design/SPEC_refugium_mr1.md`,
the §4 entry "Build readings of PR 54" (L6161 to L6213 at a036032b).
Spec not edited. Not committed.

Tally: 0 / 0 / 0 / 2

## Verified

- N-1 resolved: cites now read "L5890 to L5894, L5896 to L5901".
- N-2 resolved: item (2) now reads "a reading of the same entry's
  Build impact (4), whose text stands (review r228 N-2)".
- N-3 resolved: item (1) no longer nests quotes; it reads "its item
  (2), which says the build has not tried ... form (review r228 N-3),
  left as written".
- Word-level comparison (reflow-insensitive, entry L6161 to L6215 old
  vs new) shows only the intended changes: the opening quote of the
  item (1) quote replaced by "which says the"; `"no seating fills it"
  form",` replaced by `form (review r228 N-3),`; "4. Erratum to"
  replaced by "4, a reading of"; "(4):" replaced by "(4), whose text
  stands (review r228 N-2):"; L5891 to L5890; L5897 to L5896; L19028
  to L19031; L19032 to L19035; "Reviews: pending." replaced by
  "Reviews `design/agent-reports/REVIEW-mr1-r228.md`: 0 / 0 / 0 / 3,
  folded." No other word lost or changed.
- Cites land at a036032b: L5439 to L5442 (PR 52 item (4), "Q9's
  singular form is tried first ..."); L5787 to L5790 (PR 51/52 item
  (2)); L5890 to L5894 (Build impact (2) "try ... E42 construction");
  L5896 to L5901 (Build impact (4) with the quoted test); L19031 to
  L19035 (§7 `export` undecided forms; "(seat @<i> undecided)" at
  L19033, inside the range). The +3 shift for §7 is right (three lines
  added above it). Cites above L6161 are unaffected.
- Entry lines L6161 to L6213 are all at most 74 characters (max 74 at
  L6176, L6177, L6179); counted in characters, not bytes. Double quotes
  (24) and backticks (58) balance over the entry. No line starts with
  a list marker (L6167 "5 and 6" and L6202 "52" entry" are not
  markers). Only stub is the paragraph end L6213.
- Over-long L6218 and L6219 (118 / 77 chars) are in the next entry and
  are outside this diff.

## Findings

### Nit

**N-1** L6191 (43 chars): ragged mid-paragraph stub, "(4), whose text
stands (review r228 N-2):". The next word, "its" (L6192), fits (43 +
4 = 47). Fix: reflow so L6191 continues with "its test, ..." up to 74
characters, then rewrap the rest of item (2) to the paragraph end.

**N-2** L6202 (64 chars) and L6185 (61 chars): both are short by a
word that would fit. L6202 + " `export`" = 73, and L6185 + " library-text"
= 74. L6185 is untouched by this fold, but the fold reflowed the
paragraph around L6202. Fix: if N-1 reflows anyway, rewrap the tail of
the paragraph to a greedy 74-character fill. Cosmetic only.

No Critical, Important or Minor findings.

## Disposition (spec thread)

- N-1: folded by filling the short line in place ("whose text stands,
  the doubt being the fixture's"), so no later line moves and no cite
  shifts.
- N-2: kept. L6185 is outside this fold, and the other short lines are
  forced by long identifiers; a wider reflow would not be local.
