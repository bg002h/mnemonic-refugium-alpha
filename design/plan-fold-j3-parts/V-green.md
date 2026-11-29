### Step 4: GREEN V, the verb `mr lost-or-stolen`, its checks and the triage frame (letter V)

#### Items

- Build impact **(1)** (FOLLOWUPS `mr-fold-j3-build`, line (1)): the verb
  `mr lost-or-stolen` (`crates/mr-cli/src/lost_or_stolen.rs`, new), its
  place in `main.rs`'s verb list (between `child` and `help`: right after
  `child`, decision V-D1) with the about line "Say what to do when a plate,
  signer, card or root plate is lost, stolen or destroyed, from the cards
  alone", its argument parser as §5f *Invocation* (the positional values
  split by `mr1`, never clap-`required`; `--card` one card per flag, J1's
  `common::ChainArgs`; `--destroyed` one ITEM per flag, appended;
  `--held` `num_args(1..)`, appended across repeats, never `required`;
  `--root-letters` through J2's `chain_text::parse_root_letters`, value
  name `L,…` as `create`'s; `--height` and `--time` required; the global
  `--network`; no `--accept-tip`). Rows `fj3_flag_*`. This step's GREEN
  commit closes line (1).
- Build impact **(2)** (line (2)): *What `mr lost-or-stolen` checks, in
  order*, steps 1 to 7, every refusal text and exit code (AT33, AT34,
  AT35, AT79, AT86, AT87, the item, value, seat and both-forms refusals;
  the `--held` value and `none` refusals first in step 2, J3-OPEN Q5; the
  addendum refusal first in step 7, J3-OPEN Q6), the retired-card warning
  after step 6's warnings and before step 7 (review r2 I-1) with its `hot`
  line (review r3 I-1). Rows `fj3_refuse_*`, `fj3_held_*`,
  `fj3_chain_warnings`, `fj3_addendum_needs_base` (home S) and
  `fj3_retired_hot_warning` (home S). Line (2) closes with its last row,
  `fj3_addendum_needs_base` (home S: AT41, AT45, AT47 and AT40 print
  there): this step makes every row of line (2) homed V pass, and the
  refusal legs of the two S-homed rows.
- Build impact **(4)**, its first three items: the tip line, AT36 and
  AT37 (§5f *The triage, in this order*, items 1 to 3). Rows
  `fj3_flag_tip_line_no_check`, `fj3_out_at36`, `fj3_out_at37`. Line (4)
  closes with step G (its last rows).
- **The triage frame** (the contract wave 2 builds on): `Run`, `Out`,
  `triage::lines` calling every later item in §5f's order, and the stubs
  of steps O, G, S and H (`verdict.rs`, `gone.rs`, `succ.rs`, `sweep.rs`).
- Deferred minors decided here (each under *Deferred minors*): r1 M-3,
  M-4, M-7, M-13, N-3, N-4; r2 M-5 (its V parts), M-7; r3 M-4, M-5 (its
  `--held` warning half). Left Minor: r1 M-1.

#### What exists (at `2abac883`; resolved by grep)

- `crates/mr-cli/src/main.rs`: `mod keys;` :16; the `Command` enum's
  `Child(child::ChildArgs),` :137 (then `Procedure` :139, then clap's own
  `help`); `run`'s `Command::Child(a) => child::run(&a, cli.network, r),`
  :169; `card_prefix` :232 (`lost-or-stolen` is not listed, so
  `card_out_of_variadics` hoists nothing for it; `--held` is not in
  `VARIADIC` :244 either); `mr --help` strips the doc line's period.
- `crates/mr-cli/src/common.rs`: `Failure::usage` :40; `ChainArgs` :461
  (`--card`, one value per flag, `CardString { mr1_only: true }`);
  `read_chain_cards` :486 (step 3: "card <n>: " before a `--card`
  card's refusal); `chain_checks` :555 with `ChainUse::Warn` (the
  not-linked refusal, exit 1; AT7, AT74 and the chain-wide checks as
  `r.warn`); `card_value_strings` :581; `parse_height` :628,
  `parse_time` :633; `Report::warn` :857 (adds "warning: ", once per
  text), `Report::write` :945 (notes, warnings, then stdout).
- `crates/mr-cli/src/member.rs`: `member --for-spend` takes the tip with
  no check and prints only `mr_codec::tip::tip_line` :150, and reads the
  chain with `ChainUse::Warn` :99; `crates/mr-cli/src/decode.rs` reads it
  so :18 and then prints the positional card's own warnings :21.
  `crates/mr-cli/src/handout.rs` `TipArgs` :15 carries `--accept-tip`, so
  this verb does not flatten it.
- `crates/mr-codec/src/tip.rs` `tip_line` :92. `crates/mr-codec/src/chain.rs`:
  `Chain::read` :221, `read_all` :231, `is_retired` :415, `live_base_of`
  :420, `room` :446, `hot_seat` :485, the not-linked rule
  `not_linked_error` :719 (the first card given linked to no other),
  `layout` :812 (the live chain: the positional card, or its first live
  base, as the room signal reads it). `chain_text::parse_root_letters`
  :2112. `seeds::and_list` :1378. `header::letter_char` :1768,
  `CardLink` :459, `Child` :338.
