r1-M: 0C/2I/2M/0N

# J3 build plan review r1, slice M (Step 2, §8.2)

## Progress
- Done. Step 2 (PLAN:908-2223) and §8.2 (PLAN:15067-15853) read in full.
- Replayed steps 0-2 with `replay-plan.py` in
  `/scratch/code/shibboleth/scratch-j3-r1-M` (worktree from `ad0b5ec8`):
  base `4012 passed`; step 2 `plan-edits: applied 42 edit(s) of step M to
  10 file(s)`, build/fmt/clippy/rustdoc/doctest 0, `4198 tests run: 4014
  passed, 184 failed, 36 skipped`, `step-ok`: as §7 states.
- Probes on that GREEN M tree (scratch tests, not kept): RVR(off keep)
  through member (slots 0, 1; plain, `--for-spend`, `--as policy`),
  address, current, decode and export, every line with an `@` read against
  RV's mapping [0, 2, 1]: all in card seats. Addendum-of-N probes (below).
- Mutations run here: M8 reverted (heir test unmapped): killed by
  `fj3_member_renumbered_shape_paths`; M37 reverted alone: SURVIVES (I-2).

## Checks
- **Create-input table.** Step 2 prints no new holder command (D-M8, "No
  new printed wording"). Its `sh` blocks ran verbatim (above). Advice texts
  reached by the mapped lines (`deadline_spend`'s `--for-spend`/`--shape k`
  run, `OPEN_SPEND_NOTE`, `deadline_current_line`'s `mr current` run, the
  migrating line) carry no `@<digits>`, and `in_card_seats` runs before
  `member`/`address` append their own commands (M25, M28): none is altered.
- **Case table (the one rule).** Comparing readers: `only`/`signers`/
  `seeds`/`hot_own` are card seats (from `seating`, `sc.letters`), the
  evaluator is asked by `local`/`set_to_local` (M4, M6, M11), printed via
  `path_to_card`/`quorum_to_card`/`to_card` (M2, M6, M8, M11, M21): decided
  for every input, including a card seat the shape does not use (dropped by
  `set_to_local`) and the tree branch (M4; uncovered, declared). Finished
  lines: mapped at the verb (M23-M37, M41-M42). Base card: identity
  (measured, suite unchanged). Addendum shape 0: decided for guards, role
  table, cost, decode seats; NOT for `create`'s slot table and row echo
  (I-1). `nb.line` on an addendum is identity (measured: no "(typed" on the
  mapped lines), so M41 never maps a typed annotation.
- **Run what you print.** No row in the slice pins a printed command.
- **Deferred minors.** `mr-fold-j3-spec-r4-deferred-minors` M-1 and
  `mr-fold-j3-spec-r3-deferred-minors` M-6: text untouched; stay Minor (agree
  with PLAN:2158-2169).
- **External protocol facts:** none in the slice.

## Findings

### I-1 [author] `create` prints an addendum's shape-0 slot table and row echo in stored `@j`, next to card-seat guard lines (audit miss)

- **Where:** plan step 2, *The audit* (PLAN:1042-1102: no line for these
  readers) and *What to build* M-2 (PLAN:1023-1029: "`create` maps its shape
  0's `policy::guards` lines, warnings and failure message and its cost
  lines"); code `crates/mr-cli/src/create.rs` (at `1ae6382c`) :4308-4309
  `r.lines(policy::table_lines(&ev, …)); r.lines(policy::echo_rows(&ev));`,
  left unmapped, while a later shape's same two calls are mapped by
  `to_card` (:4351-4357). Spec Build impact (14) (SPEC:10284-10288): "on an
  addendum's shape 0 … every seat a verb prints from the shape's paths, key
  sets or counts is its card seat"; the audit's own line 10 grades the same
  `describe::slot_lines` `drops:` line WRONG in `decode`.
- **Failure (measured on the replayed GREEN M tree, `e69daec3` in
  `/scratch/code/shibboleth/scratch-j3-r1-M`):** an addendum of fixture N
  whose shape 0 is `wsh(or_d(multi(2,@0,@3),and_v(v:pkh(@2),after(999000))))`
  over the rows file `off keep` (`--word1 @3=<G>`, `--keys` B0r0 F2r0 G3r0,
  A's roles, `--reorder-slot --lockup-slot`; stored `multi(2,@0,@1)…pkh(@2)`,
  mapping [0, 3, 2]), `create` exit 0 prints, in one output:
  "  drops: @0, @1", "slot 1: off: unit 0 = `multi(2,@0,@1)`", and next to
  them the M41-mapped "slot 0: the @0, @3 path opens at height 1,000,000"
  and the role table "@1 (typed @1): letter C, …: on no spending path".
  Read in card seats (as every other line is), slot 1 drops B and C; it
  drops B and G. `decode --card N` of the same card prints "    drops: @0,
  @3" (M34). A wrong seat printed as a card seat: the class the step fixes.
  No row reaches it (J1's A has `slots none`).
- **Fix (plan):** add an edit after M42 in `create.rs`, replacing
  ```
  r.lines(policy::table_lines(&ev, pol.marks.as_deref(), &source));
  r.lines(policy::echo_rows(&ev));
  ```
  with
  ```
  // Shape 0's slot table and row echo in card seats too (J3 Build impact
  // (14)): identity on a base card, an addendum's mapping otherwise.
  r.lines(
      policy::table_lines(&ev, pol.marks.as_deref(), &source)
          .into_iter()
          .map(|l| mr_codec::card::in_card_seats(&l, &shape0_seats)),
  );
  r.lines(
      policy::echo_rows(&ev)
          .into_iter()
          .map(|l| mr_codec::card::in_card_seats(&l, &shape0_seats)),
  );
  ```
  add audit line 47 (`create.rs` shape 0's `policy::table_lines` :4308 and
  `echo_rows` :4309, `create` add0, WRONG, the evidence above, fix and row),
  and a fourth leg in `fj3_create_addendum_shape0_lines` (or a new fixture
  `m_add0_rows()` in R105 built as above) pinning `has_line("  drops: @0,
  @3")`, `has_line("slot 1: off: unit 0 = \`multi(2,@0,@3)\`")` and
  `lacks("drops: @0, @1")`; its Kills cell "shape 0's table or echo lines
  unmapped". Add (14)'s list item "`create`'s … slot-table and row-echo
  lines of an addendum's shape 0" as a plan-owned erratum, or record why
  the spec's general sentence already covers it.

### I-2 [author] `fj3_decode_addendum_seat_lines` cannot fail for M37: the old one-shape origin-path line survives beside the new one

- **Where:** PLAN:1117 (*Rows homed here*: the row "passes by M36, M37"),
  PLAN:15786-15806 (R106, the row's body), Edit M37 (PLAN:1888-1895).
- **Failure (mutation run on the replayed GREEN M tree):** revert M37 alone
  (`if let Some(paths) = (card.shape_count() == 1)` kept, M36 applied).
  `decode <A> --card <N>` then prints both
  "seat origin paths: @0 m/270028'/1'/0', @1 m/270028'/1'/1', @2 m/270028'/1'/2', @3 m/270028'/1'/3'"
  and, after it, the base's
  "seat origin paths: @0 m/270028'/1'/0', @1 m/270028'/1'/3'" (G's path
  printed at card seat @1, C's). `fj3_decode_addendum_seat_lines` PASSES
  (`has_line` finds the first; its only `lacks` is the fingerprint text).
  The row names M37 as one of the edits that make it pass, so a build that
  drops or mis-applies M37 prints a wrong origin path and stays green. The
  §4.3 Kills cell ("card-seat branch only for K ≥ 2") is M36's; M37 has no
  killing row, and §7's known-gaps list does not name it.
- **Fix (R106, the row):** after the `has_line` for the origin paths add
  ```
  assert_eq!(
      t.lines().filter(|l| l.starts_with("seat origin paths: ")).count(),
      1,
      "one origin-path line in:\n{t}"
  );
  lacks(&t, "@1 m/270028'/1'/3'");
  ```
  and in §4.3 and *Rows homed here* add to its Kills cell: "`decode`'s
  one-shape origin-path branch still taken on an addendum (M37 reverted)".

## Minor

- M-1 [author] Text-mapped lines keep the shape's own key order, the
  comparing readers sort: on an addendum typed `multi(2,@3,@0)` (mapping
  [3, 0, 2]) `create` prints "slot 0: the @3, @0 path opens …" and `decode`
  "drops: @3, @0", while `member`'s cost and `--for-spend` lines
  (`path_to_card`, sorted) print "the @0, @3 path". Seats are right; the
  same path reads two ways across verbs (also `create` k ≥ 1, pre-existing).
- M-2 [author] FOLLOWUPS `mr-fold-j3-cross-verb-local-seat-audit`
  Disposition (FOLLOWUPS:4202) still says "2 kept (`member`'s `script:`
  line, Build impact (13); …)"; J3-PLAN-OPEN Q3 B maps it (PLAN:1052-1053,
  line 9): "1 kept, 1 fixed by Q3 B".

## Not a finding (design, ungraded)
- On a wsh renumbered shape "key @2 alone spends now" names the card seat,
  but a signer registered by `--as policy` shows that key as "Key @0"; only
  `tr` cards get the "(seat @x of the card; the policy's key numbers
  differ …)" note.
