# Review r2: "Build readings of fold I (spec PR 74)", r1 fold (commit 0b21faed)

Reviewer: adversarial re-review agent, 2026-10-11. Scope: the four r1
Importants (`fold-I-readings-r1.md`) as folded by `0b21faed`, and any new
Critical or Important in `git diff 7176c23e 0b21faed -- design/SPEC_refugium_mr1.md
design/FOLLOWUPS.md` (pure citation-number changes ignored). Checked
against the code at `0b21faed` (= `0cd11ab7` for `crates/`).

## R1 items: status

- **R1-I1 (citations): fixed.** A difflib map of master (`0cd11ab7`) onto
  `0b21faed`, with every `L####` token masked, matched 27,950 old lines.
  Of the cites ≥ L7000 on lines that differ from master, 1,011 point at
  the line their master cite named; 0 do not. Three cites hit a target
  line this change itself edited; each lands on the edited line that
  replaces the old one, so the cite is right:
  `SPEC:7024` and `:7234` "L21927 to L21931" (old L21784, the T20
  "listed too, as SEEDS_YOU_HOLD lists it" line that item (10) split),
  and `SPEC:9001` "L10137 to L10278" (old L10158, the last line of the
  §3 *Verbs* bullet that item (11) rewrote). No unchanged line kept a
  stale cite: 0 misses. No new or rewritten line adds a cite ≥ L7000.
- **R1-I2 (weaker-shape row owed): mostly fixed.** Item (4) is in the
  §4 Build impact (`SPEC:9366-9371`) and in FOLLOWUPS `mr-fold-i-readings`
  (`FOLLOWUPS.md:2307`) with `owed-to-build`. But the test it owes points
  at the wrong shape (R2-I2 below).
