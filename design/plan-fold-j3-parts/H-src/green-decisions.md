#### Stop questions

- If step G's `gone::at43` does not call `sweep::older_epoch(run, out,
  card, shape)` after the first AT43 line a valid member at another epoch
  could change (or calls it with a shape other than that line's), stop and
  ask: rows `fj3_od_at43_reads_e_s`, `fj3_od_at43_compromised_older_epoch`
  and `fj3_om_at43_not_compromised_older_epoch` need that call.
- If another section's `lost_text.rs` section already defines a name H1
  defines (`h_shape`, `h_path_words`, `h_parts`, `h_letters`, `h_relative`,
  `h_opening`, `h_member_command`, `at48_*`, `AT48_NO_PATH`,
  `older_epoch_line`, `E_AND_S`) or `lost.rs` a `shortfall_at`, stop and
  ask; never rename silently.
- If any row of this step fails on a line another step prints (AT38, AT41,
  AT43, AT46, AT47's `next:` and `seat @0: `), stop and ask: the text is
  that step's, pinned here as TRACE quotes it.

#### Decisions

- **H-D1.** Decided: `lost::shortfall_at` (H2) is appended to `lost.rs`,
  calling the module's private `form_of` and `fewest_with`, rather than
  changing step L's `shortfall`. Consequence: step L's API is unchanged; AT48
  reads its shortfall member by member, so the line printed and the lines
  the older-epoch test compares come from one function (`at48_line`).
- **H-D2.** Decided: <path> is read from the shape's template tree over the
  path's leaves (H1's `h_path_words`), never from `Quorum`. Consequence:
  `multi(2,@0,@2)` reads "2 of {B, F}" (TRACE `fj3_compute_renumbered_shape`),
  not "B and F", which the one minimal set {@0, @2} would give (measured:
  the `Quorum`-based draft printed "B and F" and "B and C"). Section G's
  AT43 <path> must give the same words for the same path (G's progress
  notes a tree walk too): the lead compares the two.
- **H-D3.** Decided: the older-epoch test after an AT48 line is exhaustive
  over every valid member of every slot, e_s − 1 down to 0 first, then e_s +
  1 up to E_s, stopping at the first that changes the line, and is skipped
  once the older-epoch line has printed. Consequence: no member is left out
  (lock values can repeat across epochs, so no shortcut is sound without a
  proof the spec does not give); cost measured at 37 ms for OM's 9,494
  epochs (`ms1@2 --held @1`, a line no epoch changes) and under 2 ms when
  e_s − 1 changes it.
- **H-D4.** Decided: <chain cards> is every other value the run was given
  (`--card <value>` for each card index ≠ c, the positional card included
  when c is not it, a card given twice included), in the order given
  (r1 M-2). Consequence: `mr member N … --card N` exits 0 (measured), so a
  repeated card does not break the printed command; row
  `fj3_at48_chain_cards_order` pins the positional card in SA's command.
- **H-D5.** Decided: `--seeds THEIR_SEEDS` prints bare, as §5f writes both
  commands and TRACE quotes them. §5f does not defer to §7's quoting: its
  own "E and S" gloss makes THEIR_SEEDS a list ("your seeds, each its words
  or its ms1 plate in one quoted value"). Consequence: section T's manual
  text copies §5f's commands bare (the lead's note).
- **H-D6.** Decided: an opening "at time <t> (≈ <date>)" writes <t> with
  thousands separators (as heights, and as §7's "time 1,700,000,000 (≈ …)"
  texts), <date> `tip::format_date`. Consequence: no row reaches a time
  lock's absolute part (`create` needs `--delta-seconds` for one); section
  O's AT38 and section G's AT43 time forms must match (the lead compares).
- **H-D7.** Decided: <shape> is "shape <k> of card <d>" when the run was
  given two or more card values (`run.cards.len() > 1`, a card given twice
  counting twice). Consequence: the same rule as section O's and G's
  <shape> must hold (the lead compares).
- **H-D8.** Decided: an AT48 second-form line with no opening prints no
  command, so it sets no `member_command_printed` and no "E and S" follows
  it (§5f: "After the first line that printed the `mr member` command").
  Rows `fj3_at48_shortfall`, `fj3_at48_no_path` (no "E and S" line: they
  pin the AT48 lines alone).
- **H-D9.** Decided: the `#[allow(dead_code)]` on `older_epoch` goes (H3
  replaces the stubs whole, attribute included): `at48` calls it.

#### Candidate J3-PLAN-OPEN questions

