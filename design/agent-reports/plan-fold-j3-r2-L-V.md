r2-L-V: 0C/2I/3M/1N

## Progress
- Complete. Slice: Steps 3-4 (plan 2340-5741), §8.3-§8.4 (16133-17531),
  plan at `a5c1b21a`; code read and mutated at replay `2dc2f49c` in a
  scratch worktree (removed).
- Checked: L1/L2 against spec §5f; V1 texts word for word; V2 step 2,
  step 7, retired warnings, AT33, run order; triage frame order; R202,
  R300-R303, E300; decisions, minors, L machine-check table; 21
  mutations (20 L, 1 V).

## Findings

### I-1 [r1-fold] No row can fail when a retired card's hot child equals the live chain's; plan claims M28 is killed

- Where: plan 660 and 4368 (`fj3_retired_hot_no_line` "kills ... the
  children always "differ" (ran, M28)"); the row at 17168-17182 (R301);
  the rule is `retired_warnings`' `hot` arm (V2; spec §5f *The chain*:
  the `hot` line prints only "when the live chain has a hot seat whose
  child differs from the positional card's").
- Failure: the r1 fold removed the row's AH leg (fold record L I-1 (b)),
  which was the only leg with a retired positional card that has a hot
  seat and no differing child. What is left (N + S, no hot seat) reaches
  `(None, _) => None` before the comparison. Measured on the replay
  head `2dc2f49c`, scratch worktree: M28 (the guard
  `if (p, c.length, c.index) != (lp, lc.length, lc.index)` made
  `if true`) passes all 188 `fj3_` rows (`188 passed`). A build with that
  defect tells a holder whose phone held the live child to "run this again
  with the live card ... if the device held J", naming the same child
  B/24/0 on both sides. The agreeing leg of the agreement check (brief
  lesson (c)) is unpinned, and the plan's mutation table says otherwise.
- Fix (append to `fj3_retired_hot_no_line` in R301, after its last
  `assert!`; measured: passes on the replay code, fails under M28 with
  "the live chain's hot child is now B/24/0 (letter J)"):
  ```rust
      // The live successor keeps the hot child (fj1_kits.rs's kept-hot-seat
      // card: HN's successor replacing @1 with K): no `hot` line.
      let hn = hn();
      let k1 = crate::root_fixtures::own_seed('K', 1, "");
      let (x0, _, _) = hot_children();
      let mut v = s(&["--supersedes", &hn.value(), "--no-other-addenda"]);
      v.extend(roles(&["alice=creator:B,K", "bob=heir:K"]));
      v.extend(s(&["--replace", "@1", "--word1", &format!("@1={}", k1.word1()), "--keys"]));
      v.extend([
          key('B', 0, 0),
          key('K', 1, 1),
          format!("@2={}", record_of(&x0, "m/270028'/1'/2'", NET)),
      ]);
      let kept = create(&v);
      let o = los_on(&[&hn, &kept], "hot --held @0");
      exit(&o, 0);
      assert!(v_retired_lines(&o).is_empty(), "stderr:\n{}", err(&o));
  ```
  and append to TRACE row `fj3_retired_hot_no_line`'s case text: "; HN
  with `--card <HN's kept-hot-seat successor (fj1_kits.rs)>`, `hot --held
  @0`: exit 0, no stderr line holds "is retired" (the children agree)".
  Plan 660 and 4368 then stay true.

### I-2 [author] `Analysis::named`'s `hot` leg is unpinned: a build that drops it prints "assumed safe" for the hot seat the holder named

- Where: L1, `analyse`'s named loop, `Item::Hot => named.extend(pos_hot_seat)`
  (plan ~3135); the rule is spec §5f *Seats and seeds of an ITEM*, last
  sentence ("`hot` the hot seat"), read by AT50's first form (G3's `at50`:
  `if !a.named.contains(&i)` → `at50_hot_safe`).
- Failure: mutation `Item::Hot => {}` passes all 188 `fj3_` rows
  (measured at `2dc2f49c`). That build prints "seat @2 (hot): assumed
  safe, since you did not name it" on HN `--destroyed hot --held @0` and
  on HN `hot --held @0,@1` (the phone is stolen, and the last line calls
  its seat safe). No row reads AT50's hot-seat form after a `hot` item.
  L's *Rows homed here* names no row for `named`, and L's *Not covered*
  says the API's sets are pinned by O/G/S/H rows; for this leg none is.