- **R1-I3 (`upgrade --room`): text fixed; one owed row is still wrong.**
  The §3 *Verbs* text (`SPEC:10276-10281`) matches `create.rs:1746-1749`
  word for word: the condition is `a.room.is_some() &&
  u.md1.convention.is_none()`, the kind is `Failure::usage`, and the
  string is the same. `UpgradeArgs` (`upgrade.rs:30-60`) has no
  `--shapes`, and `upgrade.rs:258` sets `shapes: None`.
  `python3 scripts/trace-quote-check.py` exits 0 ("0 new, 192
  allowlisted; 0 stale; 0 unparsed"). Against master the allowlist
  adds exactly three entries: `fi_shapes_address_weaker_shape_line` and
  the two `fi_shapes_upgrade_room_*` rows. One of those two rows is
  vacuous (R2-I3).
- **R1-I4 (seats lines, hot-path note): forms fixed; placement is still
  open.** These are now decided:
  - the one-, two- and three-or-more-seat forms;
  - ascending card-seat order, with commas and " and " before the last;
  - the "shape <k>: " prefix;
  - no line for a shape in which the root makes no seat;
  - the stream (non-secret).

  The hot-path note is exact. It gives the full replacement text and
  the kit condition: the role lists <L>, and the kit holds no ms1 plate
  of <L> because root <n> made it. Its "(child <len>/<i>)" is the
  existing `h.child_text()` (`kits.rs:2841-2843`), and the "no ms1
  plate for hot seat" line it leaves unchanged exists as described
  (`kits.rs:4303`). The seats lines' position is still undecided
  (R2-I1).

## Important

### R2-I1: the seats lines' position has two readings, and the build's root report already starts with other lines

- **Where:** `SPEC_refugium_mr1.md:21736-21747` ("the report's first
  lines … they print where the report's other non-secret lines print,
  before "root <n>'s children alone spend …""); `FOLLOWUPS.md:2309`
  ("first among the report's non-secret lines").
- **Evidence:** `create`'s report holds many non-secret lines before
  the root lines. `rootrun::report_lines` is called mid-run
  (`create.rs:3900`), after the seed-count, cross-card and hot lines.
  `report_lines` itself (`rootrun.rs:566-580`) opens with:
  - each root's "root <n> is on no signer: …" line (§5c, `SPEC:13778`);
  - then every "seed <n> (seat @<i>) has letter A, like root <n>: …"
    line (`SPEC:13958`);
  - only then the per-root "children alone spend" and "after <delay>"
    lines (`rootrun.rs:590-660`).

  Both the spec and the FOLLOWUPS text can be read two ways:
  - (a) literally first, ahead of the whole `create` report or at least
    ahead of the "on no signer" and letter-A lines;
  - (b) anywhere before the first "children alone spend" line, for
    example right after the letter-A lines.

  The words "before "root <n>'s children alone spend …"" carry `<n>`, so
  a reader may also interleave them per root: root 0's seats lines, then
  root 0's alone-spend lines, then root 1's. The nesting "for each root
  <n> in order, and on a K ≥ 2 card for each shape <k> in order" reads as
  root-major, but it does not say so. The implementer must choose the
  position. The (8) rows for K = 1 and K = 3 will pin whatever the
  implementer chose, which is the judgement this entry exists to remove.
- **Fix:** name the anchor in `create`'s code order. For example: "the
  seats lines are the root report's first lines: in a `--root` run they
  print immediately before the first "root <n> is on no signer" line,
  all roots' seats lines together, root-major (root 0's lines in shape
  order, then root 1's), and none between the per-root "alone spend"
  lines". Say the same in FOLLOWUPS (8) in place of "first among the
  report's non-secret lines".

### R2-I2: item (4)'s owed test checks the shape that never warned

- **Where:** `SPEC_refugium_mr1.md:9368-9371` and `FOLLOWUPS.md:2307`
  ("turned to assert that `address --shape 1` on a two-shape card prints
  no such line").
- **Evidence:** the row's fixture is J3, a three-shape card: shape 0 is
  2-of-3, shape 1 is 3-of-5 and shape 2 is 2-of-2 (TRACE:5768;
  `fi4_shapes.rs:871-873`). Under the dropped rule, only
  `address --shape 0` warned (naming `shape 1 (id x₁)`), and
  `address --shape 1` warned of no shape (`fi4_shapes.rs:885-900`, and
  TRACE:5768: "`address --shape 1` warns of no shape"). So "no line on
  `--shape 1`" already held under the old rule. A build that still
  printed the weaker-shape warning on shape 0 would pass the owed test.
  "a two-shape card" also names no fixture, while the existing test
  uses J3, which has three shapes.
- **Fix:** "un-ignored and turned to assert that, on journey J3's card,
  `address --shape 0` (the run the row now makes) exits 0 and prints no
  `warning: ` line containing `shape 1 (id x₁)`, and no `warning: `
  line containing " (id " at all". Keep the existing `--shape 1` check
  as a second assertion if wanted. Write the same in FOLLOWUPS (4).

### R2-I3: re-quoting `fi_shapes_upgrade_room_with_shapes_non_convention_refused` leaves a row that tests clap, not the rule

- **Where:** `SPEC_refugium_mr1.md:9378-9382` and `FOLLOWUPS.md:2311`
  (item (11): the two rows are "re-quoted to its new text … (the refusal
  is as built)"). The affected row is TRACE:5775 and its test is
  `fi4_shapes.rs:1135-1145`.
- **Evidence:** the test runs `upgrade --room 4 --shapes FILE` and
  checks only exit 2 and the absence of "card digest:". `UpgradeArgs`
  (`upgrade.rs:30-60`) has no `--shapes`, so clap refuses an unknown
  argument with exit 2 before the `--room` check (`create.rs:1746`)
  runs. The test passes whether or not the rule exists. The new §3 text
  says "`upgrade` takes no `--shapes`", so the row's scenario
  (TRACE:5775, "`upgrade --room 4 --shapes FILE` … refused") names a
  flag that the spec now says does not exist. Re-quoting alone keeps a
  TRACE row that claims coverage it does not give. The implementer must
  decide whether to retire the row, rewrite it, or keep it. That is
  exactly the judgement R1-I3's fold was meant to settle.
- **Fix:** decide it in item (11) and FOLLOWUPS (11). For example:
  "retire `fi_shapes_upgrade_room_with_shapes_non_convention_refused`
  (its TRACE row, its test and its allowlist entry): `upgrade` takes no
  `--shapes`, and `fi_shapes_upgrade_room_non_convention_md1_refused`
  covers the rule; re-quote that row to "`--room` on an md1 card
  without the path convention is refused"". Alternatively, rewrite it
  to `upgrade --room 4` and assert the usage text. If retiring the row
  makes TRACE's FI-4 row count part of the phase-close count, state
  the new count.

## Deferred (Minor)

- R2-M1 `SPEC:9383`: "every other item is as built (none)": the "(none)" is a leftover from 7176c23e. It now reads as if no items were owed, right after five owed items are listed. Drop "(none)".
- R2-M2 `SPEC:21739-21741`: the seats lines do not say that "makes" excludes the hot seat. The definition is at `SPEC:14062-14063` ("a seat is a root child iff it is not the hot seat…"), and the build follows it (`rootrun.rs:595`). A pointer there would save a lookup.
- R2-M3 `SPEC:9378-9382`, `FOLLOWUPS.md:2311`: the text does not say which substring of the new `--room` sentence each re-quoted row quotes.
- R2-M4 `SPEC:9098-9099`: the fold I entry's history still says "`upgrade.rs` (`--room`, refused with `--shapes` on a non-convention md1, …)" and has no forward pointer to readings item (11). R1-M4 is the same kind.

0 C / 3 I / 4 M / 0 N
