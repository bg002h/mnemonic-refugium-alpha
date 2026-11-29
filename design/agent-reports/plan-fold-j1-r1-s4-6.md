r1-s4-6: 1C/5I/6M/4N

# J1 build plan review r1, slice s4-6 (Steps 4 A, 5 S, 6 H)

Reviewer: Opus, adversarial, independent. Worktree `/scratch/code/shibboleth/mr-plan-fold-j1`,
branch `plan/fold-j1`, head `9b9763c3`. Slice: `design/PLAN_build_fold-j1.md` L3301-4935
plus the edit blocks those steps apply (A1-A18, S1, H1-H3, H6-H11) and the step-1
edits they own (R21-R25, R37, R38, R41, R42, R47-R55). Scratch worktree
`/scratch/code/shibboleth/scratch-j1-r1-s4-6` (off `9b9763c3`) was used for two probes
and has been removed.

Probes run (results quoted where used):
- P1 (clap): `Cli::command().try_get_matches_from(["mr","create","--network","testnet","--room","3"])`,
  `index_of`/`value_source` for the 12 ids of `CARRY_OVER_FLAGS`: `epochs index_of=Some(6) source=Some(DefaultValue)`;
  the other 11 `None`.
- P2 (BIP-85 letters, `own_seed` replicated in a mr-codec unit test): 24-word children, indexes 0-5:
  `B@0: 0:J 1:F 2:N 3:J 4:G 5:A`; `E@31: 0:G 1:P …` (matches the plan's measured "HSP … child letter G");
  `J@0: 0:G …`; `A@0: 0:E …`; `G@0: 0:P …`.
- BIP-39: AT16 word ranges in `fj1_add_letter_used_refused` checked against
  `vendor/bip39/src/language/english.rs` (2048 words, block 128·L … 128·L+127): all 13 ranges match.

## Critical

### C-1 [author] A successor's new hot child can take a letter the chain already uses (spec rule not built)

- Where: plan L4514-4528 (H5, `NewChild` row: "`hotrun::plan(..)` as today"); no step builds the
  rule. Spec L20773-20775: "The hot seat takes the new child's own letter on the successor's seat
  map, and the child search counts every letter any card given to the run names as taken."
  Today's search does the opposite on purpose: `crates/mr-codec/src/hot.rs:243-248` ("The seat
  letters of `--bundle-card`/`--sibling` cards … never make a letter not free (spec §5c L4701, the
  ruled base rule)"); `taken` is only the new card's cold seats and lettered account entries
  (`crates/mr-cli/src/create/hotrun.rs:388-407`). The plan never mentions the J1 rule (no
  "taken"/"search" text in steps S or H; `SuccessorHotIn.named` feeds only AT15/AT17).
- Failure (measured letters, P2): HN's hot seat holds child B/24/0, letter **J**. A theft
  recovery as spec L20796-20798 tells the owner to run it: HN's successor with `--replace @2
  --hot-child B:24 --seeds "<B words>" --retire-child B/24/2` (the stolen device's other
  children). Floor 2, search from index 3: B/24/3 has letter **J**; `taken` = {B, D}; the plan's
  build accepts it and exits 0 with hot entry B/24/3, seat @2 letter J, the same letter as the
  stolen child on HN's seat map. The spec's run skips index 3 (J is named by HN) and mints
  B/24/4 (letter G). Wrong card, exit 0, no row catches it (HN1's B/24/1 is letter F by chance).
  A `hot` kit then holds two ms1 plates of letter J (old and new child), which `mr` refuses
  together ("two given seeds of one letter", §5c), the ambiguity *Fresh letters* exists to
  prevent.
- Fix (H5, new paragraph after the table): "On `NewChild`, the child search's taken letters are
  today's (`hotrun::taken_letters`) plus every letter any chain card or `given` card names (seat
  map; bundle entries' account letters, child entries' parent and child letters), the
  `SuccessorHotIn.named` letters, each `TakenBy::ChainCard(<d>)` (new variant, `<d>` the first
  card naming it); the record route's `check_tried` takes the same set. `SameChild` and the
  sharing form keep today's `taken` (the predecessor names the kept child's own letter, so
  `hot_on_plan`'s letter check must not see it)." Add a leg to
  `fj1_hot_at85_child_below_a_retired_child` (or a new row): HN's carry-over `--replace @2
  --hot-child B:24 --seeds "<B words>" --retire-child B/24/2 --keys @0=B0r0 @1=D1r0`, stdin the
  device name: exit 0, hot entry B/24/4 (B/24/3's letter J is HN's seat @2's).

## Important

### I-1 [author] `shape_flag_order` (edit A4) lists `--epochs` on every run: every carry-over successor is refused

- Where: plan L3505-3514 (A4 `shape_flag_order`, by `ArgMatches::index_of`), used at L4015
  (S-2 step 4b). `epochs` is a `bool` flag (`create.rs:93`, `ArgAction::SetTrue`, default
  `false`), and clap gives a default value an index (`vendor/clap_builder/src/parser/parser.rs:1102-1114`,
  `react` → `push_arg_values` → `add_index_to` for `ValueSource::DefaultValue`). Probe P1:
  `epochs index_of=Some(6) source=Some(DefaultValue)` with `--epochs` not typed.
- Failure: S's command (and SA, SE, S1P, HN1, every carry-over row and fixture) meets S-2 4b
  with `shape_flag_order == ["epochs"]`: exit 2, "mr: `--epochs`: a carry-over successor takes its
  shapes and fields from the cards it absorbs; give `--room` and `--shapes` …". Its advice is
  wrong (no flag was typed). Step S's gate prints `step-FAIL`, and the cause is in an edit block,
  which the step text does not explain: stop and ask. (`main.rs:198-205` already guards
  `min_lead` the same way: "its default is a value".)
- Fix (A4 body): 
  ```rust
  let mut v: Vec<(usize, &str)> = CARRY_OVER_FLAGS
      .iter()
      .filter(|(id, _)| m.value_source(id) == Some(clap::parser::ValueSource::CommandLine))
      .filter_map(|(id, _)| m.index_of(id).map(|i| (i, *id)))
      .collect();
  ```
  and add to `fj1_succ_carry_over_shape_flags_usage`'s cell: "S's command as written exits 0
  (no flag listed when none is typed)".

### I-2 [pre-existing TRACE rows; author: step-6 table and fixture choice] Rows give HN a "new" seed J, but HN already names J (its hot child X0's letter)

- Where: TRACE L6342 `fj1_hot_at80_parent_replaced_then_runs`, L6347 `fj1_hot_at82_reasons_then_run`
  (third form), L6348 `fj1_hot_at83_then_runs`; plan L4627, L4632, L4633 and author choice
  L4844 ("J at @0 `own_seed('J', 0, "")`").
- Failure (P2): X0 = child 24/0 of `own_seed('B', 0, "")` has letter **J**, so HN's seat map is
  B, D, J and its hot entry names child letter J. `--replace @0 --word1 @0=<J word 1>` is a seed
  replacement whose letter must be fresh (spec L21424-21430); step 8 refuses before step 9:
  exit 1, "mr: seed letter J at seat @0 is already used by card <dHN> given to this run: …",
  never AT80's parent-replaced form or AT83. The three rows fail as written; the build stops at
  GREEN H. The fixture guard (`hot_children()`, plan R1 ~L12404) compares seeds (`same_seed`),
  not letters, so it does not catch this.
- Fix: replace J with a letter fresh on HN whose child 24/0 is also fresh there: A
  (`own_seed('A', 0, "")`, child 24/0 letter E, measured P2) in the three TRACE rows (R-step
  replacements, every "J" of those rows' rule text → "A", "<XJ>" → "<XA>") and in plan L4627,
  L4632, L4633, L4844. (G@0, child P, also works.) Add to `hot_children()` an assertion that
  X0's, X1's and Y0's letters are not a letter the HN/HS rows use as a new seed.

### I-3 [author] Step A-2 step 3 counts a retired addendum as a live addendum of the base card

- Where: plan L3335: "`addenda` = the `--card` cards that are live addenda of `cards[0]` (an
  addendum whose `parent_set_id` is `cards[0]`'s set id, **or linked to it through a successor's
  `pred_set_id` per `chain.links()`**)". Spec L21008-21014 (*Live and retired*): live addenda are
  those whose `parent_set_id` is the live base card's set id; "every addendum whose parent is
  retired (its `parent_set_id` a retired base card's set id, or a given successor's
  `pred_set_id`)" is **retired**.
- Failure: SA (carry-over of N that absorbed A); a kit gives the whole chain, as AT53 and AT6's
  remedy tell it to: `create --addendum-to SA --card N --card A --no-other-addenda …`. Spec: A is
  retired, no live addendum is given, `--no-other-addenda` is required and the run goes on. The
  plan's rule counts A: exit 2, "mr: `--no-other-addenda`: card <dA> given with `--card` is an
  addendum of card <dSA>: drop `--no-other-addenda`", which is false. Without the flag, the plan
  accepts a run the spec refuses. The step-1 text (the addenda answer) is also shared by S
  (S-2: "Steps 2 to 4 as A-2"). The wording "linked … per `chain.links()`" is open to several
  readings, so Sonnet must choose.
- Fix (L3335): "`addenda` = the `--card` cards that are addenda whose `parent_set_id` is
  `cards[0]`'s set id (spec §5d *Live and retired*; an addendum linked to `cards[0]` only through
  its `pred_set_id` is retired and is not counted)."

### I-4 [author] H3 needs the chain cards as `Given`s; steps A and S never provide them

- Where: plan L4358-4376 (H3: "Step S reads the `--supersedes` card and each `--card`
  (assumption on S …): every chain card is a `Given` with `flag: "--supersedes"` or `"--card"`,
  so `sibling::resolve_id` … resolves them"), against L3333 (A-2 step 1: "`read_one`'s `Given` is
  used only for its `card`"), L3688 (`ChainRun.given` = `--sibling`/`--bundle-card` only) and L3350
  (A-4 item 5 removes a `--sibling` equal to a chain card from `given`). S-2 does not mention it.
- Failure: `fj1_hot_at85_compromised_forms` (i), `--compromised <idHN>` with no `--sibling HN`,
  resolves over `given` (siblings only) and meets §5c's "give set … as `--sibling` too"
  (`Error::CompromisedCardNotGiven`), which spec L20831-20833 says must not fire. The
  `fj1_hot_room_keeps_child_warning` and `fj1_hot_at85_*` reruns with `--compromised <idHN>` fail
  the same way. If the implementer adds the chain `Given`s to `given`, `collision_check` (:3037),
  `set_id_check` (:3215) and `hotrun::history` (every given mr1 card becomes a history card, against
  H3 item 2) see them, and the sibling exemption breaks. Where they go is an undecided point.
- Fix (A-2 step 1 and H3): "`ChainCard` gains `pub given: Given` (`read_one`'s, its `flag`
  "--addendum-to", "--supersedes" or "--card"). `hotrun::history(a, &given)` becomes
  `hotrun::history(a, &given, &chain_givens)`, with `chain_givens` each `ChainCard.given` in run
  order: `--compromised` and `--hot-on` resolve over `chain_givens` then `given`; `h.cards` gets
  the `--supersedes` card (`owner_own = true`) and each `--card` a `--compromised` value resolves
  to (H3 items 1 and 2); `other_card_letters` is unchanged. `collision_check`, `set_id_check`,
  the sibling question and the order-of-a-move loop read `given` alone. Step 9's
  `SuccessorHotIn.compromised` resolves the same way."

### I-5 [author] How step 10 runs a carry-over's shapes from copied header fields is undecided

- Where: plan L4028 (S-2 item 7: each carried shape a `ShapeSpec` "whose `template` is the chain
  shape's template … the field values below are copied, so only `template` is read from the
  spec"), L4034 (S-3 item 4: fields (a) … (i) copied into the header), L4035 ("a carry-over's
  guardrails run on the copied fields"), L4166 (D-AS8). `run_numbered` builds every shape's rows,
  axis and evaluator from a `ShapeSpec` (`create.rs:2270-2273` `slots_of(&x.slots, …)`, and the
  axis from the delta/anchor fields), and `ShapeSpec.slots` is `Slots::Preset(String) |
  Slots::File(PathBuf)` (`create/shapes.rs:26-34`), so it cannot carry a header's table.
- Failure: Sonnet must invent where `rows`, `axis`, `units`, `own_wallet`, `ev`/`more_evs` and
  `room = s_total − Σ S_k` come from for a carry-over. A `ShapeSpec` left at defaults gives
  `slots_of` a wrong or missing table and the default delta. Then the guardrails, the horizon
  line ("0 … 23 (" in `fj1_succ_room_takes_fields`), `Σ S_k` and the header disagree with the
  carried card, or the carried shape's addresses move. Also, "Not covered" (L4174) lists the
  integration as prose only.
- Fix (S-2 item 7 and S-3 item 4, in full): "For a carry-over, `chainrun` fills each
  `ShapeSpec` with `template` only (`preset: None`, `slots: Slots::Preset("none".into())`, every
  other field default; `run_numbered` never reads them). In `run_numbered`, when `chain.kind ==
  CarryOver`, shape k's walk, axis (Δ, anchors), slot rows, units and own-wallet set are those of
  `cards[carried[k].0].card.shape(carried[k].1)?` (name the exact accessors: its evaluator's rows
  and axis, its `ShapeHeader`/`Header` fields), in place of `slots_of`/`table_rows` and the
  axis flags. `ev`/`more_evs`, the guardrails, the horizon lines and the header's per-shape fields
  are built from those values." Add a codec assertion to `fj1_succ_carry_over_makes_successor`:
  each carried shape's (a) … (i) header fields equal the chain shape's.

## Minor (one line each)

- M-1 [author] L3339/L4024-4026: step 8 must know a seed-named new or replaced seat's letter
  (for AT15, AT17, AT88). "As today's `create_letters` reads it (step 10)" does not say whether
  the prelude matches seeds to keys itself or the check moves to step 10. State: "the prelude
  matches each `--seeds` seed to the seat's key at its computed path, as `create_letters` does".
- M-2 [author] L3343, L4021, L4115: `card::round_of` is `pub(crate)` after C1 (L2510), so
  `chainrun` (mr-cli) and the mr-cli test `fj1_succ_rounds_computed` cannot call it. Make C1
  `pub fn round_of`, or name a public accessor.
- M-3 [author] L4021 (S-2 4h): "on which i has a round" together with "`round_of` … (0 when
  absent)" lets a card that lacks seat i (i ≥ its m) give round 0, so a room successor's added
  seat gets round 1. Spec L20664-20666 gives it round 0. Add "(only cards whose m > i)".
- M-4 [author] L4033 (S-3 item 3): "a kept seat (not in `--replace`; on a room successor every
  seat the chain has)" can be read to AT89-check a room successor's `--replace` seat. Write "on
  either kind, every seat the chain has that is not in `--replace`".
- M-5 [author] L4623/L4643: "built by step A's helper … (stop and ask if A's helper takes no
  base)". Step A's table (L4099) names only `fj1_common::create(..)`, so this is a planned stop.
  Name the helper and its signature (for example `addenda_chain(base: &Made, letters: &[char],
  first_seat: u8, per: usize, roles: &[&str]) -> Vec<Made>`).
- M-6 [author] L4874-4880, AT84's remedy (a) followed literally (keeping `@2=`) meets today's
  "drop its `--keys`" refusal. It fails closed and converges. It needs (1) `--hot-child` on a kept
  carry-over and (2) choosing remedy (a). Agree it is Minor (spec text, frozen).

## Nits (one line each)

- N-1 L4526-4527: "(H edit H4/H5: a parser conflict)" cites edits that L4710 says were dropped;
  cite A1's `conflicts_with_all`.
- N-2 R22 (L12807-12815): the replacement still says "on N0" and "N0's" after renaming it NP (the
  row table L4101 says to read them as NP's). Rewrite the text instead.
- N-3 L4087: the plan's first-card run uses `--card <A's strings>`; TRACE L6273 says `--card N`.
  Both are refused by `requires`. Align them.
- N-4 L4625: "`--hot-parent-fp 8d8cd58a` (B's fp read from the seed, not typed)" is both a
  literal value and "not typed". Write "`fp(&seed('B', 0))`".

## Mandatory checks

### 1. Create-input table (commands the slice prints or runs)

| Command | Flags checked against | Result |
|---|---|---|
| Step 4/5/6 runs: `touch`, `plan-edits.py --step A/S/H`, `cargo build/fmt/clippy/nextest --locked`, gate script, `git add/status/commit` | edit counts A1-A18 = 18, S1 = 1, H1-H3+H6-H11 = 9 | match the "Expected" lines. Step S's `step-ok` cannot be reached until I-1 is fixed |
| Fixture `create --addendum-to …` (A, A2, AX, AY, AH, AP, AQ, AE, XA-XC, HS addenda) | A1 (`requires = "shapes"`, conflicts list), CreateArgs ids | flags exist; no conflict is typed. Q5: no key at an unused parent seat (checked XA, AH) |
| Fixture `create --supersedes …` (S, SA, SE, R, RT, HN1, U/UM3/UM0 room, X2 is a first card) | A1 conflicts (round, hot, hot_on, root, seat_map, bundle_*) | none typed; `--hot-record` runs give `--hot-key` and `--hot-parent-passphrase` (`requires_all`), and `--hot-parent-fp` requires `--hot-record` ✓. **Every carry-over fails at S-2 4b (I-1)** |
| `fj1_hot_flags_usage`: + `--hot @2` / `--hot-on <idHN>` | `--hot`/`--hot-on` `requires = "hot_child"` (HN1 gives it) and conflict with `supersedes` | exit 2, conflict text (validated before requires) ✓ |
| `fj1_add_hot_and_bundle_flags_usage` `--hot @3` without `--hot-child` | requires and conflict | exit 2 "error: " either way. The plan's cell decides "begins error:" ✓ |
| AT80/AT81/AT83 printed hot flags (`--hot-child X:len`, `--first-hot-child X`, `--seeds`, `--hot-record/--hot-key/--hot-parent-passphrase/--hot-parent-fp`) | CreateArgs | all exist; the parser values (`letter:12\|24`, `letter/12\|24/i=word`) match ✓ |
| `kept_child_record_unconfirmed` remedy (drop the four record flags) | `requires` chains | dropping all four leaves no orphan `requires` ✓ |

### 2. Case tables (rules in the slice)

- Clap step 1 (spec L21893-21902): every listed conflict appears in A1 (addendum: 20 ids incl.
  template, template_preset, horizon, room, 12 hot/bundle flags; supersedes: 7). `--card`,
  `--no-other-addenda` require the group. `--replace` requires supersedes ✓. No missing cell.
- Addenda answer (step 4): {no addendum given, no flag} → usage ✓; {addendum given, flag} → usage
  ✓; {retired addendum only, flag} → **plan refuses, spec runs (I-3)**; {retired only, no flag} →
  **plan runs, spec refuses (I-3)**.
- Successor step 7 order a-h (L4014-4021) matches spec L21924-21934 ✓, except 4b (I-1) and 4h's
  added-seat cell (M-3).
- Step 9 (H4, L4450-4507) against spec L21945-21951 and L20762-20949, cell by cell. AT84 →
  AT83 → AT82 (three reasons; the seatless case falls to step 4) → AT15 second form / AT17 (x ≠ P
  only) → AT80 (four forms) → AT81 → AT85 (lowest index, retire before compromised; own vs
  below by exact equality) → warning (retire and compromised empty) → outcome. All cells are
  decided and agree with the spec. The Dropped case with a stray `--replace @h` is not decided
  (it cannot be reached by any printed text; not graded).
- Horizon (A-4 item 10, S-3 item 8, A13): addendum → parent's; carry-over → predecessor's
  (`--horizon` refused at 4b); room without `--horizon` → predecessor's, whatever the axis; room
  with `--horizon` → today's range texts, no axis refusal; first card/upgrade → today's block
  unchanged (the inner match is byte-identical to `create.rs:2249-2266` but for `&& chain.is_none()`) ✓.
- Set-wide e_hi (A14-A18, A-4 item 11): peers = the base card's set (by `set_key`) plus the new
  card's other shapes. A shape with no axis keeps 0. Capped per shape. Matches spec L31640-31652 ✓.

### 3. Advice lens

- AT30, `pubkeys_mismatch`, `addendum_key_unused`, AT89 (lower seat, kept fingerprint), AT88,
  AT76, `no_path_convention`, `carry_over_flag`, `room_template`, `ROOM_WITHOUT_SHAPES`,
  `NO_REPLACE`, AT6 forms, addenda answer, AT15/AT16/AT17. Each followed literally: it runs or
  converges through a further named refusal. Exceptions: `carry_over_flag`, which fires with
  advice for a flag never typed (I-1); `no_other_addenda_with_addendum`, which names a retired
  addendum as an addendum of the base (I-3); and the AT15 text, which J-based HN rows meet where
  the rows expect AT80/AT83 (I-2).
- AT80 (4 forms), AT81, AT82 (3), AT83, AT84 (3 remedies; (a) literal: M-6), AT85 (both forms,
  both inputs), the kept-hot-child warning, `kept_child_unconfirmed`, `kept_child_record_unconfirmed`:
  each remedy leads to a run the step-6 table makes. The record-form remedy is the seed-form run,
  `--replace @2` plus `--seeds E` ✓. Under C-1, a `--replace @h` remedy run can mint a reused
  letter.

### 4. Run what you print

Rows that run their printed text: `fj1_add_addenda_answer_then_runs`, `_parent_retired_then_runs`,
`_parent_is_addendum_then_runs`, `_letter_free_then_runs`, `fj1_add_chain_checks_on_new_card`
(Q5 leg), `fj1_later_card_pubkeys`, every `fj1_succ_*_then_runs`, `fj1_succ_no_replace_refused`,
`_room_template_refused`, `_room_lower_seat_then_runs`, `_room_kept_fingerprint_refused`, every
`fj1_hot_*_then_run(s)`, `fj1_hot_at84_then_each_remedy`, `fj1_hot_room_keeps_child_warning`,
`fj1_hot_room_keeps_unconfirmed_child_then_runs` (both forms). Rows that pin text only (their
commands are run, if at all, by X/V rows outside this slice): `fj1_add_at4_text`,
`fj1_add_at5_text`, `fj1_add_order_of_an_addition`, `fj1_succ_order_and_at14` (the order of a
successor's `mr verify` commands: I found no row that runs them for a successor),
`fj1_succ_at4_at5` (S's AT4/AT5), `fj1_succ_no_key_texts`, `fj1_succ_report_at8_at9`.

### 5. Deferred minors in touched text (this slice)

- r1 M-2 (AT80 seatless, empty list): decided Q6 = B with a row. Stays Minor/closed by decision.
- r1 M-16 (hot parent at two seats): decided Q7 = C (H0), no row. Stays Minor.
- r2 M-7: re-graded Important and fixed by Q14 (R47-R51, `at84`, `at85_*`). The texts check out
  against spec L20923-20944.
- New `mr-fold-j1-plan-decided-gaps` (deferred-minor): its Q5 and Q8 items, whose text is in
  this slice, are built as stated (A-4 item 2; H2b/H11). Not C or I.
- The plan's own re-grades of r1 M-14, r2 M-6, r2 M-12 and r4 M-2 (text unchanged): I agree.

### 6. External protocol facts

- BIP-39 English 128-word letter blocks: verified (13 ranges, vendor wordlist).
- BIP-85 24-word child letters: computed with the codec's `bip85_child` (P2). HSP's measured G
  reproduces, which is the basis for I-2 and C-1.
- clap 4 default-value indexing: verified in vendored source and by probe P1 (I-1).

## Outside the slice (Critical only)

None.

## Design concern (ungraded)

- `kept_child_record_unconfirmed` makes the holder of only the hot device give seed <P>. A
  record-only route to a new child on a fingerprint-less predecessor is left to the AT81
  must-decide.

C / I / M / N = 1 / 5 / 6 / 4
