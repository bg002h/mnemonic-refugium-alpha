**⚠ One Important (STOP S18: the ruled help text and warning point at a `mr current` line "in your kit notes", but `create`/`upgrade` print it only once, in the report head and not in any kit's notes); 6 STOPs S18-S23 left unruled.**

# W14S2 S2 spec fold 2 (architect rulings S10-S17 into §16)

Brief: coordinator `briefs/w14s2-s2-spec-fold2.md`. Worktree
`/scratch/cache/w14s2-s2-spec`, branch `spec/w14s2-s2` at 85fa48fc. Inputs:
`design/agent-reports/architect-w14s2-s2-stops-2.md` (rulings S10-S17,
the `--heir-seats` flag, the amended S6 line, four readings) and
`design/agent-reports/w14s2-s2-spec-fold1.md`. `mr` = `target/debug/mr`
built at afac5572 (`git diff afac5572 HEAD -- crates` is empty).

## Findings as I go

- **The ruled texts point at a line that is in no kit's notes (Important,
  STOP S18).** The help text ("… as the `mr current` line in your kit
  notes gives them …") and the no-flag warning ("give `--heir-seats` as
  the `mr current` line in your kit notes gives it") assume the kit notes
  hold the `mr current` line. Measured: `create V TIP INPUTS` prints the
  choose line once, at stdout line 20, before "kit alice (creator):" at
  line 70; `upgrade MD1_VL TIP INPUTS --funded-address ADDR_VL --index 0`
  at line 20, kits from line 80. No other stdout line holds `mr current`.
  An heir's kit therefore carries no `--heir-seats` values to copy. I
  folded the texts verbatim (rows pin them) and hold the wording as STOP
  S18.
- `cli-subcommands.list` (toolkit `docs/manual/tests/`, `bb1f924a`) lists
  subcommands, not flags; `mr current` is already its line 96. The
  ruling's "gains the flag" is not what changes: the manual's
  flag-coverage check runs `mr current --help` and needs `--heir-seats`
  somewhere in `40-cli-reference/`. Build impact (5) says so.
- Clap's position for a bad value is the value's argv index (`mr` = 0):
  `current CARD_V AT_B --lead xx` → "error: invalid value for '--lead
  <L>' at position 11 (not echoed): …", rc 2. So the malformed-value row
  `current CARD_V AT_B --lead 30d --heir-seats bob` expects position 13.
  Today the flag is unknown: "error: unexpected argument at position 12
  (not echoed)", rc 2 (every `--heir-seats` row is red for that reason).
- S15's <date>: `tip::height_date` is 540 s per block
  (`DATE_SECONDS_PER_BLOCK`, `tip.rs:L39`), not 600. Run: `mr current
  CARD_V --network signet --height 316060 --time 1789252400 --lead 30d`
  prints "tip = 316,060, ≈ 2026-09-12" (1,789,252,400 = 1,793,000,000 −
  6,940 · 540, the same instant height_date gives for 316,060 at TIP);
  for 318,620, `--time 1790634800` prints "≈ 2026-09-28".
- CARD_VCR = the mr1 card `create VCR TIP INPUTS` prints (two chunks,
  shape id e6ca3695). Today `current CARD_VCR TIP --lead 30d` answers
  "slot 0: epoch 0" (deadline 375,560, the creator's path 2).
- VCR's no-flag value (python): pairs j = 2 (A 375,560) with i = 3
  (O 56,940) → 318,620; j = 4 (A 428,120) with i = 3 → 371,180; i = 2
  has O = 0 and i = 4 has A_4 > A_2, so both are excluded. Least 318,620
  (3, 2) ≤ 323,000: the warning names paths 3/2. V at AT_B: (3, 4) →
  371,180 ≤ 371,180, warns; (2, 4) → 401,840.
- S6 endings: at TIP, `current --lead 12y` answers epoch 10 on V, VL and
  VEB (V with "lead 10.7 years: the most the heir's default scan covers")
  and 11 on VS9, VC60, VC65, so e+1 = 1 is within e_hi on every fixture:
  no fixture reaches either ending (unrowed). V at BEFORE_B `--lead 2y`
  answers epoch 2 today (the S6 C-class vector, confirmed).
- `upgrade MD1_VL …`'s refuge blocks (stdout lines 124-127 and 181-184)
  prints today with no boundary line; S11 adds V's line there.
- Choose line source: `crates/mr-codec/src/app/create/policy.rs@afac5572:L251`.
  `current_command` (`handout.rs:L1842`) builds the `address`/`member`/
  `export` pointer, unchanged; `m11_address.rs` `current_command_main`
  pins its ending.
- Thirteen test files pin the choose line today (`grep -l "choose your
  receiving epoch"` under `crates/mr-cli/tests`), listed in §16 *Tests
  that change*; which of them give an heir a seat is the build's to list.

## What the fold did

- §16 *Status*: folds 1 and 2, one new flag, two typed fields, STOPs
  S18-S23. *What binds it*: cites `architect-w14s2-s2-stops-2.md@85fa48fc`.
- Item 2: S10's order (per refuge: item 2's warnings j ascending, note,
  item 3's warnings j ascending; `upgrade` the first two). Item 3: S10's
  place and S16's silence (with the `try_first_receivable_epoch` cite).
- Item 4: heir paths from item 3 (create/upgrade) or item 6 (current);
  S12 ties; S11 `upgrade`; "or later" and the two endings (S6 amended);
  S15's reached form with real dates; typed field with `--heir-seats`.
- Item 5: S14's three cases and texts, S13's place, the no-flag answer
  and warning (S17) with V and VCR vectors, W97 paragraph.
- Item 6 (new): the flag, help text, heir-path predicate, three
  refusals, the choose line's words, the typed `Query::heir_seats`
  (`Option<Vec<BTreeSet<u8>>>`: the architect left the type to the fold;
  `u8` because `kits/refuges.rs` holds seats as `BTreeSet<u8>`).
- Fixture CARD_VCR added. Rows: `w14s2s2_boundary_create_line` gains "or
  later"; `w14s2s2_current_past_boundary_next_epoch` gains the flag and a
  no-warning check; `w14s2s2_current_before_boundary_unchanged` gains a
  no-warning check; 16 new RED rows and 3 new GREEN guards (listed in §16
  *Coverage*); typed row extended (`heir_seats`, `lines[1]`, the no-flag
  warning).
- API §3.9: title, status, `boundary`'s value with `heir_seats`, the tie,
  the new `Query` field.
- E68: S10, S16, S12, S11, S15, "or later", S13/S14, S17 and a "changed by
  round 2" paragraph; the "not decided" list now names S18-S23.
- FOLLOWUPS `w14s2-s2-build-impact`: items (1)-(10) updated, (10) new for
  the flag; the "needs walk" rw item recorded as owned by stage S3, not
  decided (status `open`).
- Gate script: a printed-command check (every backticked `mr current …`
  with a placeholder in a check's text must be run by a `current` row,
  placeholders as wildcards) that fails in every mode; a fourth
  self-test plant (the choose line's words changed so no row runs them);
  "does NOT cover" updated (STOPs S18-S23, the unrowed points, printed
  commands without placeholders).

## Readings taken (not STOPs; the controller may reject)

- S6's "the ending is …": the clause ", so `mr current` answers epoch
  <e+1> or later from then on" is what an ending replaces.
- S17's "the value" in the no-flag warning: the least A_j(e) − O_i over
  the answered member's pairs with j any height-`after()` path, <e> the
  answered epoch.
- "the card" in the no-seat refusal: the card `current` answers (its
  positional strings), not a `--card` chain card.
- The value refusals run in `mr current` before `Query` is built; `answer`
  takes `heir_seats` as given (API §3.9).

## Gate results (run once each; files in the scratchpad)

- Default: `gate: 41 rows, 35 fixtures, 0 not as expected (mode today)`,
  rc 0 (25 RED rows fail as expected, 16 GREEN pass; both printed-command
  checks OK: the choose line's command is run by the four `current` rows
  that carry `--heir-seats @2 --heir-seats @3`).
- `--built`: `gate: 41 rows, 35 fixtures, 25 not as expected (mode built)`,
  rc 1: exactly the 25 RED rows.
- `--self-test`: 4 of 4 plants caught, rc 0.
- Light CI jobs: trace-quote-check rc 0 (0 new, 0 stale), its test OK;
  trace-runs-check rc 0 (0 new), its test OK; code-docs-check ok (455
  files) and its test 41 passed; run-decision-test 52 passed;
  pr-merge-check test 23 passed; shared-ci sha256 OK; vendor-freshness OK.
- `cargo nextest run --locked --workspace --all-targets --all-features
  --no-fail-fast` (tests read the spec): 4470 passed, 0 failed, 34
  skipped, rc 0. No Rust changed (fmt, clippy, doc: the PR's CI).
- Not covered by the gate: the typed row, line order and position (S10,
  S13), `member`/`export`, the unrowed points (S14, endings, S16, help
  text) and the STOP points.

## STOPs (undecided points rulings S10-S17 leave; not decided)

- **S18 (Important).** "as the `mr current` line in your kit notes gives
  them/it" (help text, warning): the line is in the report's head, in no
  kit's notes (measured above). Reword, or print the line in each kit's
  notes?
- **S19.** Value grammar edge cases: `@02`, `@300` (exit 2 or exit 1),
  `@2,@2`, `@3,@2`, `none,@2` (exit 2 or exit 1's "give it alone"), an
  empty value.
- **S20.** Refusal precedence (`--heir-seats none --heir-seats @9`), which
  `@<i>` when several are missing, and "(its seats are @0 … @<n−1>)" on a
  one-seat card.
- **S21.** Item 4's ending when both endings apply (e+1 past slot 0's last
  valid epoch is also beyond e_hi).
- **S22.** The no-flag warning's order among `current`'s warnings (the
  `older()` "if this is an heir's path" warnings, `BEYOND_HORIZON`).
- **S23.** `--heir-seats`'s place in `mr current --help` and its usage line.

## Severity

- **Important:** S18 (a ruled holder-facing text is false at today's
  output).

Counts: §16 sentences (scratchpad script: §16 prose with the text fences removed, split after `.`/`;`/`:` before a capital, backtick, quote, paren or dash) old 192 → new 272, added 143, removed/changed 63; rows RED 25 (16 new) + typed RED 1, GREEN 16 (3 new) (gate: default 0 not as expected, `--built` 25 RED, self-test 4/4); STOPs 6 (S18-S23, 1 Important).
