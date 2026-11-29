# REVIEW-mr1-r105: re-check of the r104 fixes

Scope: commit `a1e0a531`, which folds review r104's M-1 and n1 into
`design/SPEC_refugium_mr1.md` (`git diff cfc5796d a1e0a531`). Each fix was
checked against the build at `f4076278` (`crates/mr-cli/src/member.rs`,
lines 480-510) and against the spec's own text (the "Destination"
paragraph in §7a and §7 `member`'s `--compromised` text). Each touched
paragraph was read in full, and the whole spec was searched once more for
statements of the migrate-on-spend advice or the heir line that do not
except `--compromised` or an epoch-less card. Line numbers are those of
the spec at `a1e0a531`.

Critical / Important / Minor / Nit: 0 / 0 / 0 / 0

## Resolution of r104's findings

| r104 | Status at `a1e0a531` | Notes |
|---|---|---|
| M-1 | Resolved | 11643-11645 now read "not on an epoch-less card, E53 N3 nits, and not with `--compromised`, which prints the destination rule in its place". This matches `member.rs:499-510` (`if a.compromised { destination_rule() } else { MIGRATE_ON_SPEND if has_axis; HEIR_SWEEP if heir }`) and 11861 ("prints §7a's destination rule in place of the migrate-on-spend advice"). The sentence is whole and the clause list parses. |
| n1 | Resolved | 13316 now reads "the destination rule (above) in its place". The "Destination" paragraph (r27 I-1) is at 13224, above 13316, so "above" is right. |

## Checks that pass

- **The `--compromised` exception is now stated at every place that
  prints the advice for `member --for-spend`:** 11643-11645 (the first
  mention in §7 `member`), 11659-11660 (the heir line, from r104's fix),
  11861 (the `--compromised` text), 13139-13141, and 13314-13316. None
  contradicts another or the build. `shape = None` under `--compromised`
  (`member.rs:482-486`) matches "gets none" at 11659.
- **The two "below" and one "above" pointers resolve correctly.** 11660
  "(which prints the destination rule instead, below)" points to 11861,
  the `--compromised` text in the same §7 entry. 13137 "the destination
  rule below" points to 13224. 13316 "(above)" points to 13224.
- **Epoch-less cards.** The build prints the advice only when
  `ev.axis().has_axis()` (`member.rs:503`), as 11644 and 13314-13315
  say. 9121 and 10823-10824 and 10975-10976 carry the epoch-less
  exception. 11646-11647 ("alone on an epoch-less card") covers the
  heir line.
- **Remaining unqualified mentions are summaries or not about
  printing.** 262 (the Q27 summary of `create` and `member --for-spend`),
  749 (the slot the advice names), 10839 (a placement list of kit-note
  lines), 11862 (already says "in place of"), and 13824 (the r22 fold's
  decision record) carry no claim that conflicts with the build.
- **No broken sentence in the touched paragraphs.** The 11643-11662
  paragraph and the 13311-13322 bullet read as complete sentences; the
  only blemish is that 11643 is a long line, which does not affect
  rendering.
