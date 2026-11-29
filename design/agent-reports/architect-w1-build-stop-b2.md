architect claude-opus-5-5: 3 answered; 0 prior rulings changed

# Architect: W1 build STOP-B2 (S3 source scans name main.rs)

Model: Claude Opus 5.5 (claude-opus-5-5). Head b2de96673. All runs are in the clone /scratch/cache/arch-w1b2
(CARGO_TARGET_DIR /scratch/cache/target-arch-w1b2*, cargo 1.85.0 = rust-toolchain pin, `--locked`, nextest).
Patch: /scratch/cache/arch-w1-stop-b2.patch (plan, TSV, gate header only; sha256 a4d8d32e...; `git apply --check` OK
on the worktree).

## Q1. Yes: exactly those three values, in S3's own commit

Ruling: the builder's three edits, nothing else in those two tests. Why: §2.1 puts `finish` (its `f.code ==
exit_codes::USAGE`, lib.rs:378; its `f.keep` read, lib.rs:386) and `install_panic_hook` (lib.rs:368) in lib.rs, and
`run_main`'s clap mapping stays in main.rs:48. A closed list that names the file the code now lives in keeps each
guard's intent (one site, a new site fails). A scan widened to "lib.rs or main.rs" would accept a second site; rejected.
Exact texts:
- `crates/mr-cli/tests/m12_fold_e45.rs` L314: `        ["common.rs", "exit_codes.rs", "lib.rs", "main.rs"],`
- `crates/mr-cli/tests/m13a_fold_r5.rs` L849: `    assert_eq!(uses(".keep"), ["lib.rs:1"], "the one reader of `keep`");`
- `crates/mr-cli/tests/m13a_fold_r5.rs` L860: `    assert_eq!(uses("panic::set_hook("), ["lib.rs:1"]);`

GREEN on S3 head with the edits (arch-w1b2-green.txt):
`PASS m12_fold_e45::m12_fold_usage_error_closed_list`, `PASS m13a_fold_r5::m13a_fold_r5_single_writer_source_scan`,
`2 tests run: 2 passed`. The whole m13a test passes, so no later assertion past L860 names main.rs.
Plants (scripts in /scratch/cache/arch-w1b2-plants/, each reverted after):
- P1 new file `src/plant.rs` `pub const PLANT: u8 = crate::exit_codes::USAGE;` + `pub mod plant;`: m12 FAIL,
  `left: ["common.rs", "exit_codes.rs", "lib.rs", "main.rs", "plant.rs"]`.
- P2 second `.keep` reader in main.rs: m13a FAIL "the one reader of `keep`", `left: ["lib.rs:1", "main.rs:1"]`.
- P3 lib.rs:368 set_hook removed: m13a FAIL, `left: []`, `right: ["lib.rs:1"]`.
- P4 second `std::panic::set_hook(` in main.rs: m13a FAIL, `left: ["lib.rs:1", "main.rs:1"]`.
Fold: no separate commit; the edits go in S3's commit (S3 has no RED commit, and the suite is its guard).

## Q2. Plan text (in the patch)

Section 5 CHANGE block gains (needles checked at 6e93ca316 by the gate):
```
CHANGE crates/mr-cli/tests/m12_fold_e45.rs 314 ["common.rs", "exit_codes.rs", "main.rs"],
CHANGE crates/mr-cli/tests/m13a_fold_r5.rs 849 assert_eq!(uses(".keep"), ["main.rs:1"]
CHANGE crates/mr-cli/tests/m13a_fold_r5.rs 860 assert_eq!(uses("panic::set_hook("), ["main.rs:1"]);
CHANGE scripts/trace-runs-check.py 249 MAIN_RS = Path("crates") / "mr-cli" / "src" / "main.rs"
CHANGE scripts/test_trace_runs_check.py 1632 (src / "main.rs").write_text(text, encoding="utf-8")
CHANGE .github/workflows/trace.yml 33 - 'crates/mr-cli/src/main.rs'
CHANGE .github/workflows/trace.yml 47 - 'crates/mr-cli/src/main.rs'
```
plus a section 5 bullet naming S3's edits; S3's "run unchanged" becomes "run unchanged but the three source-scan lines
of section 5"; section 9 and the gate's check-9 header say `.github/` is ci.yml "and the CHANGE-listed
workflows/trace.yml" (the gate code needs no change: CHANGE files are already in `changed_ok`, gate L241); the TSV's 7
S3 owner cells say "unchanged but the three S3 source-scan lines of plan section 5".
Gate, plan mode, clone at the plan commit bf39906fb + patch (arch-w1b2-gateP.txt):
`RESULT: PASS (0 misses; 867 coverage rows; 112 spec rows; 141 plan rows; 17 filters; mode plan)`, last line `GATE PASS`.
At the build head b2de96673 plan mode gives 2 misses with and without the patch (FILTER sitting 23 vs 0; w1-bi-01
resolved): build progress past S2, not the patch; no CHANGE miss there either.

## Q3. Two more CI breaks the builder has not reached (S3's gate = full CI)

(a) trace job: `scripts/trace-runs-check.py` reads `enum Command` from main.rs (L249, `check_verbs` L1343-1350).
At S3 head: `trace-runs-check: .../crates/mr-cli/src/main.rs: no `enum Command``, rc=2 (at S2 a4e5cf482: rc=0); the
enum is now lib.rs:116. Ruling (S3's commit): L249 `"main.rs"` -> `"lib.rs"`, the same word in comments L60, L269,
L1344; `scripts/test_trace_runs_check.py` L1632 writes `"lib.rs"` (docstring L1626); `.github/workflows/trace.yml`
L33 and L47 `'crates/mr-cli/src/main.rs'` -> `'crates/mr-cli/src/lib.rs'` (else a verb added in lib.rs never
triggers the job; a `.github/` change, said in the PR description). Run: trace-runs-check rc=0 ("0 new" misses);
its unittests `Ran 65 tests ... OK`; plant (a `Rotate` verb in lib.rs's enum): rc=2, "mr's verbs are ['create',
'rotate', ...".
(b) doc job (`RUSTDOCFLAGS=-D warnings cargo doc --locked --workspace --no-deps --document-private-items
--all-features`): rc=101 at the head, two errors:
- `crates/mr-cli/src/lib.rs:277` (S3): "public documentation for `card_out_of_variadics` links to private item
  `VARIADIC`". Fix: `of [`VARIADIC`] flags` -> ``of `VARIADIC` flags``.
- `crates/mr-codec/src/sitting/plan.rs:107` (S1, cdac0ba4b): "`write` is both a function and a macro". Fix:
  `[`write`]` -> `[`write()`]`.
With both as scratch edits: doc rc=0. Both are src files the gate allows; no plan text (S3 already requires
"`cargo doc` clean"). The builder makes them in S3's commit.
Also checked at the head and clean: clippy `--workspace --all-targets --all-features -D warnings` rc=0;
`cargo fmt --all --check` rc=0; `cargo test -p mr-cli --doc` 0 tests, ok. Other `main.rs` names in the test tree:
all.rs L345-367 (test-dir targets), pr48_build.rs L8 and m13a L999 (comments), m5_props.rs L130: none scans src/main.rs.
spec-gate-mr-sitting.sh L444 reads main.rs at the fixed 4e927cc7: unaffected.

## Open item for the coordinator (not blocking)
Spec §19 says "`cli_tests` unchanged" and §2.1 "the whole `cli_tests` suite is the check"; §2.1's own move forces the
three scan lines. Proposed erratum E-SIT-5 (spec errata, coordinator fold): "§2.1, §19: `cli_tests` unchanged means
every output test; the source scans that name the moved file (m12_fold_e45 L314, m13a_fold_r5 L849, L860) follow
`finish` and `install_panic_hook` into `lib.rs`." The TSV row's quote stays the spec's text.

Counts: 3 answered; 0 prior rulings changed; 0 Critical, 0 Important (the CI breaks are build-gate misses caught before
the gate, fixed in S3), 1 open item (E-SIT-5 fold).

## Essential files
- crates/mr-cli/tests/m12_fold_e45.rs:305-316; crates/mr-cli/tests/m13a_fold_r5.rs:845-861
- scripts/trace-runs-check.py:58-62,249,269,1343-1360; scripts/test_trace_runs_check.py:1625-1650
- .github/workflows/trace.yml:25-48
- crates/mr-cli/src/lib.rs:275-278,365-392; crates/mr-codec/src/sitting/plan.rs:107
- design/PLAN_w1_sitting.md:503-560 (after the patch); scripts/plan-w1-sitting-gate.sh:176-184,239-250
