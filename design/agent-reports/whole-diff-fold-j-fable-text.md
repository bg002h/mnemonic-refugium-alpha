fable text: 0C/0I/2M/1N

# Fable whole-diff review of fold J (J1+J2+J3), slice `text`

Brief: `coordinator/briefs/whole-diff-fold-j-fable.md`. Range `29d99ab8..cae95c26`.
Binary: `mr 0.1.0-dev (cae95c26)` in the shared worktree. Probes in
`target/review-text/` (fixture dumps, `t*.sh`, `T*.out/err`). Manual at
toolkit `origin/master:docs/manual/src/40-cli-reference/45-mr.md`.

## Progress

- [x] read the slice's diff: chain_text.rs, kits.rs, handout.rs, render.rs, error.rs, fold_j_pages.in, root_procedures.in, procedure.rs
- [x] manual chapter vs binary: `mr procedure` list and all 13 fold-J pages compared mechanically (`mancheck.py`, difflib): list and every page identical, word for word; `mr procedure` flags table matches `--help`; the J3 "Loss and theft" and "Kit notes" sections agree with the texts the binary printed (AT72 in the creator kit of a later card, AT52 in co-signer kits, AT73 in every kit)
- [x] mixed chain built and run (probe test `zz_probe.rs` in a private worktree, since removed): RB (J2 root first card, root FX5 makes B at @0; C, D ordinary co-signers) -> ADD (J1 ordinary addendum adding heir G at @3, no `--root`, `--root-letters B`) -> SUC (J1 successor replacing @1 C->K, every card given, `--root-letters B`, `--hot-cold-seed`) -> J3 `lost-or-stolen` on the chain: `root`, `signer@0`, `signer@1` (live and retired positional), `ms1@3`, `--destroyed root`, `root` without letters
- [x] printed commands run as printed on that chain (all exit 0 unless noted):
  - AT5 co-signer registration from SUC's carol kit, with `--card RB --card ADD`, K's words, carol's RB plates and SUC seat checks (T2)
  - co-signer page / AT53 `mr verify NEW_CARD --card … --seeds … --keys … seat-checks` for carol on SUC (T4): both cards "belong to your set", seat @1 (K) still live
  - heir page step 1 `mr export` with every card for gina (T5): live/retired/carried lines right; bag-label form without `--card` (T1, see M-2)
  - heir page step 3 `mr member ADD --card RB --card SUC … --for-spend` for gina (T5b): DESTINATION rule and the "if you are an heir spending after the owner" line printed
  - first-steps `mr lost-or-stolen` with the addendum positional (seat only it has) (T8)
  - SUC's "before you engrave … run `mr child --check … --card … --card …`" with the root plate typed (T9f): "this root makes letters B … matched", exit 0
  - "Replacing a seat" step: `--supersedes` without the replaced key prints "seat @1 (letter K): export its key at m/270028'/1'/33'" (T9c); "Adding a person" step 2: `--addendum-to` without the new key prints the path in its refusal (T9b)
  - AT47's `mr create --supersedes … --replace @0 --keys @0=KEY --word1 @0=WORD1 …` from the `root` triage: literal run refuses for the tip, then for kept seat @1's key (T6a/T6b); the `…` and its consent gloss are the spec's (settled; `fj3_at47_*_runs` complete it the same way). The "new root's children" variant refused my root (it makes E and F; F unused): correct, fail-closed (T7)
- [x] findings below

## Findings

No Critical, no Important. Every printed command I could reach on the mixed
chain ran as printed or failed closed naming the next missing input; the
manual's `mr procedure` pages are byte-identical to the binary's.

### M-1 [cross J1×J2] new-kit ms1 line names the creator's root-made seed

`crates/mr-codec/src/kits.rs` `new_kit_part` (spec §5d L21920-21923 rule
followed literally). On ADD and SUC, alice's (creator) kit sheet prints
`if this kit is new to this set: ms1 plates: seed B`, B being the seed root 1
made; RB's own alice kit has `ms1 plates: none` and `root plates: root 1`,
and "Where each item is stored" says "ms1 plates: none for the letters a
root made (the root plate stands in for them)", "engrave nothing else …:
no ms1 plate of a root child". A reader rebuilding the creator's kit is told
to mint a plate the root design says not to make. Holders other than the
creator do keep ms1 plates of root-made seeds (RJ3H's bob kit lists seed D,
seed G), so the line is wrong only for letters in `--root-letters` that the
creator role lists. Fix: in `new_kit_part`, drop from `part_ms1` each seed
whose letter is root-made (the run's root letters) when `r.role ==
Role::Creator`; spec text L21920 gains "other than a root-made seed of the
creator's". Minor: no command fails, nothing spends wrong, and the path needs a
root-made creator seed on a later card plus a creator kit built new.

### M-2 [cross J1, spec-settled] heir bag label on a later card omits the chain

SUC's gina bag label prints `mr export MR1_CARD --network testnet --seeds
"THEIR_OWN_SEED" --keys THEIR_KIT_MK1_PLATES THEIR_KIT_SEAT_CHECKS --height
HEIGHT --time TIME` with no `--card`. Run as printed on SUC alone (T1) it exits
0, names SUC live and scans nothing of RB or ADD, with no warning that SUC
names a predecessor; spec L21092 ("a card read alone is its own live chain")
and L21777 (a sealed heir's kit "carries AT1 or AT2 and AT54 only") decide
this, and the heir page tells her to give every card. Recorded for the
spec's next pass: the label could carry `--card` for each card in the bag.

### N-1 [J3] lost-branch advice for a root-made seat is generic

`lost-or-stolen signer@0 --root-letters B` prints "restore a new signer from
B's ms1 plate, or, if a root made B (…), from the root plate": the run knows
B is root-made and that the creator holds no ms1 plate of it. Harmless.

## Deferred minors re-graded

None of the open `deferred-minor` items in `design/FOLLOWUPS.md` touched a
text I measured differently; nothing re-graded to C or I.
