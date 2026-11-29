# S3 report: mr-batch-2 items 5 and 11 (AT53, "For a co-signer", AT81 unkeepable)

Branch `sec/b2-s3` (worktree `/scratch/code/shibboleth/mr-b2-sec-3`, from
`b37ba612`; local, never pushed). Commits: `e435d595` s3: tests;
`2976cec3` s3: TRACE and lint lists; this report's commit (s3: report).
Six rows written, 15 existing tests changed (by literal or data), one
TRACE row re-quoted. No STOP, no candidate B2-PLAN-OPEN.

## (a) Rows and changed tests

D = `53b68195` src (RED), C = `e005fd1a` src (GREEN, this branch's own src).
Mutations are listed in the next table. CLI file `crates/mr-cli/tests/p13s_items.rs` (block S3) unless named.

| row | file | new/changed | (R)/(P) | RED at D (first failing assertion) | mutation | runs lint verdict |
|---|---|---|---|---|---|---|
| `p13s_at53_text` | p13s_items.rs | new | (R) | p13s_items.rs:242 `assert_eq!` "YA kit alice" (AT53 is the old text) | S3.M1, S3.M2, S3.M3 | runs a printed command |
| `p13s_at53_after_move_runs` | p13s_items.rs | new | (R) | p13s_items.rs:204 `s3_says_leave_out`: "AT53's card clause" (Bob's Y kit AT53 lacks the exception) | S3.M1, S3.M2 | runs a printed command |
| `p13s_at53_move_marked_lines_runs` | p13s_items.rs | new | (R) | p13s_items.rs:204 "AT53's card clause" (Carol's MR kit) | S3.M1, S3.M2 | runs a printed command |
| `p13s_at53_after_successor_then_move_runs` | p13s_items.rs | new | (R) | p13s_items.rs:204 "AT53's card clause" (Alice's Y kit) | S3.M1, S3.M2 | runs a printed command |
| `p13s_at81_unkeepable_text` | p13s_items.rs | new | (P) | p13s_items.rs:726 `stderr_is` (D prints today's AT81 seed route) | S3.M4, S3.M5, S3.M6 | runs nothing printed (allowlisted, (P)) |
| `p13s_at81_unkeepable_runs` | p13s_items.rs | new | (P) | p13s_items.rs:762 "no replace route in:" (D's AT81 has no `--replace @2 --hot-child E:24` span) | S3.M4, S3.M5, S3.M6 | runs nothing printed (allowlisted, (P)) |
| `fj1_kit_room_line_at53_at54` | fj1_kits.rs | changed (`at53` literal) | - | fj1_kits.rs:199 "kit alice: AT53 right after AT1" | S3.M1 | (not a row of mine) |
| `fj1_kit_upgrade_room_lines` | fj1_kits.rs | changed (`at53` literal) | - | fj1_kits.rs:777 `assert_eq!(n[k + 1], at53("testnet"))` | S3.M1 | - |
| `fj1_kit_helper_at53_runs` | fj1_kits.rs | changed (`at53_helper` literal) | - | fj1_kits.rs:709 `assert_eq!(at53s, vec![at53_helper("testnet")])` | S3.M1 | already judged |
| `fj1_kit_at53_runs` | fj1_kits.rs | re-quoted only (code unchanged) | (R) | passes at D by design (it fills the AT53 span, which item 5 does not change) | S3.M7 | runs a printed command |
| `m13a_fold_r5_nums_template_unchanged` | m13a_fold_r5.rs (snapshot `__nums_create`) | changed data | - | m13a_fold_r5.rs:407 "nums_create: differs from 8f00416 … line 82" | S3.M1 | - |
| `m13a_fold_r5_older12_template_unchanged` | (`__older12_create`) | changed data | - | m13a_fold_r5.rs:414 "older12_create: differs … line 140" | S3.M1 | - |
| `m13a_fold_r5_decaying_units_unchanged` | (`__decaying_create`) | changed data | - | m13a_fold_r5.rs:422 "decaying_create: differs … line 143" | S3.M1 | - |
| `m13a_fold_r5_stress_template_unchanged` | (`__stress_create`) | changed data | - | m13a_fold_r5.rs:429 "stress_create: differs … line 2514" | S3.M1 | - |
| `m13a_fold_r5_golden_create_unchanged` | (`__oh_create`, `__oh_tr_create`, `__3of5_create`) | changed data | - | m13a_fold_r5.rs:435 "oh_create: differs from 8f00416" | S3.M1 | - |
| `m13a_fold_r5_block_table_not_masked` | (`__block_table_seeds`) | changed data | - | m13a_fold_r5.rs:455 "block_table_seeds: differs" | S3.M1 | - |
| `m13a_fold_r5_word1_block_line_kept` | (`__word1_abandon`) | changed data | - | m13a_fold_r5.rs:467 "word1_abandon: differs … line 86" | S3.M1 | - |
| `m13a_fold_r5_role_beside_phrase_word` | (`__role_vault`) | changed data | - | m13a_fold_r5.rs:501 "role_vault: differs" | S3.M1 | - |
| `gs_create_height31_output_unchanged` | gs_items.rs (`gs__create_height31_out.txt`) | changed data | - | gs_items.rs:120 "create_height31 stdout differs from 9df167e … line 1386" | S3.M1 | - |
| `pe_create_height_table_output_unchanged` | pe_items.rs (`pe__create_height8_out.txt`) | changed data | - | pe_items.rs:135 "stdout differs from f407627 … line 489" | S3.M1 | - |
| `fj2_root_outputs_gain_only_j2_lines` | fj2_guard.rs (`fj2_base/runs.json`) | changed data | - | fj2_guard.rs:182 "j1: stdout differs from the base by more than AT26, …" | S3.M1 | - |
| `fj3_kit_outputs_gain_only_j3_lines` | fj3_kits.rs (`fj3_base/kits.json`) | changed data (28 hashes) | - | fj3_kits.rs:427 "run/n: differs from the base by more than the J3 lines" | S3.M1 | - |

Checks (no edit): `fj1_proc_page_cosigner` fails at D (fj1_proc.rs:115, the page) and passes at C, unedited;
`fj1_hot_at81_then_room_keeps_child` and `fj1_hot_room_keeps_unconfirmed_child_then_runs` pass at D and C (controls,
unchanged). `fold_j_pages.in` was not touched (GREEN N regenerated it; S3.M3 shows the page leg pins it).

Mutations (each one line on C's src, applied, the rows run alone, FAIL seen, reverted by `git checkout --`; `git status --short crates/*/src` empty after each):
- S3.M1: crates/mr-codec/src/chain_text.rs:1323: `with every mr1 card in this kit as` -> `with every card in this kit as`. Kills all four AT53 rows and all 15 changed tests (measured: "15 tests run: 0 passed, 15 failed").
- S3.M2: crates/mr-codec/src/chain_text.rs:1323: `and those kept with a card left out above` -> `and those kept with a card given above`. Kills the four AT53 rows.
- S3.M3: crates/mr-codec/src/fold_j_pages.in:12: ``your kit as `--card` except one a move marked`` -> ``your kit as `--card` except one a move named``. Kills `p13s_at53_text` and `fj1_proc_page_cosigner`.
- S3.M4: crates/mr-codec/src/app/create/hotrun.rs:1562: `if i.predecessor_unkeepable {` -> `if false {`. Kills both AT81 rows.
- S3.M5: crates/mr-codec/src/app/create/chainrun.rs:1495: `.is_none();` -> `.is_some();` (the predecessor's xpub test). Kills both AT81 rows.
- S3.M6: crates/mr-codec/src/chain_text.rs:930: ``give `--replace @{h} --hot-child {p}:{len}` for a new child`` -> ``give `--hot-child {p}:{len}` for a new child``. Kills both AT81 rows.
- S3.M7: crates/mr-codec/src/chain_text.rs:1323: ``Run `mr verify NEW_CARD --card MR1_CARD`` -> ``Run `mr verify NEW_CARD --cards MR1_CARD``. Kills `fj1_kit_at53_runs` (its re-quoted text, "never an md1 card", is pinned by `p13s_at53_text` and run by `p13s_at53_after_move_runs`' md1 leg, not by this test).

What each row does (beyond TRACE's text, all as TRACE says):
- `p13s_at53_text`: builds X, Y, YA, YD (signet, TRACE **Fixtures**; set ids and digests asserted equal to TRACE's); AT53 in Alice's, Bob's and Carol's Y and YA notes equals the spec literal `fj1_kits::at53("signet")` once; Dave's YD note equals `at53_helper("signet")` and lacks THEIR_SEEDS; `mr procedure for-a-co-signer`, whitespace collapsed, holds the page's two new clauses (spec literals); Bob's Y AT53 is filled and run (NEW_CARD YA, `--card` Y alone, G's ms1, Y plates @0 @2, Y and YA values): exit 0, the link line.
- `p13s_at53_after_move_runs`: Bob's plates per kit asserted from the "kit mk1 plate" lines (Y @0 @2; X @0 @2; YA none); fill exit 0, link line, "verify: passed"; with H: exit 0; RED legs `--card <X>` (exit 1, names 6b22cefade83128f), X plates (exit 1, "mr: the seating rule fails: "), `--card <Y's md1>` (Y's "(0, 0) md1 card:" strings as one value; exit 2, the md1 usage line); successor leg: SA2 built (set id 88ec826f170a8662), S's AT14 label "old set <N id>, replaced by <S digest>: " asserted, Alice holds N's @1 plate and not S's; fill with `--card` S and N, her S plates + SA2's + N's @1 plate, her S and SA2 values: exit 0, "verify: passed"; without N's @1 plate: exit 1, "mr: seat @1, letter C: no seed and no plate given".
- `p13s_at53_move_marked_lines_runs`: MR (digest 2e8975b93f4f049e) prints "mark the old ones 'old set 90ecb16b70a1bf19' while the old card stays" and no "the order of a move from set"; MRA e6ab9ac8d2072940; Carol's MR plates @0 @1 and MRA @3; fill exit 0, link line, "verify: passed"; RED `--card <N>`: exit 1, names f79525197a3787c2 (N's digest, asserted); M2 305f91dd23c07f1f prints each "the order of a move from set <id>:" and "old set <id>: keep until " for N and S; M2A 6d344a8265c31bd1; fill exit 0, link line; RED `--card <N>`; RED N plates after hers: "mr: the seating rule fails: plate 4 at seat @0's path m/270028'/1'/0' carries fingerprint <fp(B)>, but the card declares <fp(K)> for seat @0: " (8d8cd58a and 7a768ffc, as TRACE).
- `p13s_at53_after_successor_then_move_runs`: S's AT14 label on N; Y 0c3e0cad758e808f with "mark the old ones 'old set 39bfa5f7e710d3fb' …"; YA f0abf9970d7d960f; Alice's Y plates @1 @2 and YA @3; fill exit 0, link line, "verify: passed"; RED `--card <N>`: exit 1, the refusal naming N's digest.
- `p13s_at81_unkeepable_text`: HSP set id 7cd21a50d957968b asserted; HSR's stderr is exactly AT81's second form (spec literal, <id> HSP's set id); control HS: one stderr line, starts with today's AT81 "… give `--hot-child E:24`, with seed E in `--seeds`, " and ends "; to give the hot seat a new child instead, add `--replace @2`", lacks "has no fingerprint or key".
- `p13s_at81_unkeepable_runs`: takes the advice span after "give `" out of HSR's stderr, asserts it is `--replace @2 --hot-child E:24`, appends it and `--seeds <E's words>` to HSR: exit 0, the stdout line "seat @2 (hot): child 24/1 of E (letter P) replaces child 24/0 of E (letter G), round 1: a new child of the same parent"; RED: HSR plus `--hot-child E:24 --seeds <E>`: exit 1, "mr: seat @2's hot child E/24/0 cannot be confirmed as seed E's: ".

Helpers added (all `s3_`-prefixed, in block S3): `S3_SIGNET_TIP`, `S3_AT53_CARD_CLAUSE`, `S3_AT53_PLATE_CLAUSE`, `S3_PAGE_CARD_CLAUSE`, `S3_PAGE_PLATE_CLAUSE`, `S3_AT53_HEAD`, `s3_seed`, `s3_key`, `s3_ms1`, `s3_signet`, `s3_roles`, `s3_x`, `s3_y`, `s3_ya`, `s3_at53_note`, `s3_says_leave_out`, `s3_kit_holds_plate`, `s3_kit_plates`, `s3_md1_value`, `s3_sa2`, `s3_link_addendum`, `s3_names_no_card`, `s3_mr`, `s3_add`, `s3_hsr`. No top-level `use`. Reused, not copied: `fj1_kits`' `at53`, `at53_helper` and `at53_run`, made `pub(crate)` in their file (the only other change to `fj1_kits.rs` beyond the two literals).

## (b) STOPs

None. Every AT53 line the program prints at C equals the spec's literal (`p13s_at53_text`, and the rehash test's per-line `assert_eq!` over all 42 AT53 lines of the golden outputs); AT81's second form equals the spec's; the page passes `fj1_proc_page_cosigner` unedited.

## (c) TRACE cell changes

- `fj1_kit_at53_runs` (the stranded quote): Line `L20929` -> `L21998`; Quote "with every card in this kit as `--card` (one `--card MR1_CARD` each, MR1_CARD one quoted value each, a chunked card's strings together)" -> "(one `--card MR1_CARD` each, MR1_CARD one quoted value each, a chunked card's strings together; never an md1 card)". Why: Build impact (14); the old text is gone from §5d; the new quote is the part of AT53 the row's fill (MR1_CARD one quoted value) rests on. Its entry in `scripts/trace-quote-allowlist.txt` dropped.
- `p13s_at53_text` Rule: "the helper form (`at53(_, true)`)" -> "(`at53(_, true)`, at YD's Dave)", and appended "each text is the spec's literal, never `chain_text`'s; … (this row checks its two changed clauses); run what you print: Bob's Y kit's AT53 filled as `p13s_at53_after_move_runs` fills it (NEW_CARD YA, `--card` Y alone): exit 0, the link line". Why: the row named `chain_text::at53` as its expected text, which common rule 3 forbids (it passes at RED); it named no kit for the helper form; and FOLLOWUPS `mr-batch-2-runs-owed` (11) classes it (R) with Bob's YA fill, which the cell did not say.

No measured value differed from TRACE's (every set id, digest, fingerprint and refusal text TRACE gives was asserted and held).

## (d) Added rows

None. Rule 8 sweep: every AT53 input has a leg (helper form: YD; move-marked lines: MR; move-marked card label: Y from X and M2; "replaced by D" given while D is given: SA2 leg; left out when D is neither new nor given: after-successor-then-move; D the new card: `fj1_kit_at53_runs`, N given with S new); plate clause's "a move marked" disagreeing leg: M2's N plates (seating rule fails). One leg measured and not made a row: "those kept with a card left out above" given anyway (Alice's N plates at Y's run) exits 0 with "plate at …: no seat of this card" lines, so there is no failing leg to pin.

## (e) Candidate B2-PLAN-OPENs

None.

Note (no open): the brief says the put-back text is `chain_text::at53` at `c2a004aa`; spec §12 *Tests that change* says `3b84e918`. Measured: `at53` is byte-identical at `3b84e918`, `c2a004aa` and D `53b68195` (`diff` of the function, empty).

## (f) FOLLOWUPS deferred minors naming my rows or texts

- `mr-batch-2-spec-r1-deferred-minors` M-2 ("9 in runs.json" counts lines): built with this section: measured 13 AT53 texts in 9 lines of `fj2_base/runs.json`, all 13 replaced (script output below); `fj2_root_outputs_gain_only_j2_lines` passes at C, fails at D.
- `mr-batch-2-spec-r2-deferred-minors` M-2 (AT53 after a move whose `--sibling` names only the base card of a set that has an addendum): stays Minor (re-parked to mr-batch-3): it fails closed (a refusal, exit 1) and needs two choices the printed texts advise against; no row of mine follows it.
- `mr-batch-2-spec-r2-deferred-minors` N-2 (AT53's gloss overstates the "mark the old ones" line): stays Minor (mr-batch-3): spec gloss only, nothing printed; my rows assert the line where it prints (MR, Y).
- `mr-fold-j1-at53-other-set-card` (source of item 5): built by rows `p13s_at53_after_move_runs`, `p13s_at53_move_marked_lines_runs`, `p13s_at53_after_successor_then_move_runs` and `p13s_at53_text`.
- `mr-fold-j1-plan-r1-deferred-minors` edits-r M-4 (closed by GREEN N, item 11): built by `p13s_at81_unkeepable_text` and `p13s_at81_unkeepable_runs`.

## (g) Commands and results

Setup as common.md (worktree from `b37ba612`, toolchain 1.85.0, `CARGO_TARGET_DIR=/scratch/cache/batch2-sec-3-target`, `MR_REQUIRE_TOOLS=1`); logs in `/scratch/cache/batch2-sec-3-gate/`.

Snapshot and runs.json edit (`python3 -I s3_at53_edit.py crates/mr-cli/tests`), the script:

```python
# S3: Build impact (5): replace AT53's old card clause and plate clause, each
# whole, by the spec's new text, in the 12 snapshot files and fj2_base/runs.json.
# Usage: python3 -I s3_at53_edit.py <crates/mr-cli/tests dir>
import sys, pathlib
OLD_CARD = "with every card in this kit as `--card` (one `--card MR1_CARD` each, MR1_CARD one quoted value each, a chunked card's strings together)"
NEW_CARD = ("with every mr1 card in this kit as `--card` except one a move marked (its set id and digest lines "
            "marked just 'old set <set id>', or the card \"old set <set id>: keep until …\": a set this one replaced, §4) "
            "and one marked \"old set …, replaced by D\", on the card or its lines, when card D, the card with that digest, "
            "is neither the new card nor given here (an earlier card of a set a move replaced; any other card so marked is "
            "this set's, and is given) (one `--card MR1_CARD` each, MR1_CARD one quoted value each, a chunked card's strings "
            "together; never an md1 card)")
OLD_PLATE = "THEIR_KIT_MK1_PLATES this kit's mk1 plates and those that came with the new card"
NEW_PLATE = ("THEIR_KIT_MK1_PLATES this kit's mk1 plates, except those a move marked \"old …: keep until …\" "
             "and those kept with a card left out above, and those that came with the new card")
SNAPS = ["m13a_fold_r5__3of5_create.txt", "m13a_fold_r5__block_table_seeds.txt",
         "m13a_fold_r5__decaying_create.txt", "m13a_fold_r5__nums_create.txt",
         "m13a_fold_r5__older12_create.txt", "m13a_fold_r5__oh_create.txt",
         "m13a_fold_r5__oh_tr_create.txt", "m13a_fold_r5__role_vault.txt",
         "m13a_fold_r5__stress_create.txt", "m13a_fold_r5__word1_abandon.txt",
         "gs__create_height31_out.txt", "pe__create_height8_out.txt"]
AT53 = "When a newer card for this set reaches you: "
root = pathlib.Path(sys.argv[1])
files = [(root / "snapshots" / f, False) for f in SNAPS] + [(root / "fj2_base" / "runs.json", True)]
total = 0
for p, js in files:
    t = p.read_text(encoding="utf-8")
    enc = (lambda x: x.replace('"', '\\"')) if js else (lambda x: x)
    n53 = t.count(AT53)
    nc, np_ = t.count(enc(OLD_CARD)), t.count(enc(OLD_PLATE))
    assert n53 > 0 and nc == n53 and np_ == n53, (p, n53, nc, np_)
    u = t.replace(enc(OLD_CARD), enc(NEW_CARD)).replace(enc(OLD_PLATE), enc(NEW_PLATE))
    lines_changed = sum(1 for a, b in zip(t.split("\n"), u.split("\n")) if a != b)
    assert len(t.split("\n")) == len(u.split("\n"))
    p.write_text(u, encoding="utf-8")
    total += n53
    print(f"{p.relative_to(root)}: AT53 {n53} (card clause {nc}, plate clause {np_}) in {lines_changed} lines")
print(f"total AT53 texts replaced: {total}")
```

Its output: each of the 12 snapshot files "AT53 1 (card clause 1, plate clause 1) in 1 lines"; "fj2_base/runs.json: AT53 13 (card clause 13, plate clause 13) in 9 lines"; "total AT53 texts replaced: 25". `git diff --stat`: 13 files, 21 insertions, 21 deletions.

kits.json rehash: `design/plan-b2-parts/s3_kits_rehash.rs` appended to `fj3_kits.rs` at C, run with `--no-capture` (dry, then `S3_REHASH_WRITE=1`), then `git checkout -- crates/mr-cli/tests/fj3_kits.rs`: "S3 hashes changed 28, unchanged 15, AT53 lines 42"; every put-back check (i) matched the recorded hash (28 of 28; the 15 without AT53 hash unchanged, asserted). Changed: run/n, run/every, run/two_heirs, run/three_heirs, run/no_heir, run/creator_last, run/hn, run/hs, run/a, run/s, run/s0, run/hn1, run/ah, run/rn, run/rs, run/uk and the 12 snapshot files. `git diff` of kits.json: 28 lines changed, all `sha256` values.

- At C, my 6 rows + 15 changed tests + `fj1_kit_at53_runs`, `fj1_proc_page_cosigner` and the two AT81 controls (log `c-final.txt`): "25 tests run: 25 passed, 3112 skipped".
- At D (`git checkout 53b68195 -- crates/mr-codec/src crates/mr-cli/src`; log `d-red.txt`): "25 tests run: 3 passed, 22 failed": the 6 rows, the 15 changed tests and `fj1_proc_page_cosigner` FAIL; `fj1_kit_at53_runs`, `fj1_hot_at81_then_room_keeps_child`, `fj1_hot_room_keeps_unconfirmed_child_then_runs` PASS (by design). Then `git checkout HEAD -- crates/mr-codec/src crates/mr-cli/src`; `git status --short crates/*/src` printed nothing.
- Whole workspace at C (log `c-full.txt`): "4310 tests run: 4295 passed, 15 failed, 34 skipped"; the 15 are other sections' owed tests (items 1, 4, 7, 8, 9, 12: `jf6_r6_3_create_every_key_off_keeps_the_lead`, `jf5_5_create_other_coin_keys_say_rerun_with_network`, `jf6_s50_14_nofp_kit_note_on_a_wrong_letter`, `m13a_create_print_order_of_move`, `pr42_sibling_order_step2_bare`, `jf9_verify_commands_name_card`, `jf8_e_pr69_3_has_no_key_names_the_zero_record_and_followed_issues`, `jf8_rp_c11_the_moves_step_2_run_as_printed_at_a_kit_holding_every_plate_passes`, `jf8_pr64_14_a_record_at_the_other_coin_types_path_is_named_so`, `jf8_pr64_11_the_sibling_move_step_2_takes_the_kit_values`, `pr37_create_order_of_move_kit_lines`, `fj1_add_hot_parent_seat_unused`, `fj1_add_at4_runs`, `jf16_upgrade_unsearched_seatings_said`, `jf16_upgrade_unsearched_bindings_hint_gated`); none of S3's.
- `python3 -I scripts/trace-runs-check.py`: exit 0; "796 printed-command rows (listed "printed"): 170 run a printed command, 602 run nothing printed, 24 name a test not found; 626 misses: 0 new, 626 allowlisted; 0 stale allowlist entries; …; 0 unparsed". Before the two (P) lines were added it reported exactly "NEW: … p13s_at81_unkeepable_text: runs nothing printed" and "… p13s_at81_unkeepable_runs: runs nothing printed"; the four AT53 rows are judged runs.
- `python3 -I scripts/trace-quote-check.py`: exit 0; "4254 rows with a Quote column: 3631 quote spec text, 623 cite none; 190 rows with a quote the spec does not hold (192 pieces: 0 new, 192 allowlisted); 0 stale allowlist entries; 0 unparsed".
- `cargo fmt --check`: exit 0. `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
- Mutations S3.M1 to S3.M7: logs `mut-M1.txt` … `mut-M7.txt`, `mut-M1-changed.txt`; results as in (a).
