# FIX: mr sweep-1122b, two heir Criticals and two Importants

Author: Claude Opus 5.5 (claude-opus-5-5), 2026-11-22. Brief: coordinator `briefs/fix-doc-mr-sweep-1122b.md`.
Base: mr `origin/master` 169074cc (FIX_sweep_1122, mr#220, landed; Rust 1.85.0). Toolkit manual: `origin/master`
dbac472f. Line numbers are as they stand there. Texts are matched ignoring line breaks and runs of white space.

Settled grades (not re-graded here):

- C `sw1122-addendum-heir-spends-base-today` (coordinator `agent-reports/grade-mr-sweep-1122-triage.md` §6; Fable
  `agent-reports/sweep-1122/fable-critical-review-b.md`, upheld and reproduced on `mr-cli-v0.1.0-alpha.1`).
- C `sw1122-successor-heir-lists-seatless-hot-parent` (Brian 2026-11-22, "Yes, same rule": successors refuse exactly
  like base cards and addenda, same texts; coordinator `memory/successor-heir-hot-rule-2026-11-22.md`; evidence
  `agent-reports/review-mr220-s1.md` C1).
- I `b14-pr71-m1-one-letter-rerun` (Brian 2026-11-22: option C, "loud line + explained check"; coordinator
  `memory/product-rulings-sweep-bughunt-2026-11-22.md`; options `grade-mr-sweep-1122-triage.md` §1).
- I `xr-s15-o1-root-alone-spend-hot-seat` (`grade-mr-sweep-1122-triage.md` §3, fix decided and run there).

Small-fix track: no flag, verb, command or public type is added. Item 1 adds one `pub(crate)` field to `KitCard` and
one `pub(crate)` struct (`ChainShape`; kits.rs and create.rs are both in mr-codec) and reuses the base card's two
refusal texts. Item 2 reuses the base card's refusal text. Item 3 adds one printed line
and one clause to each of two refusals. Item 4 prints an existing line where it was missing. Out of scope (settled):
`HotParentUnlisted` reads `card.hot` only (FIX_sweep_1122 2.1 reader 6, pinned by
`sw1122_addendum_hot_parent_unlisted_still_mints`); it does not change.

New holder-visible texts: item 3's line and its two clauses, ruled by the architect 2026-11-22 (line confirmed; the
two clauses replaced, each cause with its own step; `agent-reports/architect-sweep-1122b-texts.md` Ruling 1). Items
1, 2 and 4 add no new text.

Errata numbers: E96 (item 1), E97 (item 2), E98 (item 3), E99 (item 4), the next free numbers at 169074cc
(`design/SPEC_ERRATA_mr_v0_1.md` ends at E95). If master takes an E-number first, renumber upward in order.

## 0. What changes for the holder

1. **`mr create --addendum-to` and `mr create --supersedes`** run the two no-override heir tests ("would hold every
   seat", "spends today") over every shape of each live card given, not only the new card's own, each read through
   its own card's seat letters. On master an heir whose seed alone spends the live base card today got that seed's
   ms1 plate at exit 0 ("if this kit is new to this set: ms1 plates: seed B"), where the base card refuses the same
   role. The refusals are the base card's texts, exit 1. On master a room successor whose own shapes seed B cannot
   spend alone admitted `bob=heir:B` at exit 0, kit bob listing "ms1 plates: seed B" and a copy of the predecessor
   card, whose `or_d(pk(@0),…)` B spends alone today.
2. **`mr create --supersedes`** of a card whose hot child fills no seat refuses an heir role that lists that child's
   parent, as the base card and an addendum do: "heir <name> lists seed <L>, the hot child's parent: seed <L> would
   be a BIP-85 root in an heir's kit, which holds the cheap hot wallet today (§1a)", exit 1. On master it exited 0
   and kit bob listed "ms1 plates: seed D" (the successor still lists the cheap hot wallet).
3. **`mr upgrade`** prints, for each seat the md1 keys and declares a master fingerprint for that nothing in the run
   checks, a line directly above that seat's "typed, not checked against a seed" line saying that the holder's check
   is the only check. The two refusals of that check (`mr verify <card> --seeds -`, and `mr verify --seat-lines`)
   name a wrong card as a cause, each cause with its own step. The card still issues at exit 0 (Brian's option C).
4. **`mr create --root`'s report** prints "root <n>'s children alone spend shape <k> at once" (and the "after
   <delay>" lines) for a shape spent through the hot seat whose parent root <n> made.

## 1. Item 1: `sw1122-addendum-heir-spends-base-today` (C)

### 1.1 Cause (code read at 169074cc, measured in section 6)

`heir_tests` (`crates/mr-codec/src/kits.rs` L2761-2851) runs the every-seat test through `KitCard::holds_every_seat`
(L1424-1427) and the spend-today test over `card.views()` (L2791-2803). `views()` (L1304-1317) is the new card's own
shapes. On an addendum `create.rs` L3963-3985 sets `addendum_seats`, `shape0_map`, `unused` and `chain_hot`, and
passes no shape of the live base card or of a live `--card` addendum. Card seats are chain-wide (§5d), so those
shapes read the new card's seats as they stand. On a successor, `create.rs` sets no chain shape at all (the addendum
block L3963-3985 is the only one).

### 1.2 Every reader in `check_roles` / `heir_tests` with the same blind spot (the new card's shapes only; addenda and successors)

| # | Where (kits.rs at 169074cc) | What it decides | Same defect? |
|---|---|---|---|
| 1 | `holds_every_seat` L1424-1427, called by `heir_tests` L2769 | heir holds every seat of any one shape: `HeirEverySeat`, no override | **YES: fix (F1-b', F1-c)** |
| 2 | `heir_tests` L2791-2803 | heir's seeds spend slot 0 today: `HeirSpendsToday`, no override | **YES: fix (F1-b', F1-d)** |
| 3 | `heir_tests` L2804-2829 | "as of tip <h>, this kit spends deposits at slots <s…> today" (rows s ≥ 1, a note) and `upgrade`'s epoch-0 warning | no: a note, never a refusal (§5c "It never refuses there"); `upgrade` makes no addendum. Not changed; the spec delta says the note reads the addendum's own shapes |
| 4 | `rerun_fires` L2720-2732, `heir_no_hot_suggestion` L2738-2753, `heir_tests` L2834-2849 | the `hot` rerun and suggestion | no: `card.hot_seat()` is `None` on an addendum, and a role listing `hot` is refused on an addendum first (L2477-2481) |
| 5 | `heir_tests` `held_of` L2774-2782 | the hot seat counted as held | no: on an addendum the chain's hot seat maps to its parent (`seat_seed` L1377), and an heir that lists the parent is refused first (E94, L2644-2651) |
| 6 | `check_roles` L2472-2667 | role grammar, letters, hot parent, unlisted seats | reads no shape |
| 7 | `survivable` L1793, per-shape lines L4769, `handout_consents` L4832, `hot_parent_warnings` L5137, hot rows L5188 | the new card's own wallet (kit notes, consents) | no: not heir checks; they describe the card being made |

### 1.3 Spec delta (`design/SPEC_refugium_mr1.md`)

- **S1-1, §5c, the heir role (L15847-15926).** After "it names `(@1)` (RB review M-4)." (unique), before " `upgrade`
  runs the same", insert:

  " On a chain card (`create --addendum-to` or `create --supersedes`), whose chain keeps its funds where they are
  until they are moved (§5d), both tests above also run over every shape of each live card given (the `--addendum-to`
  or `--supersedes` card, then each live addendum given with `--card`, in the order given, each card's in shape
  order), after the new card's own shapes. Each such shape is read through its own card's seat letters (the seat that
  card's hot child fills held by a role that lists that child's parent, and, for the every-seat test only, by a role that lists `hot` when the new card's hot child has that parent) and at its own first receivable epoch for a
  deposit at the tip. An heir whose kit would hold every seat of one of those shapes, or whose seeds satisfy a path
  of slot 0 of one of them that is open for a deposit at the tip, is refused with the texts above, with no override
  (owner rulings 2026-11-22: the no-override heir rule on addenda; successors refuse exactly like base cards and
  addenda; errata E96). A retired card or a second copy of a card given is not read. A shape of those cards with no
  receivable epoch at the tip is left out of the spend-today test. The other-rows note below reads the new card's
  own shapes only."
- **S1-2, §5d `--role` (L21383-21390).** Old: "a letter a role lists that no seat uses and no bundle entry names); a
  role naming". New: "a letter a role lists that no seat uses and no bundle entry names; on an addendum or a
  successor the heir tests also read every shape of each live card given, errata E96); a role naming".
- **S1-3, `design/SPEC_ERRATA_mr_v0_1.md`: new entry after E95.**
  Heading: "## E96 (erratum): a chain card's heir tests read every shape of each live card given (owner rulings
  2026-11-22)".
  Body: "§5c, the heir tests (every seat, spends today; no override, r39 M-1). On `create --addendum-to` and `create
  --supersedes` both tests read only the new card's own shapes. An heir whose seed alone spends the live base card
  today was refused on the base card ("heir <name>'s kit spends today: …") and admitted on its addendum at exit 0, its
  kit listing that seed's ms1 plate under "if this kit is new to this set" (sweep 1122, grader and Fable 2026-11-22
  runs; also without a hot child, and on `mr-cli-v0.1.0-alpha.1`). On `create --supersedes`, a room successor whose
  own shapes the heir's seed cannot spend alone admitted, at exit 0, an heir whose seed alone spends the predecessor
  today. That kit listed the seed's ms1 plate and a copy of the predecessor card (architect run 2026-11-22, signet,
  master 169074cc). The predecessor is live when its successor is made, so its funds are unswept then. The funds of
  the live chain stay where they are on an addendum (§5d), so both tests now also read every shape of each live card
  given (the `--addendum-to` or `--supersedes` card and each live `--card` addendum), each through its own card's
  seat letters (a successor's replaced seat holds another seed's key on its predecessor): the hot token holds a predecessor's hot seat for the every-seat test when the new card's hot child has the same parent and at its own first
  receivable epoch for a deposit at the tip, with the texts unchanged, exit 1. The other-rows note still reads the new
  card's own shapes."

### 1.4 Code delta

- **F1-a, `kits.rs` after L917 (`pub chain_hot: Option<KitHot>,`).** The field `pub(crate) chain_shapes:
  Vec<ChainShape<'a>>`. `ChainShape` is a new `pub(crate)` struct in kits.rs: `shape: KitShape<'a>`, `letters:
  Vec<u8>` (its card's `Card::seat_letters`), `hot: Option<(u8, u8)>` (its card's hot seat and that child's parent,
  from `HistoryCard::from_card(card, &[])`: `hot_seat()` and `child.parent`, both present). Doc: "On a chain card:
  every shape of each live card given (the `--addendum-to` or `--supersedes` card, then each live `--card` addendum,
  in the order given; retired cards and second copies left out), with its card's seat letters and hot seat: the heir
  tests run over them after the card's own shapes (spec §5c, errata E96). Empty on a first card." (`pub(crate)`:
  kits.rs and create.rs are both in mr-codec, so no public type is added and the small-fix track holds.) The
  constructor (L1287) sets `chain_shapes: Vec::new()`.
- **F1-b, `kits.rs` after `views()` (L1317).** A private `fn chain_views(&self) -> Vec<View<'_>>`: one `View` per
  `chain_shapes` entry, built as `views()` builds a `more_shapes` entry (`k`, `ev`, `map: Some(&x.shape.mapping)`,
  `own_wallet`).