- `crates/mr-codec/src/lost.rs` (the lead's): `Item::parse` :89 (`<i>` by
  `seat_number` :58, decision D7), `Held` :146, `Input` :155, `Analysis`
  :175 and `analyse` :178 (step L's).
- `crates/mr-codec/src/lost_text.rs`: the module doc alone (step V
  appends the first section).
- `crates/mr-cli/tests/m12_fold_e45.rs`: `m12_fold_usage_error_closed_list`
  :120, its list's `keys.rs` "given twice" entry :240.
  `crates/mr-cli/tests/flag_coverage.rs` `VERBS` :21 lists the §7
  synopsis verbs of `tests/synopses.txt`, which has no `lost-or-stolen`
  line: no change.
- Measured at `2abac883` + this step: `mr lost-or-stolen` with N and
  `--card X` names N, the first card given linked to no other (§5d *Not
  linked*), not X: TRACE row `fj3_refuse_not_linked` is fixed by E300.

#### What to build

Eleven edit blocks over nine files; six of them new (created by the run
block's `mkdir -p` and `touch` before the edits). Every printed text is a
`lost_text` item (V1); the CLI only chooses which prints, with what.

**V1. `crates/mr-codec/src/lost_text.rs`, section "step V".** One pure
function or constant per text, each with a `///` line naming its §5f
paragraph, no "mr: " or "warning: " in front: `held_value`,
`HELD_NONE_ALONE`, `NO_CARD`, `not_an_item`, `at35_seat`, `at35_letter`,
`both_forms`, `NO_ITEM` (step 2); `at33_cold_seat`, `at33_hot_seat`,
`at33` (step 4); `AT34` (step 5); `retired_seat`, `retired_hot` (the
retired-card warnings); `addendum_alone`, `no_such_seat`, `AT79`,
`hot_seat_item`, `at86_no_seat`, `at86_cold_seat`, `at86_hot_child`,
`at87` (step 7); `AT36`, `at37`, `AT37_NONE` (triage items 2 and 3).
Each text is §5f's, word for word; `<i>` and `<L>` inside a remedy
(`` `@<i>` ``, `` `signer@<i>` ``) are printed as written, never filled.

**V2. `crates/mr-cli/src/lost_or_stolen.rs` (new).** In this order:
- `LostOrStolenArgs` (clap `Args`): `values: Vec<String>` (positional,
  value name `mr1 strings and ITEMs`, not `required`); `chain:
  common::ChainArgs` (flattened: `--card <mr1>`, one card per flag);
  `destroyed: Vec<String>` (`--destroyed <ITEM>`, `ArgAction::Append`,
  `num_args = 1`); `root_letters: Option<BTreeSet<u8>>` (`--root-letters
  <L,…>`, `value_parser = chain_text::parse_root_letters`); `sibling:
  Vec<String>` (`--sibling <mr1>`, `value_parser = common::CardString {
  mr1_only: true, md1: false }`; J3-PLAN-OPEN Q7); `held:
  Vec<String>` (`--held <seats>...`, `num_args = 1..`, `Append`); `height:
  u32`, `time: u32` (`--height <H>`, `--time <T>`, `common::parse_height`
  and `parse_time`, required by type). No `--accept-tip`.
- `pub(crate) struct Run` and `Run::input`, `pub(crate) struct Out` and
  `Out::push`, exactly as *The interface* below.
- Step 2, `step2(a) -> Result<Values, String>` (`Err` the refusal's
  text), in §5f's order: (a) the first `--held` value, in the order given
  over every flag, that is neither `none` nor a list of `@<i>` →
  `held_value(<value>)`, a value whose first three characters are `mr1`
  (either case) shown as `mr1…`; a list is the value split at every `,`,
  each part `@` and a number `Item::parse` reads as `Item::Seed(Seat)`
  (so `@B`, `0,2`, `@0,` (an empty part), `@0, @2` (a space) and `NONE`
  are no list, decision V-D3); (b) `none` with any other `--held` value
  → `HELD_NONE_ALONE`; (c) no positional value whose first three
  characters are `mr1`, either case → `NO_CARD`; (d) the first value that
  `Item::parse` refuses, the positional non-`mr1` values in the order
  given first, then the `--destroyed` values in the order given (decision
  V-D4) → `not_an_item(<value as typed>)`; (e) the first `--destroyed`
  `@<i>` → `at35_seat`, or `@<L>` → `at35_letter`; (f) each list made
  once (`once`: an item given twice in one form counts once), the first
  plain item that is also a `--destroyed` item → `both_forms(<item>)`,
  the item printed as `Item::text` (a capital letter); (g) no item at all
  → `NO_ITEM`. `Values` keeps the `mr1` strings in the order given, the
  two item lists and `held` (`None` when no `--held` was given,
  `Held::None` for `none`, else `Held::Seats`, the union of every list).
- Steps 4 to 7 helpers: `hot_entry(card)` (the first child entry of the
  bundle list: parent letter and `Child`); `hot_card(cards, base)` (the
  positional card, or, for an addendum, its own base card
  (`lost::own_base_of`), else `base`, its live base card, when given;
  J3 plan review r1 L I-1); `positional_hot` (`@<h>` by `chain::hot_seat` of that card, the
  parent and the child); `letter` (`header::letter_char`); `seat_list`
  (the positional card's seats `@0 … @<m−1>`, `and_list`); `at33(cards)`
  (each seat as `at33_cold_seat`, the hot seat as `at33_hot_seat`; for an
  addendum the hot seat is read from `Chain::read_all(cards)`'s
  `live_base_of(0)`, since step 6 has not run yet, decision V-D6);
  `child_text` ("<P>/<len>/<j>", len 12 or 24); `live_letter(cards,
  chain, live, i)` (seat i's letter on the live base card `live`, else on
  the first live addendum given whose live base is `live` that has seat
  i).
- `retired_warnings(cards, chain, v, held, r)`: only when card 0 is
  retired and has a live base (`live_base_of(0)`); for each plain item,
  then each `--destroyed` item (each once): a seat ITEM `@<i>`,
  `ms1@<i>`, `signer@<i>` whose letter on card 0 and on the live chain
  both exist and differ → `retired_seat(<d>, <item>, i, …, <d′>)`; no
  line when card 0 has no seat i (step 7 refuses it, decision V-D7) or
  the live chain has none (a dropped seat); `hot`, when card 0's hot
  entry ([`positional_hot`]) and the live base card's both exist and
  differ in parent, length or index → `retired_hot`; then each `--held`
  seat ascending, `<item>` `--held @<i>`, as a seat ITEM. Each through
  `r.warn` ("warning: " in front, after every chain warning).
- `step7(cards, chain, v, held, root_letters) -> Option<String>`, in
  this order (decision V-D5: item-major): (1) when card 0 is an addendum
  and `chain.live_base_of(0)` is `None`: the first item, plain then
  `--destroyed`, that is not `mk1@<i>`, `card`, `journal` or a seat ITEM
  of a new seat (`m − n_new … m − 1`, `m` = `seat_letters.len()`) →
  `addendum_alone(<item>, <d>, <parent set id, 16 hex>)`; (2) each item,
  plain then `--destroyed`, each in the order given: `hot` with no hot
  seat → `AT79`; a seat ITEM `@<i>` past the card's seats →
  `no_such_seat(<item>, …)`, naming `@<h>` → `hot_seat_item`; a letter
  ITEM: a cold seat's letter (the lowest such seat) → `at86_cold_seat`,
  the hot child's letter → `at86_hot_child`, the hot parent's letter
  (filling no seat) passes, any other → `at86_no_seat`; `mk1@<i>` past
  the card's seats → `no_such_seat(<item>, …)` (J3-PLAN-OPEN Q2, B; at
  the hot seat it passes, decision V-D8); `root`, `card`, `journal` pass;
  (3) the lowest `--held` seat past the card's seats →
  `no_such_seat("@<i>", …)` (decision V-D9); (4) the lowest
  `--root-letters` letter that no seat of any card given has (every
  card's `seat_letters`, the hot seat's child letter included) →
  `at87(<L>, <every such letter, ascending, and_list>)`.
- `usage(text)`: the verb's one `Failure::usage` site (steps 2, 4, 5).
- `pub fn run(a, network, r) -> Result<u8, Failure>`: step 2 (`usage`);
  step 3 `common::read_chain_cards(&values.strings, &a.chain.card,
  network)?`, then each `--sibling` value by `common::read_card` over
  `common::card_value_strings`, its failure prefixed "sibling <k>: "
  (J3-PLAN-OPEN Q7); step 4 `held` absent → `usage(at33(&cards))`; step 5
  `root` named (plain or `--destroyed`) without `--root-letters` →
  `usage(AT34)`; step 6 `common::chain_checks(&cards, ChainUse::Warn,
  r)?`, then card 0's own warnings (`r.warn`, as `decode`), then
  `retired_warnings`; step 7 → `Failure::fail`; then `at7` (the first
  `ChainError::TwoSuccessors`' text), `check3` (any
  `ChainError::NewSeatsStart`), `strings` (card 0's as given, then each
  `--card` value through `common::card_value_strings`), the tip,
  `mr_codec::lost::analyse` over an `Input` of the same values, `Run`,
  and each of `triage::lines(&run)` through `r.line`; `Ok(SUCCESS)`.
  Nothing reaches stdout before step 8.

**V3. `lost_or_stolen/triage.rs` (new).** `lines(run)`: an `Out`, then
the tip line (`tip::tip_line(run.tip)`), `at36` (when
`run.chain.room() > 0`), `at37` (`Held::None` → `AT37_NONE`; else the
seats ascending as `@<i>`, `and_list`), then, in this order,
`verdict::verdict`, `gone::at43`, `gone::at44`, `verdict::at40`,
`verdict::sweep_order`, `verdict::at41_at42`, `verdict::at45_at46`,
`gone::at46`, `succ::at47`, `sweep::at48`, `verdict::at49`,
`gone::at50`, `verdict::at51`; returns `out.lines`.

**V4 to V7. The stubs (new files):** `verdict.rs` (`verdict`, `at40`,
`sweep_order`, `at41_at42`, `at45_at46`, `at49`, `at51`), `gone.rs`
(`at43`, `at44`, `at46`, `at50`), `succ.rs` (`at47`), `sweep.rs`
(`at48`, and `older_epoch(run, out, card, shape)` under
`#[allow(dead_code)]` until step G calls it). Each `pub(crate) fn …(run:
&Run, out: &mut Out)` with a `///` line naming its step and spec items
and the body `let _ = (run, out);` (`older_epoch`: `let _ = (run, out,
card, shape);`), nothing else.

**V8 to V10. `main.rs`:** `mod lost_or_stolen;` after `mod keys;`; the
variant `LostOrStolen(lost_or_stolen::LostOrStolenArgs)` with its doc
line (the about line) right after `Child(child::ChildArgs),`; its arm
`Command::LostOrStolen(a) => lost_or_stolen::run(&a, cli.network, r),`
right after `Command::Child`'s. `card_prefix` and `VARIADIC` are not
touched (`fj3_held_takes_item` pins that `mr1` strings after `--held`
stay `--held`'s values).

**V11. `m12_fold_usage_error_closed_list`:** the entry
`("lost_or_stolen.rs", "mr1")` after `keys.rs`' "given twice" entry (the
list is sorted by file; the site's first literal after it is `is_mr1`'s
"mr1").

Edge cases decided here (each a *Decision* below): a positional value is
a card string exactly when its first three characters are `mr1`, either
case (`MR1_CARD` too: step 3 names it as a placeholder); `--held`'s
grammar (V-D3); which bad value step 2 names (V-D4); step 7's item-major
order (V-D5); AT33 on an addendum (V-D6); a seat card 0 lacks gets no
warning (V-D7); `mk1@<i>` is no seat ITEM (V-D8); a `--held` seat's
<item> (V-D9); card 0's own card warnings print after the chain's
(V-D10). Steps 1 to 7 print nothing on stdout.

#### The interface (for steps O, G, S, H, K and P)

- `lost_or_stolen::Run` (`pub(crate)`, fields `pub(crate)`): `cards:
  Vec<mr_codec::card::Card>` (card 0 positional, then each `--card`),
  `strings: Vec<Vec<String>>`, `chain: mr_codec::chain::Chain`, `plain:
  Vec<mr_codec::lost::Item>`, `destroyed: Vec<mr_codec::lost::Item>`
  (each in the order given, each once), `held: mr_codec::lost::Held`
  (never empty `Seats`), `root_letters: Option<BTreeSet<u8>>`,
  `siblings: Vec<mr_codec::card::Card>` (each `--sibling` card, read
  only by step S's letters; J3-PLAN-OPEN Q7), `tip:
  mr_codec::eval::Tip`, `network: mr_codec::Network`, `at7:
  Option<String>`, `check3: bool`, `analysis:
  mr_codec::lost::Analysis` (computed once, after step 7); `fn input(&self)
  -> mr_codec::lost::Input<'_>`. `Run` and its `impl` carry
  `#[allow(dead_code)]` (this step reads only `chain`, `held`, `tip`);
  a later step may drop the attribute once every field is read.
- `lost_or_stolen::Out` (`#[derive(Default)]`, `#[allow(dead_code)]`):
  `lines`, `older_epoch_printed`, `member_command_printed`,
  `e_and_s_printed`; `push(line)`.
- Private helpers of `lost_or_stolen.rs` a submodule may call as
  `super::…`: `hot_entry`, `positional_hot`, `hot_card`, `live_letter`,
  `letter`, `child_text`, `seat_list`.
- Every step-7 refusal has run before the triage: in `triage::lines` and
  every stub, every seat ITEM names a seat of card 0 other than `@<h>`,
  every letter ITEM names the hot parent that fills no seat, `hot` has a
  hot seat, and every `--held` seat is a seat of card 0.
- No later step changes `run`, `step2`, `step7` or `retired_warnings`
  without a stop question: their texts and orders are pinned by this
  step's rows.

#### Rows homed here

Each mutation is one change of this step's code; "ran" means this
section's author ran it on the assembled V (`mutate.py`, *Machine
checks*) and the rows named failed (every row homed later fails anyway
and is not counted).

| Row | What makes it pass | The one-line mutation it kills |
|---|---|---|
| `fj3_flag_verb_listed` | V9 (variant after `Child`, its doc line), clap's help | the variant after `Procedure` (ran, M1) |
| `fj3_flag_height_time_required` | V2 `height: u32` (required by type) | `default_value = "0"` on `--height` (ran, M3) |
| `fj3_flag_time_required` (new) | V2 `time: u32` | `default_value = "0"` on `--time` (ran, M3b) |
| `fj3_flag_no_accept_tip` | V2: no `TipArgs`, no `--accept-tip` | flattening `handout::TipArgs` in place of `height`/`time` (not run: a two-field change; clap would then accept the flag) |
| `fj3_flag_tip_line_no_check` | V3 `tip_line`; V2 runs no `check_tip` | `tip::check_tip(…, TipMode::Refuse)?` before the triage (ran, M4) |
| `fj3_flag_root_letters_values` | V2 `value_parser = parse_root_letters` | `--root-letters` as a bare `Option<String>` (not run: a type change; B,Q would pass the parser) |
| `fj3_flag_held_destroyed_need_value` (new) | V2 `num_args = 1..` / `num_args = 1` | `--held` with `num_args = 0..` (ran, M34) |
| `fj3_flag_card_one_value` (new) | V2 flattens `common::ChainArgs` | `ChainUse::Refuse` (ran, M17, kills its exit-0 leg); a `--card` with `num_args = 1..` (not run: `ChainArgs` is shared) |
| `fj3_flag_sibling_values` (new, J3-PLAN-OPEN Q7) | V2's `--sibling` arg and its step-3 read | `--sibling` without its `value_parser` (`foo` exits 1, not 2); the "sibling <k>: " prefix dropped (both ran in the answers' fold: only this row fails); `--sibling` taking an md1 card (its md1 leg, J3 plan review r1 `front` I-1; ran in the r1 fold) |
| `fj3_refuse_no_card` | V2 step 2 (c), V1 `NO_CARD` | the no-card test `if false` (ran, M6) |
| `fj3_refuse_bad_item` | step 2 (d), `not_an_item` | the not-an-item test `&& false` (ran, M7) |
| `fj3_refuse_at35` | step 2 (e), `at35_seat`, `at35_letter` | the `@<i>` arm deleted (ran, M8) |
| `fj3_refuse_no_item` | step 2 (g), `NO_ITEM` | the no-item test `if false` (ran, M9) |
| `fj3_refuse_held_value` | step 2 (a), `held_value` | `held_value` taking any part (ran, M10) |
| `fj3_held_takes_item` | step 2 (a)'s "mr1…"; `card_prefix` untouched | the value shown as typed (ran, M11); `lost-or-stolen` in `card_prefix` and `--held` in `VARIADIC` (ran, M33) |
| `fj3_held_none_alone` | step 2 (b), `HELD_NONE_ALONE` | `a.held.len() > 2` (ran, M12) |
| `fj3_held_repeated_merges` | V2 `ArgAction::Append` on `--held` | `ArgAction::Set` (ran, M13) |
| `fj3_refuse_at33` | `at33`, `at33_hot_seat`, `at33_cold_seat` | the hot seat printed as a cold seat (ran, M14) |
| `fj3_refuse_at33_addendum` (new) | `at33`'s `Chain::read_all(…).live_base_of(0)` for an addendum | the addendum's base never read (ran, M44) |
| `fj3_refuse_at34` | V2 step 5, `AT34` | the step-5 test `&& false` (ran, M15) |
| `fj3_refuse_not_linked` | V2 step 6 `chain_checks(…, Warn, …)` | `Chain::read_all` in place of `chain_checks` (ran, M16) |
| `fj3_chain_warnings` | step 6 `ChainUse::Warn` | `ChainUse::Refuse` (ran, M17) |
| `fj3_refuse_seat_out_of_range` | `step7` (2) and (3), `no_such_seat` | the `--held` range test `&& false` (ran, M18); the `Item::Mk1` arm dropped (ran in the answers' fold: only this row fails) |
| `fj3_refuse_at79` | `step7` (2), `AT79` | `Item::Hot if h.is_none() && false` (ran, M19) |
| `fj3_refuse_hot_seat_item` | `step7` (2), `hot_seat_item` | the `Some(*i) == h` test `if false` (ran, M21) |
| `fj3_refuse_at86` | `step7` (2), the three AT86 forms | the cold-seat test never true (ran, M22); the hot-parent arm deleted (ran, M22b) |
| `fj3_refuse_at87` | `step7` (4), `at87` | the AT87 test `&& false` (ran, M38) |
| `fj3_refuse_at87_every_card` (new) | `step7` (4) over every card's letters | the letters of `cards[..1]` only (ran, M23) |
| `fj3_refuse_step2_order` (new) | step 2's order (a) to (g), V-D3, V-D4 | the no-card test moved first (ran, M41); also M6, M7, M8, M10, M12 |
| `fj3_refuse_steps_order` (new) | `run`'s order of steps 2 to 7, warnings before step 7 | `retired_warnings` after step 7 (ran, M42); also M10, M15, M16, M17 |
| `fj3_refuse_step7_order` (new) | `step7`'s order (V-D5), the addendum bullet first | `--destroyed` items before plain (ran, M30); the addendum bullet naming the last such item (ran, M43); also M18, M19 |
| `fj3_retired_seat_warning` (new) | `retired_warnings`, `live_letter`, `retired_seat` | `mine != now` always true (ran, M27a); the `--held` loop never prints (ran, M27b) |
| `fj3_retired_hot_no_line` (new) | `retired_warnings`' `hot` arm, `hot_card`; HN with its kept-hot-seat successor (the children agree: no line) | the children always "differ" (M28: its HN kept-hot-seat successor leg, J3 plan review r2 L-V I-1; ran in the r2 fold: only this row fails); also M19, M27a (its AH leg moved to `fj3_retired_hot_warning`, J3 plan review r1 L I-1, which with `fj3_refuse_at33_addendum` and `fj3_addendum_needs_base` kills M20, ran in the r1 fold) |
| `fj3_refuse_remedies_run` (new) | each refusal's named forms (V1 texts) | M6, M8, M10, M19, M21, M22 (ran); any reworded remedy |
| `fj3_out_at36` | V3 `at36` | `room() >= 0` (ran, M24) |
| `fj3_out_at37` | V3 `at37`, `AT37_NONE` | `Held::None` printed as `at37("none")` (ran, M25) |
| `fj3_out_at37_ascending_once` (new) | V3 `at37` over the `BTreeSet` | the seats printed descending (ran, M39) |
| `fj3_item_letter_either_case` (new) | `Item::parse` (lead's) and the AT86/AT35 letter forms | `Item::parse`'s letter test without `to_ascii_uppercase` (ran on the lead's `lost.rs`, M40); M22b |

Rows of this section homed later (written whole at RED; this step makes
their refusal legs pass, measured):

| Row | Home | Passes at V | Fails at V until |
|---|---|---|---|
| `fj3_refuse_both_forms` | O | its both-forms leg (exit 2) | O prints AT41 and AT45 (each counted once: kills an item list not made once, `once` removed, M27c, which nothing at V can see: `Report::warn` already prints a repeated warning once) |
| `fj3_flag_destroyed_one_value` | G | exit 0 (`--destroyed` one value) | O's privacy form and G's AT44 |
| `fj3_addendum_needs_base` | S | its four addendum-refusal legs and its exit codes | O's AT41, AT45 and AT40, S's AT47 addendum form |
| `fj3_retired_hot_warning` | S | its `hot` warning legs (exactly one "is retired" line) | S's AT47 hot line |

#### The edits of step 4 (letter V)

#### Edit V1: `crates/mr-codec/src/lost_text.rs` (append)

````rust

// ---- step V: the verb's refusals, the retired-card warnings, AT36, AT37 ----

/// §5f *What `mr lost-or-stolen` checks, in order*, step 2: a `--held`
/// value that is neither `none` nor a list of `@<i>`; `value` as printed
/// (one whose first three characters are `mr1`, either case, as "mr1…").
pub fn held_value(value: &str) -> String {
    format!(
        "`--held {value}`: give the seats whose seeds you hold, as `--held @0,@2`, or `--held none`; `--held` reads every value up to the next flag, so give the card's strings and the items before it"
    )
}

/// §5f step 2: `none` with another `--held` value, a second `none`
/// included.
pub const HELD_NONE_ALONE: &str =
    "`--held none` names no seat: give it alone, or only the seats you hold";

/// §5f step 2: no positional value beginning `mr1`.
pub const NO_CARD: &str = "give the card's strings: `mr lost-or-stolen MR1_CARD … ITEM …`, with every other card of this set as `--card`";

/// §5f step 2: a value that is no ITEM, plain or as a `--destroyed` value
/// (`value` as typed).
pub fn not_an_item(value: &str) -> String {
    format!(
        "`{value}` is not an item: name `root`, `@<i>`, `ms1@<i>`, `signer@<i>`, `hot`, `mk1@<i>`, `card` or `journal` (<i> a seat number, as `@2`), or the hot seat's parent by its letter as `@<L>`, `ms1@<L>` or `signer@<L>`"
    )
}

/// §5f step 2, AT35: `--destroyed @<i>`.
pub fn at35_seat(i: u8) -> String {
    format!(
        "`--destroyed @{i}`: name what was destroyed: `ms1@{i}` (its seed plate) or `signer@{i}` (a signer holding it); seat @{i} lives on while any plate or signer of it survives"
    )
}

/// §5f step 2, AT35: `--destroyed @<L>` (`letter` a capital).
pub fn at35_letter(letter: char) -> String {
    format!(
        "`--destroyed @{letter}`: name what was destroyed: `ms1@{letter}` (its seed plate) or `signer@{letter}` (a signer holding it); seed {letter} lives on while any plate or signer of it survives"
    )
}

/// §5f step 2: one item both plain and with `--destroyed`.
pub fn both_forms(item: &str) -> String {
    format!(
        "`{item}` is named both plain and with `--destroyed`: name it once, plain unless you know it was destroyed"
    )
}

/// §5f step 2: no ITEM at all.
pub const NO_ITEM: &str = "name what is lost, stolen, compromised or destroyed: one or more of `root`, `@<i>`, `ms1@<i>`, `signer@<i>`, `hot`, `mk1@<i>`, `card`, `journal`, plain, or with `--destroyed` only if you know it was destroyed";

/// §5f step 4, AT33's seat for a cold seat: "`@<i> letter <L>`".
pub fn at33_cold_seat(i: u8, letter: char) -> String {
    format!("@{i} letter {letter}")
}

/// §5f step 4, AT33's seat for the hot seat.
pub fn at33_hot_seat(h: u8) -> String {
    format!("@{h} hot (its device, its own ms1 plate, or its parent seed)")
}

/// §5f step 4, AT33: `--held` absent; `seats` the positional card's seats
/// ([`at33_cold_seat`], [`at33_hot_seat`]) joined as a list.
pub fn at33(seats: &str) -> String {
    format!(
        "say which seats' seeds you hold now, as a plate or on a signer of yours: `--held @<i>,@<j>` (this card's seats: {seats}), or `--held none`"
    )
}

/// §5f step 5, AT34: `root` named without `--root-letters`.
pub const AT34: &str = "`root` needs `--root-letters`: copy the letters from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), or from the journal's setup page, as `--root-letters B,C,D`; without them `mr` cannot tell which seats the root made";

/// §5f *The chain*: the retired-card warning for a seat ITEM or a `--held`
/// seat (`item` the item, or `--held @<i>`), printed after "warning: ".
pub fn retired_seat(
    d: &str,
    item: &str,
    i: u8,
    letter: char,
    live_letter: char,
    live_d: &str,
) -> String {
    format!(
        "card {d} is retired: `{item}` names its seat @{i}'s seed, {letter}; the live chain's seat @{i} is now {live_letter}: if what you name is {live_letter}'s, run this again with the live card {live_d} as the card and this one with `--card`"
    )
}

/// §5f *The chain*: the retired-card warning for `hot`; `child` and
/// `live_child` as "`<P>/<len>/<j>`", `x` and `live_x` the child letters.
pub fn retired_hot(
    d: &str,
    child: &str,
    x: char,
    live_child: &str,
    live_x: char,
    live_d: &str,
) -> String {
    format!(
        "card {d} is retired: `hot` names its hot child {child} (letter {x}); the live chain's hot child is now {live_child} (letter {live_x}): if the device held {live_x}, run this again with the live card {live_d} as the card and this one with `--card`"
    )
}

/// §5f step 7, first bullet (J3-OPEN Q6): an item that needs the base
/// card of an addendum given without it.
pub fn addendum_alone(item: &str, d: &str, parent_set_id: &str) -> String {
    format!(
        "`{item}`: card {d} is an addendum of set {parent_set_id}, and its base card is not given: the base card holds this chain's hot seat, if it has one, and every shape of the seats it shares with this card, so `mr` cannot judge `{item}` from this card alone: give the base card and every other card of this set with `--card`, and run again"
    )
}

/// §5f step 7: a seat ITEM, an `mk1@<i>` item (J3-PLAN-OPEN Q2, B) or a
/// `--held` seat naming no card seat; `seats` the card's seats ascending,
/// joined as a list.
pub fn no_such_seat(item: &str, d: &str, i: u8, seats: &str) -> String {
    format!("`{item}`: card {d} has no seat @{i}; its seats are {seats}")
}

/// §5f step 7, AT79: `hot` on a card with no hot seat.
pub const AT79: &str = "`hot`: this card has no hot seat; name the signer by the seat whose seed it held, as `signer@<i>`";

/// §5f step 7: a seat ITEM naming the hot seat (review r5 M-3).
pub fn hot_seat_item(item: &str, h: u8) -> String {
    format!(
        "`{item}`: seat @{h} is the hot seat: name the hot device, any device or backup synced with it, or the hot child's own ms1 plate as `hot`, and its parent seed by its parent's carriers"
    )
}

/// §5f step 7, AT86: a letter no seat has and that is not the hot parent's.
pub fn at86_no_seat(item: &str, letter: char) -> String {
    format!(
        "`{item}`: letter {letter} fills no seat of this card and is not the hot seat's parent; name a seat as `@<i>`, `ms1@<i>` or `signer@<i>`, or the hot device as `hot`"
    )
}

/// §5f step 7, AT86: a letter a cold seat `@<i>` has (the hot parent's
/// when it fills that seat too).
pub fn at86_cold_seat(item: &str, letter: char, i: u8) -> String {
    format!(
        "`{item}`: letter {letter} is seat @{i}'s: name it as `@{i}`, `ms1@{i}` or `signer@{i}`"
    )
}

/// §5f step 7, AT86: the hot child's letter (review r5 M-3).
pub fn at86_hot_child(item: &str, letter: char, h: u8) -> String {
    format!(
        "`{item}`: letter {letter} is the hot seat @{h}'s child: name the hot device, or any device or backup synced with it, as `hot`"
    )
}

/// §5f step 7, AT87: a `--root-letters` letter no card seat of the cards
/// given has; `letters` every letter they have, ascending, joined as a
/// list.
pub fn at87(letter: char, letters: &str) -> String {
    format!(
        "`--root-letters`: letter {letter} fills no seat of the cards given (their letters: {letters}); copy the letters again from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), or from the journal's setup page; if {letter} is in them, give every card of this set with `--card`, retired cards included"
    )
}

/// §5f *The triage*, item 2, AT36: the chain's room over the cards given
/// is above 0.
pub const AT36: &str = "this verdict covers only the cards given; this set may have addenda: give every card with `--card`";

/// §5f *The triage*, item 3, AT37: `seats` each held seat as `@<i>`,
/// ascending, joined as a list.
pub fn at37(seats: &str) -> String {
    format!("you hold seats {seats}")
}

/// §5f *The triage*, item 3, AT37 for `--held none`.
pub const AT37_NONE: &str = "you hold no seat of this card";
````

#### Edit V2: `crates/mr-cli/src/lost_or_stolen.rs` (append)

````rust
//! `mr lost-or-stolen` (spec §5f *`mr lost-or-stolen`*, *What `mr
//! lost-or-stolen` checks, in order*, *The triage, in this order*; fold J
//! slice J3): a stateless triage verb. It reads the cards it is given and
//! prints what to do; it writes nothing and refuses nothing because of the
//! urge. Steps 1 to 7 refuse; step 8, the triage, prints (`triage.rs`, each
//! later item in `verdict.rs`, `gone.rs`, `succ.rs` and `sweep.rs`).

use std::collections::BTreeSet;

use mr_codec::Network;
use mr_codec::card::Card;
use mr_codec::chain::{Chain, ChainError};
use mr_codec::header::{AccountSeed, BundleEntry, CardLink, Child, ChildLength};
use mr_codec::lost::{Held, Item, SeatRef};
use mr_codec::lost_text;

use crate::common::{Failure, Report};

mod gone;
mod succ;
mod sweep;
mod triage;
mod verdict;

/// `mr lost-or-stolen`'s arguments (spec §5f *Invocation*). Nothing is
/// clap-`required` but the tip: step 2 answers a run with no card and no
/// item, and every value after `--held` is `--held`'s.
#[derive(clap::Args, Debug)]
pub struct LostOrStolenArgs {
    /// The card's strings and the ITEMs (spec §5f *Invocation*, *ITEMs*);
    /// its help line is `help`'s text.
    #[arg(
        value_name = "mr1 strings and ITEMs",
        help = "The card's mr1 strings, in the order of its chunks, and the ITEMs, in any order: root, hot, card, journal, @<i>, ms1@<i>, signer@<i>, mk1@<i> (<i> a card seat number), or the hot seat's parent by its letter as @<L>, ms1@<L> or signer@<L>"
    )]
    pub values: Vec<String>,
    #[command(flatten)]
    pub chain: crate::common::ChainArgs,
    /// An item you know was destroyed (one ITEM per flag; repeat the flag
    /// for each). Name an item lost, stolen, compromised or of unknown fate
    /// plain, without this flag.
    #[arg(long, value_name = "ITEM", action = clap::ArgAction::Append, num_args = 1)]
    pub destroyed: Vec<String>,
    /// The letters this set's roots made, as every line "root … made
    /// letters …" in the kit notes of this set's cards gives them (letters
    /// B to P, comma-separated); needed when `root` is named.
    #[arg(long, value_name = "L,…", value_parser = mr_codec::chain_text::parse_root_letters)]
    pub root_letters: Option<BTreeSet<u8>>,
    /// A card of another set of yours on these origin paths (one card per
    /// value, as `--card`; repeat for each): the successor command's new
    /// letters are then fresh of it too, as `create --sibling` requires.
    /// It is not a card of this chain and is not analysed.
    #[arg(long, value_name = "mr1", value_parser = crate::common::CardString { mr1_only: true, md1: false })]
    pub sibling: Vec<String>,
    /// `--held` (spec §5f *`--held`*); its help line is `help`'s text.
    #[arg(
        long,
        value_name = "seats",
        num_args = 1..,
        action = clap::ArgAction::Append,
        help = "The seats whose seeds you hold now, as a plate or on a signer of yours (@<i>,@<j>, seats of the positional card), or none. Reads every value up to the next flag, and may be repeated"
    )]
    pub held: Vec<String>,
    /// The tip's block height (`blocks` in your node's `bitcoin-cli
    /// getblockchaininfo`); no tip check runs.
    #[arg(long, value_name = "H", value_parser = crate::common::parse_height)]
    pub height: u32,
    /// The tip's median time past, unix seconds (`mediantime` in your
    /// node's `bitcoin-cli getblockchaininfo`).
    #[arg(long, value_name = "T", value_parser = crate::common::parse_time)]
    pub time: u32,
}