- Fix: in `fj3_destroyed_item_lines` (plan 18887, home G), after
  `let hn = hn();`, add (measured: passes on the replay code; fails under
  the mutation, only this row):
  ```rust
      for items in ["--destroyed hot --held @0", "hot --held @0,@1"] {
          let o = los_on(&[&hn], items);
          exit(&o, 0);
          lacks(&out(&o), "seat @2 (hot): assumed safe, since you did not name it");
      }
  ```
  and add to the row's Kills cell (plan 596, 7143): "`named` without
  `hot` (L1)"; TRACE `fj3_destroyed_item_lines` gains "; with `hot` named,
  plain or `--destroyed`, no line "seat @2 (hot): assumed safe…"".

## Create-input table (commands and remedies the slice prints or runs)

| Command / remedy | Where | Checked against | Result |
|---|---|---|---|
| `plan-edits.py … --step L` / `--step V`, gate block, checker, commit | 3729-3800, 5418-5490 | coordinator replay (settled) | not re-run |
| `mkdir -p … ; touch …` (six files) | 5414 | V2-V7 targets | matches the six new files |
| NO_CARD's `mr lost-or-stolen MR1_CARD … ITEM …` | V1 | clap args of V2 | run by `fj3_refuse_remedies_run` (exit 0) |
| `held_value`'s `--held @0,@2` / `--held none`, items before `--held` | V1 | step 2 grammar | run (`fj3_refuse_remedies_run`, `fj3_out_at37`) |
| AT33 `--held @<i>,@<j>` / `--held none` | V1 | `num_args = 1..`, Append | run (`fj3_refuse_at33` exit 0) |
| AT34 `--root-letters B,C,D` | V1 | `parse_root_letters` | run with B,D (`fj3_refuse_at34`) |
| AT35 `ms1@<i>` / `signer@<i>` with `--destroyed` | V1 | `Item::parse`, `num_args = 1` | run (`fj3_refuse_remedies_run`) |
| `both_forms` "name it once" | V1 | step 2 (f) | run (`fj3_refuse_both_forms`, home O) |
| AT79 `signer@<i>` | V1 | step 7 | run `signer@0` |
| `hot_seat_item` / AT86 hot child: `hot` | V1 | step 7 | run on HN |
| AT86 cold seat `@<i>`, `ms1@<i>`, `signer@<i>` | V1 | step 7 | run each on N |
| AT86 no-seat "or the hot device as `hot`" | V1 (spec text) | on N meets AT79 | fails closed; recorded by V's own minors note |
| `no_such_seat` "its seats are …" | V1 | step 7 | run each seat |
| AT87 "give every card … with `--card`" | V1 | step 7 (4) over every card | run (`fj3_refuse_at87_every_card`) |
| `addendum_alone` "give the base card … with `--card`" | V1 | step 7 (1) | run (`fj3_addendum_needs_base`, home S) |
| `retired_seat` "run again with the live card … this one with `--card`" | V1 | chain read, step 6 | run (`fj3_retired_seat_warning`: S positional, N `--card`, no line) |
| `retired_hot` same remedy | V1 | as above | HN leg run (`fj3_retired_hot_warning`); AH leg's remedy not run (Minor M-2) |
| AT36 "give every card with `--card`" | V1 | ChainArgs | not run in slice (AT36 row pins text only) |

## Case tables

Step 2 (spec §5f step 2; V2 `step2`): bad `--held` value (first, as typed,
`mr1…` masked) -> held_value | `none` + any other (incl. second `none`) ->
HELD_NONE_ALONE | no `mr1` value -> NO_CARD | bad item (plain first, then
`--destroyed`, V-D4) -> not_an_item | `--destroyed @<i>` / `@<L>` -> AT35 |
plain and destroyed same item -> both_forms | no item -> NO_ITEM. Every
cell decided; each pinned by `fj3_refuse_step2_order` and its single rows.

