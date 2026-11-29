### Step 3: GREEN L, the codec `lost.rs`: what `mr lost-or-stolen` computes (letter L)

#### Items

- Build impact **(3)** of spec "Fold J, slice J3" (FOLLOWUPS
  `mr-fold-j3-build` (3), `owed-to-build`): `crates/mr-codec/src/lost.rs`'s
  computation, over every card given in the order given: the thief's keys
  `T_c`; the seeds of an ITEM across the cards (and of a `--held` seat,
  review r3 I-2); carriers and gone seats (J3-OPEN Q4, option D: a
  root-made seed's own ms1 plate counts only when an `ms1@` item names
  it; a seed with a seat in `--held`, other than the hot seat, keeps a
  carrier; Q1: `@<h>` in `--held` speaks for the hot seat only; r1 I-1:
  the hot seat is gone only when `@<h>` is not held); the openings over
  every slot (members (0, s) for `T_c`; members (e_s, s) for the
  surviving seats and <U>, r1 I-5; J3-OPEN-R1 Q3, option D: a lock equal
  to the tip is reached; r2 I-3: e over the slot's valid members, e_s =
  E_s when none has every absolute lock unreached); the wait (J3-OPEN Q3,
  option D: a relative part adds nothing) and the sweep order (its tie:
  now before now to old deposits); the live chain's compromised and gone
  seats (r1 I-4; J3-OPEN-R1 Q2, option A); every set `member_key_sets`
  gives mapped to card seats through `CardShape::card_seat_map()`
  (`CardSeatMap::key_sets_to_card`) where it is read, the shape's
  evaluator called in its local seats (`set_to_local`): the plan-owned
  *Paths* sentence and Build impact (3)'s clause (must-decide
  `mr-fold-j3-r4-renumbered-shape-mapping`, Q1, decided).
- The FOLLOWUPS line (3) closes with the last of its rows: `fj3_compute_*`
  (`fj3_compute_openings_epoch0` homed here; `fj3_compute_same_seed_across_cards`
  and `fj3_compute_hot_child_match` homed O; `fj3_compute_renumbered_shape`
  homed H), `fj3_carriers_held_hot_seat` (G) and
  `fj3_addendum_alone_gone_seat` (S). This step's GREEN commit closes
  none of them alone: it makes the row homed L pass and gives the API
  every later step prints from.
- Deferred minors decided or graded here: `mr-fold-j3-spec-r1-deferred-minors`
  M-6, M-10, M-12; `mr-fold-j3-spec-r2-deferred-minors` M-2;
  `mr-fold-j3-root-made-hot-only-parent`; `mr-fold-j3-held-merge-other-holder`
  (*Deferred minors*, below).

#### What exists (at `2abac883`; resolved by grep)

- `crates/mr-codec/src/lost.rs` (the lead's skeleton, step 1 edit D4):
  `enum SeatRef` (`Seat(u8)`, `Letter(u8)`), `enum Item` with
  `Item::parse`, `Item::text`, `is_privacy` :130 and `seat_ref` :135;
  `enum Held` :146 (`None`, `Seats(BTreeSet<u8>)`); `struct Input<'a>`
  :155 (`cards`, `chain`, `plain`, `destroyed` (each in the order given,
  each once), `held`, `root_letters` (letters 1 … 15), `tip`); the stubs
  `struct Analysis {}` :175 and `fn analyse` :178, which step V calls as
  `mr_codec::lost::analyse(&run.input())` once its steps 1 to 7 pass. After
  RED edit R201 the file ends with the opening API's types (`At`, `Abs`,
  `Rel`, `Form`, `Opening`) and a stub `pub fn openings` returning `None`.
- `crates/mr-codec/src/paths.rs`: the lead's `struct CardSeatMap` :151
  (`set_to_local` :193, `key_sets_to_card` :228); `struct PathLock` :88,
  `enum LockKind` :45; `Evaluator::member_key_sets` :1099 (paths by
  `member_paths`, each with `Quorum::Sets` sorted by size then seats, or,
  past `MAX_KEY_SETS` :1089, `Quorum::Groups` / `Quorum::Over`, `enum
  Quorum` :1126); `Evaluator::min_signers_within` :1364 (reads the path's
  leaves, locks and `key_path`, never its keys; the seats in local `@j`).
