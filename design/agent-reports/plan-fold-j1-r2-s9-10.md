r2-s9-10: 0C/2I/1M/2N

# J1 build plan review r2, slice s9-10 (Steps 9 K and 10 P; §8.4 letter E)

Reviewer: Opus, independent. Plan `design/PLAN_build_fold-j1.md` at `0cd8c953`. Slice: L6604-8041 and L14926-16048.

## How this was checked

I made a scratch worktree, `scratch-j1-r2-s9-10`, off `0cd8c953`. It has since been removed.

- **Edits applied in step 1's order:**
  - the step 1.1 touches, then L, then step 1.2's Header script (`total 20`);
  - D, R, E and U;
  - W and C;
  - `touch create/chainrun.rs`, then A, S, H, V and X (X has no blocks), then K;
  - `touch procedure.rs`, then P.

  Every count matched the plan: D 31, R 44, E 8, U 1, W 31, C 10, A 18, S 1, H 9, V 16, K 4 and P 15.
- **P.2's three generator commands, run as printed:** `pages exit 0`, then `root_procedures.in unchanged`. The head of the file is as P.2 says.
- **A probe test in `cli_tests`,** using the plan's `kit_notes`/`kit_values` text verbatim. It made fixtures N, NP and NH (N plus `--role hal=helper`):
  - NH's strings equal N's.
  - Carol's N values: `@0` and `@1` of `90ecb16b…`.
  - Carol's NP values: `@0` and `@1`.
  - Bob's kit values: none. A sealed heir's values are on the bag sheet.
  - hal's NH values: `@0`, `@1` and `@2`.
  - hal's NH kit holds the mk1 plates for `@0`, `@1` and `@2`.
  - Values print in the grouped form `sc:4a43-b3ac-…`. `seatcheck::parse` takes both the grouped form and 32 bare hex digits (`seatcheck.rs:89-97`), so the "32 hex digits" leg of `fj1_kit_addendum_check_line_names_parent` parses either way.
- **Read against the code:**
  - the K.4 and K.5 prose against `create.rs`/`kits.rs` at `53113fef` and with the edit blocks applied (anchors :3219, :3360, :3388, :3404, :3421 confirmed);
  - `chain::room_line`/`Chain::read` (C);
  - `chain_text` R44 (`at53`, `AT54`, `addendum_check_line`, `remint_later_keys`, `remint_letter_seats`, `ROOM_HELP`, `SLOT_TABLE_LINE`);
  - step H's `SuccessorHot` and its `Kept` kit wiring;
  - the clap conflicts of `--addendum-to`/`--supersedes` (A1).
- **Read against the spec:** the spec rules cited by each row.

## Critical

None.

## Important

### I-1 [fold-Q1-15 eba86fb9, Opus high]: K.5's re-mint note tells a carry-over that keeps the hot seat to give `--hot-child`, which AT84 refuses

- **Where:** PLAN L6774, K.5 item 3: "The hot item loses its " with `--hot @{j}`" part. All other items (… the hot item and its history …) print as today." Also L6763-6766 (`RemintChain`) and L6769 (`remint_chain`).
- **What happens:**
  - Step H's `Kept` case (L4913-4927: "`Kept` with `hot_run` `None` … `kc.hot` (L3455) is `Some(KitHot { seat: Some(h), parent: <P>, length: <len>, … })`") sets `kc.hot` on a carry-over successor that keeps `@<h>`.
  - `remint_note` prints its hot item whenever `card.hot` is `Some` (`kits.rs:3872-3889` at base). So that card's re-mint note says "`--hot-child B:24`".
  - The spec (L20807-20813) says: "A carry-over successor that keeps the hot seat … `--hot-child` given to it is refused with AT84". Step H item 1: `!i.room && !in_r && i.hot_child.is_some()` → `at84`, which is `Failure::fail`, exit 1.
  - The same note's keys clause, `remint_later_keys` ("… a seed never supplies a cold seat's key, and the hot seat's comes from the hot child …"), sends the reader to the hot child for `@<h>`'s key. On `Kept`, that key is a cold input: the `--keys @h=` record, else the predecessor's Pubkeys entry (spec L20808-20812; plan L4915-4917). Without it, today's no-key refusal names `@<h>`.
- **Concrete path, reached by a row:** row `fj1_hot_at84_then_each_remedy`'s "drop `--hot-child`" remedy makes exactly this card: HN's carry-over `--replace @1 --word1 @1=K1 --keys … @2=<hot device record>`, exit 0.
  - Its creator kit's re-mint note lists "`--hot-child B:24`" and no `@2=` key.
  - A re-mint that follows the note literally gets AT84, exit 1.
  - With `--hot-child` dropped, it then gets the no-key refusal for `@2`.
