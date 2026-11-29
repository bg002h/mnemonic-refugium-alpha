pregate: PASS
J1 plan pre-r3 gate, `design/PLAN_build_fold-j1.md` at head `a0b60b16`.
Scratch worktree off `53113fef` (removed), branch `design/` and `scripts/` copied in, toolchain 1.85.0 first on
PATH (`clippy 0.1.85`), `MR_REQUIRE_TOOLS=1`. Each run captured once to a file. The plan was not edited.

## Checks
```
step 0: the four greps: 3 / 1 / 17; mk --version: mk 0.13.0
step 0: the 31 citation `grep -cF` lines: 31 x `1`
python3 scripts/plan-edits.py --root <scratch> design/PLAN_build_fold-j1.md --step L --check: all 1 edit(s) apply
the plan's §2 item check (37 True): `37 True`; §2 vs B `resolved <G?>` lines: 42 checked, 0 mismatches
apply (sequential, --step X): L 1; header literal script: 20 sites (list as the plan says), total 20;
  D 31 (16 files), R 44 (11), E 8 (5), U 1; fold-j1-identity.py: wrote 6 cards; 1.6 script: Total 3054 -> 3248;
  FJ1 row grep: 194; trace-quote-check after D,R,E,U: same line as below;
  W 31 (6), C 10 (2), fold-j1-identity --check: matches (6 cards), A 18 (8), S 1, H 9 (6), V 16 (10), K 4, P 15 (11);
  pages: `pages exit 0`, `root_procedures.in unchanged`, fold_j_pages.in first line as the plan says;
  B 43 (placeholder --subst for RED GW GS GH GV GX GK GP), TRACE placeholder sed + grep -c 1, M 2 (TKPR TKSHA RED GP)
edit blocks per step (parse of the plan): A18 B43 C10 D31 E8 H9 K4 L1 M2 P15 R44 S1 T13 U1 V16 W31 (Y1 Z1 unused options)
1.6: Total 3054 -> 3248 (expected 3248); FJ1 rows 194 (expected 194)
trace-quote-check after D,R,E,U,B,M: 4049 rows, 0 new, 194 allowlisted, 0 stale, 0 unparsed; exit 0
trace-quote-check (branch): 4042 rows, 0 new, 199 allowlisted, 0 stale, 0 unparsed
test_trace_quote_check.py: OK; test_plan_edits.py: OK
cargo build --locked --all-targets (blocks only): exit 0
cargo fmt --check (blocks only): exit 0
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features: exit 0
cargo clippy --locked -p mr-codec --lib -- -D warnings (0.1.85, blocks only): exit 0
```

## Snippets inserted (S2, S2b and the r2 ones, taken from the plan's own blocks)
- `kits.rs` (in place): `KitCard.chain_hot` and `addendum_seats` with their `KitCard::new` lines; `seat_seed`
  with `self.hot.or(self.chain_hot)`; `check_roles` x3 (child-letter test, `used` clause, seat-loop skip);
  `build_kits` `plated`/`keyed`/plate loop/`keyed.len() == plated.len()`/`unkeyed`; `RemintChain` (with
  `hot_kept`) and `RemintInputs.chain` (+ `chain: None` in create.rs's literal); K.5 item 3's kept-hot-seat
  `format!`.
- `seating.rs` (in place): `Seater::bare_unused`, `would_fill` and `bc` tests, over a `Seating.unused` stand-in
  field (plus its two literals).
- Stand-in module `mr-cli/src/scratch_gate.rs` (`chainrun` is only `touch`ed):
  the A-4 item 6 `create.rs` block (compiles; rustfmt shows no diff inside the block), `SuccessorHotIn` with
  `free` and `free_list` plus an item-4 call to `at17_first`/`at15_hot_parent`, S-3 item 3's `fp_seat`
  expression.
```
cargo build --locked --all-targets (snippets in): exit 0
cargo fmt --check (snippets in): diffs only in the stand-in scaffolding (scratch_gate.rs, its `mod` line); none in
  kits.rs, seating.rs, create.rs or the pasted plan blocks
cargo clippy --locked -p mr-codec --all-targets -- -D warnings: exit 0 (and --lib: exit 0)
nextest -p mr-codec -E 'test(/fj1_chain/)': 3 run, 3 passed
nextest -p mr-codec -E 'test(/kits/) | test(/m10a/) | test(/fi_final/)': 276 run, 276 passed
nextest (MR_REQUIRE_TOOLS=1, -E 'not test(/fj1_/)', snippets in): 3736 run, 3725 passed, 11 failed, 64 skipped
  failed (same 11 as r2): gs_items::gs_create_height31_output_unchanged, pe_items::pe_create_height_table_output_unchanged,
  m13a_fold_r5 x8 (block_table_not_masked, decaying_units_unchanged, golden_create_unchanged,
  nums_template_unchanged, older12_template_unchanged, role_beside_phrase_word, stress_template_unchanged,
  word1_block_line_kept), m1_cli::corpus_drift_gate
```

## Differences from the r2 gate output
None in any count or exit code. Two r2 lines not re-run: the dedupe-disabled `probe`, and the S2b scratch probe
test (277th test), both author-made throwaway code with no command in the plan; the 276 existing tests pass.
Not covered (as r2): every leg needing `--addendum-to`, `--supersedes` or `--replace` (unbuilt); `chain_hot` and
`addendum_seats` on a real addendum run; the stand-in `Seating.unused`; X4 and S-3 item 3's gate (prose).
