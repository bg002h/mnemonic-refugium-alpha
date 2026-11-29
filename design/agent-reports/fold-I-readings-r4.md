# Review r4 (scoped): "Build readings of fold I (spec PR 74)", r3 fold (commit 76bb0949)

Reviewer: adversarial re-review agent, 2026-10-11. Scope: R3-I1, R3-I2
and R3-I3 (`fold-I-readings-r3.md`) as folded by `76bb0949`; any new
Critical or Important that `git diff 4b3f111b 76bb0949` brings in; and
gaps in the fold's text that leave the implementer a choice. Checked
against the code at `0cd11ab7` (`crates/` is unchanged on this branch).
Each finding is tagged "from the r3 fold (76bb0949)" or "pre-existing".

## What was checked

- **Changed regions.** I masked every `L####` cite in the spec diff and
  compared the hunks. Four hunks change more than a cite:
  - new `SPEC:9370-9378`, item (4);
  - new `SPEC:9382-9402`, item (8);
  - new `SPEC:21766-21767`, the "report's first lines" drop;
  - new `SPEC:21777-21780`, the stream parenthesis.

  This matches the controller's list. I did not re-check the cite
  remap; the controller machine-checked it.
- **Item (4) against `fi4_shapes.rs`.**
  - The names the text uses all exist: `j3_card()` (`:119`), `tip()`
    (`:38`), `x(card, k)` for the display id (`:89-93`), and `verb(…)`,
    which adds `--network testnet` (`:125-134`).
  - `j3_card()` is minted from FX2's testnet children
    (`create_args` → `keys_from_children(N, "")`, `:56-59`). So `--seeds`
    holding FX2's testnet children, no passphrase, fills the seats.
  - `seeds_bd()` (`:47-52`) shows the `--seeds` value form.
  - The address line is `"address ({}, index {}, {}): {addr}"` with
    `shape.label()` (`address.rs:260-265`), via `r.line`, so it goes to
    stdout.
  - `prefix_out_from` (`common.rs:654-660`) leaves any line holding the
    label unprefixed, so the address line starts with "address (".
  - So the text fixes the key source, the flags, the exit status, what
    is asserted and on which streams. One small gap is below (R4-N1).
- **Item (8) against `fi10_pointer.rs` and `root_fixtures/mod.rs`.**
  - `run_main` (`fi10_pointer.rs:120-125`) calls
    `keys_from_children(Network::Main, pass)`, then `run_keys` with
    `create_args("main", true)`, then asserts `code(&o, 0)`. So "mainnet,
    no passphrase, exit 0" is accurate, and the run's arguments are
    fully set by the `Journey`.
  - Fixtures used: `j1()` (`:449-459`), `j3()` and `j3b()` (`:579-597`),
    FX1, FX3, FX4 and FX5 (masks {B,D}, {B,C,D,G,H}, {E,F}, {B}), and
    `J3_SHAPES` (`:572-576`).
  - (b) is exactly `j1x(MaskBOnly)`'s roots and roles (`:512-514`).
  - I re-derived all five expected blocks by hand from the templates'
    `@i` sets and the seat maps. All five match the spec text:
    - (a) {@0, @1};
    - (b) {@0};
    - (c) root 1 {@0, @1, @4, @5, @6}, root 2 {@2, @3};
    - (d) as r3;
    - (e) shape 0 r1 {0, 1, 2, 3}; shape 1 r1 {0, 1, 2, 6}, r2 {4, 5};
      shape 2 r1 {3}, r2 {4, 5}. Root 2 makes no seat of shape 0.
- **(c)'s split template.** The two spans joined with no space give
  `wsh(or_d(multi(3,@0,@1,@2,@3,@4),or_i(and_v(v:pkh(@5),older(52560)),and_v(v:pkh(@6),older(52560)))))`.
  That is the string the controller ran, and its parentheses balance.
  A builder cannot read it two ways.
- **The block's place.** `rootrun::report_lines` (`rootrun.rs:559-570`)
  pushes every root's "on no signer" line first, root 1's first. So
  "the first 'root <n> is on no signer' line" (§7) and "whose next line
  is 'root 1 is on no signer: …'" (item (8)) name the same line, for
  K = 1 and K ≥ 2 and for one root or two. The anchor text is
  `error.rs:502-504`.
- **§7's parenthesis.** The lines it says "stay before the block" do
  print earlier:
  - `ROOT_MODE_FIRST_LINE` at `create.rs:1780`;
  - the bundle lines at `:3826`;
  - the hot child's stdout lines at `:3836-3843`;
  - then `report_lines` at `:3900`.

  The parenthesis is accurate, and "such as" does not claim the list is
  complete.