Step 7 (V-D5 item-major): addendum, live base absent, item not
mk1/card/journal/new-seat ITEM -> addendum_alone (first) | `hot`, no hot
seat -> AT79 | seat ITEM past m -> no_such_seat | seat ITEM = @<h> ->
hot_seat_item | letter of a cold seat (lowest) -> cold form (parent filling
@<p> included) | hot child letter -> hot-child form | seatless parent letter
-> pass | other letter -> no-seat form | mk1 past m -> no_such_seat (Q2 B) |
mk1 at @<h> -> pass (V-D8) | `--held` past m (lowest) -> no_such_seat
`@<i>` | `--root-letters` letter on no card (lowest) -> AT87. All decided.

Retired warnings: card 0 not retired -> none | seat ITEM / held seat:
both letters exist and differ -> line; agree -> none; card 0 or live chain
lacks seat -> none (V-D7) | `hot`: both hot entries exist and differ ->
line; agree -> none (unpinned: I-1); card 0 no hot seat -> none (AT79).

L (*What it computes*): T_c per item kind (seat/letter -> fills incl. hot
seat of parent; root -> root-made incl. hot; hot -> hot seat iff
same_child; privacy -> none) | carriers: root-made seed plates = root +
ms1 iff named; else ms1 | no carrier = no plate + destroyed signer + not
held (held read off the hot seat) | hot seat gone iff same_child, `-d
hot`, not runner's, parent no carrier | openings: (wait, relative, slot,
path) | e_s: lowest all-unreached else E_s, lock = tip reached | sweep:
(wait, wait0&relative, card, shape), none last | live chain / alone
retain / at43 hot iff parent no carrier. Every cell decided in L's
*Decisions*; none left to the implementer.

## Advice lens

- Retired-seat and retired-hot warnings on a seed theft: they never change
  the triage of this run; the remedy reruns with the live card positional
  and leaves the verdict to the live letters. Followed literally for S/N
  (no line, exit 0). On a lost device (`hot`) for retired HN: rerun with
  HN1 positional (`fj3_retired_hot_warning`, no line, AT47 hot line).
- AT33/AT34/AT35/AT79/AT86/AT87/held/no-seat remedies: each followed
  literally above; none yields a wrong card or seat binding.

## Minors and Nits

- **M-1** [r1-fold] Prose differs from the blocks after r1's L I-1: L's
  *Decisions* (plan 3833: "an addendum's hot seat and hot entry are its
  live base card's, for every addendum given"), L-Q1 (3902) and V-D6
  (5546: AT33 reads `live_base_of(0)`) still say live base card; the
  code (`hot_of`, `hot_card`, `at33` through `positional_hot`) takes the
  own base card first. No output differs; a Haiku implementer copies the
  blocks. Fix: "its own base card's (`own_base_of`), else its live base
  card's".
- **M-2** [author] `fj3_retired_hot_warning`'s AH leg prints the
  retired-hot remedy ("run this again with the live card <dHN1> as the
  card and this one with `--card`") but no leg runs it (HN's leg does).
  Likelihood: fails as a rerun at worst by refusal, positional HN1 is a
  live base card (no wrong card).
- **M-3** [author] L mutations surviving all 188 rows, each unreachable
  or needing two unusual conditions (measured at `2dc2f49c`, 20 run, 13
  killed): `no_plate_left` reading plain `root` as destroyed (needs plain
  `root` plus `-d signer@<i>` of a root-made seed); `form_of`'s absolute
  tie (a height and time lock on one path: `template_mixes_timelocks`
  refuses); `form_of`'s longest relative lock (two relative locks on one
  path); `SeedAnalysis::compromised`'s `root` clause (read only for a
  seatless parent, never root-made, AT87); time rounding, fingerprint
  test and the alone-retain (already r1 L M-2, N-2).
- **N-1** [r1-fold] r1 V N-1 (step 4's "Expected: `unexpected: 1`" with
  no stop rule), owned by plan r2, is still unfixed (plan 5486); stays Nit.

## Deferred minors in this slice (re-graded)

- r1 L M-5 (`hot_of`'s choice called unobservable, plan 14462 and L-Q1):
  text unchanged after the fold that made it observable; stays Minor
  (prose only; the rows pin the code). Folded into M-1 here.
- r1 L M-1..M-4, N-1, N-2; r1 V M-1..M-3: text not changed by the r1
  fold; not re-graded. None now C or I.

## Design concern (ungraded)

- AT86's no-seat form offers `hot` on a card with no hot seat (spec text,
  frozen; fails closed at AT79).

## Outside the slice (Critical only)

None.