/// One run, once steps 1 to 7 have passed: what the triage reads (spec
/// §5f *What it computes*). Steps O, G, S, H, K and P read the fields this
/// step does not.
#[allow(dead_code)]
pub(crate) struct Run {
    /// Every card given: the positional card first, then each `--card`, in
    /// the order given.
    pub(crate) cards: Vec<Card>,
    /// Each card's strings as given (the positional card's in the order
    /// given, each `--card` value split at each `mr1`).
    pub(crate) strings: Vec<Vec<String>>,
    /// The chain of `cards` (step 6).
    pub(crate) chain: Chain,
    /// The plain items, in the order given, each once.
    pub(crate) plain: Vec<Item>,
    /// The `--destroyed` items, in the order given, each once.
    pub(crate) destroyed: Vec<Item>,
    /// `--held`, merged over every value and flag.
    pub(crate) held: Held,
    /// `--root-letters` (letters 1 … 15).
    pub(crate) root_letters: Option<BTreeSet<u8>>,
    /// Each `--sibling` card, in the order given (read for its letters
    /// only: AT47's letters step; J3-PLAN-OPEN Q7, C+).
    pub(crate) siblings: Vec<Card>,
    /// The tip (`--height`, `--time`).
    pub(crate) tip: mr_codec::eval::Tip,
    /// The run's network (the global `--network`).
    pub(crate) network: Network,
    /// AT7's text, unprefixed, when step 6 warned it.
    pub(crate) at7: Option<String>,
    /// Whether step 6 warned chain-wide check 3.
    pub(crate) check3: bool,
    /// What `mr_codec::lost::analyse` computed from [`Run::input`], once,
    /// after the checks.
    pub(crate) analysis: mr_codec::lost::Analysis,
}