- **F1-b', after F1-b.** `fn chain_held(&self, e: usize, r: &RoleDecl, hot_token: bool) -> BTreeSet<u8>`: the seats `i` of
  `chain_shapes[e]`'s card with `hot == Some((i, p))` and (`r.lists_letter(p)` or (`hot_token` and `r.lists_hot()` and `self.hot` is `Some(x)` with `x.parent == p`)), or `i` not that hot seat and
  `r.lists_letter(letters[i])`. The `hot` token holds the hot child of the new card's hot parent, so it holds that card's hot seat only when the parent is the same (as `covered`, kits.rs L1471-1481).
- **F1-c, `holds_every_seat` (L1424-1427) and `heir_tests`' every-seat loop (L2768-2772).** The `||` leg is dropped
  (`holds_every_seat` is unchanged). In `heir_tests`' every-seat loop, after `holds_every_seat`, `for (e, v) in
  card.chain_views().iter().enumerate()`: refuse `HeirEverySeat` when `v.seats().is_subset(&card.chain_held(e, r, true))`.
  (A new card's own `covered` set is not valid on another card's seats.)
- **F1-d, `heir_tests` (L2791-2803).** The chain loop uses `let held = card.chain_held(e, r, false);`, skips when it is
  empty, and runs for every heir, after the new card's own spend-today loop (spec S1-1: "after the new card's own shapes") and outside the `if held.is_empty() { continue; }` of the new card's held set. So an
  heir who holds no seat on the new card is still read against the cards given. The loop has the same body as the
  loop over `views`, except that the epoch is `v.ev.try_first_receivable_epoch(card.ctx.tip, card.ctx.lead)?` and a
  shape for which that is `None` is skipped (`first_epoch` would fail the run with `NoReceivableEpoch`). The second
  loop of `heir_tests` (L2804-2829, the notes) is unchanged.
- **F2, `crates/mr-codec/src/app/create.rs`, after the addendum block (after L3984).** It is its own `if let
  Some(run) = chain.as_ref()` block, outside the `Kind::Addendum` block, so it runs for every kind (Addendum,
  CarryOver, Room). For each `(idx, cc)` of `run.cards.iter().enumerate()`, skip it when `run.chain.is_retired(idx)`
  or `run.chain.dup_of(idx).is_some()`; else read `HistoryCard::from_card(&cc.card, &[])` (through `Failure::from`)
  for the hot pair, and push, for each `k` in `0..cc.card.shape_count()`, a `ChainShape { shape: KitShape { k, ev:
  sh.evaluator(), mapping: sh.seats(), own_wallet: sh.own_wallet().cloned() }, letters:
  cc.card.seat_letters.clone(), hot }` with `sh = cc.card.shape(k)?` (mapped through `Failure::from`).
  `run.cards[0]` is the `--addendum-to` or `--supersedes` card, live by step 3 (chainrun.rs L513-521).

### 1.5 Rows (new file `crates/mr-cli/tests/sw1122b_items.rs`, a `#[path]` line in `tests/all.rs`)

