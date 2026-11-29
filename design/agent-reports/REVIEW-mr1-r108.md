# REVIEW-mr1-r108: re-check of the r107 fixes

Scope: commits `f5fbd626` and `6754a1a1`, which fold review r107
(0/0/1/2: M-1, n1, n2) into the owner's ruling of 2026-10-04 21:37 UTC
("yes. Warn and explain why the warning is necessary") on whether
`mr upgrade --preset classic` warns of repeated rows as `create` does
(`git diff 9aafc3ce 6754a1a1 -- design/SPEC_refugium_mr1.md`), and the
whole change `git diff d4ad6685 6754a1a1`. Read: the §5b `classic`
paragraph (5976-6000 at `6754a1a1`), the status entry "Owner ruling on
`upgrade --preset classic`'s repeat warning" (3390-3410), and r107.
Line numbers are those of the spec at `6754a1a1`.

Critical / Important / Minor / Nit: 0 / 0 / 0 / 1

## Resolution of r107

| r107 | Resolution at `6754a1a1` | Verdict |
|------|--------------------------|---------|
| M-1 (owner credit for `upgrade`'s warning) | 5992-5995 now read "*default*, E52 R2-12; `upgrade`'s warning and the reason clause: owner, 2026-10-04 21:37 UTC, "Warn and explain why the warning is necessary", the reason clause a build change; `upgrade` already prints the warning in the build, ...", the fix r107 gave | Resolved |
| n1 ("moving funds to it" has no source) | Clause reworded in both places (5984-5988, 3396-3400) to "funds moved to it from that slot within one epoch can be spent by the same seats at the same times"; the source is named and "epoch" appears twice, not three times | Resolved |
| n2 ("a test row") | 3408-3410 now say "a test that `upgrade --preset classic` prints the warning (today only `create`'s is tested)" | Resolved |

## Checks that pass

- **Both passages read as complete sentences.** The §5b sentence runs
  from the opening quote at 5983 ("`--preset classic` repeats rows on
  this template: <ranges>; ...") to the closing quote at 5992 and the
  parenthetical to 5995-5996, with the quote and parenthetical balanced.
  The status entry's sentences (3390-3410) are each whole: ruling,
  what §5b now says, the build fact on `upgrade`, the supersession of
  Build impact (4), "No wire change", and Build impact.
- **The reason clause is the same text in both places.** §5b 5984-5988
  and the status entry 3396-3400 are word for word: "a repeated slot
  has, at every epoch, the same spending paths and locks as the slot it
  repeats at that epoch, on other keys of the same seats, so funds moved
  to it from that slot within one epoch can be spent by the same seats
  at the same times, though it looks like a different wallet".
- **The clause is true under §5, §5a, §5b.** Member (e, s) is row s
  applied to the template, with every lock a function of the row and e
  (§5a), so equal rows give the same miniscript, locks and validity at
  an epoch; only the chain index differs (§5), so the same seats sign
  with other keys. "From that slot within one epoch" keeps r106's
  cross-epoch case out.
- **Owner attribution is consistent.** Status entry: the owner's "yes"
  to whether `upgrade` warns, the reason clause the owner's "explain
  why"; §5b: "`upgrade`'s warning and the reason clause: owner". The
  "*default*, E52 R2-12" credit now covers `create`'s existing warning
  only, as it should. The build facts (one function serves both verbs;
  only `create`'s warning is tested) are unchanged from r107's reading.
- **No new contradiction.** The status entry still supersedes only the
  E50 to E52 entry's Build impact (4); the earlier text at 3213-3216
  and "Still open ... (4)" are history. The placeholders "rNN" and
  "REVIEWCOUNTS" (3391) are intended. "No wire change" holds.
- **Lines pulled in by earlier folds are fine.** 5975 (94 characters)
  is pre-existing and untouched.

## Findings

### n1 (Nit): one added spec line is 80 characters

5992 reads "  none` gives one slot, and `--slots` a table whose rows
differ" (*default*, E52" and is 80 characters, over the 78 limit; the
`6754a1a1` rewrap left it and lines 5993-5996 short ("build, which runs
one function for" is 27 characters).

Fix. Rewrap 5991-5996 as one block filled to 78 characters, breaking
after "rows differ"" so that "(*default*, E52 R2-12; ..." starts the next
line.

## Long lines added by the whole change (`git diff d4ad6685 6754a1a1`)

| File:line | Characters |
|-----------|-----------|
| `design/SPEC_refugium_mr1.md`:5992 | 80 (n1 above) |
| `design/agent-reports/REVIEW-mr1-r106.md`:109 | 96 (finding heading) |
| `design/agent-reports/REVIEW-mr1-r107.md`:22, 23, 24 | 406, 299, 92 (table rows) |

The report-file lines are a heading and table rows, which do not wrap;
they are listed for completeness and need no fix. No other added spec
line is over 78.