- **R3-I2's phrase.** The phrase "the report's first lines" is gone
  everywhere. `grep "seats lines"` finds no other placement wording in
  the spec or in FOLLOWUPS.
- **Spec and FOLLOWUPS.** The two texts of (4) agree. FOLLOWUPS leaves
  out only "<x_k> being shape k's display id" and the "(all three runs
  exit 0 …)" note. FOLLOWUPS (8) points to the spec's rows (a)-(e) and
  names their fixtures the same way. The new review-r3 line in
  `mr-fold-i-deferred-minors` restates R3-M1, R3-M2 and R3-N1 faithfully.

## R3 items: status

- **R3-I1: closed.** `SPEC:9370-9378` replaces the `@i=<record>`
  `--keys` with `--seeds` (FX2's children, card-seat order, testnet, no
  passphrase). It asserts exit 0 and the positive address line, then the
  absence of "(id <x_j>)" on both streams. The test now fails on a build
  that refuses or prints another shape's id.
- **R3-I2: closed.** `SPEC:21766-21767` now reads "in the **seats
  lines** (…; their place is below)". The only place left is the anchor,
  and the stream parenthesis (`:21777-21780`) reconciles it with the
  earlier `create` lines.
- **R3-I3: closed.** `SPEC:9382-9402` gives the five rows.
  - Each row has a named fixture and its exact lines.
  - Two-root cases are (c), (d) and (e), so root order is exercised.
  - The place is asserted ("one block whose next line is 'root 1 is on
    no signer: …'").
  - Every seat form is covered: one seat (b), two (a), three or more (c),
    and the K = 3 no-seat case (e).

## Critical / Important

None.

## Minor

- **R4-M1 (from the r3 fold, 76bb0949): the five rows have no file, no
  names, and their helper is private.**
  - Where: `SPEC:9384-9386` and `FOLLOWUPS.md` `mr-fold-i-readings`
    "Where".
  - The spec specifies item (8) through `fi10_pointer.rs`'s `run_main`,
    a private fn (`fi10_pointer.rs:120`). FOLLOWUPS' "Where" lists
    `tests/fi4_shapes.rs` but not `tests/fi10_pointer.rs`.
  - Neither text names the rows' test file or their TRACE row and test
    names. The builder picks a file, either copying `run_main` or
    putting the rows in `fi10_pointer.rs`, and picks the names. No
    behaviour or assertion depends on the choice. Items (6) and (9) leave
    their row names to the build the same way.
  - Fix: add `tests/fi10_pointer.rs` to "Where" and say "(rows in
    `fi10_pointer.rs`)". Optionally give the names, for example
    `fi_root_report_seats_lines_{j1,mask_b,k1_two_roots,j3b,j3b_no_seat_shape}`.
- **R4-M2 (from the r3 fold, 76bb0949): the gloss contradicts row (b).**
  - Where: `SPEC:9385`.
  - The gloss "every key made from the roots' children" is false for
    (b), whose own text says "Bob's D his own seed". FX5's mask is {B},
    and `keys_from_children` gives D `own_seed` (`root_fixtures/mod.rs:336-345`).
  - `run_main` does the right thing, so no outcome changes.
  - Fix: "every key as `keys_from_children` makes it (a root's child
    for a mask letter, else the owner's own seed)".
- **R4-M3 (from the r3 fold, 76bb0949): "exactly … as one block" does
  not say whether the rest of stdout is checked.**
  - Where: `SPEC:9385-9386`.
  - The wording does not say whether stdout may hold another seats line
    outside the block.
  - The natural test takes the N lines just before the anchor and
    compares them. It passes a build that also prints the block, or one
    stray seats line, earlier.
  - Both readings pass a correct build. Only the stronger one catches a
    duplicated block.
  - Fix: append "and no other stdout line holds ' makes seat'".

## Nits

- **R4-N1 (from the r3 fold, 76bb0949): the positive line names no
  stream.**
  - Where: `SPEC:9375-9376`.
  - The text says "prints its 'address (receive, index 0, shape <k> (id
    <x_k>)): ' line" but not on which stream. It is stdout
    (`address.rs:260`, `r.line`). Only the negative assertion names
    stdout and stderr.
  - Fix: "prints on stdout its …".

## Counts by origin

| Severity | Total | From the r3 fold (76bb0949) | Pre-existing |
|---|---|---|---|
| Critical | 0 | 0 | 0 |
| Important | 0 | 0 | 0 |
| Minor | 3 | 3 (R4-M1, R4-M2, R4-M3) | 0 |
| Nit | 1 | 1 (R4-N1) | 0 |

C / I / M / N: 0 / 0 / 3 / 1
