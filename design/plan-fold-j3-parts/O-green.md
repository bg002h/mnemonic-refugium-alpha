### Step 5: GREEN O, the verdict and the plain-item lines (letter O)

#### Items

- Build impact **(4)** of spec "Fold J, slice J3" (FOLLOWUPS
  `mr-fold-j3-build` (4), `owed-to-build`), these parts: AT38 and AT39
  (J3-OPEN Q3, option D, the oldest deposit's case: AT38's <spend>, no
  old-deposit clause), AT40, the sweep order line, AT41 (review r1 I-3:
  its empty-<list> form), AT42 (r1 I-2; J3-OPEN-R1 Q1, option A: the `hot`
  same-child form only when <P>'s seed has a carrier left and is not
  compromised, else the successor's-new-hot-child form), the privacy
  form, AT45, AT46's plain line (r1 I-3: its seats clause left out for an
  empty <list>; r2 I-4: its empty-<ids> form), AT49 and AT51: §5f *The
  triage, in this order*, items 4, 6, 7, 8, 9 (AT45, AT46's plain line),
  11 and 12's AT51, with the conventions <shape>, <what>, <ids>,
  <letters> and <spend>, and Q1's *Paths* sentence (every seat and letter
  printed is a card seat's: this step prints only what `lost::Analysis`
  gives, already in card seats). Rows `fj3_verdict_*`, `fj3_out_*` (but
  `fj3_out_at36`, `fj3_out_at37`, `fj3_out_at37_ascending_once`, V's, and
  `fj3_out_at49_at50_at51`, homed G), `fj3_held_values`,
  `fj3_compute_same_seed_across_cards`, `fj3_compute_hot_child_match`,
  `fj3_at42_hot_successor_child`; V's `fj3_refuse_both_forms` (homed O:
  "AT41 and AT45 print once"). Line (4) closes with step G (its last
  rows: AT43, AT44, AT46's destroyed form and AT50).
- Line (3)'s rows homed here: `fj3_compute_same_seed_across_cards` and
  `fj3_compute_hot_child_match` (they print step L's computation through
  this step's sweep order line).
- Deferred minors (each under *Deferred minors*): r1 M-5 (pinned by a
  row, left Minor), M-14, N-5 and the ungraded design concern (left
  Minor or the owner's), r2 N-1 (decided, row), `mr-fold-j3-at46-as-counted`
  (nothing to do here).

#### What exists (at `c54b294f`; resolved by grep)

- `crates/mr-cli/src/lost_or_stolen/triage.rs`: `lines` :10 calls, in
  §5f's order, `verdict::verdict` :15, `gone::at43` :16, `gone::at44`,
  `verdict::at40` :18, `verdict::sweep_order` :19, `verdict::at41_at42`
  :20, `verdict::at45_at46` :21, `gone::at46` :22 (AT46's destroyed form,
  step G), `succ::at47` :23, `sweep::at48`, `verdict::at49` :25,
  `gone::at50` :26, `verdict::at51` :27. This step never edits it.
- `crates/mr-cli/src/lost_or_stolen/verdict.rs` (V's edit V4): the seven
  stubs `verdict` :9, `at40` :14, `sweep_order` :19, `at41_at42` :24,
  `at45_at46` :29, `at49` :34, `at51` :39, each `let _ = (run, out);`.
- `crates/mr-cli/src/lost_or_stolen.rs`: `Run` :72 (`cards` :75, `plain`
  :82, `destroyed`, `tip`, `analysis` :99; `Run::input` :105), `Out` :122
  with `Out::push`.
- `crates/mr-codec/src/lost.rs` (step L): `Analysis` :187 (`sweep_order`
  :208, `live_base` :212, `live_cards` :216, `live_hot` :218,
  `live_compromised` :223, `Analysis::live_letter` :761), `CardAnalysis`
  (`copy` :243, `thief` :247, `shape_seats` :250, `compromised` :252,
  `thief_openings` :256, `hot_parent_compromised` :280,
  `hot_parent_no_carrier` :283), `SeedKey::fills` :316, `Form` :826,
  `Opening` :844 (`signers` :864, `wait_zero` :921), `seed_key` :1076;
  `Item::is_privacy`, `Item::seat_ref`.
- `crates/mr-codec/src/lost_text.rs`: 174 lines, V's section last
  (`AT37_NONE`); this step appends its own.
- `mr_codec::tip::format_date` (`tip.rs` :308), `tip::fmt_int` (:360);
  `mr_codec::seeds::and_list` (`seeds.rs` :1378: "1", "1 and 2", "1, 2
  and 3", §5d's list join); `Card::digest` (`card.rs` :1017, `to_hex`),
  `Card::card_seats` (:1069, `xpubs` :774), `CardShape::display_hex`
  (:1148, the 8 hex digits `decode` prints as "(id …)").

#### What to build

Two edit blocks. **O1** appends this step's texts to `lost_text.rs` under
"// ---- step O: the verdict and the plain-item lines ----"; **O2**
replaces V's stub file `verdict.rs` whole. No other file. `triage.rs`,
`lost_or_stolen.rs`, `lost.rs` and every other section's file are not
touched; this step adds nothing to `lost.rs`.

**O-1. The texts (O1).** Every printed text is §5f's, as a pure `pub fn`
or `pub const` with a `///` line citing its paragraph; no "mr: ", no
"warning: ". The words and forms:

- `item_words(item, letter)`: <what> per item: `root` "the root plate",
  `@<i>` "seed <L>", `ms1@<i>` "the ms1 plate of <L>", `signer@<i>` "the
  signer holding <L>", `hot` "the hot device", `mk1@<i>` "an mk1 plate of
  seat @<i>", `card` "a card copy", `journal` "the journal"; the letter
  forms as the seat forms (the caller gives the letter: the positional
  card's seat's, or the item's own).
- `or_join(words)`: " or " between every two (AT38, AT39: "x or y or z").
  Every other <what>, <ids>, <letters>, <list> and <seats> is joined by
  `seeds::and_list` ("x, y and z").
- `shape_name(k, digest)`: "shape <k>", or "shape <k> of card <d>";
  `shape_name_cap`: the same with "Shape".
- The opening forms (§5f *Paths*): `abs_text` "height <h>" (the height
  with thousands separators, `tip::fmt_int`, as the tip line writes one)
  or "time <t> (≈ <date>)" (<t> with thousands separators, <date>
  `tip::format_date`; decision O-D4); `rel_text` "<n> blocks after each
  deposit" or "<d> days after each deposit" (n and d bare, as TRACE's
  "52560 blocks"); `until_text` (`Now` "now", `Relative` the relative
  part, `Absolute` the absolute part, `Both` "<abs>, and <rel>");
  `opening_text` (`Absolute`, `Both`: "at " then the until form; `Now`,
  `Relative`: the until form).
- `spend_old(shape, rel)`: "every deposit to <shape> older than <n>
  blocks" (time: "older than <d> days"); `threshold(letters)`: "<L> alone
  meets its threshold" for one letter, else "<letters> together meet its
  threshold".
- `at38`, `at38_also`, `at38_opens`, `at39_until`, `at39`, `at40`,
  `sweep_order`, `at41`, `at41_no_successor`, `at42` with its forms
  `at42_plate`, `at42_signer`, `at42_hot_same_child`, `at42_hot_successor`,
  `AT42_ROOT`, `AT42_NOTHING_MOVES`; the privacy form `privacy(what,
  exposed, seats)` with `EXPOSED_CARD`, `EXPOSED_CARD_PUBKEYS`,
  `exposed_mk1(i)`, `EXPOSED_JOURNAL`; `at45`, `at46_plain(what, seats,
  ids)`, `AT49`, `at51`: each §5f's sentence, its <x> as arguments (O1
  gives every literal).
- `at46_plain`: "journal: DATE: <what> reported missing or taken; treated
  as stolen (or: not treated as stolen, because REASON)", then "; seats
  <list> compromised" when `seats` is `Some`, then "; shapes <ids>
  stopped" when `ids` is `Some` (decision O-D5).
- `privacy`: "This is privacy only: whoever holds <what> sees <exposed>;
  no key that spends is exposed.", then, when `seats` is `Some`, " Optionally
  make a successor with new rounds for seats <seats>: see `mr procedure
  a-card-copy-or-an-mk1-plate-copy-is-lost-or-stolen`".

**O-2. The lines (O2).** `verdict.rs`'s seven functions, each a no-op
when its condition fails, read only `run.cards`, `run.plain`,
`run.destroyed`, `run.tip`, `run.input()` and `run.analysis` (written
`a` below):

1. `verdict`: nothing unless a plain item is given. <what> = `or_join` of
   the plain items' words, in the order given. The shapes `T_c` has an
   opening on are the sweep order's `(c, k)` whose
   `a.cards[c].thief_openings[k]` is `Some`, in the sweep order. If one has
   `wait_zero()`: the first such prints `at38(<what>, <spend>, <threshold>,
   <shape>)`; each further wait-0 one, in the sweep order,
   `at38_also(<what>, <spend>, <threshold>)`; then each one with wait above
   0, in the sweep order, `at38_opens(<Shape>, opening_text(form))`.
   <spend> is `spend_old(<shape>, r)` for `Form::Relative(r)`, else
   <shape>. <threshold> is `threshold` over the opening's `signers` (the
   smallest set, ties to the lowest seats: step L's), each seat's letter
   `cards[c].seat_letters` (the hot seat's: its child letter). Else, if
   one has an opening: the first prints `at39_until(<what>,
   until_text(form), <shape>)`. Else `at39(<what>)`.
2. `at40`: <P> is (i) the live base card's hot entry's parent when
   `a.live_base` is `Some(b)`, `a.cards[b].hot` is `Some(h)`,
   `a.cards[b].hot_parent_compromised` holds and `h.seat` is in
   `a.live_compromised`; else (ii) `a.cards[0].hot`'s parent when `hot` is
   a plain item (the positional card's hot entry: an addendum's is its
   base's); else no line. One line, `at40(<P>)` (decision O-D3).
3. `sweep_order`: when `a.sweep_order` is not empty, `sweep_order` over
   each `(c, k)` as <shape>, in its order, joined by `and_list`.
4. `at41_at42`: nothing unless a plain item is given. When every plain
   item `is_privacy()`: the privacy form; else, when
   `a.live_compromised` is empty, `at41_no_successor(<ids>, <what>)`
   (<what> the plain items' words joined by `and_list`), else `at41(<ids>,
   <list>)`. <ids> (AT41's and AT46's): every compromised shape's
   `display_hex`, over `a.cards` in the cards' order then
   `CardAnalysis::compromised`'s (ascending) order, each id once at its
   first place (decision O-D2). <list>: `a.live_compromised` ascending,
   each "@<i>" (decision O-D10). Then, for each plain item in the order
   given, `at42(<item's words>, <form>)`: `@<i>`, `ms1@<i>` (and their
   letter forms) `at42_plate(<L>)`; `signer@` `at42_signer(<L>)`; `hot`
   `at42_hot_same_child(<P>)` when `a.cards[0].hot_parent_no_carrier` and
   `a.cards[0].hot_parent_compromised` are both false, else
   `at42_hot_successor(<P>)`, <P> `a.cards[0].hot`'s parent (decision
   O-D11); `root` `AT42_ROOT`; `mk1@`, `card`, `journal`
   `AT42_NOTHING_MOVES`.
5. The privacy form: over the plain items in the order given, <exposed>
   `EXPOSED_CARD_PUBKEYS` for `card` when the positional card carries the
   Pubkeys TLV (`card_seats().xpubs` has an entry), else `EXPOSED_CARD`;
   `exposed_mk1(i)`; `EXPOSED_JOURNAL`; joined by `and_list`. <seats>: each
   `mk1@<i>`'s i, and every card seat of the positional card for `card`
   on a Pubkeys card, ascending, each once; `None` when empty (decision
   O-D7). <what> by `and_list`.
6. `at45_at46`: nothing unless a plain item is given. For each seat `i` of
   `a.live_compromised`, ascending: `at45(i, <L>, <date>, <ids>)`, <L>
   `a.live_letter(&run.input(), i)`, <date> `tip::format_date(run.tip.time)`,
   <ids> (decision O-D8): over every card `c` given but a copy, the seats
   `S_c` = (the hot seat when `i` is the live chain's hot seat
   `a.live_hot`'s: `a.cards[c].hot`'s seat; else the seats the seed of
   `i` fills on `c`, `seed_key(<the first live card that has seat i>,
   Seat(i)).fills(&cards[c], a.cards[c].hot)`) within `a.cards[c].thief`;
   the shapes `k` of `c` whose `shape_seats[k]` meet `S_c`; their ids in
   the cards' order then shape order, each once. Then `at46_plain(<what>
   by `and_list`, <list> or `None` when `a.live_compromised` is empty, AT41's
   <ids> or `None` when there are none)`.
7. `at49`: `AT49` when a plain item is given.
8. `at51`: always, `at51(<what>)`, <what> every item's words, the plain
   items in the order given then the `--destroyed` items in the order
   given (decision O-D9), by `and_list`.

<shape> is `shape_name(k, None)` on a run given one card value and
`shape_name(k, Some(<card c's digest, to_hex>))` on a run given more
(`run.cards.len() > 1`: decision O-D1). Every edge case is decided here
or under *Decisions*; the implementer chooses nothing.

#### Rows homed here

Every row is in `crates/mr-cli/tests/fj3_los.rs` (R401). "Kills" names
the one-line mutation of this step's code (O1 or O2) each row kills, as
measured (*Mutations*, below: M-O1 … M-O47, each run against every row
below; the column names the mutations under which that row fails, the
first with its text).

| Row | What makes it pass | The one-line mutation it kills |
|---|---|---|
| `fj3_verdict_at39_no_opening` | `verdict`'s `at39` (no opening), after AT37 | M-O38 (AT39's no-opening form dropped) |
| `fj3_verdict_at38_one_letter` | `at38`; `threshold`'s one-letter form; `sweep_order` | M-O2 (`threshold`'s one-letter arm reads "<L> together meet its threshold"); also M-O14, M-O44 |
| `fj3_verdict_at38_two_items` | `or_join`; `at38_also`; `spend_old` | M-O1 (`verdict`'s <what> joined by `and_list`, not `or_join`); also M-O2, M-O3, M-O4, M-O14 |
| `fj3_verdict_relative_clause` | `spend_old` in `at38` | M-O2 (`threshold`'s one-letter arm reads "<L> together meet its threshold"); also M-O3, M-O4, M-O14, M-O44 |
| `fj3_verdict_relative_before_absolute` | `at38_opens` with `opening_text` | M-O2 (`threshold`'s one-letter arm reads "<L> together meet its threshold"); also M-O3, M-O4, M-O5, M-O6, M-O14, M-O44 |
| `fj3_verdict_sweep_order_now_first` | the sweep order's first shape in `at38` | M-O1 (`verdict`'s <what> joined by `and_list`, not `or_join`); also M-O2, M-O3, M-O4, M-O14, M-O44 |
| `fj3_verdict_at40` | `at40`'s two triggers and its silence | M-O2 (`threshold`'s one-letter arm reads "<L> together meet its threshold"); also M-O11, M-O12, M-O13, M-O14, M-O44 |
| `fj3_verdict_root` | `at38` on `root` | M-O2 (`threshold`'s one-letter arm reads "<L> together meet its threshold") |
| `fj3_held_values` | `at39`'s <what> (no item `@1`) | M-O38 (AT39's no-opening form dropped) |
| `fj3_out_at41_at42` | `at41`, then `at42_plate` | M-O22 (AT42's `@<i>`/`ms1@<i>` given the `signer@` form) |
| `fj3_out_at42_forms` | `at42_signer`, `at42_hot_same_child`, `AT42_ROOT` | M-O39 (AT42's `root` form replaced by "nothing moves"); also M-O40, M-O43 |
| `fj3_out_privacy_only` | the privacy form, `None` seats; `at46_plain`'s empty <ids> | M-O18 (the privacy form's <seats> never `None`); also M-O29, M-O30, M-O42 |
| `fj3_out_at45_at46` | `at45`, then `at46_plain` | M-O34 (AT45's <date> from `--height`) |
| `fj3_compute_same_seed_across_cards` | `sweep_order` with <shape> "of card <d>" | M-O14 (the sweep order line joined by ", " only); also M-O15 |
| `fj3_compute_hot_child_match` | step L's `same_child`, printed by `at38` and `sweep_order` | M-O2 (`threshold`'s one-letter arm reads "<L> together meet its threshold"); also M-O15, M-O44 |
| `fj3_at42_hot_successor_child` | `at42`'s `hot` forms by both inputs | M-O23 (AT42's `hot` form without the compromised input); also M-O24, M-O43 |
| `fj3_refuse_both_forms` (V's) | AT41 and AT45 once for `ms1@2 ms1@2` | V's row: its second leg needs this step's AT41 and AT45, each once (V's mutation M27c, the item lists not deduplicated, fails it here) |
| `fj3_verdict_letters_tie` (new) | `at38`'s <letters> (B and C), `or_join` of three | M-O1 (`verdict`'s <what> joined by `and_list`, not `or_join`); also M-O2 |
| `fj3_verdict_opening_forms` (new) | every until and opening form, `spend_old`'s days | M-O2 (`threshold`'s one-letter arm reads "<L> together meet its threshold"); also M-O3, M-O4, M-O5, M-O6, M-O7, M-O8, M-O9, M-O10, M-O44 |
| `fj3_verdict_sweep_order_ties` (new) | `at38_also` over the sweep order across two cards | M-O2 (`threshold`'s one-letter arm reads "<L> together meet its threshold"); also M-O14, M-O15 |
| `fj3_verdict_at40_forms` (new) | `at40` by a letter item; one line for two triggers; its place | M-O2 (`threshold`'s one-letter arm reads "<L> together meet its threshold"); also M-O11, M-O13, M-O14, M-O36 |
| `fj3_out_list_joins` (new) | `and_list` in AT41, AT46, AT51 | M-O45 (AT46's <what> joined by " or "); also M-O46, M-O47 |
| `fj3_out_two_compromised_seats` (new) | AT45 ascending, its <ids> per seat; "@0 and @2" | M-O26 (AT45's lines descending); also M-O27, M-O34, M-O45, M-O47 |
| `fj3_out_privacy_forms` (new) | the Pubkeys form and its seats; three <exposed> | M-O17 (the Pubkeys test dropped (`pubkeys = false`)); also M-O25, M-O42 |
| `fj3_out_at45_two_cards` (new) | <ids> across cards, each once; the hot seat's <ids> | M-O20 (<ids> not deduplicated); also M-O21, M-O27, M-O28, M-O34, M-O47 |
| `fj3_out_at46_clauses` (new) | `at46_plain`'s three forms; AT41's empty-<list> form | M-O19 (AT41's empty-<list> form never taken); also M-O21, M-O29, M-O30 |
| `fj3_out_at42_root_rerun` (new) | `AT42_ROOT`'s one backtick pair, run both ways | M-O33 (`verdict` without its plain-item guard); also M-O39 |
| `fj3_out_at42_item_kinds` (new) | AT42 per item in the order given; letter forms; the page runs | M-O16 (the privacy form when any (not every) plain item is privacy); also M-O22, M-O25, M-O40 |
| `fj3_out_o_order` (new) | the order of step O's lines; AT51 last | M-O11 (AT40's parent trigger dropped); also M-O26 |
| `fj3_out_plain_and_destroyed_words` (new) | each plain-item line's guard; AT51's destroyed words; <list> without gone seats | M-O31 (AT49 without a plain item too); also M-O32, M-O33, M-O35, M-O38, M-O46 |

Mutations (each one line of this step's code, its own build and run of
every row above, by `mutate.py` in the section author's scratch; the
file restored after each):

| Mutation (one line of O1 or O2) | Rows that fail under it (measured) |
|---|---|
| M-O1: `verdict`'s <what> joined by `and_list`, not `or_join` | fj3_verdict_at38_two_items, fj3_verdict_letters_tie, fj3_verdict_sweep_order_now_first |
| M-O2: `threshold`'s one-letter arm reads "<L> together meet its threshold" | fj3_compute_hot_child_match, fj3_verdict_at38_one_letter, fj3_verdict_at38_two_items, fj3_verdict_at40, fj3_verdict_at40_forms, fj3_verdict_letters_tie, fj3_verdict_opening_forms, fj3_verdict_relative_before_absolute, fj3_verdict_relative_clause, fj3_verdict_root, fj3_verdict_sweep_order_now_first, fj3_verdict_sweep_order_ties |
| M-O3: a wait-0 opening read as an emergency only when `Form::Now` (now to old deposits dropped) | fj3_verdict_at38_two_items, fj3_verdict_opening_forms, fj3_verdict_relative_before_absolute, fj3_verdict_relative_clause, fj3_verdict_sweep_order_now_first |
| M-O4: <spend> without the old-deposit form (`Form::Relative` printed as <shape>) | fj3_verdict_at38_two_items, fj3_verdict_opening_forms, fj3_verdict_relative_before_absolute, fj3_verdict_relative_clause, fj3_verdict_sweep_order_now_first |
| M-O5: AT38's "<Shape> opens to them" lines dropped | fj3_verdict_opening_forms, fj3_verdict_relative_before_absolute |
| M-O6: `opening_text` without "at " | fj3_verdict_opening_forms, fj3_verdict_relative_before_absolute |
| M-O7: `until_text`'s `Both` without its relative part | fj3_verdict_opening_forms |
| M-O8: `abs_text`'s time form dated from 0 | fj3_verdict_opening_forms |
| M-O9: `spend_old`'s time form in "blocks" | fj3_verdict_opening_forms |
| M-O10: AT39's until form never taken | fj3_verdict_opening_forms |
| M-O11: AT40's parent trigger dropped | fj3_out_o_order, fj3_verdict_at40, fj3_verdict_at40_forms |
| M-O12: AT40's `hot` trigger read from `root` | fj3_verdict_at40 |
| M-O13: AT40's <P> from the live hot entry's child letter | fj3_verdict_at40, fj3_verdict_at40_forms |
| M-O14: the sweep order line joined by ", " only | fj3_compute_same_seed_across_cards, fj3_verdict_at38_one_letter, fj3_verdict_at38_two_items, fj3_verdict_at40, fj3_verdict_at40_forms, fj3_verdict_relative_before_absolute, fj3_verdict_relative_clause, fj3_verdict_sweep_order_now_first, fj3_verdict_sweep_order_ties |
| M-O15: <shape> "of card <d>" only above two cards | fj3_compute_hot_child_match, fj3_compute_same_seed_across_cards, fj3_verdict_sweep_order_ties |
| M-O16: the privacy form when any (not every) plain item is privacy | fj3_out_at42_item_kinds |
| M-O17: the Pubkeys test dropped (`pubkeys = false`) | fj3_out_privacy_forms |
| M-O18: the privacy form's <seats> never `None` | fj3_out_privacy_only |
| M-O19: AT41's empty-<list> form never taken | fj3_out_at46_clauses |
| M-O20: <ids> not deduplicated | fj3_out_at45_two_cards |
| M-O21: AT41's and AT46's <ids> from the live cards only | fj3_out_at45_two_cards, fj3_out_at46_clauses |
| M-O22: AT42's `@<i>`/`ms1@<i>` given the `signer@` form | fj3_out_at41_at42, fj3_out_at42_item_kinds |
| M-O23: AT42's `hot` form without the compromised input | fj3_at42_hot_successor_child |
| M-O24: AT42's `hot` form without the carrier input | fj3_at42_hot_successor_child |
| M-O25: AT42's lines in reverse order | fj3_out_at42_item_kinds, fj3_out_privacy_forms |
| M-O26: AT45's lines descending | fj3_out_o_order, fj3_out_two_compromised_seats |
| M-O27: AT45's <ids> = AT41's <ids> | fj3_out_at45_two_cards, fj3_out_two_compromised_seats |
| M-O28: AT45's hot seat read by its seed (`hot = false`) | fj3_out_at45_two_cards |
| M-O29: AT46's seats clause always | fj3_out_at46_clauses, fj3_out_privacy_only |
| M-O30: AT46's ids clause always | fj3_out_at46_clauses, fj3_out_privacy_only |
| M-O31: AT49 without a plain item too | fj3_out_plain_and_destroyed_words |
| M-O32: AT51 without the `--destroyed` items | fj3_out_plain_and_destroyed_words |
| M-O33: `verdict` without its plain-item guard | fj3_out_at42_root_rerun, fj3_out_plain_and_destroyed_words |
| M-O34: AT45's <date> from `--height` | fj3_out_at45_at46, fj3_out_at45_two_cards, fj3_out_two_compromised_seats |
| M-O35: AT41's <list> from <R> (`replaced`) | fj3_out_plain_and_destroyed_words |
| M-O36: AT40 once per trigger | fj3_verdict_at40_forms |
| M-O37: <letters> read from the positional card's seat map | **survives** (see *Not covered*) |
| M-O38: AT39's no-opening form dropped | fj3_held_values, fj3_out_plain_and_destroyed_words, fj3_verdict_at39_no_opening |
| M-O39: AT42's `root` form replaced by "nothing moves" | fj3_out_at42_forms, fj3_out_at42_root_rerun |
| M-O40: AT42's `signer@` form with a fixed letter | fj3_out_at42_forms, fj3_out_at42_item_kinds |
| M-O41: AT45's <L> from the positional card | **survives** (see *Not covered*) |
| M-O42: the privacy form's `mk1@<i>` seat read as @0 | fj3_out_privacy_forms, fj3_out_privacy_only |
| M-O43: AT42's `hot` <P> from the child letter | fj3_at42_hot_successor_child, fj3_out_at42_forms |
| M-O44: AT38's "Sweep <shape> first" naming shape 0 | fj3_compute_hot_child_match, fj3_verdict_at38_one_letter, fj3_verdict_at40, fj3_verdict_opening_forms, fj3_verdict_relative_before_absolute, fj3_verdict_relative_clause, fj3_verdict_sweep_order_now_first |
| M-O45: AT46's <what> joined by " or " | fj3_out_list_joins, fj3_out_two_compromised_seats |
| M-O46: AT51's <what> joined by " or " | fj3_out_list_joins, fj3_out_plain_and_destroyed_words |
| M-O47: AT41's <ids> joined by ", " only | fj3_out_at45_two_cards, fj3_out_list_joins, fj3_out_two_compromised_seats |

#### The edits of step 5 (letter O)

#### Edit O1: `crates/mr-codec/src/lost_text.rs` (append)

````rust

// ---- step O: the verdict and the plain-item lines ----

/// §5f *The triage*, \<what\>: one item's words. `letter` is the seed's
/// letter (a capital) for `@<i>`, `ms1@<i>`, `signer@<i>` and their letter
/// forms, and is not read for any other item.
pub fn item_words(item: &crate::lost::Item, letter: char) -> String {
    use crate::lost::Item;
    match item {
        Item::Root => "the root plate".to_owned(),
        Item::Seed(_) => format!("seed {letter}"),
        Item::Ms1(_) => format!("the ms1 plate of {letter}"),
        Item::Signer(_) => format!("the signer holding {letter}"),
        Item::Hot => "the hot device".to_owned(),
        Item::Mk1(i) => format!("an mk1 plate of seat @{i}"),
        Item::Card => "a card copy".to_owned(),
        Item::Journal => "the journal".to_owned(),
    }
}

/// §5f *The triage*: \<what\> in AT38 and AT39, the items' words joined by
/// " or ".
pub fn or_join(words: &[String]) -> String {
    words.join(" or ")
}

/// §5f *The triage*, \<shape\>: "shape \<k\>" on a run given one card, "shape
/// \<k\> of card \<d\>" on a run given several (`digest` the card's digest).
pub fn shape_name(k: usize, digest: Option<&str>) -> String {
    match digest {
        Some(d) => format!("shape {k} of card {d}"),
        None => format!("shape {k}"),
    }
}

/// §5f *The triage*, item 4: \<Shape\>, \<shape\> with a capital S.
pub fn shape_name_cap(k: usize, digest: Option<&str>) -> String {
    match digest {
        Some(d) => format!("Shape {k} of card {d}"),
        None => format!("Shape {k}"),
    }
}

/// §5f *Paths*: an opening's absolute part without "at ": "height \<h\>"
/// (the height as the tip line writes one), or "time \<t\> (≈ \<date\>)".
pub fn abs_text(abs: &crate::lost::Abs) -> String {
    use crate::lost::Abs;
    match abs {
        Abs::Height(h) => format!("height {}", crate::tip::fmt_int(i128::from(*h))),
        Abs::Time(t) => format!(
            "time {} (≈ {})",
            crate::tip::fmt_int(i128::from(*t)),
            crate::tip::format_date(*t)
        ),
    }
}

/// §5f *Paths*: an opening's relative part: "\<n\> blocks after each
/// deposit", or "\<d\> days after each deposit" for a time lock.
pub fn rel_text(rel: &crate::lost::Rel) -> String {
    use crate::lost::Rel;
    match rel {
        Rel::Blocks(n) => format!("{n} blocks after each deposit"),
        Rel::Time { days, .. } => format!("{days} days after each deposit"),
    }
}

/// §5f *Paths*: an opening's **until** form ("height \<h\>", "\<n\> blocks
/// after each deposit", "height \<h\>, and \<n\> blocks after each deposit";
/// "now" for an opening that is now).
pub fn until_text(form: &crate::lost::Form) -> String {
    use crate::lost::Form;
    match form {
        Form::Now => "now".to_owned(),
        Form::Relative(r) => rel_text(r),
        Form::Absolute(a) => abs_text(a),
        Form::Both(a, r) => format!("{}, and {}", abs_text(a), rel_text(r)),
    }
}

/// §5f *Paths*: an **opening** ("now", "at height \<h\>", "\<n\> blocks after
/// each deposit", "at height \<h\>, and \<n\> blocks after each deposit", and
/// their time-axis forms).
pub fn opening_text(form: &crate::lost::Form) -> String {
    use crate::lost::Form;
    match form {
        Form::Absolute(_) | Form::Both(_, _) => format!("at {}", until_text(form)),
        Form::Now | Form::Relative(_) => until_text(form),
    }
}

/// §5f *The triage*, item 4, AT38's \<spend\> for an opening now to old
/// deposits: "every deposit to \<shape\> older than \<n\> blocks" (a time
/// lock: "older than \<d\> days").
pub fn spend_old(shape: &str, rel: &crate::lost::Rel) -> String {
    use crate::lost::Rel;
    match rel {
        Rel::Blocks(n) => format!("every deposit to {shape} older than {n} blocks"),
        Rel::Time { days, .. } => format!("every deposit to {shape} older than {days} days"),
    }
}

/// §5f *The triage*, item 4, AT38: "\<letters\> together meet its
/// threshold", or "\<L\> alone meets its threshold" for one letter
/// (`letters` capitals, ascending by seat).
pub fn threshold(letters: &[char]) -> String {
    match letters {
        [one] => format!("{one} alone meets its threshold"),
        _ => format!(
            "{} together meet its threshold",
            crate::seeds::and_list(letters)
        ),
    }
}

/// §5f *The triage*, item 4, AT38's first line (`threshold` from
/// [`threshold`]).
pub fn at38(what: &str, spend: &str, threshold: &str, shape: &str) -> String {
    format!(
        "EMERGENCY. Whoever holds {what} can spend {spend} now without anyone else: {threshold}. Sweep {shape} first."
    )
}

/// §5f *The triage*, item 4, AT38: each further shape on which `T_c`'s
/// opening has wait 0.
pub fn at38_also(what: &str, spend: &str, threshold: &str) -> String {
    format!("Whoever holds {what} can also spend {spend} now: {threshold}.")
}

/// §5f *The triage*, item 4, AT38: each other compromised shape on which
/// `T_c` has an opening (`shape_cap` from [`shape_name_cap`], `opening`
/// from [`opening_text`]).
pub fn at38_opens(shape_cap: &str, opening: &str) -> String {
    format!("{shape_cap} opens to them {opening}.")
}

/// §5f *The triage*, item 4, AT39 for the sweep order's first shape on
/// which `T_c` has an opening (`until` from [`until_text`]).
pub fn at39_until(what: &str, until: &str, shape: &str) -> String {
    format!(
        "Not an emergency today. Whoever holds {what} cannot spend any shape alone until {until} ({shape})."
    )
}

/// §5f *The triage*, item 4, AT39 when `T_c` has no opening on any shape.
pub fn at39(what: &str) -> String {
    format!("Not an emergency today. Whoever holds {what} cannot spend any shape alone.")
}

/// §5f *The triage*, item 6, AT40 (`parent` the hot entry's parent
/// letter).
pub fn at40(parent: char) -> String {
    format!("your hot wallet's seed is a child of {parent}: sweep it first; it needs no other key")
}

/// §5f *The triage*, item 7: the sweep order (`shapes` each compromised
/// shape, in the sweep order, joined as a list).
pub fn sweep_order(shapes: &str) -> String {
    format!("sweep order: {shapes}")
}

/// §5f *The triage*, item 8, AT41 (`ids` and `seats` joined as lists).
pub fn at41(ids: &str, seats: &str) -> String {
    format!(
        "Treat as stolen (recommended): take no address from shapes {ids}, label every copy of every card of this set (below), sweep in the order above, then make a successor replacing seats {seats}"
    )
}

/// §5f *The triage*, item 8, AT41 when its \<list\> is empty (review r1
/// I-3).
pub fn at41_no_successor(ids: &str, what: &str) -> String {
    format!(
        "Treat as stolen (recommended): take no address from shapes {ids} and sweep in the order above; no seat of the live chain uses {what}, so no successor is needed"
    )
}

/// §5f *The triage*, item 8, AT42: "If you are certain no one has
/// \<what\>: " followed by `then` (one of the AT42 forms below).
pub fn at42(what: &str, then: &str) -> String {
    format!("If you are certain no one has {what}: {then}")
}

/// §5f item 8, AT42's form for `ms1@<i>` or `@<i>` (and their letter
/// forms).
pub fn at42_plate(letter: char) -> String {
    format!(
        "engrave a new ms1 plate of {letter} from a signer that shows its words, or make a successor when convenient"
    )
}

/// §5f item 8, AT42's form for `signer@<i>` (and `signer@<L>`).
pub fn at42_signer(letter: char) -> String {
    format!(
        "restore a new signer from {letter}'s ms1 plate, or, if a root made {letter} (your kit notes' line \"root <n> made letters …\" lists {letter}), from the root plate on the offline computer: see `mr procedure restoring-from-the-root-plate`"
    )
}

/// §5f item 8, AT42's form for `hot` when \<P\>'s seed has a carrier left
/// and is not compromised.
pub fn at42_hot_same_child(parent: char) -> String {
    format!("set up the hot wallet again on a new device from {parent}'s same child")
}

/// §5f item 8, AT42's form for `hot` otherwise (review r1 I-2;
/// J3-OPEN-R1 Q1, option A).
pub fn at42_hot_successor(parent: char) -> String {
    format!(
        "set up the hot wallet on a new device from the successor's new hot child (below), never {parent}'s same child"
    )
}

/// §5f item 8, AT42's form for `root`.
pub const AT42_ROOT: &str = "keep the root plate as lost only if you saw it destroyed: then run again with `--destroyed root`, and act now";

/// §5f item 8, AT42's form for `mk1@<i>`, `card` or `journal`.
pub const AT42_NOTHING_MOVES: &str = "nothing moves; write it in the journal";

/// §5f item 8, the privacy form's \<exposed\> for `card` on a card without
/// the Pubkeys TLV.
pub const EXPOSED_CARD: &str = "the templates";

/// §5f item 8, the privacy form's \<exposed\> for `card` on a card carrying
/// the Pubkeys TLV.
pub const EXPOSED_CARD_PUBKEYS: &str =
    "the templates and every seat's xpub, so every address and balance";

/// §5f item 8, the privacy form's \<exposed\> for `mk1@<i>`.
pub fn exposed_mk1(i: u8) -> String {
    format!("seat @{i}'s xpub, and with a card every address and balance of the shapes that use it")
}

/// §5f item 8, the privacy form's \<exposed\> for `journal`.
pub const EXPOSED_JOURNAL: &str = "your kits and funds as you wrote them";

/// §5f item 8, the privacy form, in AT41's place when every plain item is
/// `mk1@<i>`, `card` or `journal`; `seats` the exposed seats joined as a
/// list, `None` for "none" (the sentence "Optionally …" then left out).
pub fn privacy(what: &str, exposed: &str, seats: Option<&str>) -> String {
    let head = format!(
        "This is privacy only: whoever holds {what} sees {exposed}; no key that spends is exposed."
    );
    match seats {
        Some(s) => format!(
            "{head} Optionally make a successor with new rounds for seats {s}: see `mr procedure a-card-copy-or-an-mk1-plate-copy-is-lost-or-stolen`"
        ),
        None => head,
    }
}

/// §5f *The triage*, item 9, AT45 (`date` YYYY-MM-DD, `ids` joined as a
/// list).
pub fn at45(i: u8, letter: char, date: &str, ids: &str) -> String {
    format!("COMPROMISED SEAT @{i} (letter {letter}) {date}: take no address from shapes {ids}")
}

/// §5f *The triage*, item 9, AT46's line for plain items: the clause "
/// seats \<list\> compromised;" left out for an empty \<list\> (`seats`
/// `None`; review r1 I-3), and "; shapes \<ids\> stopped" left out for an
/// empty \<ids\> (`ids` `None`; review r2 I-4).
pub fn at46_plain(what: &str, seats: Option<&str>, ids: Option<&str>) -> String {
    let mut s = format!(
        "journal: DATE: {what} reported missing or taken; treated as stolen (or: not treated as stolen, because REASON)"
    );
    if let Some(l) = seats {
        s.push_str(&format!("; seats {l} compromised"));
    }
    if let Some(i) = ids {
        s.push_str(&format!("; shapes {i} stopped"));
    }
    s
}

/// §5f *The triage*, item 11, AT49 (walk J-A5).
pub const AT49: &str = "Everything stored with a stolen item is suspect: name too, plain, every plate or signer that was at the same place. Never load a replacement seed on a signer that was there: set it aside, powered off, for inspection";

/// §5f *The triage*, item 12, AT51 (`what` every item's words, plain and
/// destroyed, joined as a list).
pub fn at51(what: &str) -> String {
    format!(
        "Was anything else stored with {what}? Name it too: plain if it is missing or may have been taken, with `--destroyed` if you know it was destroyed: `root`, `@<i>`, `ms1@<i>`, `signer@<i>`, `hot`, `mk1@<i>`, `card`, `journal`. Anything you do not name is assumed safe"
    )
}
````


#### Edit O2: `crates/mr-cli/src/lost_or_stolen/verdict.rs` (replace)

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


````rust
//! The verdict and the plain-item lines (step O): spec §5f *The triage, in
//! this order*, the verdict (AT38, AT39), AT40, the sweep order, AT41,
//! AT42, AT45, AT46, AT49 and AT51.

use std::collections::BTreeSet;

use super::{Out, Run};
use mr_codec::lost::{Form, Item, Opening, SeatRef};
use mr_codec::lost_text;
use mr_codec::seeds::and_list;

/// A letter as a capital.
fn cap(l: u8) -> char {
    mr_codec::header::letter_char(l)
}

/// The letter of seat `i` of card `c` (the hot seat's: its child letter,
/// as `Card::seat_letters` gives it).
fn seat_letter(run: &Run, c: usize, i: u8) -> char {
    cap(run.cards[c].seat_letters[usize::from(i)])
}

/// The letter a seat ITEM's \<L\> names: the positional card's seat's, or
/// the letter itself.
fn ref_letter(run: &Run, r: SeatRef) -> char {
    match r {
        SeatRef::Seat(i) => seat_letter(run, 0, i),
        SeatRef::Letter(l) => cap(l),
    }
}

/// An item's words (spec §5f *The triage*, \<what\>).
fn words(run: &Run, it: &Item) -> String {
    let letter = it.seat_ref().map_or('A', |r| ref_letter(run, r));
    lost_text::item_words(it, letter)
}

/// The plain items' words, in the order given.
fn plain_words(run: &Run) -> Vec<String> {
    run.plain.iter().map(|it| words(run, it)).collect()
}

/// \<shape\> for shape `k` of card `c`: "shape \<k\>" on a run given one card,
/// "shape \<k\> of card \<d\>" on a run given several (plan decision O-D1:
/// several card values, a copy included).
fn shape(run: &Run, c: usize, k: usize) -> String {
    let d = (run.cards.len() > 1).then(|| run.cards[c].digest().to_hex());
    lost_text::shape_name(k, d.as_deref())
}

/// \<Shape\>: [`shape`] with a capital S.
fn shape_cap(run: &Run, c: usize, k: usize) -> String {
    let d = (run.cards.len() > 1).then(|| run.cards[c].digest().to_hex());
    lost_text::shape_name_cap(k, d.as_deref())
}

/// \<letters\> of an opening on card `c`: its signers' letters, ascending
/// by seat.
fn letters(run: &Run, c: usize, o: &Opening) -> Vec<char> {
    o.signers.iter().map(|&j| seat_letter(run, c, j)).collect()
}

/// The display id of shape `k` of card `c`, as `decode` prints it.
fn display_id(run: &Run, c: usize, k: usize) -> String {
    run.cards[c]
        .shape(k)
        .map(|s| s.display_hex())
        .unwrap_or_default()
}

/// \<ids\> of the shapes `(c, k)`, in the order given, each once (plan
/// decision O-D2).
fn ids_of(run: &Run, shapes: impl IntoIterator<Item = (usize, usize)>) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    for (c, k) in shapes {
        let id = display_id(run, c, k);
        if !v.contains(&id) {
            v.push(id);
        }
    }
    v
}

/// AT41's and AT46's \<ids\>: every compromised shape's display id, each
/// once, in the cards' order then shape order.
fn compromised_ids(run: &Run) -> Vec<String> {
    let a = &run.analysis;
    ids_of(
        run,
        a.cards
            .iter()
            .enumerate()
            .flat_map(|(c, ca)| ca.compromised.iter().map(move |&k| (c, k))),
    )
}

/// AT41's, AT45's and AT46's \<list\>: the live chain's compromised seats,
/// ascending, each as `@<i>`.
fn seat_list(seats: &BTreeSet<u8>) -> String {
    let v: Vec<String> = seats.iter().map(|i| format!("@{i}")).collect();
    and_list(&v)
}

/// Step O: the verdict, leading (spec §5f *The triage*, item 4: AT38,
/// AT39), when a plain item is given.
pub(crate) fn verdict(run: &Run, out: &mut Out) {
    if run.plain.is_empty() {
        return;
    }
    let a = &run.analysis;
    let what = lost_text::or_join(&plain_words(run));
    // The compromised shapes `T_c` has an opening on, in the sweep order
    // (those with none are last in it).
    let open: Vec<(usize, usize, &Opening)> = a
        .sweep_order
        .iter()
        .filter_map(|&(c, k)| a.cards[c].thief_openings[k].as_ref().map(|o| (c, k, o)))
        .collect();
    let spend = |c: usize, k: usize, o: &Opening| match &o.form {
        Form::Relative(r) => lost_text::spend_old(&shape(run, c, k), r),
        _ => shape(run, c, k),
    };
    let mut zero = open.iter().filter(|(_, _, o)| o.wait_zero());
    if let Some(&(c, k, o)) = zero.next() {
        let t = lost_text::threshold(&letters(run, c, o));
        out.push(lost_text::at38(
            &what,
            &spend(c, k, o),
            &t,
            &shape(run, c, k),
        ));
        for &(c, k, o) in zero {
            let t = lost_text::threshold(&letters(run, c, o));
            out.push(lost_text::at38_also(&what, &spend(c, k, o), &t));
        }
        for &(c, k, o) in open.iter().filter(|(_, _, o)| !o.wait_zero()) {
            out.push(lost_text::at38_opens(
                &shape_cap(run, c, k),
                &lost_text::opening_text(&o.form),
            ));
        }
    } else if let Some(&(c, k, o)) = open.first() {
        out.push(lost_text::at39_until(
            &what,
            &lost_text::until_text(&o.form),
            &shape(run, c, k),
        ));
    } else {
        out.push(lost_text::at39(&what));
    }
}

/// Step O: AT40 (spec §5f *The triage*, item 6): the live chain's hot seat
/// is a compromised seat because its parent seed is compromised (\<P\> the
/// live chain's hot entry's parent), or `hot` is named plain (\<P\> the
/// positional card's hot entry's parent); one line (plan decision O-D3).
pub(crate) fn at40(run: &Run, out: &mut Out) {
    let a = &run.analysis;
    let live = a.live_base.and_then(|b| {
        let ca = &a.cards[b];
        ca.hot
            .filter(|h| ca.hot_parent_compromised && a.live_compromised.contains(&h.seat))
            .map(|h| h.entry.parent)
    });
    let plain_hot = run
        .plain
        .contains(&Item::Hot)
        .then(|| a.cards[0].hot.map(|h| h.entry.parent))
        .flatten();
    if let Some(p) = live.or(plain_hot) {
        out.push(lost_text::at40(cap(p)));
    }
}

/// Step O: the sweep order (spec §5f *The triage*, item 7), when a
/// compromised shape exists.
pub(crate) fn sweep_order(run: &Run, out: &mut Out) {
    let a = &run.analysis;
    if a.sweep_order.is_empty() {
        return;
    }
    let v: Vec<String> = a
        .sweep_order
        .iter()
        .map(|&(c, k)| shape(run, c, k))
        .collect();
    out.push(lost_text::sweep_order(&and_list(&v)));
}

/// The privacy form (spec §5f *The triage*, item 8), when every plain item
/// is `mk1@<i>`, `card` or `journal`.
fn privacy(run: &Run) -> String {
    let c0 = &run.cards[0];
    let pubkeys = c0.card_seats().xpubs.iter().any(Option::is_some);
    let mut exposed: Vec<String> = Vec::new();
    let mut seats: BTreeSet<u8> = BTreeSet::new();
    for it in &run.plain {
        match it {
            Item::Card if pubkeys => {
                exposed.push(lost_text::EXPOSED_CARD_PUBKEYS.to_owned());
                seats.extend((0..c0.seat_letters.len()).filter_map(|j| u8::try_from(j).ok()));
            }
            Item::Card => exposed.push(lost_text::EXPOSED_CARD.to_owned()),
            Item::Mk1(i) => {
                exposed.push(lost_text::exposed_mk1(*i));
                seats.insert(*i);
            }
            _ => exposed.push(lost_text::EXPOSED_JOURNAL.to_owned()),
        }
    }
    let list = (!seats.is_empty()).then(|| seat_list(&seats));
    lost_text::privacy(
        &and_list(&plain_words(run)),
        &and_list(&exposed),
        list.as_deref(),
    )
}

/// AT42's form for one plain item (spec §5f *The triage*, item 8).
fn at42_form(run: &Run, it: &Item) -> String {
    let a = &run.analysis;
    match it {
        Item::Seed(r) | Item::Ms1(r) => lost_text::at42_plate(ref_letter(run, *r)),
        Item::Signer(r) => lost_text::at42_signer(ref_letter(run, *r)),
        Item::Hot => {
            let ca = &a.cards[0];
            let p = ca.hot.map_or('A', |h| cap(h.entry.parent));
            if !ca.hot_parent_no_carrier && !ca.hot_parent_compromised {
                lost_text::at42_hot_same_child(p)
            } else {
                lost_text::at42_hot_successor(p)
            }
        }
        Item::Root => lost_text::AT42_ROOT.to_owned(),
        Item::Mk1(_) | Item::Card | Item::Journal => lost_text::AT42_NOTHING_MOVES.to_owned(),
    }
}

/// Step O: AT41, AT42 and the privacy form (spec §5f *The triage*, item
/// 8), for plain items: AT41 (or its empty-\<list\> form, or the privacy
/// form in its place), then one AT42 line per plain item, in the order
/// given.
pub(crate) fn at41_at42(run: &Run, out: &mut Out) {
    if run.plain.is_empty() {
        return;
    }
    let a = &run.analysis;
    if run.plain.iter().all(Item::is_privacy) {
        out.push(privacy(run));
    } else {
        let ids = and_list(&compromised_ids(run));
        if a.live_compromised.is_empty() {
            out.push(lost_text::at41_no_successor(
                &ids,
                &and_list(&plain_words(run)),
            ));
        } else {
            out.push(lost_text::at41(&ids, &seat_list(&a.live_compromised)));
        }
    }
    for it in &run.plain {
        out.push(lost_text::at42(&words(run, it), &at42_form(run, it)));
    }
}

/// AT45's \<ids\> for live chain seat `i`: the display ids, each once, of the
/// shapes on every card given that use a seat in that card's `T_c` filled
/// by the seed of seat `i` (for the hot seat, the shapes that use that
/// card's hot seat, when it is in `T_c`), in the cards' order then shape
/// order.
fn at45_ids(run: &Run, i: u8) -> Vec<String> {
    let a = &run.analysis;
    let hot = a.live_hot.map(|h| h.seat) == Some(i);
    let key = a.live_cards.iter().find_map(|&lc| {
        let card = &run.cards[lc];
        (usize::from(i) < card.seat_letters.len())
            .then(|| mr_codec::lost::seed_key(card, SeatRef::Seat(i)))
            .flatten()
    });
    let mut shapes: Vec<(usize, usize)> = Vec::new();
    for (c, ca) in a.cards.iter().enumerate() {
        if ca.copy {
            continue;
        }
        let filled: BTreeSet<u8> = if hot {
            ca.hot.map(|h| h.seat).into_iter().collect()
        } else {
            key.map(|k| k.fills(&run.cards[c], ca.hot.as_ref()))
                .unwrap_or_default()
        };
        let mine: BTreeSet<u8> = filled.intersection(&ca.thief).copied().collect();
        for (k, used) in ca.shape_seats.iter().enumerate() {
            if !used.is_disjoint(&mine) {
                shapes.push((c, k));
            }
        }
    }
    ids_of(run, shapes)
}

/// Step O: AT45 and AT46's plain line (spec §5f *The triage*, item 9), for
/// plain items: one AT45 line per compromised seat of the live chain,
/// ascending, then AT46's line.
pub(crate) fn at45_at46(run: &Run, out: &mut Out) {
    if run.plain.is_empty() {
        return;
    }
    let a = &run.analysis;
    let input = run.input();
    let date = mr_codec::tip::format_date(run.tip.time);
    for &i in &a.live_compromised {
        let l = a.live_letter(&input, i).map_or('A', cap);
        let ids = and_list(&at45_ids(run, i));
        out.push(lost_text::at45(i, l, &date, &ids));
    }
    let seats = (!a.live_compromised.is_empty()).then(|| seat_list(&a.live_compromised));
    let ids = compromised_ids(run);
    let ids = (!ids.is_empty()).then(|| and_list(&ids));
    out.push(lost_text::at46_plain(
        &and_list(&plain_words(run)),
        seats.as_deref(),
        ids.as_deref(),
    ));
}

/// Step O: AT49 (spec §5f *The triage*, item 11), after any plain item.
pub(crate) fn at49(run: &Run, out: &mut Out) {
    if !run.plain.is_empty() {
        out.push(lost_text::AT49);
    }
}

/// Step O: AT51 (spec §5f *The triage*, item 12), always last: \<what\>
/// every item's words, plain items then `--destroyed` items, each in the
/// order given.
pub(crate) fn at51(run: &Run, out: &mut Out) {
    let v: Vec<String> = run
        .plain
        .iter()
        .chain(run.destroyed.iter())
        .map(|it| words(run, it))
        .collect();
    out.push(lost_text::at51(&and_list(&v)));
}
````


#### Step 5's run

```sh
python3 scripts/plan-edits.py design/PLAN_build_fold-j3.md --step O
```

Expected: `plan-edits: applied 2 edit(s) of step O to 2 file(s)`. Then run:

```sh
cargo build --locked --all-targets > target/gate/O-build.log 2>&1; echo "build exit $?"
cargo fmt --check; echo "fmt exit $?"
cargo clippy --locked --all-targets -- -D warnings > target/gate/O-clippy.log 2>&1; echo "clippy exit $?"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features > target/gate/O-rustdoc.log 2>&1; echo "rustdoc exit $?"
cargo test --locked --doc > target/gate/O-doctest.log 2>&1; echo "doctest exit $?"
cargo nextest run --locked --no-fail-fast > target/gate/O.log 2>&1; echo "nextest exit $?"
grep -E '^ +Summary' target/gate/O.log
python3 scripts/trace-quote-check.py; echo "trace-quote exit $?"
```

then the plan's step checker for letter `O` over `target/gate/O.log`.
Expected: `build exit 0`, `fmt exit 0`, `clippy exit 0`, `rustdoc exit 0`,
`doctest exit 0`, `nextest exit 100` (rows homed after O fail; the lead
fills the count), `trace-quote exit 0`, and the checker's last line
`step-ok`. Measured by this section's author on `c54b294f` + `part_o` + R400, R401,
E400 + O1, O2 (replay worktree, the blocks applied by `plan-edits.py`;
the other wave-2 sections absent; the checker reading the lead's
`rows.md`, where section O's 13 new rows are not yet listed): `nextest
exit 100`, `Summary [ 254.297s] 4098 tests run: 4094 passed, 4 failed,
35 skipped` (the base's 4068 and section O's 30 rows), the four failing
the rows homed later (`fj3_out_at49_at50_at51` G, by its AT50 legs;
`fj3_flag_destroyed_one_value` G; `fj3_addendum_needs_base` S;
`fj3_retired_hot_warning` S), `step-ok`; every other command exit 0. Any `step-FAIL`: fix this step's code; a
failure this step's text does not explain: stop and ask. Then:

```sh
git add -A crates
git status --short | grep -vE '^(A|M|D)  crates/'; echo "unexpected: $?"
git commit -m "GREEN O: fold J slice J3, the verdict and the plain-item lines" -m "Plan design/PLAN_build_fold-j3.md step 5. $(grep -E '^ +Summary' target/gate/O.log | sed 's/^ *//')"
```

Expected: `unexpected: 1`; one commit (add the attribution lines of your
system reminder with `-m`).

#### Stop questions

- O2's FIND (V's stub file, whole) does not apply: an earlier step edited
  `verdict.rs`; stop and ask (never edit a FIND).
- A compile error naming `mr_codec::lost::{Analysis, CardAnalysis, Hot,
  Opening, Form, Rel, Abs, SeatRef, Item, seed_key}`, a field this step
  reads (`thief_openings`, `hot_parent_compromised`,
  `hot_parent_no_carrier`, `live_compromised`, `live_hot`, `live_cards`,
  `live_base`, `sweep_order`, `shape_seats`, `thief`, `copy`, `hot`,
  `signers`) or `Analysis::live_letter`: step L's API changed; stop and
  ask.
- A compile error in `lost_text.rs` naming a name O1 defines (another
  step appended an item of the same name, such as `item_words`,
  `opening_text`, `shape_name`): stop and ask (the lead merges the
  sections' helpers; this step never renames).
- A row homed at O fails with a text other than its literal: do not edit
  the row or `lost_text`; stop and ask.
- A row homed after O passes at O: report it, do not stop.

#### Decisions

- **O-D1.** Decided: "a run given several" cards is `run.cards.len() > 1`,
  every card value given counted (a card given twice included). Consequence:
  N with `--card <N's strings>` prints "shape <k> of card <d>"; one card
  given once prints "shape <k>". Rows `fj3_compute_same_seed_across_cards`,
  `fj3_verdict_sweep_order_ties`.
- **O-D2.** Decided: every <ids> (AT41's, AT45's, AT46's) lists its
  shapes in the cards' order, then shape order, each display id once, at
  its first place (a shape carried over to a successor keeps its id, so it
  prints once). Consequence: the order is `decode`'s, card by card, not
  the sweep order. Rows `fj3_out_at45_two_cards`, `fj3_out_list_joins`.
- **O-D3.** Decided: AT40 prints one line. Its <P> is the live chain's hot
  entry's parent when the parent trigger holds (the live base card's hot
  seat is in `live_compromised` because its parent seed is compromised),
  else the positional card's hot entry's parent when `hot` is named plain.
  Consequence: the two differ only on a retired positional card whose
  hot child the live chain changed, where the retired-card `hot` warning
  has already told the user to run again with the live card. Rows
  `fj3_verdict_at40`, `fj3_verdict_at40_forms`.
- **O-D4.** Decided: in an opening, <h> and <t> are written with thousands
  separators (`tip::fmt_int`: the tip line's height form, and `guard`'s
  "time 1,950,000,000 (≈ …)"), <date> as `tip::format_date`, and <n> and <d>
  bare. Consequence: "at height 1,001,000", "time 1,950,000,000 (≈
  2031-10-17)", "52560 blocks". Row `fj3_verdict_opening_forms`.
- **O-D5.** Decided: AT46's plain line is built by appending: the head,
  then "; seats <list> compromised" for a non-empty <list>, then "; shapes
  <ids> stopped" for a non-empty <ids>. Consequence: every case the spec
  writes (both clauses; the seats clause left out; both left out) reads as
  the spec gives it; the fourth (seats but no ids) cannot arise while every
  compromised seat sits in some shape. Row `fj3_out_at46_clauses`.
- **O-D6.** Decided: the verdict prints for privacy items too (§5f item 4:
  "when a plain item is given"), its <what> holding their words: N `card`
  prints "Not an emergency today. Whoever holds a card copy cannot spend
  any shape alone." Likewise AT41's empty-<list> form's <what> is every
  plain item's words. Rows `fj3_out_privacy_forms`, `fj3_out_at46_clauses`.
- **O-D7.** Decided: the privacy form's "a card carrying the Pubkeys TLV"
  is the positional card (`card_seats().xpubs` has an entry), and its
  "every seat" is the positional card's card seats, the hot seat included.
  Row `fj3_out_privacy_forms`.
- **O-D8.** Decided: AT45's "the same seed" for a cold seat `@<i>` of the
  live chain is the seed of that seat on the first live card that has it
  (`lost::seed_key`: its letter and Fingerprints entry), and the seats it
  fills on a card `c` are `SeedKey::fills` (so a hot parent's line names
  the shapes of `c`'s hot seat too, as *Seats and seeds of an ITEM*
  defines "fills"); for the hot seat, each card's own hot seat, when in its
  `T_c`. Rows `fj3_out_at45_two_cards`, `fj3_out_two_compromised_seats`.
- **O-D9.** Decided: AT51's <what> is the plain items in the order given,
  then the `--destroyed` items in the order given (step 7's order). Row
  `fj3_out_plain_and_destroyed_words`.
- **O-D10.** Decided: AT41's, AT45's and AT46's <list> is
  `Analysis::live_compromised` (the compromised seats), never <R>: a gone
  seat is AT43's (step G). Row `fj3_out_plain_and_destroyed_words`.
- **O-D11.** Decided: AT42's `hot` form reads the positional card's
  `CardAnalysis` (`hot_parent_no_carrier`, `hot_parent_compromised`; an
  addendum's hot entry is its base card's), and its <P> is that hot
  entry's parent. Row `fj3_at42_hot_successor_child`.
- **O-D12.** Decided: the shared forms (`item_words`, `or_join`,
  `shape_name`, `shape_name_cap`, `abs_text`, `rel_text`, `until_text`,
  `opening_text`, `spend_old`, `threshold`) are `pub` in `lost_text`'s step
  O section, so steps G (AT43, AT44, AT51's words) and H (AT48's <opening>,
  "as AT38's") can print the same forms. Consequence: none at this step;
  the lead merges a later section's copy of any of them into these.

#### Candidate J3-PLAN-OPEN questions

None. Every point the spec leaves open in this step's lines changes no
verdict, card, seat binding or command; each is under *Decisions*.

#### Deferred minors

- `mr-fold-j3-spec-r1-deferred-minors` **M-5** (AT42 `root`'s "run again
  with `--destroyed root`"): left Minor, pinned. Built as written; row
  `fj3_out_at42_root_rerun` runs the line's one command part both ways:
  appended, the both-forms refusal (exit 2, naming the fix: "name it once,
  plain unless you know it was destroyed"); in place of `root`, exit 0.
  Likelihood test: it fails closed; the printed text is a flag, not a
  command, and the refusal names the fix. The wording ("in place of
  `root`") is the wording review's.
- **M-14** (AT45's per-shape label against §7a step (0)'s card-wide label
  for a hot loss): left Minor; AT45 is built as written (row
  `fj3_out_at45_at46`'s HN `hot` leg); §7a is step K's; both labels are
  safe; owning phase the wording review.
- **N-5** (AT46's "seats none left only on signers"): AT46's destroyed form
  is step G's (`gone::at46`), built as written there; nothing in this
  step; the wording review (WORDING_REVIEW J3-WI4).
- The **ungraded design concern** (AT50's "assumed safe" lines on a `root`
  run): the owner's. The plan decides nothing for it; AT50 is step G's,
  built as written.
- `mr-fold-j3-spec-r2-deferred-minors` **N-1** (the <list> join "@0 and
  @2"): decided within the spec (§5d's join, `seeds::and_list`); row
  `fj3_out_two_compromised_seats` pins AT41's and AT46's <list> and AT45's
  two lines.
- `mr-fold-j3-at46-as-counted`: nothing to do in the build (AT46's
  destroyed form, step G, built as written); it stays with the wording
  review.
- Re-graded (this step's text): none of the above is now Critical or
  Important.

#### New wordings

None: every line is §5f's. The number forms are decision O-D4.

#### Not covered

- `mr procedure a-card-copy-or-an-mk1-plate-copy-is-lost-or-stolen`,
  which the privacy form prints, is a J3 page (step P): at O it exits 2,
  so no step-O row runs it; step P's page rows do (`fj3_proc_page_*`).
  `mr procedure restoring-from-the-root-plate` (AT42's `signer@` form) is
  run by `fj3_out_at42_item_kinds`.
- AT41's <ids> for a plain item whose seats no shape uses (no fixture: every
  card `create` makes uses each seat) and AT46's fourth case (O-D5).
- M-O37 (<letters> read from the positional card's seat map instead of
  the shape's card's) and M-O41 (AT45's <L> from the positional card's
  seat map instead of the live chain's) survive: no row's fixture gives a
  seat another letter on the card the line names (every multi-card row's
  lines name seats whose letter is the same on both cards). The rule is
  pinned by the code's reading of `cards[c]` and `live_letter`, not by a
  row.
- Lines of steps G, S, H interleave with this step's at their steps; the
  order row `fj3_out_o_order` pins relative order only, and AT51 last.

#### Machine checks (run by this section's author)

On `/scratch/code/shibboleth/mr-j3-sec-O` (scratch commit `93ba1e3a`,
the author's files) and the replay worktree
`/scratch/code/shibboleth/mr-j3-sec-O2` (`c54b294f`); toolchain 1.85.0,
clippy 0.1.85; `CARGO_BUILD_JOBS=4 MR_REQUIRE_TOOLS=1`:

- plan-owned: `part_o` applied by `planowned.py`'s `rep`/`rep_in_entry`
  to O2 (every anchor once); `grep -c '| FJ3 | fj3_' design/TRACE_mr_v0_1.md`
  138 before, 151 after (13 rows); FOLLOWUPS gains 3 lines.
- Blocks: `plan-edits.py O-red.md --step R` → `applied 2 edit(s) of step R
  to 2 file(s)`; `--step E` → `applied 1 edit(s) of step E to 1 file(s)`;
  `plan-edits.py O-green.md --step O` → `applied 2 edit(s) of step O to 2
  file(s)`; the four files then equal the author's (`cmp`, all equal).
- `python3 scripts/trace-quote-check.py` after part_o and E400: `0 new,
  194 allowlisted; 0 stale entries; 0 unparsed`, exit 0.
- RED (O2 after R400, R401, E400, V's stubs in place): `fmt` 0, `clippy
  --all-targets -D warnings` 0; the O rows and V's
  `fj3_refuse_both_forms`: `31 tests run: 0 passed, 31 failed` (each on
  its first triage line; at the skeleton each fails on its exit-0
  assertion, the verb being clap's "unrecognized subcommand").
- GREEN (O2): build 0, fmt 0, clippy 0, rustdoc (CI's command) 0, doctest
  0, nextest 100 with `4098 tests run: 4094 passed, 4 failed, 35 skipped`;
  `sec-check.py O target/gate/O.log O` → `rows homed at or before O that
  fail: none`, `other failing tests: none`, `later rows failing: 4`,
  `section O: 17 rows in the table, 17 ran`, `step-ok`; 33 of the 34
  `fj3_verdict_*`/`fj3_out_*`/O rows pass (the 34th
  `fj3_out_at49_at50_at51`, homed G).
- Mutations: 47 one-line mutations of O1 and O2 (*Mutations* above), each
  its own build and run of the 31 rows (`mutate.py`; the source restored
  after each, `git status` clean after the runs): 45 killed, 2 survive
  (M-O37, M-O41; *Not covered*).
- The values of every TRACE row this step prints (sweep orders, display
  ids, digests, letters X0 = J, X1 = F) were read from the runs, not
  computed by hand; `ids` and `Made::digest` fill them in the rows.
- Re-measured after the lead's trial (scratch commit `7dbde8e5`: in
  `fj3_out_at49_at50_at51` the N leg's "no line starts \"seat @2\"" is now
  "seat @2 (letter F)" and the HN `signer@0` leg's is "seat @2 (hot)",
  AT50's own prefixes: AT47's "seat @2: …" and "seat @2 is the hot seat
  …" lines are not AT50's). With every GREEN step applied (worktree
  `mr-j3-sec-O3` at the trial head `ba37820f`, M to P, plus this leg
  change): `fmt` 0; `nextest` `4186 tests run: 4183 passed, 3 failed, 33
  skipped`; all 30 of section O's rows pass, and so do V's
  `fj3_refuse_both_forms`, `fj3_out_at36`, `fj3_out_at37` and
  `fj3_out_at37_ascending_once`. The three failing rows are other sections': G's
  `fj3_at50_forms_order` (its "no line starts \"seat @0 (\"" is hit by
  S's AT76 line "seat @0 (letter A): export its key at …") and S's
  `fj3_at47_root_line_conditions` and `fj3_at47_root_line_hot_parent`
  (`s_after_next` takes every line after "next:" to the end of stdout,
  so its last line is AT51, which §5f item 12 prints last, not AT47's
  root line).
