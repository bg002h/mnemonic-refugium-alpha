r1 d-tests: 0C/5I/16M/4N

# Whole-diff review, fold J1 build, slice d-tests (r1)

Head 69082217, base 29d99ab8. Reviewer: Opus, high. The tests were written by Sonnet (high), mostly in the RED commit 4fc748a6. First round, so no finding comes from a previous round's fix commit.

## How the slice was checked

- **Mutation runs.** I made a copy of the head at `/scratch/code/shibboleth/mr-fj1-dtests-mut`, built from `git archive 69082217`. The baseline there was nextest 3931/3931. I then applied 22 one-line product mutations, one at a time, and reverted each. Each ran against the 194 `fj1_` rows. Mutations that survived and touch shared code also ran against the full suite. Logs are in `/scratch/code/shibboleth/mr-fj1-dtests-mut-tools/` (`M*.log`, `F*.log`, `batch*.out`).
- **Row-vs-test reads.** Opus helpers did the row-vs-test reads of `fj1_read/succ/add/hot.rs`. I re-checked their claims against the plan and against the mutations. One helper claim was refuted: M09 shows the surplus-stub rule is pinned.
- **Texts against the spec.** I machine-checked the printed AT1, AT53, AT54 and §5a slot line against the spec text. All are equal today.

### Mutation results

| # | Mutation (product) | Caught by |
|---|---|---|
| M01 | seating.rs:2402 `record_verb` → `verb` (STOP 9) | fj1_kit_addendum_check_line_names_parent |
| M02 | kits.rs:2810 `seeded = holds_seed` (STOP 8 Q2) | fj1_kit_addendum_check_line_names_parent |
| M03a | render.rs:539 drop `s.card = to(s.card)` (STOP 6 Q1 numbers) | fj1_add_at5_runs, fj1_add_at5_passphrase_route |
| M03b | render.rs:540 drop the card seat-check assignment | fj1_first_card_outputs_gain_only_j1_lines (only) |
| M04 | chain.rs room-0 `return None` removed | fj1_read_no_room_line_at_room_0, fj1_kit_upgrade_room_lines |
| M05 | chainrun.rs `--replace` filter `i < m` removed (STOP 3) | fj1_succ_room_replace_dropped_seat_ignored |
| M06 | kits.rs check_roles hot-first off (STOP 1) | fj1_add_hot_and_bundle_flags_usage |
| M09 | seating.rs:2497 drop `other_stubs` | 9 rows (read, kits) |
| M11 | current.rs:145 later-card line always | guard (outputs) |
| M12 | seatcheck.rs:185 positional `vec![]` | fj1_verify_seat_check_in_chain_run |
| M13 | common.rs linked-group filter off (STOP 6 Q2) | no fj1 row; jf6_s50_1_export_two_cards_values_by_set_id |
| **F07** | common.rs `card <n>: ` prefix off (STOP 5 accepted) | **nothing, full suite 3931 pass** |
| **F14** | render.rs seat check indexed by shape-local `j` | **nothing, full suite** |
| **F15** | render.rs:535 `PolicyKey::Card(*j)` | **nothing, full suite** |
| **M16** | kits.rs:4136 kept-hot re-mint branch off | **no fj1 row** |
| **M17** | chain_text.rs:302 swap `{d}`/`{d_live}` in AT6 remedy | **no fj1 row** |
| **M18** | chainrun.rs:734 carried rows table → preset none | **no fj1 row** |
| **M19** | chainrun.rs:739 carried own-wallet marks dropped | **no fj1 row** |
| **M20** | create.rs:3507 drop every card `--sibling` on a chain run | **no fj1 row** |
| **M21** | chain_text.rs:40 `if remedy` → `if true` | **no fj1 row** |
| **M22** | hotrun.rs:1487 drop the `glen != length` test (AT82) | **no fj1 row** |
| **M08** | hotrun.rs:1576 drop `i.room &&` (kept-hot warning) | **no fj1 row** |
| **M10** | history.rs:343 local `j` → card seat `s` (step H) | **no fj1 row** |

M16 to M22, M08 and M10 sit on J1-only paths: a chain run, a later card or J1 text. No pre-J1 test reaches them, so I did not run them on the full suite.

## Important

### I-1 [stop-6, build] The STOP 6 Q1 fix (a Critical) is only half pinned

