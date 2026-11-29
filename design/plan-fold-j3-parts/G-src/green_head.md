### Step 6: GREEN G, the destroyed items, carriers and gone seats (letter G)

#### Items

- Build impact (4) of spec "Fold J, slice J3", step G's parts: AT43 with
  its per-shape forms read at the members (e_s, s) (review r1 I-5, r2
  I-3), its sweep lines, its successor line (only for a non-empty
  <list>, r1 I-3), the counted-as-gone lines (J3-OPEN Q4, option D;
  r1 I-6: <why>'s `--root-letters` clause on a run without
  `--root-letters`; r1 I-1: the gone hot seat's line), the "no seat is
  left …" line, AT44 and the destroyed item lines (r1 I-2: the hot
  line's two forms), AT46's destroyed form, AT50 (Q4's forms and
  <source>; r1 M5 "unless you hold its own ms1 plate"). Spec §5f *The
  triage, in this order* item 5, item 9's destroyed line, item 12's
  AT50; *Carriers*.
- The call of step H's older-epoch line after the first AT43 line that a
  valid member (e, s), e ≠ e_s, could change (J3-OPEN-R1 Q4, option A;
  J3-OPEN-R3 Q1, option B): step G decides "could change"; step H's
  `sweep::older_epoch` prints the line and "E and S".
- FOLLOWUPS `mr-fold-j3-build` line (4) (its step G parts; the GREEN
  commit of the last step that builds line (4) closes it, not this one).
- Deferred minors: `mr-fold-j3-spec-r2-deferred-minors` M-1 and M-5's
  step G part, `mr-fold-j3-spec-r1-deferred-minors` M-10 (its printing
  half), `mr-fold-j3-spec-r4-deferred-minors` M-2 (*Deferred minors*,
  below).

#### What exists (at `c54b294f`)

- `crates/mr-cli/src/lost_or_stolen/gone.rs`: four stubs, `at43` (L9),
  `at44` (L14), `at46` (L19), `at50` (L24), each `let _ = (run, out);`
  (step V's edit V5).
- `crates/mr-cli/src/lost_or_stolen/triage.rs` `lines`: calls
  `gone::at43` (L16) and `gone::at44` (L17) after the verdict,
  `gone::at46` (L22) after `verdict::at45_at46` (L21), and `gone::at50`
  (L26) after `verdict::at49`; `succ::at47` (L23) and `sweep::at48`
  (L24) between. Step G edits no other file of the verb.
- `crates/mr-cli/src/lost_or_stolen/sweep.rs` `older_epoch` (L17): step
  H's stub `(run, out, card, shape)`, `#[allow(dead_code)]`.
- `crates/mr-cli/src/lost_or_stolen.rs`: `Run` (L72; `input` L105),
  `Out` (L122; `older_epoch_printed` L126), `letter` (L300, 0 = A).
- `crates/mr-codec/src/lost.rs` (step L): `analyse` (L376);
  `Analysis::named` (L201), `at43_seats` (L230), `replaced` (L233),
  `seed_of` (L693), `opening` (L699), `slot_epochs` (L711), `survivors`
  (L723); `SeedAnalysis` (L342); `Form` (L826), `Opening` (L844),
  `openings` (L877), `slot_epochs` (L956), `seed_key` (L1076).
- `crates/mr-codec/src/lost_text.rs`: step V's section only (174 lines).
- `crates/mr-codec/src/paths.rs` `CardSeatMap::to_card` (L173),
  `Evaluator::member_key_sets` (L1099); `crates/mr-codec/src/eval.rs`
  `Evaluator::shape_tree` (L689, `pub(crate)`);
  `crates/mr-codec/src/seeds.rs` `and_list` (L1378);
  `crates/mr-codec/src/tip.rs` `format_date` (L308), `fmt_int` (L360).

#### What to build

Three edit blocks: G1 appends step G's texts to `lost_text.rs`, G2
appends one `pub fn` to `lost.rs` (append only, as wave 2 allows), G3
replaces `gone.rs`'s four stubs. No other file.

**G-1. The texts (edit G1).** Under "// ---- step G: …", every line
step G prints, each a pure function or constant with a `///` line citing
its §5f item: `gone_shape` (<shape>), `gone_item_words` (<what>'s
words), AT43's `at43_until_height`, `at43_until_time`,
`at43_after_blocks`, `at43_after_days`, `at43_now`, `at43_frozen`,
`at43_relative`, `at43_both`, `at43_never`, `at43_sweep`,
`at43_successor`; the counted-as-gone line's `gone_why_root`,
`GONE_WHY_MS1`, `gone_why_root_letters`, `gone_rerun`,
`counted_as_gone`, `hot_counted_as_gone`; `NO_SEAT_GONE`; `at44`,
`hot_gone_same_child`, `HOT_GONE_SUCCESSOR`, `mk1_gone`, `CARD_GONE`,
`JOURNAL_GONE`; `at46_destroyed`; AT50's `at50_safe`, `at50_hot_safe`,
`at50_only_your_signer`, `at50_holder_root`, `at50_holder`,
`at50_signer_gone`, `AT50_SOURCE_ROOT`, `AT50_SOURCE_OWN_MS1`,
`at50_source_ms1`. Every literal is the spec's words; the edit block is
the text.

**G-2. `lost::path_key_words` (edit G2).** `pub fn path_key_words(card:
&Card, k: usize, slot: usize, path: &Path) -> String`: AT43's <path>
(and AT48's: step H may call it) from an `Opening`'s (or `Shortfall`'s)
path. It walks slot `slot`'s tree (`Evaluator::shape_tree`) and keeps
the parts the path's leaves (and locks) touch (decision G-D3): a key its
letter; a `multi` "<k> of {B, C, F}"; a hash "a hash preimage"; an
`and` its parts joined by " and "; an `or` the branches it keeps, joined
by " or "; an `andor` as `(a and b) or c`; a collapsed `thresh` the
children holding one of the path's locks, then the other children as
"<k′> of {…}" (k′ = k less those) when more than k′, else as an `and`; a
`tr()` key path its internal key's letter; locks give no words; an `or`
within an `and`, and an `and` or `or` within a list, in parentheses;
"no key" when nothing is left. Each local `@j` is mapped by
`CardSeatMap::to_card`, then lettered from `Card::seat_letters` (the hot
seat's letter is its child letter).

**G-3. `gone.rs` (edit G3).** Replaces the four stubs (the module's `//!`
lines kept) with:

- `at43(run, out)`: nothing without a `--destroyed` item. When no card
  given has a gone seat (`CardAnalysis::gone` empty on every card):
  `NO_SEAT_GONE`, and nothing else (decision G-D1). Else, for each card
  `c` given (not a copy), in order, each shape `k` whose `shape_seats`
  meet `c`'s gone seats, in order: the line from `Analysis::opening(…,
  survivors(c), At::Es)` (`at43_line`: `None` → `at43_never`; `Now` →
  `at43_now`; `Absolute` → `at43_frozen`; `Relative` → `at43_relative`;
  `Both` → `at43_both`; <letters> the opening's `signers`' letters joined
  by `and_list`; <path> `path_key_words`), then, while
  `out.older_epoch_printed` is false and `could_change` holds, step H's
  `sweep::older_epoch(run, out, c, k)` (decision G-D4); the sweep lines
  after all shape lines, for each `Now` line in order; `at43_successor`
  over `Analysis::at43_seats` when not empty; then, for each gone seat
  of the positional card other than its hot seat, ascending,
  `counted_as_gone` (<why> `gone_why_root` for a root-made seed no
  `ms1@` item named, else `GONE_WHY_MS1`, then `gone_why_root_letters`
  when the run has no `--root-letters`; <rerun> `gone_rerun` with
  `--held none` or not); then `hot_counted_as_gone` when the positional
  card's hot seat is gone (<P> its hot entry's parent).
- `could_change(run, c, k, survivors, shape, line)`: per slot `s` with
  a valid member, the opening at (e_s, s) (`At::Member`) and the least
  over all slots (*Paths*' order: wait, no relative lock first, slot,
  path index) as the base; for each end of the slot's other epochs, 0
  when e_s > 0 and E_s when e_s < E_s, the least with that member in
  place of (e_s, s): when it is the same path with the same form as the
  base, no member of that range changes the line (decision G-D4);
  otherwise the line at that end is compared with `line`, and when it
  reads the same, the line at every member of the range is.
- `at44(run, out)`: nothing without a `--destroyed` item; `at44(<what>)`
  (`destroyed_words`: each `--destroyed` item's `gone_item_words`, in
  the order given, joined by `and_list`); then, for each `--destroyed`
  item in order: `hot` → `HOT_GONE_SUCCESSOR` when the live chain's hot
  seat (else the positional card's) is in `Analysis::replaced`, else
  `hot_gone_same_child(<P>)` with the positional card's hot parent
  (decision G-D8); `mk1@<i>` → `mk1_gone`; `card` → `CARD_GONE`;
  `journal` → `JOURNAL_GONE`.
- `at46(run, out)`: nothing without a `--destroyed` item;
  `at46_destroyed(<what>, <list>, <gone>)`, <list> the positional card's
  seats other than its hot seat that a seed with no plate left and a
  carrier left fills (or "none"), <gone> the positional card's gone
  seats when there are any (decision G-D6).
- `at50(run, out)`: for each card seat `i` of the positional card,
  ascending: not in `Analysis::named` → `at50_hot_safe` (the hot seat)
  or `at50_safe`; gone or in `T_0` (named plain, decision G-D10) → no
  line; else `seed_line` for each seed whose lowest seat on the
  positional card is `i` (decision G-D7): no carrier left → none
  (candidate question G-Q1, option A); no plate left → held
  `at50_only_your_signer`, else root-made with no `ms1@` item
  `at50_holder_root`, else `at50_holder`; signer destroyed (a plate left)
  → `at50_signer_gone` with `AT50_SOURCE_ROOT` (plus
  `AT50_SOURCE_OWN_MS1` unless a destroyed `ms1@` item names the seed)
  for a root-made seed, else `at50_source_ms1`; otherwise none.

Every edge case is decided in *Decisions*; the code is the edit blocks.
