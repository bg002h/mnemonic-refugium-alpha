# REVIEW-mr1-r227 — Sonnet re-check of the r226 fold (2acfa0be)

Scope: `git diff 1fcfdc91 2acfa0be -- design/SPEC_refugium_mr1.md`,
the fold of `REVIEW-mr1-r226.md` (0 / 0 / 0 / 5). Line numbers are of
the spec at `2acfa0be`.

Tally: 0 / 0 / 0 / 1

## r226 Nits

| r226 | Status | Where |
|---|---|---|
| N-1 | partly | L6054 still a stub (N-1 below) |
| N-2 | resolved | L6012-6013, L7568 |
| N-3 | resolved | L7919-7920 |
| N-4 | resolved | L6137-6138 |
| N-5 | resolved | L6116-6118 |

N-1 detail: the three §3/§4 stubs and the L6108 pair are reflowed
(L7319 on, L8378 on, L6105-6110). The L6054 stub that r226 listed first
was not touched: the reflow began at the next line.

## Verified (no finding)

- Word-level check: both versions were split into tokens with the `>`
  markers and indents stripped, then diffed. Every difference is an
  intended r226 edit (hedge wording, "pointer"/"as", the N-3/N-4/N-5
  text, the r226 tally line, shifted "Cited by" numbers). No word was
  lost or altered by the reflow.
- The `mk encode --xpub … --origin-fingerprint … --origin-path …
  --policy-id-stub …` span (L8390-8391): command text identical word for
  word. It opens on one line and closes on the next, as before. All
  other backtick spans are unchanged in text and pair within their
  lines or paragraphs.
- "Cited by" numbers: all 26 were shifted by +1 or +2 and each lands on
  the line its old number named (the last, L7926, is the end of the
  paragraph that L7924 ended).
- Style on every added line: at most 74 characters (counted as
  characters), no list-marker starts, no gendered pronouns, backticks
  and double quotes even per hunk. The new *default* (r226 N-2 at
  L6013-6015) gives its reason. The only short added lines are
  paragraph ends (L7920, L7313 "purpose number, refused naming it.")
  or forced by a long next token (L6106 before a 56-character test
  name; L6085 before a 29-character branch name).
- Review line L6155-6158 lists r223 to r226 with 0/5/9/6, 0/1/3/5,
  0/1/1/3, 0/0/0/5.
- N-3 now reads "the engraving can be compared with <N>, the count as
  typed, whatever the kit"; N-4 reads "`let check =` kept, L134's
  `} else ` dropped"; N-5 pins both refusals' text and "<N>, and with"
  for the checksum one.

## Nit

**N-1. L6054 is a ragged stub.** `> refusal, "mixed case refused", but
no text,` is 45 characters and the next line (L6055) starts "which the
build's `error.rs` ...", which fits (45 + 6 = 51).

*Fix:* reflow from L6054 to the end of the paragraph, for example
`> refusal, "mixed case refused", but no text, which the build's` /
`> `error.rs` gave as its own *default*; the text is now spec text. It`
and so on, as the fold already did from "names `create` alone".

## Disposition (spec thread)

- N-1: folded. The stub at L6054 was reflowed to where the line breaks
  meet the old text again (L6085); the status entry's "Cited by" line
  numbers at or past that point were shifted by one, checked line by
  line against 2acfa0be. Word diff: no word changed.