**Where.** `fj1_add.rs:912-937` (`fj1_add_at5_runs`), `:1071-1101` (`_at5_passphrase_route`), `:1525-1534` (`_seat_check_wallet_half`). The product code is `render.rs:526-550`.

**What is pinned.** Card seat numbers on a non-identity shape are pinned (M03a caught). Dropping the card seat-check assignment altogether is caught only by the guard (M03b).

**What is not pinned.**
- F14 makes each seat check come from the card's check at the shape-local index instead of the card seat. All 3931 tests pass.
  - The guard cannot catch it: on j3 and j4 the local index equals the card seat (STOP 10: only the values changed).
  - So on A's shape 0 (card seats [0,3]), seat @3's note would carry seat @1's check, a wrong seat check printed beside a seat, and nothing fails.
- F15 makes the policy-key map print `policy key @1 = seat @1` where the binding is seat @3, a wrong seat binding. All 3931 tests pass.

**Fix.** In `fj1_add_at5_runs`, Dan's member run (A, shape 0), assert on stderr:
- `has_line(&err, &format!("seat @3: xpub text {}; seat check {}", xpub_of(&rec('G',3,0)), sc_of(sheet_value(&a,3))))`;
- the same for seat @0, from `sheet_value(&a,0)`;
- on stdout, the line `policy key @1 = seat @3 …` exactly as member prints it today.

### I-2 [build] The carry-over field legs and the rows-table leg the plan requires are missing

**Where.** `fj1_succ_carry_over_makes_successor`, `fj1_succ.rs:265-293`. Plan line 4634 requires two things:
- "S-3 item 9's field assertions (each shape k of S against N's shape k: evaluator `axis()`, `table()`, `own_wallet()`, `seats()`, `walk().units`…)";
- "the rows-table leg (plan review r1 STOP 1)": NR with a `keep off` rows file, SR from it, SR's stdout holding "slot table (the carried shape's rows): 2 slots", and SR's shape 1 `table()` equal to NR's.

The test has neither. No fixture has a rows table or own-wallet marks.

**Measured.** With M18 (a carried rows table becomes preset none) or M19 (carried own-wallet marks dropped), all 194 rows pass. Either change alters a carried shape's members and therefore its addresses: a wrong address, undetected. The plan item was dropped with no STOP (plan §6 item 2).

**Fix.** Add plan line 4634's field loop and its NR/SR leg verbatim. Add one own-wallet fixture leg: a shapes block with `own-wallet 1`, and S's `own_wallet()` equal to N's.

### I-3 [build] fj1_kits.rs departs from plan step K's row table, and the re-mint fix it guards is unpinned

**Plan line 7096.** "Every expected text is a literal copied from the spec into the test file (never a call into `mr_codec::chain_text`)". The file imports `at1, at2, at5, at10, at11, at12_*, at53, AT54, addendum_check_line, …` from `chain_text` (fj1_kits.rs:7-10).

**Dropped legs.**
- **The kept-hot-seat leg of `fj1_kit_room_line_at53_at54`** (plan line 7112; plan review r2 s9-10 I-1). It runs at84's (b) remedy card, then:
  - Alice's notes hold "no `--hot-child` (seat @2 keeps its hot child";
  - no note holds "`--hot-child B:24`".

  The leg is absent. M16 (the re-mint note falls back to the `--hot-child B:24` form, which AT84 then refuses) passes all rows. The note's text exists only in kits.rs:4139. **Advice lens:** the re-mint command a kit prints would fail as printed, and no test sees it.
- **`fj1_kit_helper_at53_runs`.** The plan has NH/SH (strings equal to N's and S's) and runs with "B-plate C-plate F-plate H-plate <hal's NH values> <hal's SH values>". The test fills plates and values with nothing. It runs `mr verify S --card N --network testnet` alone, so the helper's real fill is never run.
- **`fj1_kit_cosigner_at5`.** The plan says "exactly the stdout lines … and no other such line". The test checks that some line equals the formatter's output.
- **`fj1_kit_room_line_at53_at54`.** The plan has the three lines consecutive (`n[k+1]`, `n[k+2]`). The test checks ascending order only.
- **`fj1_kit_at53_sheet_values_confirm_without_fingerprints`.** The plan says "exactly one: STOP if not". The test asserts only that the list is non-empty.