#[allow(dead_code)]
impl Run {
    /// The codec's view of this run (`mr_codec::lost::analyse`'s input).
    pub(crate) fn input(&self) -> mr_codec::lost::Input<'_> {
        mr_codec::lost::Input {
            cards: &self.cards,
            chain: &self.chain,
            plain: &self.plain,
            destroyed: &self.destroyed,
            held: &self.held,
            root_letters: self.root_letters.as_ref(),
            tip: self.tip,
        }
    }
}

/// The triage's stdout lines, as each item of *The triage, in this order*
/// adds them, and what an earlier item printed that a later one reads.
#[allow(dead_code)]
#[derive(Default)]
pub(crate) struct Out {
    /// The lines, in order.
    pub(crate) lines: Vec<String>,
    /// Whether the older-epoch line has printed (once per run).
    pub(crate) older_epoch_printed: bool,
    /// Whether a `mr member` command has printed (AT48's "E and S" line
    /// follows the first).
    pub(crate) member_command_printed: bool,
    /// Whether AT48's "E and S" line has printed (once per run).
    pub(crate) e_and_s_printed: bool,
}

impl Out {
    /// Adds a line.
    pub(crate) fn push(&mut self, line: impl Into<String>) {
        self.lines.push(line.into());
    }
}

/// What step 2 reads from the positional values and the flags.
struct Values {
    /// The positional values whose first three characters are `mr1`
    /// (either case), in the order given.
    strings: Vec<String>,
    /// The plain items, in the order given, each once.
    plain: Vec<Item>,
    /// The `--destroyed` items, in the order given, each once.
    destroyed: Vec<Item>,
    /// `--held`, `None` when the flag is absent (step 4 refuses).
    held: Option<Held>,
}

/// Steps 2, 4 and 5's refusals (usage, exit 2; spec §5f *What `mr
/// lost-or-stolen` checks, in order*): this verb's one `Failure::usage`
/// site (`m12_fold_usage_error_closed_list` finds it by the first literal
/// after it, [`is_mr1`]'s "mr1").
fn usage(text: impl Into<String>) -> Failure {
    Failure::usage(text)
}