Fixtures, all on **signet** (`--network signet`, the fj1 tip `--height 1000000 --time 1900000000` that
`fj1_common::create_output` appends; the fj1 key records are coin-type-1 and serve signet unchanged):

- **J**: `create --shapes <J1_TEMPLATE block> --seat-map B,D --seeds <D> --keys <B@0 r0> <D@1 r0> --role
  alice=creator:B,D` (J1_TEMPLATE `wsh(or_d(pk(@0),and_v(v:pkh(@1),older(52560))))`, `slots none`). **JH**: J with
  `--hot-child D:24 --first-hot-child D` (NS of FIX_sweep_1122 on signet).
- **A1**: `create --addendum-to J --no-other-addenda --shapes <wsh(or_d(pk(@2),and_v(v:pkh(@1),older(52560))))>
  --word1 @2=<F word 1> --keys <D@1 r0> <F@2 r0> --role alice=creator:B,D,F`.
- The addenda below are `fj1_common::add_seats_args(base, cards, keep, seats, roles)` with `--network signet`.
- **R** (room successor of J): `create --supersedes J --no-other-addenda --room 16 --shapes
  <wsh(and_v(v:pk(@0),pk(@1)))> --keys <B@0 r1> <D@1 r1> --network signet`. **RG**: the same with `--replace @0
  --word1 @0=<G word 1> --keys <G@0 r1> <D@1 r1>`.

Rows:

- **`sw1122b_addendum_heir_spends_base_today`** (P, RED). For J and for JH: the base with `--role bob=heir:B` added
  exits 1 (control). The addendum `add_seats_args(base, [], ('D', 1), [('F', 2)], ["alice=creator:B,D,F",
  "bob=heir:B"])` exits 1, stderr's last line exactly "mr: heir bob's kit spends today: its seeds satisfy a path of
  slot 0 that is open for a deposit at the tip at epoch 0 (@0): the heir never holds a path that spends today" (no
  seat-map clause: the addendum's letters come from the cards given, not `--seat-map`). Control on J: the same with
  `bob=heir:D` exits 0. Mutant caught: F1-d removed, or F2 not run.
- **`sw1122b_addendum_heir_every_seat_of_base`** (P, RED). On J: `add_seats_args(J, [], ('D', 1), [('F', 2)],
  ["alice=creator:B,D,F", "bob=heir:B,D"])` exits 1, stderr's last line exactly "mr: heir bob's kit would hold every
  seat: the heir never holds every seed". Mutant caught: F1-c removed (the run then refuses with the spends-today
  text instead, so the exact-line assertion fails).
- **`sw1122b_card_addendum_heir_spends_today`** (P, RED). A1 with `--role bob=heir:F` added exits 1 (control).
  `add_seats_args(J, [&A1], ('D', 1), [('G', 3)], ["alice=creator:B,D,F,G", "bob=heir:F"])` exits 1, stderr's last
  line exactly "mr: heir bob's kit spends today: its seeds satisfy a path of slot 0 that is open for a deposit at the
  tip at epoch 0 (@2): the heir never holds a path that spends today". Control: the same with `bob=heir:D` exits 0.
  Mutant caught: F2 pushing `run.cards[0]` only.

- **`sw1122b_successor_heir_spends_predecessor_today`** (P, RED). J with `--role bob=heir:B` added exits 1
  (control). R with `--role alice=creator:B,D` exits 0 (control). R with `--role alice=creator:B,D --role bob=heir:B`
  exits 1, stderr's last line exactly "mr: heir bob's kit spends today: its seeds satisfy a path of slot 0 that is open
  for a deposit at the tip at epoch 0 (@0): the heir never holds a path that spends today". At RED: exit 0, kit bob
  "ms1 plates: seed B". Mutant caught: F2 kept inside the addendum block.
- **`sw1122b_successor_replaced_seat_reads_its_own_letters`** (P). RG with `--role alice=creator:G,D` exits 0, and with
  `--role alice=creator:G,D --role bob=heir:G` exits 0. Not RED (master exits 0). Mutant caught: chain shapes read
  through the new card's letters (measured on the architect's plant: exit 1 with the spends-today text, (@0)).
- **`sw1122b_successor_heir_hot_token_every_seat`** (P, RED). Base HS2 (`--shapes "wsh(or_d(pk(@0),and_v(v:multi(2,@1,@2),older(52560))))" --seat-map hot,B,D --hot-child E:24 --hot @0 --first-hot-child E --seeds <E> --keys B@1 D@2 --role alice=creator:B,D,E`) with `--role bob=heir:B,D,hot --heir-holds-hot-path` added exits 1. The room successor of HS2 (`--supersedes HS2 --no-other-addenda --room 16 --shapes wsh(or_d(pk(@0),and_v(v:multi(3,@1,@2,@3),older(52560)))) --word1 @3=<F> --hot-child E:24 --seeds <E> --keys B@1 r1, D@2 r1, F@3 r0 --role alice=creator:B,D,E,F --role bob=heir:B,D,hot --heir-holds-hot-path`) exits 1. Both: stderr's last line exactly "mr: heir bob's kit would hold every seat: the heir never holds every seed". Control: both with `--role bob=heir:D,hot --heir-holds-hot-path` exit 0 (the over-refusal guard). At RED: the successor exits 0, kit bob "ms1 plates: seed B, seed D, hot child 24/0 of seed E". Mutant caught: `hot_token` true in F1-d, or false in F1-c. TRACE quote: §5c "for the every-seat test only, by a role that lists `hot`".

TRACE quote for the first three rows: §5c "both tests above also run over every shape of each live card given". For
the fourth: §5c "every shape of each live card given"; for the fifth: §5c "each such shape is read through its own
card's seat letters". Not "printed" rows: `create`'s arguments are the test's.

### 1.6 Tests that change

None (measured, section 6).

### 1.7 Toolkit manual

