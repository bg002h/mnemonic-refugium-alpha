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
  positional card other than the hot seat is `i`, the hot seat only for a
  parent that fills no other seat (decision G-D7; J3 plan review r1 OG I-1): no
  carrier left → none
  (candidate question G-Q1, option A); no plate left → held
  `at50_only_your_signer`, else root-made with no `ms1@` item
  `at50_holder_root`, else `at50_holder`; signer destroyed (a plate left)
  → `at50_signer_gone` with `AT50_SOURCE_ROOT` (plus
  `AT50_SOURCE_OWN_MS1` unless a destroyed `ms1@` item names the seed)
  for a root-made seed, else `at50_source_ms1`; otherwise none.

Every edge case is decided in *Decisions*; the code is the edit blocks.

#### Rows homed here

Mutation ids are *Machine checks*' (each one line of G3 or G2, each run
against this section's rows; the row named is one that failed).

| Row | What makes it pass | The one-line mutation of the code it kills |
|---|---|---|
| `fj3_destroyed_never` | `at43`: `at43_never` (no opening), the successor line, `gone_rerun` with `--held none` | M8 `let held_none = false;` |
| `fj3_destroyed_plate_only` | `NO_SEAT_GONE`; `seed_line`'s held form; `at46`'s list | M1 (`NO_SEAT_GONE` not pushed); M17 (`if seed.held` → `if false`) |
| `fj3_destroyed_root` | `NO_SEAT_GONE`; AT50's held form and root-made form | M1; M17 |
| `fj3_destroyed_signer_only` | `seed_line`'s signer form, both <source>s | M30 (the ", or its own ms1 plate …" clause dropped); M31 (`at50_source_ms1` → the root plate) |
| `fj3_destroyed_rerun_adding_held` | the counted-as-gone <rerun>; the re-run's `NO_SEAT_GONE` | M1 |
| `fj3_destroyed_root_letters_clause` | `gone_why_root_letters` on a run without `--root-letters`; <rerun> | M8 |
| `fj3_destroyed_held_is_carrier` | `NO_SEAT_GONE`; AT50's held and root-made forms | M1; M17 |
| `fj3_carriers_held_signer` | the re-run (`g_replace`): `NO_SEAT_GONE`, the held form | M1; M8; M17 |
| `fj3_at50_source_root_plate` | <source> without the clause when the seed's `ms1@` is destroyed | M19 (`if own_destroyed` → `if false`); M25 |
| `fj3_destroyed_item_lines` | `at44`'s `hot` (same child), `card`, `journal` lines after AT44; with `hot` named, plain or `--destroyed`, no "seat @2 (hot): assumed safe" line (L1's `named`) | M10 (`Item::Card` line dropped); `named` without `hot` (L1's `Item::Hot => {}`; J3 plan review r2 L-V I-2; ran in the r2 fold: only this row fails) |
| `fj3_destroyed_hot_parent_compromised` | `at44`'s `hot` line with `@<h>` in <R> | M9 (`a.replaced.contains(&h.seat)` → `false`) |
| `fj3_held_hot_seat_not_parent` | AT50's root-made form at seat @0, before seat @1's | M1; M15 (lowest seat → highest) |
| `fj3_carriers_held_hot_seat` | `NO_SEAT_GONE` (no seat gone: `@2` held) | M1 |
| `fj3_hot_counted_as_gone_line` | the shape line, sweep line, successor line, `hot_counted_as_gone`; its re-run | M2 (every shape printed); M8 |
| `fj3_destroyed_root_letters_rerun` | the clause's re-run: no seat gone, <source> without the clause | M19 |
| `fj3_destroyed_at43_time_forms` (new) | `at43_until_time`, `at43_after_days`, `at43_both`; `At::Es` on OD | M3 (`Form::Now` → `wait == 0` for the sweep line); M21 (days → units); M22 (`Both` printed as `frozen`); M23 (time as height); M24 (`At::Es` → `At::Zero`) |
| `fj3_destroyed_gone_why_forms` (new) | <why>'s ms1 form for a named root-made seed; the clause keyed on `--root-letters` | M6 (`root_made && !ms1_named` → `root_made`); M7 (clause keyed on `!root_made`) |
| `fj3_hot_gone_three_conditions` (new) | the hot seat not gone when one condition fails; G-Q1 A; G-D1 | M16 (the no-carrier guard dropped) |
| `fj3_at50_forms_order` (new) | AT50's order: named plain before the seed forms; lowest seat; root-made form keyed on `ms1@` | M14 (the `pos.thief.contains(&i)` test dropped); M15; M18 (`root_made && !ms1_named` → `root_made`) |
| `fj3_at50_hot_seat_below_parent` (new, J3 plan review r1 OG I-1; fixture HB, R500) | a hot parent's line at its lowest seat other than the hot seat (G-D7), the hot seat below it | the filter with the hot seat counted (ran in the r1 fold: only this row fails) |
| `fj3_destroyed_at44_at46_forms` (new) | AT44's three-item <what>; `mk1_gone`; `at46`'s "none", gone clause, hot seat left out | M11 (hot seat kept in <list>); M12 (gone clause dropped); M13 (`&& !s.no_carrier_left` dropped); M29 (`mk1@<i>` line dropped) |
| `fj3_at46_both_kinds_order` (new) | the frame's order (`verdict::at45_at46`, then `gone::at46`), with step O's plain line | (needs step O's line; *Machine checks*) |
| `fj3_destroyed_lines_order` (new) | the order of item 5's lines and AT46 | M9; M12; M13 |
| `fj3_destroyed_at43_several_cards` (new) | `shape_name`'s several-card form; the cards' order | M20 (`run.cards.len() > 1` → `false`) |
| `fj3_destroyed_remedies_run` (new) | AT50's `mr procedure` runs; AT44's re-run reads the items plain | M25 (`!a.named.contains(&i)` → `false`) |
| `fj3_destroyed_at43_path_words` (new) | `path_key_words`: `and`, `thresh`, key and `multi`, `thresh` with a lock | M26 (k′ = k); M27 (no "k′ of" list); M28 (`and` read as `or`); M2 |
| `fj3_destroyed_successor_line_empty` (new) | the successor line only for a non-empty <list> | M4 (`!a.at43_seats.is_empty()` → `true`); M20 |
| `fj3_flag_destroyed_one_value` (V's) | AT44 names "the ms1 plate of F" (`destroyed_words`), with step O's privacy form | (V's row; its AT44 half pinned here; needs step O's line) |
| `fj3_out_at49_at50_at51` (O's) | AT50's "assumed safe" forms, the hot seat's, no line for a seat named plain (M-10) | M25; M14 (O's row; measured with step O's draft: *Machine checks*) |

Rows of this section homed at S (AT47 follows; their AT43, AT44, AT46
and AT50 lines pass at G, measured): `fj3_destroyed_at43`,
`fj3_destroyed_root_signer_gone`, `fj3_addendum_alone_gone_seat`.

#### The edits of step 6 (letter G)

#### Edit G1: `crates/mr-codec/src/lost_text.rs` (append)

````rust

// ---- step G: the destroyed items, carriers and gone seats (§5f *The triage*, items 5, 9 and 12) ----

/// §5f *The triage*: \<shape\>, "shape \<k\>" on a run given one card,
/// "shape \<k\> of card \<d\>" on a run given several (`digest` the card's
/// digest, `Some` on a run given several cards).
pub fn gone_shape(k: usize, digest: Option<&str>) -> String {
    match digest {
        Some(d) => format!("shape {k} of card {d}"),
        None => format!("shape {k}"),
    }
}

/// §5f *The triage*: an item's words in \<what\> (AT44, AT46's destroyed
/// form): `root` "the root plate", `@<i>` "seed \<L\>", `ms1@<i>` "the ms1
/// plate of \<L\>", `signer@<i>` "the signer holding \<L\>", `hot` "the hot
/// device", `mk1@<i>` "an mk1 plate of seat @\<i\>", `card` "a card copy",
/// `journal` "the journal"; `letter` the seed's letter (a seat item's, or a
/// letter item's own), read only by the seat and letter forms.
pub fn gone_item_words(item: &crate::lost::Item, letter: char) -> String {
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

/// §5f *The triage*, item 5, AT43: the until form of an absolute part on
/// the height axis, "height \<h\>" (thousands separators).
pub fn at43_until_height(h: i64) -> String {
    format!("height {}", crate::tip::fmt_int(i128::from(h)))
}

/// §5f item 5, AT43: the until form on the time axis, "time \<t\> (≈
/// \<date\>)" (\<t\> with thousands separators, \<date\> its UTC date).
pub fn at43_until_time(t: i64) -> String {
    format!(
        "time {} (≈ {})",
        crate::tip::fmt_int(i128::from(t)),
        crate::tip::format_date(t)
    )
}

/// §5f item 5, AT43: a relative part in blocks, "\<n\> blocks after each
/// deposit" (\<n\> bare, as TRACE's rows print it).
pub fn at43_after_blocks(n: i64) -> String {
    format!("{n} blocks after each deposit")
}

/// §5f item 5, AT43: a relative time lock, "\<d\> days after each deposit"
/// (`v · 512 s` rounded down to days).
pub fn at43_after_days(d: i64) -> String {
    format!("{d} days after each deposit")
}

/// §5f item 5, AT43's first form: "\<shape\>: still spendable now by
/// \<letters\> (its \<path\> path)".
pub fn at43_now(shape: &str, letters: &str, path: &str) -> String {
    format!("{shape}: still spendable now by {letters} (its {path} path)")
}

/// §5f item 5, AT43: "\<shape\>: frozen until \<until\>, then spendable by
/// \<letters\> (its \<path\> path)" (`until` [`at43_until_height`] or
/// [`at43_until_time`]).
pub fn at43_frozen(shape: &str, until: &str, letters: &str, path: &str) -> String {
    format!("{shape}: frozen until {until}, then spendable by {letters} (its {path} path)")
}

/// §5f item 5, AT43: "\<shape\>: spendable by \<letters\> \<after\> (its
/// \<path\> path)" (`after` [`at43_after_blocks`] or [`at43_after_days`]).
pub fn at43_relative(shape: &str, letters: &str, after: &str, path: &str) -> String {
    format!("{shape}: spendable by {letters} {after} (its {path} path)")
}

/// §5f item 5, AT43, a path with both: "\<shape\>: frozen until \<until\>,
/// then spendable by \<letters\> \<after\> (its \<path\> path)".
pub fn at43_both(shape: &str, until: &str, letters: &str, after: &str, path: &str) -> String {
    format!("{shape}: frozen until {until}, then spendable by {letters} {after} (its {path} path)")
}

/// §5f item 5, AT43: "\<shape\>: never spendable again: its funds are lost".
pub fn at43_never(shape: &str) -> String {
    format!("{shape}: never spendable again: its funds are lost")
}

/// §5f item 5, AT43: "sweep \<shape\> now by its \<path\> path", for each
/// shape that printed the first form.
pub fn at43_sweep(shape: &str, path: &str) -> String {
    format!("sweep {shape} now by its {path} path")
}

/// §5f item 5, AT43: "then make a successor replacing seats \<list\>"
/// (`list` the seats, ascending, joined as a list; printed only when not
/// empty, review r1 I-3).
pub fn at43_successor(list: &str) -> String {
    format!("then make a successor replacing seats {list}")
}

/// §5f item 5, the counted-as-gone line's \<why\> for a root-made seed
/// whose own ms1 plate no `ms1@` item named (J3-OPEN Q4, option D).
pub fn gone_why_root(letter: char) -> String {
    format!(
        "its root plate and a signer holding it are destroyed, and `mr` cannot see whether a kit holds its own ms1 plate (the creator's kit holds none; a kit other than the creator's whose role lists {letter} does)"
    )
}

/// §5f item 5, the counted-as-gone line's \<why\> for any other seed.
pub const GONE_WHY_MS1: &str = "its ms1 plate and a signer holding it are destroyed";

/// §5f item 5, what follows \<why\> when the run was given no
/// `--root-letters` (review r1 I-6).
pub fn gone_why_root_letters(letter: char) -> String {
    format!(
        "; if a root made {letter}, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards"
    )
}

/// §5f item 5, the counted-as-gone line's \<rerun\>: "with `--held
/// <seat>` in place of `--held none`" when the run's `--held` is `none`,
/// else "adding `--held <seat>`" (`seat` "@\<i\>" or "@\<h\>").
pub fn gone_rerun(held_none: bool, seat: &str) -> String {
    if held_none {
        format!("with `--held {seat}` in place of `--held none`")
    } else {
        format!("adding `--held {seat}`")
    }
}

/// §5f item 5 (J3-OPEN Q4): a gone card seat of the positional card,
/// "seat @\<i\> (letter \<L\>): counted as gone: \<why\>; whoever still
/// holds \<L\>, on a signer or its own ms1 plate, runs this again
/// \<rerun\>, and \<L\> is not gone" (`why` with its `--root-letters`
/// clause when the run has one).
pub fn counted_as_gone(i: u8, letter: char, why: &str, rerun: &str) -> String {
    format!(
        "seat @{i} (letter {letter}): counted as gone: {why}; whoever still holds {letter}, on a signer or its own ms1 plate, runs this again {rerun}, and {letter} is not gone"
    )
}

/// §5f item 5 (review r1 I-1): a gone hot seat, "seat @\<h\> (hot): counted
/// as gone: its parent \<P\>'s plates and a signer holding it, and the hot
/// device, are destroyed; whoever still holds the hot child's own ms1 plate
/// runs this again \<rerun\>, and the hot seat is not gone".
pub fn hot_counted_as_gone(h: u8, parent: char, rerun: &str) -> String {
    format!(
        "seat @{h} (hot): counted as gone: its parent {parent}'s plates and a signer holding it, and the hot device, are destroyed; whoever still holds the hot child's own ms1 plate runs this again {rerun}, and the hot seat is not gone"
    )
}

/// §5f item 5: a `--destroyed` item is given and no seat is gone.
pub const NO_SEAT_GONE: &str =
    "no seat is left without a plate or signer: every shape spends as before";

/// §5f item 5, AT44: under any `--destroyed` item (`what` the
/// `--destroyed` items' words, joined as a list).
pub fn at44(what: &str) -> String {
    format!(
        "`--destroyed`: if anyone could have reached {what} before it was destroyed, run again without `--destroyed`"
    )
}

/// §5f item 5, `--destroyed hot` when `@<h>` is not in \<R\> (`parent`
/// \<P\>, the hot entry's parent letter).
pub fn hot_gone_same_child(parent: char) -> String {
    format!(
        "the hot device is gone: set up the hot wallet again on a new device from {parent}'s same child"
    )
}

/// §5f item 5, `--destroyed hot` when `@<h>` is in \<R\> (review r1 I-2).
pub const HOT_GONE_SUCCESSOR: &str =
    "the hot device is gone: the successor's new hot child replaces it (below)";

/// §5f item 5, `--destroyed mk1@<i>`.
pub fn mk1_gone(i: u8) -> String {
    format!("`mk1@{i}`: make a copy from another kit")
}

/// §5f item 5, `--destroyed card`.
pub const CARD_GONE: &str = "`card`: make a copy from another kit";

/// §5f item 5, `--destroyed journal`.
pub const JOURNAL_GONE: &str = "`journal`: rewrite it from your kit notes and cards";

/// §5f item 9, AT46's destroyed form: "journal: DATE: \<what\> destroyed;
/// seats \<list\> left only on signers" (`list` the seats, or "none"),
/// followed, when a seat is gone (`gone` `Some`), by "; seats \<list\> left
/// with no plate or signer".
pub fn at46_destroyed(what: &str, list: &str, gone: Option<&str>) -> String {
    match gone {
        Some(g) => format!(
            "journal: DATE: {what} destroyed; seats {list} left only on signers; seats {g} left with no plate or signer"
        ),
        None => format!("journal: DATE: {what} destroyed; seats {list} left only on signers"),
    }
}

/// §5f item 12, AT50: a cold seat not named.
pub fn at50_safe(i: u8, letter: char) -> String {
    format!("seat @{i} (letter {letter}): assumed safe, since you did not name it")
}

/// §5f item 12, AT50: the hot seat not named.
pub fn at50_hot_safe(h: u8) -> String {
    format!("seat @{h} (hot): assumed safe, since you did not name it")
}

/// §5f item 12, AT50 (review r1 M5): no plate left, a seat it fills, other
/// than the hot seat, in `--held`.
pub fn at50_only_your_signer(letter: char) -> String {
    format!(
        "{letter} now exists only on your signer, unless you hold its own ms1 plate: if you do not, engrave a plate now"
    )
}

/// §5f item 12, AT50: no plate left, not held, a root-made seed whose own
/// ms1 plate no `ms1@` item named.
pub fn at50_holder_root(letter: char) -> String {
    format!(
        "{letter} now exists only on its holder's signer, unless their kit holds its own ms1 plate (the creator's kit holds none; a kit other than the creator's whose role lists {letter} does): tell them to engrave a plate now if not"
    )
}

/// §5f item 12, AT50: no plate left, not held, any other seed.
pub fn at50_holder(letter: char) -> String {
    format!("{letter} now exists only on its holder's signer: tell them to engrave a plate now")
}

/// §5f item 12, AT50: its `signer@` carrier destroyed, a plate left
/// (`source` [`AT50_SOURCE_ROOT`], with [`AT50_SOURCE_OWN_MS1`] after it
/// unless its own ms1 plate is destroyed, or [`at50_source_ms1`]).
pub fn at50_signer_gone(letter: char, source: &str) -> String {
    format!("{letter}'s signer is gone: restore a new signer from {source}")
}

/// §5f item 12, AT50's \<source\> for a root-made seed.
pub const AT50_SOURCE_ROOT: &str =
    "the root plate on the offline computer (see `mr procedure restoring-from-the-root-plate`)";

/// §5f item 12, what follows [`AT50_SOURCE_ROOT`] unless the seed's own ms1
/// plate is given with `--destroyed`.
pub const AT50_SOURCE_OWN_MS1: &str =
    ", or its own ms1 plate where a kit other than the creator's holds one";

/// §5f item 12, AT50's \<source\> for any other seed: "\<L\>'s ms1 plate".
pub fn at50_source_ms1(letter: char) -> String {
    format!("{letter}'s ms1 plate")
}
````

#### Edit G2: `crates/mr-codec/src/lost.rs` (append)

````rust

// ---- step G: a path's keys in the shape summary's words (spec §5f AT43's <path>) ----

/// Step G (spec §5f *The triage*, item 5: AT43's \<path\>, "that path's
/// keys in the shape summary's words (§7 `address`, *A path in words*:
/// "B", "2 of {B, C, F}")"): the keys of `path`, a path of slot `slot` of
/// shape `k` of `card` as [`openings`] or [`shortfall`] gives it (its leaves
/// are node ids of the slot's tree), each key a card seat's letter (the hot
/// seat's: its child letter). A key is its letter; a `multi` "\<k\> of {B,
/// C, F}" (its keys in the order written); a hash "a hash preimage"; the
/// parts of an `and` joined by " and "; the branches an `or` keeps joined by
/// " or "; a `thresh` the path collapses (spec §7: one path) is the parts
/// of its children that every signing set of the path needs (each holding
/// one of the path's locks), then, of its other children, "\<k′\> of {…}"
/// with k′ its threshold less those, or their parts when k′ is their number;
/// an `or` within an `and`, and an `and` or an `or` within a list, in
/// parentheses (§7 `address`, *Lists and groups*); locks are left out.
/// "no key" when the path needs none.
pub fn path_key_words(card: &Card, k: usize, slot: usize, path: &Path) -> String {
    let Ok(shape) = card.shape(k) else {
        return "no key".to_owned();
    };
    let ev = shape.evaluator();
    let map = shape.card_seat_map();
    let Ok(tree) = ev.shape_tree(slot) else {
        return "no key".to_owned();
    };
    let letter = |j: u8| -> String {
        let i = map.to_card(j);
        match card.seat_letters.get(usize::from(i)) {
            Some(l) => char::from(b'A' + l).to_string(),
            None => format!("@{i}"),
        }
    };
    let locks: BTreeSet<u32> = path.locks.iter().map(|l| l.node).collect();
    match key_words(tree, path, &locks, &letter) {
        Some(w) if !w.text.is_empty() => w.text,
        _ => "no key".to_owned(),
    }
}

/// How a part of [`path_key_words`] is formed, for its parentheses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WordsKind {
    /// A key, a `multi`, a list or a hash: never in parentheses.
    Atom,
    /// Parts joined by " and ".
    And,
    /// Branches joined by " or ".
    Or,
}

/// A part of [`path_key_words`]: its words and how they are formed.
#[derive(Debug, Clone)]
struct KeyWords {
    text: String,
    kind: WordsKind,
}

/// `parts` joined by `sep` as a part of kind `kind`, each part of kind
/// `wrap` in parentheses; empty parts (a lock) left out; one part as it is.
fn joined(parts: Vec<KeyWords>, sep: &str, kind: WordsKind, wrap: WordsKind) -> KeyWords {
    let mut v: Vec<KeyWords> = parts.into_iter().filter(|p| !p.text.is_empty()).collect();
    if v.len() <= 1 {
        return v.pop().unwrap_or(KeyWords {
            text: String::new(),
            kind: WordsKind::Atom,
        });
    }
    let text = v
        .iter()
        .map(|p| {
            if p.kind == wrap {
                format!("({})", p.text)
            } else {
                p.text.clone()
            }
        })
        .collect::<Vec<_>>()
        .join(sep);
    KeyWords { text, kind }
}

/// The parts joined as an `and` (an `or` part in parentheses).
fn and_of(parts: Vec<KeyWords>) -> KeyWords {
    joined(parts, " and ", WordsKind::And, WordsKind::Or)
}

/// The branches joined as an `or` (an `and` branch in parentheses).
fn or_of(parts: Vec<KeyWords>) -> KeyWords {
    joined(parts, " or ", WordsKind::Or, WordsKind::And)
}

/// The words of the part of `path` within node `n` ([`path_key_words`]);
/// `None` when no leaf or lock of the path is in `n`'s subtree.
fn key_words(
    n: &crate::tree::ENode,
    path: &Path,
    locks: &BTreeSet<u32>,
    letter: &dyn Fn(u8) -> String,
) -> Option<KeyWords> {
    use crate::tree::EBody;
    use md_codec::tag::Tag;
    let here = path.leaves.contains(&n.id);
    let atom = |text: String| KeyWords {
        text,
        kind: WordsKind::Atom,
    };
    match &n.body {
        EBody::KeyArg { index } => here.then(|| atom(letter(*index))),
        EBody::MultiKeys { k, indices } => here.then(|| {
            let keys: Vec<String> = indices.iter().map(|j| letter(*j)).collect();
            atom(format!("{k} of {{{}}}", keys.join(", ")))
        }),
        EBody::Hash256(_) | EBody::Hash160(_) => here.then(|| atom("a hash preimage".to_owned())),
        EBody::Lock(_) => (here || locks.contains(&n.id)).then(|| atom(String::new())),
        EBody::Empty => None,
        EBody::Tr { internal_key, tree } => {
            if path.key_path {
                if let md_codec::tree::InternalKey::Slot(i) = internal_key {
                    return here.then(|| atom(letter(*i)));
                }
                return None;
            }
            tree.as_deref()
                .and_then(|t| key_words(t, path, locks, letter))
        }
        EBody::Variable { k, children } => {
            let mut mand: Vec<KeyWords> = Vec::new();
            let mut rest: Vec<KeyWords> = Vec::new();
            for c in children {
                let Some(w) = key_words(c, path, locks, letter) else {
                    continue;
                };
                if locks.iter().any(|id| c.find(*id).is_some()) {
                    mand.push(w);
                } else {
                    rest.push(w);
                }
            }
            if mand.is_empty() && rest.is_empty() {
                return None;
            }
            let k_rest = usize::from(*k).saturating_sub(mand.len());
            let rest_words: Vec<KeyWords> =
                rest.into_iter().filter(|p| !p.text.is_empty()).collect();
            if k_rest > 0 && rest_words.len() > k_rest {
                let members: Vec<String> = rest_words
                    .iter()
                    .map(|p| {
                        if p.kind == WordsKind::Atom {
                            p.text.clone()
                        } else {
                            format!("({})", p.text)
                        }
                    })
                    .collect();
                mand.push(atom(format!("{k_rest} of {{{}}}", members.join(", "))));
            } else if k_rest > 0 {
                mand.extend(rest_words);
            }
            Some(and_of(mand))
        }
        EBody::Children(c) => {
            let parts = |v: &[crate::tree::ENode]| -> Vec<KeyWords> {
                v.iter()
                    .filter_map(|x| key_words(x, path, locks, letter))
                    .collect()
            };
            match n.tag {
                Tag::AndV | Tag::AndB => {
                    let v = parts(c);
                    (!v.is_empty()).then(|| and_of(v))
                }
                Tag::TapTree | Tag::OrB | Tag::OrC | Tag::OrD | Tag::OrI => {
                    let v = parts(c);
                    (!v.is_empty()).then(|| or_of(v))
                }
                Tag::AndOr if c.len() == 3 => {
                    let left = parts(&c[..2]);
                    let right = parts(&c[2..]);
                    if left.is_empty() && right.is_empty() {
                        return None;
                    }
                    let mut v = Vec::new();
                    if !left.is_empty() {
                        v.push(and_of(left));
                    }
                    v.extend(right);
                    Some(or_of(v))
                }
                _ => {
                    let v = parts(c);
                    (!v.is_empty()).then(|| and_of(v))
                }
            }
        }
    }
}
````

#### Edit G3: `crates/mr-cli/src/lost_or_stolen/gone.rs` (replace)

````rust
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

````rust
use std::collections::BTreeSet;

use mr_codec::card::Card;
use mr_codec::lost::{Abs, At, Form, Held, Item, Opening, Rel, SeatRef, SeedAnalysis};
use mr_codec::lost_text;
use mr_codec::seeds::and_list;

use super::{Out, Run};

/// Step G: AT43 per shape, with the counted-as-gone lines (spec §5f *The
/// triage*, item 5): on a run with a `--destroyed` item, when a seat of a
/// card given is gone, each shape of each card that uses a gone seat (the
/// cards' order, then shape order) by the opening of its card's surviving
/// seats at the members (e_s, s), the older-epoch line (step H's) after the
/// first such line that a valid member (e, s), e ≠ e_s, could change, the
/// sweep lines, the successor line when its list is not empty, then the
/// counted-as-gone lines; when no seat is gone, "no seat is left …".
pub(crate) fn at43(run: &Run, out: &mut Out) {
    if run.destroyed.is_empty() {
        return;
    }
    let a = &run.analysis;
    let input = run.input();
    if a.cards.iter().all(|ca| ca.gone.is_empty()) {
        out.push(lost_text::NO_SEAT_GONE);
        return;
    }
    let mut sweeps: Vec<String> = Vec::new();
    for (c, ca) in a.cards.iter().enumerate() {
        if ca.copy {
            continue;
        }
        let survivors = a.survivors(c);
        for (k, seats) in ca.shape_seats.iter().enumerate() {
            if seats.is_disjoint(&ca.gone) {
                continue;
            }
            let shape = shape_name(run, c, k);
            let o = a.opening(&input, c, k, &survivors, At::Es);
            let line = at43_line(&run.cards[c], k, &shape, o.as_ref());
            out.push(line.clone());
            if let Some(o) = &o {
                if o.form == Form::Now {
                    let path = mr_codec::lost::path_key_words(&run.cards[c], k, o.slot, &o.path);
                    sweeps.push(lost_text::at43_sweep(&shape, &path));
                }
            }
            if !out.older_epoch_printed && could_change(run, c, k, &survivors, &shape, &line) {
                super::sweep::older_epoch(run, out, c, k);
            }
        }
    }
    for s in sweeps {
        out.push(s);
    }
    if !a.at43_seats.is_empty() {
        out.push(lost_text::at43_successor(&seats_text(&a.at43_seats)));
    }
    let pos = &a.cards[0];
    let hot = pos.hot.map(|h| (h.seat, h.entry.parent));
    let held_none = run.held == Held::None;
    for &i in pos.gone.iter().filter(|i| Some(**i) != hot.map(|h| h.0)) {
        let Some(seed) = a.seed_of(&input, SeatRef::Seat(i)) else {
            continue;
        };
        let l = super::letter(seed.key.letter);
        let mut why = if seed.root_made && !seed.ms1_named {
            lost_text::gone_why_root(l)
        } else {
            lost_text::GONE_WHY_MS1.to_owned()
        };
        if run.root_letters.is_none() {
            why.push_str(&lost_text::gone_why_root_letters(l));
        }
        let rerun = lost_text::gone_rerun(held_none, &format!("@{i}"));
        out.push(lost_text::counted_as_gone(i, l, &why, &rerun));
    }
    if let Some((h, parent)) = hot {
        if pos.gone.contains(&h) {
            let rerun = lost_text::gone_rerun(held_none, &format!("@{h}"));
            out.push(lost_text::hot_counted_as_gone(
                h,
                super::letter(parent),
                &rerun,
            ));
        }
    }
}

/// Step G: AT44 and the destroyed item lines (spec §5f *The triage*, item
/// 5): under any `--destroyed` item, AT44 with the destroyed items' words,
/// then, in the order given, the line of each `hot`, `mk1@<i>`, `card` and
/// `journal` among them.
pub(crate) fn at44(run: &Run, out: &mut Out) {
    if run.destroyed.is_empty() {
        return;
    }
    out.push(lost_text::at44(&destroyed_words(run)));
    let a = &run.analysis;
    for item in &run.destroyed {
        match item {
            Item::Hot => {
                let h = a.live_hot.or(a.cards[0].hot);
                let Some(h) = h else { continue };
                let parent = a.cards[0].hot.map_or(h.entry.parent, |p| p.entry.parent);
                if a.replaced.contains(&h.seat) {
                    out.push(lost_text::HOT_GONE_SUCCESSOR);
                } else {
                    out.push(lost_text::hot_gone_same_child(super::letter(parent)));
                }
            }
            Item::Mk1(i) => out.push(lost_text::mk1_gone(*i)),
            Item::Card => out.push(lost_text::CARD_GONE),
            Item::Journal => out.push(lost_text::JOURNAL_GONE),
            _ => {}
        }
    }
}

/// Step G: AT46's destroyed form (spec §5f *The triage*, item 9): the seats
/// of the positional card, other than its hot seat, whose seed has no plate
/// left but a carrier, or "none", then, when a seat of it is gone, its gone
/// seats.
pub(crate) fn at46(run: &Run, out: &mut Out) {
    if run.destroyed.is_empty() {
        return;
    }
    let a = &run.analysis;
    let pos = &a.cards[0];
    let hot = pos.hot.map(|h| h.seat);
    let mut signers_only: BTreeSet<u8> = BTreeSet::new();
    for s in a
        .seeds
        .iter()
        .filter(|s| s.no_plate_left && !s.no_carrier_left)
    {
        if let Some(f) = s.fills.first() {
            signers_only.extend(f.iter().copied().filter(|j| Some(*j) != hot));
        }
    }
    let list = if signers_only.is_empty() {
        "none".to_owned()
    } else {
        seats_text(&signers_only)
    };
    let gone = (!pos.gone.is_empty()).then(|| seats_text(&pos.gone));
    out.push(lost_text::at46_destroyed(
        &destroyed_words(run),
        &list,
        gone.as_deref(),
    ));
}

/// Step G: AT50 (spec §5f *The triage*, item 12): for each card seat of the
/// positional card, ascending, the first form that applies: not named, the
/// "assumed safe" line; gone or named plain, no line; else the line of each
/// seed whose lowest seat on the positional card it is ([`seed_line`]).
pub(crate) fn at50(run: &Run, out: &mut Out) {
    let a = &run.analysis;
    let Some(pos) = a.cards.first() else { return };
    let card = &run.cards[0];
    let hot = pos.hot.map(|h| h.seat);
    for i in 0..pos.seat_count {
        if !a.named.contains(&i) {
            if Some(i) == hot {
                out.push(lost_text::at50_hot_safe(i));
            } else if let Some(l) = card.seat_letters.get(usize::from(i)) {
                out.push(lost_text::at50_safe(i, super::letter(*l)));
            }
            continue;
        }
        if pos.gone.contains(&i) || pos.thief.contains(&i) {
            continue;
        }
        // Each seed at its lowest seat on the positional card other than the
        // hot seat; at the hot seat only for a parent that fills no other
        // seat (decision G-D7; J3 plan review r1 OG I-1).
        for seed in a.seeds.iter().filter(|s| {
            let f = s.fills.first();
            f.and_then(|f| f.iter().copied().find(|j| Some(*j) != hot))
                .or_else(|| f.and_then(|f| f.first().copied()))
                == Some(i)
        }) {
            if let Some(line) = seed_line(run, seed) {
                out.push(line);
            }
        }
    }
}

/// AT50's line for `seed` at its lowest seat (spec §5f item 12, its third
/// to fifth forms, the seed's letter as \<L\>, plan decision G-D7; none
/// for a seed with no carrier left, whose seat is then the hot seat its
/// device keeps: candidate question G-Q1, option A).
fn seed_line(run: &Run, seed: &SeedAnalysis) -> Option<String> {
    let l = super::letter(seed.key.letter);
    if seed.no_carrier_left {
        return None;
    }
    if seed.no_plate_left {
        return Some(if seed.held {
            lost_text::at50_only_your_signer(l)
        } else if seed.root_made && !seed.ms1_named {
            lost_text::at50_holder_root(l)
        } else {
            lost_text::at50_holder(l)
        });
    }
    if !seed.signer_destroyed {
        return None;
    }
    let source = if seed.root_made {
        let input = run.input();
        let own_destroyed = run.destroyed.iter().any(|it| match it {
            Item::Ms1(r) => run
                .analysis
                .seed_of(&input, *r)
                .is_some_and(|s| s.key == seed.key),
            _ => false,
        });
        if own_destroyed {
            lost_text::AT50_SOURCE_ROOT.to_owned()
        } else {
            format!(
                "{}{}",
                lost_text::AT50_SOURCE_ROOT,
                lost_text::AT50_SOURCE_OWN_MS1
            )
        }
    } else {
        lost_text::at50_source_ms1(l)
    };
    Some(lost_text::at50_signer_gone(l, &source))
}

/// \<shape\> (spec §5f *The triage*): "shape \<k\>" on a run given one
/// card, "shape \<k\> of card \<d\>" on a run given several.
fn shape_name(run: &Run, c: usize, k: usize) -> String {
    if run.cards.len() > 1 {
        lost_text::gone_shape(k, Some(&run.cards[c].digest().to_hex()))
    } else {
        lost_text::gone_shape(k, None)
    }
}

/// Seats as "@0, @1 and @2", ascending.
fn seats_text(seats: &BTreeSet<u8>) -> String {
    let v: Vec<String> = seats.iter().map(|i| format!("@{i}")).collect();
    and_list(&v)
}

/// The `--destroyed` items' words, in the order given, joined as a list
/// (AT44's and AT46's \<what\>).
fn destroyed_words(run: &Run) -> String {
    let pos = &run.cards[0];
    let v: Vec<String> = run
        .destroyed
        .iter()
        .map(|it| {
            let l = it
                .seat_ref()
                .and_then(|r| mr_codec::lost::seed_key(pos, r))
                .map_or('?', |k| super::letter(k.letter));
            lost_text::gone_item_words(it, l)
        })
        .collect();
    and_list(&v)
}

/// AT43's line of shape `k` of `card` from the surviving seats' opening `o`
/// (spec §5f item 5): \<letters\> the opening's signers' letters, joined as
/// a list; \<path\> [`mr_codec::lost::path_key_words`].
fn at43_line(card: &Card, k: usize, shape: &str, o: Option<&Opening>) -> String {
    let Some(o) = o else {
        return lost_text::at43_never(shape);
    };
    let letters: Vec<String> = o
        .signers
        .iter()
        .map(|j| {
            card.seat_letters
                .get(usize::from(*j))
                .map_or_else(|| format!("@{j}"), |l| super::letter(*l).to_string())
        })
        .collect();
    let letters = and_list(&letters);
    let path = mr_codec::lost::path_key_words(card, k, o.slot, &o.path);
    let until = |a: Abs| match a {
        Abs::Height(h) => lost_text::at43_until_height(h),
        Abs::Time(t) => lost_text::at43_until_time(t),
    };
    let after = |r: Rel| match r {
        Rel::Blocks(n) => lost_text::at43_after_blocks(n),
        Rel::Time { days, .. } => lost_text::at43_after_days(days),
    };
    match o.form {
        Form::Now => lost_text::at43_now(shape, &letters, &path),
        Form::Absolute(a) => lost_text::at43_frozen(shape, &until(a), &letters, &path),
        Form::Relative(r) => lost_text::at43_relative(shape, &letters, &after(r), &path),
        Form::Both(a, r) => lost_text::at43_both(shape, &until(a), &letters, &after(r), &path),
    }
}

/// *Paths*' order of two openings: the least wait, then no relative lock
/// first, then the lower slot, then the path's order.
fn order(o: &Opening) -> (i64, bool, usize, usize) {
    (o.wait, o.has_relative(), o.slot, o.path_index)
}

/// The least of `v` by [`order`].
fn least(v: impl IntoIterator<Item = Option<Opening>>) -> Option<Opening> {
    v.into_iter().flatten().min_by_key(order)
}

/// Whether two openings read the same at every member between them: both
/// none, or the same path (slot and place) with the same form.
fn same(a: &Option<Opening>, b: &Option<Opening>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(x), Some(y)) => x.slot == y.slot && x.path_index == y.path_index && x.form == y.form,
        _ => false,
    }
}

/// Whether a valid member (e, s), e ≠ e_s, could change AT43's line `line`
/// of shape `k` of card `c` (spec §5f *Paths*: that line, computed with (e,
/// s) in place of (e_s, s), would read otherwise; J3-OPEN-R1 Q4, option A).
/// Plan decision G-D4: each lock value is non-decreasing in e (spec §5), so
/// a path's wait is too, and when the opening read with (0, s) (or (E_s,
/// s)) in place of (e_s, s) is the same path with the same form as at (e_s,
/// s), every member between reads the same; otherwise the line is computed
/// at that end and, when it reads the same, at every member of the range.
fn could_change(
    run: &Run,
    c: usize,
    k: usize,
    survivors: &BTreeSet<u8>,
    shape: &str,
    line: &str,
) -> bool {
    let a = &run.analysis;
    let input = run.input();
    let Ok(sh) = run.cards[c].shape(k) else {
        return false;
    };
    let slots = sh.evaluator().slot_count();
    let eps: Vec<_> = (0..slots).map(|s| a.slot_epochs(&input, c, k, s)).collect();
    let at = |e: u64, s: usize| a.opening(&input, c, k, survivors, At::Member { e, s });
    let per: Vec<Option<Opening>> = (0..slots)
        .map(|s| eps[s].and_then(|x| at(x.e_s, s)))
        .collect();
    let base = least(per.iter().cloned());
    let with = |s: usize, o: Option<Opening>| -> Option<Opening> {
        least(
            per.iter()
                .enumerate()
                .filter(|(t, _)| *t != s)
                .map(|(_, x)| x.clone())
                .chain(std::iter::once(o)),
        )
    };
    let reads = |o: &Option<Opening>| at43_line(&run.cards[c], k, shape, o.as_ref());
    for (s, x) in eps.iter().enumerate() {
        let Some(x) = x else { continue };
        let mut ranges: Vec<(u64, u64, u64)> = Vec::new();
        if x.e_s > 0 {
            ranges.push((0, x.e_s - 1, 0));
        }
        if x.e_s < x.last {
            ranges.push((x.e_s + 1, x.last, x.last));
        }
        for (lo, hi, end) in ranges {
            let o = with(s, at(end, s));
            if same(&o, &base) {
                continue;
            }
            if reads(&o) != line {
                return true;
            }
            if (lo..=hi).any(|e| reads(&with(s, at(e, s))) != line) {
                return true;
            }
        }
    }
    false
}
````

#### Step 6's run

```sh
python3 scripts/plan-edits.py design/PLAN_build_fold-j3.md --step G
```

Expected: `plan-edits: applied 3 edit(s) of step G to 3 file(s)`. Then
run:

```sh
cargo build --locked --all-targets > target/gate/G-build.log 2>&1; echo "build exit $?"
cargo fmt --check; echo "fmt exit $?"
cargo clippy --locked --all-targets -- -D warnings > target/gate/G-clippy.log 2>&1; echo "clippy exit $?"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features > target/gate/G-rustdoc.log 2>&1; echo "rustdoc exit $?"
cargo test --locked --doc > target/gate/G-doctest.log 2>&1; echo "doctest exit $?"
cargo nextest run --locked --no-fail-fast > target/gate/G.log 2>&1; echo "nextest exit $?"
grep -E '^ +Summary' target/gate/G.log
python3 scripts/trace-quote-check.py; echo "trace-quote exit $?"
<the plan's step checker, step G, over target/gate/G.log>
```

Expected: `build exit 0`, `fmt exit 0`, `clippy exit 0`, `rustdoc exit 0`,
`doctest exit 0`, `nextest exit 100` (rows homed after G fail),
`trace-quote exit 0`, and the checker's last line `step-ok`. Measured by
this section's author on `c54b294f` + G's R500 to R502 + G1 to G3
(sections O, S, H, K and P absent, so the rows that need step O's lines
fail there) and on that state with step O's draft under it: see
*Machine checks*. The lead fills the assembled counts. Any `step-FAIL`:
fix this step's code; a failure this step's text does not explain: stop
and ask. Then:

```sh
git add -A crates
git status --short | grep -vE '^(A|M|D)  crates/'; echo "unexpected: $?"
git commit -m "GREEN G: fold J slice J3, the destroyed items, carriers and gone seats" -m "Plan design/PLAN_build_fold-j3.md step 6. $(grep -E '^ +Summary' target/gate/G.log | sed 's/^ *//')"
```

Expected: `unexpected: 1`; one commit (add the attribution lines of your
system reminder with `-m`).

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
  prints no seed line. (J3 plan review r1 OG I-1: the plan's first filter took the
  lowest seat with the hot seat counted, so a parent whose hot seat has
  the lower number printed at the hot seat, and printed nothing when the
  hot seat was skipped; G3's filter now takes the lowest seat other than
  the hot seat. Row `fj3_at50_hot_seat_below_parent`, fixture HB.)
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

#### Candidate J3-PLAN-OPEN questions (decided)

- **G-Q1, decided** (J3-PLAN-OPEN Q6, option A; §3.2): no AT50 line for
  a seed with no carrier left, as built, with a plan-owned erratum to
  AT50's second form ("the seat gone, its seed with no carrier left
  (*Carriers*; the hot seat whose parent has none: AT47's H-N or H-S
  line replaces the parent), or named plain: no line"). Consequence here:
  no code change; `fj3_hot_gone_three_conditions` leg 2 cites the
  erratum.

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

#### Machine checks (run by this section's author)

Worktree `/scratch/code/shibboleth/mr-j3-sec-G`; script
`/scratch/code/shibboleth/mr-j3-parts/G-src/replay.sh` (it checks out
`c54b294f`, applies `G-red.md` step R, gates, commits, applies
`G-green.md` step G, runs the full gate, commits). Output, verbatim:

```
plan-edits: applied 3 edit(s) of step R to 2 file(s)
red build exit 0
red fmt exit 0
red clippy exit 0
red rows exit 100
     Summary [   0.729s] 29 tests run: 0 passed, 29 failed, 4103 skipped
plan-edits: applied 3 edit(s) of step G to 3 file(s)
build exit 0
fmt exit 0
clippy exit 0
rustdoc exit 0
doctest exit 0
nextest exit 100
     Summary [ 227.754s] 4097 tests run: 4089 passed (1 slow), 8 failed, 35 skipped
192 rows with a quote the spec does not hold (194 pieces: 0 new, 194 allowlisted); 0 stale allowlist entries; 0 unparsed
rows homed at or before G that fail: ['fj3_flag_destroyed_one_value', 'fj3_refuse_both_forms']
other failing tests: ['fj3_at46_both_kinds_order']
later rows failing: 5
section G: 18 rows in the table, 18 ran
step-FAIL
```

At RED (G's rows on `c54b294f`, step V's stubs) every one of the 29 rows
fails. At GREEN the three failures at or before G each need a line step
O prints (absent here): `fj3_flag_destroyed_one_value` the privacy form,
`fj3_refuse_both_forms` (O's home) the both-forms dedupe,
`fj3_at46_both_kinds_order` the plain AT46 line ("other": the lead's
`rows.md` does not yet list the 11 new rows). The 5 later rows are the
three rows of this section homed at S, and V's `fj3_addendum_needs_base`
and `fj3_retired_hot_warning`.

**With step O's draft under G** (O's scratch commit `7f70791c`, `git
diff c54b294f 7f70791c` applied to `c54b294f`, then G's R and G blocks
by `plan-edits`; scratch commits `be365511` and `a12ae3a7`):

```
plan-edits: applied 3 edit(s) of step R to 2 file(s)
plan-edits: applied 3 edit(s) of step G to 3 file(s)
build exit 0
nextest exit 100
     Summary [ 151.860s] 4127 tests run: 4122 passed, 5 failed, 35 skipped
rows homed at or before G that fail: none
other failing tests: none
later rows failing: 5
section G: 18 rows in the table, 18 ran
step-ok
```

The 5 failing: `fj3_destroyed_at43`, `fj3_destroyed_root_signer_gone`,
`fj3_addendum_alone_gone_seat` (this section's, homed S: each fails only
at "next:"), `fj3_addendum_needs_base`, `fj3_retired_hot_warning` (V's,
homed S). O's `fj3_out_at49_at50_at51` (homed G) passes on G's AT50.

**Mutations** (`G-src/mutate.py`: each replaces one exact string of G3
or G2, runs this section's 29 rows, restores the file): 31 run, 30
killed, one equivalent:

```
M1 `out.push(NO_SEAT_GONE); return;` → `return;`: killed (12 rows)
M2 shape skip `seats.is_disjoint(&ca.gone)` → `false`: killed (path_words, successor_line_empty, hot_counted_as_gone_line)
M3 sweep line on `wait == 0`: killed (at43_time_forms)
M4 successor line always: killed (successor_line_empty)
M5 hot seat kept in the cold counted-as-gone loop: survives, equivalent (`seed_of` finds no seed for the hot seat: the loop skips it)
M6 <why> on `root_made` alone: killed (gone_why_forms)
M7 clause on `!root_made`: killed (gone_why_forms)
M8 `held_none = false`: killed (6 rows)
M9 `hot` line never the successor form: killed (hot_parent_compromised, lines_order)
M10 `card` line dropped: killed (at44_at46_forms, item_lines)
M11 hot seat kept in AT46's list: killed (at44_at46_forms)
M12 AT46's gone clause dropped: killed (at44_at46_forms, lines_order)
M13 AT46's list takes carrierless seeds: killed (at44_at46_forms, lines_order)
M14 AT50 named-plain test dropped: killed (at50_forms_order)
M15 AT50 at the highest seat: killed (at50_forms_order, held_hot_seat_not_parent)
M16 the no-carrier guard dropped: killed (hot_gone_three_conditions)
M17 held form never chosen: killed (5 rows)
M18 root-made form on `root_made` alone: killed (at50_forms_order)
M19 the <source> clause always: killed (at50_source_root_plate, root_letters_rerun)
M20 the several-card <shape> never: killed (several_cards, successor_line_empty)
M21 days printed as units: killed (at43_time_forms)
M22 `Both` printed as `frozen`: killed (at43_time_forms)
M23 a time printed as a height: killed (at43_time_forms)
M24 `At::Es` → `At::Zero`: killed (at43_time_forms, its OD leg)
M25 every seat named: killed (at50_forms_order, at50_source_root_plate, remedies_run)
M26 thresh k′ = k: killed (path_words)
M27 no "k′ of" list: killed (path_words)
M28 `and` read as `or`: killed (path_words)
M29 `mk1@<i>` line dropped: killed (at44_at46_forms)
M30 <source> clause never: killed (signer_only)
M31 <L>'s ms1 plate as the root plate: killed (signer_only)
```

(M24 and M29 first survived; the OD leg of `fj3_destroyed_at43_time_forms`
and the `mk1@1` leg of `fj3_destroyed_at44_at46_forms` were added for
them and both re-run killed.)

**Plan-owned part** (`G-planowned.md`'s `part_g`, applied with
`planowned.py`'s `rep`/`rep_in_entry` to a scratch copy of `design/` and
`scripts/` at `c54b294f`):

```
part_g applied
192 rows with a quote the spec does not hold (194 pieces: 0 new, 194 allowlisted); 0 stale allowlist entries; 0 unparsed
```

**Fixtures probed**: GT's `create` exits 0 only with `--accept-set-end`
(without it: "the time delta's deadlines end at epoch 6 …") and with a
360-day relative lock (a 4-day one: the heir guard, "heir bob's kit
spends today"); GW's `create` exits 0 as written (measured with a
scratch test, removed).

**Final text** (scratch commit `c5f431eb`): G3's `seed_line`
doc comment was reworded after the measured run (it now names G-D7 and
G-Q1); the code is unchanged (`git diff 115f383a`: 1 file, 3 insertions,
2 deletions, comment lines only). Re-gated on `219426ec` (RED) + G1-G3:
`fmt exit 0`, `clippy exit 0`, `rustdoc exit 0`, G's rows `29 tests run:
25 passed, 4 failed` (the four that need steps O and S).

**Lead's trial r1** (worktree `mr-j3-trial`, `fj3_at50_forms_order`'s
pin "seat @0 (" met AT47's AT76 line once step S printed). Six "no line
starts" pins narrowed to AT43's and AT50's own forms in `G-red.md`
(`"sweep "` → `"sweep shape "` twice, O's "sweep order:" line;
`"shape "` → `"shape 0:"` and `"shape 1:"` twice; `"seat @2"` →
`"seat @2 (hot)"`; `"seat @0 ("` → `"seat @0 (letter B)"`), and the
matching TRACE texts in `G-planowned.md`. Every other negative pin of
this section was checked against S's lines ("next:", "seat @<i>: …",
"seat @<i> (letter <L>): export its key …", "seat @<h> is the hot seat
…", "then run this …") and H's (AT48's "you can sweep" / "you cannot
sweep", "a deposit at another epoch …", "E and S: …"): none starts with
one. Measured on the trial's GREEN H commit `709dde1e` (M L V O G S H)
with the narrowed rows: `4184 tests run: 4162 passed, 22 failed`; all 29
of this section's rows pass; the 22 failing are P's pages rows (homed
later), S's `fj3_at47_root_line_conditions` and
`fj3_at47_root_line_hot_parent`, and O's `fj3_out_at49_at50_at51`, whose
own pin "seat @2" (`o_none`) meets AT47's "seat @2 is the hot seat …"
(step O's row, not this section's code). Replayed on `c54b294f`: `fmt
0`, `clippy 0`, G's rows 25 of 29 pass (the 4 that need steps O and S);
mutations M2, M3, M14, M15 and M16 (whose killers used the narrowed
pins) re-run: all killed. `part_g` re-applied: quote check 0 new, 0
stale.
