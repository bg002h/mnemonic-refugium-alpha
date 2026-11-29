# Review r5 (scoped): "Build readings of fold I (spec PR 74)", r4 fold (commit 4a0400ec)

Reviewer: re-review agent, 2026-10-11. Scope: `git diff b88b13e8 4a0400ec`
against `fold-I-readings-r4.md` (R4-M1, R4-M2, R4-M3, R4-N1). Citation
remap, trace-quote-check, spec-reading tests and the unused-name check were
machine-verified by the controller and not redone. Code read at the current
tree (`crates/` unchanged).

## What was checked

- **Diff, `L####` masked.** The spec changes are two hunks: item (4)
  (`SPEC:9370-9376`) and item (8) (`SPEC:9384-9390`). FOLLOWUPS changes
  three lines: the `Where` line, the (4) and (8) lines, and the review-r4
  line in `mr-fold-i-deferred-minors`' list (now "folded"). Nothing else.
- **R4-N1 (stream), applied.** Spec (4) and FOLLOWUPS (4) both now read
  "prints on stdout its "address (receive, index 0, shape <k> (id <x_k>)): "
  line". Code: `address.rs:260-265` pushes the line with `r.line(...)`, and
  `common.rs:663-665` puts it in `self.out` (stdout). `prefix_out_from`
  (`common.rs:654-660`) skips any line holding the label, so the line stays
  unprefixed. The claim is right.
- **R4-M1 (file and names), applied.** Spec (8) names `fi10_pointer.rs`
  and the five names `fi_root_report_seats_lines_{j1, mask_b,
  k1_two_roots, j3b, j3b_no_seat_shape}` for (a) to (e). FOLLOWUPS `Where`
  now lists `tests/fi10_pointer.rs`, and FOLLOWUPS (8) says "in
  `fi10_pointer.rs` under the names it gives". `run_main` is a private fn
  in that same file (`fi10_pointer.rs:120`), so a row in that file calls it
  directly. The file is already in `all.rs` (it exists), so no `#[path]`
  line is owed. `FX4` and `j1`/`j3b` are not in the file's `use` list
  (`:23-25`); adding them is mechanical, not a choice.
- **R4-M2 (gloss), applied and accurate.** The new gloss, "every key as
  `keys_from_children` makes it: a root's child for a mask letter, else the
  owner's own seed", matches `root_fixtures/mod.rs:320-350`: a letter in a
  root's mask gets the root's child, any other lettered seat gets
  `own_seed`, and the hot seat takes none. None of the five seat maps
  (`B,D`, `B,C,E,D,F,H,G`, `B,C,E,F,H,D,G`, `B,C,H,D,E,F,G`) has a hot
  seat, so the omission of "the hot seat takes none" changes nothing. Row
  (b)'s "Bob's D his own seed" is now consistent with the gloss (FX5 is
  {B}).
- **`run_main` as described.** `fi10_pointer.rs:120-125`:
  `keys_from_children(Network::Main, pass)`, `run_keys` with
  `create_args("main", true)`, then `code(&o, 0)`. So "mainnet, no
  passphrase, exit 0" is accurate when called with `pass = ""`. Row (b)
  must be built from `j1()` with `roots = [&FX5]` and the stated roles,
  not through `j1x(MaskBOnly(cause))` as is, because that variant takes a
  `Cause` and `keys_for` bakes in the cause's passphrase or network; but
  `run_main` re-runs `keys_from_children(Main, "")` and overwrites the
  keys, so either route yields the same run. No outcome depends on the
  choice.
- **R4-M3 (stray lines), applied and satisfiable.** Spec (8): "and that no
  other stdout line holds " makes seat"". The substring is only in the
  five rows' lines: grep finds no " makes seat" in the spec outside item
  (8) and §7's seat-line forms, none in `crates/*/src` or `crates/*/tests`.
  The other report lines (the "children alone spend" line, the one-root
  line, "has now made letters", the kit lines) do not contain it, so a
  correct build passes; a duplicated block or a stray line fails. The
  leading space matches the start of every seats line ("root 1 makes
  seat..." and "shape 0: root 1 makes seat...").
- **Spec against FOLLOWUPS, (4) and (8).** (4): identical but for the
  spec's "<x_k> being shape k's display id" and "(all three runs exit 0 at
  `0cd11ab7`)", which FOLLOWUPS omitted before this fold too. (8): FOLLOWUPS
  points to the spec's rows, now with the same file, names and stray-line
  clause. No contradiction. FOLLOWUPS (8) does not repeat the spec's
  `run_main` clause (mainnet, no passphrase, exit 0, next line is "root 1
  is on no signer"); it defers to the spec for it, as before.
- **Placement text.** The block's place in spec §7 (first "root <n> is on no
  signer" line, same stream) and item (8)'s "next line is "root 1 is on no
  signer: …"" name the same line; unchanged by this fold.

## Critical / Important

None.

## Minor

None.

## Nits

None.

C / I / M / N: 0 / 0 / 0 / 0