- **Grade:** it fails closed, but a printed re-mint command fails as printed (advice lens; likelihood test (2)). So it is Important.
- **Fix:**
  - **K.5 item 1:** add to `RemintChain`:
    ```rust
    /// A carry-over successor that keeps the hot seat (step H's
    /// `SuccessorHot::Kept`): that seat; `None` otherwise.
    pub hot_kept: Option<u8>,
    ```
  - **K.5 item 2:** add "`hot_kept` = `hot_seat` when `run.kind == Kind::CarryOver` and `hot_seat` is `Some(h)` with `h` not among the `--replace` seats, else `None`".
  - **K.5 item 3:** replace "The hot item loses its " with `--hot @{j}`" part." with: "The hot item loses its " with `--hot @{j}`" part. When `ch.hot_kept` is `Some(h)`, the hot item is not printed: AT84 refuses `--hot-child` on that run. In its place, print `format!("no `--hot-child` (seat @{h} keeps its hot child: give its key in `--keys` as `@{h}=` the `[fingerprint/path]xpub` record the hot device exports at seat @{h}'s origin path, as any kept seat's)")`."
  - **The row:** add to the `fj1_kit_room_line_at53_at54` row of step K's table: "the card the "drop `--hot-child`" remedy of `fj1_hot_at84_then_each_remedy` makes: Alice's notes hold a line containing "no `--hot-child` (seat @2 keeps its hot child" and no note contains "`--hot-child B:24`"."

### I-2 [r1-fold 587108a9 and r1-stops-fold 6369afdb, Opus high]: the NOFP kit note, now printed on every later card of a chain without the TLV, gives a remedy (`--seat-map`) that J1 refuses on a later card

