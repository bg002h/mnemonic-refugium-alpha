### Step 2: GREEN M, `member --for-spend` and every other verb in card seats (letter M)

#### Items

- Build impact **(13)** (plan-owned; J3 plan must-decide
  `mr-fold-j3-r4-member-renumbered-paths`, option A+): `member --for-spend`'s
  path list (`handout::spend_path_lines`, `share_text`'s shortfall), its
  single-key lines (`handout::single_key_lines_of`, also reached by plain
  `member`), the spend recipe's per-path lines and the heir test
  (`handout::heir_shape`, `heir_shape_hot`) in card seats on a shape k ≥ 1.
  Its FOLLOWUPS line (13) in `mr-fold-j3-build` closes with this step's GREEN
  commit.
- Build impact **(14)** (plan-owned, added by this step's audit; FOLLOWUPS
  `mr-fold-j3-cross-verb-local-seat-audit`): every other verb that prints or
  compares a shape's seats, on a shape k ≥ 1 and on an addendum's shape 0,
  in card seats (*The audit* below names each reader). Its FOLLOWUPS line
  (14) closes with this step's GREEN commit, and the audit entry's status
  goes `owed-to-build` to `resolved` with it.
- Deferred minors assigned: `mr-fold-j3-spec-r4-deferred-minors` M-1 and
  `mr-fold-j3-spec-r3-deferred-minors` M-6 (*Deferred minors*).

#### What exists (at `2abac883`; resolved by grep)

- `crates/mr-codec/src/card.rs`: `CardShape::seats` :1132 (the card seat of
  each own `@j`; shape 0's `0 … n₀−1`, an addendum's shape 0 its
  `shape0_mapping`), `CardShape::in_card_seats` :1162 (a text's `@j` written
  as card seats), `CardShape::card_seat_map` :1169 (the lead's, step 1 D).
- `crates/mr-codec/src/paths.rs`: `CardSeatMap` :151 with `to_card` :173,
  `set_to_local` :193, `path_to_card` :199, `quorum_to_card` :208,
  `key_sets_to_card` :228 (the lead's).
- `crates/mr-codec/src/handout.rs`: the `use crate::paths::{…}` line :16;
  `single_key_lines` :364, `single_key_lines_of` :371 (its loop over
  `slow.seats()`, local seats, compared with `only`, card seats); 
  `path_verdict` :480 (its `min_signers_within(s, p, signers)` :498);
  `spend_path_lines` :515 (`member_key_sets` :531); `share_text` :591;
  `heir_run` :664, `heir_shape` :671 (`member_key_sets(e, 0)` :701),
  `heir_shape_hot` :733; `recipe_path_line` :942; `spend_recipe` :1109
  (`member_key_sets` :1174). `destination_rule` :809 is not touched (step K
  edits it).
- `crates/mr-codec/src/export.rs`: `member_unlocks` :924 (`member_key_sets`
  :931).
- `crates/mr-cli/src/member.rs` (`run` :90): `shape_seats` :130;
  `describe::member_lines` :177; `describe::deadline_lines` :196;
  `checks.refusal()` :223; `checks.lines` :252; `checks.warnings` :260;
  `path_opens_lines` :263; `unlocked_here_lines` :270; `cost::cost_lines`
  :275; `seeds` :332 and `plates` :333 (card seats, from `seating`);
  `signers` :342; `single_key_lines_of` :344; `spend_path_lines` :348;
  `hot_own` :614 (a card seat); `heir_shape_hot` :636; `spend_recipe` :646.
- `crates/mr-cli/src/address.rs` (`run` :71): refusals :195,
  `migrating_lines` :205, `checks.lines` :228, `checks.warnings` :229,
  `path_opens_lines` :232, `unlocked_here_lines` :239, `single_key_lines`
  :244.
- `crates/mr-cli/src/current.rs` (`run` :137): `ans.lines` :242,
  `migrating_lines` :264.
- `crates/mr-cli/src/decode.rs`: the card-seat branch `if card.shape_count()
  > 1` :138, the one-shape origin paths `(card.shape_count() == 1)` :153,
  `describe::slot_lines` :253, `describe::deadline_lines` :291; its unit and
  template lines already go through `shape.in_card_seats`.
- `crates/mr-cli/src/export.rs`: `ex::member_unlocks(ev, e, s, tip)` :3151.
- `crates/mr-cli/src/create.rs`: `role_table` :1041 (shape 0 pushed with map
  `None` :1053), `shape0_seats` :2313, shape 0's `policy::guards` :2802 and
  `policy::cost_lines` :2840, its slot table and row echo (`policy::table_lines`,
  `policy::echo_rows`; audit line 47) (a later shape's are mapped by `in_card_seats(…,
  &x.mapping)` at :2829-2834 and :2849-2858), the `role_table` call :4212.
- Measured at `2abac883` (section M; base suite `4012 tests run: 4012
  passed, 35 skipped`): every wrong line of *The audit*, on RV, SK, RVR, OL
  and J1's A (fixtures in M-planowned's TRACE bullet), e.g. RV `member
  --shape 1 --epoch 0 --slot 0 --for-spend --compromised` with seed B: "path
  @0, @1: your seeds give 1 of the 2 signatures it needs; the rest: @1; open
  now".

#### What to build

The one rule (step 1 D): compare in card seats, call the shape's evaluator
in its own seats, print card seats. Two ways to apply it, each decided
(*Decisions* D-M1, D-M2):

**M-1. The comparing readers (handout, export).** Each takes the shape's
`map: &CardSeatMap` as a new last parameter (`single_key_lines`,
`single_key_lines_of`, `spend_path_lines`, `heir_run`, `heir_shape`,
`heir_shape_hot`, `spend_recipe`, `export::member_unlocks`; `path_verdict`,
private, takes `map` second and the evaluator's own path `local` before the
card path):
- `single_key_lines_of`: loops over the counts' own seats `j`; `x =
  map.to_card(j)` is what `only` is compared with and what the line prints
  ("key @x alone spends …", and the `tr()` note's "seat @x of the card");
  the counts read `{j}`.
- `spend_path_lines` and `spend_recipe`: each `(local, lq)` of
  `member_key_sets` becomes `p = map.path_to_card(&local)` and `q =
  map.quorum_to_card(&lq)`; every comparison (`path_verdict`, the
  recipe's sort) and every printed seat (`share_text`'s shortfall, the
  quorum text, `recipe_path_line`) uses `p`, `q`; `path_verdict`'s tree
  branch (past `MAX_KEY_SETS`) calls `min_signers_within(s, local,
  &map.set_to_local(signers))`.
- `heir_shape`: iterates `map.key_sets_to_card(&ev.member_key_sets(e, 0)?)`,
  so `seeds` (card seats) and the hot child's seat it sets aside
  (`heir_shape_hot`, `hot_own`, a card seat) are compared in card seats.
- `export::member_unlocks`: iterates `map.key_sets_to_card(…)`.
- Callers: `member` builds `let card_map = shape.card_seat_map();` once,
  after `shape_seats`, and passes `&card_map`; `address` passes
  `&shape.card_seat_map()` to `single_key_lines`; `export` passes
  `&shape.card_seat_map()` to `member_unlocks`; the two codec tests that
  call `spend_recipe` (`jf2_items.rs`, `jf3_items.rs`) pass an identity map
  `CardSeatMap::new(vec![0, 1, 2])` / `vec![0, 1]` (their templates' seats),
  which changes nothing they check.

**M-2. The finished-line printers.** `describe::member_lines`,
`describe::deadline_lines`, `describe::slot_lines`, `handout::checks`'
refusals, lines and warnings, `handout::path_opens_lines`,
`guard::unlocked_here_lines`, `handout::migrating_lines` and `mr current`'s
answer lines and warnings keep their signatures; the verbs map each line
they print by `shape.in_card_seats(&line)`, exactly as `decode` already maps
its unit lines and `create` a later shape's lines (every `@j` in these lines
comes from the shape's evaluator), `member`'s `script:` line among them
(J3-PLAN-OPEN Q3, option B: the answers' fold dropped the exception
Build impact (13) had made for it). `create` maps its shape 0's
`policy::guards` lines, warnings and failure message and its cost lines by
`in_card_seats(…, &shape0_seats)` (identity on a base card, an addendum's
`shape0_mapping` otherwise), and `role_table` gets `shape0: &[u8]` (passed
`&shape0_seats`) and pushes shape 0 with `Some(shape0)`. `decode` reads its
seat fingerprints and origin paths through `card.card_seats()` (its K ≥ 2
branch) whenever `card.shape_count() > 1 || card.header.shape0_mapping.is_some()`.

**M-3. `member`'s cost lines.** `member` maps each `cost::PathCost`'s path by
`card_map.path_to_card` before `cost::cost_lines`.

Edge cases decided here: shape 0 of a base card has the identity map, so
every change prints nothing new there (measured: the whole suite, *Machine
checks*); a seat the shape does not use cannot reach a printed line (every
printed seat comes from the shape's own paths); `only`/`signers` holding a
card seat the shape does not use: `set_to_local` drops it, so it signs
nothing there; `member`'s `member @<j> = card @<i>` lines, the descriptor,
the policy and the `script:` line are unchanged (Build impact (13)). No new
printed wording: only seat numbers change.

#### The audit

Every reader of a shape's `member_key_sets`, `member_paths`,
`member_leaf_paths`, `member_count`, `reference_paths`, `shape_paths` or
`min_signers_within`, and every printer of their seats, across mr-codec and
mr-cli, at `2abac883`, on a shape k ≥ 1 and an addendum's shape 0 ("add0").
Measured by section M and by an Opus audit agent (report
`design/agent-reports/plan-fold-j3-audit.md`, this PR's record of it; base
binary at `2abac883`). Lines 1 to 25 but 9:
the 24 wrong readers, each fixed here and pinned by the row named; 26 and
27 wrong but unreached (M-Q3, J3-PLAN-OPEN Q5 A); 9 fixed too
(J3-PLAN-OPEN Q3 B); 28 kept (M-Q2, J3-PLAN-OPEN Q4 A); 29 to 46 right;
47 wrong, found by the plan's review r1 (M I-1), fixed by M43 and pinned by
leg 4 of `fj3_create_addendum_shape0_lines`.

| # | Reader (file, function, line at `2abac883`) | Verbs | Verdict | Evidence (base) | Fix, row |
|---|---|---|---|---|---|
| 1 | `handout.rs` `spend_path_lines` :515, `share_text` :591, `path_verdict` :480 | `member --for-spend` | WRONG | RV shape 1, seed B: "path @0, @1: … the rest: @1; open now"; seed C: "path @0, @1: your seeds give 1 of the 2 …" | M-1; `fj3_member_renumbered_shape_paths` |
| 2 | `handout.rs` `single_key_lines_of` :371 (from `member`, both forms) | `member` | WRONG | RV seed F `--for-spend`: "warning: key @2 alone spends now" (F alone spends nothing); SK plain: "warning: key @0 alone spends now" (card @2 does) | M-1; `fj3_member_renumbered_shape_paths`, `fj3_member_renumbered_single_key_line` |
| 3 | `handout.rs` `heir_shape` :671, `heir_shape_hot` :733 | `member --for-spend` | WRONG | RV seed C (the heir): "DESTINATION is the address `mr address` gave", no heir line; seed F: the heir's destination | M-1; `fj3_member_renumbered_shape_paths` |
| 4 | `handout.rs` `spend_recipe` :1109, `recipe_path_line` :942 | `member --for-spend` | WRONG | RV seed B: "the @0, @1 path: no lock … the rest: @1 …"; seed C: the @0, @1 path listed first as its own | M-1; `fj3_member_renumbered_recipe_lines` |
| 5 | `cost.rs` `cost_lines` :514 from `member.rs` :275 | `member` | WRONG | RV shape 1: "shape 1: the @0, @1 path: 104.25 vB; …" (`create`: "the @0, @2 path") | M-3; `fj3_member_renumbered_cost_lines` |
| 6 | `handout.rs` `single_key_lines` :364 from `address.rs` :244 (and its `tr()` note) | `address` | WRONG | SK: "warning: key @0 alone spends now"; audit TR: "(seat @0 of the card; …)" for card @2 | M-1; `fj3_address_renumbered_single_key_line` |
| 7 | `export.rs` `member_unlocks` :924 | `export` | WRONG | RV seed C: "@0, @1 any time; @2 from height 999,000 (reached)"; J1 guard J3: "3 of @0, @1, @2, @3, @4 any time; @5 …" (card: @0, @1, @2, @4, @5; @6) | M-1; `fj3_export_renumbered_member_labels`, J1 guard re-pin |
| 8 | `describe.rs` `member_lines` :651, its `drops:` line | `member` | WRONG | RVR(off keep): "shape 1: drops: @0, @1" (card @0, @2) | M-2; `fj3_member_renumbered_member_lines` |
| 9 | `describe.rs` `member_lines`, its `script:` line | `member` | WRONG (J3-PLAN-OPEN Q3, B) | RVR(off keep) slot 1: "shape 1: script: wsh(and_v(v:pkh(@2),after(1051560)))", own `@j` (card seats: "pkh(@1)") | M23; leg 1 of `fj3_member_renumbered_member_lines` pins "pkh(@1)" |
| 10 | `describe.rs` `slot_lines` :434, its `drops:` line | `decode` (`create` maps k ≥ 1) | WRONG | RVR(off keep) `decode`: "    drops: @0, @1" | M-2; `fj3_decode_renumbered_shape_lines` |
| 11 | `describe.rs` `deadline_lines` :548 | `member`, `decode` | WRONG | OL: "slot 0 at epoch 0: the @2 path: deadline = …" (card @1); J1 guard J3 `decode`: "the @5 path", "the @2 path" (card @6, @3) | M-2; `fj3_member_renumbered_member_lines`, `fj3_decode_renumbered_shape_lines`, J1 guard re-pin |
| 12 | `guard.rs` `clamped_verdict` :1351 (via `handout::checks`) | `member`, `address` | WRONG | RVR(keep shift:-30): "slot 1, epoch 1: the @2 path has a lock clamped at its minimum" | M-2; `fj3_member_renumbered_guard_texts` (3) |
| 13 | `guard.rs` `reorder_at` :1492, `reorder_handout`, `inversion_lines`, `at_tip_line` | `member`, `address` | WRONG | RVR(off keep): "… before the @2 path at slot 0 (the @0, @1 path) …"; RVR(add-deadline-height:0 open) `address`: "the @2 path opens before the @0, @1 path, …" | M-2; `fj3_member_renumbered_guard_texts` (1, 2), `fj3_address_renumbered_guard_texts` (1) |
| 14 | `guard.rs` `opening_lines` :1817 (lock-up) | `member`, `address` | WRONG | RVR(add-deadline-height:0 keep): "the @0, @1 path opens at height 1,051,560 …" | M-2; `fj3_member_renumbered_guard_texts` (1, 4) |
| 15 | `guard.rs` `lockup_window` :1901 and `checks`' window line | `member`, `address` | WRONG | same: "slot 1, epoch 1: the @0, @1 path does not open --min-lead before the @2 path …" | M-2; `fj3_member_renumbered_guard_texts` (4) |
| 16 | `guard.rs` `open_test` :3678 / `open_lines` | `member`, `address` | WRONG | RVR(keep open): "the @2 path opens within the short-delay threshold …" | M-2; `fj3_member_renumbered_guard_texts` (5), `fj3_address_renumbered_guard_texts` (1) |
| 17 | `guard.rs` `early_lines` :3740 (marked row, consented) | `member`, `address` | WRONG | RVR(keep open, own-wallet 1): "warning: the @2 path opens within …" | M-2; `fj3_member_renumbered_guard_texts` (6), `fj3_address_renumbered_guard_texts` (2) |
| 18 | `guard.rs` `unlocked_here_lines` :2733 | `member`, `address` | WRONG | RVR(add-deadline-height:0 keep) slot 0: "shape 1: unlocked here: @0, @1; locked at slot 1" | M-2; `fj3_member_renumbered_member_lines` (4), `fj3_address_renumbered_member_lines` (2) |
| 19 | `handout.rs` `path_opens_lines` :428 | `member`, `address` | WRONG | RVR(keep shift:+1): "shape 1: @2 path opens 2031-12-28 (1.8 years)" | M-2; `fj3_member_renumbered_member_lines` (3), `fj3_address_renumbered_member_lines` (1) |
| 20 | `handout.rs` `locked_here` :1640, `migrating_lines` :1718 | `address`, `current` | WRONG | RVR(add-deadline-height:0 open): "… the path of @0, @1; … none of @0, @1 fills a seat" | M-2; `fj3_address_renumbered_guard_texts` (1), `fj3_current_renumbered_lines` (3) |
| 21 | `current.rs` `older_lines` :496 (answer lines and lead warning) | `current` | WRONG | OL: "shape 1: path @2 opens about 328 days …"; `--lead 400`: "… path @2 opens 328 days …" | M-2; `fj3_current_renumbered_lines` (1, 2) |
| 22 | `create.rs` `role_table` :1041, shape 0 with map `None` :1053 | `create` add0 | WRONG | J1's A: "@1 (typed @1): letter C, …: with @0", "@3 … letter G, …: on no spending path" (A is `multi(2,@0,@3)`) | M-2; `fj3_create_addendum_shape0_lines` |
| 23 | `create.rs` shape 0's `policy::guards` :2802 | `create` add0 | WRONG | A: "slot 0: the @0, @1 path opens at height 1,000,000" (card @0, @3) | M-2; `fj3_create_addendum_shape0_lines` |
| 24 | `create.rs` shape 0's `policy::cost_lines` :2840 | `create` add0 | WRONG | A: "  the @0, @1 path: 96.0 vB; …" | M-2; `fj3_create_addendum_shape0_lines` |
| 25 | `decode.rs` `fingerprints_line` :202 and origin paths :153 on a one-shape card | `decode` add0 | WRONG | A `--card N`: "seat fingerprints …: @0 <fpB>, @1 <fpG>, @2 none, @3 none"; "seat origin paths: @0 …/0', @1 …/3'" | M-2; `fj3_decode_addendum_seat_lines` |
| 26 | `create.rs` `same_seed_quorum` :1154 and `hot::same_seed_guard` :551 for shape 0 (:3591-3592) | `create` add0 | WRONG, unreached | code only: `shape0_keys` in own order, lines unmapped; no fixture puts one seed at two seats of an addendum's shape 0 | not fixed: M-Q3, FOLLOWUPS `mr-fold-j3-audit-unreached-readers` |
| 27 | `cost.rs` `Error::CostUnsignable` (:146, :456) through `create.rs` :2840, :2849 | `create` k ≥ 1, add0 | WRONG, unreached (a refusal) | code only: the `?` returns before the map; no template reaches it | not fixed: M-Q3, same entry |
| 28 | `create.rs` "template, in the stored numbering:" :2129 | `create` add0 | kept (M-Q2) | A: "wsh(multi(2,@0,@1))", the stored text as its label says | unchanged |
| 29 | `guard.rs` `deadline_verdict` :2201, `safe_gap_days` :1943 | `member`, `address`, `create` | RIGHT | names no seat | — |
| 30 | `guard.rs` `far_delays` :2081, `far_lock_verdict` :2152, `open_verdict` :1259, `reorder_verdict`, `lockup_verdict`, `lockup_window_verdict` :1964, `unlocked_path_warning` :2711 | `create` (k ≥ 1 mapped :2829-2834; add0 by fix 23) | RIGHT | R-add0-create: "… the @0, @2 path opens 0 blocks before the @1 path …" | — |
| 31 | `guard.rs` `hot_cold_guard_card` :3902 | `create` | RIGHT | maps every seat by `card(x)` (:3940, :3960); `create` passes `shape0_seats` (:3674) | — |
| 32 | `guard.rs` `policy_warnings` :699, `row_check` :460, `is_lockup` :1806, `unneeded_consent_warning` :1379, `bare_sh_slot` | several | RIGHT | name no seat | — |
| 33 | `handout.rs` `row_paths_line` :1326, `shape_summary_line` :1367 | `address` | RIGHT | letters in own order from `address::shape_letters` :331; RV: "2 of {B, F} now; C after height 1,051,560" | — |
| 34 | `handout.rs` `deadline_current_line` :226, `window_closes` :316 | `member`, `address` | RIGHT | name no seat | — |
| 35 | `current.rs` `member_locks` :176, `has_moving_lock` :206, `migration_line` :576 | `current` | RIGHT | name no seat | — |
| 36 | `hot.rs` `hot_cold_guard` :716 | `create` | RIGHT | one-shape cards only (`create.rs` :3671) | — |
| 37 | `hot.rs` `hot_open_slot_warnings` :822, `create.rs` hot slot lines :3690 | `create` | RIGHT | k ≥ 1 passes the own `j` (:3692); an addendum has no hot seat | — |
| 38 | `kits.rs` `survivable` :1614, `spends_today` :1747, `spending_seats` :1783, `slot0_opening` :2654, `run_lines` :4357, `hot_parent_warnings` :4716, `no_cold_owner_key` :4766 | `create` kits | RIGHT | map through `View::local`/`View::card`; RV kit: "@0, @2 any time; @1 from height 1,051,560" | — |
| 39 | `upgrade.rs` `sweep_00` :757 | `upgrade` | RIGHT | md1, one identity shape; names no seat | — |
| 40 | `corpus_m9.rs` :327, :399, :413 | none | RIGHT | evaluators from bare templates | — |
| 41 | `export.rs` (codec) `seats_text` :530, `export.rs` (cli) per-shape block :3078-3122 | `export` | RIGHT | seating's missing seats are card seats | — |
| 42 | `address.rs` `--compromised` branch :117-151 | `address` | RIGHT | maps the hot seat to its own `j` (:124-130) | — |
| 43 | `create/rootrun.rs` :746-790 (`min_signers_within`) | `create --root` | RIGHT | passes `local` (:756-762), prints `sh.mapping` card seats; `--root` with `--addendum-to` refused (AT21) | — |
| 44 | `create.rs` k ≥ 1: `role_table` map :1055-1066, `same_seed_quorum(mev, &local)` :3622, `policy::guards(mev)` :2829-2834, cost :2849-2858 | `create` | RIGHT | RV-create: "shape 1:   the @0, @2 path: 104.25 vB"; left as they are (D-M4) | — |
| 45 | `verify.rs` :1045, :1092; `chain.rs` :598, :871; `common.rs` :749, :2402; `history.rs` :335-346; `seating.rs` :1385 | several | RIGHT | compare card seats with `shape.seats()` | — |
| 46 | `member.rs` key map :184-195 and `--as policy` notes :413-490; `decode.rs`/`units.rs` template and unit lines | `member`, `decode`, `units` | RIGHT | mapped by `shape_seats`, `p.card`, `in_card_seats` | — |
| 47 | `create.rs` shape 0's `policy::table_lines` and `policy::echo_rows` (:4308, :4309 at `1ae6382c`; J3 plan review r1 M I-1) | `create` add0 | WRONG | ADD0 (an addendum of N, shape 0 `wsh(or_d(multi(2,@0,@3),and_v(v:pkh(@2),after(999000))))`, stored `multi(2,@0,@1)…pkh(@2)`, rows `off keep`): "  drops: @0, @1" and "slot 1: off: unit 0 = `multi(2,@0,@1)`" beside the mapped guard lines (card: @0, @3) | M43; `fj3_create_addendum_shape0_lines` (leg 4) |

#### Rows homed here

All 14 rows are in `fj3_member.rs`, homed M (13 new: M-planowned's TRACE
rows, each in §4.3), and the rewritten J1 guard row. Each
mutation below was run by section M on the GREEN tree (one line reverted,
the rows run) and is killed by the row named (*Machine checks*).

| Row | What makes it pass | The one-line mutation it kills |
|---|---|---|
| `fj3_member_renumbered_shape_paths` | M2-M9, M12, M14-M16 | `spend_path_lines` printing `local` (B leg); its quorum left own (B: "the rest: @1"); `single_key_lines_of` printing `j` (C, F legs) or filtering by `j` (C leg); `heir_shape` unmapped (heir legs) |
| `fj3_member_renumbered_recipe_lines` | M10, M11, M17 | the recipe printing `local` (B leg); its verdict over the own quorum (C leg's order) |
| `fj3_member_renumbered_single_key_line` | M2, M14 | `single_key_lines_of` printing `j` |
| `fj3_member_renumbered_cost_lines` | M13 | `member`'s cost paths left own |
| `fj3_member_renumbered_guard_texts` | M25, M26 | `member`'s refusal unmapped (legs 1, 3, 4, 5); its warnings unmapped (legs 2, 6) |
| `fj3_member_renumbered_member_lines` | M23, M24, M26, M27 | `member_lines` unmapped (leg 1); the `script:` line left unmapped (leg 1, J3-PLAN-OPEN Q3; ran in the answers' fold); deadline lines (leg 2), far-lock lines (leg 3) or unlocked-here line (leg 4) unmapped |
| `fj3_address_renumbered_single_key_line` | M2, M18 | `address` calling `single_key_lines` with no shape map |
| `fj3_address_renumbered_guard_texts` | M28, M29, M30 | `address`'s refusals, migrating lines or warnings unmapped |
| `fj3_address_renumbered_member_lines` | M30, M31 | `address`'s far-lock or unlocked-here lines unmapped |
| `fj3_decode_renumbered_shape_lines` | M34, M35 | `decode`'s slot lines or deadline lines unmapped |
| `fj3_decode_addendum_seat_lines` | M36, M37 | `decode`'s card-seat branch only for K ≥ 2; the one-shape origin-path branch still taken on an addendum (M37 reverted; J3 plan review r1 M I-2) |
| `fj3_current_renumbered_lines` | M32, M33 | `current`'s answer lines, warnings or migrating lines unmapped |
| `fj3_export_renumbered_member_labels` | M21, M22 | `member_unlocks` unmapped |
| `fj3_create_addendum_shape0_lines` | M38-M43 | `role_table`'s shape 0 with map `None`; shape 0's `policy::guards` lines or cost lines unmapped; shape 0's slot table or row echo unmapped (leg 4, J3 plan review r1 M I-1) |
| `fj1_first_card_outputs_gain_only_j1_lines` (rewritten at RED, R102-R104) | M21, M22, M35 | `decode`'s deadline lines unmapped (its `j3/decode` run) |

#### The edits of step 2 (letter M)

43 edit blocks, M1 to M43, in ten files: `handout.rs` (M1-M11), `member.rs` (M12-M17, M23-M27), `address.rs` (M18, M28-M31), the two codec tests (M19, M20), `export.rs` in both crates (M21, M22), `current.rs` (M32, M33), `decode.rs` (M34-M37) and `create.rs` (M38-M43). No FIND block touches `handout::destination_rule` (step K's).

#### Edit M1: `crates/mr-codec/src/handout.rs` (replace)

````rust
use crate::paths::{LockKind, LockOrigin, Rate, axis_of, opening, tip_on, within_threshold};
````

````rust
use crate::paths::{
    CardSeatMap, LockKind, LockOrigin, Rate, axis_of, opening, tip_on, within_threshold,
};
````

#### Edit M2: `crates/mr-codec/src/handout.rs` (replace)

````rust
pub fn single_key_lines(ev: &Evaluator, e: u64, s: usize, tip: Tip) -> Result<Vec<String>, Error> {
    single_key_lines_of(ev, e, s, tip, None)
}

/// [`single_key_lines`] for the seats of `only` alone (`None`: every
/// seat): `member --for-spend` names only a key the run signs with
/// ([`signers`]; errata E51 item 15).
pub fn single_key_lines_of(
    ev: &Evaluator,
    e: u64,
    s: usize,
    tip: Tip,
    only: Option<&BTreeSet<u8>>,
) -> Result<Vec<String>, Error> {
    let slow = ev.member_count(e, s, Rate::Slow, tip)?;
    let fast = ev.member_count(e, s, Rate::Fast, tip)?;
    let none = BTreeSet::new();
    let open = slow.value(&none);
    let tr = matches!(ev.walk().root.body, crate::tree::EBody::Tr { .. });
    let mut out = Vec::new();
    for x in slow.seats() {
        if only.is_some_and(|o| !o.contains(&x)) {
            continue;
        }
        let alone = BTreeSet::from([x]);
````

````rust
pub fn single_key_lines(
    ev: &Evaluator,
    e: u64,
    s: usize,
    tip: Tip,
    map: &CardSeatMap,
) -> Result<Vec<String>, Error> {
    single_key_lines_of(ev, e, s, tip, None, map)
}

/// [`single_key_lines`] for the seats of `only` alone (`None`: every
/// seat): `member --for-spend` names only a key the run signs with
/// ([`signers`]; errata E51 item 15). `ev` counts in the shape's own `@j`;
/// `map` is the shape's ([`crate::card::CardShape::card_seat_map`]), and
/// `only` and every seat printed are card seats (J3 Build impact (13):
/// compare in card seats, call the evaluator in its own seats, print card
/// seats).
pub fn single_key_lines_of(
    ev: &Evaluator,
    e: u64,
    s: usize,
    tip: Tip,
    only: Option<&BTreeSet<u8>>,
    map: &CardSeatMap,
) -> Result<Vec<String>, Error> {
    let slow = ev.member_count(e, s, Rate::Slow, tip)?;
    let fast = ev.member_count(e, s, Rate::Fast, tip)?;
    let none = BTreeSet::new();
    let open = slow.value(&none);
    let tr = matches!(ev.walk().root.body, crate::tree::EBody::Tr { .. });
    let mut out = Vec::new();
    for j in slow.seats() {
        // `j` is the shape's own seat, which the counts read; `x` its card
        // seat, which `only` holds and the line prints.
        let x = map.to_card(j);
        if only.is_some_and(|o| !o.contains(&x)) {
            continue;
        }
        let alone = BTreeSet::from([j]);
````

#### Edit M3: `crates/mr-codec/src/handout.rs` (replace)

````rust
/// Whether `signers` sign path `p` of slot `s`, and how it is said: "WHO sign
/// it", or what the signers lack (errata E51 item 15; E54 R4-15: the recipe's
/// step (3) labels each path by the same verdict). The first is how far they
/// sign it ([`Signs`]).
fn path_verdict(
    ev: &Evaluator,
    s: usize,
    p: &crate::paths::Path,
    q: &crate::paths::Quorum,
    signers: &BTreeSet<u8>,
    who: &str,
) -> Result<(Signs, String), Error> {
````

````rust
/// Whether `signers` sign path `p` of slot `s`, and how it is said: "WHO sign
/// it", or what the signers lack (errata E51 item 15; E54 R4-15: the recipe's
/// step (3) labels each path by the same verdict). The first is how far they
/// sign it ([`Signs`]). `p`, `q` and `signers` are in card seats (`map`'s
/// [`CardSeatMap::path_to_card`] and [`CardSeatMap::quorum_to_card`] of the
/// evaluator's `local`); the evaluator is asked in its own seats (J3 Build
/// impact (13)).
#[allow(clippy::too_many_arguments)]
fn path_verdict(
    ev: &Evaluator,
    map: &CardSeatMap,
    s: usize,
    local: &crate::paths::Path,
    p: &crate::paths::Path,
    q: &crate::paths::Quorum,
    signers: &BTreeSet<u8>,
    who: &str,
) -> Result<(Signs, String), Error> {
````

#### Edit M4: `crates/mr-codec/src/handout.rs` (replace)

````rust
        _ => match ev.min_signers_within(s, p, signers)? {
````

````rust
        _ => match ev.min_signers_within(s, local, &map.set_to_local(signers))? {
````

#### Edit M5: `crates/mr-codec/src/handout.rs` (replace)

````rust
/// UTXO's confirmation.
pub fn spend_path_lines(
    ev: &Evaluator,
    e: u64,
    s: usize,
    tip: Tip,
    signers: &BTreeSet<u8>,
    by_seeds: bool,
) -> Result<Vec<String>, Error> {
````

````rust
/// UTXO's confirmation. `signers` and every seat printed are card seats;
/// `map` is the shape's ([`crate::card::CardShape::card_seat_map`]): each
/// path and key set the evaluator gives in the shape's own `@j` is mapped to
/// card seats before it is compared or printed (J3 Build impact (13)).
pub fn spend_path_lines(
    ev: &Evaluator,
    e: u64,
    s: usize,
    tip: Tip,
    signers: &BTreeSet<u8>,
    by_seeds: bool,
    map: &CardSeatMap,
) -> Result<Vec<String>, Error> {
````

#### Edit M6: `crates/mr-codec/src/handout.rs` (replace)

````rust
    for (p, q) in ev.member_key_sets(e, s)? {
        let (_, sign) = path_verdict(ev, s, &p, &q, signers, who)?;
````

````rust
    for (local, lq) in ev.member_key_sets(e, s)? {
        let p = map.path_to_card(&local);
        let q = map.quorum_to_card(&lq);
        let (_, sign) = path_verdict(ev, map, s, &local, &p, &q, signers, who)?;
````

#### Edit M7: `crates/mr-codec/src/handout.rs` (replace)

````rust
pub fn heir_run(ev: &Evaluator, tip: Tip, lead: Lead, seeds: &BTreeSet<u8>) -> Result<bool, Error> {
    Ok(heir_shape(ev, tip, lead, seeds)? == Some(true))
}

/// [`heir_run`], with a run that cannot be told (no seed given, or no
/// receivable epoch at the tip) as `None` (errata E53 R3-3: step (3) of
/// the recipe then names both destinations, [`SweepTo::Unknown`]).
pub fn heir_shape(
    ev: &Evaluator,
    tip: Tip,
    lead: Lead,
    seeds: &BTreeSet<u8>,
) -> Result<Option<bool>, Error> {
````

````rust
pub fn heir_run(
    ev: &Evaluator,
    tip: Tip,
    lead: Lead,
    seeds: &BTreeSet<u8>,
    map: &CardSeatMap,
) -> Result<bool, Error> {
    Ok(heir_shape(ev, tip, lead, seeds, map)? == Some(true))
}

/// [`heir_run`], with a run that cannot be told (no seed given, or no
/// receivable epoch at the tip) as `None` (errata E53 R3-3: step (3) of
/// the recipe then names both destinations, [`SweepTo::Unknown`]).
/// `seeds` are card seats; each key set the evaluator gives in the shape's
/// own `@j` is mapped by `map` (the shape's
/// [`crate::card::CardShape::card_seat_map`]) before it is compared (J3
/// Build impact (13)).
pub fn heir_shape(
    ev: &Evaluator,
    tip: Tip,
    lead: Lead,
    seeds: &BTreeSet<u8>,
    map: &CardSeatMap,
) -> Result<Option<bool>, Error> {
````

#### Edit M8: `crates/mr-codec/src/handout.rs` (replace)

````rust
    for (p, q) in ev.member_key_sets(e, 0)? {
        let in_set = match &q {
````

````rust
    for (p, q) in map.key_sets_to_card(&ev.member_key_sets(e, 0)?) {
        let in_set = match &q {
````

#### Edit M9: `crates/mr-codec/src/handout.rs` (replace)

````rust
/// test finds the heir's shape the run cannot be told
/// ([`HeirShape::SetAside`]).
pub fn heir_shape_hot(
    ev: &Evaluator,
    tip: Tip,
    lead: Lead,
    seeds: &BTreeSet<u8>,
    hot_own: Option<u8>,
) -> Result<HeirShape, Error> {
    let counted = heir_shape(ev, tip, lead, seeds)?;
    if counted != Some(true) {
        if let Some(h) = hot_own.filter(|h| seeds.contains(h)) {
            let mut aside = seeds.clone();
            aside.remove(&h);
            if heir_shape(ev, tip, lead, &aside)? == Some(true) {
````

````rust
/// test finds the heir's shape the run cannot be told
/// ([`HeirShape::SetAside`]). `seeds` and `hot_own` are card seats, `map`
/// the shape's, as [`heir_shape`] reads them.
pub fn heir_shape_hot(
    ev: &Evaluator,
    tip: Tip,
    lead: Lead,
    seeds: &BTreeSet<u8>,
    hot_own: Option<u8>,
    map: &CardSeatMap,
) -> Result<HeirShape, Error> {
    let counted = heir_shape(ev, tip, lead, seeds, map)?;
    if counted != Some(true) {
        if let Some(h) = hot_own.filter(|h| seeds.contains(h)) {
            let mut aside = seeds.clone();
            aside.remove(&h);
            if heir_shape(ev, tip, lead, &aside, map)? == Some(true) {
````

#### Edit M10: `crates/mr-codec/src/handout.rs` (replace)

````rust
/// that works for an heir past the deadline, `member … --for-spend --as
/// policy`, in either form (spec §7a L10941-10944).
#[allow(clippy::too_many_arguments)]
pub fn spend_recipe(
    ev: &Evaluator,
    e: u64,
    s: usize,
    seat_checks: &[(u8, String)],
    policy: bool,
    call: &RecipeCall,
    to: SweepTo,
    signing: &Signing,
) -> Result<Vec<String>, Error> {
````

````rust
/// that works for an heir past the deadline, `member … --for-spend --as
/// policy`, in either form (spec §7a L10941-10944).
///
/// `signing`'s seats and every seat step (3) prints are card seats; `map`
/// is the shape's ([`crate::card::CardShape::card_seat_map`]): each path the
/// evaluator gives in the shape's own `@j` is mapped to card seats before it
/// is labelled or printed (J3 Build impact (13)).
#[allow(clippy::too_many_arguments)]
pub fn spend_recipe(
    ev: &Evaluator,
    e: u64,
    s: usize,
    seat_checks: &[(u8, String)],
    policy: bool,
    call: &RecipeCall,
    to: SweepTo,
    signing: &Signing,
    map: &CardSeatMap,
) -> Result<Vec<String>, Error> {
````

#### Edit M11: `crates/mr-codec/src/handout.rs` (replace)

````rust
    for (p, q) in ev.member_key_sets(e, s)? {
        if signing.signers.is_empty() {
            listed.push((true, p, None));
            continue;
        }
        let (signs, text) = path_verdict(ev, s, &p, &q, signing.signers, who)?;
````

````rust
    for (local, lq) in ev.member_key_sets(e, s)? {
        let p = map.path_to_card(&local);
        if signing.signers.is_empty() {
            listed.push((true, p, None));
            continue;
        }
        let q = map.quorum_to_card(&lq);
        let (signs, text) = path_verdict(ev, map, s, &local, &p, &q, signing.signers, who)?;
````
#### Edit M12: `crates/mr-cli/src/member.rs` (replace)

````rust
    let shape_seats = shape.seats();
````

````rust
    let shape_seats = shape.seats();
    // The shape's one mapping from its own `@j` to card seats (J3 Build
    // impact (13)): every key set, path and seat the shape's evaluator gives
    // is mapped by it before it is compared with the seeds' and plates'
    // seats or printed.
    let card_map = shape.card_seat_map();
````

#### Edit M13: `crates/mr-cli/src/member.rs` (replace)

````rust
    info.extend(cost::cost_lines(&costs));
````

````rust
    // Each path named by its card seats, as `create` names it (J3 Build
    // impact (14)).
    let card_costs: Vec<cost::PathCost> = costs
        .iter()
        .map(|c| cost::PathCost {
            path: card_map.path_to_card(&c.path),
            weight_wu: c.weight_wu,
        })
        .collect();
    info.extend(cost::cost_lines(&card_costs));
````

#### Edit M14: `crates/mr-cli/src/member.rs` (replace)

````rust
    for l in handout::single_key_lines_of(ev, e, s, tip, only)? {
````

````rust
    for l in handout::single_key_lines_of(ev, e, s, tip, only, &card_map)? {
````

#### Edit M15: `crates/mr-cli/src/member.rs` (replace)

````rust
            &signers,
            !seeds.is_empty(),
        )?);
````

````rust
            &signers,
            !seeds.is_empty(),
            &card_map,
        )?);
````

#### Edit M16: `crates/mr-cli/src/member.rs` (replace)

````rust
            handout::heir_shape_hot(ev, tip, a.guards.lead(), &seeds, hot_own)?
````

````rust
            handout::heir_shape_hot(ev, tip, a.guards.lead(), &seeds, hot_own, &card_map)?
````

#### Edit M17: `crates/mr-cli/src/member.rs` (replace)

````rust
            &handout::Signing {
                signers: &signers,
                by_seeds: !seeds.is_empty(),
            },
        )? {
````

````rust
            &handout::Signing {
                signers: &signers,
                by_seeds: !seeds.is_empty(),
            },
            &card_map,
        )? {
````

#### Edit M18: `crates/mr-cli/src/address.rs` (replace)

````rust
    for l in handout::single_key_lines(ev, e, s, tip)? {
````

````rust
    for l in handout::single_key_lines(ev, e, s, tip, &shape.card_seat_map())? {
````

#### Edit M19: `crates/mr-codec/tests/jf2_items.rs` (replace)

````rust
            &mr_codec::handout::Signing {
                signers: &std::collections::BTreeSet::new(),
                by_seeds: false,
            },
        )
        .expect("recipe");
````

````rust
            &mr_codec::handout::Signing {
                signers: &std::collections::BTreeSet::new(),
                by_seeds: false,
            },
            &mr_codec::paths::CardSeatMap::new(vec![0, 1, 2]),
        )
        .expect("recipe");
````

#### Edit M20: `crates/mr-codec/tests/jf3_items.rs` (replace)

````rust
            &mr_codec::handout::Signing {
                signers: &std::collections::BTreeSet::new(),
                by_seeds: false,
            },
        )
        .unwrap()
````

````rust
            &mr_codec::handout::Signing {
                signers: &std::collections::BTreeSet::new(),
                by_seeds: false,
            },
            &mr_codec::paths::CardSeatMap::new(vec![0, 1]),
        )
        .unwrap()
````
#### Edit M21: `crates/mr-codec/src/export.rs` (replace)

````rust
/// time; @1 from height 1,312,560 (≈ 2029-05-03)`. Heights are dated from
/// `reference` when given.
pub fn member_unlocks(
    ev: &Evaluator,
    e: u64,
    s: usize,
    reference: Option<Tip>,
) -> Result<String, Error> {
    let mut parts = Vec::new();
    for (p, q) in ev.member_key_sets(e, s)? {
````

````rust
/// time; @1 from height 1,312,560 (≈ 2029-05-03)`. Heights are dated from
/// `reference` when given. Every seat is a card seat: each path and key set
/// the evaluator gives in the shape's own `@j` is mapped by `map`, the
/// shape's [`crate::card::CardShape::card_seat_map`] (J3 Build impact (14);
/// FOLLOWUPS `mr-fold-j3-cross-verb-local-seat-audit`).
pub fn member_unlocks(
    ev: &Evaluator,
    e: u64,
    s: usize,
    reference: Option<Tip>,
    map: &crate::paths::CardSeatMap,
) -> Result<String, Error> {
    let mut parts = Vec::new();
    for (p, q) in map.key_sets_to_card(&ev.member_key_sets(e, s)?) {
````

#### Edit M22: `crates/mr-cli/src/export.rs` (replace)

````rust
                    ex::member_unlocks(ev, e, s, tip)?,
````

````rust
                    ex::member_unlocks(ev, e, s, tip, &shape.card_seat_map())?,
````
#### Edit M23: `crates/mr-cli/src/member.rs` (replace)

````rust
    // Plan D9 (c): the member line ends with the shape's display id.
    let mut member = describe::member_lines(ev, e, s)?;
````

````rust
    // Plan D9 (c): the member line ends with the shape's display id. Every
    // line in card seats (J3 Build impact (14); J3-PLAN-OPEN Q3, B).
    let mut member: Vec<String> = describe::member_lines(ev, e, s)?
        .into_iter()
        .map(|l| shape.in_card_seats(&l))
        .collect();
````

#### Edit M24: `crates/mr-cli/src/member.rs` (replace)

````rust
    info.extend(describe::deadline_lines(ev, e, s, Some(tip)));
````

````rust
    info.extend(
        describe::deadline_lines(ev, e, s, Some(tip))
            .into_iter()
            .map(|l| shape.in_card_seats(&l)),
    );
````

#### Edit M25: `crates/mr-cli/src/member.rs` (replace)

````rust
    if let Some(mut text) = checks.refusal() {
````

````rust
    // The guardrails' texts name the shape's paths by their card seats (J3
    // Build impact (14)), as `create`'s do.
    if let Some(mut text) = checks.refusal().map(|t| shape.in_card_seats(&t)) {
````

#### Edit M26: `crates/mr-cli/src/member.rs` (replace)

````rust
    info.extend(checks.lines.into_iter().filter(|l| {
        let Some(rest) = l.strip_prefix("deadline: ") else {
            return true;
        };
        let key = rest.split(" (").next().unwrap_or(rest);
        let line = format!("slot {s} at epoch {e}: deadline {key} (");
        !said.iter().any(|x| x.starts_with(&line))
    }));
    for w in checks.warnings {
        r.warn(w);
    }
    info.extend(handout::path_opens_lines(ev, e, s, tip)?);
````

````rust
    info.extend(
        checks
            .lines
            .into_iter()
            .filter(|l| {
                let Some(rest) = l.strip_prefix("deadline: ") else {
                    return true;
                };
                let key = rest.split(" (").next().unwrap_or(rest);
                let line = format!("slot {s} at epoch {e}: deadline {key} (");
                !said.iter().any(|x| x.starts_with(&line))
            })
            .map(|l| shape.in_card_seats(&l)),
    );
    for w in checks.warnings {
        r.warn(shape.in_card_seats(&w));
    }
    info.extend(
        handout::path_opens_lines(ev, e, s, tip)?
            .into_iter()
            .map(|l| shape.in_card_seats(&l)),
    );
````

#### Edit M27: `crates/mr-cli/src/member.rs` (replace)

````rust
        info.extend(guard::unlocked_here_lines(ev)?);
````

````rust
        info.extend(
            guard::unlocked_here_lines(ev)?
                .into_iter()
                .map(|l| shape.in_card_seats(&l)),
        );
````

#### Edit M28: `crates/mr-cli/src/address.rs` (replace)

````rust
        for f in &checks.refusals {
            text.push(f.to_string());
````

````rust
        // Each text names the shape's paths by their card seats (J3 Build
        // impact (14)), as `create`'s do.
        for f in &checks.refusals {
            text.push(shape.in_card_seats(&f.to_string()));
````

#### Edit M29: `crates/mr-cli/src/address.rs` (replace)

````rust
                text.extend(handout::migrating_lines(ev, e, s, tip, &call)?);
````

````rust
                text.extend(
                    handout::migrating_lines(ev, e, s, tip, &call)?
                        .into_iter()
                        .map(|l| shape.in_card_seats(&l)),
                );
````

#### Edit M30: `crates/mr-cli/src/address.rs` (replace)

````rust
    r.lines(checks.lines);
    for w in checks.warnings {
        r.warn(w);
    }
    r.lines(handout::path_opens_lines(ev, e, s, tip)?);
````

````rust
    r.lines(checks.lines.iter().map(|l| shape.in_card_seats(l)));
    for w in checks.warnings {
        r.warn(shape.in_card_seats(&w));
    }
    r.lines(
        handout::path_opens_lines(ev, e, s, tip)?
            .iter()
            .map(|l| shape.in_card_seats(l)),
    );
````

#### Edit M31: `crates/mr-cli/src/address.rs` (replace)

````rust
        r.lines(guard::unlocked_here_lines(ev)?);
````

````rust
        r.lines(
            guard::unlocked_here_lines(ev)?
                .iter()
                .map(|l| shape.in_card_seats(l)),
        );
````

#### Edit M32: `crates/mr-cli/src/current.rs` (replace)

````rust
                r.lines(ans.lines);
                for w in ans.warnings {
                    r.warn(w);
                }
````

````rust
                // The paths named by their card seats (J3 Build impact (14)).
                r.lines(ans.lines.iter().map(|l| shape.in_card_seats(l)));
                for w in ans.warnings {
                    r.warn(shape.in_card_seats(&w));
                }
````

#### Edit M33: `crates/mr-cli/src/current.rs` (replace)

````rust
                    r.lines(mr_codec::handout::migrating_lines(
                        ev, ans.epoch, s, tip, &call,
                    )?);
````

````rust
                    r.lines(
                        mr_codec::handout::migrating_lines(ev, ans.epoch, s, tip, &call)?
                            .iter()
                            .map(|l| shape.in_card_seats(l)),
                    );
````

#### Edit M34: `crates/mr-cli/src/decode.rs` (replace)

````rust
            describe::slot_lines(ev, s, marks)
                .into_iter()
                .map(|l| format!("  {l}")),
````

````rust
            describe::slot_lines(ev, s, marks)
                .into_iter()
                .map(|l| format!("  {}", shape.in_card_seats(&l))),
````

#### Edit M35: `crates/mr-cli/src/decode.rs` (replace)

````rust
            describe::deadline_lines(ev, 0, s, reference)
                .into_iter()
                .map(|l| format!("  {l}")),
````

````rust
            describe::deadline_lines(ev, 0, s, reference)
                .into_iter()
                .map(|l| format!("  {}", shape.in_card_seats(&l))),
````

#### Edit M36: `crates/mr-cli/src/decode.rs` (replace)

````rust
    if card.shape_count() > 1 {
        // The card's seats, over every shape (spec §3 *Shapes*: one seat
        // list).
````

````rust
    // An addendum's shape 0 writes its mapping (§5d): its TLVs are keyed by
    // its own `@j`, so its seats are read in card seats too (J3 Build impact
    // (14)).
    let mapped = card.shape_count() > 1 || card.header.shape0_mapping.is_some();
    if mapped {
        // The card's seats, over every shape (spec §3 *Shapes*: one seat
        // list).
````

#### Edit M37: `crates/mr-cli/src/decode.rs` (replace)

````rust
    if let Some(paths) = (card.shape_count() == 1)
````

````rust
    if let Some(paths) = (!mapped)
````
#### Edit M38: `crates/mr-cli/src/create.rs` (replace)

````rust
/// (b); fold I final review, WA-I1), so a seat only a later shape uses is on
/// a path.
fn role_table(
    nb: &Numbering,
    ev: &Evaluator,
    more: &[(usize, &Evaluator, &[u8])],
````

````rust
/// (b); fold I final review, WA-I1), so a seat only a later shape uses is on
/// a path. `shape0` is the card seat of each of shape 0's own `@j` (its
/// `@0 … @(n₀−1)`, or, on an addendum, its written mapping: J3 Build impact
/// (14)).
#[allow(clippy::too_many_arguments)]
fn role_table(
    nb: &Numbering,
    ev: &Evaluator,
    shape0: &[u8],
    more: &[(usize, &Evaluator, &[u8])],
````

#### Edit M39: `crates/mr-cli/src/create.rs` (replace)

````rust
    shapes_paths.push((0usize, None, ev.member_key_sets(0, 0)?));
````

````rust
    shapes_paths.push((0usize, Some(shape0), ev.member_key_sets(0, 0)?));
````

#### Edit M40: `crates/mr-cli/src/create.rs` (replace)

````rust
    let role_lines = role_table(
        &nb,
        &ev,
        &more_views,
````

````rust
    let role_lines = role_table(
        &nb,
        &ev,
        &shape0_seats,
        &more_views,
````

#### Edit M41: `crates/mr-cli/src/create.rs` (replace)

````rust
    let pol = policy::guards(
        &ev,
        &ctx,
        horizon_years,
        a.consents(),
        marks,
        &nb,
        network,
        printed(0),
    )
    .map_err(at_line)?;
````

````rust
    // Shape 0's lines name card seats too: its own `@j` are the card seats,
    // but on an addendum, whose shape 0 writes its mapping (J3 Build impact
    // (14)).
    let mut pol = policy::guards(
        &ev,
        &ctx,
        horizon_years,
        a.consents(),
        marks,
        &nb,
        network,
        printed(0),
    )
    .map_err(at_line)
    .map_err(|f| Failure {
        message: mr_codec::card::in_card_seats(&f.message, &shape0_seats),
        ..f
    })?;
    for l in pol.lines.iter_mut().chain(pol.warnings.iter_mut()) {
        *l = mr_codec::card::in_card_seats(l, &shape0_seats);
    }
````

#### Edit M42: `crates/mr-cli/src/create.rs` (replace)

````rust
    let cost = policy::cost_lines(&ev, first, a.min_deposit, &nb, up.is_none())?;
````

````rust
    let cost: Vec<String> = policy::cost_lines(&ev, first, a.min_deposit, &nb, up.is_none())?
        .into_iter()
        .map(|l| mr_codec::card::in_card_seats(&l, &shape0_seats))
        .collect();
````

#### Edit M43: `crates/mr-cli/src/create.rs` (replace)

````rust
    r.lines(policy::table_lines(&ev, pol.marks.as_deref(), &source));
    r.lines(policy::echo_rows(&ev));
````

````rust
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
````

#### Step 2's run

```sh
python3 scripts/plan-edits.py design/PLAN_build_fold-j3.md --step M
```

Expected: `plan-edits: applied 42 edit(s) of step M to 10 file(s)`. Then run:

```sh
cargo build --locked --all-targets > target/gate/M-build.log 2>&1; echo "build exit $?"
cargo fmt --check; echo "fmt exit $?"
cargo clippy --locked --all-targets -- -D warnings > target/gate/M-clippy.log 2>&1; echo "clippy exit $?"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features > target/gate/M-rustdoc.log 2>&1; echo "rustdoc exit $?"
cargo test --locked --doc > target/gate/M-doctest.log 2>&1; echo "doctest exit $?"
cargo nextest run --locked --no-fail-fast > target/gate/M.log 2>&1; echo "nextest exit $?"
grep -E '^ +Summary' target/gate/M.log
python3 scripts/trace-quote-check.py; echo "trace-quote exit $?"
<the plan's step checker> M target/gate/M.log
```

Expected: `build exit 0`, `fmt exit 0`, `clippy exit 0`, `rustdoc exit 0`,
`doctest exit 0`, `nextest exit 100` (rows homed after M fail),
`trace-quote exit 0`, and the checker's last line `step-ok`. Measured by
this section's author on `2abac883` + section M's RED (R100-R106) + M1-M42
(no other section's rows): `Summary [  83.551s] 4026 tests run: 4026
passed, 35 skipped` (`nextest exit 0`), quote check `0 new, 194
allowlisted; 0 stale`, `sec-check.py M` → `step-ok`; rustdoc exit 101 on
the skeleton's own `crates/mr-codec/src/lost_text.rs` line 4 ("`// ---- step
<X>: … ----`" read as an HTML tag, *Stop questions*), exit 0 with that line
fixed. The lead fills the counts of the assembled plan. Any `step-FAIL`:
fix this step's code; a failure this step's text does not explain: stop
and ask. Then:

```sh
git add -A crates
git status --short | grep -vE '^(A|M|D)  crates/'; echo "unexpected: $?"
git commit -m "GREEN M: fold J slice J3, member --for-spend and every other verb in card seats" -m "Plan design/PLAN_build_fold-j3.md step 2. $(grep -E '^ +Summary' target/gate/M.log | sed 's/^ *//')"
```

Expected: `unexpected: 1`; one commit (add the attribution lines of your
system reminder with `-m`).

#### Stop questions

- An M block's FIND does not apply: an earlier block changed that place;
  stop and ask (never edit a FIND). M is the first GREEN step, so only the
  RED commit precedes it.
- `CardShape::card_seat_map`, `CardSeatMap::to_card`, `set_to_local`,
  `path_to_card`, `quorum_to_card` or `key_sets_to_card` is not as step 1 D
  gives it (a compile error naming one): stop and ask.
- A row homed at M fails with a text other than its literal, or
  `fj1_first_card_outputs_gain_only_j1_lines` fails naming a run other than
  `j3/decode` or `j3/export`: stop and ask (never edit a literal).
- Another existing test fails: this step changed a golden the plan did not
  name; stop and ask.

#### Decisions

- **Decided (D-M1): the comparing readers take the shape's map as a
  parameter.** `single_key_lines`, `single_key_lines_of`, `spend_path_lines`,
  `heir_run`, `heir_shape`, `heir_shape_hot`, `spend_recipe` and
  `export::member_unlocks` gain `map: &CardSeatMap` last; the evaluator is
  asked in its own seats and every comparison and printed seat is a card
  seat. Consequence: every caller states its mapping; the two codec tests
  that call `spend_recipe` pass an identity map (M19, M20), and nothing they
  check changes.
- **Decided (D-M2): finished lines are mapped at the verb by
  `CardShape::in_card_seats`.** The describe, guardrail, far-lock,
  unlocked-here, migrating and `current` printers keep their signatures;
  `member`, `address`, `decode` and `current` map each line they print, as
  `decode` maps its unit lines and `create` a later shape's lines. The text
  map and `card_seat_map()` are one mapping (`CardShape::seats`).
  Consequence: `create`, which maps these printers' lines after the fact,
  is not changed for k ≥ 1 and never maps twice; a line whose every `@j`
  comes from the shape's evaluator is the only kind mapped (each printer
  was read: none names a card seat of its own).
- **Decided (D-M3): `create` maps an addendum's shape 0 as it maps a later
  shape** (`in_card_seats(…, &shape0_seats)` for `policy::guards`' lines,
  warnings and failure message and for the cost lines; `role_table`'s shape
  0 with `Some(&shape0_seats)`). Consequence: identity on a base card
  (measured: no other existing test changes).
- **Decided (D-M4): `create`'s k ≥ 1 lines stay on their own mapping**
  (`in_card_seats(…, &x.mapping)`, `role_table`'s `map`): `x.mapping` is
  the shape's `seats()`, so moving them onto `card_seat_map()` changes
  nothing printed; they are not moved.
- **Decided (D-M5): `decode` reads an addendum's seats through
  `card.card_seats()`** (its K ≥ 2 branch), since an addendum's shape 0
  TLVs are keyed by its own `@j`. Consequence: on J1's A the origin-path
  line lists `@0` to `@3` (the chain's card seats) where it listed `@0`,
  `@1`; on a base one-shape card nothing changes.
- **Decided (D-M6): `checks.lines` is mapped too**, in `member` and
  `address`, though no measured passing verdict names a seat (the open,
  clamped, reorder and lock-up verdicts name seats when they refuse or
  warn). Consequence: consistent with `create`, which maps its `p.lines`;
  no row pins it (*Not covered*).
- **Decided (D-M7): the J1 guard row is re-pinned line by line**: R102-R104
  add `J3_CARD_SEAT_LINES` (the `j3/decode` stdout, kept as text) and
  `J3_CARD_SEAT_HASHED_LINES` (the `j3/export` stdout, kept as a hash: each
  head line put back to its base line before the hash), each pair the base
  line and the head line, so the re-pin shows only those four lines.
- **Decided (D-M8): no toolkit manual change.** No flag and no wording
  changes; only seat numbers on renumbered shapes, which the chapter's
  texts already give in card seats ("seat @0 of the card").
- **Decided (D-M9): fixtures SK, RVR and OL** (M-planowned's TRACE bullet),
  built on RV's command (`fj3_common`'s `three_seats`), are the smallest
  that reach each wrong reader; J1's A is the addendum (its shape 0 maps
  `@1` to card seat @3).

#### Candidate J3-PLAN-OPEN questions (decided)

- **M-Q1, decided** (J3-PLAN-OPEN Q3, option B; §3.2): `member`'s
  `script:` line in card seats, as every other member line (plan-owned
  erratum, Build impact (13) and (14)). Consequence here: M23 maps every
  line of `describe::member_lines` with `in_card_seats`; RVR(off keep)
  slot 1 prints "shape 1: script: wsh(and_v(v:pkh(@1),after(1051560)))"
  (measured), leg 1 of `fj3_member_renumbered_member_lines`; shape 0 is
  unchanged (its mapping is the identity).
- **M-Q2, decided** (J3-PLAN-OPEN Q4, option A): unchanged (the label
  says "stored numbering", which is what it prints). No row.
- **M-Q3, decided** (J3-PLAN-OPEN Q5, option A): deferred,
  `deferred-minor` `mr-fold-j3-audit-unreached-readers` (the first reader
  is unreachable while AT15 and chain-wide check 4 hold; the second fails
  closed). No code, no row.

#### Deferred minors

- `mr-fold-j3-spec-r4-deferred-minors` M-1 (procedure 2 step 2's "`mr member
  … --for-spend` also prints "key @I alone spends""): the half it inherits
  from r4 I-2 is closed by this step (the line now names the card seat;
  `fj3_member_renumbered_shape_paths`' C leg "warning: key @1 alone spends
  now" and `fj3_member_renumbered_single_key_line`). The text is not
  changed by this step, so it is not re-graded: it stays Minor (descriptive,
  its `…` elides the command; typed as written it exits 2 naming the
  missing flags).
- `mr-fold-j3-spec-r3-deferred-minors` M-6 (the same sentence gives no
  command form): unchanged text, stays Minor.

#### New wordings

None: every printed text is unchanged but for its seat numbers.

#### Not covered

- `path_verdict`'s tree branch (`Quorum::Groups`/`Over`, past
  `MAX_KEY_SETS` = 4096 key sets): `min_signers_within(s, local,
  &map.set_to_local(signers))` is not reached by any fixture.
- `heir_shape_hot`'s set-aside test on a renumbered shape with a hot seat
  (the hot child's own words given): no J3 fixture has one.
- `checks.lines`' map in `member` and `address` (D-M6): its mutation
  survives (no passing verdict names a seat on any measured run).
- `create`'s shape-0 warnings and failure-message map (M41) beyond the
  lines leg; `--for-spend`'s "skips the X guardrail" warnings (they are
  `checks.warnings`, mapped by the same statement leg 6 pins).
- The two unreached readers (M-Q3); CI's macOS job; the regtest rows
  (`scripts/regtest-spend/run.sh`; not run: no Core binary here; they pin
  identity shapes only).

#### Machine checks (run by this section's author)

On `/scratch/code/shibboleth/mr-j3-sec-M` (detached, from `2abac883`;
toolchain 1.85.0, clippy 0.1.85; `MR_REQUIRE_TOOLS=1`, `CARGO_BUILD_JOBS=4`):

- Base: `cargo nextest run --locked --no-fail-fast` → `4012 tests run: 4012
  passed, 35 skipped`.
- `python3 scripts/plan-edits.py <M-red.md> --step R --check` on the
  skeleton → `all 7 edit(s) of step R apply`; then M1-M42 → `applied 42
  edit(s) of step M to 10 file(s)`; the applied tree equals the tree
  `cargo fmt` formatted (`diff` of the two `git diff`s: identical but for
  the diff's path prefixes); `cargo fmt --check` exit 0.
- RED (skeleton + R100-R106): `4026 tests run: 4011 passed, 15 failed, 35
  skipped`: the 14 rows and `fj1_first_card_outputs_gain_only_j1_lines`,
  each on its first literal.
- GREEN (+ M1-M42): build 0, fmt 0, clippy 0, doctest 0; `Summary [
  83.551s] 4026 tests run: 4026 passed, 35 skipped`; quote check `4064 rows
  … 0 new, 194 allowlisted; 0 stale … 0 unparsed`; `sec-check.py M
  target/gate/M.log M` → "rows homed at or before M that fail: none",
  "other failing tests: none", "section M: 1 rows in the table, 1 ran",
  `step-ok`; rustdoc 101 on `lost_text.rs:4` (the skeleton), 0 with that
  line changed.
- Before R102-R104 the only existing test the fix changes:
  `fj1_first_card_outputs_gain_only_j1_lines` (`4018 tests run: 4017 passed,
  1 failed`), its `j3/decode` and `j3/export` runs (the four lines R102 and
  R104 name, from a dump of both runs at `2abac883` and at GREEN).
- Mutations (`mutate.py`, `mutate2.py` in the author's scratchpad; each one
  line reverted, the 14 rows and the guard row run): 32 run, 31 killed, as
  *Rows homed here* gives them; the survivor is `checks.lines`' map (D-M6).
- M-planowned's `part_m()` applied to the worktree's design files: quote
  check `4077 rows … 0 new … 0 stale … 0 unparsed` (13 rows more), and the
  suite unchanged (`4026 passed`).
