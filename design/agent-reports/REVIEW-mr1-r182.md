# REVIEW-mr1-r182: re-check of the r181 fold, md-codec dependencies

C / I / M / N = 0 / 0 / 0 / 2

## Scope

`git diff HEAD~1 -- design/SPEC_refugium_mr1.md` at e394b63 (branch
`claude/project-thread-4ymwbf`), the fold of `REVIEW-mr1-r181.md`
(0 / 0 / 2 / 2; N2 deliberately left): the status entry's Reviews
line (~L4475), §3 ~L5477, §4 ~L6271-6278 and §9 Mandatory follow-ups
~L17258-17262. Each site read in context. md-codec facts taken from
the r181 report (private `fn build_liana_internal_key`, `<0;1>` by
md-codec's spec, `ChainIndexOutOfRange` for c >= 2, `chunk::
split_unadmitted` new in 0.48.4, `wrap_payload` over
`encode_payload_unadmitted` older). Added lines checked: none over
74 chars (`awk 'length>75'` on the diff's added lines: none), no
trailing spaces, no gendered pronouns, no double quotes added,
backticks even (42), parentheses balanced across each hunk (the
three unbalanced added lines pair up with their neighbours).

## Status of r181 findings

- M1 fixed. L17258-17262 now says Q17 is done: 0.48.4 shipped
  `chunk::split_unadmitted`, and the single-string form was already
  `codex32::wrap_payload` over `encode_payload_unadmitted`. Agrees
  with §3 (L5475-5478) and with Q17.
- M2 fixed. The "cannot be reused as-is" and "hard-codes ... silently
  emit member (0, 0)'s internal key" wording is gone; §4 now says
  md-codec derives the key at `<0;1>` by its own spec, recorded
  wont-fix, so `mr` does not use it for members and derives `/c/*`
  and `/c+1/*` from `liana_unspendable_xpub` itself. "Itself" appears
  once; no defect framing; the private-fn point is covered by "does
  not use it".
- N1 fixed. L5475-5476 uses the prose form "`codex32::wrap_payload`
  over `encode_payload_unadmitted`", as Q17 does.
- N2 left on purpose; the status entry's note is accurate (§3 names
  `chunk::split_unadmitted` ten lines after the "Which form" text).
- Review line: r179 0 / 0 / 2 / 2 folded, r180 (Sonnet) 0 / 0 / 0 / 1
  folded, r181 0 / 0 / 2 / 2 folded. Counts match each report's
  header (r180 header checked). r180's single nit was a ragged-line
  reflow note, and "folded" for it is loose but harmless since the
  r180 text records no fold; not a defect.

## Findings

### N1. §4 "whatever the member's chain" overstates (L6273)

"derives this key at `<0;1>` by md-codec's own spec, whatever the
member's chain": for a chain c >= 2 the function returns
`Error::ChainIndexOutOfRange` rather than deriving at `<0;1>`, so the
clause is true only for chains 0 and 1. Harmless to the design (the
point is that `mr` does not use it), but inexact.
Fix (optional): "derives this key at `<0;1>` only, by md-codec's own
spec".

### N2. §4 ragged short line (L6278)

The edit left "and `/c+1/*` itself. Test" followed by a break before
"vectors cover ...". Nothing wrong in meaning or limits; same class
as r180 N-1.
Fix (optional): reflow the paragraph tail.
