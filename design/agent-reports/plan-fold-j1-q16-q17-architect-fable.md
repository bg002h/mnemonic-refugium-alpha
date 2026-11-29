# J1 build plan: Q16 and Q17 (architect report, Fable)

Worktree `/scratch/code/shibboleth/mr-plan-fold-j1`, branch `plan/fold-j1`,
head `eb0092dc` (`mr 0.1.0-dev (eb0092dc)` built here, `target/` in the
worktree). Scope: plan §3.6 Q16 and Q17 only. Settled rulings taken as
given: the horizon is set-wide; an addendum copies its parent's and is
exempt from the no-epoch-axis refusal; first cards keep it; one set-wide
e_hi; Q8 = refuse when the hot seat cannot be confirmed; every printed
remedy runs as printed. The spec is frozen; everything below is plan,
TRACE, fixture and FOLLOWUPS text.

## Measured here (not inferred)

1. **Both confirmation arms fail together on a predecessor with neither a
   fingerprint nor a key at its hot seat.** Scratch codec test (appended to
   `m10b_hoton.rs`, run with nextest, file restored): `card("S", &p, W24, 1,
   Fp::None)` with `owner_own = true`, `--hot-on S`:
   - record form (`history::plan_record`, record = child A/24/1's key at the
     hot path): `cannot confirm the hot child of set S: pass its
     --sibling-keys and the child's --hot-key at its hot seat's path`
     (`history.rs:1356-1358`, the `Parent::Record` / `card_holds` `None`
     arm);
   - seed form (`plan_hot_child`): `cannot confirm the hot child of set S:
     pass its --sibling-keys` (`Error::HotOnCannotConfirm`, the arm H2b
     replaces);
   - the same card with a Pubkeys xpub at the hot seat: the record form
     returns `Ok("A/24/1")` (confirmed by key).
   So "give seed <P> in place of the record" is **not** a way to keep the
   child on such a card; both routes end in a refusal, and the only
   remedies that run are the new-child routes.
2. **`card_holds` reads the hot seat only** (`hotrecord.rs:545-563`:
   Fingerprints entry, else the identified key at that path). A card
   without the Fingerprints TLV and without Pubkeys gives `None`.
3. **The record route requires a record at the predecessor's hot-seat
   path.** `hotrun::plan_from_record` (`hotrun.rs:745-760`) adds, for each
   `--hot-on` card whose hot seat carries no fingerprint, that card's
   hot-seat path to the required `--hot-key` paths (`PathNeed::HotOn`), and
   `hotrecord::check_paths` (`:272-287`) refuses without it: "`--hot-key`
   has no record at <path>, set <id>'s hot seat path: that card carries no
   fingerprint there, so its hot child is confirmed by its key: give the
   hot child's record at <path>". On HSP that is `m/270028'/1'/2'`, a
   sixth record beside the H-R source line's five.
4. **Fixtures.** Scratch CLI test (appended to `jf8_runprint.rs`, run,
   restored), cards built exactly as the plan's `fj1_common` writes them:
   HN exit 0 (2 strings); **HNP** (HN's command + `--no-fingerprints
   --accept-typed-letter @0 --accept-typed-letter @1`) exit 0 (1 string);
   HSP exit 0 (1 string); B's master fingerprint `8d8cd58a` (as the plan
   writes it), E's `7ac640da`.
5. `create`'s horizon block: `create.rs:2248-2268` (`any_axis` over shape 0
   and the later shapes as `run_numbered` builds them; `horizon_years =
   horizon.map_or(DEFAULT_HORIZON_YEARS /* 10, guard.rs:77 */, …)`), used
   at `:2299, :2383, :2399` (guardrails), `:3606-3613` and `:3652-3660`
   (the "horizon: {y} years: …" lines), `:3635, :3640, :3676, :4016,
   :4027` (scan lines, classic warning, signer prints), `:2929` (the
   header). Self-decode `card::check_header_flags(&h)?` at `:3173`;
   `Error::HorizonNoEpochAxis` text `error.rs:3593`. `--shapes` is
   `Option<PathBuf>` (`create.rs:76`). `mr create --help` lists
   `--horizon <years>`, `--hot-record`, `--hot-key`,
   `--hot-parent-passphrase`, `--hot-parent-fp`, `--hot-on`; `--supersedes`,
   `--replace`, `--addendum-to` are not built, so no J1 printed command can
   be run against today's binary (clap conflicts for them are step S's,
   checked there).
6. The two text functions below compiled and printed as shown
   (`rustc --edition 2021`, `#![deny(warnings)]`, scratchpad).

---

## Q16. The horizon of a successor