- **Where:** PLAN L6712-6732 (K.4: `kc.fingerprints = fps_on;` and the new leg "Carol's AP kit notes hold `kits::NOFP_LETTER_NOTE`…"). The note's text is `kits.rs:59`, spec L17240-17247.
- **What happens:**
  - With the r1 fold's `fps_on`, every later card of a chain without the Fingerprints TLV prints `NOFP_LETTER_NOTE`. It goes in each co-signer's and heir's seed-holding kit, as AP's Carol's kit does (the plan now pins this).
  - The note's remedy reads: "the card may give your seat a wrong letter: tell the creator, who mints the card again with the right `--seat-map` and replaces it in every kit".
  - In J1, `--seat-map` with `--addendum-to` or `--supersedes` is an argument parser conflict (spec L21971-21974 *What J1's `create` refuses until J2*; edit A1, `create.rs:85` and `:89` once applied).
  - **Reproduction:** AP, then the creator runs `mr create --addendum-to <NP> --no-other-addenda --shapes <A's file> --seat-map B,C,F,G --word1 @3=<G1> --keys … --network testnet …`. Result: exit 2, clap's conflict text.
  - On a kept seat (an addendum's parent seat, or a carry-over's seat not in `--replace`), the letter is an earlier card's. Even J2's *`--seat-map` on a later card* (L22276-22283) refuses to change it. The real fix is a successor with `--replace @i`.
- **Origin:** before the r1 fold, kits read `!a.no_fingerprints`, and the note printed only on a later run given `--no-fingerprints`. The fold, which fixed r1 s9-10 I-2 correctly, makes it print on the default path, and its new leg asserts it.
- **Grade:** it fails closed, but the printed remedy fails as printed. So it is Important. The note is frozen spec text (§6), so the fix follows the AT53/AT81 precedent.
- **Fix:**
  1. **FOLLOWUPS:** add an entry `mr-fold-j1-nofp-note-later-card`, status `open`, `v0.1-blocker`, owning phase the next J1 spec round, as `mr-fold-j1-at53-other-set-card` was. Text: "§6's NOFP kit note ("… tell the creator, who mints the card again with the right `--seat-map` …") prints, through J1's card-derived fingerprints (plan K.4, A-4 item 12), in every co-signer's and heir's seed-holding kit of each later card of a chain without the Fingerprints TLV (fixture AP, Carol's kit). On a later card its remedy fails as printed: `--seat-map` with `--addendum-to`/`--supersedes` is a parser conflict in J1 (*What J1's `create` refuses until J2*). On a kept seat the letter is an earlier card's, which J2's *`--seat-map` on a later card* also refuses to change (the fix is a successor with `--replace @i`). Reproduction: AP, then `mr create --addendum-to <NP> --no-other-addenda --shapes <A's file> --seat-map B,C,F,G …`: exit 2. The spec decides the note's later-card form. J1 builds the note as written."
  2. **Plan:** add a §3.3 row naming that id.
  3. **K.4:** append after the NOFP leg: "J1 prints `NOFP_LETTER_NOTE` as §6 writes it; its later-card remedy is spec must-decide `mr-fold-j1-nofp-note-later-card`."

## Minor

- M-1 [r1-stops-fold 6369afdb] L6730-6732: the NOFP/`PASSPHRASE_TEST_NOTE` leg of `fj1_kit_addendum_check_line_names_parent` sits only in K.4's prose, not in that row's line of "Rows homed here" (L6812), which Sonnet writes from. It also asserts with `kits::` constants, against L6794's "every expected text is a literal copied from the spec into the test file". It fails closed (a missed leg only weakens the row). Fix: move the leg into the L6812 row cell, with the two texts as literals.

## Nit

- N-1 [r1-fold 587108a9] L6805-6806: the rows' fixture list names n, a, s, np and axp, but the rows also use R (`fj1_common::r(&n)`), AP, A2P, N1P, S1P, HN and HN1. They all exist in `fj1_common`, so the gap can be closed by reading the helper.
- N-2 [author] L6776: `seat_sources` is at `kits.rs:3951` at `53113fef`, not 3952.

## Mandatory checks, in brief

- **Create-input table.** Every printed command in the slice uses flags that exist or that a plan step adds:
  - AT53, both forms: `verify --card/--seeds/--keys/--seat-check`. `--card` is added by step V.
  - The addendum check line: the same flags.
  - AT5: `member --shape/--epoch/--slot/--for-spend --as policy/--height/--time/--seeds/--keys/--seat-check`, plus V's `--card`. I checked these against `mr member --help`.
  - `mr procedure [name]`, and its remedy `mr procedure` (exit 0, r1-measured).
  - The P.2 generator: run, OK.
  - The step 9/10 gate blocks.
  - **Exceptions:** I-1 (K.5's re-mint inputs on `Kept`) and I-2 (NOFP's `--seat-map`). P.6's `<RED>`/`<step>` placeholders are deferred s9-10 M-3; their text is untouched, so I did not re-grade it.
- **Case tables:**
  - **K.2:** as r1's (creator, co-signer, open heir and no-mode heir get AT1/AT2, AT53, AT54; sealed or executor heirs get AT1/AT2 and AT54; a helper gets AT1/AT2, the helper AT53 and AT54; a later card with room 0 gets AT53 and AT54; a first card with room 0 gets none; a co-signer of a later card gets AT5 for its `seed_filled` seats). Every cell is decided.
  - **K.3:** an addendum gets the addendum line, with or without the record (by `kit_gives_values`); any other card gets today's. It is reachable on AP now (`fps_on`).
  - **K.5 hot item:** `NewChild` prints `--hot-child`, which is needed. `SameChild` prints it too; it is needed (AT81). On `Dropped`, today's cheap-wallet form. `Kept`: **undecided/wrong** (I-1).
  - **K.5 other items:** decided. `replace`'s source is deferred M-4, text unchanged.
  - **P.3:** no name, a known name, an unknown name (exit 2), two names (clap, exit 2). All decided.
- **Advice lens:**
  - AT53: the other-set-card problem is a must-decide, not re-reported. Its record clause runs per the rows.
  - The helper's AT53: runs.
  - The addendum check line: runs (row).
  - AT5: run by step A's rows.
  - AT54, AT1/AT2 and AT19: no command.
  - The K.5 re-mint notes: I-1.
  - NOFP on later cards: I-2.
  - The own-seat note on AP: runs (the row's leg with the record, exit 0).
- **Run what you print:**
  - Rows that run printed commands: `fj1_kit_at53_runs`, `_addendum_check_line_names_parent`, `_at53_record_where_sheet_gives_no_value`, `_helper_at53_runs` and `_at53_sheet_values_confirm_without_fingerprints`.
  - Rows that pin text only: `fj1_kit_room_line_at53_at54` (its Q4 re-mint legs; no row re-mints a later card, deferred M-5, of which I-1 is a concrete instance), `fj1_kit_cosigner_at5`, `fj1_kit_upgrade_room_lines`, the `fj1_proc_*` page and list rows, `fj1_room_help_text` and `fj1_create_slot_table_line`.
  - The guard rows check outputs.
- **Deferred minors in text the r1 folds touched in this slice:**
  - X2C M-1 (the own-seat note in AP's kits): it now prints, because of `fps_on`. Followed literally it runs (the row's record leg: exit 0, "seat @2: confirmed by"). It stays Minor.
  - s9-10 M-5: it stays Minor as filed; I-1 is reported on its own.
  - s9-10 M-1, M-2, M-3, M-4 and N-1 to N-5: their text is unchanged, so I did not re-grade them.
- **r1 fixes in this slice, verified:**
  - I-1 (`kit_ch`): the text matches the compiled form.
  - I-2: `fps_on` (one value), together with `needs_consent`'s `!fps_on`.
  - I-3: the E111 text.
  - I-4: the helper leg.
  - I-5: the `&str` helpers and the call sites.
  - I-6: both items print.
  - I-7: the §3.3 row, the P re-grade bullet and the FOLLOWUPS id.
  - All are correct, apart from the side effect in I-2.
- **External facts:** none new in this slice.

## Ungraded design lines (outside the question)

- K.5's keys clause on a successor with a new or kept-at-new-round hot child (`NewChild`, `SameChild`) does not name the hot seat's confirmation source that AT81 requires (seed `<P>` in `--seeds`, or `--hot-record`). Today's first-card note has the same gap, so a literal re-mint meets AT81's refusal and its remedy.
- Today's check line on a successor without the TLV (no `--card`) is unchanged by the spec ((35) covers addenda only). Whether a holder's copied predecessor plates pass the stub check there without the predecessor was not checked.

0 / 2 / 1 / 2