None. `45-mr.md` at dbac472f quotes neither refusal text (grep "spends today: its seeds", "would hold every seat:
the heir": 0) and states no addendum heir-test scope.

## 2. Item 2: `sw1122-successor-heir-lists-seatless-hot-parent` (C)

### 2.1 Cause

On a successor `kc.hot` is set only by the run's own hot child (`hot_run`, create.rs L4090-4101) or by a kept hot
seat (`SuccessorHot::Kept`, L4102-4124, `seat: Some(hc.h)`). `kc.chain_hot` is set only on an addendum (L3963). A
predecessor whose hot child fills no seat (no hot entry seat, so `chainrun::hot_of` gives `None` and step 9 does not
run) leaves both `None`, while the successor still lists that hot child (`mr decode`: "also scan: BIP 86 account 0 …
of child 24/0 of seed D"). So `check_roles` L2644 never fires.

### 2.2 Every reader of the hot entry on a successor (kits.rs at 169074cc), with F3 applied

| # | Where | On a successor of a seatless hot child | Same defect? |
|---|---|---|---|
| 1 | `check_roles` L2644-2651 (`HotParentHeir`) | reads `card.hot.or(card.chain_hot)`: never fires on master | **YES: fix (F3)**; the reason is the second, since the entry's seat is `None` |
| 2 | `create.rs` L4090-4124 (the source) | no hot entry reaches the kit card | **YES: fix (F3)** |
| 3 | `check_roles` L2595-2596 (`named`) | a parent that fills no seat may be listed | follows F3; measured: no change for a non-heir role (probe P1, section 5: a creator listing the parent exits 0 on master and with F3) |
| 4 | `check_roles` L2539-2541 (`Listed::Hot`) | a role listing `hot`: `card.hot.is_none()`, refused "`hot` names no hot child: this run has no `--hot-child`" | no: fails closed; not changed |
| 5 | `check_roles` L2546-2569 (the child's own letter) | needs `h.seat.is_some()`: inert with `seat: None` | no |
| 6 | `check_roles` L2589, L2653; `seat_seed` L1377 | compare `h.seat` with a seat: match nothing | no |
| 7 | `check_roles` L2661-2665 (`HotParentUnlisted`) | `card.hot` only: a successor none of whose roles lists the parent still mints | no: unchanged by the brief (as on an addendum) |
| 8 | `heir_tests` `held_of`, `rerun_fires`, `heir_no_hot_suggestion` | `card.hot_seat()` is `None` | no |
| 9 | `hot_parent_warnings` L5117 (co-signer and single-sig warnings) | `card.hot` only: not printed on such a successor | no: a missing warning, not an admitted refusal; listed (proposed FOLLOWUPS line in the author's report) |

### 2.3 Spec delta

- **S2-1, §5c, after "(owner ruling 2026-11-22; errata E94)." (L19167-19168, unique), before " The rest of this
  paragraph".** Insert: " On a successor (`create --supersedes`) whose card lists a hot child that fills no seat, the
  cheap hot wallet carried from its predecessor, `create` refuses the same way, with no override, an heir role that
  lists that child's parent, with the second reason (owner ruling 2026-11-22, "Yes, same rule"; errata E97); a
  successor whose hot child fills a hot seat refuses it with the first, by its kept hot child or in its hot-child
  run."
- **S2-2, `design/SPEC_ERRATA_mr_v0_1.md`: new entry after E96.**
  Heading: "## E97 (erratum): a successor refuses an heir that lists a seatless hot child's parent (owner ruling
  2026-11-22)".
  Body: "§5c, the no-override heir rule (r22 I2, r23 N6; E94 for addenda). On `create --supersedes` of a card whose
  hot child fills no seat, the kit builder carried no hot entry: the run makes no hot child and keeps no hot seat.
  The successor still lists that hot child, so an heir role listing its parent exited 0 and the heir's kit listed the
  parent's ms1 plate, the BIP-85 root of a wallet that spends today (review mr220 s1 C1, run on master 2c67cebf and
  169074cc; also when the parent's seat is seed-replaced). The owner ruled successors under the same rule
  (2026-11-22). Such a successor now refuses it with the base card's text, exit 1: "heir <name> lists seed <L>, the
  hot child's parent: seed <L> would be a BIP-85 root in an heir's kit, which holds the cheap hot wallet today
  (§1a)". The entry read is the successor's own: a successor that lists no hot child refuses nothing here."

### 2.4 Code delta

- **F3, `create.rs` after L4124 (the `Kept` branch's closing `}`).** A third arm, `else if` the run is a chain run
  whose kind is not `Kind::Addendum`: read the new card's own hot entry,
  `mr_codec::history::HistoryCard::from_card(&c, &[])` (through `Failure::from`); when it has `child: Some(e)` and
  `hot_seat()` is `None`, set `kc.chain_hot = Some(KitHot { seat: None, parent: e.parent, length: e.child.length,
  index: u32::from(e.child.index), child_letter: e.child.child_letter, parent_fingerprint: None, parent_passphrase:
  false })`. Decided: the successor's own entry, not the predecessor's (review C1 suggested the base's): it is the
  entry the set keeps, so a successor that drops the hot child refuses nothing; and the arm sets only a seatless
  entry, so every seat-reading reader of 2.2 stays inert and the addendum-only text `RoleChildLetterAddendum`
  (L2554-2560) is never reached on a successor.
- **F3-doc, `kits.rs` L912-916 (doc of `chain_hot`).** It now reads: "On an addendum (fold J, slice J1): the live
  base card's hot entry, its seat that card's hot seat (`None` when that card's hot child fills no seat). On a
  successor whose card lists a hot child that fills no seat: that entry, with no seat (errata E97). `kits::check_roles`
  reads it in four tests (the heir-lists-parent refusal among them, errata E94, E97) and `KitCard::seat_seed` maps
  its seat to its parent; `None` on every other card."

### 2.5 Row

- **`sw1122b_successor_heir_lists_seatless_hot_parent`** (P, RED). JH with `--role bob=heir:D` exits 1 with "mr:
  heir bob lists seed D, the hot child's parent: seed D would be a BIP-85 root in an heir's kit, which holds the
  cheap hot wallet today (§1a)" (control). Successor of JH, `create --supersedes JH --no-other-addenda --replace @1
  --word1 @1=<D word 1> --keys <B@0 r0> <D@1 r1> --network signet`:
  - with `--role alice=creator:B,D`: exit 0 (control);
  - with `--role alice=creator:B,D --role bob=heir:D`: exit 1, stderr's last line exactly the control's text. At RED
    exit 0, kit bob "ms1 plates: seed D";
  - seed-replaced leg, `--replace @1 --word1 @1=<G word 1> --keys <B@0 r0> <G@1 r1>`, `--role alice=creator:B,G
    --role bob=heir:D`: exit 1, the same text. At RED exit 0, kit bob "if this kit is new to this set: ms1 plates:
    seed D".
  Mutant caught: F3 removed.

TRACE quote: §5c "On a successor (`create --supersedes`) whose card lists a hot child that fills no seat". Not
"printed".

### 2.6 Tests that change, toolkit manual

None (measured, section 6). The manual quotes neither text and states no successor heir rule.

## 3. Item 3: `b14-pr71-m1-one-letter-rerun` (I), option C

### 3.1 The line (architect confirmed, 2026-11-22)

"seat <i>: the md1 declares fingerprint <c> here and nothing in this run checks its key: its holder's check below is
the only check", <i> the stored seat number as the next line prints it, <c> the md1's declared fingerprint (8
lower-case hex). Printed by `upgrade` on stdout immediately above that seat's "seat <i>: letter <L> typed, not
checked against a seed …" line, for each seat that gets that line and that the md1 keys (its Pubkeys TLV) and
declares a fingerprint other than `00000000` for. That line is printed only where no given seed checks the seat's
letter and no record seats it (`seating.rs` L5918-5923), so "nothing in this run checks its key" is exact, and "its
holder's check below" is that line's command. It prints on every keyless `upgrade` of a keyed md1 (measured: the
plain `full()` upgrade prints it for both seats), not only on the hand-set case; that is option C's "no new holder
step, the existing check impossible to miss". No refusal, no exit change.

### 3.2 The clauses (architect ruled, 2026-11-22: each cause gets its own step)

- `KeyedSeatMismatch` (error.rs L2403; §5c (a0), every verb that refuses it): "seat <i>: the card carries its xpub
  and <input> derives another: a wrong plate, a wrong seed or a wrong passphrase (drop it or fix it), or the card's
  key at this seat is not <input>'s (the card is wrong: deposit nothing to it)" (<input> `plate k`, `seed n` or
  `record k`, as today; the spec forms `<plate k | seed n>` and `<plate k | record k>` substitute in the same
  places). "Deposit nothing to it" fits every verb that refuses (create, upgrade, verify): the holder's "typed" line
  already makes the check a gate before the first deposit, and in `upgrade` "the card" is the md1 given, whose
  wallet can already hold funds. The recovery verbs set the input aside with their own text and never print this one
  (seating.rs L2893-2906).
- `SeatLineXpub` (error.rs L5429; §7 `verify --seat-lines`): "seat @<i>: seed <n> derives another xpub: a wrong seed
  or passphrase (`verify` takes no passphrase: if your seed has one, compare the xpub your signer shows at the line's
  origin path with the line), a line copied wrong, or the card's key at this seat is not seed <n>'s (the card is
  wrong: deposit nothing to it)". Code: `seat_line_xpub_text` (error.rs L5422-5431) formats `"seat @{seat}: seed {n}
  derives another xpub: a wrong seed or passphrase ({SEAT_LINE_NO_PASSPHRASE}), a line copied wrong, or the card's key
  at this seat is not seed {n}'s (the card is wrong: deposit nothing to it)"`; `SEAT_LINE_NO_PASSPHRASE` (L5412) is
  unchanged.

Not changed: the "set aside, not seated" warnings of `export` and `member --for-spend` (seating.rs L993, L2906:
they name no cause), and "no given seed of letter <L> has the line's fingerprint <fp>: a wrong seed or passphrase,
or a line copied wrong" (a hand-set fingerprint of the right holder's makes the fingerprints agree, so that text is
not the one Bob meets).

### 3.3 Spec delta

- **S3-1, §5c *Seat map* (L15710-15809).** After "In a `--root` run that line takes T20's form (§7 `create` *Root
  mode: day-0 checks*; fold I)." (L15808-15809; "day-0 checks*; fold I)." is unique), insert: " In `upgrade`, a seat
  that gets the "typed, not checked against a seed" line above and that the md1 keys (its Pubkeys TLV) and declares a
  master fingerprint <c> other than `00000000` for (its Fingerprints TLV) gets, immediately above that line and on the same stream, "seat
  <i>: the md1 declares fingerprint <c> here and nothing in this run checks its key: its holder's check below is the
  only check" (<c> in 8 lower-case hex; owner ruling 2026-11-22, b14-pr71-m1 option C: an md1 whose fingerprint at a
  keyed seat was set by hand to another holder's, upgraded with no seed and no `@<i>=` record for that seat, issues
  a card that only that holder's check refuses; errata E98)."
- **S3-2, §5c (a0), L17228-17230.** Old: "card carries its xpub and <plate k | seed n> derives another: a wrong
  plate, a wrong seed or a wrong passphrase; drop it or fix it". New: "card carries its xpub and <plate k | seed n>
  derives another: a wrong plate, a wrong seed or a wrong passphrase (drop it or fix it), or the card's key at this
  seat is not <plate k | seed n>'s (the card is wrong: deposit nothing to it)".
- **S3-3, §7 *Bindings* (L26843-26846).** Old: "and <plate k | record k> derives another: a wrong plate, a wrong seed
  or a wrong passphrase; drop it or fix it". New: "and <plate k | record k> derives another: a wrong plate, a wrong
  seed or a wrong passphrase (drop it or fix it), or the card's key at this seat is not <plate k | record k>'s (the
  card is wrong: deposit nothing to it)". (The
  `>`-quoted history at L6636 is not changed.)
- **S3-4, §7 `verify --seat-lines` (L30882-30883 and L30901-30902, two occurrences).** Old: "seat @<i>: seed <n>
  derives another xpub: a wrong seed or passphrase, or a line copied wrong". New: "seat @<i>: seed <n> derives another
  xpub: a wrong seed or passphrase, a line copied wrong, or the card's key at this seat is not seed <n>'s (the card is
  wrong: deposit nothing to it)". (The spec's text does not carry the printed text's passphrase gloss; the clause is
  added at the end, as it stands there.)
- **S3-5, `design/SPEC_ERRATA_mr_v0_1.md`: new entry after E97.**
  Heading: "## E98 (erratum): `upgrade` names an unchecked keyed seat, and the holder's check names a wrong card
  (owner ruling 2026-11-22)".
  Body: "§5c *Seat map* and (a0), §7 `verify`. An md1 whose declared fingerprint at a keyed seat was set by hand to
  another holder's, upgraded with no seed and no `@<i>=` record for that seat, issues at exit 0 a card that names that
  holder over a key their seed does not derive (b14-pr71-m1, graded Important: the card's own printed check refuses
  it at exit 1). The owner chose to keep issuing it and make that check impossible to miss (2026-11-22, option C):
  `upgrade` prints "seat <i>: the md1 declares fingerprint <c> here and nothing in this run checks its key: its
  holder's check below is the only check" above each such seat's "typed, not checked" line, and the two refusals
  that check meets add the wrong card as a cause, each cause with its own step: "…a wrong passphrase (drop it or fix
  it), or the card's key at this seat is not <input>'s (the card is wrong: deposit nothing to it)" ((a0), every verb)
  and "…: a wrong seed or passphrase (`verify` takes no passphrase: …), a line copied wrong, or the card's key at this
  seat is not seed <n>'s (the card is wrong: deposit nothing to it)" (`verify --seat-lines`)."