/// Whether `s`'s first three characters are `mr1`, either case (spec §5f
/// *Invocation*).
fn is_mr1(s: &str) -> bool {
    s.get(..3).is_some_and(|p| p.eq_ignore_ascii_case("mr1"))
}

/// One `--held` value (spec §5f *`--held`*): `Some(None)` for `none`,
/// `Some(Some(seats))` for `@<i>,@<j>…` (each `@` and a seat number as
/// `Item::parse` reads one), `None` for anything else.
fn held_value(v: &str) -> Option<Option<BTreeSet<u8>>> {
    if v == "none" {
        return Some(None);
    }
    let mut seats = BTreeSet::new();
    for part in v.split(',') {
        match Item::parse(part) {
            Some(Item::Seed(SeatRef::Seat(i))) => {
                seats.insert(i);
            }
            _ => return None,
        }
    }
    Some(Some(seats))
}

/// `items` each once, in the order given (an item given twice in one form
/// counts once).
fn once(items: Vec<Item>) -> Vec<Item> {
    let mut out: Vec<Item> = Vec::new();
    for i in items {
        if !out.contains(&i) {
            out.push(i);
        }
    }
    out
}

/// Step 2 (spec §5f step 2; J3-OPEN Q5): the positional values and
/// `--held`'s, in the spec's order; `Err` the usage refusal's text.
fn step2(a: &LostOrStolenArgs) -> Result<Values, String> {
    let read: Vec<Option<Option<BTreeSet<u8>>>> = a.held.iter().map(|v| held_value(v)).collect();
    if let Some(at) = read.iter().position(Option::is_none) {
        let v = &a.held[at];
        let shown = if is_mr1(v) { "mr1…" } else { v.as_str() };
        return Err(lost_text::held_value(shown));
    }
    if a.held.len() > 1 && read.iter().any(|r| matches!(r, Some(None))) {
        return Err(lost_text::HELD_NONE_ALONE.to_owned());
    }
    let strings: Vec<String> = a.values.iter().filter(|v| is_mr1(v)).cloned().collect();
    if strings.is_empty() {
        return Err(lost_text::NO_CARD.to_owned());
    }
    // Every ITEM, plain items first, then `--destroyed` values, each in
    // the order given (plan step V, decision V-D4).
    let plain_text: Vec<&String> = a.values.iter().filter(|v| !is_mr1(v)).collect();
    let mut plain = Vec::new();
    for v in plain_text.iter().copied().chain(a.destroyed.iter()) {
        if Item::parse(v).is_none() {
            return Err(lost_text::not_an_item(v));
        }
    }
    for v in &plain_text {
        plain.extend(Item::parse(v));
    }
    let destroyed: Vec<Item> = a.destroyed.iter().filter_map(|v| Item::parse(v)).collect();
    for d in &destroyed {
        match d {
            Item::Seed(SeatRef::Seat(i)) => return Err(lost_text::at35_seat(*i)),
            Item::Seed(SeatRef::Letter(l)) => {
                return Err(lost_text::at35_letter(char::from(b'A' + l)));
            }
            _ => {}
        }
    }
    let (plain, destroyed) = (once(plain), once(destroyed));
    if let Some(both) = plain.iter().find(|i| destroyed.contains(i)) {
        return Err(lost_text::both_forms(&both.text()));
    }
    if plain.is_empty() && destroyed.is_empty() {
        return Err(lost_text::NO_ITEM.to_owned());
    }
    let held = if a.held.is_empty() {
        None
    } else if read.iter().any(|r| matches!(r, Some(None))) {
        Some(Held::None)
    } else {
        Some(Held::Seats(
            read.into_iter().flatten().flatten().flatten().collect(),
        ))
    };
    Ok(Values {
        strings,
        plain,
        destroyed,
        held,
    })
}

/// A card's hot entry (spec §3 *Bundle list*): its parent's letter and the
/// child, from the card's bundle list (the first child entry, as
/// `mr_codec::chain::hot_seat` reads it).
fn hot_entry(c: &Card) -> Option<(u8, Child)> {
    c.header.bundle.iter().flatten().find_map(|e| match e {
        BundleEntry::Account {
            seed:
                AccountSeed::Letter {
                    letter,
                    child: Some(ch),
                },
            ..
        } => Some((*letter, *ch)),
        _ => None,
    })
}

/// The card whose hot seat and hot entry are the positional card's (spec
/// §5f *Seats and seeds of an ITEM*): the positional card, or, for an
/// addendum, its own base card (`lost::own_base_of`; J3 plan review r1 L
/// I-1), else its live base card, when that card is given (`base` the
/// chain's `live_base_of(0)`).
fn hot_card(cards: &[Card], base: Option<usize>) -> Option<usize> {
    if cards[0].header.is_addendum() {
        mr_codec::lost::own_base_of(cards, 0).or(base)
    } else {
        Some(0)
    }
}

/// The positional card's hot seat `@<h>` and hot entry, read from
/// [`hot_card`].
fn positional_hot(cards: &[Card], base: Option<usize>) -> Option<(u8, u8, Child)> {
    let c = &cards[hot_card(cards, base)?];
    let h = mr_codec::chain::hot_seat(c)?;
    let (parent, child) = hot_entry(c)?;
    Some((h, parent, child))
}

/// A letter as a capital.
fn letter(l: u8) -> char {
    mr_codec::header::letter_char(l)
}

/// The card seats of `c`, ascending, joined as a list ("@0, @1 and @2").
fn seat_list(c: &Card) -> String {
    let v: Vec<String> = (0..c.seat_letters.len()).map(|i| format!("@{i}")).collect();
    mr_codec::seeds::and_list(&v)
}

/// Step 4's AT33 (spec §5f step 4): the positional card's seats, each as
/// "`@<i> letter <L>`", the hot seat as "`@<h> hot (…)`".
fn at33(cards: &[Card]) -> String {
    let base = if cards[0].header.is_addendum() {
        Chain::read_all(cards).live_base_of(0)
    } else {
        Some(0)
    };
    let h = positional_hot(cards, base).map(|(h, _, _)| h);
    let seats: Vec<String> = cards[0]
        .seat_letters
        .iter()
        .enumerate()
        .map(|(i, &l)| {
            let i = i as u8;
            if Some(i) == h {
                lost_text::at33_hot_seat(i)
            } else {
                lost_text::at33_cold_seat(i, letter(l))
            }
        })
        .collect();
    lost_text::at33(&mr_codec::seeds::and_list(&seats))
}

/// "`<P>/<len>/<j>`" of a hot entry.
fn child_text(parent: u8, child: &Child) -> String {
    let len = match child.length {
        ChildLength::Words12 => 12,
        ChildLength::Words24 => 24,
    };
    format!("{}/{len}/{}", letter(parent), child.index)
}

/// The live chain's letter of card seat `i` (spec §5f *The live chain's
/// seats*): the letter the live base card `live` gives it, or, for a seat
/// a live addendum given added, that addendum's.
fn live_letter(cards: &[Card], chain: &Chain, live: usize, i: u8) -> Option<u8> {
    let addenda = (0..cards.len()).filter(|&a| {
        cards[a].header.is_addendum()
            && chain.dup_of(a).is_none()
            && !chain.is_retired(a)
            && chain.live_base_of(a) == Some(live)
    });
    std::iter::once(live)
        .chain(addenda)
        .find_map(|c| cards[c].seat_letters.get(usize::from(i)).copied())
}

/// The retired-card warnings (spec §5f *The chain*; review r2 I-1, r3
/// I-1): when the positional card is retired, one line per seat ITEM and
/// `--held` seat whose letter on the live chain differs, and the `hot`
/// line, in step 7's order; `r.warn` adds "warning: ".
fn retired_warnings(cards: &[Card], chain: &Chain, v: &Values, held: &Held, r: &mut Report) {
    if !chain.is_retired(0) {
        return;
    }
    let Some(live) = chain.live_base_of(0) else {
        return;
    };
    let d = cards[0].digest().to_hex();
    let live_d = cards[live].digest().to_hex();
    let seat_line = |item: &str, i: u8| -> Option<String> {
        let mine = *cards[0].seat_letters.get(usize::from(i))?;
        let now = live_letter(cards, chain, live, i)?;
        (mine != now)
            .then(|| lost_text::retired_seat(&d, item, i, letter(mine), letter(now), &live_d))
    };
    for it in v.plain.iter().chain(v.destroyed.iter()) {
        let line = match it {
            Item::Seed(SeatRef::Seat(i))
            | Item::Ms1(SeatRef::Seat(i))
            | Item::Signer(SeatRef::Seat(i)) => seat_line(&it.text(), *i),
            Item::Hot => {
                let mine = positional_hot(cards, chain.live_base_of(0));
                let now = mr_codec::chain::hot_seat(&cards[live])
                    .and_then(|h| hot_entry(&cards[live]).map(|e| (h, e)));
                match (mine, now) {
                    (Some((_, p, c)), Some((_, (lp, lc))))
                        if (p, c.length, c.index) != (lp, lc.length, lc.index) =>
                    {
                        Some(lost_text::retired_hot(
                            &d,
                            &child_text(p, &c),
                            letter(c.child_letter),
                            &child_text(lp, &lc),
                            letter(lc.child_letter),
                            &live_d,
                        ))
                    }
                    _ => None,
                }
            }
            _ => None,
        };
        if let Some(l) = line {
            r.warn(l);
        }
    }
    if let Held::Seats(seats) = held {
        for &i in seats {
            if let Some(l) = seat_line(&format!("--held @{i}"), i) {
                r.warn(l);
            }
        }
    }
}

