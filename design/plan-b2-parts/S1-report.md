# S1 report: mr-batch-2 test section 1 (items 1, 2, 3)

Branch `sec/b2-s1` (local), on tests base `b37ba612`: `8cc50617` s1: tests,
`bee6cf7f` s1: TRACE and lint lists, then this report. RED src = D
`53b68195`, GREEN src = C `e005fd1a` (the base's own src).

7 rows written (block `// ---- section S1 begin/end ----` of
`crates/mr-cli/tests/p13s_items.rs`, helpers prefixed `s1_`), 6 tests
changed, 0 rows added (legs added to an existing row instead, see (c)),
0 STOPs, 0 candidate B2-PLAN-OPENs. `jf8_runprint.rs`' `kit_plates` and
`kit_values` are now `pub(crate)` and used from the S1 block.

## (a) Rows and changed tests

Mutations are in (a2). "RED at D" is the first failing assertion with D's
src in place (`dfinal.txt`).

| row | file | new/changed | (R)/(P) | RED at D (first failing assertion) | mutation | runs lint verdict |
|---|---|---|---|---|---|---|
| p13s_move_step2_text | p13s_items.rs | new | R | `assert_eq!` on step (2)'s line: D prints "…, and run `mr verify MR1_CARD --network signet --digest d4f03899a3daf80e` and `mr verify MR1_CARD --network signet --keys …` at each kit, …" | S1.M1, S1.M2, S1.M3 | runs a printed command |
| p13s_move_step2_cosigner_runs | p13s_items.rs | new | R | `expect("the pointer to the closing checklist")`: D's step (2) has no pointer | S1.M2 | runs a printed command |
| p13s_move_step2_helper_runs | p13s_items.rs | new | R | `expect("the seedless form")`: D's step (2) has no "(an executor's or a helper's), " | S1.M3 | runs a printed command |
| p13s_seatmap_closed_heir_text | p13s_items.rs | new | R | `assert_eq!` on E's seat 0 line: D's line ends "… at their kit before the first deposit", without the clause | S1.M4, S1.M5, S1.M6 | runs a printed command |
| p13s_seatmap_closed_heir_runs | p13s_items.rs | new | R | `assert!(seat0.ends_with("; heir carol, whose card is sealed or with an executor, checks this seat instead …"))`: no clause at D, so nothing sends Carol to her seat-key lines | S1.M4 | runs a printed command |
| p13s_addition_step2_runs | p13s_items.rs | new | R | `code(&v, 0)` on the line's first command run as printed: D prints `mr verify --digest dfb52d995e817f1e`, exit 2, stderr "error: the following required arguments were not provided:" (TRACE's RED) | S1.M7 | runs a printed command |
| p13s_successor_step2_runs | p13s_items.rs | new | R | `code(&v, 0)`: D's `mr verify --digest 82436f12287f5fb4`, exit 2, the same stderr (TRACE's RED) | S1.M8 | runs a printed command |
| jf8_rp_c11_the_moves_step_2_run_as_printed_at_a_kit_holding_every_plate_passes | jf8_runprint.rs | changed (span count 2 → 3; carol's run takes `cmds[2]`, the seedless form) | — | `assert_eq!(cmds.len(), 3)`: left 2 | S1.M3 | (not a p13s row) |
| m13a_create_print_order_of_move | m13a_create_sibling.rs | changed (the line's old span → the new) | — | `assert_eq!` on `ls[at + 2]` | S1.M1 | — |
| pr42_sibling_order_step2_bare | m13a_create_sibling.rs | changed (`has` of the new span) | — | `has`: missing the new step (2) | S1.M1 | — |
| pr37_create_order_of_move_kit_lines | pr37_build_readings.rs | changed (`starts_with` "… and at each kit run `mr verify …`") | — | `assert!(ls[at + 2].starts_with(…))` | S1.M1 | — |
| jf8_pr64_11_the_sibling_move_step_2_takes_the_kit_values | jf8_pr64.rs | changed (`has` of the new span) | — | `has`: missing the new span | S1.M1 | — |
| jf9_verify_commands_name_card | jf_items.rs | changed (`has` of the new span) | — | `has`: missing the new span | S1.M1 | — |

What the rows check beyond the Rule cells as TRACE had them:
- `p13s_move_step2_cosigner_runs` keeps both of TRACE's RED legs as refusal
  pins at C: the step's seedless form filled at Bob's kit (exit 1, first
  `mr:` line begins "mr: seat @1, letter G: no seed and no plate given"),
  and the checklist line with his X plates added (exit 1, "mr: the seating
  rule fails: plate 3 at seat @0's path m/270028'/1'/0' carries fingerprint
  5436d724, but the card declares 244c267a for seat @0: "). Each command
  comes from Y's printed text.
- `p13s_seatmap_closed_heir_runs` keeps TRACE's RED as a refusal pin at C:
  seat 0's command followed literally at Carol's kit, through
  `jf8_c_r1::follow_typed_line` (exit 2, "error: a value is required for
  '--keys <mk1…|records>...' but none was supplied").
- `p13s_addition_step2_runs` also checks the order's lines 1 and 3 against
  the spec's text, as the Rule's "(lines 1 and 3 unchanged)" says.
- Measured fixture values match TRACE: X 228fcfb56eafb25c / 6b22cefade83128f;
  Y and YD 18e7cbcb12f204e3 / d4f03899a3daf80e; E and E2 e748cfb8e403e236.
  E's digest, which TRACE does not give, is 917a2d111af2f3d1 (measured;
  no row pins it). A dc872c589994621c / dfb52d995e817f1e; S
  39bfa5f7e710d3fb / 82436f12287f5fb4. Kit counts are as TRACE says: Bob Y
  has 2 plates and 2 values, Dave YD 3 and 3, Alice E 1 and 1, and Carol E
  has 1 "seat key:" line.

### (a2) Mutations (one line each, on C's src, measured: applied, rows run, reverted; `git status --short crates/*/src` empty after)

- S1.M1: `crates/mr-codec/src/app/create/sibling.rs:1295`: `and at each kit run {v} --digest {digest}`` -> `and run {v} --digest {digest}``. Kills p13s_move_step2_text and all six changed tests except jf8_rp_c11.
- S1.M2: `sibling.rs:1295`: `the closing checklist below gives its holder` -> `the closing checklist gives its holder`. Kills p13s_move_step2_cosigner_runs, p13s_move_step2_text, m13a_create_print_order_of_move, pr42_sibling_order_step2_bare, jf8_pr64_11_…, jf9_verify_commands_name_card.
- S1.M3: `sibling.rs:1295`: `{v} --keys THEIR_KIT_PLATES THEIR_KIT_SEAT_CHECKS`, each` -> `{v} --keys THEIR_KIT_PLATES`, each`. Kills p13s_move_step2_helper_runs (its run ends without "verify: passed"), jf8_rp_c11_… (the same, line 884), p13s_move_step2_text, and the four `has`/`assert_eq` tests.
- S1.M4: `crates/mr-codec/src/app/create.rs:3881`: `"; heir {one}, whose card is sealed` -> `"; heir {one} whose card is sealed`. Kills p13s_seatmap_closed_heir_text and p13s_seatmap_closed_heir_runs.
- S1.M5: `create.rs:3885`: `mr_codec::seeds::and_list(more)` -> `mr_codec::seeds::and_list(&{ let mut m = more.to_vec(); m.sort(); m })`. Kills p13s_seatmap_closed_heir_text, at the E3 leg (`--role` order "carol, fay and erin" against sorted order).
- S1.M6: `crates/mr-codec/src/seating.rs:5934`: `if !seat_lines {` -> `if true {`. Kills p13s_seatmap_closed_heir_text at the E4 leg: the seat held only by a closed heir loses its seat-line command.
- S1.M7: `crates/mr-codec/src/chain_text.rs:265`: `run `mr verify MR1_CARD --network {net} --digest {d}`, MR1_CARD the kit's copy of this addendum's` -> `run `mr verify --digest {d}`, MR1_CARD the kit's copy of this addendum's`. Kills p13s_addition_step2_runs (exit 2).
- S1.M8: `chain_text.rs:276`: the same change in the successor's line. Kills p13s_successor_step2_runs (exit 2).
- No kill, noted: `crates/mr-codec/src/kits.rs:3707` `if !holders.iter().any(|r| !closed(r)) {` -> `if false {` survives every row. No CLI output can kill it. A seat whose seed only closed heirs hold never enters `letters.unverified`: `seating.rs:5934` keeps it out, so `closed_heirs_holding` is never called for that seat. The guard is defensive only; S1.M6 pins the behaviour it stands for. The plan may want a codec unit test if it wants the function's own contract pinned. This is not a finding against the spec.

## (b) STOPs

None. At C, every text the program prints for items 1, 2 and 3 matches the spec's text exactly: §7 *Siblings* step (2); the §5c clause in its one-heir, two-heir and three-heir forms; the seat-line form at E4; and §5d's lines 1, 2 and 3 of the order of an addition and line 2 of the order of a successor.

## (c) TRACE cell changes (commit `bee6cf7f`)

1. `fj1_add_order_commands_run` (re-quote, Build impact (14)): Line `L20735` -> `L21944`. Quote -> "At each kit, run `mr verify MR1_CARD --network <net> --digest <d>`, MR1_CARD the kit's copy of this addendum's strings, and `mr verify` with that kit's seeds and plates and `--card` for every other card of this set". Its quote-allowlist entry is dropped. The test is unchanged and passes at C.
2. `jf8_pr64_11_the_sibling_move_step_2_takes_the_kit_values` (re-quote): Line `L18463` -> `L28902`. Quote -> THEIR_KIT_SEAT_CHECKS the `--seat-check` arguments the kit's new notes give. This is the gloss the row's Rule names; the old quote's span is gone from §7. Its quote-allowlist entry is dropped.
3. `p13s_seatmap_closed_heir_text` Rule. The old end, "; X (no closed heir) prints no such clause", is replaced, after the E2 sentence, by: "; E3 (E plus `--role fay=heir:P --role erin=heir:P`, fay's flag first): seat 0's line ends "; heirs carol, fay and erin, whose cards are sealed or with an executor, check this seat instead with the seat-key lines their kit notes give" (three names, in `--role` order); E4 (`--seat-map P,A,H`, E's keys, `--role alice=creator:P,A --role bob=heir:H --heir-card bob=sealed`): seat 2, whose seed only the closed heir bob holds, reads exactly "seat 2: letter H typed, not checked against a seed (block `hybrid` … `lend`): the holder of that seed must run `mr verify --network signet --seeds \"THEIR_OWN_SEED\" --seat-lines \"THEIR_KIT_SEAT_LINES\"` at their kit before the first deposit" (its seat-line command, no clause); run what you print: Alice's fill of E's seat 0 command, as `p13s_seatmap_closed_heir_runs` runs it: exit 0, "verify: passed"". Why each part changed:
   - X's leg is dropped (plan §3.3, review r1 N-2): X has `--seeds`, so it prints no "seat map unverified" line, and the leg was vacuous. E's seat 1 and seat 2 lines, already in the cell, are the controls.
   - The E3 leg covers the three-name form and the `--role` order (lesson 8): the order is stated, and a leg must disagree with alphabetical order to test it.
   - The E4 leg covers Build impact (2)'s "A seat held only by closed heirs keeps its seat-line command and gets no clause" (the brief's required leg). It passes at D too, as a control.
   - The Alice run is the FOLLOWUP's "its test also runs Alice's fill".
4. `p13s_seatmap_closed_heir_runs` Rule (plan §3.3, review r1 M-3). "Carol (executor-mode, seed P, no card): the seat-key check her kit notes give, `mr verify --network signet --seeds "<P>" --seat-lines <a file of her kit's "seat key:" lines>`: exit 0," -> "Carol (executor-mode, seed P, no card), following seat 0's clause: the closing checklist's line for an heir whose card is sealed or with an executor ("each heir whose card is sealed or with an executor runs `mr verify --network signet --seeds "THEIR_OWN_SEED" --seat-lines "THEIR_KIT_SEAT_LINES"` at their kit"), its command taken from that line, THEIR_OWN_SEED P's ms1 plate and THEIR_KIT_SEAT_LINES a file of her kit's "seat key:" lines: exit 0,". The rest of the cell is unchanged.

Lint lists: the 7 owed `test not found` lines of these rows are deleted from `scripts/trace-runs-allowlist.txt`, and nothing is added (every row is (R) and is judged a run).

## (d) Added rows

None. The two missing inputs I found (three names with the `--role` order, and the seat held only by closed heirs) are legs of `p13s_seatmap_closed_heir_text`, recorded in its Rule cell (c3).

## (e) Candidate B2-PLAN-OPENs

None.

## (f) FOLLOWUPS deferred minors naming these rows or texts

- `mr-batch-2-spec-r1-deferred-minors` M-3: built with `p13s_seatmap_closed_heir_runs`, whose command comes from the closing checklist's closed-heir line and fills THEIR_KIT_SEAT_LINES from a file. Its Rule cell is fixed (c4).
- `mr-batch-2-spec-r1-deferred-minors` N-2: built with `p13s_seatmap_closed_heir_text`, whose controls are E's seat 1 and seat 2 lines. The X leg is dropped, not kept "beside" them as the disposition reads, because it checks nothing (the brief's call). Propose rewording the disposition to say so.
- `mr-jf8-cd-deferred-minors` ST-C9 (the move's step (2) refused at a seed-holding kit): built with `p13s_move_step2_cosigner_runs`. Its first RED pin is ST-C9's reproduction, kept as a refusal.
- `mr-jf8-cd-deferred-minors` re-check r3 N-1 (already moved to `mr-pre1013-sweep-importants` item (2)): built with `p13s_seatmap_closed_heir_text` and `_runs`.
- `mr-r262-deferred-minors` M-6 ("beside such a kit" has no antecedent): stays Minor and can close as resolved by spec PR 115's text. §5c now reads "held both by an open holder's kit (the creator's, a co-signer's or an open heir's) and by the kit of one or more heirs …", which is the suggested fix. Nothing printed carries the phrase.
- `mr-fold-j1-spec-r1-deferred-minors` M-1 (the orders' `mr verify --digest <d>`; already moved to `mr-pre1013-sweep-importants` item (3)): built with `p13s_addition_step2_runs` and `p13s_successor_step2_runs`.

## (g) Commands and result lines

Environment: toolchain 1.85.0, `CARGO_TARGET_DIR=/scratch/cache/batch2-sec-1-target`, `MR_REQUIRE_TOOLS=1`. Captures are in `/scratch/cache/batch2-sec-1-gate/`.

- At C: `cargo nextest run --locked -p mr-cli --no-fail-fast -E 'test(/(^|::)(<7 rows>|<6 changed>|fj1_add_order_commands_run)$/)'` → `14 tests run: 14 passed, 3124 skipped` (`cfinal.txt`).
- At D: `git checkout 53b68195 -- crates/mr-codec/src crates/mr-cli/src`, then the same filter without fj1_add_order_commands_run → `13 tests run: 0 passed, 13 failed, 3125 skipped` (`dfinal.txt`). `git checkout HEAD -- crates/mr-codec/src crates/mr-cli/src`, and `git status --short crates/*/src` printed nothing.
- Mutations: `python3 -I <scratch>/mut.py`, each applied, run on the 13 tests and reverted; results are in (a2) and `mut-M*.txt`. `src clean` afterwards.
- `python3 -I scripts/trace-runs-check.py` → exit 0: "796 printed-command rows (listed "printed"): 173 run a printed command, 600 run nothing printed, 23 name a test not found; 623 misses: 0 new, 623 allowlisted; 0 stale allowlist entries; 32 rows listed "not printed"; 0 stale rows entries; advisory check: 819 rows flagged (141 by their quote, 234 by a run note, 424 by a hint, 503 by their test), 0 not listed; 0 unparsed".
- `python3 -I scripts/trace-quote-check.py` → exit 0: "4254 rows with a Quote column: 3631 quote spec text, 623 cite none; 189 rows with a quote the spec does not hold (191 pieces: 0 new, 191 allowlisted); 0 stale allowlist entries; 0 unparsed".
- `cargo fmt --check` → exit 0.
- `cargo clippy --locked --all-targets -- -D warnings` → exit 0.