**Decision: A1 and B1** (the plan's recommendation), with one OWNER CHOICE
flagged on (b).

**Why.** (1) Spec §3: the horizon is "the card's horizon field when
present"; S-2 item 4 already writes the predecessor's into a successor's
header, so a successor whose guardrails, scan lines and sweeps run at 10
years while its card says 20 prints lines that contradict its own card
(A2 would leave an owner funding a 25-year sleep with guardrails that test
10). A1 is one `match` arm and a `horizon_years` that follows, as A-4 item
10 already does for an addendum. (2) The §3 refusal exists because a
horizon with no e_hi moves nothing; a room successor is a full move into a
**new set** whose only shapes are `<file>`'s, so unlike an addendum nothing
in its set supplies an axis: the exemption's reason does not hold, and the
owner's rulings kept the refusal for base cards. B1 moves today's
after-encoding decode failure (exit 1, no remedy) to a refusal before
encoding whose remedy is an edit the owner can make, and whose result is a
run the plan already has (R38's first run). (3) A carry-over never reaches
(b): it copies the predecessor's shapes verbatim (D-AS8), and a base card
with a horizon has an axis (the first-card rule, or B1 itself), so
`any_axis` is true; no code for it, the self-decode stays as the backstop.

**OWNER CHOICE (b): B1 vs B2.** B1 means an owner moving a horizon'd set
to shapes with no epoch axis **cannot** make that room successor until one
block of `<file>` gets an epoch axis (three lines; a delta no slot uses is
valid, §3 "the owner's opt-in to epochs", and NT is exactly that); there is
no flag to drop a horizon (`--horizon` takes 11 … 31 only, spec frozen).
B2 would write the card without a horizon and say so in a note; the loss
is silent later: an addendum of that successor with an axis would scan 10
years where the old set scanned 20, recoverable only by another room
successor with `--horizon`. I recommend B1: fails closed, the remedy runs,
the invariant "a base card's horizon has an e_hi" holds for every card
kind. If Brian prefers B2, the only change is the arm below printing
`r.note(..)` and yielding `None` instead of refusing; everything else
stands.

### Exact text

**(1) Plan §3.6, under `<!-- J1-PLAN-OPEN Q16 -->`** (the fold writes the
marker as for Q1-Q15):

```
<!-- J1-PLAN-OPEN Q16 ANSWERED: A1 and B1 (owner, 2026-10-15) -->
```

and, after the question's paragraph:

```
**Answer (owner, 2026-10-15): A1 and B1.** A successor's `horizon` in
`run_numbered` is its header's: a room successor's `--horizon` when given
(today's four arms, `any_axis` over `<file>`'s shapes), else the
predecessor's (`cards[0].card.header.horizon`), for a carry-over and a room
successor alike; `horizon_years` follows, so every guardrail, scan line,
sweep and "horizon: {y} years" line of the run reads the carried value, as
A-4 item 10 does for an addendum. A room successor without `--horizon`
whose predecessor has a horizon and whose `<file>` has no block with an
epoch axis is refused before encoding with
`chain_text::room_horizon_no_axis` (edit R41; A-4 item 10's successor
arm); its remedy, an epoch axis on one block of `<file>`, is R38's first
run. A carry-over never reaches that arm (its shapes are the predecessor's,
D-AS8, and a base card with a horizon has an axis), so the self-decode at
`create.rs:3173` stays its only backstop. Row `fj1_succ_room_takes_fields`
(edit R38) runs all four legs. No spec change: §3 and §5d L20556-20558,
L20564-20567 read this way already; FOLLOWUPS `mr-fold-j1-plan-decided-gaps`
records it.
```

**(2) Plan step A, A-4 item 10** (`design/PLAN_build_fold-j1.md` ~L3304):
replace the sentence "A first card's, a successor's and `upgrade`'s runs
keep today's block." with "A first card's and `upgrade`'s runs keep today's
block; a successor's is below (Q16)." and replace the Rust snippet with:

```rust
    let horizon = match &chain {
        // An addendum's horizon is its set's, a copy of its parent's,
        // whether or not its shapes have an epoch axis (spec §3 *Horizon*,
        // §5d; owner ruling 2026-10-15, J1 plan Q3).
        Some(ch) if ch.kind == chainrun::Kind::Addendum => ch.cards[0].card.header.horizon,
        // A successor's horizon is its header's: the predecessor's, which a
        // room successor's `--horizon` replaces (spec §5d L20556-20558,
        // L20564-20567; J1 plan Q16 = A1). A room successor carrying one
        // onto shapes with no epoch axis is refused here, before encoding
        // (Q16 = B1); a carry-over's shapes are the predecessor's, so its
        // axis comes with its horizon.
        Some(ch) if a.horizon.is_none() => match ch.cards[0].card.header.horizon {
            Some(y) if !any_axis && ch.kind == chainrun::Kind::Room => {
                return Err(Failure::fail(chain_text::room_horizon_no_axis(
                    &ch.cards[0].card.digest().to_hex(),
                    y,
                    &a.shapes
                        .as_ref()
                        .expect("a room successor has --shapes (step 7d)")
                        .display()
                        .to_string(),
                )));
            }
            h => h,
        },
        _ => match a.horizon {
            // today's four arms, unchanged: a room successor's `--horizon`
            // runs them over its own shapes
        },
    };
```

and append to item 10: "On a successor `horizon_years` follows from
`horizon` as today, so the carried horizon drives the guardrails and the
printed lines (A1); the header (S-3 item 4) writes the same value. Row
`fj1_succ_room_takes_fields`."

**(3) Plan step S, S-3 item 4**: replace "`horizon` = `cards[0]`'s, a room
successor's `--horizon` replacing it (carry-over refuses `--horizon` in
step 7);" with "`horizon` = `run_numbered`'s `horizon` (A-4 item 10's
successor arm: `cards[0]`'s, a room successor's `--horizon` replacing it; a
carry-over refuses `--horizon` in step 7; Q16);".

