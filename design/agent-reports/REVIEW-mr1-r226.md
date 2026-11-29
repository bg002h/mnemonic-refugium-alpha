# REVIEW-mr1-r226 — re-review of the r225 fold (f208823d)

Scope: `git diff c3fffd7d f208823d -- design/SPEC_refugium_mr1.md`, the
fold of `REVIEW-mr1-r225.md` (0 / 1 / 1 / 3) into the §4 status entry
"Journeys round 6 fix-list items" and §3 *Card length* / `repair`. The
build was read at `2a3ba11` (`git -C /home/claude/mr-build show
2a3ba11:<path>`). Line numbers are of `design/SPEC_refugium_mr1.md` at
`f208823d`.

Tally: 0 / 0 / 0 / 5

## r225 findings

| r225 | Status | Where |
|---|---|---|
| I-1 | resolved | L6004-6008, L7563-7569, L7901-7919, test row L6115-6117 |
| M-1 | resolved | L6106-6108 |
| N-1 | resolved | L6006-6007 (comma gone) |
| N-2 | resolved | L6135-6141 (one Nit left: N-4 below) |
| N-3 | not resolved | the rewraps leave new short lines: N-1 below |

I-1 in detail:

- Both refusal tails hedge "where it has one": the checksum tail
  (L6004-6006, L7913-7915) and `repair`'s (L7563-7565).
- The checksum tail now reads "compare them with <N>, and with the card
  length …", as r225 proposed, so it works with any kit.
- The old-kit gap is a *default* with a reason (L7901-7905: "kits
  outlive the release that wrote them, and every set minted before it
  has kits without the length; the engraving and <N> are compared in
  every case"). The status entry's default (L6007-6008) names the
  same gap.
- A test row for a kit without the length is there (L6115-6117).
- No chunk-equality fallback was added. A grep for "chunks but the
  last" finds nothing new.

## Verified (no finding)

- Build cites at `2a3ba11`:
  - `repair.rs` L109 is `let truncated = matches!(`. `pre_release`
    closes at L118.
  - L122 is `let check = if truncated {`, and the arm closes at L133.
  - L134 is `} else if pre_release && fixed {`, and L134-137 are the
    two pre-release arms.
  - `pr35_purpose_number.rs` L145-146 is the doc comment, L147 is
    `#[test]` and L157 is the closing brace of
    `pr35_header_purpose_truncated_refused`.
  - `m13a_create_guard.rs` L452 is
    `has(&o, &format!("card length: {symbols} symbols in 1 string"))`.
    L469 is `has(&o, &format!(" symbols in {n} chunks"))`.
- The word diff (`git diff --word-diff c3fffd7d f208823d`) shows no
  lost or altered words. Apart from the intended additions, every change
  is a `>` marker moving with a rewrap, the "Cited by" line numbers, or
  the r225 fixes themselves:
  - "row" became "rows" and gained "and L469 …".
  - "arm" became "arm's body …".
  - L108 became L109, and L146 became L145.
  - The r225 tally line was added.
  - The old clause "then having only the run's line, if kept" was
    replaced by the hedge and its default.
- The "Cited by" numbers were all shifted by the right amounts (+5
  before L7309, +4 after it, and +8 past §3 *Card length*). Each one
  lands on the line its old number named (spot-checked L7294, L7303,
  L7317, L7488, L7496, L7587, L7597, L7875, L7924, L8332, L8375,
  L10820, L10823, L14867, L14879, L15457, L15462, L15875, L15961,
  L15963, L16545 and L16546).
- Style on the added lines:
  - Every line is at most 74 characters, counted in characters.
  - No line starts with a list marker.
  - There are no gendered pronouns.
  - Backticks and double quotes balance in each changed paragraph.
  - Every new *default* gives a reason.
- No new inconsistency with the rest of the spec. The pointer's text
  occurs only at L6004-6006, L7563-7565 and L7913-7915, and all three
  carry the hedge.

## Nit

**N-1. r225 N-3 is not resolved, and the fold adds short lines
(L6054-6055, L7317, L8376-8377, L6108-6109).** Each of r225's three
stubs was merged with the line after it, without reflowing the rest of
its paragraph. That leaves short lines of 45/42, 38 and 53/32
characters:

- `> refusal, "mixed case refused", but no text,` /
  `> which the build's `error.rs` gave as its`
- `  frozen per version, like the formula` (then `  and the coin types
  (Versioning, below).`)
- `    card's and the key's master fingerprints are one,` /
  `    a seed that disagrees with a`

The M-1 fix adds a new pair at L6108-6109:
`> {n} chunks", review r225 M-1), every kit-notes snapshot` (57) /
`> and vector that carries a digest line, and` (44).

*Fix:* reflow each paragraph from the short line to its end, or until
the breaks line up again. For example:

- L6054 on: `> refusal, "mixed case refused", but no text, which the build's` /
  `> `error.rs` gave as its own *default*; the text is now spec text. It` …
- L7317 on: `  frozen per version, like the formula and the coin types
  (Versioning,` / `  below). The card names …` …
- L8376 on: `    card's and the key's master fingerprints are one, a seed
  that` / `    disagrees with a record or plate at the seat's path blames
  that key` …
- L6108 on: `> {n} chunks", review r225 M-1), every kit-notes snapshot and
  vector` / `> that carries a digest line, and` …

**N-2. "The tail is the checksum refusal's" is no longer exact
(L7568-7569; also L6011-6012, "the same pointer, its tail
included").** The checksum tail now opens "<N>, and with the card
length …", but `repair`'s opens "compare them with the card length …".
The pointer is the same; the tails are not.

*Fix:* at L7568 say "the pointer is the checksum refusal's". At L6012
say "the same pointer, hedged as there". `repair`'s base text already
says "count its characters and check each against the engraving", so
it needs no "<N>, and with".

**N-3. The reason at L7918-7919, "<N>, the count as typed, can be
compared with any kit", misstates the comparison.** <N> is compared
with the engraving. A kit without the length has nothing to compare it
with.

*Fix:* "the engraving can be compared with <N>, the count as typed,
whatever the kit".

**N-4. "`let check =` kept for L134's `if pre_release && fixed`"
(L6136-6137) leaves out the `} else ` that L134 also carries.** That
text has to go when the arm's body is deleted.

*Fix:* "(L122 to L133, `let check =` kept, L134's `} else ` dropped)".

**N-5. The test row "a kit without the length, the refusals unchanged
but for 'where it has one'" (L6115-6117) tests nothing the kit
changes.** Neither refusal reads a kit, and "unchanged" has no stated
baseline.

*Fix:* "the checksum and `repair` refusals' text, which reads no kit,
pinned with 'where it has one' and, for the checksum refusal, '<N>,
and with'".