- `crates/mr-codec/src/card.rs`: `Card::seat_letters` :963,
  `CardSeats::fingerprints` :769, `Card::shape` :1057, `CardShape::seats`
  :1132, `CardShape::card_seat_map` :1169 (the lead's).
- `crates/mr-codec/src/eval.rs`: `Evaluator::member` :858 (its `locks`,
  `MemberLock` :267: every absolute lock of the member, after the clamp),
  `member_valid` :929, `last_valid_epoch` :948 (E_s), `walk` :669.
- `crates/mr-codec/src/chain.rs`: `hot_seat` :485, `Chain::dup_of` :410,
  `is_retired` :415, `live_base_of` :420. `crates/mr-codec/src/handout.rs`:
  `child_entries` :894. `crates/mr-codec/src/seating.rs`: `struct
  HotEntry` :24. `crates/mr-codec/src/tree.rs`: `ENode::key_order` :402.
  `crates/mr-codec/src/header.rs`: `Header::bundle` :434,
  `CardLink::Addendum { n_new, .. }` :471.
- Sections M and V edit other files only (`member.rs`, `handout.rs`,
  `export.rs`, `address.rs`; `lost_or_stolen.rs`, `main.rs`): this step's
  two edits touch `lost.rs` alone, and call `handout::child_entries`,
  which M does not change.

#### What to build

Two edit blocks, both in `crates/mr-codec/src/lost.rs`; no other file;
no printed text (step L adds nothing to `lost_text.rs`: every text is a
later step's).

**L-1. `Analysis` and `analyse` (edit L1).** L1 replaces the skeleton's
`Analysis {}` and `analyse` (the lead's items above them unchanged; the
signature `pub fn analyse(input: &Input<'_>) -> Analysis` kept) with the
structs `Analysis`, `CardAnalysis`, `Hot`, `SeedKey` (with
`SeedKey::fills`), `SeedAnalysis`, the function `analyse` and `impl
Analysis` (*API for wave 2*, below, gives every item). `analyse`, in this
order:

1. `copy[c]`: card `c` is a card given again (`chain.dup_of(c)`): read
   once, at its first copy (J1 plan review r2 s1-3 I-1, owner ruling R6);
   all its sets stay empty and it has no compromised shape.
2. Each card's hot seat and hot entry (`hot_of`): `chain::hot_seat` and
   the `child_entries` entry whose child letter is that seat's letter; an
   addendum's are its own base card's (`own_base_of`: the base card given
   whose set id is its `parent_set_id`, retired or not), else its live base
   card's (`chain.live_base_of(c)`), when given and the seat is one the
   addendum has (J3 plan review r1 L I-1, a plan-owned erratum to §5f *Seats and seeds
   of an ITEM*). `same_child`: the entry has
   the positional card's hot entry's parent, length and index.
3. Per card, the root-made seats (each cold seat whose letter is in
   `--root-letters`, and the hot seat when its parent's is) and the
   runner's seats: for each `--held` seat `i`, the positional card's hot
   seat → `c`'s hot seat when `same_child`; any other seat → the seats
   its seed (`seed_key(pos, Seat(i))`) fills on `c` (`SeedKey::fills`,
   which adds `c`'s hot seat when that seed is `c`'s hot parent).
4. The seeds: one per distinct `seed_key` of the positional card's seats
   but its hot seat, in seat order, then the positional hot entry's
   parent `{letter, fp: None}` when no seat of the positional card has its
   letter. For each: `fills` per card; `root_made` (letter in
   `--root-letters`); `compromised` (a plain item whose `seat_ref` names
   it, or plain `root` and root-made); `ms1_named`; `root_plate` =
   root-made; `ms1_plate` = not root-made, or `ms1_named`; `no_plate_left`
   = (no root plate, or `root` destroyed) and (no ms1 plate, or a
   destroyed `ms1@` names it); `signer_destroyed`; `held` = on some card,
   a seat it fills other than that card's hot seat is a runner's seat;
   `no_carrier_left` = `no_plate_left` and `signer_destroyed` and not
   `held`.
5. Per card (not a copy): `T_c` = for each plain item, `Seed`/`Ms1`/
   `Signer` → the seats its seed fills on `c`; `Root` → `c`'s root-made
   seats; `Hot` → `c`'s hot seat when `same_child`; privacy items
   nothing. `hot_parent_compromised`: a plain seat or letter item's seed
   has the hot parent's letter, or plain `root` with the parent
   root-made. `hot_parent_no_carrier`: a seed with no carrier left has
   the parent's letter. `gone`: every seat but the hot seat that a seed
   with no carrier left fills, and the hot seat when `same_child`, `hot`
   is destroyed, the hot seat is not a runner's seat and
   `hot_parent_no_carrier`. `shape_seats` per shape ([`shape_seats`]);
   `compromised`: the shapes whose `shape_seats` meet `T_c`;
   `thief_openings`: `openings(card, k, T_c, At::Zero, tip)` for each
   compromised shape, else `None`.
6. `named`: over plain and destroyed items, a seat item → the seats its
   seed fills on the positional card; `root` → its root-made seats; `hot`
   → its hot seat.
7. The sweep order: every (card, compromised shape), sorted by `T_c`'s
   opening: those with an opening first, by (wait, wait 0 and a relative
   part, card, shape); then those with none, by (card, shape).
8. The live chain: `live_base = chain.live_base_of(0)`; `live_cards` the
   base, then each addendum given, not a copy, not retired, whose
   `live_base_of` is the base, in the order given; with no base, the
   positional card alone. `live_compromised` and `live_gone`: the union of
   the live cards' `T_c` and gone seats, kept to the addendum's new seats
   (`m − n_new … m − 1`) when the positional card is an addendum whose
   base card is not given. `live_hot` the base's hot. `at43_seats` =
   `live_gone`, plus the live hot seat when the base's
   `hot_parent_no_carrier`. `replaced` (<R>) = `live_compromised` ∪
   `at43_seats`.

**L-2. The openings (edit L2).** L2 replaces R201's stub `openings` with
the function and the helpers below it:

- `openings(card, k, seats, at, tip)`: the members (`At::Zero`: (0, s)
  each slot; `At::Es`: (e_s, s) each slot with a valid member; `At::Member
  { e, s }`: that one); for each valid member, `member_key_sets(e, s)` (a
  refusal: no path) mapped by `key_sets_to_card`; for each path in order,
  `smallest_within` (`None`: the set does not sign it); its form and wait
  (`form_of`); the least by (wait, has a relative part, slot, path index).
- `form_of(locks, tip)`: the absolute part: each absolute lock's wait
  (height: `value − tip.height`; time: `⌈(value − tip.time) / 600⌉`; 0 when
  reached, so a lock equal to the tip is reached), the path's wait their
  largest, the latest lock the one with the most wait (a tie: a height
  lock); kept only when its wait is above 0. The relative part: the
  longest relative lock (blocks at 600 s against 512-s units; a tie: a
  block lock), `Rel::Time`'s `days` = `⌊units · 512 / 86,400⌋`. Form: none
  → `Now`; relative only → `Relative`; absolute only → `Absolute`; both →
  `Both`.
- `smallest_within`: for `Quorum::Sets`, the first set within `seats`
  (the sets are by size, then seats); past the cap (`Groups`, `Over`),
  the first subset of `seats ∩ keys`, by size then seats (`subsets`), that
  signs by the tree (`signs_by_tree`: `min_signers_within` in local seats).
- `slot_epochs(card, k, s, tip)`: `last_valid_epoch(s)` (`None`: no valid
  member); `unreached(e)`: every lock of `member(e, s)` above the tip on
  its axis; `unreached(E_s)` false → e_s = E_s; else bisection for the
  least e with `unreached(e)`.
- `shape_seats(card, k)`: the template's placeholders (`walk().root.
  key_order`), mapped by `card_seat_map().set_to_card`.
- `shortfall(card, k, u, draw, tip)`: over each slot's member (e_s, s),
  each path whose form is `Now`, `fewest_with` (for `Sets`: the distinct
  `set − u` within `draw`, the smallest; past the cap: the smallest
  subsets of `draw ∩ keys` that with `u` sign by the tree); the path with
  the fewest seats (ties: lower slot, then path order), with its
  alternatives (ascending).
- `seed_key(card, r)`, `hot_of`, `new_seats_of`, `subsets`,
  `signs_by_tree`, `fewest_with`: as their `///` lines say.

Edge cases decided here (each a *Decision*, below): a card given twice;
an addendum's hot entry; `--destroyed hot` on a card with another hot
child; a slot with no valid member; a path whose quorum is past the cap;
a path with locks of both kinds on one axis part; the shortfall's path;
the sweep order's ties at a wait above 0.

#### API for wave 2

Every item is `pub` in `mr_codec::lost`, with `///` lines citing §5f.
Every seat is a **card seat**; every letter 0 = A … 15 = P. Steps O, G,
S and H build against exactly this text; the code is edit L1's and L2's.

Types (R201, unchanged by L2):

- `pub enum At { Zero, Es, Member { e: u64, s: usize } }`: which members
  an opening is read at: (i) `Zero`, members (0, s), every slot (`T_c`:
  the verdict, the sweep order); (ii) `Es`, members (e_s, s), every slot
  with a valid member (the surviving seats, AT43; <U>, AT48); (iii)
  `Member { e, s }`, that member alone (the older-epoch line's "a valid
  member (e, s), e ≠ e_s, could change a line": the caller asks each
  (e, s) it needs).
- `pub enum Abs { Height(i64), Time(i64) }`: the absolute part, unreached
  ("at height <h>": the height; "at time <t> (≈ <date>)": the unix time).
- `pub enum Rel { Blocks(i64), Time { units: i64, days: i64 } }`: the
  relative part ("<n> blocks after each deposit": n; "<d> days after each
  deposit": d, `units · 512 s` rounded down to days, 0 for a lock under
  one day).
- `pub enum Form { Now, Relative(Rel), Absolute(Abs), Both(Abs, Rel) }`:
  `Now` is **now**; `Relative` is "<n> blocks after each deposit" (AT43's
  form) and, with wait 0, **now to old deposits** (AT38's <spend>, the
  sweep order's tie, AT48's first form); `Absolute` is **at height <h>**;
  `Both` is **at height <h>, and <n> blocks after each deposit**. The
  until forms are the same values (the text leaves out "at ").
- `pub struct Opening { pub form: Form, pub wait: i64, pub epoch: u64,
  pub slot: usize, pub path_index: usize, pub path: Path, pub quorum:
  Quorum, pub signers: BTreeSet<u8> }`: `wait` in blocks from the tip;
  `epoch`, `slot` the member's; `path_index` the path's place in
  `member_key_sets(epoch, slot)`; `path` (`Path::keys` in card seats) and
  `quorum` in card seats (for <path> "in the shape summary's words": the
  printing step writes them); `signers` the smallest minimal signing set
  of the path within the seat set (ties: the lowest seat numbers, by
  size then seats): AT38's and AT43's <letters>, each seat's letter from
  `Card::seat_letters` (the hot seat's is its child letter). Methods:
  `pub fn wait_zero(&self) -> bool` (now, or now to old deposits); `pub fn
  has_relative(&self) -> bool`.

Functions (L2):

- `pub fn openings(card: &Card, k: usize, seats: &BTreeSet<u8>, at: At,
  tip: Tip) -> Option<Opening>`: the opening of `seats` on shape `k` of
  `card` read at `at` (*Paths*: the path it signs with the least wait;
  ties: no relative lock first, then the lower slot, then the path's
  order); `None` when it signs no path (or `k` is past the shapes).
  **H's codec leg** of `fj3_compute_renumbered_shape`:
  `openings(&rv.card(), 1, &BTreeSet::from([1]), At::Zero, Tip { height:
  H, time: T })` is `Some(o)` with `o.form == Form::Now` (measured: path
  1, keys {1}, signers {1}), and with `BTreeSet::from([0])` it is `None`
  (measured).
- `pub fn slot_epochs(card: &Card, k: usize, s: usize, tip: Tip) ->
  Option<SlotEpochs>`; `pub struct SlotEpochs { pub e_s: u64, pub last:
  u64 }`: e_s and E_s of slot `s` of shape `k`; the slot's valid members
  are (0, s) … (`last`, s); `None` when the slot has no valid member.
- `pub fn shape_seats(card: &Card, k: usize) -> BTreeSet<u8>`: the card
  seats shape `k` uses (its template's placeholders, mapped).
- `pub fn shortfall(card: &Card, k: usize, u: &BTreeSet<u8>, draw:
  &BTreeSet<u8>, tip: Tip) -> Option<Shortfall>`; `pub struct Shortfall {
  pub alternatives: Vec<BTreeSet<u8>>, pub epoch: u64, pub slot: usize,
  pub path_index: usize, pub path: Path, pub quorum: Quorum }`: AT48's
  <letters>: over the paths whose form is `Now` at members (e_s, s), the
  fewest seats of `draw` that with `u` sign one; `alternatives` every set
  of that size on that path, ascending (H joins one set's letters as a
  list and several by " or ", as `member --for-spend`'s shortfall text);
  `path`/`quorum` AT48's "by its <path> path"; `[{}]` when `u` alone signs
  such a path; `None` when none can be signed (H's "No path of it opens
  to the seeds you hold" when <U> has no opening either).
- `pub fn seed_key(card: &Card, r: SeatRef) -> Option<SeedKey>`: the seed
  a seat of the positional card (its letter and Fingerprints entry) or a
  letter names.

`pub struct Analysis` (L1; `#[derive(Debug, Clone, Default)]`, from
`analyse(&input)`, `input` the run's `Input`):

- `cards: Vec<CardAnalysis>`, by card index (the order given, the
  positional card 0).
- `seeds: Vec<SeedAnalysis>`: the seed of each positional card seat but
  its hot seat, in seat order, each once, then the seatless hot parent.
- `named: BTreeSet<u8>`: the positional card's named seats (AT50's first
  form is for a seat not in it).
- `sweep_order: Vec<(usize, usize)>`: (card, shape), by its rule and tie.
- `live_base: Option<usize>`, `live_cards: Vec<usize>`, `live_hot:
  Option<Hot>`: the live chain (`live_base` `None`: an addendum given
  without its base card).
- `live_compromised: BTreeSet<u8>` (AT41's and AT46's <list>, AT45's
  seats), `live_gone: BTreeSet<u8>`, `at43_seats: BTreeSet<u8>` (AT43's
  "then make a successor replacing seats <list>": `live_gone` with `@<h>`
  when its parent seed has no carrier left), `replaced: BTreeSet<u8>`
  (AT47's <R>: `live_compromised` ∪ `at43_seats`).
- Methods: `seed_of(&self, input: &Input<'_>, r: SeatRef) ->
  Option<&SeedAnalysis>`; `opening(&self, input, c: usize, k: usize,
  seats: &BTreeSet<u8>, at: At) -> Option<Opening>` (`openings` on card
  `c`); `slot_epochs(&self, input, c, k, s) -> Option<SlotEpochs>`;
  `survivors(&self, c) -> BTreeSet<u8>` (card `c`'s seats not gone:
  AT43's surviving seats; read them with `At::Es`); `at48_draw(&self, c)
  -> BTreeSet<u8>` (card `c`'s seats not in <U>, not in `T_c`, not gone);
  `shortfall(&self, input, c, k) -> Option<Shortfall>` (<U> = `cards[c].runner`,
  `draw` = `at48_draw(c)`); `live_letter(&self, input, i: u8) ->
  Option<u8>` (a live chain seat's letter: the first live card's that has
  it).

`pub struct CardAnalysis` (per card `c`): `copy: bool`; `seat_count: u8`
(m); `thief` (`T_c`); `shape_seats: Vec<BTreeSet<u8>>`; `compromised:
Vec<usize>` (ascending); `thief_openings: Vec<Option<Opening>>` (by shape;
`T_c` at `At::Zero`, `Some` only on a compromised shape `T_c` signs);
`root_made`; `runner` (<U> on `c`); `gone`; `hot: Option<Hot>`;
`hot_parent_compromised: bool` (AT40's "because its parent seed is
compromised", on the live base card); `hot_parent_no_carrier: bool`.

`pub struct Hot { pub seat: u8, pub entry: HotEntry, pub same_child:
bool }`: `@<h>`; `entry` the hot entry (`parent`, `length`, `index`,
`child_letter`; `seating::HotEntry`); `same_child` whether it names the
positional card's hot child.

`pub struct SeedKey { pub letter: u8, pub fp: Option<Fingerprint> }`
with `pub fn fills(&self, card: &Card, hot: Option<&Hot>) ->
BTreeSet<u8>`; `pub struct SeedAnalysis { key, fills: Vec<BTreeSet<u8>>,
root_made, compromised, ms1_named, root_plate, ms1_plate, no_plate_left,
signer_destroyed, held, no_carrier_left }` (each `pub`): its plates are
the root plate when `root_plate` and its own ms1 plate when `ms1_plate`;
AT50's "a seat it fills, other than the hot seat, in `--held`" is
`held`; "each seed's line prints once, at the lowest seat it fills" is
the first of `fills[0]`.

What the API does not give (the printing steps': texts, joins, <what>,
<ids>, <shape> and <path> words, the older-epoch line's "could change"
test over the members it asks with `At::Member`).

#### Rows homed here

| Row | What makes it pass | The one-line mutation of the code it kills |
|---|---|---|
| `fj3_compute_openings_epoch0` | L2's `openings` at `At::Zero` (members (0, s), every slot; `smallest_within` on `Quorum::Sets`; `form_of`'s relative part); R201's types | (M1) `form_of`'s `(None, Some(r)) => Form::Relative(r)` → `Form::Now` (the {@1} leg); (M2) `smallest_within`'s `x.is_subset(seats)` → `seats.is_subset(x)` (the shape 0 {@2} leg); (M3) `openings` taking a path the set does not sign (`unwrap_or_default()` for the `let … else continue`) (the {@1} leg: the B path would win); (M4) `At::Zero` reading members (1, s) (both `Some` legs: N has no epoch axis, so no member (1, s) is valid). All four run; each fails the row (*Machine checks*). Not killed here: (M5) dropping `key_sets_to_card` (N's shapes number their seats as the card does): H's `fj3_compute_renumbered_shape` codec leg kills it (RV's shape 1). |

The other rows of FOLLOWUPS line (3) (`fj3_compute_same_seed_across_cards`,
`fj3_compute_hot_child_match` (O), `fj3_compute_renumbered_shape` (H),
`fj3_carriers_held_hot_seat` (G), `fj3_addendum_alone_gone_seat` (S))
print from this step's API and are homed at their printing steps; their
values were measured against this step's code (*Machine checks*).

#### The edits of step 3 (letter L)

#### Edit L1: `crates/mr-codec/src/lost.rs` (replace)

````rust
/// What the verb computes (spec §5f *What it computes*): step L's.
#[derive(Debug, Clone, Default)]
pub struct Analysis {}

/// Computes [`Analysis`] from `input` (step L).
pub fn analyse(input: &Input<'_>) -> Analysis {
    let _ = input;
    Analysis::default()
}
````

````rust
use bitcoin::bip32::Fingerprint;

use crate::paths::{LockKind, PathLock};
use crate::seating::HotEntry;
use crate::tree::AbsKind;

/// What the verb computes (spec §5f *What it computes*), over every card
/// given, in the order given (`cards[c]` is `Input::cards[c]`). Every seat
/// in it is a card seat (spec §5f *Paths*: each set `member_key_sets`
/// gives is mapped to its card seat by the shape's mapping before any
/// comparison; review r4 I-1). Built by [`analyse`]; the openings over
/// any other seat set or member come from [`openings`],
/// [`Analysis::opening`] and [`Analysis::shortfall`].
#[derive(Debug, Clone, Default)]
pub struct Analysis {
    /// Each card given, by index.
    pub cards: Vec<CardAnalysis>,
    /// The seeds the items can name (spec §5f *Seats and seeds of an
    /// ITEM*): the seed of each card seat of the positional card but its
    /// hot seat, in seat order (a seed that fills two seats once, at the
    /// first), then the positional card's hot entry's parent when it fills
    /// no seat of the positional card.
    pub seeds: Vec<SeedAnalysis>,
    /// The positional card's seats that are **named** (spec §5f *Seats and
    /// seeds of an ITEM*, last sentence): by a plain or `--destroyed` item
    /// other than `mk1@<i>`, `card` and `journal` that names their seed
    /// (the seats it fills, the hot seat when it is the hot parent's) or a
    /// carrier of it; `root` every root-made seat; `hot` the hot seat.
    pub named: BTreeSet<u8>,
    /// The sweep order (spec §5f *What it computes*): every compromised
    /// shape of every card given, as (card, shape), by `T_c`'s opening on
    /// it at members (0, s), least wait first (ties: an opening that is
    /// now before one that is now to old deposits, then the card's order,
    /// then the shape number), the shapes `T_c` has no opening on last
    /// (in card, then shape, order).
    pub sweep_order: Vec<(usize, usize)>,
    /// The live chain's base card (spec §5f *The chain*: the positional
    /// card's live base card, the first in the order given); `None` when
    /// the positional card is an addendum whose base card is not given.
    pub live_base: Option<usize>,
    /// The live chain's cards: the live base card, then each live addendum
    /// given whose live base card it is, in the order given; the
    /// positional card alone when `live_base` is `None`.
    pub live_cards: Vec<usize>,
    /// The live chain's hot seat and hot entry: the live base card's.
    pub live_hot: Option<Hot>,
    /// The live chain's **compromised seats** (spec §5f *The live chain's
    /// seats*): its card seats in `T_c` of a live card `c` that has them;
    /// for an addendum given without its base card, its new seats in its
    /// `T_c`. AT41's and AT46's \<list\>.
    pub live_compromised: BTreeSet<u8>,
    /// The live chain's **gone seats**, likewise (for an addendum given
    /// alone, its new seats that are gone; J3-OPEN-R1 Q2, option A).
    pub live_gone: BTreeSet<u8>,
    /// AT43's \<list\> for "then make a successor replacing seats \<list\>":
    /// `live_gone`, with `@<h>` (the live hot seat) when its parent seed has
    /// no carrier left.
    pub at43_seats: BTreeSet<u8>,
    /// AT47's \<R\>, the replaced seats: `live_compromised` and
    /// `at43_seats`, each once (spec §5f *AT47*, \<R\>).
    pub replaced: BTreeSet<u8>,
}

/// What step L computes for one card `c` given (spec §5f *What it
/// computes*, "each card `c`").
#[derive(Debug, Clone, Default)]
pub struct CardAnalysis {
    /// A card given again (its digest an earlier card's): read once, at its
    /// first copy (J1 plan review r2 s1-3 I-1, owner ruling 2026-10-15 R6,
    /// as `Chain::dup_of`), so every set of it below is empty.
    pub copy: bool,
    /// Its number of card seats, m (`Card::seat_letters`).
    pub seat_count: u8,
    /// `T_c`, the thief's keys (spec §5f *What it computes*).
    pub thief: BTreeSet<u8>,
    /// The card seats each shape uses (the placeholders of its template,
    /// mapped), by shape: [`shape_seats`].
    pub shape_seats: Vec<BTreeSet<u8>>,
    /// The compromised shapes, ascending: each that uses a seat of `T_c`.
    pub compromised: Vec<usize>,
    /// `T_c`'s opening on each shape at members (0, s) (`At::Zero`), by
    /// shape: `None` for a shape that is not compromised, or on which
    /// `T_c` signs no path.
    pub thief_openings: Vec<Option<Opening>>,
    /// The root-made seats (spec §5f *`--root-letters`*): each cold seat
    /// whose letter is in `--root-letters`, and the hot seat when its
    /// parent's letter is; empty without `--root-letters`.
    pub root_made: BTreeSet<u8>,
    /// The runner's seats on `c` (spec §5f *`--held`*, review r3 I-2):
    /// the seats a held seat's seed fills on `c` (the hot seat when that
    /// seed is `c`'s hot parent), and `c`'s hot seat when `@<h>` is in
    /// `--held` and `c`'s hot entry names the positional card's hot child.
    /// \<U\> on `c` (AT48).
    pub runner: BTreeSet<u8>,
    /// The gone seats (spec §5f *Carriers*): each seat but the hot seat
    /// that a seed with no carrier left fills, and the hot seat when its
    /// parent seed has no carrier left, `hot` is given with `--destroyed`,
    /// its hot entry names the positional card's hot child and it is not
    /// among the runner's seats on `c`.
    pub gone: BTreeSet<u8>,
    /// Its hot seat and hot entry (spec §3 *Bundle list*); an addendum's
    /// are its live base card's, when that card is given.
    pub hot: Option<Hot>,
    /// Whether the hot seat's parent seed is compromised: a plain seat or
    /// letter item names a seed of the parent's letter, or `root` is named
    /// plain and the parent is root-made (AT40's "because its parent seed
    /// is compromised").
    pub hot_parent_compromised: bool,
    /// Whether the hot seat's parent seed has no carrier left (a seed of
    /// [`Analysis::seeds`] with the parent's letter).
    pub hot_parent_no_carrier: bool,
}

/// A card's hot seat and hot entry (spec §5f; §3 *Bundle list*).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hot {
    /// The hot seat `@<h>`.
    pub seat: u8,
    /// Its hot entry: parent letter, child length, index, child letter.
    pub entry: HotEntry,
    /// Whether the entry names the positional card's hot child: the same
    /// parent, length and index (spec §5f *What it computes*, plain `hot`).
    pub same_child: bool,
}

/// A seed as *Seats and seeds of an ITEM* binds it (spec §5f): the letter
/// of the positional card's seat it fills, and that seat's Fingerprints
/// entry, where the card carries one; a letter item's seed has no
/// fingerprint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SeedKey {
    /// Its letter (0 = A … 15 = P).
    pub letter: u8,
    /// Its master fingerprint, where the positional card gives one.
    pub fp: Option<Fingerprint>,
}

impl SeedKey {
    /// The seats of `card` this seed **fills** (spec §5f *Seats and seeds
    /// of an ITEM*): every card seat with its letter, and, where both the
    /// card and this key give a fingerprint, the same one; and `card`'s hot
    /// seat when `hot`, its hot seat and entry, names this letter as the
    /// parent.
    pub fn fills(&self, card: &Card, hot: Option<&Hot>) -> BTreeSet<u8> {
        let fps = &card.card_seats().fingerprints;
        let mut out: BTreeSet<u8> = BTreeSet::new();
        for (j, l) in card.seat_letters.iter().enumerate() {
            let fp_ok = match (self.fp, fps.get(j).copied().flatten()) {
                (Some(a), Some(b)) => a == b,
                _ => true,
            };
            if *l == self.letter && fp_ok {
                if let Ok(j) = u8::try_from(j) {
                    out.insert(j);
                }
            }
        }
        if let Some(h) = hot {
            if h.entry.parent == self.letter {
                out.insert(h.seat);
            }
        }
        out
    }
}

/// What step L computes for one seed (spec §5f *Compromised seeds*,
/// *Carriers*).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeedAnalysis {
    /// The seed.
    pub key: SeedKey,
    /// The seats it fills on each card given, by card ([`SeedKey::fills`];
    /// empty on a copy).
    pub fills: Vec<BTreeSet<u8>>,
    /// Whether it is root-made: its letter is in `--root-letters`.
    pub root_made: bool,
    /// Whether it is compromised: a plain seat or letter item names it, or
    /// `root` is named plain and it is root-made.
    pub compromised: bool,
    /// Whether an `ms1@` item names it, plain or with `--destroyed`.
    pub ms1_named: bool,
    /// Whether the root plate is a plate of it (it is root-made).
    pub root_plate: bool,
    /// Whether its own ms1 plate is a plate of it: it is not root-made, or
    /// an `ms1@` item names it (J3-OPEN Q4, option D).
    pub ms1_plate: bool,
    /// **No plate left**: every plate of it is named with `--destroyed`
    /// (`root` for the root plate, `ms1@` for its ms1 plate).
    pub no_plate_left: bool,
    /// A `signer@` item naming it is given with `--destroyed`.
    pub signer_destroyed: bool,
    /// A seat it fills, other than the hot seat, is among the runner's
    /// seats on some card given (spec §5f *`--held`*).
    pub held: bool,
    /// **No carrier left**: no plate left, a `signer@` item naming it
    /// given with `--destroyed`, and not `held`.
    pub no_carrier_left: bool,
}

/// Computes [`Analysis`] from `input` (spec §5f *What it computes*), once
/// the verb's steps 1 to 7 have passed: every seat, letter and item of
/// `input` is then one the positional card has.
pub fn analyse(input: &Input<'_>) -> Analysis {
    let cards = input.cards;
    let Some(pos) = cards.first() else {
        return Analysis::default();
    };
    let n = cards.len();
    let in_rl = |l: u8| input.root_letters.is_some_and(|r| r.contains(&l));
    let copy: Vec<bool> = (0..n).map(|c| input.chain.dup_of(c).is_some()).collect();
    let entries: Vec<Option<(u8, HotEntry)>> =
        (0..n).map(|c| hot_of(cards, input.chain, c)).collect();
    let pos_entry = entries[0].map(|(_, e)| e);
    let hot: Vec<Option<Hot>> = entries
        .iter()
        .map(|h| {
            h.map(|(seat, entry)| Hot {
                seat,
                entry,
                same_child: pos_entry.is_some_and(|p| {
                    p.parent == entry.parent && p.length == entry.length && p.index == entry.index
                }),
            })
        })
        .collect();
    let pos_hot_seat = hot[0].map(|h| h.seat);
    let all_items = || input.plain.iter().chain(input.destroyed.iter());
    let names = |it: &Item, key: &SeedKey| {
        it.seat_ref().and_then(|r| seed_key(pos, r)).as_ref() == Some(key)
    };
    let held: BTreeSet<u8> = match input.held {
        Held::None => BTreeSet::new(),
        Held::Seats(s) => s.clone(),
    };

    // Per card: the root-made seats and the runner's seats.
    let root_made: Vec<BTreeSet<u8>> = (0..n)
        .map(|c| {
            if copy[c] {
                return BTreeSet::new();
            }
            let hs = hot[c].map(|h| h.seat);
            let mut out: BTreeSet<u8> = (0..cards[c].seat_letters.len())
                .filter_map(|j| u8::try_from(j).ok())
                .filter(|&j| Some(j) != hs && in_rl(cards[c].seat_letters[usize::from(j)]))
                .collect();
            if let Some(h) = hot[c] {
                if in_rl(h.entry.parent) {
                    out.insert(h.seat);
                }
            }
            out
        })
        .collect();
    let runner: Vec<BTreeSet<u8>> = (0..n)
        .map(|c| {
            let mut out = BTreeSet::new();
            if copy[c] {
                return out;
            }
            for &i in &held {
                if Some(i) == pos_hot_seat {
                    if let Some(h) = hot[c] {
                        if h.same_child {
                            out.insert(h.seat);
                        }
                    }
                } else if let Some(k) = seed_key(pos, SeatRef::Seat(i)) {
                    out.extend(k.fills(&cards[c], hot[c].as_ref()));
                }
            }
            out
        })
        .collect();

    // The seeds.
    let mut keys: Vec<SeedKey> = Vec::new();
    for i in 0..pos.seat_letters.len() {
        let Ok(i) = u8::try_from(i) else { continue };
        if Some(i) == pos_hot_seat {
            continue;
        }
        if let Some(k) = seed_key(pos, SeatRef::Seat(i)) {
            if !keys.contains(&k) {
                keys.push(k);
            }
        }
    }
    if let Some(h) = hot[0] {
        if !pos.seat_letters.contains(&h.entry.parent) {
            keys.push(SeedKey {
                letter: h.entry.parent,
                fp: None,
            });
        }
    }
    let seeds: Vec<SeedAnalysis> = keys
        .into_iter()
        .map(|key| {
            let fills: Vec<BTreeSet<u8>> = (0..n)
                .map(|c| {
                    if copy[c] {
                        BTreeSet::new()
                    } else {
                        key.fills(&cards[c], hot[c].as_ref())
                    }
                })
                .collect();
            let root_made = in_rl(key.letter);
            let compromised = input.plain.iter().any(|it| names(it, &key))
                || (root_made && input.plain.contains(&Item::Root));
            let ms1_named = all_items().any(|it| matches!(it, Item::Ms1(_)) && names(it, &key));
            let root_plate = root_made;
            let ms1_plate = !root_made || ms1_named;
            let no_plate_left = (!root_plate || input.destroyed.contains(&Item::Root))
                && (!ms1_plate
                    || input
                        .destroyed
                        .iter()
                        .any(|it| matches!(it, Item::Ms1(_)) && names(it, &key)));
            let signer_destroyed = input
                .destroyed
                .iter()
                .any(|it| matches!(it, Item::Signer(_)) && names(it, &key));
            let held = (0..n).any(|c| {
                let hs = hot[c].map(|h| h.seat);
                fills[c]
                    .iter()
                    .any(|j| Some(*j) != hs && runner[c].contains(j))
            });
            SeedAnalysis {
                key,
                fills,
                root_made,
                compromised,
                ms1_named,
                root_plate,
                ms1_plate,
                no_plate_left,
                signer_destroyed,
                held,
                no_carrier_left: no_plate_left && signer_destroyed && !held,
            }
        })
        .collect();

    // Per card: T_c, the shapes, the gone seats.
    let mut out_cards: Vec<CardAnalysis> = Vec::with_capacity(n);
    for c in 0..n {
        let card = &cards[c];
        let seat_count = u8::try_from(card.seat_letters.len()).unwrap_or(u8::MAX);
        let h = hot[c];
        if copy[c] {
            out_cards.push(CardAnalysis {
                copy: true,
                seat_count,
                hot: h,
                ..CardAnalysis::default()
            });
            continue;
        }
        let mut thief = BTreeSet::new();
        for it in input.plain {
            match it {
                Item::Seed(r) | Item::Ms1(r) | Item::Signer(r) => {
                    if let Some(k) = seed_key(pos, *r) {
                        thief.extend(k.fills(card, h.as_ref()));
                    }
                }
                Item::Root => thief.extend(root_made[c].iter().copied()),
                Item::Hot => {
                    if let Some(h) = h {
                        if h.same_child {
                            thief.insert(h.seat);
                        }
                    }
                }
                Item::Mk1(_) | Item::Card | Item::Journal => {}
            }
        }
        let hot_parent_compromised = h.is_some_and(|h| {
            input.plain.iter().any(|it| {
                it.seat_ref()
                    .and_then(|r| seed_key(pos, r))
                    .is_some_and(|k| k.letter == h.entry.parent)
            }) || (input.plain.contains(&Item::Root) && in_rl(h.entry.parent))
        });
        let hot_parent_no_carrier = h.is_some_and(|h| {
            seeds
                .iter()
                .any(|s| s.no_carrier_left && s.key.letter == h.entry.parent)
        });
        let mut gone = BTreeSet::new();
        for s in seeds.iter().filter(|s| s.no_carrier_left) {
            gone.extend(
                s.fills[c]
                    .iter()
                    .copied()
                    .filter(|j| Some(*j) != h.map(|h| h.seat)),
            );
        }
        if let Some(h) = h {
            if h.same_child
                && input.destroyed.contains(&Item::Hot)
                && !runner[c].contains(&h.seat)
                && hot_parent_no_carrier
            {
                gone.insert(h.seat);
            }
        }
        let shape_seats: Vec<BTreeSet<u8>> = (0..card.shape_count())
            .map(|k| shape_seats(card, k))
            .collect();
        let compromised: Vec<usize> = (0..shape_seats.len())
            .filter(|&k| !shape_seats[k].is_disjoint(&thief))
            .collect();
        let thief_openings: Vec<Option<Opening>> = (0..shape_seats.len())
            .map(|k| {
                if compromised.contains(&k) {
                    openings(card, k, &thief, At::Zero, input.tip)
                } else {
                    None
                }
            })
            .collect();
        out_cards.push(CardAnalysis {
            copy: false,
            seat_count,
            thief,
            shape_seats,
            compromised,
            thief_openings,
            root_made: root_made[c].clone(),
            runner: runner[c].clone(),
            gone,
            hot: h,
            hot_parent_compromised,
            hot_parent_no_carrier,
        });
    }

    // The named seats of the positional card.
    let mut named = BTreeSet::new();
    for it in all_items() {
        match it {
            Item::Seed(r) | Item::Ms1(r) | Item::Signer(r) => {
                if let Some(k) = seed_key(pos, *r) {
                    named.extend(k.fills(pos, hot[0].as_ref()));
                }
            }
            Item::Root => named.extend(root_made[0].iter().copied()),
            Item::Hot => named.extend(pos_hot_seat),
            Item::Mk1(_) | Item::Card | Item::Journal => {}
        }
    }

    // The sweep order.
    let mut sweep_order: Vec<(usize, usize)> = Vec::new();
    for (c, ca) in out_cards.iter().enumerate() {
        sweep_order.extend(ca.compromised.iter().map(|&k| (c, k)));
    }
    sweep_order.sort_by_key(|&(c, k)| match &out_cards[c].thief_openings[k] {
        Some(o) => (false, o.wait, o.wait == 0 && o.has_relative(), c, k),
        None => (true, 0, false, c, k),
    });

    // The live chain.
    let live_base = input.chain.live_base_of(0);
    let live_cards: Vec<usize> = match live_base {
        Some(b) => {
            let mut v = vec![b];
            v.extend((0..n).filter(|&i| {
                cards[i].header.is_addendum()
                    && !copy[i]
                    && !input.chain.is_retired(i)
                    && input.chain.live_base_of(i) == Some(b)
            }));
            v
        }
        None => vec![0],
    };
    let alone = live_base.is_none() && pos.header.is_addendum();
    let new_seats = new_seats_of(pos);
    let mut live_compromised = BTreeSet::new();
    let mut live_gone = BTreeSet::new();
    for &c in &live_cards {
        live_compromised.extend(out_cards[c].thief.iter().copied());
        live_gone.extend(out_cards[c].gone.iter().copied());
    }
    if alone {
        live_compromised.retain(|j| new_seats.contains(j));
        live_gone.retain(|j| new_seats.contains(j));
    }
    let live_hot = live_base.and_then(|b| hot[b]);
    let mut at43_seats = live_gone.clone();
    if let (Some(b), Some(h)) = (live_base, live_hot) {
        if out_cards[b].hot_parent_no_carrier {
            at43_seats.insert(h.seat);
        }
    }
    let replaced: BTreeSet<u8> = live_compromised.union(&at43_seats).copied().collect();
    Analysis {
        cards: out_cards,
        seeds,
        named,
        sweep_order,
        live_base,
        live_cards,
        live_hot,
        live_compromised,
        live_gone,
        at43_seats,
        replaced,
    }
}

impl Analysis {
    /// The seed `r` names (a seat of the positional card, or a letter),
    /// among [`Analysis::seeds`].
    pub fn seed_of(&self, input: &Input<'_>, r: SeatRef) -> Option<&SeedAnalysis> {
        let key = seed_key(input.cards.first()?, r)?;
        self.seeds.iter().find(|s| s.key == key)
    }

    /// [`openings`] on shape `k` of card `c`.
    pub fn opening(
        &self,
        input: &Input<'_>,
        c: usize,
        k: usize,
        seats: &BTreeSet<u8>,
        at: At,
    ) -> Option<Opening> {
        openings(input.cards.get(c)?, k, seats, at, input.tip)
    }

    /// [`slot_epochs`] of slot `s` of shape `k` of card `c`.
    pub fn slot_epochs(
        &self,
        input: &Input<'_>,
        c: usize,
        k: usize,
        s: usize,
    ) -> Option<SlotEpochs> {
        slot_epochs(input.cards.get(c)?, k, s, input.tip)
    }

    /// The surviving seats of card `c` (AT43): its card seats that are not
    /// gone.
    pub fn survivors(&self, c: usize) -> BTreeSet<u8> {
        let Some(ca) = self.cards.get(c) else {
            return BTreeSet::new();
        };
        (0..ca.seat_count)
            .filter(|j| !ca.gone.contains(j))
            .collect()
    }

    /// The seats AT48's "With \<letters\>" clause may draw on, on card `c`:
    /// its card seats not in \<U\> (the runner's seats on `c`), not in `T_c`
    /// and not gone (spec §5f *AT48*).
    pub fn at48_draw(&self, c: usize) -> BTreeSet<u8> {
        let Some(ca) = self.cards.get(c) else {
            return BTreeSet::new();
        };
        (0..ca.seat_count)
            .filter(|j| !ca.runner.contains(j) && !ca.thief.contains(j) && !ca.gone.contains(j))
            .collect()
    }

    /// AT48's shortfall on shape `k` of card `c`: [`shortfall`] with \<U\>
    /// the runner's seats on `c` and the seats [`Analysis::at48_draw`]
    /// gives.
    pub fn shortfall(&self, input: &Input<'_>, c: usize, k: usize) -> Option<Shortfall> {
        let ca = self.cards.get(c)?;
        shortfall(
            input.cards.get(c)?,
            k,
            &ca.runner,
            &self.at48_draw(c),
            input.tip,
        )
    }

    /// The letter of live chain seat `i` (spec §5f *The live chain's
    /// seats*): the letter the first live card that has the seat gives it
    /// (the hot seat's: its child letter).
    pub fn live_letter(&self, input: &Input<'_>, i: u8) -> Option<u8> {
        self.live_cards.iter().find_map(|&c| {
            input
                .cards
                .get(c)?
                .seat_letters
                .get(usize::from(i))
                .copied()
        })
    }
}
````

#### Edit L2: `crates/mr-codec/src/lost.rs` (replace)

````rust
/// The opening on shape `k` of `card` of the card seats `seats`, read at
/// the members `at` (spec §5f *Paths*): the opening of the path the set
/// signs with the least wait (ties: a path with no relative lock first,
/// then the lower slot, then the path's order in `member_key_sets`);
/// `None` when it signs no path of the shape (or `k` is past the card's
/// shapes). Step L's.
pub fn openings(card: &Card, k: usize, seats: &BTreeSet<u8>, at: At, tip: Tip) -> Option<Opening> {
    let _ = (card, k, seats, at, tip);
    None
}
````

````rust
/// The opening on shape `k` of `card` of the card seats `seats`, read at
/// the members `at` (spec §5f *Paths*): the opening of the path the set
/// signs with the least wait (ties: a path with no relative lock first,
/// then the lower slot, then the path's order in `member_key_sets`);
/// `None` when it signs no path of the shape (or `k` is past the card's
/// shapes). Each path's keys and signing sets are read from
/// `Evaluator::member_key_sets` and mapped to card seats by the shape's
/// [`crate::paths::CardSeatMap`] before they are compared with `seats`
/// (review r4 I-1); a member that is not valid, or that
/// `member_key_sets` refuses, holds no path.
pub fn openings(card: &Card, k: usize, seats: &BTreeSet<u8>, at: At, tip: Tip) -> Option<Opening> {
    let shape = card.shape(k).ok()?;
    let ev = shape.evaluator();
    let map = shape.card_seat_map();
    let members: Vec<(u64, usize)> = match at {
        At::Zero => (0..ev.slot_count()).map(|s| (0, s)).collect(),
        At::Es => (0..ev.slot_count())
            .filter_map(|s| slot_epochs(card, k, s, tip).map(|x| (x.e_s, s)))
            .collect(),
        At::Member { e, s } => vec![(e, s)],
    };
    let mut best: Option<Opening> = None;
    for (e, s) in members {
        if !ev.member_valid(e, s) {
            continue;
        }
        let Ok(sets) = ev.member_key_sets(e, s) else {
            continue;
        };
        for (path_index, (path, quorum)) in map.key_sets_to_card(&sets).into_iter().enumerate() {
            let Some(signers) = smallest_within(ev, &map, s, &path, &quorum, seats) else {
                continue;
            };
            let (form, wait) = form_of(&path.locks, tip);
            let o = Opening {
                form,
                wait,
                epoch: e,
                slot: s,
                path_index,
                path,
                quorum,
                signers,
            };
            if best.as_ref().is_none_or(|b| o.order() < b.order()) {
                best = Some(o);
            }
        }
    }
    best
}

impl Opening {
    /// Whether its wait is 0: it is now, or now to old deposits.
    pub fn wait_zero(&self) -> bool {
        self.wait == 0
    }

    /// Whether it has a relative part.
    pub fn has_relative(&self) -> bool {
        matches!(self.form, Form::Relative(_) | Form::Both(_, _))
    }

    /// The order of *Paths*' ties: the least wait, then no relative lock
    /// first, then the lower slot, then the path's order.
    fn order(&self) -> (i64, bool, usize, usize) {
        (self.wait, self.has_relative(), self.slot, self.path_index)
    }
}

/// Slot s's e_s and E_s (spec §5f *Paths*; review r1 I-5, r2 I-3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SlotEpochs {
    /// e_s: the lowest epoch e at which every absolute lock of member (e,
    /// s) is unreached at the tip, e over the slot's valid members; E_s
    /// when none has every absolute lock unreached.
    pub e_s: u64,
    /// E_s, the slot's last valid epoch: its valid members are (0, s) …
    /// (E_s, s) (spec §5 *Member (e, s) is valid*).
    pub last: u64,
}

/// Slot `s` of shape `k` of `card`'s [`SlotEpochs`] at `tip`; `None` when
/// the slot has no valid member. A lock is reached when its value is at
/// most the tip's on its axis (`--height` for a height lock, `--time` for
/// a time lock), as `member --for-spend` reads it: a lock equal to the tip
/// is reached (J3-OPEN-R1 Q3, option D). Every lock value is
/// non-decreasing in e (spec §5), so the epochs with every lock unreached
/// are the ones from e_s on, found by bisection.
pub fn slot_epochs(card: &Card, k: usize, s: usize, tip: Tip) -> Option<SlotEpochs> {
    let ev = card.shape(k).ok()?.evaluator();
    let last = ev.last_valid_epoch(s)?;
    let unreached = |e: u64| {
        ev.member(e, s).is_ok_and(|m| {
            m.locks.iter().all(|l| match l.kind {
                AbsKind::Height => l.value > tip.height,
                AbsKind::Time => l.value > tip.time,
            })
        })
    };
    if !unreached(last) {
        return Some(SlotEpochs { e_s: last, last });
    }
    let (mut lo, mut hi) = (0u64, last);
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if unreached(mid) {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    Some(SlotEpochs { e_s: lo, last })
}

/// The card seats shape `k` of `card` uses: the placeholders of its
/// template (`Walk::root`'s keys), each mapped to its card seat (spec §5f
/// *Compromised seeds, seats and shapes*: "a shape that uses a
/// compromised seat"); empty past the card's shapes.
pub fn shape_seats(card: &Card, k: usize) -> BTreeSet<u8> {
    let Ok(shape) = card.shape(k) else {
        return BTreeSet::new();
    };
    let mut keys = Vec::new();
    shape.evaluator().walk().root.key_order(&mut keys);
    shape
        .card_seat_map()
        .set_to_card(&keys.into_iter().collect())
}

/// AT48's shortfall (spec §5f *AT48*): the fewest seats of a set it may
/// draw on that, with \<U\>, sign a path whose opening is now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shortfall {
    /// Every alternative of that size, card seats, each once, in order
    /// (by seats); `[{}]` when \<U\> alone signs such a path.
    pub alternatives: Vec<BTreeSet<u8>>,
    /// The member's epoch e_s of the path.
    pub epoch: u64,
    /// The member's slot.
    pub slot: usize,
    /// The path's place in `member_key_sets(e_s, s)`.
    pub path_index: usize,
    /// The path, in card seats.
    pub path: Path,
    /// What signs it, in card seats.
    pub quorum: Quorum,
}

/// The [`Shortfall`] of \<U\> `u` on shape `k` of `card`, drawing on the
/// card seats `draw` (AT48: seats not in \<U\>, not in `T_c`, not gone),
/// over the paths whose opening is now at the members (e_s, s), s each
/// slot (spec §5f *Paths*: \<U\>'s "With \<letters\>" clause reads them
/// there): the path needing the fewest seats of `draw` (ties: the lower
/// slot, then the path's order in `member_key_sets`), with every
/// alternative of that size on that path (as `member --for-spend`'s
/// shortfall lists every nearest set of one path); `None` when no such
/// path can be signed with `draw`.
pub fn shortfall(
    card: &Card,
    k: usize,
    u: &BTreeSet<u8>,
    draw: &BTreeSet<u8>,
    tip: Tip,
) -> Option<Shortfall> {
    let shape = card.shape(k).ok()?;
    let ev = shape.evaluator();
    let map = shape.card_seat_map();
    let mut best: Option<Shortfall> = None;
    for s in 0..ev.slot_count() {
        let Some(se) = slot_epochs(card, k, s, tip) else {
            continue;
        };
        if !ev.member_valid(se.e_s, s) {
            continue;
        }
        let Ok(sets) = ev.member_key_sets(se.e_s, s) else {
            continue;
        };
        for (path_index, (path, quorum)) in map.key_sets_to_card(&sets).into_iter().enumerate() {
            if form_of(&path.locks, tip).0 != Form::Now {
                continue;
            }
            let Some(alternatives) = fewest_with(ev, &map, s, &path, &quorum, u, draw) else {
                continue;
            };
            let d = alternatives.first().map_or(0, BTreeSet::len);
            if best
                .as_ref()
                .is_none_or(|b| d < b.alternatives.first().map_or(0, BTreeSet::len))
            {
                best = Some(Shortfall {
                    alternatives,
                    epoch: se.e_s,
                    slot: s,
                    path_index,
                    path,
                    quorum,
                });
            }
        }
    }
    best
}

/// The seed a seat of `card` (the positional card) or a letter names
/// (spec §5f *Seats and seeds of an ITEM*): the seat's letter and its
/// Fingerprints entry, or the letter alone; `None` for a seat the card
/// does not have.
pub fn seed_key(card: &Card, r: SeatRef) -> Option<SeedKey> {
    match r {
        SeatRef::Seat(i) => Some(SeedKey {
            letter: *card.seat_letters.get(usize::from(i))?,
            fp: card
                .card_seats()
                .fingerprints
                .get(usize::from(i))
                .copied()
                .flatten(),
        }),
        SeatRef::Letter(l) => Some(SeedKey {
            letter: l,
            fp: None,
        }),
    }
}

/// Addendum `c`'s own base card among `cards`: the base card whose set id
/// is its `parent_set_id`, retired or not (spec §5f *Seats and seeds of an
/// ITEM*; J3 plan review r1 L I-1); `None` for a base card or when that
/// card is not given.
pub fn own_base_of(cards: &[Card], c: usize) -> Option<usize> {
    match cards.get(c)?.header.link {
        Some(crate::header::CardLink::Addendum { parent_set_id, .. }) => {
            (0..cards.len()).find(|&j| {
                !cards[j].header.is_addendum() && *cards[j].set_id().as_bytes() == parent_set_id
            })
        }
        _ => None,
    }
}

/// Card `c`'s hot seat and hot entry: the seat whose letter is the child
/// letter of its bundle list's child entry (`chain::hot_seat`), and that
/// entry; an addendum's (which carries no bundle list, spec §5d) are its
/// own base card's ([`own_base_of`]), else its live base card's, when that
/// card is given and the seat is one the addendum has.
fn hot_of(cards: &[Card], chain: &Chain, c: usize) -> Option<(u8, HotEntry)> {
    let src = if cards.get(c)?.header.is_addendum() {
        own_base_of(cards, c).or_else(|| chain.live_base_of(c))?
    } else {
        c
    };
    let card = cards.get(src)?;
    let seat = crate::chain::hot_seat(card)?;
    let letter = *card.seat_letters.get(usize::from(seat))?;
    let entry = crate::handout::child_entries(card.header.bundle.as_deref().unwrap_or(&[]))
        .into_iter()
        .find(|h| h.child_letter == letter)?;
    (usize::from(seat) < cards[c].seat_letters.len()).then_some((seat, entry))
}

/// An addendum's new seats, m_a − n_new … m_a − 1 (spec §5d *The
/// addendum*); none on a base card.
fn new_seats_of(card: &Card) -> BTreeSet<u8> {
    match card.header.link {
        Some(crate::header::CardLink::Addendum { n_new, .. }) => {
            let m = u8::try_from(card.seat_letters.len()).unwrap_or(u8::MAX);
            (m.saturating_sub(n_new)..m).collect()
        }
        _ => BTreeSet::new(),
    }
}

/// A path's opening and wait from its locks (spec §5f *Paths*): the
/// latest absolute lock (the one with the most wait; on a tie a height
/// lock) when one is unreached, the longest relative lock (at 600 s a
/// block against 512 s a unit; on a tie a block lock).
fn form_of(locks: &[PathLock], tip: Tip) -> (Form, i64) {
    let mut abs: Option<(i64, Abs)> = None;
    for l in locks.iter().filter(|l| l.kind.is_absolute()) {
        let (w, a) = match l.kind {
            LockKind::Height => ((l.value - tip.height).max(0), Abs::Height(l.value)),
            _ => (
                ((l.value - tip.time).max(0) + 599) / 600,
                Abs::Time(l.value),
            ),
        };
        let better = abs.as_ref().is_none_or(|(bw, ba)| {
            w > *bw || (w == *bw && matches!(a, Abs::Height(_)) && matches!(ba, Abs::Time(_)))
        });
        if better {
            abs = Some((w, a));
        }
    }
    let wait = abs.as_ref().map_or(0, |(w, _)| *w);
    let abs = abs.filter(|(w, _)| *w > 0).map(|(_, a)| a);
    let mut rel: Option<(i64, Rel)> = None;
    for l in locks.iter().filter(|l| !l.kind.is_absolute()) {
        let (sec, r) = match l.kind {
            LockKind::Blocks => (l.value * 600, Rel::Blocks(l.value)),
            _ => (
                l.value * 512,
                Rel::Time {
                    units: l.value,
                    days: l.value * 512 / 86_400,
                },
            ),
        };
        let better = rel.as_ref().is_none_or(|(bs, br)| {
            sec > *bs
                || (sec == *bs && matches!(r, Rel::Blocks(_)) && matches!(br, Rel::Time { .. }))
        });
        if better {
            rel = Some((sec, r));
        }
    }
    let form = match (abs, rel.map(|(_, r)| r)) {
        (None, None) => Form::Now,
        (None, Some(r)) => Form::Relative(r),
        (Some(a), None) => Form::Absolute(a),
        (Some(a), Some(r)) => Form::Both(a, r),
    };
    (form, wait)
}

/// Whether the card seats `set` sign `path` of slot `s` by the tree
/// (`Evaluator::min_signers_within`, called in the shape's local seats;
/// it reads the path's leaves and locks, never its keys).
fn signs_by_tree(
    ev: &crate::eval::Evaluator,
    map: &crate::paths::CardSeatMap,
    s: usize,
    path: &Path,
    set: &BTreeSet<u8>,
) -> bool {
    ev.min_signers_within(s, path, &map.set_to_local(set))
        .ok()
        .flatten()
        .is_some()
}

/// The `d`-subsets of `items` (ascending), in lexicographic order.
fn subsets(items: &[u8], d: usize) -> Vec<BTreeSet<u8>> {
    if d == 0 {
        return vec![BTreeSet::new()];
    }
    let mut out = Vec::new();
    for (i, x) in items.iter().enumerate() {
        if items.len() - i < d {
            break;
        }
        for mut rest in subsets(&items[i + 1..], d - 1) {
            rest.insert(*x);
            out.push(rest);
        }
    }
    out
}

/// The smallest minimal signing set of `path` within the card seats
/// `seats` (ties: the lowest seat numbers): the first of its
/// [`Quorum::Sets`] within `seats` (they are ordered by size, then by
/// seats); past `MAX_KEY_SETS` ([`Quorum::Groups`], [`Quorum::Over`]),
/// the first subset of `seats` among the path's keys, by size then seats,
/// that signs it by the tree. `None` when `seats` do not sign it.
fn smallest_within(
    ev: &crate::eval::Evaluator,
    map: &crate::paths::CardSeatMap,
    s: usize,
    path: &Path,
    quorum: &Quorum,
    seats: &BTreeSet<u8>,
) -> Option<BTreeSet<u8>> {
    if let Quorum::Sets(v) = quorum {
        return v.iter().find(|x| x.is_subset(seats)).cloned();
    }
    let cand: Vec<u8> = path.keys.intersection(seats).copied().collect();
    (0..=cand.len()).find_map(|d| {
        subsets(&cand, d)
            .into_iter()
            .find(|x| signs_by_tree(ev, map, s, path, x))
    })
}

/// The fewest seats of `draw` that with `u` sign `path`, every
/// alternative of that size (in order); `None` when `u` and `draw`
/// together do not sign it.
fn fewest_with(
    ev: &crate::eval::Evaluator,
    map: &crate::paths::CardSeatMap,
    s: usize,
    path: &Path,
    quorum: &Quorum,
    u: &BTreeSet<u8>,
    draw: &BTreeSet<u8>,
) -> Option<Vec<BTreeSet<u8>>> {
    if let Quorum::Sets(v) = quorum {
        let needs: BTreeSet<BTreeSet<u8>> = v
            .iter()
            .map(|m| m.difference(u).copied().collect::<BTreeSet<u8>>())
            .filter(|need| need.is_subset(draw))
            .collect();
        let d = needs.iter().map(BTreeSet::len).min()?;
        return Some(needs.into_iter().filter(|x| x.len() == d).collect());
    }
    let cand: Vec<u8> = path
        .keys
        .intersection(draw)
        .filter(|x| !u.contains(x))
        .copied()
        .collect();
    (0..=cand.len()).find_map(|d| {
        let alts: Vec<BTreeSet<u8>> = subsets(&cand, d)
            .into_iter()
            .filter(|a| signs_by_tree(ev, map, s, path, &a.union(u).copied().collect()))
            .collect();
        (!alts.is_empty()).then_some(alts)
    })
}
````

#### Step 3's run

```sh
python3 scripts/plan-edits.py design/PLAN_build_fold-j3.md --step L
```

Expected: `plan-edits: applied 2 edit(s) of step L to 1 file(s)`. Then run:

```sh
cargo build --locked --all-targets > target/gate/L-build.log 2>&1; echo "build exit $?"
cargo fmt --check; echo "fmt exit $?"
cargo clippy --locked --all-targets -- -D warnings > target/gate/L-clippy.log 2>&1; echo "clippy exit $?"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features > target/gate/L-rustdoc.log 2>&1; echo "rustdoc exit $?"
cargo test --locked --doc > target/gate/L-doctest.log 2>&1; echo "doctest exit $?"
cargo nextest run --locked --no-fail-fast > target/gate/L.log 2>&1; echo "nextest exit $?"
grep -E '^ +Summary' target/gate/L.log
python3 scripts/trace-quote-check.py; echo "trace-quote exit $?"
```

then the plan's step checker for letter `L` over `target/gate/L.log`
(the lead's §4 checker). Expected: `build exit 0`, `fmt exit 0`,
`clippy exit 0`, `rustdoc exit 0`, `doctest exit 0`, `nextest exit 100`
(rows homed after L fail; the lead fills the count), `trace-quote exit
0`, and the checker's last line `step-ok`. Measured by this section's
author on `2abac883` + L's RED (R201, R202) + L (the lead's
`sec-check.py L target/gate/L.log L`, only L's row present): `nextest
exit 0`, `Summary [ 101.569s] 4013 tests run: 4013 passed, 35 skipped`
(the base's 4012 and `fj3_compute_openings_epoch0`), `step-ok`;
`rustdoc` exits 101 there on the skeleton's own
`crates/mr-codec/src/lost_text.rs:4` (`<X>` in its `//!` line, an
unclosed HTML tag), and on nothing of this step (*Machine checks*). Any
`step-FAIL`: fix this step's code; a failure this step's text does not
explain: stop and ask. Then:

```sh
git add -A crates
git status --short | grep -vE '^(A|M|D)  crates/'; echo "unexpected: $?"
git commit -m "GREEN L: fold J slice J3, the codec lost.rs" -m "Plan design/PLAN_build_fold-j3.md step 3. $(grep -E '^ +Summary' target/gate/L.log | sed 's/^ *//')"
```

Expected: `unexpected: 1`; one commit (add the attribution lines of your
system reminder with `-m`).

#### Stop questions

- L1's FIND (the skeleton's `Analysis {}` and `analyse`) or L2's FIND
  (R201's stub `openings`, its `///` lines and body) does not apply: an
  earlier block changed them; stop and ask (never edit a FIND).
- `CardSeatMap::key_sets_to_card`, `set_to_local`, `set_to_card` or
  `CardShape::card_seat_map` is not as *What exists* gives it (the lead's
  step 1): stop and ask.
- `fj3_compute_openings_epoch0` fails at L: stop and ask (it passed on the
  author's run; a failure means a block or the base moved).
- A test that is not a J3 row fails after L: stop and ask (L changes no
  printed text and no existing function).

#### Decisions

- **Decided: the API's names and shapes** (*API for wave 2*): `openings`
  is TRACE's `lost::openings` (the row's name), a free function over a
  `Card` so the codec rows call it with no `Analysis`; `Analysis` keeps no
  `Tip` (it is `Default`, the skeleton's derive) and its methods take the
  run's `Input`. Consequence: steps O, G, S and H call
  `run.analysis.opening(&run.input(), …)` or `lost::openings(…)`.
- **Decided: a card given twice is read once** (`CardAnalysis::copy`;
  `Chain::dup_of`, J1 plan review r2 s1-3 I-1, owner ruling R6): its sets
  are empty and it adds no shape to the sweep order. Consequence: the
  same card given twice lists each shape once.
- **Decided: "a shape that uses a seat"** is a seat among the shape's
  template placeholders, mapped to card seats (`shape_seats`). Measured
  equal to `CardShape::seats()` on every J3 fixture (RV's shape 1:
  `seats()` [0, 2, 1], used {0, 1, 2}; OM's shape 0: [0, 1] and {0, 1});
  it differs only for a mapping entry no placeholder uses, which a shape
  then does not use. Consequence: none on any fixture.
- **Decided: an addendum's hot seat and hot entry are its live base
  card's, for every addendum given** (spec §5f *Seats and seeds of an
  ITEM* gives it for the positional addendum): built as candidate
  question L-Q1's option A.
- **Decided: `--destroyed hot` makes card `c`'s hot seat gone only when
  `c`'s hot entry names the positional card's hot child**, as plain
  `hot` adds it to `T_c` only then: `hot` names the positional card's hot
  device, and "an item not named is presumed available" (spec §5f *The
  rule*), so another child's device keeps its carrier. Consequence: on
  HN with HN1 given, `--destroyed hot` and B's carriers destroyed leave
  HN1's hot seat (child 24/1) not gone.
- **Decided: a seed's `held`** is read on every card given (a seat it
  fills, other than that card's hot seat, among the runner's seats on
  that card), and `no_carrier_left` is per seed: a seed's letter and
  fingerprint fill the same seats wherever two cards agree, so a seed
  held on one card holds on each (spec §5f *`--held`*, review r3 I-2).
- **Decided: the seeds** `Analysis::seeds` lists are the positional
  card's seats' seeds and its seatless hot parent: no item can name any
  other seed (spec §5f *Seats and seeds of an ITEM*: "a seat ITEM names
  card seat @<i> of the positional card"), so no other seed is
  compromised by an item or has no carrier left; plain `root` reaches a
  root-made seat of any card through `root_made`, not through a seed.
- **Decided: a slot with no valid member, and a member
  `member_key_sets` refuses, hold no path** (members are read only where
  valid, §5 *Member (e, s) is valid*; `analyse` never fails: step V
  calls it after its refusals).
- **Decided: a path whose quorum is past `MAX_KEY_SETS`**
  (`Quorum::Groups`, `Quorum::Over`) **is read by the tree**: it is
  signed when `min_signers_within` (local seats) signs it; its smallest
  signing set within a seat set, and AT48's alternatives, are the first
  subsets of the seat set (of `draw`) among its keys, by size then
  seats, that sign it. Consequence: the same sets as `Quorum::Sets` would
  give, at most 2^16 tree reads for a 16-seat path (the brief's point
  "say what the triage does with a path whose quorum is not `Sets`").
- **Decided: one path's absolute and relative parts** (spec §5f *Paths*,
  "its latest absolute lock"; "each part in its axis's form"): the
  absolute part is the absolute lock with the most wait (a tie: a height
  lock), the path's wait that wait; the relative part the relative lock
  with the longest wait (blocks at 600 s against 512-s units; a tie: a
  block lock). A template never mixes kinds on one path (spec §4 (D),
  `card::template_mixes_timelocks`); only a row's added lock could.
- **Decided: a relative time lock's days** are `⌊v · 512 / 86,400⌋` (spec
  §5f *Paths*, as the openings round): 0 under one day (r1 M-6, *Deferred
  minors*). **A lock equal to the tip is reached** (`value ≤ tip` on its
  axis; spec §5f *Paths*, J3-OPEN-R1 Q3 option D; r2 M-2).
- **Decided: e_s is found by bisection** over the slot's valid members
  (0 … E_s), on `Evaluator::member(e, s)`'s locks (every absolute lock of
  the member, after the clamp): every lock value is non-decreasing in e
  (§5), so "every absolute lock unreached" holds from e_s on.
  Consequence: at most about 20 member reads a slot.
- **Decided: the sweep order's ties**: at wait 0 an opening that is now
  before one that is now to old deposits; at any wait, then the card's
  order, then the shape number; the shapes with no opening last, by card
  then shape (spec §5f *The sweep order*, exactly; its "now before now to
  old deposits" tie reaches only wait 0).
- **Decided: AT48's shortfall comes from one path**: the now path (at
  (e_s, s)) needing the fewest seats of `draw` (ties: the lower slot,
  then the path's order), with every alternative of that size on that
  path. Forced by AT48's text: one <path> ("you can sweep it now by its
  <path> path"), and an alternative from another path would not sign the
  path the line names. `[{}]` when <U> alone signs a now path (AT48 does
  not print then: <U>'s opening is now).
- **Decided: `@<h>` in AT43's list** (`at43_seats`) when the live base
  card's hot parent seed has no carrier left, whatever `--destroyed hot`
  and `--held` (spec §5f AT43: "with `@<h>` when its parent seed has no
  carrier left"), so <R> holds it then (r1 M-12, *Deferred minors*).

#### Candidate J3-PLAN-OPEN questions (decided)

- **L-Q1, decided** (J3-PLAN-OPEN Q1, option A; §3.2): every addendum
  given takes its live base card's hot seat and hot entry, as built, with
  one plan-owned sentence in §5f *Seats and seeds of an ITEM*: `create`
  refuses every addendum shape on the hot seat (chain-wide rule 8 and
  check 4; measured by the Fable architect: `create --addendum-to HN
  --shapes wsh(multi(2,@2,@3))` exits 1, "the hot seat is in one shape of
  a chain"), so no addendum shape uses the hot seat and A, B and C print
  the same lines on every reachable input. Consequence here: no code
  change and no row (the premise's refusal is J1's
  `fj1_add_chain_checks_on_new_card`); the reasoning "reaches every shape
  the hot key spends" above rests on a shape `create` refuses.

#### Deferred minors

- **`mr-fold-j3-spec-r1-deferred-minors` M-6** (a relative time lock under
  one day prints "0 days"): stays Minor. Step L builds the spec's
  rounding (`Rel::Time`'s `days` = ⌊v · 512 / 86,400⌋, 0 under one day);
  the text is O's and H's. The line errs toward urgency (such a deposit is
  spendable within the day); no command or card is wrong. Not re-graded:
  step L changes no text of it.
- **M-10** ("named" reaches the hot seat only through the "fills" rule):
  decided within the spec: `Analysis::named` takes, for each seat item,
  the seats its seed fills on the positional card, which includes the hot
  seat when the item names the hot parent's seed (measured: HN `signer@0
  --held @1`, `named` = {@0, @2}). Pinned by the TRACE leg L-planowned
  adds to `fj3_out_at49_at50_at51` (HN `signer@0 --held @1`: no line
  starts "seat @2"), which row author O writes.
- **M-12** (a seatless hot parent cannot be named in `--held`; HS with
  `--destroyed ms1@E --destroyed signer@E --held @2` gives a needless H-N
  successor): stays Minor. Built as written: `at43_seats` and `replaced`
  hold `@<h>` (measured on that run: <R> = {@2}, no seat gone). It fails
  toward a needless successor whose command runs; it needs a seatless hot
  parent, both its carriers destroyed and a holder of the hot child (two
  or more unusual conditions; RULES likelihood test).
- **`mr-fold-j3-spec-r2-deferred-minors` M-2** (a time lock equal to the
  tip is reached, one block early for time): stays Minor. Built as the
  spec says and as `member --for-spend` reads it (`slot_epochs`,
  `form_of`: `value ≤ tip`).
- **`mr-fold-j3-root-made-hot-only-parent`**: stays Minor (widened by M-12
  to every seatless hot parent): `SeedAnalysis::held` reads only seats a
  seed fills other than the hot seat, as *Carriers* says.
- **`mr-fold-j3-held-merge-other-holder`**: stays Minor: `--held` is one
  list (`CardAnalysis::runner`), the gone count right; only the wording
  "you" (AT37, AT48, AT50) addresses the union.

No deferred minor's text is changed by step L; none re-grades to C or I.

#### New wordings

None: step L prints nothing.

#### Not covered

- No row of step L pins the API items other steps print from (`Analysis`'s
  sets, `shortfall`, `slot_epochs`, `At::Es`, `At::Member`): their rows
  are homed at O, G, S and H; *Machine checks* measured every value they
  imply on this code, but a mutation of those items is caught only when
  those rows run.
- Paths past `MAX_KEY_SETS` (`Quorum::Groups`, `Quorum::Over`), mixed lock
  kinds on one path, a time-axis opening, an addendum shape on the hot
  seat (L-Q1), a template with several slots: no J3 fixture reaches them;
  the code for them was compiled and read, not run.
- The `lost_text.rs:4` rustdoc failure is the skeleton's (reported to the
  lead), not fixed here.

#### Machine checks (run by this section's author)

On `/scratch/code/shibboleth/mr-j3-sec-L` (`2abac883`; toolchain 1.85.0,
clippy 0.1.85; `CARGO_BUILD_JOBS=4 MR_REQUIRE_TOOLS=1`):

- Blocks: `python3 scripts/plan-edits.py L-red.md --step R` → `applied 2
  edit(s) of step R to 2 file(s)`; then this step's blocks → `applied 2
  edit(s) of step L to 1 file(s)`; the result equals the author's file
  byte for byte (`cmp`).
- RED (R201, R202 only): `fmt` 0, `clippy --all-targets -D warnings` 0;
  the row: `1 test run: 0 passed, 1 failed` (panic at its first `expect`,
  the stub's `None`).
- GREEN: `build` 0, `fmt` 0, `clippy` 0, `doctest` 0, `trace-quote` 0
  (`0 new, 194 allowlisted; 0 stale`); `nextest` 0, `Summary [ 101.569s]
  4013 tests run: 4013 passed, 35 skipped`; `sec-check.py L
  target/gate/L.log L` → `rows homed at or before L that fail: none`,
  `other failing tests: none`, `later rows failing: 0`, `section L: 1
  rows in the table, 1 ran`, `step-ok`. `rustdoc` (CI's command) 101,
  every error at `crates/mr-codec/src/lost_text.rs:4:32` (the skeleton's;
  `grep -E '^ *--> ' target/gate/L-rustdoc.log | sort | uniq -c` prints
  that one line).
- Mutations of `lost.rs` run against the row (each its own build and
  run, `target/gate/mut-M<n>.log`): M1, M2, M3 and M4 each `1 test run: 0 passed, 1 failed` (killed); M5 (`key_sets_to_card` dropped in `openings`) `1 test run: 1 passed` (survives this row, as *Rows homed here* says: N numbers its shapes' seats as the card does; H's RV leg kills it); the file restored (`cmp` equal) after the runs.
- `lost::openings(&rv, 1, {@1}, At::Zero, tip)` = `Some` (`Now`, path 1,
  keys {1}, signers {1}); `{@0}` → `None` (H's codec leg).

The computation against TRACE (scratch harness, not in the plan: each
run's cards made by `fj3_common`/`fj1_common`/`fj2_common` as TRACE
gives them, `analyse` on an `Input` built from them; letters as the
cards give them, X0 = J, X1 = F, Y0 = G):

| Row (run) | Expected (TRACE) | Computed |
|---|---|---|
| `fj3_verdict_at39_no_opening` (N `ms1@2 --held @0`) | `T` {F}; no opening; sweep shape 0 | `T` {@2}; shape 0 none; sweep [(0,0)] |
| `fj3_verdict_at38_one_letter` (N `signer@0 --held @1`) | shape 1 now, B alone; shape 0 none; sweep 1, 0 | shape 1 `Now` by {B}; shape 0 none; sweep [(0,1),(0,0)] |
| `fj3_verdict_at38_two_items` (N `ms1@2 signer@1 --held @0`) | shape 0 now, C and F; shape 1 now to old deposits, 52560, C; sweep 0, 1 | shape 0 `Now` {C,F}; shape 1 `Relative(Blocks(52560))` w0 {C}; sweep [(0,0),(0,1)] |
| `fj3_verdict_relative_clause` (N `@1 --held @0`) | shape 1 now to old, C; sweep 1, 0 | shape 1 `Relative(52560)` {C}; shape 0 none; sweep [(0,1),(0,0)] |
| `fj3_verdict_relative_before_absolute` (NA `@1 --held @0`) | shape 1 now to old; shape 0 at height H + 1000; sweep 1, 0 | shape 1 `Relative(52560)`; shape 0 `Absolute(Height(1001000))` w1000; sweep [(0,1),(0,0)] |
| `fj3_verdict_sweep_order_now_first` (NS `ms1@2 signer@1 --held @0`) | shape 1 now (C, F); shape 0 now to old (C); sweep 1, 0 | shape 1 `Now` {C,F}; shape 0 `Relative` w0 {C}; sweep [(0,1),(0,0)] |
| `fj3_verdict_at40` (HN `hot --held @0,@1`) | shape 1 now, X0 alone; sweep shape 1 | `T` {@2}; shape 1 `Now` {J}; sweep [(0,1)] |
| ″ (HN `signer@0 --held @1`) | AT40; sweep 0, 1 | `T` {@0,@2}, `hot_parent_compromised`; sweep [(0,0),(0,1)] |
| ″ (HN `signer@1 --held @0`) | no AT40 | `T` {@1}, `hot_parent_compromised` false |
| `fj3_verdict_root` (RN `root`, B,D, `--held @0`) | shape 0 now, B alone | `T` {@0,@1}; `Now` {B} |
| `fj3_compute_same_seed_across_cards` (S + N `ms1@0 --held @1`) | @0 in `T` on both; four shapes in the sweep order | `T` {@0} on S and N; sweep [(S,1),(N,1),(S,0),(N,0)] (shape 1s open now by B; shape 0s have none) |
| ″ (S + N `ms1@2 --held @0`) | only S's shape 0 | S `T` {@2 H}, N `T` {}; sweep [(S,0)] |
| `fj3_held_binds_by_seed` (S + N `ms1@0 --held @2`) | N's shape 0: with C and F, 2 of {B, C, F}; S's shape 0's line holds no F | <U> on S {@2 H}, on N {}; N shape 0 shortfall [{C,F}] path 0; S shape 0 shortfall [{C}] |
| `fj3_compute_hot_child_match` (HN1 + HN `hot --held @0,@1`) | only HN1's shape 1 | HN1 `T` {@2}, compromised [1]; HN `same_child` false, `T` {} |
| `fj3_compute_renumbered_shape` (RV `signer@1 --held @0`) | AT38 shape 0, then shape 1 (C alone); sweep 0, 1; no AT48 for shape 0; AT48 shape 1 with F, 2 of {B, F} | shape 0 `Now` {C}; shape 1 `Now` {C} (path 1); sweep [(0,0),(0,1)]; <U> shape 0 `Now` (e 1); shape 1 none, shortfall [{F}] on keys {0,2} |
| `fj3_destroyed_at43` (N `-d ms1@0 -d signer@0 --held @1`) | shape 0 still now by C and F; shape 1 C 52560 after each deposit; replacing @0 | gone {@0}; survivors shape 0 `Now` {C,F}; shape 1 `Relative(52560)` {C}; at43 {@0}; <R> {@0} |
| `fj3_destroyed_never` (N1P, `--held none`) | never spendable; replacing @0 | gone {@0}; survivors none; at43 {@0} |
| `fj3_destroyed_plate_only` (N `-d ms1@0 --held @0`; `-d ms1@2`) | no seat gone; B on your signer; F on its holder's | no gone; B `no_plate_left`, `held`; F `no_plate_left`, not held |
| `fj3_destroyed_root` (RN `-d root`, B,D, `--held @0`) | no seat gone; B yours, D holder's (root-made, no ms1 named) | no gone; B, D `no_plate_left`, root-made, `ms1_named` false; B held |
| `fj3_destroyed_signer_only` (N `-d signer@1`; RN `-d signer@0`) | C's signer gone, ms1 plate; B's, root plate | C `signer_destroyed`, plate left; B root-made, root plate left |
| `fj3_destroyed_root_signer_gone` (RN `-d root -d signer@0 --held @1`) | shape 0 D 52560 after each deposit; replacing @0; D on your signer | gone {@0}; survivors `Relative(52560)` {D}; at43 {@0}; D `no_plate_left`, held |
| `fj3_destroyed_rerun_adding_held` (`--held @0,@1`) | no seat gone | no gone |
| `fj3_destroyed_root_letters_clause` (RN `-d ms1@1 -d signer@1 --held none`) | @1 D gone | gone {@1} |
| `fj3_destroyed_held_is_carrier` (RN `-d root -d signer@0`, B,D, `--held @0`) | no seat gone | no gone (B held) |
| `fj3_carriers_held_signer` (N1P `--held @0`) | no seat gone | no gone |
| `fj3_at50_source_root_plate` (RN `-d ms1@0 -d signer@0`, B,D, `--held @1`) | no seat gone; B's signer gone, root plate | no gone; B `ms1_named`, root plate left, `signer_destroyed` |
| `fj3_destroyed_item_lines` (HN `-d hot --held @0`) | no AT47 (no seat gone) | no gone; <R> {} |
| `fj3_destroyed_hot_parent_compromised` (HN `signer@0 -d hot --held @1`) | `@<h>` in <R> | <R> {@0,@2} |
| `fj3_destroyed_root_letters_rerun` (RN `-d ms1@1 -d signer@1`, B,D, `--held none`) | no seat gone; D's signer gone, root plate | no gone; D root-made, plate left |
| `fj3_at48_text` (HN `hot --held @1`) | first form, D path, 52560; with B, B path | <U> {@1} `Relative(52560)` path 1; shortfall [{B}] path 0 keys {0} |
| `fj3_at48_shortfall` (N `ms1@2`, `--held none`; `--held @0`) | with B and C; with C | [{B,C}]; [{C}] |
| `fj3_at48_no_path` (N `ms1@2 --held @2`; S1P `ms1@0 --held none`) | with B or C; no path opens | [{B},{C}]; <U> none and shortfall none |
| `fj3_at48_r_empty` (N + S `ms1@2 --held @0`) | <R> empty; N's shape 0 with C | live base S; `live_compromised` {}; <R> {}; N shape 0 shortfall [{C}] |
| ″ (S + N, the re-run) | AT41 replacing @2 | <R> {@2} |
| ″ (N + S `-d ms1@2 -d signer@2 --held @0`) | no "then make a successor" | gone on N {@2}; `live_gone` {} |
| `fj3_at48_not_gone` (N `ms1@2 -d ms1@1 -d signer@1 --held @0`) | no path opens; no C | gone {@1}; <U> none; `at48_draw` {} so shortfall none |
| `fj3_at48_member_no_plates` (N `signer@0 ms1@0 --held @1,@2`) | shape 1 by the C path, first form | <U> shape 1 `Relative(52560)` path 1; shape 0 <U> `Now` |
| `fj3_held_hot_seat` (HS `hot --held @2`; `--held @0,@1`) | no AT48 for shape 1 | <U> shape 1 `Now` (X path; B path) |
| `fj3_held_hot_seat_not_parent` (HN `-d root`, B,D, `--held @2`) | no seat gone; B on its holder's signer | no gone; B `no_plate_left`, not held |
| `fj3_carriers_held_hot_seat` (HS `-d ms1@E -d signer@E -d hot --held @2`) | no seat gone | no gone (`@2` a runner's seat); at43 {@2} (M-12) |
| `fj3_at42_hot_successor_child` (HN `hot signer@0 --held @1`; `hot -d ms1@0 -d signer@0 --held @1`) | parent compromised; parent with no carrier | `hot_parent_compromised`; `hot_parent_no_carrier`, <R> {@0,@2} |
| `fj3_addendum_alone_gone_seat` (AH `-d ms1@3 -d signer@3 --held @0`) | shape 0 never; replacing @3 | live base none; gone {@3}; survivors none; at43 {@3} |
| `fj3_addendum_needs_base` (AH `ms1@3 --held @0`; AH + HN `hot`) | replacing @3; AT40 names B | `live_compromised` {@3}; AH + HN: live cards [HN, AH], `T` {@2}, sweep [(HN,1)] |
| `fj3_od_at48_reads_e_s` (OD `signer@0 --held @1`; `--height 1051560`) | B alone now; C path at height 1,051,560; with the tip at 1,051,560: 1,104,120 | `T` `Now` {B}; <U> `Absolute(Height(1051560))` e 1; then e_s 2, `Height(1104120)`; shortfall none |
| `fj3_od_at43_reads_e_s` (OD `-d ms1@0 -d signer@0 --held @1`) | frozen until 1,051,560, C | survivors `Absolute(Height(1051560))` e 1 {C} |
| `fj3_od_at43_compromised_older_epoch` (OD `signer@1 -d …`) | `T` {@1}, now; AT43 frozen; AT48 C at 1,051,560; no "as well" | `T` `Now` {C} e 0; survivors and <U> `Absolute(1051560)` e 1; `at48_draw` {} |
| `fj3_om_at43_not_compromised_older_epoch` (OM `ms1@2 -d …`) | `T` {@2}; shape 1 compromised, not 0; both frozen; AT48 no path | `T` {@2}, compromised [1]; survivors shape 0 {C}, shape 1 {F}, each `Absolute(1051560)`; <U> shape 1 none, shortfall none |
| `fj3_od_e_s_past_slot_end` (OD, `--height 499951080`) | e_0 = 9,493; still now by C | e_s = E_s = 9493; survivors `Now` {C} |
| `fj3_hot_counted_as_gone_line` (HS `-d ms1@E -d signer@E -d hot --held none`) | hot seat gone; shape 1 still now by B; replacing @2 | gone {@2}; survivors shape 1 `Now` {B}; at43 {@2} |
| `fj3_at47_text_carry_over` (N `ms1@2 --held @0`) | <R> @2 | <R> {@2} |
| `fj3_at47_root_line` (RN `root`, B,D, `--held @0`) | <R> @0, @1 | <R> {@0,@1} |
| `fj3_at47_hs_text` (HN `signer@0 --held @1`); `fj3_at47_hn_text` (HS `signer@E --held @0,@1`) | <R> @0, @2; <R> @2 | {@0,@2}; {@2} |
| `fj3_retired_hot_warning` (HN + HN1 `hot --held @0,@1`) | (the warning; V's) | live base HN1, its `same_child` false, <R> {} |

Every computed value agrees with its row. One reading for row author O:
`fj3_compute_same_seed_across_cards` lists the four shapes "in the sweep
order"; the order the rule gives (and this code) is shape 1 of card
<dS>, shape 1 of card <dN>, shape 0 of card <dS>, shape 0 of card <dN>,
not the order the row writes them in.
