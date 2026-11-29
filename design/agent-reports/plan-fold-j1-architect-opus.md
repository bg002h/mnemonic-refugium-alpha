# Fold J slice J1 build plan: architect's answers to J1-PLAN-OPEN Q1-Q14 (Opus)

**Artifact:** `design/PLAN_build_fold-j1.md` at `e66ab6f1` (branch
`plan/fold-j1`), with the spec, TRACE and FOLLOWUPS at the same head; code
at `53113fef` (the plan commits change no code).

**Scope:** the 14 questions of plan §3.2/§3.4 only. Each answer gives the
decision, the reason, and paste-ready text with its target file and
anchor. Every marker line follows plan §3.2's form, `<!-- J1-PLAN-OPEN Qn
ANSWERED: <option> -->`, written on the line after the question's
`<!-- J1-PLAN-OPEN Qn -->`.

**Three findings change what the author's options assumed.** Each sits
inside its question, and each is machine-checked:

1. **Q3:** an addendum of a horizon card cannot be made with shapes that
   have no epoch axis. `create --addendum-to` writes the parent's horizon
   (spec §5d), but decode refuses a horizon on a card none of whose shapes
   has an epoch axis (`card.rs:1266-1271`, `check_header_flags`). Neither
   the spec nor the plan says what `create` does then. So the row's "A's
   horizon 20" fails on any parent, NT included, unless A's own block has
   an epoch axis. Separately, the option-A fixture name "NH" is already
   taken: step K's `fj1_kit_helper_at53_runs` (plan L5635, K-C2) uses NH.
2. **Q4:** option A as framed ("append the chain flags") still leaves the
   note naming inputs that are clap conflicts or refusals on a later card:
   `--seat-map` (always printed), `--horizon` (addendum), `--hot @<j>` and
   the bundle flags (successor), and the shape flags and `--preset none`
   (carry-over). It also drops `--room 16`, the flag that makes a room
   successor. The answer gives the later-card note in full.
3. **Q8:** the stated case does not occur. `history::confirm` confirms a
   hot card by its hot seat's declared fingerprint (`history.rs:461-489`),
   and HS carries one, so `confirm(E, HS) = Confirmed`. Measured: HS made
   as the fixture gives `Confirmed`; the same card with `--no-fingerprints`
   gives `Unconfirmed`. Only a predecessor without the Fingerprints TLV
   (and with no Pubkeys key at the hot seat) reaches `HotOnCannotConfirm`.

**No FJ1 row count changes.** Q3, Q4, Q5 and Q8 each add a leg to an
existing row homed at the step that builds the code. Q1's row is already
counted in the 189. So §4.2, step 1.6, the `add` list (L1094), the FJ1
paragraph and the gate counts (189) stay as written.

**Machine checks run (worktree, toolchain 1.85.0):** `cargo build --locked
-p mr-cli --tests` (exit 0). A temporary probe test (two `#[test]`s, run
with `cargo nextest run --locked -p mr-cli -E 'test(/zz_arch_probe::/)'`,
2 passed, then deleted and `all.rs` restored) printed the following:

- N with `--horizon 20 --bundle-account B:84:0`: exit 1, "mr: `--horizon`:
  this card has no epoch axis, so no e_hi to move (§3)".
- NT (block 0 `wsh(multi(2,@0,@1,@2))` with `epochs`, `delta-blocks
  52560`, `anchor-height 1000000`) with the same flags: exit 0, "horizon:
  20 years: the heir's default scan covers epochs 0 … 23 (48
  descriptors, about 68 s)".
- `mr address <N> --epoch 1 …`: exit 1, "mr: epoch 1 does not exist: this
  card has no epoch axis, so only epoch 0 exists (spec §5)".
- HS (the fixture's command): `history::confirm(seed E, HistoryCard::
  from_card(HS)) = Confirmed`; HS with `--no-fingerprints
  --accept-typed-letter @0 --accept-typed-letter @1`: `Unconfirmed`.
- Q14's two spec edits were applied to a scratch copy (both old texts
  matched exactly once). `trace-quote-check.py` on that copy: `0 new, 199
  allowlisted; 0 stale; 0 unparsed`, exit 0.

Other facts were checked with grep against the code and the documents:
clap conflicts (plan edit A1), `seat_keys`, `remint_note`, `remint_inputs`,
`seat_sources`, `other_letter_seed`, `HotOnCannotConfirm`'s text,
`CREATE_ROOM = 16`, the spec's §7 quoting rule (L26104-26112), the AT84
and AT85 texts, and the count of AT85 endings in TRACE (4, all in rows
6350-6352).

**Housekeeping:** an untracked `crates/mr-cli/examples/zz_arch_probe.rs`
(not mine, timestamp 20:03) is in the worktree. I did not open it. The
controller should delete it before committing.

---

### Q1

**Decision:** recommend **A**, the hot seat as an unused parent seat like
any other. B is viable. C is not recommended. This is the owner's call.

**Why.**
- A is the literal reading of §5d. "The given seed of its letter fills
  it", and the hot seat's letter is the child's (`<X0>`). It adds no
  mechanism. Every outcome is safe: nothing requires a key at an unused
  seat (the X-2 ruling), and the per-seat line sends the holder to "a card
  that uses it" (HN), where seed B confirms the hot child today.
- B fits the sentence "the chain's bundle list, its hot entry included, is
  the live base card's" (§5d L20509-20510). It also matches J3's later
  rule that an addendum's "hot seat and hot entry are its live base
  card's, when that card is given" (§5f L22946-22949). That rule is J3's
  own item lookup, so A does not contradict it.
- C contradicts the frozen bullet "gives it, whether or not an input fills
  it" and needs a spec PR.

**In plain words.**
- **A:** Alice checks an addendum with her seed B. Seat @2 prints "in no
  shape of this card, which needs no key there; check this seat's seed or
  plate with a card that uses it". She confirms the hot child by checking
  HN, as she already does. The hot child's own ms1 plate confirms @2 on
  the addendum too. Nothing new to build.
- **B:** the same run also prints "seat @2: confirmed by the Fingerprints
  TLV" when HN is given. That is one more confirmation, but it adds code
  in step X: the base card's hot entry and bundle letters copied into the
  addendum's seating. The hot-seat-specific texts (the empty-hot-seat
  hint, the hot-parent note) can then appear on an addendum, which no row
  covers.
- **C:** seat @2 disappears from the addendum's report, and a plate or
  record there is set aside as "no seat of this card". This needs a spec
  change.

**Exact text: option A.** In `design/PLAN_build_fold-j1.md` §3.2, under
`<!-- J1-PLAN-OPEN Q1 -->`:

```text
<!-- J1-PLAN-OPEN Q1 ANSWERED: A -->
```

Step 1 applies edit **U1** (§8.5, as written). Nothing else changes.
FOLLOWUPS `mr-fold-j1-addendum-hot-parent-seat`: append the disposition
below and set its status.

```text
- **Disposition:** decided by the owner on <date>: option A (J1 plan §3.2 Q1): an addendum's parent hot seat is an unused parent seat like any other; only a seed of its letter (the hot child's own ms1 plate) or a plate or record at its path fills it, and AT4 prints no `"HOT_RECORD"` on an addendum (no addendum shape uses the hot seat). Row `fj1_add_hot_parent_seat_unused` (plan §8.5 edit U1).
- **Status:** `resolved` (branch `plan/fold-j1`)
```

(It replaces the entry's `- **Status:** \`open\`` line.)

**Exact text: option B** (if the owner picks it).

