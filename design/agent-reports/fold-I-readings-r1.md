# Review r1: "Build readings of fold I (spec PR 74)" (commit 7176c23e)

Reviewer: adversarial review agent, 2026-10-11. Scope: `git show 7176c23e`
(spec §4 entry, the body edits, FOLLOWUPS, the allowlist), checked against
SPEC_ERRATA "Fold I: one mr1 card per seed set (build)", the FOLLOWUPS
entries named in the brief, `design/CONTINUITY_fold_I_build.md` items 1-13,
and the built code at `0cd11ab7`.

Tally: **0 Critical / 4 Important / 9 Minor / 2 Nit**.

## What passes

- **Quoted build texts match the code word for word:** the `mr root` input
  errors (`error.rs:4519`, `:4528`, `:4503`); T7 (`error.rs:4539`, exit 1
  per TRACE `fi_create_root_t7_…`); both help lines (`main.rs:129-132`;
  clap joins the doc-comment lines); all nine `--shapes` errors
  (`create/shapes.rs:64-166`, `MAX_SHAPES` 8); T14's listing
  (`common.rs:2211`, `card.rs:1153`); the `shape <k>: ` prefixes
  (`verify.rs:650`, `create.rs:2431/3061/4010`); `upgrade --room`
  (`create.rs:1748`); `units --shape` (`units.rs:36`); the " or " stub join
  (`plates.rs:979`); T6 "the last" seat (`rootrun.rs:308`, `.rev()`); T11m
  "first unused" (`rootrun.rs:291`); "key record" (`rootrun.rs:224`);
  "shapes 0, 1 and 2" (`rootrun.rs:653-655`).
- **Owner rulings, times and labels** match the errata table and FOLLOWUPS:
  07 23:34 "Warn per shape", 07 23:56 "Check every seat", 08 00:11 "Every
  card", 08 05:00 "Drop it for now", 08 09:17 "Wait for spec", 07 23:31
  "Clean them", 08 09:18 (A), 08 13:48 "Per shape" (WR2-M2, `114172b6`).
- The per-shape heir rule is strictly stronger than the card-wide one, so
  it refuses more and exposes nothing. T6's no-role form agrees with
  "Its letter must be in the creator's or an heir's role" (L14045). The
  root-plate hot-path form gives a correct and conservative storage
  instruction. No other place in the spec still states "always chunked",
  "about 5 chunks" or the weaker-shape warning. The fold I entry's own
  Build impact (2) mention at L9095 is history.
- **No edit inside the §5c procedure blocks or fold H's "If a seat's key
  is in doubt".** No diff hunk falls in L18228-L19306. `cargo test -p
  mr-cli --test cli_tests -- fh_items:: fi10_pointer:: jf6_items::
  jf8_items:: fi2_scan:: synops` passed 265 of 265.
- `python3 scripts/trace-quote-check.py`: 0 new, 190 allowlisted, 0 stale,
  0 unparsed (exit 0).

## Important

### R1-I1: 965 of the 1,011 re-mapped `L#####` citations land 1 or 2 lines early