/// Step 7 (spec §5f step 7): the items against the positional card, in
/// the order given (plain items, then `--destroyed` items, then `--held`
/// seats ascending, then `--root-letters`), the addendum refusal first;
/// `Some` the refusal's text (exit 1).
fn step7(
    cards: &[Card],
    chain: &Chain,
    v: &Values,
    held: &Held,
    root_letters: Option<&BTreeSet<u8>>,
) -> Option<String> {
    let c0 = &cards[0];
    let d = c0.digest().to_hex();
    let n = c0.seat_letters.len();
    let items: Vec<&Item> = v.plain.iter().chain(v.destroyed.iter()).collect();
    if let Some(CardLink::Addendum {
        parent_set_id,
        n_new,
        ..
    }) = c0.header.link
    {
        if chain.live_base_of(0).is_none() {
            let new = n.saturating_sub(usize::from(n_new))..n;
            let needs_base = |it: &Item| match it {
                Item::Mk1(_) | Item::Card | Item::Journal => false,
                Item::Seed(SeatRef::Seat(i))
                | Item::Ms1(SeatRef::Seat(i))
                | Item::Signer(SeatRef::Seat(i)) => !new.contains(&usize::from(*i)),
                _ => true,
            };
            if let Some(it) = items.iter().find(|it| needs_base(it)) {
                let parent = bitcoin::hex::DisplayHex::to_lower_hex_string(&parent_set_id[..]);
                return Some(lost_text::addendum_alone(&it.text(), &d, &parent));
            }
        }
    }
    let hot = positional_hot(cards, chain.live_base_of(0));
    let h = hot.map(|(h, _, _)| h);
    for it in &items {
        let text = it.text();
        match it {
            Item::Hot if h.is_none() => return Some(lost_text::AT79.to_owned()),
            Item::Seed(SeatRef::Seat(i))
            | Item::Ms1(SeatRef::Seat(i))
            | Item::Signer(SeatRef::Seat(i)) => {
                if usize::from(*i) >= n {
                    return Some(lost_text::no_such_seat(&text, &d, *i, &seat_list(c0)));
                }
                if Some(*i) == h {
                    return Some(lost_text::hot_seat_item(&text, *i));
                }
            }
            Item::Seed(SeatRef::Letter(l))
            | Item::Ms1(SeatRef::Letter(l))
            | Item::Signer(SeatRef::Letter(l)) => {
                let cold = (0..n).find(|&i| Some(i as u8) != h && c0.seat_letters[i] == *l);
                if let Some(i) = cold {
                    return Some(lost_text::at86_cold_seat(&text, letter(*l), i as u8));
                }
                match hot {
                    Some((h, _, c)) if c.child_letter == *l => {
                        return Some(lost_text::at86_hot_child(&text, letter(*l), h));
                    }
                    Some((_, p, _)) if p == *l => {}
                    _ => return Some(lost_text::at86_no_seat(&text, letter(*l))),
                }
            }
            // An `mk1@<i>` item naming no card seat (J3-PLAN-OPEN Q2, B).
            Item::Mk1(i) if usize::from(*i) >= n => {
                return Some(lost_text::no_such_seat(&text, &d, *i, &seat_list(c0)));
            }
            _ => {}
        }
    }
    if let Held::Seats(seats) = held {
        if let Some(&i) = seats.iter().find(|&&i| usize::from(i) >= n) {
            return Some(lost_text::no_such_seat(
                &format!("@{i}"),
                &d,
                i,
                &seat_list(c0),
            ));
        }
    }
    if let Some(rl) = root_letters {
        let have: BTreeSet<u8> = cards
            .iter()
            .flat_map(|c| c.seat_letters.iter().copied())
            .collect();
        if let Some(&l) = rl.iter().find(|l| !have.contains(l)) {
            let list: Vec<char> = have.iter().map(|&x| letter(x)).collect();
            return Some(lost_text::at87(
                letter(l),
                &mr_codec::seeds::and_list(&list),
            ));
        }
    }
    None
}

/// Runs `mr lost-or-stolen` (spec §5f): steps 1 (clap) to 7, then the
/// triage on stdout, exit 0.
pub fn run(a: &LostOrStolenArgs, network: Network, r: &mut Report) -> Result<u8, Failure> {
    // Step 2: the positional values and `--held`'s (usage).
    let v = match step2(a) {
        Ok(v) => v,
        Err(text) => return Err(usage(text)),
    };
    // Step 3: every card, the positional card then each `--card`, as
    // `decode` and `member --for-spend` read them (exit 1).
    let cards = crate::common::read_chain_cards(&v.strings, &a.chain.card, network)?;
    // Step 3, each `--sibling` value (spec §5f *`--sibling`*): read as a
    // `--card` value is, "sibling <k>: " in place of "card <n>: ".
    let siblings: Vec<Card> = a
        .sibling
        .iter()
        .enumerate()
        .map(|(k, x)| {
            crate::common::read_card(&crate::common::card_value_strings(x), network).map_err(
                |mut f| {
                    f.message = format!("sibling {}: {}", k + 1, f.message);
                    f
                },
            )
        })
        .collect::<Result<_, _>>()?;
    // Step 4: `--held` absent (AT33, usage).
    let Some(held) = v.held.clone() else {
        return Err(usage(at33(&cards)));
    };
    // Step 5: `root` named without `--root-letters` (AT34, usage).
    let root_named = v
        .plain
        .iter()
        .chain(v.destroyed.iter())
        .any(|i| *i == Item::Root);
    if root_named && a.root_letters.is_none() {
        return Err(usage(lost_text::AT34));
    }
    // Step 6: the chain, as `member --for-spend` reads it: the not-linked
    // refusal (exit 1); AT7, AT74 and the chain-wide checks as warnings;
    // then the positional card's own warnings, as `decode` prints them,
    // and the retired-card warnings.
    let chain = crate::common::chain_checks(&cards, crate::common::ChainUse::Warn, r)?;
    for w in &cards[0].warnings {
        r.warn(w.to_string());
    }
    retired_warnings(&cards, &chain, &v, &held, r);
    // Step 7: the items against the positional card (exit 1).
    if let Some(text) = step7(&cards, &chain, &v, &held, a.root_letters.as_ref()) {
        return Err(Failure::fail(text));
    }
    // Step 8: the triage.
    let at7 = chain.warnings().iter().find_map(|w| match w {
        ChainError::TwoSuccessors { .. } => Some(w.to_string()),
        _ => None,
    });
    let check3 = chain
        .warnings()
        .iter()
        .any(|w| matches!(w, ChainError::NewSeatsStart { .. }));
    let mut strings = vec![v.strings.clone()];
    strings.extend(
        a.chain
            .card
            .iter()
            .map(|x| crate::common::card_value_strings(x)),
    );
    let tip = mr_codec::eval::Tip {
        height: i64::from(a.height),
        time: i64::from(a.time),
    };
    let analysis = mr_codec::lost::analyse(&mr_codec::lost::Input {
        cards: &cards,
        chain: &chain,
        plain: &v.plain,
        destroyed: &v.destroyed,
        held: &held,
        root_letters: a.root_letters.as_ref(),
        tip,
    });
    let run = Run {
        cards,
        strings,
        chain,
        plain: v.plain,
        destroyed: v.destroyed,
        held,
        root_letters: a.root_letters.clone(),
        siblings,
        tip,
        network,
        at7,
        check3,
        analysis,
    };
    for l in triage::lines(&run) {
        r.line(l);
    }
    Ok(crate::exit_codes::SUCCESS)
}
````

#### Edit V3: `crates/mr-cli/src/lost_or_stolen/triage.rs` (append)

````rust
//! The triage (spec §5f *The triage, in this order*): every line on
//! stdout, in the spec's order, each item from its step's module.

use super::{Out, Run, gone, succ, sweep, verdict};
use mr_codec::lost::Held;
use mr_codec::lost_text;

/// The triage's lines, in the spec's order: the tip line, AT36, AT37,
/// then each later item (steps O, G, S and H).
pub(crate) fn lines(run: &Run) -> Vec<String> {
    let mut out = Out::default();
    out.push(mr_codec::tip::tip_line(run.tip));
    at36(run, &mut out);
    at37(run, &mut out);
    verdict::verdict(run, &mut out);
    gone::at43(run, &mut out);
    gone::at44(run, &mut out);
    verdict::at40(run, &mut out);
    verdict::sweep_order(run, &mut out);
    verdict::at41_at42(run, &mut out);
    verdict::at45_at46(run, &mut out);
    gone::at46(run, &mut out);
    succ::at47(run, &mut out);
    sweep::at48(run, &mut out);
    verdict::at49(run, &mut out);
    gone::at50(run, &mut out);
    verdict::at51(run, &mut out);
    out.lines
}

/// Item 2, AT36 (walk J-E3): the chain's room over the cards given (spec
/// §5d *The room signal*) is above 0.
fn at36(run: &Run, out: &mut Out) {
    if run.chain.room() > 0 {
        out.push(lost_text::AT36);
    }
}

/// Item 3, AT37 (walk J-A8): the seats `--held` names, ascending, or
/// "you hold no seat of this card" for `--held none`.
fn at37(run: &Run, out: &mut Out) {
    match &run.held {
        Held::None => out.push(lost_text::AT37_NONE),
        Held::Seats(seats) => {
            let v: Vec<String> = seats.iter().map(|i| format!("@{i}")).collect();
            out.push(lost_text::at37(&mr_codec::seeds::and_list(&v)));
        }
    }
}
````

#### Edit V4: `crates/mr-cli/src/lost_or_stolen/verdict.rs` (append)

````rust
//! The verdict and the plain-item lines (step O): spec §5f *The triage, in
//! this order*, the verdict (AT38, AT39), AT40, the sweep order, AT41,
//! AT42, AT45, AT46, AT49 and AT51.

use super::{Out, Run};

/// Step O: the verdict, leading (spec §5f *The triage*, item 4: AT38,
/// AT39).
pub(crate) fn verdict(run: &Run, out: &mut Out) {
    let _ = (run, out);
}

/// Step O: AT40 (spec §5f *The triage*).
pub(crate) fn at40(run: &Run, out: &mut Out) {
    let _ = (run, out);
}

/// Step O: the sweep order (spec §5f *The triage*).
pub(crate) fn sweep_order(run: &Run, out: &mut Out) {
    let _ = (run, out);
}

/// Step O: AT41, AT42 and the privacy form (spec §5f *The triage*).
pub(crate) fn at41_at42(run: &Run, out: &mut Out) {
    let _ = (run, out);
}

/// Step O: AT45 and AT46 (spec §5f *The triage*).
pub(crate) fn at45_at46(run: &Run, out: &mut Out) {
    let _ = (run, out);
}

/// Step O: AT49 (spec §5f *The triage*).
pub(crate) fn at49(run: &Run, out: &mut Out) {
    let _ = (run, out);
}

/// Step O: AT51 (spec §5f *The triage*).
pub(crate) fn at51(run: &Run, out: &mut Out) {
    let _ = (run, out);
}
````

#### Edit V5: `crates/mr-cli/src/lost_or_stolen/gone.rs` (append)

````rust
//! The destroyed items, carriers and gone seats (step G): spec §5f *The
//! triage, in this order*, AT43 with the counted-as-gone lines, AT44 and
//! the destroyed item lines, AT46's destroyed form and AT50.

use super::{Out, Run};

/// Step G: AT43 per shape, with the counted-as-gone lines (spec §5f *The
/// triage*, item 5).
pub(crate) fn at43(run: &Run, out: &mut Out) {
    let _ = (run, out);
}

/// Step G: AT44 and the destroyed item lines (spec §5f *The triage*).
pub(crate) fn at44(run: &Run, out: &mut Out) {
    let _ = (run, out);
}

/// Step G: AT46's destroyed form (spec §5f *The triage*).
pub(crate) fn at46(run: &Run, out: &mut Out) {
    let _ = (run, out);
}

/// Step G: AT50 (spec §5f *The triage*).
pub(crate) fn at50(run: &Run, out: &mut Out) {
    let _ = (run, out);
}
````