**Fix.** Write fj1_kits.rs to plan lines 7096-7119 as written: literal texts, the kept-hot leg, NH/SH with plates and values, "no other such line", consecutive lines, exactly one value.

### I-4 [build] Refusal and remedy texts are checked only against the formatter that prints them

**Where.** Nearly every fj1 CLI row builds its expected text with the same `mr_codec::chain_text` function the product calls. chain_text.rs has no `#[test]`. No J1 text is pinned as a literal anywhere: I grepped the tests and scripts, and the helpers did the same.

**Measured.**
- M17 swaps `{d}`/`{d_live}` in AT6's `create` remedy. The remedy then says "give `--addendum-to` the live card <retired d>": wrong-card advice. All rows pass. `fj1_add_parent_retired_then_runs` builds both the expected text and the "run as it says" command by hand (`fj1_add.rs:286-296`), so the advice is never followed as printed.
- M21 makes the room successor's AT74 regain the "a room successor … moves both" remedy, which spec L21050 leaves out there. All rows pass.

**Plan basis.** The plan sanctions chain_text in a test for one row only (line 4626, `fj1_add_at4_text`). Plan §4.1 says the test runs the printed command "never a hand-written copy".

**Fix.**
1. Add one codec test, `fj1_chain_text_literals` in `crates/mr-codec/tests/fj1_chain.rs`. It calls every pub `chain_text` function and constant with fixed arguments and compares each result with the spec's text, read from `design/SPEC_refugium_mr1.md` by an extractor, as `fj1_proc::spec_page` does, or else pasted.
2. In each "then runs" row, take the remedy's flag values from the printed refusal (`span_args`/`fill`), not from `a_args(…)`.

### I-5 [build] The `--sibling X` leg of `fj1_succ_sibling_exemption` cannot fail

**Where.** `fj1_succ.rs:1083-1091`. The row says "with `--sibling X` too: X compared as today". The test asserts only exit 0. X is made from seeds K, L and M, so no comparison against it can refuse.

**Measured.** M20 makes every card `--sibling` silently dropped on a chain run, so no collision check runs. All 194 rows pass. The sibling collision check is the guard against two sets sharing a key at a path.

**Fix.** Add a leg whose sibling collides: a first card on K-free seeds that puts B0r0 at @0, made with `--seat-map B,…`, given as `--sibling`. Expect exit 1 with today's collision refusal. Keep the X leg, and assert that X's "the order of a move from" output is unchanged from a first-card run's.

## Minor

1. [build] **M08: the kept-hot-child warning's negative leg is vacuous.** `fj1_hot_room_keeps_child_warning` checks HN1, which replaces the hot seat and so can never warn. Fix: `lacks(stderr, "keeps hot child")` on `fj1_hot_carry_over_kept_hot_key`'s exit-0 run. It is a warning only; no card changes.
2. [build] **M10, step H's unasked history.rs change: the shape-local `j` is unpinned.** Every fixture has j == s. Reaching it needs a hot seat in a shape k > 0 whose local index differs from its card seat. Fix: one HN variant with shape 1 `wsh(or_d(pk(@2),…))` over seats [0,2].
3. [build] **M22: AT82's length clause is unpinned.** No leg gives `--hot-child B:12` for a B/24 entry. Fix: add that leg and expect AT82 SameChild.
4. [stop-5] **F07: the accepted `card <n>: ` prefix is pinned by no test,** although STOP 11 documents it for seven verbs. It fails closed, but the message no longer names the card. Fix: one row per verb class, `--card <broken checksum>`, with stderr starting "card 2: ".
5. [build] **create's "`--card` value 1:" against the other verbs' "card 2:" for the same value** (brief item). It fails closed and names the value. Two numberings for one argument; grade Minor; it goes to WORDING_REVIEW.
6. [build] **`fj1_kit_room_line_at53_at54`:** "no note begins seat @1/@2 but the two lines…" checks the two lines only if they are present. Fix: `has_line` both.
7. [build] **`fj1_read_no_room_line_at_room_0` and `fj1_verify_at11_none_without_keys` assert no exit code.** A run that refused early would pass the `lacks`. Fix: `exit(&o, 0)`. (Both passed at RED.)
8. [build] **`fj1_chain_room_is_the_chains` uses a substring.** It checks "15 slots of room are free", which AT2 or a wrong set id would also pass. Fix: `has_line(at1(15,&n.set_id))`.
9. [build] **`fj1_decode_kind_from_rounds`: the SC equality holds by construction** (SC's strings equal R's), even if both are empty. The R4 export lines are not pinned to lines 0 and 1. Fix: as in the helper report: explicit `report_lines` and `ls[..2]`.
10. [build] **`fj1_read_room_line_handout_stderr` does not check "stdout unchanged but for AT13".** Fix: compare with the run's stdout with AT13 removed.
11. [build] **`fj1_succ_kit_sheet_new_kit_retired_seat`:** the export's exit is unchecked and `base` may be empty, so the subset loop is vacuous. Fix: `exit(…,0)` and `!base.is_empty()`.
12. [build] **`fj1_succ_kit_sheets_changed_seats_only`:** the loop over S's seat-check values has no non-empty assert. Fix: assert the key set.
13. [build] **`fj1_succ_order_and_at14`:** `lacks("the order of a move")` cannot fail, since S has no sibling. Fix: run it with `--sibling N`.
14. [build] **`fj1_succ_room_successor_makes_card`:** the link uses `matches!(Successor{..})`. Fix: assert N's pred_digest and pred_set_id. Also, `room_line_before_at76`, `explicit_convention_path_round` and `no_path_convention_then_runs` accept any path refusal. Fix: name the expected path.
15. [build] **`fj1_add_at5_hot_shape_runs` (:971-986) and `kit_sheets_new_seats_only` (:1352, `||`):** the loops may be empty. Fix: count asserts and `&&`.
16. [build] **`fj1_hot_kit_sheet_new_kit_part`:** the §5c hot-child label line is never asserted. Also, `fj1_hot_replace_next_child` does not check `header.rounds`. Fix: `has_line` the label; assert `rounds == [(2,1)]`.