```text
<!-- J1-PLAN-OPEN Q1 ANSWERED: B -->
```

Step 1 applies edit **Y1** (§8.5, as written). In step 7 (V), in the doc
comment of `chain_seating_card` (the block at plan L4367-4381), insert
after "… (Build impact (34); no such card: the entry stays `None`)." and
before "On a one-card run":

```text
/// On an addendum (`cards[i].header.link` is
/// `Some(CardLink::Addendum { parent_set_id, .. })`) whose own `sc.hot` is
/// `None`, when some other card `c` given is a base card (link `None` or
/// `Some(CardLink::Successor { .. })`) whose set id equals `parent_set_id`
/// (the first such card in order): `let base = seating_card(c, network);`
/// and, when `base.hot` is `Some(h)` and `sc.letters.contains(&h.child_letter)`,
/// `sc.hot = Some(h)` and `sc.named = base.named.clone()` (J1 plan Q1 = B:
/// the chain's bundle list, its hot entry included, is the live base
/// card's, spec §5d L20509-20510). Built in step X (X2), with the fields
/// above.
```

Also add to X2's sentence (plan L5074) ", and, on an addendum, the live
base card's hot entry and bundle letters (Q1 = B)". FOLLOWUPS disposition
as for A, with "option B (…): the given live base card's hot entry fills
an addendum's parent hot seat through seed <P>" and "(plan §8.5 edit Y1)".

**Option C:** not given. It needs a J1 spec PR changing *Its unused parent
seats need no key*, which the owner would author first.

**Machine checks run:** `SeatingCard::of` reads `hot` and `named` only
from the card's own bundle list (`seating.rs:80-111`), so an addendum
(which has no bundle) has `hot = None` under A. `other_letter_seed`
(`seating.rs:5105-5113`) warns, and does not refuse, for a given seed whose
letter no seat uses. AH's fixture command was read (plan L11632-11652):
shapes `wsh(multi(2,@0,@3))`, so @1 and @2 are unused parent seats.

**Confidence:** high that A and B are both safe and that A is the literal
reading. Medium on which the owner prefers.

### Q2

**Decision:** **A**, as written.

**Why.** Every observable behaviour (texts, order, refusals, rows) is
already an edit block or decided prose, and the rows pin the prose bodies.
Option B moves the build into an uncompiled plan, which cannot be reviewed
in one round. Option C triples the rounds. The plan's own rule covers a
gap a review finds: that step gets the decision as a fold, not edit
blocks.

**Exact text:** `design/PLAN_build_fold-j1.md` §3.2, under `<!--
J1-PLAN-OPEN Q2 -->`:

```text
<!-- J1-PLAN-OPEN Q2 ANSWERED: A -->
```

**Machine checks run:** none needed.

**Confidence:** high.

### Q3

**Decision:** **A, amended.**
- The fixture is **NT** (not NH, which step K already uses for the
  helper row).
- The addendum half uses an addendum whose block has an epoch axis.
- `create --addendum-to` gets a clean refusal for an addendum of a
  horizon card whose shapes have no epoch axis (a new text, pinned by the
  same row).
- A FOLLOWUPS must-decide asks the owner whether to lift the decode rule
  for addenda.

**Why.** "N made with `--horizon 20`" is refused (measured), and NT
works (measured). But spec §5d says "`create --addendum-to` writes the
parent's horizon", chain check 7 requires it to be equal, and spec §3
refuses "the flag … on a card with no epoch axis" (`check_header_flags`,
`card.rs:1266-1271`, which reads only the card's own shapes). So the row's
"then A's command: A's horizon 20" cannot hold on any parent: A's block
`wsh(multi(2,@0,@3))` has no epoch axis, and the card `create` makes would
fail its own decode at plan A-4 item 8.

The same holds for any holder who adds a person to a horizon card with a
plain shape. That is a likely path, and today it would fail with a decode
error after encoding. The plan must decide what `create` prints. A
fail-closed refusal naming the remedy is the most the plan may decide.
Lifting the rule is a wire/spec decision for the owner.

**Exact text.**

(a) `design/PLAN_build_fold-j1.md` §3.2, under `<!-- J1-PLAN-OPEN Q3
-->`:

```text
<!-- J1-PLAN-OPEN Q3 ANSWERED: A (fixture NT; A's block on NT with an epoch axis; AT-horizon refusal) -->
```

(b) Fixture: in edit **R1** (`crates/mr-cli/tests/fj1_common/mod.rs`),
insert after `pub fn n() -> Made { … }`:

```rust
/// NT's block 0 (J1 plan Q3): N's block 0 with an epoch axis.
pub const NT_BLOCK0: &str =
    "wsh(multi(2,@0,@1,@2))\nepochs\ndelta-blocks 52560\nanchor-height 1000000";

/// A's block with an epoch axis (J1 plan Q3): an addendum of a card with a
/// horizon needs an epoch axis of its own (spec §3).
pub const A_EPOCH_BLOCK: &str =
    "wsh(multi(2,@0,@3))\nepochs\ndelta-blocks 52560\nanchor-height 1000000";

/// Fixture NT (J1 plan Q3): N's command with block 0 `NT_BLOCK0`, and
/// `--horizon 20 --bundle-account B:84:0`.
pub fn nt() -> Made {
    let mut a = s(&[
        "--shapes",
        &shapes(&[NT_BLOCK0, N_BLOCKS[1]]),
        "--seat-map",
        "B,C,F",
        "--keys",
    ]);
    a.extend([key('B', 0, 0), key('C', 1, 0), key('F', 2, 0)]);
    a.extend(roles(&N_ROLES));
    a.extend(s(&["--hot-cold-seed", "--horizon", "20", "--bundle-account", "B:84:0"]));
    create(&a)
}
```

Add `nt()` to the fixtures list of plan §4.1 (after `hs()`), and "NT" to
step K's K-C2 list of fixture names that are new to the plan (none
collide: NT occurs nowhere in the plan or TRACE).

(c) TRACE `fj1_add_horizon_and_s_total` (row at TRACE L6275), replace the
rule cell text

```text
(codec read of A's header) A's horizon field equals N's and its S_total is 18; N made with `--horizon 20`, then A's command: A's horizon 20; A's command with `--horizon 20`, and with `--room 4`: exit 2, clap's conflict text
```

with

```text
(codec read of A's header) A's horizon field equals N's and its S_total is 18; (J1 plan Q3) NT (N's command with N.shapes's block 0 given `epochs`, `delta-blocks 52560` and `anchor-height 1000000`, and `--horizon 20 --bundle-account B:84:0`), then A's command with `--addendum-to NT` and its block given the same three lines: exit 0, A's horizon 20 and S_total 18; A's command with `--addendum-to NT` as written (its block has no epoch axis): exit 1, exactly "mr: card <dNT>'s horizon is 20 years, which an addendum repeats, but no shape of this addendum has an epoch axis, and a card with a horizon needs one (§3): add the lines `epochs`, `delta-blocks BLOCKS` and `anchor-height HEIGHT` (or `delta-seconds SECONDS` and `anchor-time TIME`) to a block of the `--shapes` file"; A's command with `--horizon 20`, and with `--room 4`: exit 2, clap's conflict text
```

(d) TRACE `fj1_succ_room_takes_fields` (L6337), replace

```text
N made with `--horizon 20` and `--bundle-account B:84:0`; its room successor (R's command): horizon 20 and the same bundle entry; with `--horizon 25`: 25
```

with

