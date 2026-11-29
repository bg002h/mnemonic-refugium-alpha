# Fact-check: `mr export` scans a later shape at epoch 0 only when shape 0 has no epoch axis

Tree: `29d99ab8` (origin/master, `git rev-parse --short HEAD`), built with `cargo build --locked`. Read-only on product code; this file is the only change. Signet seeds only.

## 1. Verdict: CONFIRMED at 29d99ab8

**Fixture (built by hand, not an existing test card).** Two shapes over seats @0 and @1, shape 0 with no delta (no epoch axis), shape 1 with `delta-blocks 52560`.

Shapes file:

    template wsh(or_d(pk(@0),and_v(v:pkh(@1),older(52560))))
    slots none

    template wsh(or_d(pk(@0),and_v(v:pkh(@1),after(1260000))))
    delta-blocks 52560
    slots none

Seeds: "abandon x11 about" (letter A) and "legal winner thank year wave sausage worth useful legal winner thank yellow" (letter H). The keys are their `[fp/270028'/1'/i']tpub` records at m/270028'/1'/0' and /1'. Tip was `--height 1000000 --time 1900000000`.

`create` (`--accept-tip`, `--role alice=creator:A,H --role bob=heir:H --seat-map A,H`) exits 0. It prints, per shape:

    shape 0 (id 6cb51e4e) ... the heir's default scan: epoch 0 only (this card has no epoch axis), 2 descriptors for 1 slot
    shape 1 (id c34ab4d0) ... the heir's default scan (horizon 10 years): epochs 0 … 7, 16 descriptors for 1 slot, about 63 s

So `create` tells the owner that the heir's scan covers shape 1 at epochs 0 … 7.

`mr address` on shape 1, epoch 3, run on the same card strings (C1 C2) with `--seeds "<the two seeds>"`:

    mr address C1 C2 --network signet --seeds "$SEEDS" --shape 1 --epoch 3 --slot 0 --index 0 --height 1000000 --time 1900000000 --accept-tip
    exit 0
    member (3, 0): chain 110, receive chain; shape 1 (id c34ab4d0)
    address (receive, index 0, shape 1 (id c34ab4d0)): tb1qmun7ujff0u6ppahwdxstqpynjvkh0wlzqa0r9zys9r6f9w4ncxaskx34cl

`mr export` of the same card, default scan (`--height 1000000 --time 1900000000`, no `--epochs`), exits 0:

    epochs 0 … 0 (this card has no epoch axis)
    member (0, 0) [card 42c8f3dd]: chain 0, change chain 1; ... shape 0 (id 6cb51e4e)
    member (0, 0) [card 42c8f3dd]: chain 2, change chain 3; ... shape 1 (id c34ab4d0)
    this run: 4 descriptors ...

Shape 1 gets only member (0, 0), chains 2 and 3. Epoch 3 is chain 110, so it is never scanned. The same output ends with "the exhaustive range is epochs 0 … 0 (`--exhaustive`)".

No flag reaches shape 1's later epochs:

- `--exhaustive` prints `epochs 0 … 0 (this card has no epoch axis)` and exports the same 2 members.
- `--epochs 3..3` and `--epochs 0..5` exit 1 with `mr: this card has no epoch axis: its only epoch is 0; use --epochs 0..0`.

Control: the same two shapes swapped (shape 0 with the axis, shape 1 without). Default export prints `epochs 0 … 7 (the default scan ...)`, exports shape 0 at members (0,0) … (7,0), and shape 1 at (0,0) only. That is correct, since shape 1 has no axis.

## 2. Code location and mechanism

`crates/mr-cli/src/export.rs:1065` and `:1144`.

