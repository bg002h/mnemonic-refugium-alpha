# J1 build plan: the review r2 fold

Fold author's report. Branch `plan/fold-j1`, base `d2f92840`, fold commit
`a3914662`, deferred minors `084a68e4`. Inputs: the seven r2 slice reports
(`plan-fold-j1-r2-{front,s1-3,s4-6,s7-8,s9-10,s11-13,edits-r}.md`), the r2
brief's Settled list, and the owner rulings of 2026-10-15 ("Agree"): R4
(front I-1), R5 (s9-10 I-2), R6 (s1-3 I-1), and the narrow fix for s4-6 I-3.

**Outcome.** All 13 unique Importants are folded (0 Criticals; edits-r I-1 =
s4-6 I-1, STOP 1). None failed to reproduce. Counts are unchanged: FJ1 rows
194, TRACE Total 3248, edit blocks L1 D31 R44 E8 U1 W31 C10 A18 S1 H9 V16
K4 P15 B43 M2 T13, §4.2 per step unchanged. The gate is green. 40 Minor and
Nit items are filed as 39 `deferred-minor` lines. Two points need the owner
(STOP, below).

## Per finding

"Verified" means re-measured where it can run, otherwise re-read in the code
at `53113fef` with every edit block applied (scratch worktree
`/scratch/code/shibboleth/scratch-j1-r2-fold`, removed).

