# REVIEW-mr1-r225 — re-review of the r224 fold (40be257c)

Scope: `git diff 1c751b77 40be257c -- design/SPEC_refugium_mr1.md`
(the fold of `REVIEW-mr1-r224.md`, 0 / 1 / 3 / 5) into the §4 status
entry "Journeys round 6 fix-list items" (L5953-6155) and the body
passages it cites, with `git diff ccbdfd60 40be257c` for context. The
build was read at `2a3ba11` (`git -C /home/claude/mr-build show
2a3ba11:crates/<path>`). Line numbers are of
`design/SPEC_refugium_mr1.md` at `40be257c`.

Tally: 0 / 1 / 1 / 3

## r224 findings

| r224 | Status | Where |
|---|---|---|
| I-1 | resolved | L5984-5987, L7872-7879, L7882-7885, L6094-6095 |
| M-1 | resolved | L7900-7902, L6001-6003 |
| M-2 | resolved | L6128-6140 (cites slightly off, N-2 below) |
| M-3 | resolved | L8342-8346, L8363-8367, test rows L6123-6125 |
| N-1 | resolved | L7298-7300, L6032-6034 |
| N-2 | resolved | L6006-6010, L7910-7916 ("as built") |
| N-3 | resolved | L7558-7564 (same tail, reason given) |
| N-4 | partly | test dropped, clause added (L7902-7905), but the pointer it exposes is left unhedged: I-1 below |
| N-5 | resolved | L7873-7875, L7891-7892, L5997 |

## Verified (no finding)

- Build cites added in this fold, at `2a3ba11`:
  - `error.rs` L2266-2268 is the `HeaderTruncated` doc line,
    `#[error("the card header ends inside its {0} field")]` and the
    variant. L3456 is `fn non_minimal_why`, the per-field model.
  - `pr35_purpose_number.rs` L230-231 is the truncated row's name and
    its bare text. L146-157 holds `pr35_header_purpose_truncated_refused`
    and its `assert_eq!` on the bare text (start line, N-2).
  - `repair.rs` L134-137 are the two pre-release arms. L122-133 is the
    `if truncated` arm. The binding and `pre_release` are L109-118
    (N-2).
  - `m13a_create_guard.rs` L452 is
    `has(&o, &format!("card length: {symbols} symbols in 1 string"))`.
  - All eleven named snapshots exist and each carries a "card length:
    … symbols in …" line (`3of5` L27, `older12` L30, `decaying` L25,
    `stress` L2265, `pe__create_height8_out` L351, `oh` L24, `oh_tr`
    L25, `nums` L20, `role_vault` L24, `block_table_seeds` L24,
    `word1_abandon` L24). No other snapshot carries the line.
  - `create.rs` L2884-2894 builds the line with `chars().count()` and
    `fmt_int`. Upgrade has no separate print site. `common.rs` L231-238
    is the checksum refusal's tail. `kits.rs` `KitCard` L583 and
    `digest_line` L2458-2476 are unchanged from r224's reading.
- The "characters, `mr1` included" switch is applied everywhere the
  run's line is quoted (L5984-5987, L7872-7885, L6094-6095). The only
  remaining "<n> symbols" whole-string texts name the build's current
  form (L5985, L7878, L6106), and they say so. Every other "symbols"
  in the spec counts data-part symbols or bits-to-symbols sizes (L7105,
  L7347, L7541, L9541-9549), which agrees with §3's definition. §7
  `create` (L15867) and `upgrade` (L16537) say only "the card length".
  The manual lockstep sentence (L6143-6148) defers (3) to "when built",
  which covers the new unit word.
- The "Cited by" list lands on the named passages: L7289, L7298-7313,
  L7484-7492, L7557-7565, L7583-7593, L7871-7916, L8324-8367,
  L10812-10815, L14859-14871, L15449-15454, L15867, L16537-16538 and
  L15953-15955.
- No text was lost. The removed test, "a move's 'old set' line", was
  dropped on purpose (r224 N-4). "Where the run's line keeps the
  build's 'symbols'" was superseded by I-1's fix. "Current or marked
  'old set'" was replaced by the old-pair sentence.
- Style:
  - Every added line is at most 74 characters, counted in characters.
  - No added line starts with a list marker.
  - There are no gendered pronouns.
  - Backticks, double quotes and parentheses balance in the status
    entry and in each body paragraph.
  - Every new *default* gives a reason.
  - Rewraps stay local, though three leave ragged lines (N-3).