```text
(J1 plan Q3) NT (N's command with N.shapes's block 0 given `epochs`, `delta-blocks 52560` and `anchor-height 1000000`, and `--horizon 20 --bundle-account B:84:0`); its room successor (R's command with `--supersedes NT`, its `<file>` NT's two blocks): horizon 20 and the same bundle entry; with `--horizon 25`: 25
```

(The two TRACE edits are new R-step edits of step 1. Their quote cells
are unchanged.)

(e) Step 4's row table (plan L3580), replace the cell

```text
| fj1_add_horizon_and_s_total | fj1_add.rs | **STOP Q3** (its "N made with `--horizon 20`" is refused today); the other three runs as written | |
```

with

```text
| fj1_add_horizon_and_s_total | fj1_add.rs | NT = `fj1_common::nt()`; "A's command with `--addendum-to NT`" = `a_args(&nt, &[])`, and "its block given the same three lines" = the same with the value after `--shapes` replaced by `shapes(&[A_EPOCH_BLOCK])`; <dNT> = `nt.digest`; the horizon read as `card().header.horizon` | NT |
```

and the cell at L3620

```text
| fj1_succ_room_takes_fields | fj1_succ.rs | **STOP Q3** | |
```

with

```text
| fj1_succ_room_takes_fields | fj1_succ.rs | `r_args(&nt, &[])` with the value after `--shapes` replaced by `shapes(&[NT_BLOCK0, N_BLOCKS[1]])`; the bundle entry compared with NT's `card().header.bundle` | NT |
```

(f) Step 4, **A-4**, append item 10:

```text
10. *An addendum of a card with a horizon* (J1 plan Q3). Right after `let (h, d, fps_added) = build_card()?;` (:3157), on an addendum run: when `matches!(mr_codec::card::check_header_flags(&h), Err(mr_codec::Error::HorizonNoEpochAxis))` → `Failure::fail(chain_text::addendum_horizon_no_axis(&d0, years))`, exit 1, `d0` the digest of `cards[0]` (hex), `years` its horizon field's value. (Without it the card `create` encodes fails its own decode at item 8.) Row `fj1_add_horizon_and_s_total`.
```

and to the chain_text edit block (R41/R42, `crates/mr-codec/src/chain_text.rs`)
append:

```rust
/// An addendum of a card with a horizon whose shapes have no epoch axis
/// (J1 plan Q3; spec §3: a horizon "is refused on a card with no epoch
/// axis"; §5d: an addendum repeats its parent's horizon). `d` the parent's
/// digest, `years` its horizon.
pub fn addendum_horizon_no_axis(d: &str, years: u32) -> String {
    format!(
        "card {d}'s horizon is {years} years, which an addendum repeats, but no shape of this addendum has an epoch axis, and a card with a horizon needs one (§3): add the lines `epochs`, `delta-blocks BLOCKS` and `anchor-height HEIGHT` (or `delta-seconds SECONDS` and `anchor-time TIME`) to a block of the `--shapes` file"
    )
}
```

