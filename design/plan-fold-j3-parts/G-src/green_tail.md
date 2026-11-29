#### Stop questions

- A G block's FIND or ANCHOR does not apply (`gone.rs`'s four stubs
  changed by an earlier step, or `lost.rs`/`lost_text.rs` missing): stop
  and ask; never edit the anchor.
- `sweep::older_epoch`'s signature is not `(run: &Run, out: &mut Out,
  card: usize, shape: usize)` at this step (step H's stub, V's edit V7):
  stop and ask.
- `mr_codec::lost` lacks an item G3 uses (`At::Member`, `Form`, `Abs`,
  `Rel`, `Opening`, `SeedAnalysis`, `Analysis::{opening, slot_epochs,
  survivors, seed_of}`, `seed_key`), or `Evaluator::shape_tree` is not
  reachable from `lost.rs`: stop and ask.
- A row homed at G fails with a text this step prints that differs from
  its row: stop and ask (the row's text is the spec's; never change a
  row).
- `fj3_out_at49_at50_at51` (O's, homed G) or `fj3_at46_both_kinds_order`
  fails on a line step O prints: step O's code, not this step's: stop
  and ask.

#### Decisions

- **Decided G-D1** (r2 M-1): item 5's AT43 block (the shape lines, the
  sweep lines, the successor line and the counted-as-gone lines) prints
  only when a `--destroyed` item leaves a seat of a card given gone
  ("AT43 per shape, when a `--destroyed` item leaves a seat gone"); "no
  seat is left …" prints exactly when it does not. Consequence: with the
  hot parent's seed carrierless and no seat gone (HS, `--destroyed
  ms1@E --destroyed signer@E`), no successor line prints; AT47 still
  replaces `@2` (<R> holds it).
- **Decided G-D2**: <shape>'s several-card form reads the cards given,
  a card given twice included (`run.cards.len() > 1`), as AT36 reads the
  cards given.
- **Decided G-D3**: <path> is the opening's path's keys read from slot
  s's tree (`lost::path_key_words`), since a `Path` and its `Quorum`
  cannot tell a `multi(n, …)` from an `and` of n keys. A collapsed
  `thresh` reads "<k′> of {…}" over the children no lock of the path
  holds, k′ its threshold less the children that hold one (they are in
  every signing set of the path); "no key" for a path with no key
  (`create` makes none: *Not covered*). Consequence: "B and C",
  "2 of {B, C, F}", "B and 1 of {C, F}", "1 of {B, C}" (row
  `fj3_destroyed_at43_path_words`).
- **Decided G-D4** (J3-OPEN-R1 Q4, option A): "a valid member (e, s), e
  ≠ e_s, could change a line" is computed exactly, without reading every
  epoch: spec §5 makes each lock value non-decreasing in e, so each
  path's wait is; when the least opening with (0, s) (or (E_s, s)) in
  place of (e_s, s) is the same path with the same form as with (e_s,
  s), every member between reads the same, and no member of that range
  changes the line; otherwise the line is read at that end, and, when it
  reads the same, at every member of the range. The older-epoch line is
  asked for only while `out.older_epoch_printed` is false (step H's
  function also prints it once).
- **Decided G-D5**: heights and times print with thousands separators
  (`tip::fmt_int`, as the tip line and §7 print them; "time <t> (≈
  <date>)" as `guard.rs`'s time form), the relative parts' <n> and <d>
  bare, as TRACE's rows print them ("52560 blocks after each deposit").
- **Decided G-D6**: AT46's "seats of the positional card whose seed has
  no plate left but a signer" are its seats other than the hot seat
  (whose seed is the hot child, which the device carries) that a seed
  with no plate left and a carrier left (*Carriers*: a signer, or a
  seat in `--held`) fills; its "the gone seats" are the positional
  card's, the hot seat included when it is gone.
- **Decided G-D7**: AT50's seed forms are per seed, at the lowest seat
  the seed fills on the positional card ("Each seed's line prints once,
  at the lowest seat it fills"), <L> the seed's letter: a hot parent
  that fills no seat prints its line at the hot seat (its only seat);
  one that fills a seat prints at that seat, and the hot seat then
  prints no seed line.
- **Decided G-D8**: AT44's `hot` line tests the live chain's hot seat
  (the positional card's when the live chain has none) against <R>,
  whose seats are the live chain's; <P> is the positional card's hot
  entry's parent (the child `hot` names).
- **Decided G-D9**: AT43's counted-as-gone lines read the positional
  card's gone seats ("each gone card seat of the positional card"); the
  successor line reads `Analysis::at43_seats` (the live chain's).
- **Decided G-D10**: "named plain" in AT50 is `T_0`, the positional
  card's thief's keys (every seat a plain non-privacy item names, the hot
  seat for `hot` and for an item naming the hot parent's seed).

#### Candidate J3-PLAN-OPEN questions

- **G-Q1** (SPEC L23600-L23607, AT50's fourth form). A hot parent that
  fills no seat, with no carrier left while the hot seat is not gone
  (HS, `--destroyed ms1@E --destroyed signer@E`, with `hot` not
  destroyed or `@2` in `--held`): AT50's forms all presume the seed has
  a carrier; read literally, the fourth form prints "E now exists only
  on its holder's signer: tell them to engrave a plate now", though the
  run names E's signer destroyed. **A** (recommended, built): no AT50
  line for a seed with no carrier left (as "the seat gone … no line");
  the run still says "no seat is left …" (the hot device keeps the
  child) and AT47's H-N line replaces the parent. **B**: the fourth form
  as written (a false line). **C**: a new line ("E is gone: …"), a new
  wording. Consequence of A: one line fewer, no line the user could act
  on wrongly. Rows: `fj3_hot_gone_three_conditions` (its second leg).

#### Deferred minors

- `mr-fold-j3-spec-r2-deferred-minors` **M-1**: decided within the spec
  (G-D1); stays Minor (only a line is missing, and AT47 still prints the
  successor); row `fj3_hot_gone_three_conditions`, with
  `fj3_carriers_held_hot_seat`.
- `mr-fold-j3-spec-r2-deferred-minors` **M-5**, step G's part: decided
  with row `fj3_destroyed_remedies_run` (AT44's "run again without
  `--destroyed`" re-run; AT50's `mr procedure
  restoring-from-the-root-plate`); the counted-as-gone line's re-runs
  are run by `fj3_destroyed_rerun_adding_held`,
  `fj3_carriers_held_signer`, `fj3_destroyed_root_letters_rerun` and
  `fj3_hot_counted_as_gone_line`.
- `mr-fold-j3-spec-r1-deferred-minors` **M-10** (with L): step L decided
  it (`Analysis::named` reads the fills rule); step G prints it (a seat
  named plain has no AT50 line); O's leg of `fj3_out_at49_at50_at51`
  (homed G) pins it.
- `mr-fold-j3-spec-r4-deferred-minors` **M-2**: stays Minor. Step G only
  calls the older-epoch line (G-D4); its flags are step H's, and the
  conditions M-2 lists still hold (an owner seat gone on an epoch card,
  a deposit at an older epoch, the generic "migrate on spend" line
  followed over the run's AT43 and successor lines); no funds reach a
  thief's key.
- Re-grade: step G changes no spec or deferred-minor text; none is now
  Critical or Important.

#### New wordings

- "no key": AT43's <path> for a path that needs no key (G-D3; no fixture
  reaches it).
- "1 of {B, C}" and "B and 1 of {C, F}": G-D3's reading of a collapsed
  `thresh` and of an `and` with a `multi` (the spec's examples are "B"
  and "2 of {B, C, F}").

#### Not covered

- The could-change test's scan (two openings that differ but print the
  same line): no fixture reaches it; G-D4's end comparison is reached by
  step H's OD and OM rows (H's, homed H) and by GT (`fj3_destroyed_at43_time_forms`).
- The older-epoch line itself and "E and S" after an AT43 line: step H's
  rows (`fj3_od_at43_reads_e_s`, `fj3_od_at43_compromised_older_epoch`,
  `fj3_om_at43_not_compromised_older_epoch`, `fj3_od_e_s_past_slot_end`);
  in this section's worktree step H's stub prints nothing.
- A both form on the time axis, a `tr()` key path, a hash, a path past
  `MAX_KEY_SETS`: no row.
- AT43's lines for an addendum given with its base card whose own new
  seat is gone (the several-card form is pinned on HN with AH, B gone).
- `fj3_at46_both_kinds_order` and `fj3_out_at49_at50_at51` need step O's
  lines (O precedes G): see *Machine checks* for what was measured.