The card's range is decided by shape 0's evaluator alone (`ev` is the run's card-level evaluator, shape 0):

    1065  let axis = ev.axis().has_axis();
    1067  let (range, lo, hi) = if !axis {
    ...       (Range::Epochless, 0, 0)

The later-shape loop then derives each later shape's end from that card-level `range` (`:1140-1149`):

    for k in 1..card.shape_count() {
        let sev = card.shape(k)?.evaluator();
        let slast = sev.set_last_valid_epoch().unwrap_or(0);
        let shi = match &range {
            Range::Epochless => 0,                       // :1144
            Range::Epochs | Range::Exhaustive => hi.min(slast).max(lo),
            Range::Default { horizon, .. } => guard::e_hi(sev, tip.expect(...), *horizon),
        };

When shape 0 has no axis, `range` is `Epochless` and `shi = 0` for every later shape, whatever `sev`'s own axis is. The `Default` arm calls `guard::e_hi(sev, ...)`, so a later shape's own e_hi is only reached when shape 0 has an axis.

Three more places treat "the card" as "shape 0":

- `:1068-1073`: `--epochs` other than 0..0 is refused with "this card has no epoch axis" (decided by shape 0).
- `:813`: the tip-required check uses `c.card.evaluator().axis().has_axis()` (shape 0), so the tip is not required for this card.
- `:1144`: the line above.

## 3. What the spec says

The spec decides the default-scan behaviour, so this is a **build defect**, not a ruling gap.

- `design/SPEC_refugium_mr1.md:11206-11207` (§3 *Shapes*, Verbs): "`export` scans every shape's members, and its recovery ranges run per shape (on a set with addenda, each up to one set-wide e_hi, §7 *Recovery*)".
- `:13327-13328` (§5): "Each shape has its own deltas, anchors and deadline functions over the one epoch e, and §5a and §5b apply per shape."
- `:31666-31670` (§7 *Recovery*): "The recovery ranges still run per shape: each shape's default scan is epochs 0 … the set-wide e_hi, capped at that shape's own last valid epoch, so a shape with no epoch axis still scans epoch 0 only. A set without an addendum among the cards given keeps each shape's own e_hi, as above." (Written for the addendum case, but it states the per-shape rule, and the "no epoch axis ... epoch 0 only" clause is conditioned on the shape's own axis.)
- Default definition, :31632: "every slot of epochs 0 … e_hi", with e_k from "each kind k whose delta the header carries".

Residual silence, to settle in a fix and not blocking the verdict. The spec says for the tip group (`:30862-30864`) "required for a card with an epoch axis, and optional for an epoch-less card (§5), where it defaults to `--epochs 0..0`" and at `:13407` "A card whose header carries no delta". For a mixed card (shape 0 epoch-less, shape k with an axis) it does not say in words whether the tip is required or how `--epochs a..b` and `--exhaustive` apply. Two things point to "mixed card counts as having an axis": the per-shape delta text at 13327, and the already-built `create` checklist, whose test `fi_final_checklist_migrate_on_spend_any_shape` says "a card whose shape 1 has an epoch axis does, though shape 0 has none". `create` already computes shape 1's e_hi (the `epochs 0 … 7` line above), so the owner and the heir are told different ranges today. A fix should make the tip requirement and the `--epochs` refusal follow the same rule. I would call that a build reading, not an owner ruling.

## 4. Since when

- `bd90dfaf` (2026-09-29, "M12 S1 GREEN: mr export's range forms ...") introduced the card-level `axis`/`Range::Epochless` decision from shape 0 (`:1065`), the `--epochs` refusal and the tip check at `:813`.
- `c549301b` (2026-10-07, bg, "wip: fi4 verify per shape, export per shape, to this shape (tests red)") added the per-shape loop with `Range::Epochless => 0` (git blame on `:1135-1149`). It arrived on master through PR #75 (`0cd11ab7`, fold I build, merged 2026-10-10). Spec text for per-shape ranges is from the fold I spec commit `0d8a1d3f` (2026-10-07).
- So the wrong arm has been there since fold I (PR #75). PR #94 (J1 plan, `29d99ab8`) changed no code here. The spec sentence "a shape with no epoch axis still scans epoch 0 only" at :31668 was added later (`eba86fb9`, 2026-10-14, J1 plan Q15) and describes the other direction.

## 5. Does a test pin the wrong behaviour?

Not found. No test I could find runs `mr export` on a mixed card (shape 0 epoch-less, a later shape with an axis).

- `fi_shapes_export_every_shape_ranges_per_shape` (`crates/mr-cli/tests/fi4_shapes.rs:1003`) uses J4d, where both shapes have `delta-blocks 52560`.
- `b1_items.rs:299` and `:313` build mixed or axis-first cards, but only for `create` output.
- `fi_final_checklist_migrate_on_spend_any_shape` (`fi_final.rs:288`) builds the mixed card but only checks `create` text.
- `jf3_items.rs:2706` pins "epoch 0 only" for one-shape epoch-less cards.

I did not run the suite and did not grep every test file for `export` over mixed cards, so this is a "none found" with the above grep/inspection, not a proof. A fix would probably need no existing test changed, but would need a new RED row.

Scratch artefacts (shapes files, helper `xpub.py`, outputs) are in the session scratchpad, not the repo.