(The implementer converts the header's horizon field type to `u32` at the
call. If `Error::HorizonNoEpochAxis` is not the variant's name at the
build's base: stop and ask.)

(g) `design/FOLLOWUPS.md`, a new entry (after
`mr-fold-j1-addendum-hot-parent-seat`):

```text
### `mr-fold-j1-addendum-horizon-epoch-axis` — owner must-decide: an addendum of a card with a horizon needs an epoch axis of its own

- **Surfaced:** 2026-10-14, the J1 build plan's architect answers (`design/agent-reports/plan-fold-j1-architect-opus.md`, Q3).
- **Where:** `design/SPEC_refugium_mr1.md` §3 (*Horizon*: "the flag is refused on a card with no epoch axis"), §5d *An addendum's horizon and S_total* and chain-wide check 7; `crates/mr-codec/src/card.rs` `check_header_flags`.
- **What:** an addendum repeats its parent's horizon, but decode refuses a horizon on a card none of whose own shapes has an epoch axis, so an addendum of a horizon card made only of epoch-less shapes (a plain multisig for a new person) cannot exist. The J1 build refuses it cleanly in `create --addendum-to` (`chain_text::addendum_horizon_no_axis`, fail-closed, its remedy runs). The owner decides whether to lift the decode rule for a card with the addendum flag (its horizon is the chain's), or to keep the refusal.
- **Owning phase:** before v1 ship prep (a wire rule; J1's refusal stands until then).
- **Status:** `open`
- **Tier:** `v0.1-blocker`
```

**Machine checks run:** N with `--horizon 20` refused, and NT exit 0 with
the horizon line (probe). `check_header_flags` reads only the card's own
`h.axis` and `more_shapes` axes (`card.rs:1266-1271`). The plan has no
`HorizonNoEpochAxis`, `check_header_flags` or addendum-horizon handling
(grep: 0 hits). NT occurs 0 times in plan and TRACE; NH occurs 3 times in
the plan (Q3 and step K). The addendum-with-epoch-block run itself was
not run (`--addendum-to` is not built). It rests on NT's block form,
measured on a first card.

**Confidence:** high on the defect and the fixture. Medium on the refusal
wording, which is a new printed text covered by FOLLOWUPS
`mr-fold-j1-wordings-fable-review`.

### Q4

**Decision:** **A, extended:** a later card's re-mint note names its chain
inputs by digest and leaves out every input its kind refuses. The fold-I
re-mint lines of an addendum skip its unused parent seats.

**Why.** On a later card, today's `remint_note` (`kits.rs:3664-3888`) and
`remint_inputs` (`create.rs:4325-4446`) print inputs that refuse:
- `--seat-map` is always printed (`seat_map: Some(..)`), and is a clap
  conflict of both chain flags (plan edit A1).
- On an addendum, the horizon clause prints `--horizon` or "10 years, the
  default", where the horizon is the parent's and `--horizon` is a
  conflict.
- On a successor: "with `--hot @j`" (a conflict), the bundle flags (a
  conflict), and on a carry-over the axis, slot and "takes `--preset
  none`" items (each refused).
- `--room 16` is dropped because it equals `CREATE_ROOM`, and that turns a
  room successor's re-mint into a carry-over.

Appending flags alone leaves all of these. Each failure is fail-closed (a
refusal, or the `--digest` check), but the note is the holder's only
recipe. It is a printed instruction that fails as printed, so it cannot
be a Minor.

**Exact text.**

(a) §3.2, under `<!-- J1-PLAN-OPEN Q4 -->`:

```text
<!-- J1-PLAN-OPEN Q4 ANSWERED: A, extended (step K, K.5) -->
```

(b) Step 9 (K), a new sub-step after K.4, titled **K.5. The re-mint note
of a later card (J1 plan Q4)**:

```text
**K.5. The re-mint note of a later card** (J1 plan Q4; the spec is silent). On a later card the note names the chain inputs by digest and none of the inputs its kind refuses (`--seat-map`, `--round`, `--horizon` on an addendum and a carry-over, `--room` on an addendum, `--hot`, `--hot-on`, `--bundle-card`, `--bundle-account`, and a carry-over's shape and field flags).

1. `crates/mr-codec/src/kits.rs`: `RemintInputs` gains `pub chain: Option<RemintChain>` (`None` on a first card and on `upgrade`; the `Default` gives `None`), and:

   /// A later card's chain inputs for its re-mint note (J1 plan Q4).
   #[derive(Debug, Clone, PartialEq, Eq)]
   pub struct RemintChain {
       /// `--addendum-to` or `--supersedes`.
       pub flag: &'static str,
       /// That card's digest (16 hex digits).
       pub base: String,
       /// Each `--card`'s digest, in the order given.
       pub cards: Vec<String>,
       /// `--no-other-addenda` was given.
       pub no_other_addenda: bool,
       /// `--room` as given: `Some` exactly on a room successor.
       pub room: Option<u16>,
       /// The `--replace` seats, ascending.
       pub replace: Vec<u8>,
       /// The seats whose letter the run read (`ChainRun::kept_letters[i]` is `None`), the hot seat left out, ascending.
       pub letter_seats: Vec<u8>,
       /// An addendum's unused parent seats (`kept_letters[i]` is `Some` and no shape uses `i`), ascending; empty on a successor.
       pub unused: Vec<u8>,
   }

2. `crates/mr-cli/src/create/chainrun.rs`: `pub(crate) fn remint_chain(run: &ChainRun, a: &CreateArgs, hot_seat: Option<u8>) -> mr_codec::kits::RemintChain`, filling each field from `run` (`flag` = `run.cards[0].flag`; `base` = `run.cards[0].card.digest().to_hex()`; `cards` = `run.cards[1..]`'s digests; `room` = `a.room` when `run.kind == Kind::Room`, else `None`; `replace` = the `--replace` seats step S parsed; `letter_seats`, `unused` as their docs say; `no_other_addenda` = `a.no_other_addenda`). `create.rs`, right after `kc.remint = remint_inputs(..);` (:3404-3411): `if let Some(ch) = &chain { kc.remint.chain = Some(chainrun::remint_chain(ch, a, hot_seat)); }` (`hot_seat` the run's, H5).

3. `remint_note` with `inputs.chain = Some(ch)`:
   - The keys clause is `chain_text::remint_later_keys(&remint_sheet_keys(sheet))` in place of `remint_create_keys(..)` (no horizon in it).
   - `have` starts with, in this order: `format!("`{}` with card {}, whose strings this kit keeps", ch.flag, ch.base)`; then, for each `d` in `ch.cards`, `format!("`--card` with card {d}")`, or `"`--no-other-addenda`"` when `ch.no_other_addenda`; then, when `ch.room` is `Some(r)`, `format!("`--room {r}`")`; then, when `ch.replace` is non-empty, the one item `` `--replace @i` `` per seat joined by " " inside one pair of backticks (`` `--replace @1 --replace @2` ``); then, when `ch.letter_seats` is non-empty, `chain_text::remint_letter_seats(&ch.letter_seats)`; then, when `ch.room` is `Some`, `` `--horizon N` `` when `inputs.horizon` is `Some(N)`, else `format!("no `--horizon` (the horizon of card {})", ch.base)`.
   - Then the items of today's note, in today's order, but these are not printed on a later card: the `--room` item (printed above), the template, template-preset, axis (`--delta-*`, `--anchor-*`), `--slots`, `--preset` and "a card of slot 0 alone" items, the seat map item, the `--own-wallet` item, the rounds item and the bundle item. The hot item loses its " with `--hot @{j}`" part. All other items (the shapes file, the roles, the heir card modes, `--no-fingerprints`, the hot item and its history, the tip, the consents and checked letters, `--check-all-epochs`, the sibling item) print as today.

4. `seat_sources` (`kits.rs:3952`): when `card.remint.chain` is `Some(ch)`, a seat in `ch.unused` gets no line (an addendum's unused parent seat takes no key: J1 plan Q5).

5. chain_text (edit block R41/R42) appends `remint_later_keys` and `remint_letter_seats` (below).

Row: `fj1_kit_room_line_at53_at54` (its added leg, edit R-Q4).
```

(c) chain_text append:

```rust
/// The re-mint note's keys clause on a later card (J1 plan Q4), after
/// "set id S"; `sheet` is `kits::remint_sheet_keys(..)`'s clause or "".
pub fn remint_later_keys(sheet: &str) -> String {
    format!(
        "the card does not record its inputs, so keep with this kit the cards it was made from (below), the key of every cold seat its shapes use (`--keys`: its mk1 plate where one was minted, else its key record; a seed never supplies a cold seat's key, and the hot seat's comes from the hot child; a seat whose declared fingerprint came from its seed, §2, by its mk1 plate minted with that fingerprint, else by its record with that seed given in `--seeds` from the kit that holds it, never stored with this one{sheet}) and these: "
    )
}

/// The re-mint note's item for the seats whose letter a later card's run
/// read (J1 plan Q4): `seats` ascending, non-empty.
pub fn remint_letter_seats(seats: &[u8]) -> String {
    let at: Vec<String> = seats.iter().map(|i| format!("@{i}")).collect();
    let (what, them) = if seats.len() == 1 {
        (format!("the letter of seat {}", at[0]), "its seed")
    } else {
        (
            format!("the letters of seats {}", crate::seeds::and_list(&at)),
            "each seat's seed",
        )
    };
    format!("{what} (`--word1 @<i>=` with word 1 of {them}, or that seed in `--seeds`)")
}
```

(If `seeds::and_list` does not take `&[String]` at the build's base, use
its form for `char`s, joining by hand with the same ", "/" and " rule:
stop and ask if neither fits.)

(d) TRACE `fj1_kit_room_line_at53_at54` (L6358), append to its rule cell
(before ` | O | FJ1 |`):

```text
; (J1 plan Q4) Alice's A notes hold a line containing "`--addendum-to` with card <dN>, whose strings this kit keeps", "`--no-other-addenda`" and "the letter of seat @3 (`--word1 @<i>=` with word 1 of its seed, or that seed in `--seeds`)", and no note contains "`--seat-map", "`--horizon" or "no `--horizon`"; no note begins "seat @1 (" or "seat @2 (" (A's unused parent seats); Alice's S notes hold a line containing "`--supersedes` with card <dN>, whose strings this kit keeps", "`--replace @2`" and "the letter of seat @2 (", and no note contains "`--seat-map", "`--preset", "`--delta-blocks" or "a card of slot 0 alone"; Alice's R notes hold a line containing "`--room 16`" and "no `--horizon` (the horizon of card <dN>)"; A's command run twice gives the same strings
```

and step 9's row table cell for `fj1_kit_room_line_at53_at54` (plan
L5631) gets, appended to its "decided" cell: "; Q4 leg: `kit_notes(&a.made_output, "alice")` (A's create stdout), likewise S's and R's; "A's command run twice" = `a(&n).strings == a(&n).strings`". The fixtures cell becomes "N, A, S, R; `kit_notes`".

**Machine checks run:** `remint_inputs` always sets `seat_map: Some(..)`
(`create.rs:4404-4409`). It drops `room` equal to `CREATE_ROOM`
(`create.rs:4437-4443`; `layout.rs:200`: 16). `remint_note` prints the
axis, slots and one-slot items when no shapes file was given
(`kits.rs:3696-3735`), the hot item "with `--hot @j`" (`kits.rs:3818-3823`)
and the bundle item (`kits.rs:3800-3816`). The clap conflicts are in plan
edit A1. The spec lists a carry-over's refused shape and field flags at
L20593-20600. Re-mint lines join non-sealed kits' notes
(`kits.rs:4001`). The note texts above were not compiled.

**Confidence:** high on the defect. Medium on the exact item wordings,
which are new printed texts covered by FOLLOWUPS
`mr-fold-j1-wordings-fable-review`.

### Q5

**Decision:** **B, but refused with exit 1** (`Failure::fail`, as today's
"`--keys @9`: the template has no placeholder `@9`" is), not usage.

**Why.** A key at a parent seat no shape uses changes nothing. The likely
cause is a mis-typed `--shapes` block (meaning `@1,@3`, typing `@0,@3`).
A refusal catches that typo; silent acceptance hides it. B is one check
and needs no "check but write nothing" rules for fingerprints, the hot
seat or Pubkeys entries. Exit 1 matches the nearest existing refusal and
keeps `m12_fold_usage_error_closed_list` unchanged. No printed J1 command
gives an addendum a key at an unused seat: AT5 and the no-key texts list
used seats only, and the procedure page gives no keys.

**Exact text.**

(a) §3.2, under `<!-- J1-PLAN-OPEN Q5 -->`:

```text
<!-- J1-PLAN-OPEN Q5 ANSWERED: B (exit 1) -->
```

(b) Step 4 **A-4 item 2**: replace "A parent seat in no block ("an unused
parent seat") takes no key: STOP **Q5** decides a key given there; nothing
requires one." with:

```text
A parent seat in no block ("an unused parent seat") takes no key, and a key given there is refused (J1 plan Q5): before `seat_keys` (:1171) is called on an addendum run, for each typed `j` in `keys.bindings` in ascending order with `j < u32::from(chain.m)`, `chain.kept_letters[j]` `Some` and `!chain.used.contains(&(j as u8))`: `Failure::fail(chain_text::addendum_key_unused(j as u8))`, exit 1 (a `j ≥ m` falls to today's `nb.stored` refusal). Row `fj1_add_chain_checks_on_new_card`'s Q5 leg.
```

(c) chain_text append:

```rust
/// A `--keys` value at an addendum's unused parent seat (J1 plan Q5).
pub fn addendum_key_unused(i: u8) -> String {
    format!(
        "`--keys @{i}`: seat @{i} is in no shape of this addendum, so it takes no key there: drop `@{i}=` from `--keys`, or use seat @{i} in a shape of the `--shapes` file"
    )
}
```

(d) TRACE `fj1_add_chain_checks_on_new_card` (L6305), append to its rule
cell:

```text
; (J1 plan Q5) A's command with `@1=C1r0` added to `--keys` (seat @1 is in no shape of A): exit 1, stderr exactly "mr: `--keys @1`: seat @1 is in no shape of this addendum, so it takes no key there: drop `@1=` from `--keys`, or use seat @1 in a shape of the `--shapes` file"; run as it says (A's command as written): exit 0
```

and its step 4 table cell (plan L3598) appends "; Q5 leg: `a_args(&n,
&[])` with `key('C', 1, 0)` inserted after `key('G', 3, 0)`".

**Machine checks run:** `seat_keys` binds every `@j` through
`nb.stored(..)`, and an unknown `@j` is `Failure::fail` (exit 1,
`create.rs:543-551`). The hot seat's optional key is the only precedent
for accepting an unneeded key (`create.rs:1260-1264`). No J1 printed text
gives an addendum a key at an unused seat (AT5 per used seat, plan A-7;
the no-key texts over `used − keyed`, plan A-4 item 4).

**Confidence:** high.

### Q6

**Decision:** **B**, generalised: wherever step H passes AT16's list form
and the list is empty, it passes AT17's first sentence (`HotParent`) in
its place, with <list> every letter A to P.

**Why.** The H-K half of AT80's seatless form stays true and runnable. The
second line then says why no new parent can be made, as *When no letter
is fresh* does. C would drop a valid remedy. A prints an empty list.

The list can also be empty when the run's own `--seeds`/`--word1` take the
last fresh letters (AT16 leaves them out). In that case "used <list>"
names all 16 letters, which is true of the successor this run would make.
The same substitution covers `at15_hot_parent`'s trailing list.

**Exact text.**

(a) §3.2, under `<!-- J1-PLAN-OPEN Q6 -->`:

```text
<!-- J1-PLAN-OPEN Q6 ANSWERED: B -->
```

(b) Step 6 (H), in `SuccessorHotIn`'s doc for `free_list` (plan L3876),
replace "/// AT16's list form for this run (step A's function, filled)."
with:

```text
/// AT16's list form for this run (step A's function, filled), or, when
/// that list is empty (every letter A … P named by a card given or given
/// by this run's `--seeds` or `--word1`), AT17's first sentence in its
/// place: `chain_text::at17_first(NoLetterFor::HotParent,
/// &(0..16).collect::<Vec<u8>>())` (J1 plan Q6). `chainrun` computes it.
```

and in H4 item 5's third bullet replace "see Q6 for an empty free list;"
with "an empty free list prints AT17's first sentence on that line (Q6, by
`free_list`);".

**Machine checks run:** `at80_seatless` takes the second line as a
`&str` (`free_list`, plan L12765-12773). `at17_first(NoLetterFor::
HotParent, used)` exists (plan L12306-12325). So B changes only the
caller's argument. No row reaches it (a chain using all 16 letters).

**Confidence:** high.

### Q7

**Decision:** **C.**

**Why.** It is the only option that never keeps or re-derives a child of
a seed this run seed-replaces anywhere: AT83's stated reason ("a
successor never keeps it"). A keeps a child of a seed replaced at a
higher seat. B keeps it unless every seat is replaced. C's cost is a new
parent the owner may not have meant, but `create` names it and the owner
can rerun. A privacy replacement (same letter) is not a seed replacement
and does not count.

**Exact text.**

(a) §3.2, under `<!-- J1-PLAN-OPEN Q7 -->`:

```text
<!-- J1-PLAN-OPEN Q7 ANSWERED: C -->
```

(b) Step 6, `SuccessorHotIn` (plan L3851-3856), replace the two field docs

```text
    /// `@<p>`: the seat `<P>` fills on the predecessor (see Q7 when it
    /// fills two), `None` when it fills none.
    pub p_seat: Option<u8>,
    /// `<P'>`: `@<p>`'s new letter when `@<p>` is in `--replace` with a
    /// letter other than `<P>` (a seed replacement); `None` otherwise.
    pub p_new: Option<u8>,
```

with

```text
    /// `@<p>` (J1 plan Q7): with `S_P` the predecessor's seats whose letter
    /// is `<P>` (the hot seat excluded), ascending, and `R_P` those of them
    /// in `--replace` whose letter on the successor is not `<P>` (seed
    /// replacements): the lowest seat of `R_P` when it is non-empty, else
    /// the lowest of `S_P`; `None` when `S_P` is empty (the parent fills no
    /// seat).
    pub p_seat: Option<u8>,
    /// `<P'>`: the successor's letter at `p_seat` when `R_P` is non-empty
    /// (the parent replaced: any seat `<P>` fills seed-replaced, J1 plan
    /// Q7); `None` otherwise.
    pub p_new: Option<u8>,
```

**Machine checks run:** `p_seat`/`p_new` are read only in H4 items 2-5
and 9 and in H6 (grep of the plan: L3853-3957, L4003-4007). Each reads
them as single values, so C needs no other change.

**Confidence:** high.

### Q8

**Decision:** **A** (refused, as the spec's literal text: "§5c's
`--hot-on` checks", the confirmation included). The question's premise is
corrected, and the row leg is added under A. The unrunnable remedy goes
to FOLLOWUPS as a deferred minor.

**Why.**
- The premise is wrong. `history::confirm` confirms a hot card through
  its hot seat's declared fingerprint against the derived child
  (`history.rs:461-489`). Every card `create` makes declares every seat's
  fingerprint, the hot seat's included (`create.rs:2896-2907`). So HS
  confirms. Measured: `Confirmed`. HS's room successor keeping its child
  exits 0 under A, so the author's row, which assumes B, holds under A.
- Only a predecessor without the Fingerprints TLV (and no Pubkeys key at
  the hot seat) is `Unconfirmed`.
- B would let a wrong seed of letter `<P>` (another set's seed B, a
  plausible mix-up) through 15 times in 16 (the child-letter check is the
  only one left). The successor's hot seat would then silently get a
  wrong child: a wrong result.
- A refuses. Its hint "pass its `--sibling-keys`" does not bind for the
  `--supersedes` card, but that path needs a `--no-fingerprints` card
  with a hot seat. That is two unusual choices, and it fails closed, so
  the hint is a Minor by the likelihood test.

**Exact text.**

(a) §3.2, replace the Q8 paragraph (plan L445-458, from "**Q8.
Confirming the kept child's card**" through "Under (A) the same run exits
1 with that text.") with:

```text
**Q8. Confirming the kept child's card** (`SameChild`, H2). The kept child runs today's `--hot-on` checks, which confirm the named card's hot child through a seat of `<P>`'s letter whose key or declared fingerprint is the seed's, or through the hot seat's own declared fingerprint or key against the derived child (`history::confirm`, `history.rs:447-494`). Every card `create` makes declares the hot seat's fingerprint, so HS confirms (measured: `confirm(E, HS) = Confirmed`). Only a predecessor without the Fingerprints TLV and without a Pubkeys key at the hot seat is `Unconfirmed` (measured: HS made with `--no-fingerprints`), and is refused with "cannot confirm the hot child of set …" (`Error::HotOnCannotConfirm`), whose `--sibling-keys` hint does not bind for the `--supersedes` card (FOLLOWUPS `mr-fold-j1-kept-child-unconfirmed-hint`, deferred minor). (A) as the spec reads (refused); (B) the `--supersedes` card counts as confirmed for its own entry (a wrong seed of letter `<P>` would then pass 15 times in 16). The kept child of HS confirms under either, row `fj1_hot_at81_then_room_keeps_child`'s Q8 leg.
```

and under `<!-- J1-PLAN-OPEN Q8 -->`:

```text
<!-- J1-PLAN-OPEN Q8 ANSWERED: A -->
```

(b) Step 6 **H2** (plan L3815): replace "See Q8 for the one confirmation
case no fixture reaches." with "A predecessor without the Fingerprints
TLV and without a Pubkeys key at the hot seat is refused here with
today's `HotOnCannotConfirm` (Q8 = A); no fixture has one."

(c) TRACE `fj1_hot_at81_then_room_keeps_child` (L6346), append to its
rule cell:

```text
; (J1 plan Q8) HS's room successor, `--supersedes HS --no-other-addenda --room 16 --shapes HN.shapes --keys @0=B0r1 @1=D1r1 --hot-child E:24 --seeds "<E words>"` (roles `alice=creator:B,D,E`, `bob=heir:D`): exit 0, "seat @2 (hot): child 24/0 of E (letter Y0) kept, round 1: a new key from the same child", entry E/24/0 (the kept card confirmed by HS's Fingerprints entry at its hot seat)
```

and its step 6 table cell (plan L4082) appends "; Q8 leg: `<HS base>` as
the HN one, roles `alice=creator:B,D,E`, `bob=heir:D`, `--seeds
words('E', NO_SEAT)`; Y0 = `hot_children().2`; the entry from
`card().header.bundle`".

(d) `design/FOLLOWUPS.md`, a new entry:

```text
### `mr-fold-j1-kept-child-unconfirmed-hint` — a room successor keeping the hot child of a card without the Fingerprints TLV gets an unrunnable `--sibling-keys` hint

- **Surfaced:** 2026-10-14, the J1 build plan's architect answers (`design/agent-reports/plan-fold-j1-architect-opus.md`, Q8).
- **Where:** `crates/mr-codec/src/history.rs` `hot_on_plan` (`Error::HotOnCannotConfirm`, "cannot confirm the hot child of set {id}: pass its `--sibling-keys`"); spec §5d *A room successor that keeps the hot seat*.
- **What:** on a predecessor without the Fingerprints TLV and without a Pubkeys key at the hot seat, the kept child's confirmation is `Unconfirmed` and refused (J1 plan Q8 = A). Its hint names `--sibling-keys`, which binds only to a `--sibling`, and a `--sibling` equal to the `--supersedes` card is dropped (*The sibling check*). Fails closed; reaching it needs a `--no-fingerprints` card with a hot seat. A later fold may give this case its own text ending "add `--replace @<h>` for a new child".
- **Owning phase:** none (ownerless residue).
- **Status:** `deferred-minor`
- **Tier:** `v0.1-polish`
```

(If FOLLOWUPS uses another tier name for deferred minors, use that one.)

**Machine checks run:** the probe measured `confirm(E, HS) = Confirmed`,
and `Unconfirmed` with `--no-fingerprints`. Every seat's fingerprint is
required at create (`create.rs:2896-2907`, "a seat has no fingerprint").
The hot-seat branch refuses `Unconfirmed` regardless of `owner_own`
(`history.rs:1335-1348`).

**Confidence:** high on the premise and on A. Medium that the leg's AT77
text renders "letter Y0" exactly as the HN row's "letter X0" does: it
follows the same form.

### Q9

**Decision:** **A.**

**Why.** O-2's pattern ties each plate by its seat's printed value, which
is what the kits give a holder, and keeps what (ii)/(iii) test. A seat's
value is the same in every kit that prints it (`kits.rs:3243-3249`: one
value per seat over every seat's key). A kit prints values only for seats
it holds no seed for, so S's @0 value is in Carol's S notes and the @1
and @2 values in Alice's.

**Exact text.**

(a) §3.2, under `<!-- J1-PLAN-OPEN Q9 -->`:

```text
<!-- J1-PLAN-OPEN Q9 ANSWERED: A -->
```

(b) TRACE `fj1_read_retired_handout_refused_then_runs` (L6235), replace

```text
`mr address S --network testnet --card N --kits-updated <dS> --epoch 0 --slot 0 --index 0 --keys B-plate C-plate H-plate` + tip: exit 0
```

with

```text
`mr address S --network testnet --card N --kits-updated <dS> --epoch 0 --slot 0 --index 0 --keys B-plate C-plate H-plate --seat-check <idS>:@0=sc:<s0> --seat-check <idS>:@1=sc:<s1> --seat-check <idS>:@2=sc:<s2>` + tip, <s0>, <s1>, <s2> S's seat-check values as its kit notes print them (J1 plan Q9: a plate nothing ties is refused in a hand-out, §5c): exit 0
```

(c) TRACE `fj1_verify_seat_check_in_chain_run` (L6362), replace

```text
the same three from `mr address S --card N … --kits-updated <dS>` and `mr member S --card N … --for-spend`: the same outcomes
```

with

```text
the same three from `mr address S --card N … --kits-updated <dS>`, each also given Alice's S values for the seats it leaves untied (J1 plan Q9): `--seat-check <idS>:@2=sc:<s2>` in (i), `--seat-check <idS>:@1=sc:<s1> --seat-check <idS>:@2=sc:<s2>` in (ii) and (iii), and from `mr member S --card N … --for-spend` as written: the same outcomes
```

(d) Step 7's row table (plan L4553), replace the cell "**STOP Q9** (its
second run, as written, is refused for an untied seat); with option A:
S's three kit-sheet values added" with "Q9 = A: <s0> = the value naming
`@0` in `kit_values(&S.create, "carol")`; <s1>, <s2> = those naming `@1`,
`@2` in `kit_values(&S.create, "alice")` (STOP if any is missing)". Step
8's cell (plan L5366) "its address legs: **STOP Q9**" becomes "its
address legs: Q9 = A, <s1>, <s2> from `kit_values(&S.create, "alice")`".

**Machine checks run:** `seat_check_values` gives one value per
untied-possible seat the role holds no seed for, the same value in every
kit (`kits.rs:3243-3265`). Alice is `creator:B` (seed of @0) and Carol is
`cosigner:H` (seed of @2) on S (fixture `s_args`, plan L11416). The
address runs were not executed (S is not built).

**Confidence:** high on the decision. Medium that (ii)/(iii) need exactly
@1 and @2 (as the author measured on the section build).

### Q10

**Decision:** **A.**

**Why.** The row's chain values are right. Only the epoch-1 address leg
is unrunnable: measured, `--epoch 1` refuses on an epoch-less card.
`chain_layout()` holds (S_total, σ), so (1, 0)'s chain is computed from
it, as the identity row already does (plan L10003-10010). Option B
rewrites every fixture.

There is also a plan defect in the same cell: step 8's row cell (plan
L5371) still reads the (1, 0) chain from
`evaluator().member(1, 0)?.chain`, which refuses.

**Exact text.**

(a) §3.2, under `<!-- J1-PLAN-OPEN Q10 -->`:

```text
<!-- J1-PLAN-OPEN Q10 ANSWERED: A -->
```

(b) TRACE `fj1_add_member_chain_formula` (L6218), replace the rule cell

```text
A's shape 0: member (0, 0) at chain 4, (1, 0) at chain 40 (S_total 18, σ 2); N's shape 1 (1, 0) at chain 38, unchanged by A; the receive address 0 of each, derived with miniscript from the template at `/<c;c+1>/*`, equals `mr address`'s
```

with

```text
A's shape 0: member (0, 0) at chain 4, and (1, 0) at chain 40 on its chain layout (S_total 18, σ 2: 2·(18·1 + 2)); N's shape 1 (1, 0) at chain 38 on its layout, unchanged by A; the receive address 0 of member (0, 0) of A's shape 0 and of N's shape 1, derived with miniscript from the template at `/<c;c+1>/*`, equals `mr address`'s (J1 plan Q10: A and N have no epoch axis, so epoch 1 is no member and `mr address --epoch 1` refuses)
```

(c) Step 8's cell (plan L5371), replace "the (1, 0) chain indexes from
`card.shape(k)?.evaluator().member(1, 0)?.chain` (N's shapes have no
epoch axis, so `mr address --epoch 1` refuses; the row's chain values are
the evaluator's)" with "the (1, 0) chain indexes as `2 * (s_total * 1 +
base)` from `card.shape(k)?.evaluator().chain_layout()` (A's shape 0:
(18, 2) → 40; N's shape 1: (18, 1) → 38), and (0, 0)'s from
`evaluator().member(0, 0)?.chain` (4 and 2); no member at epoch 1 (A and
N have no epoch axis)".

**Machine checks run:** `mr address <N> --epoch 1` exits 1 with "epoch 1
does not exist: this card has no epoch axis, so only epoch 0 exists (spec
§5)" (probe). `Evaluator::chain_layout` exists (`eval.rs:782`) and the
plan's identity row uses it that way.

**Confidence:** high (N's shape 1's base σ = 1 rests on S_0 = 1, the
plan's own 38 = 2·(18 + 1)).

### Q11

**Decision:** **A** (as built in `wide_check_cases`): card seats = the
live base card's m + Σ n_new of its live addenda.

**Why.**
- On every chain `mr` makes, this equals the highest seat + 1 ≤ 32. So
  check 2 never fires on an honest chain, and it fires on a hand-built
  chain that the TRACE row reaches.
- Under B (max m) the check is dead code and the row is unbuildable.
- On overlapping addenda past 32 the text counts seats twice and fires
  before check 3. That is reachable only from hand-built cards, and it
  still refuses (fail-closed): a Minor at most.

**Exact text:** §3.2, under `<!-- J1-PLAN-OPEN Q11 -->`:

```text
<!-- J1-PLAN-OPEN Q11 ANSWERED: A -->
```

**Machine checks run:** the plan's code computes `m(&cards[b]) + Σ
n_new(&cards[a])` (plan L2846-2849). §5d's new seats always start at
highest + 1, and m ≤ 32 (spec L20380-20389).

**Confidence:** high.

### Q12

**Decision:** **as stated.** The row pins the purpose-number form through
`chain_text::repeats`, and the check stays in the code.

**Why.** Version 0 decodes only purpose number 270028, so the case cannot
be built from cards. Pinning the text form keeps "run what you print"
true for the day a later version decodes another number.

**Exact text:** §3.2, under `<!-- J1-PLAN-OPEN Q12 -->`:

```text
<!-- J1-PLAN-OPEN Q12 ANSWERED: as stated -->
```

**Machine checks run:** none beyond the plan's own (`fj1_chain_wide_checks_texts`, plan L2159).

**Confidence:** high.

### Q13

**Decision:** **A** (quoted).

**Why.** Spec §7 *Input and output* (L26104-26112) is explicit: "A printed
`--seeds` placeholder is also double-quoted … this spec's command texts
that show a bare `--seeds` placeholder for seed words are printed so".
So "exactly as §5d gives them" already reads through that rule. The kit
note's AT53 (K-D1) and the page then print one form, and
`jf3_mk_printed_seed_placeholders_are_quoted` would refuse the bare one
in `create`'s output.

**Exact text.**

(a) §3.2, under `<!-- J1-PLAN-OPEN Q13 -->`:

```text
<!-- J1-PLAN-OPEN Q13 ANSWERED: A -->
```

(b) TRACE `fj1_proc_page_cosigner` (L6368), replace "then the page's
three paragraphs exactly as §5d gives them" with:

```text
then the page's three paragraphs exactly as §5d gives them, with `--seeds THEIR_SEEDS` printed `--seeds "THEIR_SEEDS"` (§7 *Input and output*: a printed `--seeds` placeholder is double-quoted; J1 plan Q13)
```

**Machine checks run:** grep of the spec rule at L26104-26112. P10's and
`spec_page`'s `.replace("--seeds THEIR_SEEDS", '--seeds "THEIR_SEEDS"')`
are already written (plan L6623).

**Confidence:** high.

### Q14

**Decision:** **A, plus the same fix in AT84.**
- AT85's two forms end with H-K's sibling sentence.
- AT84's first remedy, which also sends the holder to an H-K new child,
  gains the same sentence.
- Spec text change (in this plan's PR), chain_text, and TRACE (three AT85
  rows plus the AT84 row).

**Why.**
- Following AT85 literally gives an H-K run. `create`'s child search
  reads only the cards given, so another set holding a child of `<P>`,
  left out, can get its index reused: the same hot key in two sets,
  silently. That is the Important.
- AT84's "add `--replace @<h>` for a new child (always, when the hot
  device was lost or stolen)" leads to the same H-K run with the same
  hole. Fixing one and not the other leaves the defect class open.
- The words are H-K's own source-line sentence (spec L21524-21526), which
  AT80 already prints, so no new wording is approved here.

**Exact text.**

(a) §3.4, under `<!-- J1-PLAN-OPEN Q14 -->`:

```text
<!-- J1-PLAN-OPEN Q14 ANSWERED: A, with AT84 -->
```

and in §3.3's table row for r2 M-7, replace "step 6 implements AT85 as
written" with "AT85 and AT84 take H-K's sibling sentence (Q14 = A; spec
commit of this PR)".

(b) `design/SPEC_refugium_mr1.md`, AT85 (L20907-20912), replace

```text
  the same child, and a retired child goes on no card: add `--replace
  @<h>` for a new child". Otherwise: "seat @<h>'s hot child
  <P>/<len>/<j> is at or below child <P>/<len'>/<i>, retired by <input>:
  if this hot device was ever lost or stolen, this is the thief's key,
  and a room successor keeps the same child: add `--replace @<h>` for a
  new child". <input> is
```

with

```text
  the same child, and a retired child goes on no card: add `--replace
  @<h>` for a new child, and give every card of another set that holds a
  child of <P> as `--sibling`: the new child must sit above that set's
  children too". Otherwise: "seat @<h>'s hot child <P>/<len>/<j> is at
  or below child <P>/<len'>/<i>, retired by <input>: if this hot device
  was ever lost or stolen, this is the thief's key, and a room successor
  keeps the same child: add `--replace @<h>` for a new child, and give
  every card of another set that holds a child of <P> as `--sibling`:
  the new child must sit above that set's children too" (J1 plan Q14,
  review r2 M-7: H-K's sentence, as AT80's source line ends). <input> is