### 3.4 Code delta

- **F4, `crates/mr-codec/src/seating.rs` L5983 (before `if !seat_lines {`).** When `inputs.fingerprints`,
  `seats[i].fingerprint` is `Some(c)` with `c != zero` (the local `zero` of L5913), and both `inputs.md1_keyed` and
  `inputs.md1_declared` hold `i` (the md1 declares <c>: its Fingerprints TLV; `seats[i].fingerprint` alone also holds
  the fingerprint of a `--keys @i=` record given for an md1 with no Fingerprints TLV):
  `prints.push` the line of 3.1 (format `"seat {i}: the md1 declares fingerprint {c} here and nothing in this run
  checks its key: its holder's check below is the only check"`). It must come before the `unverified.push((prints.len(),
  …))` so that index still names the "typed" line.
- **F5, `crates/mr-codec/src/error.rs` L2403 and L5429.** The two texts of 3.2.
- **F5-vec.** Regenerate the corpus with `cargo run --locked -p mr-cli -- vectors --out crates/mr-codec/tests/vectors`
  (measured: two files change, each only in its `refusal` string, `m10a_refuse_seat_keyed_mismatch.json` and `m10a_seat_vec_a0_keyed_card.json`).

### 3.5 Rows (in `sw1122b_items.rs`)

Fixtures: `jf8_f_pr71`'s C-1 (`c1(keyed_hot, fp_b())`: the md1 keys seat @1 with the hot child's key at
`m/48'/1'/1'/2'` and declares Bob's fingerprint bb5fc9ca there) and C-2 (`full()` with seed 1 = Alice's,
`--seat-map A,B`, the md1 declaring bb5fc9ca at @1), each with `u.network = Network::Signet`, run without the `@1=`
binding (`record_flags(&u, 0, None)` only), as the grader's `tri_c1_*`/`tri_c2_unbound`.