## Important

**I-1. The pointer to "your kit notes' digest line" is false for
every set minted before this lands, and it says nothing to such a user
(L6004-6008, L7559-7561, L7902-7909).**

The fold now states the gap in the body: "a kit line written before
this has none, the refusal's pointer below then having only the run's
line, if kept" (L7903-7905). The status entry agrees: "a kit written
before this none" (L5998-5999). Neither refusal hedges, though. The
checksum refusal ends "compare them with the card length on your kit
notes' digest line (the `card length` line `mr create` or `mr upgrade`
printed)". `repair`'s refusal carries the same tail.

Every set that exists today has kits without the length. An heir who
recovers decades later from such a kit meets a refusal that names a
line the kit does not have. The parenthesis reads as a gloss on that
line, not as a second source. Even if it were read as a fallback, it
fails for this user in two ways:

- The run's output is rarely kept, and an heir never had it.
- A pre-landing run's line reads "card length: 550 symbols in 6
  chunks". It gives a total and no <runs>. The spec's own reason at
  L7885-7887 says that "a total cannot be compared with" one string's
  length.

So for the sets that exist now, item 3's purpose is lost without
notice, at the moment recovery matters most. The body sentence that
admits this is a bare statement, with no *default* and no reason.

The text the refusal adds is "not yet built", so the fix costs
nothing in code.

*Fix:* in §3 *Card length* (L7907-7909), the status entry
(L6004-6006) and `repair` (L7559-7561), make the new tail:

> "the card length on your kit notes' digest line, where it has one
> (the `card length` line `mr create` or `mr upgrade` printed)"

For the checksum refusal, whose as-built text is "count the engraved
characters and compare them with", make it:

> "<N>, and with the card length on your kit notes' digest line, where
> it has one (the `card length` line `mr create` or `mr upgrade`
> printed)"

That comparison works with any kit, because <N> is the count as
typed.

Then turn L7902-7905 into a *default* that gives its reason:

> "… and a kit line written before this has none, so the pointer says
> 'where it has one' (*default*: kits outlive the release that wrote
> them, and every set minted before it has kits without the length;
> the engraving and <N> are compared in every case)"

Add a test row: a kit without the length, with the refusal unchanged
but for the hedge.

Do not add "a card's chunks but the last are of one length" as a
fallback. It holds for the build's `chunk_sizes`, but the spec does
not pin the rule for every release; it states it only at L7887. Pin it
first if it is wanted.

## Minor

**M-1. Build impact (3) misses a second `m13a_create_guard.rs` row
(L6105-6106).** At `2a3ba11`, `m13a_create_print_length_scan_cost`
(L469) also asserts `has(&o, &format!(" symbols in {n} chunks"))`.
With "<n> characters, `mr1` included, in <k> chunks: <runs>", that
substring no longer occurs, so the test fails.

*Fix:* "the rows `m13a_create_guard.rs` L452 ("card length: {symbols}
symbols in 1 string") and L469 (" symbols in {n} chunks")".

## Nit

**N-1.** At L6006 a stray comma comes before the parenthesis:
`` `mr upgrade` printed)", (*default*, not yet built: … ) ``. Drop the
comma: `printed)" (*default*, …), and its "string <i>"`.

**N-2.** The Build impact (7) cites are slightly off (L6131-6136):

- "keeps the `truncated` binding in `pre_release` (L108 to L118)":
  L108 is a comment, and the binding starts at L109, as r224 M-2's fix
  said.
- "deletes the `if truncated` arm (L122 to L133)": L122 is
  `let check = if truncated {`, so the deletion must keep `let check =`
  on L134's `if pre_release && fixed`. Say "the arm's body, L122 to
  L133, `let check =` kept".
- The `pr35_header_purpose_truncated_refused` range L146 to L157
  starts inside its doc comment, which is L145-146. Use L145 to L157,
  or L147 to L157 for the test alone.

**N-3.** Three local rewraps leave ragged short lines:

- L6053 `> refusal, "mixed`, before `> case refused", but no text…`;
- L7312 `  frozen per`, before the old short line
  `  version, like the formula`;
- L8368 `    card's and the`.

Reflow each line with the line after it. Each change stays inside its
own paragraph.