```

(c) Spec AT84 (L20899-20902), replace

```text
  child and its key, as it keeps every seat not in `--replace`: add
  `--replace @<h>` for a new child (always, when the hot device was lost
  or stolen); or drop `--hot-child`; or `--room` for a room successor,
  which derives the same child at a new round" (review r6 M-4).
```

with

```text
  child and its key, as it keeps every seat not in `--replace`: add
  `--replace @<h>` for a new child (always, when the hot device was lost
  or stolen), giving every card of another set that holds a child of <P>
  as `--sibling`: the new child must sit above that set's children too;
  or drop `--hot-child`; or `--room` for a room successor, which derives
  the same child at a new round" (review r6 M-4; J1 plan Q14).
```

(d) chain_text (edit R42), replace `at84`, `at85_own`, `at85_below` with:

```rust
/// H-K's last sentence, which AT84's and AT85's new-child remedies carry
/// (J1 plan Q14; spec §5d *Source lines*, H-K): `p` the hot parent's letter.
pub fn hk_sibling_sentence(p: &str) -> String {
    format!(
        "give every card of another set that holds a child of {p} as `--sibling`: the new child must sit above that set's children too"
    )
}

/// AT84 (spec §5d AT84, J1 plan Q14): a carry-over successor keeping
/// `@<h>`, given `--hot-child`; `p` the hot entry's parent letter.
pub fn at84(h: u8, p: &str) -> String {
    format!(
        "`--hot-child`: this successor keeps seat @{h}'s hot child and its key, as it keeps every seat not in `--replace`: add `--replace @{h}` for a new child (always, when the hot device was lost or stolen), giving every card of another set that holds a child of {p} as `--sibling`: the new child must sit above that set's children too; or drop `--hot-child`; or `--room` for a room successor, which derives the same child at a new round"
    )
}

