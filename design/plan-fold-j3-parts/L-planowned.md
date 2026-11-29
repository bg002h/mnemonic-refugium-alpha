# Section L: plan-owned text (TRACE, FOLLOWUPS)

Section L adds **no new TRACE row** and no spec edit. It gives one TRACE
leg (M-10's fix text, for O's row) and six FOLLOWUPS disposition lines,
each as a `planowned.py` call (`rep` / `rep_in_entry`, each anchor
checked to occur once against `2abac883`). Suggested place: a function
`part_l()` in `planowned.py`.

## TRACE: M-10's leg in `fj3_out_at49_at50_at51` (row author O, home G)

`mr-fold-j3-spec-r1-deferred-minors` M-10's fix text asks for "HN
`signer@0 --held @1` [in] `fj3_out_at49_at50_at51`, with no AT50 line for
@2". Step L decides "named" within the spec (`Analysis::named`: the seats
an item's seed fills, so the hot seat when the item names the hot
parent's seed; measured on HN `signer@0 --held @1`: `named` = {@0, @2}
and `T_c` = {@0, @2}); this leg pins the input the row's HN `signer@1`
leg does not (lesson (a)). The quote is unchanged.

```python
def part_l():
    rep(TRACE,
        'HN, `signer@1 --held @0`: "seat @2 (hot): assumed safe, since you did not name it" | O | FJ3 | fj3_out_at49_at50_at51 | |',
        'HN, `signer@1 --held @0`: "seat @2 (hot): assumed safe, since you did not name it"; HN, `signer@0 --held @1` (the item names the hot parent B, so it names the hot seat too: FOLLOWUPS `mr-fold-j3-spec-r1-deferred-minors` M-10): no line starts "seat @2 (hot)" (AT50 prints no line for the hot seat; AT47\'s own "seat @2 is the hot seat …" line is not AT50\'s) | O | FJ3 | fj3_out_at49_at50_at51 | |')
```

## FOLLOWUPS dispositions (the deferred minors assigned to L)

```python
    rep_in_entry("mr-fold-j3-spec-r1-deferred-minors",
        '  - M-6 (SPEC L23122, L23137: a relative time lock under one day prints "0 days"): the J3 plan.',
        '  - M-6 (SPEC L23122, L23137: a relative time lock under one day prints "0 days"): the J3 plan. J3 plan step L: stays Minor; the spec\'s rounding is built as written (`lost::Rel::Time`\'s `days`, ⌊v · 512 / 86,400⌋, 0 under one day); the line errs toward urgency (every deposit is spendable within the day), no command or card is wrong; owning phase the wording review.')
    rep_in_entry("mr-fold-j3-spec-r1-deferred-minors",
        '  - M-10 (SPEC L22926-22927: "named" reaches the hot seat only through the "fills" rule; row `fj3_out_at49_at50_at51` case HN `signer@0 --held @1`): the J3 plan.',
        '  - M-10 (SPEC L22926-22927: "named" reaches the hot seat only through the "fills" rule; row `fj3_out_at49_at50_at51` case HN `signer@0 --held @1`): the J3 plan. J3 plan step L: decided within the spec (`lost::Analysis::named` reads the "fills" rule, which adds the hot seat for an item naming the hot parent\'s seed); the HN `signer@0 --held @1` leg is added to `fj3_out_at49_at50_at51` (plan-owned TRACE edit); the spec sentence\'s spelling-out stays a wording item.')
    rep_in_entry("mr-fold-j3-spec-r1-deferred-minors",
        '--held @2` gives a needless H-N successor): the J3 plan.',
        '--held @2` gives a needless H-N successor): the J3 plan. J3 plan step L: stays Minor; built as written (`lost::Analysis::at43_seats` and `replaced` hold `@<h>` when the seatless parent\'s ms1 plate and signer are destroyed, whatever `--held`); it fails toward a needless successor whose command runs, and needs a seatless hot parent and both its carriers destroyed while someone holds the hot child.')
    rep_in_entry("mr-fold-j3-spec-r2-deferred-minors",
        'follows `member --for-spend`, pre-J3): the J3 plan.',
        'follows `member --for-spend`, pre-J3): the J3 plan. J3 plan step L: stays Minor; built as written (`lost::slot_epochs` and the openings read a lock as reached when its value is at most the tip\'s, as `member --for-spend`); one block at the boundary of a time lock.')
    rep_in_entry("mr-fold-j3-root-made-hot-only-parent",
        '- **Owning phase:** the fold J J3 plan.',
        '- **Owning phase:** the fold J J3 plan. J3 plan step L: stays Minor (widened by r1 M-12 to every seatless hot parent; built as written, `lost::SeedAnalysis::held` reads only seats it fills other than the hot seat); it fails toward a needless successor; re-owned to the wording review.')
    rep_in_entry("mr-fold-j3-held-merge-other-holder",
        '- **Owning phase:** the fold J J3 plan.',
        '- **Owning phase:** the fold J J3 plan. J3 plan step L: stays Minor; built as written (`--held` is one list, `lost::CardAnalysis::runner`); the gone count is right, only "you" in AT37, AT48 and AT50 addresses the union; re-owned to the wording review.')
```