**(4) Edit R41's block** (`chain_text.rs`), appended after
`replace_twice`'s function (its `///` cites the spec as the block's others
do):

```rust

/// A room successor without `--horizon` carrying the predecessor's horizon
/// onto shapes with no epoch axis (spec §3 *Horizon* L11319-11326, §5d
/// L20564-20567; J1 plan Q16 = B1): refused before encoding, `<file>`
/// the `--shapes` value as given.
pub fn room_horizon_no_axis(d: &str, years: u8, file: &str) -> String {
    format!(
        "card {d} has a horizon of {years} years, which this room successor takes, and no block of `--shapes {file}` has an epoch axis: a successor is a base card, whose horizon needs an epoch axis (§3); give one block of {file} an epoch axis (an `epochs` line with `delta-blocks N` and `anchor-height H`, or `delta-seconds N` and `anchor-time T`), as the card it replaces has"
    )
}
```

Add `room_horizon_no_axis` to step S's "Texts (for chain_text.rs)" list
after `replace_twice`.

**(5) Edit R38's WITH block** (TRACE row `fj1_succ_room_takes_fields`)
becomes:

```
| §5d | L19892 | "A room successor takes the predecessor's bundle list" | NT (`fj1_common::nt()`, above); its room successor (R's command with `--supersedes NT` and `--shapes` a file of NT's blocks): horizon 20, the same bundle entry, and stdout holds "horizon: 20 years:" (J1 plan Q16 = A1: the guardrails and printed lines read the carried horizon); with `--horizon 25`: 25 and "horizon: 25 years:"; NT's carry-over successor (S's command with `--supersedes NT`): exit 0, horizon 20 and "horizon: 20 years:"; (Q16 = B1) R's command with `--supersedes NT` as written (`--shapes` N's blocks, no epoch axis, no `--horizon`): exit 1, a stderr line exactly "mr: card <dNT> has a horizon of 20 years, which this room successor takes, and no block of `--shapes <file>` has an epoch axis: a successor is a base card, whose horizon needs an epoch axis (§3); give one block of <file> an epoch axis (an `epochs` line with `delta-blocks N` and `anchor-height H`, or `delta-seconds N` and `anchor-time T`), as the card it replaces has", <file> the `--shapes` path given; run as it says (NT's blocks: this row's first run) | A | FJ1 | fj1_succ_room_takes_fields | |
```

(The FIND is unchanged. Row count and kind unchanged: 193, A.)

