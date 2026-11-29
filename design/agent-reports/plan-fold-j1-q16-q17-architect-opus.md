# J1 plan: Q16 and Q17, architect answer (Opus)

Worktree `/scratch/code/shibboleth/mr-plan-fold-j1`, branch `plan/fold-j1`,
head `eb0092dc`. Scope: J1-PLAN-OPEN Q16 and Q17 only (plan §3.6). Settled
inputs are not re-derived: the owner rulings of 2026-10-15, the frozen spec,
and the horizon recon.

## Summary

| Q | Decision | Spec change | New rows | Count changes |
|---|---|---|---|---|
| Q16 | **A1 and B1** | none | none: three legs on `fj1_succ_room_takes_fields` (R38) | none |
| Q17 | **C, with two corrections** | none | none: one leg on `fj1_hot_room_keeps_unconfirmed_child_then_runs` (R53) | step H: 8 → 9 edits |

The FJ1 row count (193), the TRACE Total (3,247) and the kinds stay as
they are, because both answers add legs to existing rows.

There is one **OWNER CHOICE**: Q16(b), B1 against B3 (below). Q17 has no
product choice.

**The two corrections to the fold's option C for Q17.**
1. **Where the refusal sits.** In today's flow the refusal cannot be
   reached first from the `Parent::Record` arm. Check (d) of
   `hotrun::plan_from_record` (`hotrun.rs:729-743`) asks `--hot-key` for
   a record at the hot-seat path of every `--hot-on` card that has no real
   fingerprint, and the kept card is one of them. So the holder's first
   refusal is
   "`--hot-key` has no record at m/270028'/1'/2', set <id>'s hot seat
   path: that card carries no fingerprint there, so its hot child is
   confirmed by its key: …" (`hotrecord.rs:277-280`). On HSP that text is
   false, because the card has no key there. Following it leads to the
   arm's refusal. The new refusal therefore goes into check (d), before
   that path is required (edit H11).
2. **The text has to drop all the record flags.** "give seed <P> with
   `--seeds` in place of `--hot-record`", followed literally, leaves
   `--hot-key`, `--hot-parent-passphrase` and `--hot-parent-fp` behind,
   and each of them fails clap without `--hot-record` (measured below).
   The text names all four.

---

## Q16. A successor's horizon

**Decision.** A1 and B1. A successor's one `horizon` value (header,
guardrails, printed lines) is the predecessor's, or `--horizon`'s on a room
successor. A successor without `--horizon` whose shapes have no epoch axis,
made from a card with a horizon, is refused before encoding with a remedy
that runs.

**Why.**
- Spec §3 says the horizon is "the card's horizon field when present". The
  carry-over copies it ("changes no other field (its horizon …)",
  L20569-20570), and the room successor "takes … horizon" (L20576-20577).
  A1 is the literal reading. A2 would run sweeps and scan lines at 10
  years while the card says 20.
- §3 *Horizon* as folded refuses the flag "on a card with no epoch axis
  … except on an addendum … a first card keeps the refusal". A successor
  is not an addendum, so its decode already refuses such a card. B1 makes
  `create` say so before encoding, and needs no spec change.
- B2 (write no horizon) contradicts "takes … horizon", and the same bullet
  promises the successor "never … shortens the heir's scan" (L20581). B3 (exempt
  successors) changes §3 and the decode rule, and the spec is frozen.
- B1 can never fire on a carry-over. The predecessor is a base card with
  a horizon, so it has an epoch axis (AT6 refuses `--supersedes` of an
  addendum), and a carry-over copies every shape, so `any_axis` holds.
  One arm serves both kinds, and only the room successor reaches the
  refusal.

**OWNER CHOICE: B1 (recommended) against B3.** In plain words:
- **B1:** once a lineage has a horizon, every room successor must keep at
  least one shape with an epoch axis. A holder who wants to move to a
  plain, lock-free policy has to start a new seed set (a first card
  without `--horizon`). `--horizon` cannot be lowered to "none" (10 is
  refused today).
- **B3:** such a successor keeps the horizon although it has no epoch
  axis, so a later addendum with an axis inherits 20 years and not 10.
  This needs a §3 edit ("except on an addendum or a successor"), a
  decode change (`check_header_flags` skips successors as A13 skips
  addenda), and a TRACE row for the decode.
