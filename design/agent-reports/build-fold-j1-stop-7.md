# Build fold J slice J1: stop 7 (step K, edits K1 and K2 do not apply)

Written by the implementer at step 9 (GREEN K), before any K code. Step X is
closed (`66b7037b`, pushed): `3931 tests run: 3913 passed, 18 failed, 34
skipped`, `step-ok`, `repin-check: OK`; the 18 failures are K (8) and P (10)
rows. The STOP 6 rulings are applied (`f0095c89`, `8d805eab`, `48aeede2`).

## The question

`python3 scripts/plan-edits.py design/PLAN_build_fold-j1.md --step K` (and
`--check`) at head `66b7037b`:

```
K1 crates/mr-codec/src/kits.rs: FAIL: its find block occurs 0 times, not once
K2 crates/mr-codec/src/kits.rs: FAIL: its find block occurs 0 times, not once
K3 crates/mr-codec/src/kits.rs: OK (replace)
K4 crates/mr-codec/src/kits.rs: OK (replace)
plan-edits: 2 of 4 edit(s) of step K cannot apply; nothing written
```

Plan lines: step 9 "The step's edit blocks" ("If an earlier step (A's
kit-sheet part, X's seating) edits the same lines of `kits.rs`, the lead
re-anchors K1-K4 when merging (STOP for the implementer if `--step K --check`
reports a FAIL)"); plan section 6 item 1 ("an edit that does not apply").

## Measurements

Step A (`318d21c9`, WIP GREEN A) added five fields to `KitCard` after
`more_shapes` (`chain_hot`, `addendum_seats`, `shape0_map`, `unused`,
`later`; `kits.rs:791-806`) and the same five initialisers to `KitCard::new`
(after `more_shapes: Vec::new(),`, `kits.rs:1086-1091`). K1's find block ends
`pub more_shapes: Vec<KitShape<'a>>,\n}`, and K2's ends `more_shapes:
Vec::new(),\n        }\n    }`; neither matches, because `more_shapes` is no
longer the last field.

## Options (no choice made)

1. Re-anchor K1 and K2 to the current last field: K1's four new fields
   (`room_line`, `newer_card_notes`, `addendum`, `at5_lines`, with the plan's
   doc comments, unchanged) are appended after `pub later: Option<LaterKits>,`
   and before the struct's closing brace; K2's four initialisers
   (`room_line: None, newer_card_notes: false, addendum: false, at5_lines:
   Vec::new(),`) after `later: None,`. K3 and K4 apply as written. Nothing
   else changes.
2. Another placement of the four fields (for example directly after
   `more_shapes`).
3. Edit the plan's K1/K2 blocks in `design/PLAN_build_fold-j1.md` instead.

Not yet examined: K.4 and K.5's prose against the current `create.rs`,
`chainrun.rs` and `kits.rs` (`chainrun::{chain_cards, at5_lines}` exist at
`chainrun.rs:194` and `:1294`; `chain::room_line` at `chain.rs:463`;
`RemintChain` does not exist yet). Any further drift found there will be a
further stop.