## Nit

1. fj1_kits.rs:248-249 has dead code: `let fp_ = seed('F', 2); let _ = fp_;`.
2. `in_order` (fj1_common:1756) accepts equal positions, so two identical wanted lines are satisfied by one line.
3. `m12_fold_usage_error_closed_list`: the new entries (`("create/chainrun.rs", "--supersedes")`, `("procedure.rs", "")`) record whatever literal the scanner finds next, not each site's message. The per-file site count still binds. This is a scanner limit from before J1.
4. `fj1_hot_at84_then_each_remedy` passes `--seeds` in the first command, as plan line 5268 does. TRACE's text omits it. Align the TRACE text.

## Checked and clean

- **Re-pins.**
  - The 13 snapshot files change only by AT1 +1, AT53 +1, AT54 +1 and the slot line. `verify_oh_seeds.snap` changes by AT11 +2.
  - The `.rs` re-pins (`b1_items` AT1 strip, `fi4_shapes` AT1/AT11, `m13a_create_print_table_fixed`, the `fh_items`/`fi10` help tests) match P.6.
  - `m11_verify_vec_swapped_map` matches STOP 6 Q3.
  - The codec re-pins (`m4_header`, `fi1_layout`, the vector JSON, `m9_guard`) are the plan's RED edits for canonical rule 1.
  - None hides a master regression: each is strict equality, or adds only J1 lines.
  - The printed texts equal the spec: AT1, AT53 (with K-D1 quoting), AT54 and the slot line.
- **Guard.**
  - `fj1_base/*.json` was committed only at RED. It holds no J1 line, and all 77 runs exit 0.
  - `SEAT_CHECK_LINES` swaps exactly six base lines, each found exactly once. It then compares the whole stream for equality, and checks each new value against the card's `verify --seeds` seat check.
  - `j1_line` filters head lines only, so a master line cannot vanish unnoticed.
- **STOP helpers.**
  - `stderr_is_but_seed_prints` and `first_line_but_seed_prints` drop only lines that start "seed " and contain " read as ".
  - `lines_starting` matches unindented create lines.
  - None of them can hide a change outside those lines.
- **STOP rulings in the tests.** STOP 1, 3, 4, 5 Q1-Q3, 6 Q3-Q6, 8 Q1/Q3/Q4, 9 leg 2 and 10 are implemented as ruled (the helpers checked each, and mutations M01-M06 and M13 confirm the code-side rulings are caught).
- **Refuted helper claim.** "The surplus rule is unpinned" is false: M09 fails 9 rows.

C / I / M / N: 0 / 5 / 16 / 4
