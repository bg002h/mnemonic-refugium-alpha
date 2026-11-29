# REVIEW-mr1-r205: r204 fold re-check (77dca827)

Counts: 0 / 0 / 0 / 0 (Sonnet re-check)

Scope: `git diff HEAD~1 HEAD --word-diff` of
`design/SPEC_refugium_mr1.md`, every hunk read with its context. No
Critical, no Important, no Minor, no Nit. Line numbers are HEAD's.

## Verification table

| r204 | Verdict | Where |
|---|---|---|
| M-1 heir fallback circular | Fixed: the fallback now hands the record form of the xpub on the heir's seat-key line to `mr verify MR1_CARD --keys`, or re-mints the kit notes; same wording in all three places and the build test | refusal L10281-10284; `verify` L15658-15661; status L5048-5050 (cites r204 M-1, M-2); build test "both fallbacks' heir clause" L5150 |
| M-2 seed-line fallback; build code site | Fixed: ", or on its device record's line" in the singular and ", or on their device records' lines" in the plural; build (1) names the record line print | L15655-15656, L15662-15665; status L5045-5047; build L5126-5128 |
| N-1 `--keys` record line | Fixed | L16262-16264 ("record 1 -> seat @0, sc:<20 hex>", cites r204 N-1) |
| N-2 stderr test | Fixed: the verify note is already stated as on stderr (L15570); the keep-apart-note test now says "on stderr" | build L5145-5146 |
| N-3 §1a trigger | Fixed: "`mr verify` with a seed or, if it is given none, a record" | L5554-5556 |

## Task 2: new contradictions or lost text

- The fix text in the refusal, the closing line and the status entry is
  the same sentence in each place; the singular/plural closing-line
  forms agree ("seed line, or on its device record's line" and "seed
  lines, or on their device records' lines").
- The record line in build (1) matches §7 `verify` (L15572-15575) and
  the `--keys` description (L16262-16264); arrow and wording identical.
- Review list (L5210-5214): eight counts for r197 to r204; r204 =
  0 / 0 / 2 / 3 matches REVIEW-mr1-r204.md.
- Every deletion is a rewrap or an intended edit (the old "the value the
  creator's or executor's kit notes give" parenthesis, replaced by the
  record-form fallback). The one bold item in the hunks ("**Plates are
  not deniable.**") is intact as its own list item; one `**` added and
  one removed, both that marker on the unchanged neighbour.

## Task 3: style

- Added lines over 75 chars: 0 (`awk 'length>75'` on `^+` lines is empty).
- Gendered pronouns on added lines: 0.
- Backticks balanced in every hunk; odd double-quote counts are hunks
  that open or close a quote on an unchanged neighbour line (L5046,
  L10278, L15652), each checked.
- No list marker at the start of a blockquote prose line.

## One line per finding

None.