- B2 is not recommended: it would silently drop to 10 years for the
  lineage's later addenda.

### Exact text

**(1) Plan §3.6, under `<!-- J1-PLAN-OPEN Q16 -->`** (added only on Brian's
answer):

````
<!-- J1-PLAN-OPEN Q16 ANSWERED: A1 and B1 (a successor's horizon is its header's; a successor without `--horizon` whose shapes have no epoch axis, of a card with a horizon, is refused before encoding) -->
````

Append to Q16's paragraph:

````
**Answer (owner, <date>): A1 and B1.** Step S, S-3 item 8, builds both:
the run's one `horizon` is the predecessor's (`cards[0]`'s) unless a room
successor gives `--horizon`, and every guardrail, scan line and the
header read it; a successor without `--horizon` whose shapes have no epoch
axis, of a card with a horizon, is refused with
`chain_text::successor_horizon_no_axis` (edit R41), whose remedy (give a
shape of the `--shapes` file an epoch axis) the row runs. Unreachable on a
carry-over (its shapes are the predecessor's, which has an epoch axis
because it carries a horizon and is no addendum). No spec change: §3 keeps
the refusal on every card but an addendum. Rows: `fj1_succ_room_takes_fields`
(edit R38), three legs.
````

**(2) Plan step A, A-4 item 10.** Replace the sentence
`A first card's, a successor's and `upgrade`'s runs keep today's block.`
with:

````
A first card's and `upgrade`'s runs keep today's block; a successor's is S-3 item 8 (J1 plan Q16).
````

**(3) Plan step S, S-3 item 4.** Replace
``horizon` = `cards[0]`'s, a room successor's `--horizon` replacing it (carry-over refuses `--horizon` in step 7);``
with:

````
`horizon` = the run's `horizon` (item 8: `cards[0]`'s, a room successor's `--horizon` replacing it; carry-over refuses `--horizon` in step 7);
````

**(4) Plan step S, a new S-3 item 8** after item 7:

````
8. *The horizon on a successor* (J1 plan Q16 = A1 and B1). A-4 item 10's block gains one arm, between its addendum arm and `_`:
   ```rust
    let horizon = match &chain {
        // An addendum's horizon is its set's (A-4 item 10, unchanged).
        Some(ch) if ch.kind == chainrun::Kind::Addendum => ch.cards[0].card.header.horizon,
        // A successor without `--horizon` takes its predecessor's horizon
        // (spec §5d: a carry-over changes no other field; a room successor
        // takes the predecessor's horizon), and its guardrails and printed
        // lines read it (spec §3: "the card's horizon field when present").
        // A successor is a base card, so §3's no-epoch-axis refusal applies
        // (J1 plan Q16 = A1 and B1).
        Some(ch) if a.horizon.is_none() => match ch.cards[0].card.header.horizon {
            Some(y) if !any_axis => {
                return Err(Failure::fail(mr_codec::chain_text::successor_horizon_no_axis(
                    &ch.cards[0].card.digest().to_hex(),
                    y,
                )));
            }
            h => h,
        },
        _ => match a.horizon {
            // today's four arms, unchanged
        },
    };
   ```
   A room successor given `--horizon` takes today's four arms (range checks, and "`--horizon`: this card has no epoch axis, so no e_hi to move (§3)" on shapes without an axis). `horizon_years` follows as today, so every guardrail, `policy::scan_lines`, the sweeps and the horizon lines use the predecessor's horizon, and item 4's header horizon is this value. On a carry-over the `!any_axis` arm is unreachable (the copied shapes include the predecessor's, which has an epoch axis); no row. Row `fj1_succ_room_takes_fields` (edit R38).
````

**(5) Edit R41** (`chain_text.rs`, append). Insert right after
`no_path_convention`:

````rust

/// A successor without `--horizon` whose shapes have no epoch axis, of a
/// card with a horizon (J1 plan Q16 = A1 and B1; spec §3 *Horizon*, §5d *A
/// room successor's card-wide fields*), exit 1: `d` the predecessor's
/// digest, `years` its horizon.
pub fn successor_horizon_no_axis(d: &str, years: u8) -> String {
    format!(
        "card {d} has a horizon of {years} years, which a room successor takes (§5d), and no shape of this successor's `--shapes` file has an epoch axis, so there is no e_hi for it to move (§3): give a shape of the `--shapes` file an epoch axis, or start a new seed set, giving every card of this set as `--sibling`"
    )
}
````

**(6) Edit R38 (TRACE), its WITH block replaced by:**

````
| §5d | L19892 | "A room successor takes the predecessor's bundle list" | NT (`fj1_common::nt()`, above); its room successor (R's command with `--supersedes NT` and `--shapes` a file of NT's blocks): horizon 20 and the same bundle entry, and (J1 plan Q16 = A1: its guardrails read the horizon it takes) stdout holds "horizon: 20 years: the heir's default scan covers epochs 0 … 23 ("; with `--horizon 25`: 25, and stdout holds "horizon: 25 years: the heir's default scan covers epochs 0 … 29 ("; (J1 plan Q16 = B1) R's command with `--supersedes NT` and N's blocks (no epoch axis): exit 1, a stderr line exactly "mr: card <dNT> has a horizon of 20 years, which a room successor takes (§5d), and no shape of this successor's `--shapes` file has an epoch axis, so there is no e_hi for it to move (§3): give a shape of the `--shapes` file an epoch axis, or start a new seed set, giving every card of this set as `--sibling`"; run as it says (NT's blocks: the first run): exit 0; (J1 plan Q16 = A1, a carry-over) S's command with `--supersedes NT` (`fj1_common::s_(&nt)`): exit 0, its horizon 20, and stdout holds "horizon: 20 years: the heir's default scan covers epochs 0 … 23 (" | A | FJ1 | fj1_succ_room_takes_fields | |
````

**(7) Step S rows table, the `fj1_succ_room_takes_fields` row:**

````
| fj1_succ_room_takes_fields | fj1_succ.rs | Q3 = A (edit R38): NT and `with_shapes(r_args(&nt, &[]), &NT_BLOCKS)`; the `--horizon 25` run `with_shapes(r_args(&nt, &["--horizon", "25"]), &NT_BLOCKS)`; the bundle entry compared with NT's `card().header.bundle`. Q16: each horizon line by `holds(&made.stdout, …)`; the B1 run `create_output(&r_args(&nt, &[]))` (N's blocks), `<dNT>` `nt.digest`; the carry-over run `s_(&nt)`, its header read as the first run's | NT |
````

**(8) FOLLOWUPS `mr-fold-j1-plan-decided-gaps`**, a new line after Q8's:

````
  - Q16 (A1, B1): a successor's guardrails and printed lines read the horizon its header carries (the predecessor's, or a room successor's `--horizon`); a room successor without `--horizon` whose shapes have no epoch axis, of a card with a horizon, is refused before encoding (`chain_text::successor_horizon_no_axis`), §3's refusal applying to every card but an addendum.
````

**Sonnet-proof cases** (all in row `fj1_succ_room_takes_fields`):

| Run | Expected |
|---|---|
| `with_shapes(r_args(&nt,&[]),&NT_BLOCKS)` | exit 0; horizon 20; stdout holds "horizon: 20 years: the heir's default scan covers epochs 0 … 23 (" |
| the same with `--horizon 25` | horizon 25; stdout holds "… covers epochs 0 … 29 (" |
| `r_args(&nt,&[])` (N's blocks) | exit 1; the stderr line above with `<dNT>` = `nt.digest` |
| `s_(&nt)` (carry-over) | exit 0; horizon 20; stdout holds "… 0 … 23 (" |

These legs can fail today. Without A1, `create` prints no "horizon:"
line for a run with no `--horizon` (measured: 0 lines). Without B1, the
self-decode refuses with `HorizonNoEpochAxis`'s text, which is not the row's.

---

## Q17. The `--hot-record` form of Q8's refusal

**Decision.** C, with the two corrections. A room successor that keeps
its hot child through `--hot-record`, from a predecessor with no real
fingerprint and no key at its hot seat, is refused in check (d) of
`plan_from_record`. That is before the predecessor's hot-seat path is
asked of `--hot-key`. The refusal's text is new, and its remedy is the
one R53 already runs: `--replace @<h>` with seed `<P>` in `--seeds`, and
all four record flags dropped.

**Why.**
- In this case nothing on the card can confirm the child: no fingerprint
  and no key at the hot seat. `confirm_record` checks only the hot seat.
  Seed `<P>` without `--replace` also fails, through H2b (same card, no
  key anywhere). So the only remedy that runs is a new child. That is
  H2b's remedy with the record flags swapped for the seed.
- In today's flow, check (d) refuses first (`hotrun.rs:729-743`). Its text
  claims the card's key confirms the child, which is false here, and
  following it only reaches the arm's refusal. Placing the refusal in (d),
  gated on `successor_keeps`, gives one refusal with a true text.
- A kept predecessor that does have a key at its hot seat (Pubkeys TLV,
  no Fingerprints TLV) is not caught. (d) still asks for the record at its
  path, which then confirms it through `card_holds`, so today's texts run.
  With H11 in place, the `Parent::Record` arm's `None` can no longer be
  reached for the kept card, so that arm stays as today (§5c's text for
  `--sibling` cards).
- The remedy offers only the seed. The record form of a new child
  (H-K's source line) needs an index that the text does not print.

### Exact text

**(1) Plan §3.6, under `<!-- J1-PLAN-OPEN Q17 -->`** (added only on Brian's
answer):

````
<!-- J1-PLAN-OPEN Q17 ANSWERED: C (refused in check (d), before the predecessor's hot-seat path is asked of `--hot-key`; the text drops every record flag) -->
````

Append to Q17's paragraph:

````
**Answer (owner, <date>): C**, placed and worded so it runs: check (d)
of `hotrun::plan_from_record` asks `--hot-key` for the hot-seat path of
every `--hot-on` card without a fingerprint there, so on the kept card it
would refuse first with a text that says the card's key confirms the
child, which such a card does not hold. Edit H11 refuses in (d), for the
kept card only (`successor_keeps`) when it has no fingerprint and no key
at its hot seat, with `chain_text::kept_child_record_unconfirmed` (edit
R42). Its remedy is the Q8 remedy run with the record flags dropped
(`--hot-key`, `--hot-parent-passphrase` and `--hot-parent-fp` fail clap
without `--hot-record`). A kept card with a key at its hot seat is
confirmed by the record at its path as today. Row
`fj1_hot_room_keeps_unconfirmed_child_then_runs` (edit R53), a leg.
````

**(2) Plan §3.2 Q8 answer.** Replace
`The\n`--hot-record` form of the same refusal is open (Q17, §3.6).`
(L500-501) with:

````
The
`--hot-record` form of the same refusal is Q17's (edit H11).
````

**(3) Step H, H2b.** Replace its sentence
`The `--hot-record` arm (`Parent::Record`, `card_holds` `None`, "cannot confirm the hot child of set {id}: pass its `--sibling-keys` and the child's `--hot-key` …") is left as today (open: Q17, §3.6).`
with:

````
The `--hot-record` form (Q17 = C) is refused earlier, in check (d) of `hotrun::plan_from_record` (edit H11): the kept card with no real fingerprint and no key at its hot seat → `chain_text::kept_child_record_unconfirmed(h, P, "<P>/<len>/<j>", id)` (edit R42), exit 1, before (d) asks `--hot-key` for that card's hot-seat path. The `Parent::Record` arm (`card_holds` `None`) is unchanged and no longer reached for the kept card.
````

Step H "Stop questions": `and §3.6 (Q17)` → `and §3.6 (Q17; answered)`.
Step H's run: `applied 8 edit(s) of step H` → `applied 9 edit(s) of step H`
(the only site, L4771, by `grep -n "edit(s) of step H"`).

**(4) New edit H11**, placed after H10:

````
#### Edit H11: `crates/mr-cli/src/create/hotrun.rs` (insert-after)

(Q17 = C: the record form of Q8's refusal, before check (d) asks for the kept card's hot-seat path.)

````rust
        let fp = card.fingerprints.get(seat).copied().flatten();
        if fp.is_some_and(|f| f != Fingerprint::default()) {
            continue;
        }
````

````rust
        // A room successor's kept hot child that the card it replaces
        // cannot confirm from a record: no real fingerprint (above) and no
        // key at its hot seat (J1 plan Q17 = C; owner ruling 2026-10-15:
        // the remedy runs as printed). Refused before its path is asked of
        // `--hot-key`, which could confirm nothing here.
        if let (true, None, Some(entry)) = (
            hist.successor_keeps.as_deref() == Some(id.as_str()),
            card.xpubs.get(seat).copied().flatten(),
            card.child,
        ) {
            return Err(Failure::fail(
                mr_codec::chain_text::kept_child_record_unconfirmed(
                    card.hot_seat().expect("a hot seat, above"),
                    letter_char(entry.parent),
                    &entry.child_ref().text(),
                    id,
                ),
            ));
        }
````
````

(The ANCHOR is today's `hotrun.rs:735-738`. `Failure` and `letter_char`
are already imported there (`hotrun.rs:16,29`). `hist.successor_keeps`
comes from H1, and the text from R42.)

**(5) Edit R42** (`chain_text.rs`, append). Insert right after
`kept_child_unconfirmed`:

````rust

/// The `--hot-record` form of [`kept_child_unconfirmed`] (J1 plan Q17 = C;
/// owner ruling 2026-10-15: the remedy runs as printed): the card a room
/// successor replaces has no real fingerprint and no key at its hot seat,
/// so no record can confirm its child: `h` the hot seat, `p` `<P>`,
/// `child` "<P>/<len>/<j>", `id` the predecessor's set id.
pub fn kept_child_record_unconfirmed(h: u8, p: char, child: &str, id: &str) -> String {
    format!(
        "seat @{h}'s hot child {child} cannot be confirmed from its record: set {id}, the card this successor replaces, has no fingerprint or key at seat @{h}, so a room successor cannot keep that child from `--hot-record`: add `--replace @{h}` for a new child, drop `--hot-record`, `--hot-key`, `--hot-parent-passphrase` and `--hot-parent-fp`, give seed {p} in `--seeds`, and give every card of another set that holds a child of {p} as `--sibling`: the new child must sit above that set's children too"
    )
}
````

**(6) Edit R53 (TRACE).** Its WITH row gains, before `| P | FJ1 |`:

````
; (J1 plan Q17 = C) the same successor with the kept child's record in place of `--seeds "<E words>"`: `--hot-record E/24/0=<Y0 word 1> --hot-key` the five records of `fj1_common::hot_key_records(&Y0, "m/270028'/1'/34'")` `--hot-parent-passphrase no`, the same roles, + tip: exit 1, no stderr line begins "is set " or "mr: `--hot-key` has no record at", and a stderr line is exactly "mr: seat @2's hot child E/24/0 cannot be confirmed from its record: set <idHSP>, the card this successor replaces, has no fingerprint or key at seat @2, so a room successor cannot keep that child from `--hot-record`: add `--replace @2` for a new child, drop `--hot-record`, `--hot-key`, `--hot-parent-passphrase` and `--hot-parent-fp`, give seed E in `--seeds`, and give every card of another set that holds a child of E as `--sibling`: the new child must sit above that set's children too"; run as it says (`--replace @2` added, the three record flags given dropped, `--seeds "<E words>"` given: the Q8 remedy run above), stdin the device name: exit 0, and the decoded card's hot entry is E/24/1
````

The step H rows table cell for that row gets: `Q17 leg: Y0 =
fj1_common::child(&seed('E', NO_SEAT), 0); <Y0 word 1> = Y0.word1();
records = hot_key_records(&Y0, "m/270028'/1'/34'") (HSP's hot seat @2 at
round 1); <idHSP> = hsp.set_id; the remedy run is the Q8 leg's own`.

**(7) FOLLOWUPS `mr-fold-j1-plan-decided-gaps`, the Q8 line.** Replace
`; its `--hot-record` form is open (plan Q17).` with:

````
; its `--hot-record` form (Q17, C) is refused before `--hot-key` is asked for that card's hot-seat path, with `chain_text::kept_child_record_unconfirmed`, whose remedy is the same new child with seed <P> in `--seeds` and every record flag dropped.
````

**Sonnet-proof cases:**

| Predecessor at its hot seat | Route | Outcome |
|---|---|---|
| no real FP, no key (HSP) | `--hot-record` | H11: exit 1, the text above (row R53, Q17 leg) |
| no real FP, no key (HSP) | seed `--seeds` | H2b (row R53, unchanged) |
| no real FP, key (Pubkeys) | `--hot-record` | (d) asks for the record at its path (today's text); with it, `card_holds` confirms. No row (no fixture) |
| real FP (HS) | either | unchanged (R55) |
| a `--sibling` `--hot-on` card | `--hot-record` | unchanged (`successor_keeps` is not its id) |

---

## Machine checks run

- **Probe** (a temporary `#[test]` in `b1_items.rs`, then
  `git checkout`): NT's blocks as a first card at the fixture tip
  (`root_fixtures::tip_args`, the one fj1 uses).
  - `--horizon 20` → "horizon: 20 years: the heir's default scan covers
    epochs 0 … 23 (48 descriptors, about 68 s)".
  - `--horizon 25` → "… epochs 0 … 29 (60 descriptors, about 70 s)".
  - No `--horizon` → 0 "horizon:" lines.
  - N's blocks with `--horizon 20` → exit 1, "mr: `--horizon`: this card
    has no epoch axis, so no e_hi to move (§3)".
- **Compile check** (a temporary `crates/mr-codec/examples/` file, then
  deleted). Both text functions; Q16's horizon match with real
  `mr_codec::card::Card` (`header.horizon`, `digest().to_hex()`) and
  stubbed `ChainRun`/`Kind`/`Failure`; H11's body with the real
  `mr_codec::history::HistoryCard` (`xpubs`, `child`, `hot_seat()`,
  `child_ref().text()`) and `letter_char`.
  - `cargo run --locked -p mr-codec --example …` built and printed both
    texts, as in R38 and R53 above.
  - A clippy run of the example could not be reached, because
    `cargo clippy -p mr-codec` fails on the library at this shell's
    toolchain (clippy 1.98, `large_enum_variant`, which predates this
    change).
- **H11's ANCHOR** occurs exactly once in `crates/mr-cli/src/create/hotrun.rs`
  (Python `str.count` = 1).
- **Clap** (`target/debug/mr`, built at `eb0092dc`):
  - `--hot-parent-passphrase no` without `--hot-record` → exit 2, "the
    following required arguments were not provided: --hot-child … --hot-key …".
  - `--hot-parent-fp 8d8cd58a` without it → the same.
  - `--hot-record E/24/0=… --hot-parent-passphrase no` without
    `--hot-key` → exit 2.
  - `--hot-key` has `requires = "hot_record"` (`create.rs:253`).
  - `--supersedes` is unbuilt (exit 2, "unexpected argument"), so no
    successor command could run.
  - Q16's printed remedy names no flag (it edits the `--shapes` file), so
    it has no clap surface. Q17's remedy command is exactly R53's
    remedy run (`--replace` with `--room` and no clap conflict: Q8's
    answer, measured there).
- **Tree:** `git status --short` is empty except this report.

**Not measured (needs J1 code):**
- every successor run in the new legs;
- that nothing in steps S and H refuses R53's record command before H11
  (by reading: (c) `check_tried` has no tried children, and H4's SameChild
  path calls `hotrun::plan` as today);
- that roles `alice=creator:B,D,E` are accepted with E given only as a
  record (`pr45_build.rs:244-275` does the same for a seatless-parent
  record run);
- the carry-over leg's guardrails at 20 years on `s_(&nt)`.

## Confidence

- Q16, A1 and B1: high on the design (spec-literal, no spec change). The
  legs' expected values are measured on first cards with the same blocks
  and tip. B1 compiles.
- Q17: high on why (d) and not the arm (read from `hotrun.rs:729-743`
  and `hotrecord.rs:545-564`, 277-280), and on the flag-drop wording
  (measured). Medium on the row's first run reaching H11 unrefused.