- **Where:** every citation after L10190 that the commit re-mapped. Examples:
  `SPEC_refugium_mr1.md:8535`, `:8665`, `:8714`, `:8747` ("L18241 to
  L18347", fold H's procedure).
- **Evidence:** at the parent, `L18129` was the heading line "If a seat's
  key is in doubt". After the commit the heading is at L18242, but the
  citation says L18241, which is a blank line. The end `L18347` is now the
  line before the one it named at the parent (old L18235 "own seed, the
  `mr verify` line …" is new L18348).
- **Cause:** the commit shifted citations by +102, +108, +112, +116, +118,
  +121 and +128. The true shifts of the final text are +103, +109, +113,
  +117, +120, +123 and +130. The error starts at the §3 *Shapes* hunks:
  the body hunks grew after the shifts were worked out.
- **Count:** a difflib map of the old text onto the new, ignoring the
  `L#` tokens, gives an offset of −1 for 673 citations, −2 for 292, and
  0 for 46 (all in the region before L10100).
- **Why Important:** the citations are not normative. But the error is
  systematic, the commit introduced it, and it compounds at every later
  re-map.
- **Fix:** recompute the map from the final text (old line → new line
  through the matching blocks), apply it again to the citations that
  were cited at the parent, and check that each re-mapped line's content
  equals the content of the line it cited at the parent.

### R1-I2: no `owed-to-build` line for the stranded weaker-shape row

- **Where:** §4 entry's Build impact (L9358-9369, "every other item is as
  built (none)"); FOLLOWUPS `mr-fold-i-readings`, last bullet.
- **Evidence:** the body now says "`address --shape k` prints no
  weaker-shape line" (L10137). The TRACE row `fi_shapes_address_weaker_shape_line`
  (TRACE:5768) still quotes the dropped text. Its test
  (`fi4_shapes.rs:867-869`) is `#[ignore]`d, and it asserts that the
  warning **is** printed. The allowlist entry added by this commit has no
  closing commit owed anywhere: the FOLLOWUPS bullet mentions it without
  an `owed-to-build` status.
- **Rule broken:** CLAUDE.md's process gate wants one `owed-to-build`
  line per build-impact item. So the "(none)" claim is false.
- **Fix:** add a fourth item, "(4) rewrite row
  `fi_shapes_address_weaker_shape_line` to quote 'prints no weaker-shape
  line' and assert that J3's `address --shape 0` prints no such warning,
  un-ignore it, and drop its allowlist entry". Mark it `owed-to-build`
  in `mr-fold-i-readings` and name it in the §4 Build impact.

### R1-I3: the `upgrade --room` rule in §3 *Verbs* has the wrong condition and a dead pointer

- **Where:** `SPEC_refugium_mr1.md:10259-10261`, "`--room` with `--shapes`
  on an md1 without the path convention is refused (its text: FOLLOWUPS
  `mr-upgrade-room-text`)".
- **Evidence, condition:** `upgrade` takes no `--shapes`
  (`upgrade.rs:258` `shapes: None`). The build refuses `--room` alone on a
  non-convention md1 (`create.rs:1746`, `if a.room.is_some() &&
  u.md1.convention.is_none()`, `Failure::usage`).
- **Evidence, pointer:** item (11) adopts that text and closes
  `mr-upgrade-room-text`, so the body now points at a resolved entry that
  holds no text.
- **Effect:** the body rule disagrees with the build and with the text it
  adopts ("so `upgrade` cannot reserve room for later shapes on it").
- **Fix:** "`--room` on an md1 without the path convention is refused
  (usage: "`--room` needs the path convention: this md1 card's origin
  paths are not the Refugium path convention, so `upgrade` cannot reserve
  room for later shapes on it"; build readings of fold I, item (11))".

### R1-I4: the per-shape seats line owed to the build is under-specified

- **Where:** `SPEC_refugium_mr1.md:21716-21719`; FOLLOWUPS
  `mr-fold-i-readings` (8).
- **Evidence:** only the two-seat form "root <n> makes seats @<i> and
  @<j>" is given. The spec does not say:
  - the one-seat form;
  - the form for three or more seats;
  - what prints for a shape in which root <n> makes no seat;
  - where the line sits relative to the "alone spend … at once" and
    "after <delay>" lines (the build prints those per root).

  "one line per root, each prefixed … on a K ≥ 2 card, one line per
  shape" can be read as one line per root or as one line per (root,
  shape) pair. The owed rows for K = 1 and K = 3 will force the build to
  invent the very wordings this entry exists to remove. That is the same
  gap that left the line unbuilt (FOLLOWUPS `mr-fold-i-root-mode` (6)).
- **Fix:** state the following.
  - "root <n> makes seat @<i>" for one seat, and "seats @<i>, @<j> and
    @<k>" in seat order (the build's `and_list`) for several.
  - On K ≥ 2, one line per (shape, root) pair in which the root makes at
    least one seat, shape order then root order, each prefixed
    "shape <k>: ". A shape in which a root makes no seat prints nothing
    for that root.
  - These lines come first in the report, before the "alone spend"
    lines.

## Deferred (Minor / Nit)

- R1-M1 `SPEC:22450` and `:15398`: the kit note's "role with `hot` would hold every seat" and the refusal order's "an heir that holds every seat" do not say "per shape". On K ≥ 2 the `HeirEverySeat` text "would hold every seat" (`error.rs:2664`) names no shape.
- R1-M2 `SPEC:9289-9296` (item (2), from the errata): `m4_hdr_prop_roundtrip` is a proptest with no TRACE row. `d972077d` re-quoted `m4_hdr_slots_gt32_refused`, which the list omits.
- R1-M3 `SPEC:19322-19325`: §6 *Per shape* lists `verify`'s per-shape warnings as slot 0, equal rows, horizon and axis. The build also runs the own-wallet line and the unneeded-consent warning per shape (`verify.rs:646`, `:882`). Its per-shape warnings carry no "shape k" name on a K ≥ 2 card (`verify.rs:610`).
- R1-M4 `SPEC:9195`: the fold I entry's Build impact (13) still reads "unchanged: … `history.rs`, `create/sibling.rs`, … `verify.rs`" with no forward pointer to readings item (1). FOLLOWUPS says "amended".
- R1-M5 `SPEC:9341-9346`: item (11)'s list of FOLLOWUPS (6) renderings omits the plate line's `<L>` as a letter ("ms1 plate of D") and the `kit <name>: ` prefix on the two letter-A prints (`error.rs:550`, `:554`).
- R1-M6 `SPEC:9356`: "fold H's procedure steps 1 and 3 (`ceafa85a`)" omits step 3's second amendment, `214ea649` (FOLLOWUPS (12a)).
- R1-M7 `SPEC:21903-21906`: "a record there fills it, and `verify` then exits 0" overclaims: `verify` exits 0 only if every other check passes. Read "the omission alone then gives no exit 1". The rationale "so the line lists every printed set" is now only partly true.
- R1-M8 FOLLOWUPS `mr-root-mask-letter-on-no-role-text` says "the build does not refuse it". `--role` is mandatory (`create.rs:1913`), so `build_kits` refuses later with `SeatUnlisted` (`kits.rs:2204`): no root tail, after the chain, and its advice offers `cosigner:L`, which then hits T6. The no-role row should assert that T6 fires first (mask checks run before the kits, L21966 and L23095).
- R1-M9 `SPEC:22936-22937`: "and so does every other print of that kit that says to store seed <L>'s plate" names no print, and the owed row (9) covers only the hot-path line. Name the prints (none other at `0cd11ab7` as far as found) or drop the clause.
- R1-N1 `SPEC:22933-22935`: "alone spends … with root <n>'s passphrase if it has one" reads as a contradiction. Consider "(with root <n>'s passphrase, if it has one) spends the hot path".
- R1-N2 `SPEC:9298`: item (3) says "the largest P_k 1.8 % of the cap", while §3 says "of its cap". Same meaning; pick one.

0 C / 4 I / 9 M / 2 N