| Finding | Verified (evidence) | Resolution |
|---|---|---|
| **front I-1** (two `--room` remedies) | Yes: `room: Option<u16>` (value required, create.rs:79-80); `--shapes` `conflicts_with_all` template, template_preset, slots, preset, epochs, delta_*, anchor_*, own_wallet (create.rs:75), so keeping the named flag beside `--shapes` is a clap conflict. | **R4.** Spec and `chain_text`: `no_path_convention` reads "give `--room 16 --shapes <file>` (<file> every shape you keep, in card seats; 16 keeps the default room)"; `carry_over_flag` reads "drop it, or give `--room 16 --shapes <file>` in its place for a room successor (a full move; <file> every shape you keep, in card seats)". "In its place" is needed because `--shapes` conflicts with every named flag but `--horizon`. TRACE rows `fj1_succ_no_path_convention_then_runs` (run as printed) and `fj1_succ_carry_over_shape_flags_usage` (both remedies run: the flag dropped; `--room 16 --shapes` N's file with keys at round 1) were edited directly, since no R edit FINDs them; step S's cell gives the second run's exact vector. No TRACE quote column holds the changed text: the allowlist is unchanged (0 rows stranded). §3.3's row and FOLLOWUPS r1/r2 M-9 are annotated. |
| **front I-2** (R51 "as printed" vs adapted legs) | Yes: create.rs:2671-2690 refuses a given hot-seat key that is not the derived child's ("… drop its `--keys`"), so remedy (a) with `@2=<X0rec>` kept fails as printed. edits-r traced (c) with X0's record at m/270028'/1'/34' through the same comparison: it passes. | The reviewer's option 1, under R3 ("AT84 runnable"): AT84's first remedy reads "add `--replace @<h>` for a new child, with no `--keys` value at @<h> (always, …)" in the spec, `chain_text::at84` and R51's WITH. R51 names both adapted legs; the cell's (a) drops `@2=` as the text now says; (c) gives `@2=` `record_at(&hot_children().0, 2, 1)` instead of dropping it. Step H's author note and "Not covered" are updated; FOLLOWUPS s4-6 r1 M-6 is closed. See STOP 1. |
| **s1-3 I-1** (a card given twice) | Yes, measured: with the dedupe disabled in the built C5, `[N, N]` is Err "card f795… names no card given …"; `[A, N, A]` gives AT74's overlap (σ_base 2 vs next slot 3) and check 3; `[S, N, S]` gives AT7 naming 82436f12… twice. | **R6.** D115's `Chain` gains `dup: Vec<Option<usize>>`, `live_bases()` skips copies, and `pub fn dup_of(i)`. C5: `dup[i]` = the first earlier card with the same digest; a copy has no link and no `find` targets a copy; group, retired and `live_of` are its first copy's. C10: AT7's successor list, AT74's base loop and `addenda_of` skip copies (so do the chain-wide checks and the layout). C8 `report` counts an addendum once. A-2 step 6's `chain_shapes` counts a copy once. Step C's algorithm gains item 0. `fj1_chain_links_and_groups` gains [A, N, A] (one group, no warning, `dup_of(2) == Some(0)`, no link, live base N, room 15, next slot 3), [N, N] and [S, N, S]: **passing** at the full apply (3 of 3 `fj1_chain` rows). TRACE's row names the cases. FOLLOWUPS `mr-fold-j1-card-given-twice` (spec note, the plan's decision); s7-8 r1 M-7 closed. |
| **s4-6 I-1 = edits-r I-1** (STOP 1) | Yes by reading: A-2 step 3 refuses `addenda` non-empty with `--no-other-addenda` (usage, exit 2) before step 9. | Both cells read "`<HS base>` with `--no-other-addenda` left out", and each chain's first addendum gives `--addendum-to HS|HN --no-other-addenda` (edits-r's first-addendum fix). The optional helper rename (s4-6 M-5) is not taken: a Minor. |
| **s4-6 I-2** (STOP 2) | Yes: `SuccessorHotIn.free_list` is `&str` and R41's `at15_hot_parent(letter, d, fresh: &[u8])`; item 4 tested "every letter A … P is in `named`". | The reviewer's fix: `SuccessorHotIn.free: &'a [u8]` (A-2 step 8's `free`); item 4 is `i.free` empty → AT17 HotParent, else `at15_hot_parent(x, d, i.free)`; item 4b tests `i.free` empty; item 5's note and line 4978's text follow. New leg in `fj1_hot_no_free_letter_for_new_parent`: HS's chain with the eleven letters but P, the successor replacing @1 with P (`--word1`) and `--hot-child K:24`: exit 1, exactly AT17 HotParent over A … O, no "free letters: .". The struct and an item-4 call compiled. |
| **s4-6 I-3** (role checks on an addendum of a hot card) | Yes by reading: `check_roles` skips only `card.hot_seat()` (kits.rs:2198-2206, `SeatUnlisted`), counts `card.hot`'s parent as used (:2148-2156), and `kc.hot` is `None` on an addendum. | The narrow fix, as ruled: `KitCard.chain_hot: Option<KitHot>` (None in `KitCard::new`), set in `run_numbered` right after `kc.creator_lines = true;` from `cards[0]`'s hot entry (`HistoryCard::from_card`, `child`, `hot_seat()`) on an addendum only; `check_roles` reads it in exactly three tests (`RoleChildLetter`, the `used` test, the `SeatUnlisted` loop). Nothing else reads it. Compiled, fmt-clean, verbatim in the formatted file; the non-J1 suite is unchanged with it in. See STOP 2. |
| **s4-6 I-4** (kept-seat fingerprint test on a room successor) | Yes by reading: S-2 item 7 sets a room successor's `fingerprints` = `!a.no_fingerprints`, so `chain.fingerprints` is the new card's decision; spec L20648-20651 says "on a chain with the Fingerprints TLV". | S-3 item 3 gates on the cards given carrying the TLV and the seat having a fingerprint there (`fp_seat` = the first `Some` over the cards given, in run order, so addenda's seats are found); the privacy-replacement test takes the same condition. The `fp_seat` expression compiled. R53's cell asserts no "this key's fingerprint" line. |
| **s7-8 I-1** (unused fingerprint-less seat never filled) | Yes: `Seater::would_fill` (seating.rs:2508) and `bc` (:3841) take only the fingerprint arm when `self.fps`; `letter_seed` is filled only when `!self.fps` (:3022). | X1.2 bullet: `Seater::bare_unused(i)` (`fps`, no `seat_fp[i]`, in `out.unused`); `would_fill` and `bc` take the `!fps` arms for such a seat ((c): one seed unconfirmed, two `SharedLetterNoFingerprints` or export candidates). Compiled with a `Seating.unused` stand-in. The AT11 row's AX-alone legs (TRACE) now hold. |
| **s7-8 I-2** (X4 in verify's no-keys arm) | Yes: X4's "after the positional card's seating" exists only in the `if` arm of verify.rs:726; the `else` arm (:829-877) applies card 0's values only. | X4 is one fn `other_card_seat_checks`, called in the keys arm after AT11/AT12 and before the unconfirmed check (:797), and as the no-keys arm's last statement (before :879). A no-keys leg in `fj1_verify_seat_check_in_chain_run`'s X cell: `verify AK --card UK --seat-check <UK's @1 value>` exits 0, and with one character changed exits 1. My change to the reviewer's text: one placement per arm (the reviewer's fix named two placements for the keys arm). |
| **s9-10 I-1** (re-mint note keeps `--hot-child` on Kept) | Yes: `remint_note` prints the hot item whenever `card.hot` is `Some` (kits.rs:3813-3830), and step H's `Kept` sets `kc.hot`; AT84 refuses `--hot-child` there. | The reviewer's fix: `RemintChain.hot_kept`, filled by `remint_chain`; K.5 item 3 prints the kept-hot-seat item in place of the hot item. The struct and the item's `format!` compiled. Leg in `fj1_kit_room_line_at53_at54` on the card of AT84's (b) remedy. |
| **s9-10 I-2** (NOFP note on later cards) | Yes: `NOFP_LETTER_NOTE` (kits.rs:59) names `--seat-map`; spec L21971-21974 makes `--seat-map` a parser conflict with either chain flag. | **R5.** FOLLOWUPS `mr-fold-j1-nofp-note-later-card` (`open`, `v0.1-blocker`, next spec round), AT81's form with the report's text; a §3.3 row; K.4's sentence. J1 builds the note as written. |
| **s11-13 I-1** ((20) and X2R O-4 closed at K) | Yes: step 9 says the page copy is step P's (`FOLD_J_PAGES`, P.1, edit P8). | B19 and B41 close at `<GP>`; §2's rows (20) (built A, K, P; closing P) and X2R O-4 (closing P); §2's rule sentence names the part a step builds. Script: 42 B lines vs §2, 0 mismatches; `<GK>` still used by 5 lines. |
| **s11-13 I-2** (J1-build-owned deferred-minor entries) | Yes: five entries (spec r2, r3, r4; plan r1; plan r1 STOPs) owned by the build with the "a line the build makes moot is closed by its GREEN commit" judgement, and no step 11 edit. | **My own fix, not B44-B48:** the five Owning-phase lines are edited now to "the J1 build's whole-diff review (the coordinator closes each line …); the J1 implementer does not edit this entry". Why: it removes the implementer's judgement with no new edit block, no count change (B stays 43) and no FIND text that must match FOLLOWUPS at build time; the r2 deferred-minors entry takes the same owning phase. Closes front M-2. |

Not reproduced: **none**.

## Filed (deferred-minor)

FOLLOWUPS `mr-fold-j1-plan-r2-deferred-minors` (`084a68e4`): 39 lines for 40
items (s4-6 M-4 = edits-r M-1, filed once); front M-2 marked closed by
s11-13 I-2.

## Counts (by command)

- Step 0: `3`, `1`, `17`; §2 `37 True`; 31 citation greps all `1`; L `--check` applies.
- Edit blocks: L 1, D 31, R 44, E 8, U 1, W 31, C 10, A 18, S 1, H 9, V 16, K 4, P 15, B 43, M 2 (the apply output). No block was added or removed.
- 1.6: Total 3054 → 3248; the FJ1 row grep `194`.
- No count site changed.

## Gate output (scratch worktree off `d2f92840` with the folded design files, removed; toolchain 1.85.0 first on PATH)

```
step 0: 3 / 1 / 17; §2 37 True; 31 citation greps all 1; L --check applies
apply: L 1, header total 20, D 31, R 44, E 8, U 1, identity (6 cards), 1.6 Total 3054 -> 3248, FJ1 194;
  W 31, C 10, identity --check matches, A 18, S 1, H 9, V 16, K 4, P 15, pages exit 0,
  root_procedures.in unchanged, B 43 (placeholder substs), M 2
trace-quote-check after D,R,E,U,B,M: 4049 rows, 0 new, 194 allowlisted, 0 stale, 0 unparsed
trace-quote-check (branch): 4042 rows, 0 new, 199 allowlisted, 0 stale, 0 unparsed
test_trace_quote_check.py OK; test_plan_edits.py OK
cargo build --locked --all-targets (blocks): exit 0; cargo fmt --check: exit 0
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features: exit 0
cargo clippy --locked -p mr-codec --lib -- -D warnings (0.1.85): exit 0
nextest -p mr-codec -E 'test(/fj1_chain/)': 3 run, 3 passed (fj1_chain_links_and_groups with the dedupe cases)
probe, dedupe disabled: [N,N] not-linked Err; [A,N,A] AT74 overlap + check 3; [S,N,S] AT7
snippets inserted (chain_hot: KitCard field, KitCard::new, check_roles x3, the create.rs block; bare_unused,
  would_fill, bc with a Seating.unused stand-in; SuccessorHotIn with `free` and an item-4 call;
  RemintChain.hot_kept and its item; the fp_seat expression): build exit 0; fmt --check exit 0 once the
  create.rs block was put in rustfmt's form (plan updated); clippy -p mr-codec --all-targets exit 0;
  the three plan code blocks found verbatim in the formatted files
non-J1 nextest (MR_REQUIRE_TOOLS=1, -E 'not test(/fj1_/)', snippets in): 3736 run, 3725 passed, 11 failed
  (gs_create_height31, pe_create_height_table, eight m13a_fold_r5, m1_cli::corpus_drift_gate): the same 11
§2 vs B lines: 42 checked, 0 mismatches
B then M applied to the final FOLLOWUPS (after 084a68e4): 43 and 2
```

## What the gate does not cover

- Every leg needing `--addendum-to`, `--supersedes` or `--replace` (unbuilt): the STOP 1 and STOP 2 rows and legs, R51's three remedies, the R4 remedy runs, the K.5 kept-hot-seat leg, R53's no-AT89 assertion. Their expected values come from the code read and the spec, not from a run.
- `chain_hot` on a real addendum run (it compiles and is `None` on every run today); `bare_unused` with a real `Seating.unused` (stood in); X4 in either arm (prose); the S-3 item 3 gate.
- `fj1_verify_seat_check_in_chain_run`'s no-keys leg depends on UK's carol kit giving a value for @1 (stop and ask if it does not; not measured).
- CI's macOS and regtest jobs; steps 12-13.

## STOP — needs owner

1. **front I-2 was folded under R3 by extension.** AT84's first remedy gained "with no `--keys` value at @<h>" (spec text). I read R3 ("AT84 runnable", 2026-10-15) as covering all of AT84's remedies, and the reviewer recommended this option. If R3 covers only the third remedy, revert that sentence and use the reviewer's option 2 (R51 says the first remedy as printed exits 1 with today's "… drop its `--keys`", and exits 0 with `@2=` dropped).
2. **s4-6 I-3's narrow fix leaves the extra plates of a hot card's addendum unbuilt (found while verifying, not in any report).** `build_kits` decides extra plates with `every = (0..n).all(|i| creator.lists(&card.seat_seed(i)))` (kits.rs:1744). `seat_seed(@h)` maps the hot seat to its parent only through `card.hot`. On an addendum `card.hot` is `None`, so `seat_seed(@h)` is the base card's hot child letter (J on HN's addenda), which no role may list (`RoleChildLetter`). `every` is then false, and an addendum of a hot card prints no extra plates, where the same roles on the base card get them (spec §5d *Kit sheets of a later card*: "its extra plates (§5c C1) at today's places"). Before the fold this run was refused. The fix would make `seat_seed` (or `every`) read `chain_hot`, which goes beyond "the role tests only". Not chosen. No row pins extra plates on such an addendum.

## Observations for r3 (not folded)

- R6 is built in `Chain` and in A-2 step 6's count. The verbs' per-card loops are unchanged: X4's per-card checks and X5.4's AT12 lines, for example. A copy given there can print a line twice, but no wrong value.