- **H-Q1** (§5f *AT48*, L23800-23803: "<letters> … in the form `member
  --for-spend`'s shortfall text uses: one set's letters joined as a list,
  several alternatives joined by \" or \""). `member`'s shortfall text
  (`handout::alternatives_text`) writes one set as "@0, @2", every
  d-subset as "@0 or @2" (d = 1) or "any 2 of @0, @1, @3", else sets joined
  " or " with seats joined " and "; §5f's colon clause describes another
  form ("as a list", " or "). They agree for d = 1; for one set TRACE pins
  §5f's ("With B and C as well", `fj3_at48_shortfall`). For several
  alternatives of two or more seats: **A** (recommended) §5f's description:
  each set as a list, joined " or " ("B and C or B and F"); **B** member's
  forms ("any 2 of B, C, F" for every 2-subset, else "B and C or B and F").
  Consequence of A: a wide quorum the runner holds little of gets a long
  "… or …" list; of B: the one-set case contradicts TRACE unless B keeps
  §5f's one-set form. No row depends on it (no fixture reaches two
  alternatives of two or more seats); this step builds A.

#### Deferred minors

- `mr-fold-j3-spec-r1-deferred-minors` **M-2** (<chain cards> when c is not
  the positional card): decided within the spec (*AT48*: "for each other
  card this run was given, in the order given"), H-D4; row
  `fj3_at48_chain_cards_order` (SA's command holds `--card <N's strings>
  --card <A's strings>`, and runs).
- r1 **M-8**, its AT48 part (no row ran AT48's second-form command):
  decided by rows: `fj3_od_at48_reads_e_s` runs the second form's command
  at E = 1 and E = 0, `fj3_at48_time_and_both_forms` the first form's on a
  time lock and the second form's both-parts form.
- r1 **M-11** (the THEIR_SEEDS gloss has no form for a runner who holds
  only the hot device): stays Minor. Measured: the printed command with the
  hot seat neither in THEIR_SEEDS nor in KIT_PLATES exits 1, "mr: seat @2,
  letter J: no seed and no plate given: the hot seat is child 24/0 of seed
  B: give the hot child's own words, or its parent seed, … or the hot seat's
  mk1 plate with `--keys`, …" (fails closed, names the remedy); the gloss's
  KIT_PLATES clause already covers the hot seat's mk1 plate; AT40 sweeps the
  hot wallet from the device itself. Likelihood test: (1) fails closed, (2)
  no printed command fails as printed when filled as the gloss says, (3)
  needs a hot-device-only runner and a compromised shape with the hot seat.
- `mr-fold-j3-spec-r2-deferred-minors` **M-4** (TRACE
  `fj3_at48_member_no_plates`' first case: "use `--held @0,@1,@2`"): the
  row is not false, so no E block; stays Minor (text only). Measured: with
  `--held @0,@1,@2` <U> signs shape 1's B path now and no AT48 line prints
  at all (`h_at48_lines` empty), so the proposed fix would leave the row no
  command to run; THEIR_SEEDS fills the printed command and need not be the
  seeds `--held` names.
- `mr-fold-j3-spec-r3-deferred-minors` **M-1** (the older-epoch line
  prints once, bound to the first changed line's shape): stays Minor, built
  as §5f writes it (J3-OPEN-R1 Q4, option A: "print once"). Rows
  `fj3_at48_older_epoch_once` (once over two lines that qualify) and
  `fj3_at48_time_and_both_forms` (it names the first line it could change,
  shape 1, not the first AT48 line, shape 0). Not a wrong result: the line
  follows the line it is about, and every AT48 line with an opening prints
  its own `--shape <k>` command; a shape that only AT43 judges gets no
  pointer of its own (a missing hint, not a wrong one).
- r3 **M-2** ("E and S": no fill for THEIR_SEEDS under `--held none`):
  stays Minor. Under `--held none` AT48 prints no command (<U> is empty, so
  it has no opening: H-D8); only step G's older-epoch line can, after an
  AT43 line. `--seeds` with no value is clap's "a value is required", exit
  2 (fails closed); see *Machine checks* for the measured run.
- r3 **M-5**, its `fj3_at48_r_empty` half (its `--destroyed` case runs no
  re-run): decided by the new row `fj3_at48_r_empty_destroyed_rerun` (the
  re-run its two warnings print: S as the card, N with `--card`: no
  "is retired" line, and "then make a successor replacing seats @2").
- `mr-fold-j3-spec-r4-deferred-minors` **N-1** (the older OD rows' "OD's
  kit plate for seat @0 (one quoted value)" for a two-string plate): stays
  a Nit, no E block: the rows give the whole plate as one quoted value,
  which is what they say. Measured: OD's @0 plate has two strings
  (`fj3_od_at43_compromised_older_epoch` asserts it); its first string
  alone exits 1, "mr: `--keys` value 1: key 1: string 1 of a 2-string mk1
  plate, given without the plate's other strings: give every string of the
  plate: …" (fails closed, names the fix).
- r4 **M-4** (on a `hot` loss Q1 B prints a plain `mr member` for a shape
  that is not compromised, against §7a's label): stays Minor; option B
  binds (owner's ruling), `address --compromised` refuses (fails closed),
  and the carried shape's addresses are the successor's. Row
  `fj3_om_at43_not_compromised_older_epoch` pins the plain form; the §7a
  label's parenthesis is a spec text change, not this step's.

No re-graded minor is Critical or Important: this step changes none of
their texts.

#### New wordings

None: every text is §5f's. The pieces §5f leaves to the build are
decisions, not wordings: <path> (H-D2), "time <t>" (H-D6), <letters> with
several alternatives (H-Q1).