**(6) Plan step S "Rows homed here"**, the `fj1_succ_room_takes_fields`
cell, append: "; Q16 (edit R38): `holds(&m.stdout, "horizon: 20 years:")`
on the first run and on the carry-over `create(&s_args(&nt,
&s(&["--no-other-addenda"]), "bob=heir:C", &[]))`; the B1 run is
`create_output(&r_args(&nt, &[]))` (N's blocks), `exit(&o, 1)`, `<dNT>` =
`nt.digest`, `<file>` the value after `--shapes` in that args vector".

**(7) FOLLOWUPS `mr-fold-j1-plan-decided-gaps`**, a line after Q12's:

```
  - Q16 (A1, B1): a successor's guardrails and printed lines use its header's horizon (the predecessor's, a room successor's `--horizon` replacing it); a room successor without `--horizon` whose predecessor has a horizon and whose `<file>` has no epoch axis is refused before encoding with `chain_text::room_horizon_no_axis` (remedy: an epoch axis on one block), a carry-over never reaching it.
```

### Machine checks run

- `grep -n horizon crates/mr-cli/src/create.rs`: the match at `:2249`,
  `horizon_years` at `:2268`, its nine consumers and the header at `:2929`
  (listed above); `check_header_flags` at `:3173`; `DEFAULT_HORIZON_YEARS
  = 10` (`guard.rs:77`); `HorizonNoEpochAxis` text (`error.rs:3593`).
- `--shapes` is `Option<PathBuf>` (`create.rs:76`): the snippet's
  `.display().to_string()` is what compiles; `Card::digest().to_hex()` is
  what `fj1_common::create` uses for `Made.digest`.
- `room_horizon_no_axis` compiled and printed (scratchpad `texts.rs`).
- `mr create --help` lists `--horizon <years>` (today's binary).
- No clap conflict is printed by this text (its remedy is a file edit,
  not a flag); the B1 run and its remedy are R38's existing commands
  (`r_args(&nt, ..)`, `with_shapes(r_args(&nt, ..), &NT_BLOCKS)`), whose
  flag set S-1 already checks. NT itself was measured by the Q3 fold
  (exit 0, "horizon: 20 years").
- Not run (J1 code): the successor arm; the carry-over leg's "horizon: 20
  years" (follows from `horizon_years` at `:3606`, which prints whenever
  `horizon` is `Some`).

**Confidence:** A1 high (the spec's literal reading; one arm). B1 high as
the fail-closed choice; the OWNER CHOICE above is a product preference,
not a correctness question.

---

## Q17. The `--hot-record` form of Q8's refusal

**Decision: C**, refined by measurement 1: the text's remedy is the
new-child route in two forms, by whether `<P>` fills a seat, and the
"give seed <P>" clause is **inside** the `--replace @<h>` remedy (a new
child from seed <P>), never a way to keep the child.

**Why.** (1) On the only predecessor that reaches this arm (no fingerprint
and no key at its hot seat) the seed form is unconfirmable too (measured),
so option B's text, or any "give seed <P> instead" alone, prints a remedy
that lands on H2b's refusal. (2) H2b's text as written does not run in the
record form: with `--replace @<h>` the run wants child `<j>+1`, and a
record of child `<j>` cannot derive it (`--hot-record` is that child's
keys; `cross_check` would refuse it as the retired child of the now
compromised set). The owner must change the source. (3) An owner who used
`--hot-record` usually lacks seed <P>; for them the only route that runs is
a **new parent seed** (`--first-hot-child`), which needs `--replace @<p>`
too when <P> fills a seat (else AT82's parent-kept form fires). Printing
both forms, each as a command that runs, is what ruling 2 asks; a text
that stops at "give seed <P>" would leave the record-form owner a dead end
exactly like the `--sibling-keys` one Q8 removed. (4) `p_seat` is computable
in the codec from the card (`seat_letters`, the hot seat excluded): in a
`SameChild` run no seat of <P> is seed-replaced (AT83 refuses that first),
so H0's `p_seat` is the lowest seat of letter <P>; no new `HotHistory`
field.

**No OWNER CHOICE** here beyond C itself. One author choice: the text
prints the new-parent alternative inline rather than "drop the record flags
and rerun" (which would print a command that exits 1 into AT80's menu).

**Observation, not folded (spec frozen):** AT81's H-R source line prints
"with seed <P> in `--seeds`, or with that child's `--hot-record`, `--hot-key`
(its records at the four account paths and at <path>) …" on every room
successor, including a predecessor without the Fingerprints TLV, where both
routes are then refused (the seed route by H2b, the record route first by
the missing sixth record at the predecessor's hot-seat path, measurement
3, then by this arm). Each refusal names a remedy that runs, so the chain
converges in two steps, but AT81's own printed remedy fails on that card.
Brian may want a FOLLOWUPS line for the next spec round.

### Exact text

**(1) Plan §3.6, under `<!-- J1-PLAN-OPEN Q17 -->`:**

```
<!-- J1-PLAN-OPEN Q17 ANSWERED: C (owner, 2026-10-15; the remedy is the new-child route, in a seed form and a new-parent form) -->
```

and after the question's paragraph:

```
**Answer (owner, 2026-10-15): C.** In `history::hot_on_plan`'s
`Parent::Record` arm, `card_holds` `None` on the kept card (`kept`, edit
H8) is refused with `Error::HotOnKeptUnconfirmed(chain_text::kept_child_unconfirmed_record(..))`
(edits H11, R42). Measured at `eb0092dc`: on a card with neither a
fingerprint nor a key at its hot seat the seed form is unconfirmed too
(`HotOnCannotConfirm`), so the text never offers seed <P> as a way to keep
the child; its remedy is a new child by `--replace @<h>`, from seed <P> in
`--seeds` in the record flags' place, or, when seed <P> is not at hand, from
a new parent seed (`--first-hot-child LETTER`), with `--replace @<p>` too
when <P> fills seat `@<p>` (else AT82 refuses the new letter). `@<p>` is the
lowest seat of letter <P> on the predecessor, the hot seat excluded,
computed in the codec from `card.seat_letters` (AT83 has already refused a
seed-replaced `@<p>` beside a kept `@<h>`, so H0's rule gives the same
seat). The record route also needs the hot child's record at the
predecessor's hot-seat path (`hotrun.rs:745-760`, §5c's `--hot-on` path
rule for a card with no fingerprint there), which the row gives. Rows:
`fj1_hot_room_keeps_unconfirmed_child_record_form` (new, edit R58; fixture
HNP, edit R11) runs the refusal and both printed remedies on HSP (<P>
seatless) and on HNP (<P> at @0). FOLLOWUPS `mr-fold-j1-plan-decided-gaps`
records it.
```

**(2) Plan §3.2 Q8's answer paragraph** (~L500): replace "The
`--hot-record` form of the same refusal is open (Q17, §3.6)." with "The
`--hot-record` form of the same refusal is Q17's (§3.6; edit H11, text
`kept_child_unconfirmed_record`, row
`fj1_hot_room_keeps_unconfirmed_child_record_form`)."

**(3) Plan step H, H2b**: replace "The `--hot-record` arm (`Parent::Record`,
`card_holds` `None`, "cannot confirm the hot child of set {id}: pass its
`--sibling-keys` and the child's `--hot-key` …") is left as today (open:
Q17, §3.6). Row `fj1_hot_room_keeps_unconfirmed_child_then_runs`." with:

```
The `--hot-record` arm (`Parent::Record`, `card_holds` `None`; Q17 = C,
edit H11): `None if kept` → `HotOnKeptUnconfirmed(chain_text::kept_child_unconfirmed_record(h,
P, "<P>/<len>/<j>", id, len, p_seat))`, `len` = `c.length.words()`,
`p_seat` = the lowest index of `card.seat_letters` equal to `c.parent`
other than the hot seat (`None` when there is none); the other `None`
(not the kept card) keeps today's text, and `Some((false, _))` keeps
`not_record()`. Rows `fj1_hot_room_keeps_unconfirmed_child_then_runs`
(seed form), `fj1_hot_room_keeps_unconfirmed_child_record_form` (record
form, HSP and HNP).
```

**(4) Edit H7**: in the new variant's doc comment, replace "the text is
[`crate::chain_text::kept_child_unconfirmed`]'s." with "the text is
[`crate::chain_text::kept_child_unconfirmed`]'s (seed form) or
[`crate::chain_text::kept_child_unconfirmed_record`]'s (record form, J1
plan Q17)."