- **`sw1122b_upgrade_unchecked_keyed_seat_line`** (P, RED). C-1 keyed and unkeyed: exit 0; stdout holds exactly once
  "seat 1: the md1 declares fingerprint bb5fc9ca here and nothing in this run checks its key: its holder's check below
  is the only check", and the next stdout line begins "seat 1: letter B typed, not checked against a seed". C-2: exit
  0, and the line for seat 0 (fingerprint 472e815c) and for seat 1 (bb5fc9ca), each directly above its "typed" line
  (C-1's hot seat @0 is checked by the record run's parentage check and gets neither line). Mutant caught: F4
  removed, or the line placed after the "typed" line.
- **`sw1122b_holder_check_names_wrong_card`** (P, RED; printed). On the C-1 keyed card:
  - the card's own printed check for seat 1, run as printed: `mr verify --network signet --seeds - --seat-lines
    "<Bob's kit's seat-key line>"`, Bob's seed (`m13b(1)`) on stdin. Exit 1, stderr holds "mr: seat @1: seed 1
    derives another xpub: a wrong seed or passphrase (`verify` takes no passphrase: if your seed has one, compare the xpub
    your signer shows at the line's origin path with the line), a line copied wrong, or the card's key at this seat is
    not seed 1's (the card is wrong: deposit nothing to it)";
  - `mr verify <card> --network signet --seeds -`, Bob's seed. Exit 1, stderr holds "mr: seat 1: the card carries its
    xpub and seed 1 derives another: a wrong plate, a wrong seed or a wrong passphrase (drop it or fix it), or the
    card's key at this seat is not seed 1's (the card is wrong: deposit nothing to it)".
  Mutant caught: either clause reverted.

TRACE quotes: §5c "the md1 declares fingerprint <c> here and nothing in this run checks its key" (first row), §7 "or
the card's key at this seat is not seed <n>'s (the card is wrong: deposit nothing to it)" (second). The second is a "printed" row in `scripts/trace-runs-rows.txt`
(it runs the card's printed `--seat-lines` check); the first is not.

### 3.6 Tests that change (measured, section 6; names unchanged, the pinned text takes the new clause)

- `crates/mr-cli/tests/jf3_items.rs` L981 (`jf3_4_keyed_binding_wrong_key_refused`): (a0), record form.
- `crates/mr-cli/tests/jf5_items.rs` L259 (`jf5_4c_xpub_refusal_gives_the_passphrase_step`): seat lines.
- `crates/mr-cli/tests/pr31_heir_cards.rs` L640 (`pr31_verify_seat_lines_failures`): seat lines.
- `crates/mr-cli/tests/pr37_build_readings.rs` L145 (`pr37_verify_seat_lines_unagreed_line_names_each_seed`).
- `crates/mr-codec/tests/pr37_seatkey.rs` L90 (`pr37_seatkey_unagreed_line_fails_per_seed`).
- `crates/mr-codec/tests/m10a_seating.rs` L1166 (`m10a_seat_a0_mismatch_refused`) and L2284
  (`m10a_seat_vec_a0_keyed_card`): (a0), seed form.
- `crates/mr-codec/tests/w14s1_codec.rs` L768-819 (`w14s1_codec::w14s1_hdr_cards_unchanged_at_31_or_less`): it
  hashes every vector file except its EXCEPT/STAGE2/E88/E90 lists, and F5-vec regenerates two of those files, so the
  hash moves. Follow the file's own E88/E90 convention: a new `const E98: [&str; 2] =
  ["m10a_refuse_seat_keyed_mismatch.json", "m10a_seat_vec_a0_keyed_card.json"];` with a comment like E90's, `&&
  !E98.contains(&n.as_str())` in the filter, `names.len()` 405, `BASE`
  `e5b2521846cddb0f588357e2b40adafe676c6283d048e71f90744461a0aae662` (the architect's measured scratch run; independent
  of the two files' text; re-measured in section 6). The gate's list of changed tests gains it.
- Pass once F5-vec regenerates the corpus: `m10a_seeds::m10a_corpus_committed`, `m1_cli::corpus_drift_gate`,
  `m10a_seating::m10a_seating_refusal_vectors_replay`.

`crates/mr-cli/tests/jf5_items.rs` L247 is the fingerprint form ("no given seed of letter B has the line's
fingerprint"), not changed. No TRACE Quote cell holds a changed text (grep "derives another: a wrong",
"derives another xpub: a wrong seed" in TRACE: 0), so the quote allowlist gains no entry.

### 3.7 Toolkit manual (`docs/manual/src/40-cli-reference/45-mr.md` at dbac472f)

- **M3-1, L78 (the `--keys "@i=<key>"` row).** Old: "``seat <i>: the card carries its xpub and <plate k \| record
  k> derives another: a wrong plate, a wrong seed or a wrong passphrase; drop it or fix it``". New: "``seat <i>: the
  card carries its xpub and <plate k \| record k> derives another: a wrong plate, a wrong seed or a wrong passphrase
  (drop it or fix it), or the card's key at this seat is not <plate k \| record k>'s (the card is wrong: deposit
  nothing to it)``".
- **M3-2, L1829-1832.** Old: "``seat @<i>: seed <n> derives another xpub: a wrong seed or passphrase, or a line copied
  wrong (`verify` takes no passphrase: if your seed has one, compare the xpub your signer shows at the line's origin
  path with the line)``". New: "``seat @<i>: seed <n> derives another xpub: a wrong seed or passphrase (`verify` takes
  no passphrase: if your seed has one, compare the xpub your signer shows at the line's origin path with the line), a
  line copied wrong, or the card's key at this seat is not seed <n>'s (the card is wrong: deposit nothing to it)``".
- **M3-3, L3211.** After "@<i> may be the wrong one; see "If a seat's key is in doubt" in `mr --help` ``." (before
  "In `upgrade`, once the"), insert: " In `upgrade`, a seat the md1 keys and declares a master fingerprint other than
  `00000000` for, which no given seed and no record checks, prints, immediately above its ``seat <i>: letter <L>
  typed, not checked against a seed …`` line, ``seat <i>: the md1 declares fingerprint <c> here and nothing in this
  run checks its key: its holder's check below is the only check``: that holder's check refuses a card whose key at
  the seat is not their seed's."

## 4. Item 4: `xr-s15-o1-root-alone-spend-hot-seat` (I)

### 4.1 Spec delta

- **S4-1, §7 `create` *Root mode: report* (L28017).** Old: "\"root <n>'s children alone spend shape <k> at once\"
  where true;". New: "\"root <n>'s children alone spend shape <k> at once\" where true (here and in the next line, the
  hot seat counts as made by root <n> when root <n> made its parent, as in AT21; errata E99);".
- **S4-2, `design/SPEC_ERRATA_mr_v0_1.md`: new entry after E98.**
  Heading: "## E99 (erratum): the root report counts the hot seat as made by the root that made its parent".
  Body: "§7 `create` *Root mode: report*. The lines "root <n>'s children alone spend shape <k> at once" and "after
  <delay>, root <n> alone spends shape <k>'s <path>" read the card seats root <n> made, without the hot seat. A shape
  spent alone through the hot seat, whose parent root <n> made, got no line, although the kit notes say "root 1's
  plate (seed B is its child) alone spends the hot path" (xr-2026-11-11 s15 O-1, graded Important in sweep 1122: a
  safety report that omits a party who can spend alone). The hot seat now counts as made by root <n> when root <n>
  made its parent, as AT21 counts it. The texts are unchanged."

### 4.2 Code delta (the grader's, run in the triage)

- **F6, `crates/mr-codec/src/app/create/rootrun.rs` `report_lines` (L934-942).** A new parameter `hot_parent:
  Option<u8>` after `hot_seat`. L991 `let seats: BTreeSet<u8> = r.made.clone();` becomes `let mut seats` followed by:
  when `(hot_seat, hot_parent)` are both `Some((h, p))` and `r.made_letters.contains(&p)`, `seats.insert(h)`.
- **F6-call, `crates/mr-codec/src/app/create.rs` L4701-4709.** Pass `hot_run.as_ref().map(|h| h.plan.child.parent)`
  after `hot_seat,`.

### 4.3 Row (in `sw1122b_items.rs`)

- **`sw1122b_root_report_hot_seat_shape`** (P, RED). `root_fixtures::j4()` with roots FX3 and FX4, shapes file
  "template wsh(multi(2,@0,@1))\nslots none\n\ntemplate wsh(or_d(pk(@2),multi(2,@0,@1)))\nslots none\n", `--seat-map
  B,E,hot`, `--role alice=creator:B,E`, `keys_from_children(Network::Signet, "")`, `create_args("signet", true)`,
  the two roots' stdin then "Alice's phone". Two legs, with `--seeds <FX3's child B on signet>` and without `--seeds`:
  each exits 0 and stdout holds "root 1's children alone spend shape 1 at once"; the leg without `--seeds` holds no
  "root 2's children alone spend". At RED both legs lack the line (the report prints only the four "shape <k>: root
  <n> makes seat @<i>" lines). Mutant caught: F6-call passing `None`.

TRACE quote: §7 "the hot seat counts as made by root <n> when root <n> made its parent". Not "printed".

### 4.4 Tests that change, toolkit manual

Tests: none (measured, section 6). Manual **M4-1**, `45-mr.md` L3858-3859: after "``after <delay>, root 1 alone spends
shape 0's <path>`` where true" insert " (the hot seat counts as made by root 1 when root 1 made its parent)".

## 5. RED rows run on master 169074cc (signet)

The nine rows of this FIX (the committed rows of `sw1122b_items.rs`, written from sections 1.5 to 4.3 for this check
and not committed), run on master 169074cc (tests only, no code change): `cargo nextest run --locked --build-jobs 6
-j 6 --no-fail-fast -E 'test(/sw1122b_/)'` (log `/scratch/cache/fold1122b-red.log`): `10 tests run: 1 passed, 9 failed,
5274 skipped`. The one that passes is `sw1122b_successor_replaced_seat_reads_its_own_letters` (not RED: master exits 0).
The eight fail each for the stated reason (an exit 0 where 1 is decided, or the printed line or clause absent). The
bullets below are the earlier scratch reads of the same runs (the author's 14 scratch tests, 2026-11-22):

- **R1 (item 1).** J base with `bob=heir:B`: exit 1, "mr: heir bob's kit spends today: … at epoch 0 (@0): the heir
  never holds a path that spends today (seat @0 has letter B, heir bob's, by `--seat-map B,D`: …)". Its addendum
  (keep D at @1, add F at @2) with `bob=heir:B`: exit 0, kit bob "if this kit is new to this set: ms1 plates: seed B,
  seed D". The same on JH. Every-seat leg, `bob=heir:B,D`: base exit 1 "mr: heir bob's kit would hold every seat: the
  heir never holds every seed"; addendum exit 0. `--card` leg: A1 with `bob=heir:F` exit 1 "… (@2): the heir never
  holds a path that spends today"; A2 (`--addendum-to J --card A1`, keep D at @1, add G at @3) with `bob=heir:F` exit
  0; with `bob=heir:D` exit 0 (control).
- **R2 (item 2).** JH with `bob=heir:D`: exit 1 with the BIP-85 text. Its successor (`--replace @1`, D kept) with
  `bob=heir:D`: exit 0, kit bob "ms1 plates: seed D". Probe P1 (log `/scratch/cache/fixdoc-1122b-red2.log`), the
  parent's seat seed-replaced to G: `bob=heir:D` exit 0, kit bob "if this kit is new to this set: ms1 plates: seed D";
  `alice=creator:B,G,D` exit 0.
- **R3 (item 3).** C-1 keyed, C-1 unkeyed, C-2: exit 0, no "nothing in this run checks its key" line; C-1 stdout
  "seat map unverified" then "seat 1: letter B typed, not checked against a seed (block `avoid` … `cable`): the
  holder of that seed must run `mr verify --network signet --seeds - --seat-lines "THEIR_KIT_SEAT_LINES"` (at its
  seeds prompt, THEIR_OWN_SEED) at their kit before the first deposit". The printed check with Bob's seed: exit 1,
  "mr: seat @1: seed 1 derives another xpub: a wrong seed or passphrase, or a line copied wrong (…)". `mr verify
  <card> --seeds -` with Bob's seed: exit 1, "mr: seat 1: the card carries its xpub and seed 1 derives another: a
  wrong plate, a wrong seed or a wrong passphrase; drop it or fix it". Probe P2: the plain `full()` upgrade prints 0
  such lines.
- **R4 (item 4).** Both legs exit 0 and lack "root 1's children alone spend shape 1 at once".

**GREEN, simulated.** Every code delta of sections 1-4 (with the fold: `ChainShape`, `chain_held`, F1-c and F1-d as
printed, F2 for every chain run, F4 with `md1_declared`, the ruled clauses) applied to 169074cc as a scratch change
(`/scratch/cache/fold1122b-src.patch`; the regenerated vectors `/scratch/cache/fold1122b-vec.patch`; the rows
`/scratch/cache/wt-mr-fold1122b/crates/mr-cli/tests/sw1122b_items.rs`), then removed. Rows run: `11 tests run: 11
passed, 5272 skipped` (the nine new rows and the two kept rows; log `/scratch/cache/fold1122b-gate-code.log`). The
architect's runs of the successor case (master 169074cc: exit 0 and kit bob "ms1 plates: seed B"; the plant, chain
shapes read through the new card's letters: `sw1122b_successor_replaced_seat_reads_its_own_letters` fails with the
spends-today text at (@0); with each card's own letters it exits 0) are in `agent-reports/architect-sweep-1122b-texts.md`.

## 6. Tests that change (measured)

All code deltas applied to 169074cc with the nine rows, F5-vec's regenerated vectors and the ruled clauses, `cargo
nextest run --locked --build-jobs 6 -j 6 --workspace --no-fail-fast` (log `/scratch/cache/fold1122b-full.log`): `5248
tests run: 5240 passed, 8 failed, 35 skipped` (the 5248 include the nine rows). The 8 are exactly the 7 text pins of
3.6 (`jf3_4_keyed_binding_wrong_key_refused`, `jf5_4c_xpub_refusal_gives_the_passphrase_step`,
`pr31_verify_seat_lines_failures`, `pr37_verify_seat_lines_unagreed_line_names_each_seed`,
`pr37_seatkey_unagreed_line_fails_per_seed`, `m10a_seat_a0_mismatch_refused`, `m10a_seat_vec_a0_keyed_card`) and
`w14s1_codec::w14s1_hdr_cards_unchanged_at_31_or_less` (3.6, before its exception edit). With the E98 list, `names.len()`
405 and `BASE` e5b25218…aae662 applied it passes (`1 test run: 1 passed`); the architect's hash is the measured value
(its first failing run printed it). The 3 corpus readers pass with the two vector files regenerated. Items 1, 2 and 4
change no test. The TRACE quote allowlist gains no entry. The 8 pins plus 3 corpus readers are the tests that change.

## 7. Gate (for the build)

The repo's phase-close list (CLAUDE.md "Process gates"): `cargo nextest run --locked`, `cargo test --locked --doc`,
`cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, the doc job, `bash
ci/repro/vendor-freshness.sh`, `python3 scripts/trace-quote-check.py`. Then `bash scripts/sweep-1122b-fix-gate.sh`
(committed with this FIX). Its stages:

- `pre` (master): every OLD text once, no NEW text, no E96-E99;
- `spec`: the spec and errata texts, the TRACE section and the printed row;
- `code`: the code texts (field, loops, F2, F3, F4, F5, F6);
- `rows`: the nine new rows plus `sw1122_addendum_hot_parent_unlisted_still_mints` and
  `sw1122_addendum_heir_lists_hot_parent_no_hot_seat` (unchanged), by exact name; 11 must run and pass;
- `trace`: the quote and runs checks;
- `manual-pre` and `manual-post` with `TOOLKIT_MANUAL=<45-mr.md>`.

Measured at 169074cc (log `/scratch/cache/fold1122b-gate-master.log`): `pre` PASS (49 checks); `manual-pre` PASS on
toolkit dbac472f's 45-mr.md; `spec` FAIL (22 FAIL lines: RED shown); `code` FAIL (27 FAIL lines, log
`/scratch/cache/fold1122b-gate-code-master.log`). On the scratch-applied code of section 5 (log
`/scratch/cache/fold1122b-gate-code.log`): `code` PASS (28 checks), `rows` PASS (11 run, 11 passed), `trace` PASS; on
45-mr.md with M3-1, M3-2, M3-3 and M4-1 applied by script, `manual-post` PASS. `spec` GREEN is not run here (the spec,
errata and TRACE edits are the build's; the gate's spec strings were checked against this FIX's text by script).
The script header states what it does not cover: the full suite, doc tests, clippy, fmt, the doc job,
vendor freshness, the Windows, macOS and regtest CI jobs, the toolkit's own CI and the `ci/toolkit-manual.rev` bump,
the mutants named in the rows, the corpus regeneration's byte content (the drift gates in the full suite cover it),
the retired-card and second-copy skip of F2 (no row: code read), the whole-diff review, and whether the ruled
texts are right.

Mutants the builder runs, each against its row (the row must fail): F1-d removed; F1-c removed; F2 pushing
`run.cards[0]` only; F2 kept inside the addendum block; chain shapes read through the new card's letters; F3 removed; F4 removed; F4 placed after the "typed" line; each F5 clause reverted; F6-call
passing `None`.

Toolkit lockstep (CLAUDE.md): the toolkit PR holding M3-1, M3-2, M3-3 and M4-1 merges first, then this PR sets
`ci/toolkit-manual.rev` to toolkit master.

TRACE: a new section "## FIX sweep-1122b (errata E96, E97, E98, E99)" after the sweep-1122 section (L14721-14733),
before "## Phase close notes", with one header line ("Spec §5c and §7 (errata E96-E99). Rows in
`crates/mr-cli/tests/sw1122b_items.rs`.") and the table header of the sweep-1122 section. One table line per row of
1.5, 2.5, 3.5 and 4.3, in that order: Spec § the section its Quote is in (§5c, or §7 for
`sw1122b_holder_check_names_wrong_card` and `sw1122b_root_report_hot_seat_shape`); Line `L<n>`, the spec line that
holds the Quote's first word after the delta; Quote as given there; Rule (short) the row's first sentence there,
cut at its first period; Kind P; Phase "E96", "E97", "E98" or "E99" by item; Test-row prefix the row's name; Gate
GREEN. `scripts/trace-runs-rows.txt`
gains `["sw1122b_holder_check_names_wrong_card", "printed"]`.

## 8. Spec-sentence to row coverage

| Spec sentence (after the delta) | Row |
|---|---|
| S1-1, spend-today over the live base card's shapes | `sw1122b_addendum_heir_spends_base_today` |
| S1-1, every seat of one of those shapes | `sw1122b_addendum_heir_every_seat_of_base` |
| S1-1, each live addendum given with `--card` | `sw1122b_card_addendum_heir_spends_today` |
| S1-1, the `--supersedes` card's shapes (a successor) | `sw1122b_successor_heir_spends_predecessor_today` |
| S1-1, the live cards read after the new card's own shapes | `sw1122b_successor_own_shape_refusal_first` |
| S1-1, each card read through its own seat letters | `sw1122b_successor_replaced_seat_reads_its_own_letters` |
| S1-1, retired and second copies not read; no-epoch shape skipped | code read (gate `code`); not a row |
| S1-1, other-rows note unchanged | no test changes (section 6) |
| S1-2 (§5d pointer) | covered by the S1-1 rows |
| S2-1 | `sw1122b_successor_heir_lists_seatless_hot_parent` |
| S3-1 | `sw1122b_upgrade_unchecked_keyed_seat_line` |
| S3-2, S3-3 ((a0) clause) | `sw1122b_holder_check_names_wrong_card` (verify leg); the 3.6 pins |
| S3-4 (seat-lines clause) | `sw1122b_holder_check_names_wrong_card` (printed leg); the 3.6 pins |
| S4-1 | `sw1122b_root_report_hot_seat_shape` |

## 9. STOPs

None for the build. Open, not decided here, and waiting for Brian: whether a retired card's unswept funds count for the
heir tests (architect open question 1: E96 skips a retired card given with `--card`, S1-1; the skip is unchanged by
this FIX). Decided here: the order and scope of the chain shapes (S1-1), the skip of a no-epoch shape, the other-rows
note unchanged, the successor's own entry over the predecessor's (F3), the seatless-only arm, the line's stream and
place (3.1), the clauses' wording and scope (3.2, ruled by the architect), the corpus regeneration, E-numbers.

## 10. FOLLOWUPS

This PR appends no FOLLOWUPS line. The status lines that close the four items, and the proposed new lines, are given
verbatim in the author's report (coordinator `agent-reports/fix-doc-mr-sweep-1122b.md`), to be direct-pushed after
the build merges, with the GREEN commit's sha. The line closing the successor case
(`sw1122b-successor-heir-spends-predecessor`, grade C, kind funds, refs `sw1122-addendum-heir-spends-base-today`) is
in the architect's report `agent-reports/architect-sweep-1122b-texts.md`.