#### Edit V6: `crates/mr-cli/src/lost_or_stolen/succ.rs` (append)

````rust
//! The successor command (step S): spec §5f *AT47, the successor command*.

use super::{Out, Run};

/// Step S: AT47 (spec §5f *AT47, the successor command*).
pub(crate) fn at47(run: &Run, out: &mut Out) {
    let _ = (run, out);
}
````

#### Edit V7: `crates/mr-cli/src/lost_or_stolen/sweep.rs` (append)

````rust
//! A compromised shape the runner cannot sweep in full now (step H): spec
//! §5f *AT48*, the older-epoch line and AT48's "E and S" line.

use super::{Out, Run};

/// Step H: AT48 (spec §5f *AT48, a compromised shape the runner cannot
/// sweep in full now*).
pub(crate) fn at48(run: &Run, out: &mut Out) {
    let _ = (run, out);
}

/// Step H: the older-epoch line, once, and AT48's "E and S" line, once
/// (spec §5f *Paths*), after a line of shape `shape` of card `card` (step
/// G calls it after an AT43 line that a member at another epoch could
/// change).
#[allow(dead_code)]
pub(crate) fn older_epoch(run: &Run, out: &mut Out, card: usize, shape: usize) {
    let _ = (run, out, card, shape);
}
````

#### Edit V8: `crates/mr-cli/src/main.rs` (insert-after)

````rust
mod keys;
````

````rust
mod lost_or_stolen;
````

#### Edit V9: `crates/mr-cli/src/main.rs` (insert-after)

````rust
    Child(child::ChildArgs),
````

````rust
    /// Say what to do when a plate, signer, card or root plate is lost,
    /// stolen or destroyed, from the cards alone.
    LostOrStolen(lost_or_stolen::LostOrStolenArgs),
````

#### Edit V10: `crates/mr-cli/src/main.rs` (insert-after)

````rust
        Command::Child(a) => child::run(&a, cli.network, r),
````

````rust
        Command::LostOrStolen(a) => lost_or_stolen::run(&a, cli.network, r),
````

#### Edit V11: `crates/mr-cli/tests/m12_fold_e45.rs` (insert-after)

````rust
        ("keys.rs", "`@{seat}=` is given twice: bind each seat once"),
````

````rust
        // Fold J slice J3 (spec §5f *What `mr lost-or-stolen` checks, in
        // order*, steps 2, 4 and 5): the verb's usage refusals, through its
        // one site (`lost_or_stolen::usage`), found by the first literal
        // after it (`is_mr1`'s "mr1").
        ("lost_or_stolen.rs", "mr1"),
````

#### Step 4's run

```sh
mkdir -p crates/mr-cli/src/lost_or_stolen
touch crates/mr-cli/src/lost_or_stolen.rs crates/mr-cli/src/lost_or_stolen/triage.rs crates/mr-cli/src/lost_or_stolen/verdict.rs crates/mr-cli/src/lost_or_stolen/gone.rs crates/mr-cli/src/lost_or_stolen/succ.rs crates/mr-cli/src/lost_or_stolen/sweep.rs
python3 scripts/plan-edits.py design/PLAN_build_fold-j3.md --step V
```

Expected: `plan-edits: applied 11 edit(s) of step V to 9 file(s)`. Then run:

```sh
cargo build --locked --all-targets > target/gate/V-build.log 2>&1; echo "build exit $?"
cargo fmt --check; echo "fmt exit $?"
cargo clippy --locked --all-targets -- -D warnings > target/gate/V-clippy.log 2>&1; echo "clippy exit $?"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features > target/gate/V-rustdoc.log 2>&1; echo "rustdoc exit $?"
cargo test --locked --doc > target/gate/V-doctest.log 2>&1; echo "doctest exit $?"
cargo nextest run --locked --no-fail-fast > target/gate/V.log 2>&1; echo "nextest exit $?"
grep -E '^ +Summary' target/gate/V.log
python3 scripts/trace-quote-check.py; echo "trace-quote exit $?"
<the plan's step checker, step V, over target/gate/V.log>
```

