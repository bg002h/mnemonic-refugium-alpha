# J1 build plan: the r1 STOPs fold

Fold author's report. Branch `plan/fold-j1`, base `8414623e`, fold commit
`6369afdb`. Inputs: `plan-fold-j1-r1-stops-architect-opus.md` and
`plan-fold-j1-r1-stops-architect-fable.md` (two answers that agree on
substance), the items' source `plan-fold-j1-r1-fold.md` § "STOP — needs
owner" and § "Observations for r2", and the controller's merge decisions
(S1 Opus's text; S2 one card-derived value plus D-AS5's mechanism; S3 + O2
one fix, Opus's 4b, the union of rows; O1 Important, Opus's fix).

**Outcome.** All five items are folded. Counts move by one row: FJ1 rows
193 → 194, TRACE Total 3247 → 3248, §4.2 H 22 → 23, edit blocks R 43 → 44.
The gate is green. Two architect Minors are filed as `deferred-minor`.
Two new points need the owner (STOP, below); neither is folded.

## Per item

"Verified" means re-measured where it can run, otherwise re-read in the
code at `53113fef` (the worktree's `crates/`; scratch worktree
`/scratch/code/shibboleth/scratch-j1-stops-fold`, removed).

| Item | Verified (evidence) | Resolution |
|---|---|---|
| **S1** carried rows table's `<source>` | Yes. NR (N's command, block 1 `slots <file>` = `keep off`) made by today's `create`: stdout "slot table (preset none): 1 slot" and "slot table (the `--slots` rows file): 2 slots"; decoded shape 1 `Rows([Row([Keep, Off])])`, shape 0 `Preset(0)`. Fable's normalisation point does not block the leg: `m13a_fold_r5` normalises the line only in its own goldens, and the J1 leg asserts SR's stdout directly. | Opus's text: the `slots_of` arm returns `"the carried shape's rows"` (rustfmt's block form). The rows-table leg goes in `fj1_succ_carry_over_makes_successor`'s cell, with exact helper calls (`n_args` with `[1]` replaced, `crate::root_fixtures::write_shapes_file("keep off\n")`, `s_args`). There is no TRACE change. |
| **S2** later-card reads of `--no-fingerprints` | Yes. There are 19 reads at `53113fef`, all in `run_numbered` (`grep -n 'a\.no_fingerprints' create.rs`): :1762, :2050, :2065, :2580, :2730, :2786, :2819, :2824, :2838, :2896, :2913, :2980, :3030, :3192, :3360, :3422, :3489, :3694, :3736. Four are `upgrade`-only: :1762 and :2824 are inside `if let Some(u) = up`, :2065 is in the `Some(u)` arm, and :2913 is `up.is_some_and(..) &&`. On those runs `chain` is `None` (edit A7). The kept-seat refusal path is `seating.rs` :5754-5781 (`LetterTypedUnconfirmed` when `!inputs.fingerprints`), by reading. The texts were checked in `seedrun.rs:25-36`. | **Reconciling the counts:** Opus's 15 + 4 and Fable's 19 cover the same 19 sites. Fable converts all 19, which changes nothing on `upgrade` since `fps_on` equals the flag there. I kept Opus's split: the 15 card-dependent reads become `fps_on`, and the 4 `upgrade` reads stay as reads of the flag `upgrade` was given. Fable's gate (`grep -c … = 0`) cannot hold, because `fps_on`'s definition reads the flag. The check is Opus's: exactly 5 lines. A-4 item 12 lists every site and the decision for it. **One value:** K.4's `if let Some(run) = &chain { kc.fingerprints = run.fingerprints; }` and its `card_has_fps` are a second derivation, so they are removed. :3360 is `kc.fingerprints = fps_on;` and `needs_consent` reads `!fps_on` (this follows Fable's (d) over Opus's "keep them", per the controller's "one value"). The key read (A-2 step 8, S-2) follows the card, and `fingerprints` is computed before it (A-2 item 6, S-2 item 3). The capacity lever is Opus's (c) (rustfmt form). **Also folded, as part of S2:** Opus's (d), `nofp_consequences`' `keyed` reading a chain's Pubkeys. Once :3694 follows the card, that block prints on later cards, and without (d) its plates clause would call a Pubkeys-keyed chain unkeyed. **D-AS5:** the field is `LetterInputs.chain_kept`, not `card_given`. It is named for its source, `ChainRun.kept_letters` ("kept seats", D-AS5's own word), and `card_given` would read like `ChainCard.given` / `sibling::Given`, which are unrelated. The literal uses Fable's iterator form, which does not index `kept_letters` by `m`. The plan now names which loop head changes: the same condition also heads the key-mismatch loop at :5411, and only :5722 changes. Fable's extra `--accept-typed-letter` warning arm (a new text the spec does not hold) is not taken; it is filed as M-1. **TRACE run fixed:** edit R22's WITH gains Opus's paired-run legs. The cell says each pair shares one argument vector (one `--shapes` file). |
| **S3 + O2** AT17 for the new child | Yes, and Opus's correction holds. `bip85::first_free_from_16` (the "index 16 on" text) has one caller, `corpus_m10a.rs:541`. The successor's path is `plan_hot_child` → `search_above(…, f.floor)` (`history.rs:1077`), which refuses with `HotChildExhaustedFloor`, `HotChildNoFreeLetter` or `HotChildExhaustedAll` (`history.rs:665-669`). The record route's "give child … too, as tried" is mr-codec `hotrecord.rs:623`; Opus cited it without the crate, and the plan now says mr-codec. | Opus's step H item 4b (`in_r` and `free_list` empty → `at17_first(HotChild, named letters)`, whatever the parent's seat, `p_new`, `hot_child` or source), before AT80. Item 5's seatless all-named branch is removed. The `free_list` doc, `NoLetterFor::HotChild`'s doc (R41) and Q6's paragraph are updated. The plan-owned spec edit adds the form to *When no letter is fresh*, with "and otherwise" so the new-parent-seed form keeps precedence, as step H's item 4 before 4b does. R52 gains Opus's source leg. **Union of rows:** Fable's row `fj1_hot_at17_new_child_seated_parent` (edit R58) is added. It is not redundant: Opus's legs are both seatless, so neither reaches the parent-kept branch (AT80 H-K, item 5's first bullet) or a free list emptied by the run's own letter (O2). Adapted to Opus's 4b: `<list>` is the letters the cards given name, A … O (15), not A … P. The quote is from the spec text as folded ("whatever seed is the hot parent and whatever source the run gives", L21466). The command leaves out `--no-other-addenda`, because addenda are given (see STOP 1). |
| **O1** in-run chain layout | Yes. `create.rs:2359-2366` builds `with_chain(Σ S_k + room, 0)`; `eval.rs:775` `with_chain` and `:782` `chain_layout` exist; `card.rs:1022/1057/1099` `evaluator`/`shape` exist. | Opus's `(s_total, base0)` block (let-else form) replaces S-3 item 9's carry-over-only block, through `let mut base = base0 + …`. A-4 item 13 adds Opus's `debug_assert_eq!` after the self-decode. With it inserted, the non-J1 suite gives the same 11 failures and none from the assertion (0 panics in `create.rs`). |

## Filed (deferred-minor)

FOLLOWUPS `mr-fold-j1-plan-r1-stops-deferred-minors`: M-1 (Opus S2 (e)): a
kept seat in `--accept-typed-letter` on a TLV-less chain is taken with no
line. M-2 (Fable S3 residual): `free` leaves out a `--seeds` letter that
seats nothing, which the search does not take. Both fail closed, and
neither prints a command that fails.

## Counts (by command)

- Step 0: `3`, `1`, `17`; §2 `37 True`; 31 citation greps all `1`.
- Edit blocks: L 1, D 31, R 44, E 8, U 1, W 31, C 10, A 18, S 1, H 9, V 16, K 4, P 15, B 43, M 2, T 13 (`plan-edits` parse; X none).
- §4.2 script per step: W 17, C 3, A 20, S 40, H 23, V 31, X 42, K 8, P 10 (cumulative 194). The 194 names in §4.3 are exactly the 194 FJ1 rows in the applied TRACE (set compare, both differences empty).
- Count sites changed: §4.1 (193 after step 1), the 1.6 script (add P 66, row 194, paragraph "194 … the 192 rows … five of them"), 1.6 Expected (3248, `194`), 1.7 (`195`), 1.3 (`44 edit(s) of step R`), the RED message, step 11 (N0 + 194, `10 194`, `194 tests run`, `194` FJ1 rows, the close message), and §7.

## Gate output (scratch worktree, removed; toolchain 1.85.0 first on PATH)

```
step 0: 3 / 1 / 17; §2 37 True; 31 citation greps all 1; L --check applies
apply: L 1, header total 20, D 31, R 44, E 8, U 1, identity (6 cards), 1.6 Total 3248 and 194;
  W 31, C 10, A 18, S 1, H 9, V 16, X none, K 4, P 15, pages exit 0 (root_procedures.in unchanged),
  B 43 (placeholder substs), M 2
trace-quote-check after D,R,E,U,B,M: 4049 rows, 0 new, 194 allowlisted, 0 stale, 0 unparsed
trace-quote-check (branch): 4042 rows, 0 new, 199 allowlisted, 0 stale, 0 unparsed
test_trace_quote_check.py OK; test_plan_edits.py OK
cargo build --locked --all-targets (blocks): exit 0; cargo fmt --check: exit 0
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features: exit 0
cargo clippy --locked -p mr-codec --lib -- -D warnings (0.1.85): exit 0
prose snippets inserted (S-3 item 9 slots_of arm and (s_total, base0); A-4 12a-e and 13; K.4 block and
  needs_consent, chain_cards/at5_lines stood in): build exit 0; fmt --check exit 0 after cargo fmt;
  clippy -p mr-codec --all-targets exit 0; clippy -p mr-cli: only the skeleton's dead-code, unused-import,
  unused `chain` (decode.rs) and `let mut chain` errors; snippet check: each of 11 plan snippets found
  verbatim (relative indent) in the rustfmt-formatted file; grep a.no_fingerprints: 5 lines
non-J1 nextest (MR_REQUIRE_TOOLS=1, -E 'not test(/fj1_/)', snippets in): 3736 run, 3725 passed,
  11 failed (gs_create_height31, pe_create_height_table, eight m13a_fold_r5, m1_cli::corpus_drift_gate):
  the same 11 as the previous folds; no panic in create.rs
probe: NR's slot table lines and shape tables (S1, above)
```

## What the gate does not cover

- Every leg and row that needs `--addendum-to`, `--supersedes` or `--replace` (unbuilt). That means the S1 SR leg, the S2 paired runs, R52's source leg and `fj1_hot_at17_new_child_seated_parent`. Their expected values come from the code read and the spec, not from a run.
- Step H item 4b and A-4 item 12's lever (c) and `keyed` (d) chain arms. They compile, but no run reaches them (`chain` is always `None` at the base), and no row reaches the lever on a later card.
- `chain_kept` on a real chain run: it compiles and is empty on every run today.
- CI's macOS and regtest jobs; step 12/13 commands.

## STOP — needs owner

1. **`<HS base>`/`<HN base>` with `--card` addenda (pre-existing, found while writing R58).** Step H defines `<HN base>` as `--supersedes <HN> --no-other-addenda …`, and `<HS base>` is the same on HS. The cells of `fj1_hot_no_free_letter_for_new_parent` and `fj1_hot_at80_seatless_no_free_letter` (and therefore R52's new source leg, "the same command") write `<HS base> --card <A1> --card <A2> --card <A3> …`. A-2 step 4 (S-2 runs it too) refuses addenda given with `--no-other-addenda`: exit 2, `no_other_addenda_with_addendum`. That happens before step 9, so neither row's expected exit 1 and AT17 text can hold as the cell is written. The TRACE texts of both rows omit `--no-other-addenda` and are fine. Suggested fix: both cells read "`<HS base>` with `--no-other-addenda` left out", as the new row's cell does. Grade suggestion: Important (a row's command fails as printed). Not folded: it is outside the controller's list.
2. **Step H item 4's AT15 form with an empty list (an O2 analogue, not in any report).** Item 4 refuses with AT17 "new parent seed" only when all 16 letters are in `named`. Take a seatless hot parent with 15 letters named, this run's `--seeds`/`--word1` taking the 16th, and `--hot-child X` naming a used letter. Item 4 then prints `at15_hot_parent(x, d, i.free_list)` with `free_list` `""`: AT15's second form followed by an empty AT16 list. The spec's own condition ("while none is fresh … whose AT16 list would be empty") reads as `free_list` empty. One-line fix: item 4's "every letter A … P is in `named`" → "`i.free_list` is empty". Grade suggestion: Minor (it fails closed and prints no command; it needs a seatless parent, 15 named letters, the run's own last letter and a used `--hot-child`). Not folded.
