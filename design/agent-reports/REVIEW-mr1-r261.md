# REVIEW-mr1-r261

Scope: re-review of the fold of r260, `git diff 93989126 142003fb --
design/SPEC_refugium_mr1.md design/FOLLOWUPS.md`, branch
`claude/spec-thread-4-vlz8ap`. The build was read at
`origin/claude/project-thread-o0042a` `9b0460ca`. Line numbers are at
`142003fb` unless marked `93989126`.

Tally: C / I / M / N = 0 / 0 / 0 / 2

## Summary of checks

- **(1) Each r260 finding.** All 14 are folded as asked.
  - M-1: FOLLOWUPS L1228 now ends "go with that clause (item (8))".
  - M-2: item (10)'s Build impact names the `m9_guard.rs`
    `every_error` instance (L4528), `<list>` of two seats.
  - M-3: item (8) names `jf8_badv_m3_mixed_note_names_the_seat_and_its_
    plate_remints` (L609); item (10) names the L307 and L402 rows, their
    TRACE rows and the `mixed` case of the `up_mixed()` loops (L382,
    L427).
  - M-4: the seating rule reads "on a card with the TLV ... not by the
    TLV alone (a `--no-fingerprints` card keeps its rule)".
  - M-5: item (10) now reads "which the build does (not yet built;
    ruled, ...)".
  - M-6: reason and §7 text both reworded (see N-1 below).
  - M-7: see below.
  - N-1: "for <list>", `<list>` "seat @1" or "seats @0 and @2" (§5c
    L13506 to L13513, item (10) L7496, FOLLOWUPS L1228).
  - N-2: §7 `upgrade`'s order of admission (L19344 to L19345) now says
    "not yet built".
  - N-3: item (11) adds the `jf6_items.rs` L3696 re-pin.
  - N-4: item list gains "(8)'s dropped clause"; FOLLOWUPS "r256 I-1 to
    r259".
  - N-5: the *default* of item (9) now has its reason, in the entry and
    in §5c (L12396 to L12399).
  - N-6: Tier is `v0.1-blocker` for (10) and the changes it keeps, the
    rest `v0.1-nice-to-have`.
  - N-7: see N-2 below.
- **Build citations at `9b0460ca`, all exist and name what is said:**
  `m9_guard.rs` `every_error` L4528 (and the "no fixture for" assertion
  at L5641); `jf8_b_advice.rs` `up_mixed()` L60, rows L307, L402, L609,
  `("mixed", up_mixed())` at L382, `up_mixed()` in the `for u in [...]`
  at L427, L558 unchanged; `jf8_pr63.rs` L185; `jf6_items.rs` L3696
  (`assert!(!e.contains("can be handed out")`); `create/uprun.rs`
  L199 to L210 (the path is `crates/mr-cli/src/create/uprun.rs`, as the
  entry says); `current.rs` `within_scan_refusal` (in `mr-codec`) L54 to
  L83 as before. No other test file issues a mixed md1 (grep over
  `crates/*/tests`).
- **M-7.** The own-seat check line (L13552 to L13563) now prints
  `"THEIR_DEVICE_RECORD"` "only where the kit's notes give no
  `--seat-check` value", which agrees with §6's closing checklist
  (L16573 to L16583: the record is printed only where the card declares
  no fingerprint other than `00000000` for a filled seat and the kit
  notes give no value; the kit-note card has none by construction) and
  with §5c's typed-letter form (L11907 to L11911). The added reason cites
  journeys r8 R8-5, which exists (L13444, L13727, L16583).
- **(3) Citations.** I mapped `93989126` to `142003fb` by a line diff
  and compared every changed hunk of the spec. Outside the r260 entry:
  337 citations at or above L7000, 0 wrong; the 8 the line map could not
  pair sit in the two rewrapped regions (§5c bag step L12396 to L12401,
  §7 `current` L20919 to L20956) and land on the same words by text. In
  the entry: all 38 distinct spec ranges are the old ranges mapped, but
  the four intended re-aims (L13548 to L13563, L19343 to L19345,
  L20924 to L20945, L20956 to L20967), which I checked by text; each
  starts and ends on the words it names. 375 citations checked in all.
  Citations below L7000 and every code, manual, errata and review number
  are unchanged except the intended `r260`, `R8-5` and the new build
  rows.
- **(4) House style.** No line the diff adds exceeds the file's
  existing 76-character blockquote width (no new line over it by
  characters); `(`, `"` and backtick counts are as before the fold (the
  spec's one-paren surplus predates it). "ruled" is added only for the
  19:55 owner ruling. Both new *default* clauses (M-7, N-5) give reasons.
  The trailing "@REVIEWS" is intentional and kept.

## Findings

### N-1: "less than 1 day" is called a `current` text, but as built `address` and `member` print it too

- **Where:** spec L20941 to L20943 (§7 `current`, the ST-B10 sentence);
  r260 M-6's fix text.
- **Problem:** the new text says "as built such an <N> reads 'less than
  0.1 years', or 'less than 1 day' in `current`, though a smaller unit
  can give it back". As built, `mr-codec/src/current.rs`
  `within_scan_refusal` (L54 to L83) takes `days` from `address` and
  `member` and, for them, prints "less than 1 day" the same way (and
  after the build still prints it, item (12): "'less than 1 day' there").
  "in `current`" reads as if the other two never printed it as built.
- **Evidence:** `let (unit, suffix, less) = if m >= DAY || days { (DAY,
  "d", "less than 1 day") }` at `9b0460ca` `mr-codec/src/current.rs`
  L69 to L72.
- **Fix:** replace "or "less than 1 day" in `current`, though a smaller
  unit can give it back, and only a lead below" with "or "less than 1
  day", which `current` can give back in hours (`address` and `member`
  keep it), and only a lead below".

### N-2: N-7's "the other names no KEY" is not what the build prints

- **Where:** spec L19224 to L19225 (§7 `upgrade`, review r1 N-5 text).
- **Problem:** the new words "the `--seeds` form asks for 'seat @<i>'s
  xpub' and the other names no KEY" are false of the second form: both
  forms begin "... so give it as `--keys @{i}=KEY`" and only the tail
  differs. The error came in with r260 N-7's own fix text. What the
  other form lacks is the xpub request, not a KEY.
- **Evidence:** `crates/mr-cli/src/create/uprun.rs` L204 to L209 at
  `9b0460ca`: the common format string carries `--keys @{i}=KEY`, and
  `why` is "; `mr` never generates a seed" without `--seeds`.
- **Fix:** replace "and the other names no KEY" with "and the other
  ends "`mr` never generates a seed"".