/// AT85, the predecessor's own child retired (spec §5d AT85, J1 plan
/// Q14): `child` is "<P>/<len>/<j>".
pub fn at85_own(h: u8, child: &str, input: &At85Input) -> String {
    let p = child.split('/').next().unwrap_or(child);
    format!(
        "seat @{h}'s hot child {child} is retired by {}: a room successor keeps the same child, and a retired child goes on no card: add `--replace @{h}` for a new child, and {}",
        input.text(),
        hk_sibling_sentence(p)
    )
}

/// AT85, another retired child at or above `<j>` (spec §5d AT85, J1 plan
/// Q14): `child` "<P>/<len>/<j>", `retired` "<P>/<len'>/<i>".
pub fn at85_below(h: u8, child: &str, retired: &str, input: &At85Input) -> String {
    let p = child.split('/').next().unwrap_or(child);
    format!(
        "seat @{h}'s hot child {child} is at or below child {retired}, retired by {}: if this hot device was ever lost or stolen, this is the thief's key, and a room successor keeps the same child: add `--replace @{h}` for a new child, and {}",
        input.text(),
        hk_sibling_sentence(p)
    )
}
```

The caller in step 6 H4 item 1 becomes `at84(h, &P.to_string())` (`P =
letter_char(i.entry.parent)`).

(e) TRACE: in rows `fj1_hot_at85_then_runs` (L6350),
`fj1_hot_at85_child_below_a_retired_child` (L6351) and
`fj1_hot_at85_compromised_forms` (L6352), replace every

```text
add `--replace @2` for a new child"
```

(4 occurrences in all, each followed by a closing double quote) with

```text
add `--replace @2` for a new child, and give every card of another set that holds a child of B as `--sibling`: the new child must sit above that set's children too"
```

and in `fj1_hot_at84_then_each_remedy` (L6349) replace

```text
add `--replace @2` for a new child (always, when the hot device was lost or stolen); or drop
```

with

```text
add `--replace @2` for a new child (always, when the hot device was lost or stolen), giving every card of another set that holds a child of B as `--sibling`: the new child must sit above that set's children too; or drop
```

(the quote cells are unchanged; trace-quote-check stays at 0 new).

(f) FOLLOWUPS `mr-fold-j1-spec-r1-deferred-minors` (or the entry holding
r2 M-7): mark r2 M-7 "re-graded Important by the J1 plan; fixed by J1
plan Q14 (AT85 and AT84 take H-K's sibling sentence)".

**Machine checks run:**
- Both spec old texts matched exactly once on a scratch copy, and
  `trace-quote-check.py` after the edit gives `0 new, 199 allowlisted; 0
  stale; 0 unparsed`, exit 0.
- `grep -o 'for a new child"' TRACE` gives 4, all in rows 6350-6352.
- `grep -c 'when the hot device was lost or stolen); or drop' TRACE`
  gives 1.
- H-K's sentence is verbatim spec L21524-21526 and plan L12716.
- The new Rust was not compiled. It is format-only, with the same
  `format!` shape as the plan's.

**Confidence:** high on A. Medium-high that the owner accepts AT84 riding
along: it is the same defect, and it can be dropped from the answer
cleanly (leave (c), the AT84 half of (d) and the AT84 half of (e) out).

---

## Summary

| Q | decision | confidence |
|---|---|---|
| Q1 | recommend A (owner's call); B viable with given text; C not recommended | high (safety) / med (owner preference) |
| Q2 | A | high |
| Q3 | A amended: fixture NT (NH taken); A's block on NT gets an epoch axis; clean `create` refusal for an epoch-less addendum of a horizon card; owner must-decide filed | high (defect) / med (wording) |
| Q4 | A extended: later-card re-mint note by digest, without kind-refused inputs, `--room` always kept, unused parent seats skipped | high (defect) / med (wording) |
| Q5 | B, exit 1 (not usage) | high |
| Q6 | B (AT17's first sentence for any empty free list) | high |
| Q7 | C | high |
| Q8 | A (premise corrected: HS confirms by its hot seat's fingerprint; leg added; hint filed deferred-minor) | high |
| Q9 | A | high / med (exact legs) |
| Q10 | A (also fixes step 8's `member(1, 0)` cell) | high |
| Q11 | A | high |
| Q12 | as stated | high |
| Q13 | A | high |
| Q14 | A, with AT84's same remedy fixed | high |

**Criticals tripped over outside Q1-Q14:** none.