Expected: `build exit 0`, `fmt exit 0`, `clippy exit 0`, `rustdoc exit 0`,
`doctest exit 0`, `nextest exit 100` (rows homed after V fail),
(`rustdoc exit 0` needs the skeleton's `lost_text.rs` line 4, "`// ----
step <X>: … ----`", to hold `<X>` in backticks: at `2abac883` rustdoc
refuses that line as an unclosed HTML tag, measured; the lead's edit),
`trace-quote exit 0`, and the checker's last line `step-ok`. Measured by
this section's author on `2abac883` + `part_v` + R300 to R302 + E300 +
V1 to V11 (sections M and L absent; the checker reading the lead's
`rows.md`): see *Machine checks*. The lead fills the assembled counts.
Any `step-FAIL`: fix this step's code; a failure this step's text does
not explain: stop and ask. Then:

```sh
git add -A crates
git status --short | grep -vE '^(A|M|D)  crates/'; echo "unexpected: $?"
git commit -m "GREEN V: fold J slice J3, mr lost-or-stolen, its checks and the triage frame" -m "Plan design/PLAN_build_fold-j3.md step 4. $(grep -E '^ +Summary' target/gate/V.log | sed 's/^ *//')"
```

Expected: `unexpected: 1`; one commit (add the attribution lines of your
system reminder with `-m`).

#### Stop questions

- A V block's FIND or ANCHOR does not apply (`main.rs`'s `mod keys;`,
  `Child(child::ChildArgs),` or `Command::Child` arm, or
  `m12_fold_e45.rs`'s `keys.rs` entry, changed by an earlier step): stop
  and ask; never edit the anchor.
- `plan-edits` reports a V2 to V7 target that is not empty: an earlier
  step created `lost_or_stolen.rs` or its directory; stop and ask.
- A compile error naming `mr_codec::lost::{Item, SeatRef, Held, Input,
  analyse, Analysis}`, `mr_codec::chain::{Chain, ChainError, hot_seat}`
  or `mr_codec::header::{AccountSeed, BundleEntry, CardLink, Child,
  ChildLength}`: an earlier step (L) changed that interface; stop and ask
  (step L must keep the lead's `Input`, `Held`, `Item` and `analyse`'s
  signature).
- A row homed at V fails with a text other than its literal: do not edit
  the row or `lost_text`; stop and ask.
- `m12_fold_usage_error_closed_list` fails: the first literal after
  `lost_or_stolen::usage`'s `Failure::usage(` is no longer `is_mr1`'s
  "mr1"; stop and ask.
- `rustdoc exit 101` naming `lost_text.rs:4`: the skeleton's line (see
  the run's note); the lead fixes it in the plan's step 1, never this
  step.
- A row homed after V passes at V: report it, do not stop
  (`fj3_flag_destroyed_one_value` and the others above fail at V by
  their later legs, measured).

#### Decisions

- **V-D1.** Decided: `lost-or-stolen` is listed right after `child`,
  before `procedure` (Build impact (1)'s "between `child` and `help`"
  holds; `procedure` stays the last verb, beside the procedure list `mr
  --help` prints after it). Consequence: `mr --help`'s command column
  widens to `lost-or-stolen`'s 14 characters (measured: no existing test
  pins the column). Row `fj3_flag_verb_listed`.
- **V-D2.** Decided: `--card` is J1's `common::ChainArgs`, flattened: one
  card per flag, its `CardString { mr1_only: true }` parser (clap refuses
  a value that is no `mr1` string at step 1, as for `decode` and
  `member`) (r1 M-13). Consequence: a second card typed after one
  `--card` is a positional `mr1` string of the positional card, refused
  at step 3 ("card 1: string 2 … is a single-string card, not a chunk").
  Row `fj3_flag_card_one_value`.
- **V-D3.** Decided: `--held`'s grammar: `none` in lower case; a list
  is the value split at `,`, each part `@` and a seat number as
  `Item::parse` reads one (the lead's D7: decimal, no leading zero, at
  most 255). An empty part (`@0,`), a space, a letter (`@B`), `NONE` or
  a number without `@` is no list: the value refusal, naming the value.
  Row `fj3_refuse_step2_order`.
- **V-D4.** Decided: step 2's not-an-item refusal names the first bad
  value among the plain values (in the order given), then among the
  `--destroyed` values (in the order given), as step 7 orders items;
  AT35 names the first `--destroyed` `@<i>` or `@<L>`; the both-forms
  refusal the first plain item that is also destroyed. Row
  `fj3_refuse_step2_order` (`--destroyed wrong1 wrong2` names `wrong2`).
- **V-D5.** Decided (r1 M-3): step 7 is item-major: each item in the
  order given (plain, then `--destroyed`), every bullet that applies to
  it, then each `--held` seat ascending, then `--root-letters`; the
  addendum bullet first over every item, as its text says ("first,
  before every bullet below"). Consequence: N `ms1@5 hot` gets the seat
  refusal and `hot ms1@5` AT79. Row `fj3_refuse_step7_order`.
- **V-D6.** Decided: AT33 on an addendum lists its hot seat as "@<h> hot
  (…)" when its live base card is given (read with `Chain::read_all`,
  which refuses nothing, since step 6 has not run), and as a cold seat by
  its letter when it is not (§5f *Seats and seeds of an ITEM*: its hot
  seat is its base card's "when that card is given"). Row
  `fj3_refuse_at33_addendum`.
- **V-D7.** Decided (r3 M-4): the retired-card warning prints no line for
  a seat ITEM or `--held` seat the positional card does not have (<L> is
  undefined there; step 7's seat refusal answers it), and no `hot` line
  when the positional card has no hot seat (AT79 answers it).
  Rows `fj3_retired_seat_warning`, `fj3_retired_hot_no_line`.
- **V-D8.** Decided: `mk1@<i>` is no seat ITEM (§5f's vocabulary: the
  hot-seat bullet's "a seat ITEM (`@<i>`, `ms1@<i>`, `signer@<i>`…)" and
  the addendum bullet's list name it apart): step 7 does not refuse it at
  the hot seat (TRACE `fj3_refuse_hot_seat_item`'s `mk1@2` leg, exit 0);
  past the card's seats it is refused with the seat refusal (J3-PLAN-OPEN
  Q2, option B: the erratum to step 7's seat bullet; V-Q1 below).
- **V-D9.** Decided (r2 M-7): a `--held` seat past the card's seats is
  refused with <item> `@<i>` (TRACE `fj3_refuse_seat_out_of_range`: "the
  same form for `@7`"); the retired-card warning, whose text says so,
  names it `--held @<i>`. Row `fj3_refuse_seat_out_of_range`.
- **V-D10.** Decided: step 6 prints, after the chain's warnings, the
  positional card's own warnings (`card.warnings`, as `decode`, `current`
  and `member` print them), then the retired-card warnings; no
  owner-policy warnings (§5f *The chain* lists the verb's warnings).
- **V-D11.** Decided: the verb's usage refusals go through one
  `Failure::usage` site, `lost_or_stolen::usage`, listed in
  `m12_fold_usage_error_closed_list` as `("lost_or_stolen.rs", "mr1")`.
- **V-D12.** Decided: `Run` and `Out` carry `#[allow(dead_code)]` (V
  reads three of `Run`'s fields), `sweep::older_epoch` too until step G
  calls it.
- **V-D13.** Decided: the four rows homed later pin their later lines by
  the spec's words: AT41 and AT45 counted by their openings ("Treat as
  stolen (recommended): ", "COMPROMISED SEAT @2 (letter F) "), the
  privacy form by its opening, AT44, AT40 and AT47's addendum line
  exactly, AT47's hot line by its opening up to "the stolen child's, ".
  Their full texts are O's, G's and S's rows'.

#### Candidate J3-PLAN-OPEN questions (decided)

- **V-Q1, decided** (J3-PLAN-OPEN Q2, option B; §3.2): an `mk1@<i>` item,
  plain or with `--destroyed`, naming no seat of the positional card is
  refused at step 7 with the seat refusal's text ("`mk1@7`: card <d> has
  no seat @7; its seats are …"), in step 7's item order (plan-owned
  erratum, §5f step 7). Consequence here: one more arm in `step7`'s item
  match (V2), `lost_text::no_such_seat`'s doc (V1), and the `mk1@7` legs
  of `fj3_refuse_seat_out_of_range` (R301); the typo no longer reaches
  the triage, which called the lost plate's seat "assumed safe".
- **Decided (J3-PLAN-OPEN Q7, option C+; §3.2): `--sibling <mr1>`.** The
  verb takes `--sibling` (clap `Vec<String>`, `value_name = "mr1"`,
  `value_parser = common::CardString { mr1_only: true, md1: false }`, so
  `mr lost-or-stolen --help` prints `--sibling <mr1>`); step 3 reads each
  value after the `--card` values, as `--card`'s are read, its refusal
  prefixed "sibling <k>: "; `Run::siblings` holds the cards, which only
  step S's letters read. Rows: `fj3_flag_sibling_values` (new, home V)
  and `fj3_flag_verb_listed`'s flag list. Help text: J3-W137.

#### Deferred minors

- **r1 M-1** (the *Invocation* sentence is false for an `@<i>` after
  `--held`): left Minor. The verb reads it as a held seat, as the same
  paragraph's `--held @0 @2` example says (J3-OPEN Q5); AT37 prints the
  held list, so the reading is visible; no text this step prints repeats
  the sentence. Spec wording, for the wording review.
- **r1 M-3** (step 7's order): decided, V-D5, row
  `fj3_refuse_step7_order`.
- **r1 M-4** (§7's exit-2 list omits "give the card's strings"): decided
  within the spec: §5f step 2 marks it usage, built exit 2 (row
  `fj3_refuse_no_card`); the §7 list stays as frozen (documentation
  Minor).
- **r1 M-7** (TRACE's fixture list omits S1P and HN1): fixed by
  `V-planowned.md`.
- **r1 M-13** (`--card`'s clap shape): decided, V-D2, row
  `fj3_flag_card_one_value`.
- **r1 N-3** (TRACE's header on J3-OPEN rows), **r1 N-4**
  (`mr-fold-j3-open-questions`' title): fixed by `V-planowned.md`.
- **r2 M-5**, step V's parts (re-runs of AT35's `ms1@1`, step 2's "give
  the card's strings and the items before it", AT86's and the hot-seat
  refusal's named forms): decided with row `fj3_refuse_remedies_run`,
  which also runs "give the card's strings"' command, AT79's
  `signer@<i>` and the seat refusal's list.
- **r2 M-7** (<item> for a `--held` seat out of range): decided, V-D9.
- **r3 M-4** (<L> undefined for a seat only the live chain has; no `hot`
  line on a retired card with no hot seat): decided, V-D7, rows
  `fj3_retired_seat_warning`, `fj3_retired_hot_no_line`.
- **r3 M-5**, its `--held` warning half: decided with row
  `fj3_retired_seat_warning` (the `--held @2` line, its order and its
  once).
- Re-graded: this step changes no spec text; none of the minors above is
  now Critical or Important. Found while building (Minor, not filed):
  AT86's first form ends "or the hot device as `hot`" also on a card with
  no hot seat, where `hot` then meets AT79 (fails closed, names the way
  on: `signer@<i>`).

#### New wordings

No printed text of this step is new but clap's help lines for the
verb's arguments (`mr lost-or-stolen --help`; the spec gives none), each
a `///` line of `LostOrStolenArgs` (V2), the positional's and
`--held`'s a `help = …` string (their `<i>` would be an HTML tag to
rustdoc): the positional "The card's mr1
strings, in the order of its chunks, and the ITEMs, in any order: root,
hot, card, journal, @<i>, ms1@<i>, signer@<i>, mk1@<i> (<i> a card seat
number), or the hot seat's parent by its letter as @<L>, ms1@<L> or
signer@<L>"; `--destroyed` "An item you know was destroyed (one ITEM per
flag; repeat the flag for each). Name an item lost, stolen, compromised
or of unknown fate plain, without this flag"; `--root-letters` "The
letters this set's roots made, as every line "root … made letters …" in
the kit notes of this set's cards gives them (letters B to P,
comma-separated); needed when `root` is named"; `--held` "The seats
whose seeds you hold now, as a plate or on a signer of yours (@<i>,@<j>,
seats of the positional card), or none. Reads every value up to the next
flag, and may be repeated"; `--height` "The tip's block height (`blocks`
in your node's `bitcoin-cli getblockchaininfo`); no tip check runs";
`--time` "The tip's median time past, unix seconds (`mediantime` in your
node's `bitcoin-cli getblockchaininfo`)" (`--card`'s and `--network`'s
are J1's and the global's). For `design/WORDING_REVIEW.md`. The toolkit
manual's verb entry (Build impact (11)) lists these flags with clap's
value names exactly: `--card <mr1>`, `--destroyed <ITEM>`,
`--root-letters <L,…>`, `--held <seats>...`, `--height <H>`, `--time
<T>`.

#### Not covered

- Steps O, G, S, H, K and P's lines (stubs here); the four later-homed
  rows' later legs.
- Sections M and L were not in this section's base: measured on
  `2abac883` + V alone; L's `analyse` is the lead's stub here (it returns
  `Analysis::default()`), so a panic or slowness in L's `analyse` on
  these fixtures is not measured.
- The mutations not run (listed "not run" above); the clap help text's
  wording beyond the flags' presence.
- `card.warnings` (V-D10) has no row: no fixture of this section reads
  with a coin-type or §4 warning.
- CI's macOS job; the toolkit manual (Build impact (11), not this step).

#### Machine checks (run by this section's author)

On `/scratch/code/shibboleth/mr-j3-sec-V2`, a scratch worktree of
`2abac883` (toolchain 1.85.0, clippy 0.1.85, `MR_REQUIRE_TOOLS=1`,
`CARGO_BUILD_JOBS=4`), every block applied from the parts files:

- Plan-owned: `part_v` (`V-planowned.md`) through `planowned.py`'s
  `rep`/`rep_in_entry`: `part_v applied`; `grep -c '| FJ3 | fj3_'
  design/TRACE_mr_v0_1.md` 112 → 125; `python3
  scripts/trace-quote-check.py`: `4077 rows with a Quote column: 3456
  quote spec text, 621 cite none; 192 rows with a quote the spec does not
  hold (194 pieces: 0 new, 194 allowlisted); 0 stale allowlist entries;
  0 unparsed` (exit 0), the same after E300.
- RED: `plan-edits.py V-red.md --step R --check`: `plan-edits: all 3
  edit(s) of step R apply`; `--step R`: `applied 3 edit(s) of step R to 2
  file(s)`; `--step E`: `applied 1 edit(s) of step E to 1 file(s)`; `grep
  -c '^fn fj3_' crates/mr-cli/tests/fj3_los.rs` 41; fmt 0; clippy 0;
  `Summary [  95.186s] 4053 tests run: 4012 passed, 41 failed, 35
  skipped`: the 41 failures are exactly this section's 41 rows (`grep`
  of the FAIL lines: every one in `fj3_los::`, none passing), the base's
  4012 all pass.
- GREEN: `mkdir`/`touch` as the run block, `plan-edits.py V-green.md
  --step V`: `plan-edits: applied 11 edit(s) of step V to 9 file(s)`;
  `build exit 0`, `fmt exit 0`, `clippy exit 0`, `doctest exit 0`,
  `nextest exit 100`, `Summary [ 146.351s] 4053 tests run: 4049 passed,
  4 failed, 35 skipped`, the four failures `fj3_addendum_needs_base`,
  `fj3_flag_destroyed_one_value`, `fj3_refuse_both_forms`,
  `fj3_retired_hot_warning` (homed S, G, O, S); `trace-quote exit 0`;
  `sec-check.py V target/gate/V.log V`: `rows homed at or before V that
  fail: none`, `other failing tests: none`, `later rows failing: 4`,
  `section V: 28 rows in the table, 28 ran`, `step-ok`. rustdoc: exit 101
  as applied, its one error `lost_text.rs:4:32` (the skeleton's `<X>`);
  exit 0 with that line's `<X>` in backticks.
- Each applied file equals the section's development commit
  (`/scratch/code/shibboleth/mr-j3-sec-V` `2f5e0db3`; `cmp` of
  `lost_or_stolen.rs`, `triage.rs`, `main.rs`, `lost_text.rs`,
  `fj3_los.rs`: same).
- Mutations (`mutate.py`, one at a time on the development worktree,
  `cargo nextest run -p mr-cli -E 'test(/fj3_/)'`, the four later rows
  not counted): 37 run, 36 killed (named per row under *Rows homed
  here*); M27c (the item lists not made once) killed by nothing at V:
  `Report::warn` already prints a repeated warning once, and the lists'
  "each once" is first seen by O's `fj3_refuse_both_forms`.
- Measured outputs the rows pin: `mr lost-or-stolen --help` lists the
  seven flags with the value names above; clap's texts "error: the
  following required arguments were not provided:" / "  --height <H>",
  "error: unexpected argument '--accept-tip' found", "error: a value is
  required for '--held <seats>...' but none was supplied", "error:
  invalid value for '--root-letters <L,…>' at position 8 (not echoed):
  give root letters B to P, comma-separated"; X0 = J, X1 = F, Y0 = G
  (`hot_letters()`).
- Checker note: `sec-check.py` prints `step-ok` with `0 ran` when the
  test build fails (no FAIL line is written): read its "ran" count, or
  the Summary line, with it.