**(5) New edit H11** (after H10; step H's run then expects `applied 9
edit(s) of step H`, ~L4771, was 8):

```
#### Edit H11: `crates/mr-codec/src/history.rs` (replace)

(Q17 = C: the record form of H2b; `kept` is edit H8's binding.)

````rust
                        None => {
                            return Err(Error::HotRecord(format!(
                                "cannot confirm the hot child of set {id}: pass its `--sibling-keys` and the child's `--hot-key` at its hot seat's path"
````

````rust
                        None if kept => {
                            // A room successor keeping its predecessor's hot
                            // child by its record, on a card with neither a
                            // fingerprint nor a key at the hot seat (spec §5d;
                            // J1 plan Q17 = C): refused with a remedy that runs.
                            let h = card.hot_seat().expect("the hot-seat branch");
                            let p_seat = card
                                .seat_letters
                                .iter()
                                .enumerate()
                                .find(|(i, l)| **l == c.parent && *i as u8 != h)
                                .map(|(i, _)| i as u8);
                            return Err(Error::HotOnKeptUnconfirmed(
                                crate::chain_text::kept_child_unconfirmed_record(
                                    h,
                                    lc,
                                    &c.text(),
                                    id,
                                    c.length.words(),
                                    p_seat,
                                ),
                            ));
                        }
                        None => {
                            return Err(Error::HotRecord(format!(
                                "cannot confirm the hot child of set {id}: pass its `--sibling-keys` and the child's `--hot-key` at its hot seat's path"
````

(FIND occurs once at `eb0092dc`: `history.rs:1356-1358`. `c` is the
entry's `ChildRef` (`parent: u8`, `length: ChildLength`, `text()`), `lc`
the parent's `char`, `id: &String`, all bound in the loop today.)

**(6) Edit R42's block**, appended after `kept_child_unconfirmed`:

```rust

/// The `--hot-record` form of [`kept_child_unconfirmed`] (spec §5d *A room
/// successor that keeps the hot seat* L20800-20819; J1 plan Q17 = C): the
/// record derives no new child, so the remedy names seed `p`, or a new
/// parent seed, in the record flags' place; `p_seat` is the lowest seat of
/// letter `p` on the card replaced, the hot seat excluded (`None` when `p`
/// fills none), which decides the new-parent form.
pub fn kept_child_unconfirmed_record(
    h: u8,
    p: char,
    child: &str,
    id: &str,
    len: u32,
    p_seat: Option<u8>,
) -> String {
    let record_flags = match p_seat {
        None => "`--hot-record`, `--hot-key` and `--hot-parent-passphrase`",
        Some(_) => "`--hot-record`, `--hot-key`, `--hot-parent-passphrase` and `--hot-parent-fp`",
    };
    let new_parent = match p_seat {
        None => format!(
            "with `--hot-child LETTER:{len} --first-hot-child LETTER` and a new parent seed in `--seeds` in their place, LETTER its letter, which no card of yours names"
        ),
        Some(q) => format!(
            "replace its seat too: `--replace @{q} --keys @{q}=KEY --word1 @{q}=WORD1 --hot-child LETTER:{len} --first-hot-child LETTER`, with that new seed in `--seeds` in their place, LETTER its letter, which no card of yours names, and KEY its record at seat @{q}'s new path"
        ),
    };
    format!(
        "seat @{h}'s hot child {child} cannot be confirmed as seed {p}'s: set {id}, the card this successor replaces, has neither a fingerprint nor a key at seat @{h}, so nothing there confirms the record, and a room successor cannot keep that child; its record derives no new one: add `--replace @{h}` for a new child, with seed {p} in `--seeds` in place of {record_flags}, or, if seed {p} is not at hand, {new_parent}; and give every card of another set that holds a child of {p} as `--sibling`: the new child must sit above that set's children too"
    )
}
```

Add `kept_child_unconfirmed_record` to step H's "Texts (for chain_text.rs)"
list after `kept_hot_child_warning`.

Printed, filled (compiled run), HSP's form:

```
seat @2's hot child E/24/0 cannot be confirmed as seed E's: set <idHSP>, the card this successor replaces, has neither a fingerprint nor a key at seat @2, so nothing there confirms the record, and a room successor cannot keep that child; its record derives no new one: add `--replace @2` for a new child, with seed E in `--seeds` in place of `--hot-record`, `--hot-key` and `--hot-parent-passphrase`, or, if seed E is not at hand, with `--hot-child LETTER:24 --first-hot-child LETTER` and a new parent seed in `--seeds` in their place, LETTER its letter, which no card of yours names; and give every card of another set that holds a child of E as `--sibling`: the new child must sit above that set's children too
```

HNP's form (`p_seat = Some(0)`):

```
seat @2's hot child B/24/0 cannot be confirmed as seed B's: set <idHNP>, the card this successor replaces, has neither a fingerprint nor a key at seat @2, so nothing there confirms the record, and a room successor cannot keep that child; its record derives no new one: add `--replace @2` for a new child, with seed B in `--seeds` in place of `--hot-record`, `--hot-key`, `--hot-parent-passphrase` and `--hot-parent-fp`, or, if seed B is not at hand, replace its seat too: `--replace @0 --keys @0=KEY --word1 @0=WORD1 --hot-child LETTER:24 --first-hot-child LETTER`, with that new seed in `--seeds` in their place, LETTER its letter, which no card of yours names, and KEY its record at seat @0's new path; and give every card of another set that holds a child of B as `--sibling`: the new child must sit above that set's children too
```

**(7) Edit R11's block** (`fj1_common/mod.rs`), appended after `hsp`:

```rust

/// Fixture HNP: HN's command with `--no-fingerprints` and
/// `--accept-typed-letter @0 @1` (no Fingerprints TLV; the hot parent B
/// fills seat @0; row `fj1_hot_room_keeps_unconfirmed_child_record_form`,
/// J1 plan Q17 = C). One string (measured at `eb0092dc`: exit 0).
pub fn hnp() -> Made {
    create(&hn_args(
        &HN_ROLES,
        &[
            "--no-fingerprints",
            "--accept-typed-letter",
            "@0",
            "--accept-typed-letter",
            "@1",
        ],
    ))
}
```

Add `hnp()` to §4.1's fixture list after `hsp()`.

**(8) New edit R58** (TRACE; after R57; `**R37 to R40, R45 to R57**` at
~L12806 becomes `R45 to R58`):

```
#### Edit R58: `design/TRACE_mr_v0_1.md` (insert-after)

(RED, TRACE; Q17 = C: a new row that runs the printed remedies, both forms)

````
| P | FJ1 | fj1_hot_room_keeps_unconfirmed_child_then_runs | |
````

````
| §5d | L20804 | "with §5c's `--hot-on` checks run" | (J1 plan Q17 = C; owner ruling 2026-10-15: the refusal's remedy runs as printed) the record form of `fj1_hot_room_keeps_unconfirmed_child_then_runs`. (i) HSP's room successor keeping the child by its record: `--supersedes <HSP> --no-other-addenda --room 16 --shapes <HN.shapes> --keys @0=B0r1 @1=D1r1 --hot-child E:24 --hot-record E/24/0=<Y0's word 1> --hot-key <Y0's records at m/86'/1'/0', m/84'/1'/0', m/49'/1'/0', m/44'/1'/0', m/270028'/1'/34' and m/270028'/1'/2'> --hot-parent-passphrase no`, roles `alice=creator:B,D,E` and `bob=heir:D`, + tip: exit 1, no stderr line begins "is set ", and a stderr line is exactly "mr: seat @2's hot child E/24/0 cannot be confirmed as seed E's: set <idHSP>, the card this successor replaces, has neither a fingerprint nor a key at seat @2, so nothing there confirms the record, and a room successor cannot keep that child; its record derives no new one: add `--replace @2` for a new child, with seed E in `--seeds` in place of `--hot-record`, `--hot-key` and `--hot-parent-passphrase`, or, if seed E is not at hand, with `--hot-child LETTER:24 --first-hot-child LETTER` and a new parent seed in `--seeds` in their place, LETTER its letter, which no card of yours names; and give every card of another set that holds a child of E as `--sibling`: the new child must sit above that set's children too" (the sixth record, at HSP's hot-seat path, is §5c's `--hot-on` path rule for a card with no fingerprint there: the same run with the H-R source line's five records alone: exit 1, a stderr line exactly "mr: `--hot-key` has no record at m/270028'/1'/2', set <idHSP>'s hot seat path: that card carries no fingerprint there, so its hot child is confirmed by its key: give the hot child's record at m/270028'/1'/2'"); run as it says, first way: `--replace @2` added and `--seeds "<E words>"` in place of the three record flags, stdin the device name: exit 0, hot entry E/24/1; second way: `--replace @2 --hot-child J:24 --first-hot-child J --seeds "<J words>"` in place of `--hot-child E:24` and the three record flags, J = `own_seed('J', 31, "")` (fills no seat), roles `alice=creator:B,D,J` and `bob=heir:D`, stdin the device name: exit 0, hot entry J/24/0 and "… a child of the new parent seed". (ii) HNP (`fj1_common::hnp()`: HN's command with `--no-fingerprints --accept-typed-letter @0 --accept-typed-letter @1`; one string; B, the hot parent, fills seat @0): the same run on HNP with `--hot-child B:24 --hot-record B/24/0=<X0's word 1> --hot-key <X0's six records, at (i)'s six paths> --hot-parent-passphrase no --hot-parent-fp 8d8cd58a`, roles `alice=creator:B,D` and `bob=heir:D`: exit 1, a stderr line exactly "mr: seat @2's hot child B/24/0 cannot be confirmed as seed B's: set <idHNP>, the card this successor replaces, has neither a fingerprint nor a key at seat @2, so nothing there confirms the record, and a room successor cannot keep that child; its record derives no new one: add `--replace @2` for a new child, with seed B in `--seeds` in place of `--hot-record`, `--hot-key`, `--hot-parent-passphrase` and `--hot-parent-fp`, or, if seed B is not at hand, replace its seat too: `--replace @0 --keys @0=KEY --word1 @0=WORD1 --hot-child LETTER:24 --first-hot-child LETTER`, with that new seed in `--seeds` in their place, LETTER its letter, which no card of yours names, and KEY its record at seat @0's new path; and give every card of another set that holds a child of B as `--sibling`: the new child must sit above that set's children too"; run as it says, first way: `--replace @2` added and `--seeds "<B words>"` in place of the four record flags, stdin the device name: exit 0, hot entry B/24/1; second way: `--replace @0 --keys @0=J0r1 --word1 @0=<J word 1> --replace @2 --hot-child J:24 --first-hot-child J --seeds "<J words>"` in place of `--hot-child B:24`, `@0=B0r1` and the four record flags, J = `own_seed('J', 0, "")`, roles `alice=creator:J,D` and `bob=heir:D`, stdin the device name: exit 0, hot entry J/24/0 | P | FJ1 | fj1_hot_room_keeps_unconfirmed_child_record_form | |
````
```

(The ANCHOR is R53's inserted row, so R58 applies after R53, as plan order
gives. The quote is R53's, present in the spec at L20804; the quote check
adds no allowlist entry.)

**(9) Plan §4.3 row table**, after the line
``| `fj1_hot_room_keeps_unconfirmed_child_then_runs` | `fj1_hot.rs` | H |``:

```
| `fj1_hot_room_keeps_unconfirmed_child_record_form` | `fj1_hot.rs` | H |
```

**(10) Plan step H "Rows homed here"**, after the
`fj1_hot_room_keeps_unconfirmed_child_then_runs` line:

```
| fj1_hot_room_keeps_unconfirmed_child_record_form | fj1_hot.rs | (Q17 = C, edit R58) HSP = `hsp()`, HNP = `hnp()`; Y0 = `hot_children().2`, X0 = `hot_children().0`; a child's word 1 is the first word of `words_text()`; the six `--hot-key` values are `hot_key_records(&child, "m/270028'/1'/34'")` plus `record_of(&child, "m/270028'/1'/2'", NET)`; the five-record run drops the last; `--hot-parent-fp 8d8cd58a` = `fp(&seed('B', 0))` (HNP only); `<idHSP>`/`<idHNP>` = `.set_id`; `<HS base>`'s roles as `fj1_hot_room_keeps_unconfirmed_child_then_runs`; the entry from `card().header.bundle` as `fj1_hot_at85_then_runs` reads it; every new-child run `run_with_stdin(.., "Alice's phone\n")` | `hsp()`, `hnp()`, `hot_key_records`, `record_of` |
```

**(11) Counts** (each a prose or script constant the fold updates; grep
each):

- §4.1 "192 rows after step 1's edits, plus Q1's row" → 193 plus Q1's.
- Step 1.6 script: `add = [11, 65, 5, 73, 12, 2, 25]` → `add = [11, 66,
  5, 73, 12, 2, 25]`; the FJ1 row `**193** | 11 | 65 |` → `**194** | 11 |
  66 |`; the paragraph "adds 193 rows … the 191 rows of section "Fold J,
  slice J1" (four of them added by the J1 plan's answers: Q6's, Q8's and
  Q15's two)" → "adds 194 rows … the 192 rows … (five of them added by the
  J1 plan's answers: Q6's, Q8's two and Q15's two)"; "Expected: … (3054 →
  **3247**) … then `193`" → 3248, `194`; every other `193` in steps 1.6,
  1.7, 11 and §7 (L1318, L1350, L7517, L7524, L7557, L8654-8656: `3,247`
  → `3,248`, `193` → `194`, "H 22" → "H 23").
- Step 1.3 "applied 43 edit(s) of step R" (L1230) → 44; §8.3's header
  count of R edits if stated → 44; step H's run "applied 8 edit(s) of
  step H" (L4771) → 9.
- Step 0's expected marker count stays `17`.

**(12) FOLLOWUPS `mr-fold-j1-plan-decided-gaps`**: in Q8's line replace
"; its `--hot-record` form is open (plan Q17)." with "." and add after it:

```
  - Q17 (C): the record form of Q8's refusal (`chain_text::kept_child_unconfirmed_record`): on such a card the seed form is unconfirmed too (measured), so the remedy is a new child by `--replace @<h>`, from seed <P> in the record flags' place, or from a new parent seed (`--first-hot-child LETTER`, with `--replace @<p>` when <P> fills a seat); `@<p>` is the lowest seat of <P>, the hot seat excluded. The record route also needs the child's record at the predecessor's hot-seat path (§5c's `--hot-on` path rule), so AT81's H-R source line (spec, frozen) under-lists the records on a predecessor without the Fingerprints TLV.
```

### Machine checks run

- Measurements 1-4 above (two scratch tests, both files restored; `git
  status` clean but for this report).
- `kept_child_unconfirmed_record` compiled and printed (both forms, above).
- Grep anchors: H11's FIND occurs once (`history.rs:1356-1358`); `kept`
  is bound by H8 in the same loop; `c`, `lc`, `id` are in scope at the
  arm (`:1349-1361`); `ChildRef { parent: u8, length: ChildLength, index
  }`, `ChildLength::words() -> u32`, `HistoryCard::hot_seat() -> Option<u8>`,
  `seat_letters: Vec<u8>`.
- Clap, for every flag the text prints: `--replace`, `--hot-child`,
  `--first-hot-child`, `--seeds`, `--keys`, `--word1`, `--sibling`,
  `--hot-record`, `--hot-key`, `--hot-parent-passphrase`, `--hot-parent-fp`
  all exist in `mr create --help` today except `--replace` (step S's A1;
  `requires = "supersedes"`, no conflict with `--room`, as Q8's answer
  states). `--hot-record` with `--seeds` holding seed <P> is refused by
  `plan_from_record` ("takes the place of seed {lc}: … not both",
  `hotrun.rs:674-679`), which is why the text says "in place of" the
  record flags, never beside them. `--first-hot-child` beside a
  `--supersedes` card naming another parent is today's rule (the
  attestation is per letter).
- Not run (J1 code): the successor runs of R58. Their expected outcomes
  follow the plan's own rows: first way = R53's rerun (HSP) and
  `fj1_hot_at85_then_runs`' pattern (HNP: floor from the predecessor's
  entry, now a compromised card's, gives index 1); second way =
  `fj1_hot_at80_seatless_fresh_then_runs` (HSP, J fills no seat) and
  `fj1_hot_at80_parent_replaced_then_runs` (HNP, J replaces @0), both at
  round 1 keys.

**Confidence:** high on the decision and the codec arm (measured today's
behaviour on both routes); medium-high on the row's exact outcomes
(unbuilt J1 paths, pinned by analogy to rows the plan already has, with
every input the record route needs listed).

---

## What this report leaves unchanged

Step 0's count (17 markers), both questions' markers (the fold writes them),
every other open item. No file but this report was changed; the two
scratch tests were reverted with `git checkout`.
