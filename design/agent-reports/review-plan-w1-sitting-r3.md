**⚠** r3: 0C/3I/7M/1N
# W1 phases 1-3 plan, review r3 (FINAL)

Reviewer: Claude Sonnet 5.5 (claude-sonnet-5-5), reviewer, medium. Head e06fa8352 (plan base 6e93ca316). Scratch: `git archive` copy
`/scratch/cache/r3-w1/head`, `git clone` `/scratch/cache/r3-w1/clone` (the gate needs history), experiment copy `/scratch/cache/r3-w1/exp`.
Load average was ~250-280 during the run; long builds were slow.

## Run as printed (create-input table)
- S0 script-ancestor shell leg: prints `no script ancestor`, exit 0 outside `script`; under `script -qec ... /dev/null` prints `script ancestor`, exit 1. OK.
- `unshare -rnm true`, `prlimit --memlock=8388608 true` exit 0; `script`, `python3` present; `/sys/class/net` has non-`lo` devices. The wrapper
  `unshare -rnm sh -c 'mount -t sysfs sysfs /sys && exec ls /sys/class/net'` prints `lo`, exit 0. OK.
- Row table counted by script: 141 rows; codec 23; mr-cli 1; mr-sitting 114 non-family (106 integration + 8 unit) + 3 family rows; FILTER sum agrees.
  baseline arithmetic 138 + 40 = 178 agrees with plan L37 (filed w1-plan-r1-m1 adds `every_test_file_is_listed`).
- CHANGE needles: build.rs L75 = `"crates/mr-codec/src",` confirmed by reading; `grep -rn 'plates carry no passphrase'` outside design/vendor finds exactly
  the CHANGE list's files plus `w1p0_stop7_texts.rs:22` (a different span, ST-C-09, procedure text: not K16) and `error.rs:641` (S27). Complete.
- Every printed RED filterset (plan L177-190, 14 expressions) parses and lists under `cargo nextest 0.9.140` (`cargo nextest list -p mr-codec -E <expr>`,
  mr-codec standing in for the absent `mr-sitting`; all "Finished", no parse error). S1's printed command at this head lists 0 tests, as the
  plan's `FILTER mr-codec 23 0` says; the build must show 23 listed, 21 failing by panic (`unimplemented!`), the two REG rows
  (`ms_exit_codes_pinned`, `ms_fixtures_not_published`) passing. `PUBLISHED_TEST_TAILS` and `exit_codes::{SUCCESS,FAILURE,USAGE}` = (0,1,2) exist at base.
- Leg 15's swap (`swear` -> `scale`): index 1756 and 1536, both top-3-bits block 6, `scale` the block's first word. Correct.
- Vector file: `git show origin/main:design/fixtures/w2-hot-vectors.txt | sha256sum` = 1b6ceaab...5707 = the plan's VECTORS hash. Rows quoting
  CHILD B/12/0 (E, educate), B/24/5 (D, crash = C5WORDS) and B/24/1 (B) match the file.
- Closing-step audit (script over S0-S31 text vs the OWNED list): w1-bi-04 has no "Closes" in any step (finding I-2).
- Gate (`scripts/plan-w1-sitting-gate.sh`, plan mode): see the end of this report.

## Findings

### I-1 [plan] S3 (L78-84) cannot meet its own acceptance: the `pub mod` lib trips `missing_docs` 35 times; the fix is undecided
Location: PLAN L78-84 (S3: "`cargo doc` clean", "mechanical", "the mod lines of main.rs, each `pub`").
Failure (run, not read): a `lib.rs` of main.rs's `mod X;` lines made `pub mod X;` (plus `Cli`, `VARIADIC`, `parse_cli` which the modules reach
as `crate::Cli`, `crate::VARIADIC`) built in a scratch copy: `cargo check --locked -p mr-cli --lib` prints 35 `missing_docs` warnings
(33 "missing documentation for a struct field": the `#[command(flatten)] pub keys/seeds/...` fields of address.rs 6, create.rs 8, current.rs 2,
export.rs 3, lost_or_stolen.rs 1, member.rs 6, upgrade.rs 3, verify.rs 4; 2 "for a function" in lib.rs). `[workspace.lints.rust] missing_docs = "warn"`
is inherited by mr-cli, and the Final gate runs `cargo clippy ... -- -D warnings`: a red gate at the end, and the plan gives the Sonnet
implementer no instruction. The obvious local repair (add `///` lines) can change `mr --help` bytes, which S3 forbids ("no printed byte of `mr` changes").
Fix text (append to S3, after "`cargo doc` clean"): "`crates/mr-cli/src/lib.rs` starts with `#![allow(missing_docs)]` (precedent:
`crates/mr-codec/src/app/mod.rs` line 1): the `pub mod` lines make 35 `missing_docs` warnings that `-D warnings` would fail, and adding `///` lines to
flattened argument fields risks `--help` bytes. Add no doc comment in S3. S3's last check: `cargo clippy --locked -p mr-cli --lib -- -D warnings` exits 0."
Run as printed on the scratch copy with the `#![allow(missing_docs)]` line: `cargo clippy --locked -p mr-cli --lib -- -D warnings` exit 0 (rc=0 in
`/scratch/cache/r3-w1/exp2.out`). (The `--bin mr` half cannot be run before the build moves `main.rs`'s items.)

### I-2 [plan] (introduced in 91c57a91f; `git log -S` on both S11 and the Part-of lines) `w1-bi-04` is never closed by any step, so the Final `--built --full` gate reports a MISS
Location: PLAN L104 (S5 `Part-of: w1-bi-04`), L109 (S7 `Part-of: w1-bi-04`), L116 (S11 "Closes `w1-bi-05`." only); L554 says "`w1-bi-04` -> parts S5, S7, closed S11".
Failure: following S11 literally the implementer flips only `w1-bi-05`; the gate (`--built --full` requires every OWNED line `(resolved <step>)`,
gate L196-199) prints `MISS: OWNED w1-bi-04: status 'owed-to-build'`. Script check (steps text only): the only OWNED id without a "Closes" is `w1-bi-04`.
Fix text (S11, L116, replace the last sentence): "Closes `w1-bi-04` and `w1-bi-05`." Re-run of the closing-step script on the fixed text: no OWNED id left unclosed.

### I-3 [plan] Two S4/S8 RED rows have no GREEN step that makes them pass (placement: the row asserts something built later)
(a) `ms_sit_all_equal` (§9.5, Q9) and `ms_sit_published_drawn` (§9.5, AW 6, ST-D-17) are S8 rows (L245, L255) and the S8 printed set; S9 (L111-113) builds "§8.1 ... for
one drawn key on coins", passphrases, plates, I2, ST-END; §9.5's refusals are named only at S13 ("§8.3 method, §9.2-§9.5", L118). S9's GREEN cannot make "exactly its RED set pass".
(b) `ms_closing_i8_parse` (S4 RED, unit, `closing::argv` is `unimplemented!()`) is not in S5's GREEN list (L100-104); `closing`'s only mention
after S4 is S21 (L131, "§7.1 ... through `mr_cli::parse_cli`"). The S5 whole-suite run therefore keeps a failing S4 row until S21; the plan's rule is "a red suite blocks / never edit the test".
Fix text: S9 (L111-113) append: "and §9.5's refusals for coins (Q9's all-equal text with the prompt again, ST-D-17's published-vector test, an empty input
prompting again), which S13 reuses." S13 (L118) becomes: "GREEN: §8.3 method, §9.2-§9.4 (§9.5 was built at S9)." S5 (L100-104) append: "`closing::argv` (§7.1: I8's `arg` lines
through `mr_cli::parse_cli`, its `--network` equal to the plan's), making `ms_closing_i8_parse` pass." S21 (L131) then reads "§8.7, §7.1's use of `closing::argv`, §7.2 through ...".
No choice left to the implementer; if the architect prefers to move rows instead, `ms_sit_all_equal` and `ms_sit_published_drawn` go to S12 and the FILTER lines change
(sit_core 17 -> 15, sit_draws 8 -> 10): that is a ruling, so the text above is the recommendation.

## Minors and Nits (one line each)
- w1-plan-r3-m1 [plan] L1442 `ms_start_closing_flags` "plan-full.txt without `--closing-in`": spec L85 makes either flag alone clap's `requires` error (exit 2), so the test must omit BOTH flags to reach ST-START-08; say "with neither flag".
- w1-plan-r3-m2 [spec] ST-V-07 (spec L1185) prints the literal selector `--key A`; a hand-edited hand-back with key B and a hot child of letter B would be told to run `--key A`; write `--key <L>`. Unusual conditions: hand-edit plus letter collision; fails closed.
- w1-plan-r3-m3 [plan] the "stub = exit 101" of every RED reason (L173 and the table) relies on `main` mapping a worker panic to 101 as `mr` does (`worker.join().unwrap_or(101)`, main.rs L450); neither S5 nor spec §3.2 says so: add it to S5.
- w1-plan-r3-m4 [plan] `ms_sit_eof_stops` RED reason "exit 101" (L250) contradicts `ms_sit_drawn_coins`'s "stops after ST-START-06 (end of input, exit 1)" (L248): the same S7 stub cannot do both; the first likely passes its exit-code half at S8.
- w1-plan-r3-m5 [plan] L696 "no `runs.json` outside the 12 S28 lines": the gate checks only that the file is in the CHANGE list (gate L252), not the 12 lines; L145 says it correctly.
- w1-plan-r3-m6 [plan] S28 (L145) "Closes `w1-bi-12`" and S31 (L158) "w1-bi-12's manual part" both close it; S28 should say `Part-of: w1-bi-12`, S31 closes.
- w1-plan-r3-m7 [plan] L520 `common::mr_bin()` runs nested `cargo build` "with the test's CARGO_TARGET_DIR": nextest does not set it, so a target dir set by `.cargo/config` or the caller's shell variable is inherited only by accident; say "with the inherited environment (never set CARGO_TARGET_DIR)".
- w1-plan-r3-n1 [plan] S0 (L60-62) still does not list the script-ancestor shell leg (filed as r2-m2); it ran correctly as printed here (and prints `script ancestor`, exit 1 under `script -qec`).

## Gate and attribution
- Plan-mode gate run in a `git clone` of e06fa8352 (a `git archive` copy fails the spec gate for want of history; a first 900 s run was killed by my own timeout under load 280 and is not counted): `RESULT: PASS (0 misses; 859 coverage rows; 112 spec rows; 141 plan rows; 17 filters; mode plan)`, `GATE PASS`, all 17 filter counts as printed. Reproduces the controller's run.
- Origin of findings: [plan] (91c57a91f, Sonnet 5.5) 3I + 6M + 1N; [spec] 1M (ST-V-07's literal `--key A`); [fold-r1] 0; [fold-r2] 0. Neither Haiku fold introduced a defect; the I-1..I-3 and the r1/r2 rulings (I-3 sit/verify split, I-10 stamp, `key_a_line`) are applied consistently (legs 15, 16, 17, 18; S1, S2, S4, S5, S11).
- Not run (cannot before the build, and why): any `-p mr-sitting` RED command (package absent; expression syntax checked on mr-codec); `--built` gate; manual lint (no built `mr-sitting`; toolkit lint untouched by design); the workspace baseline `4761 tests listed` (full-workspace nextest list was still compiling at the load of this host when the report was written).
- Design concern (ungraded): the plan builds `ms_parity_*` as REG-MUT rows that pass at once, so the parity suite's only RED evidence is one hand-run scratch mutant; a committed mutant row would make it permanent.

**⚠** I-1 S3's `pub mod` lib fails `missing_docs` 35 times (clippy -D warnings) with no instruction. I-2 `w1-bi-04` is never closed. I-3 S4/S8 rows (`ms_closing_i8_parse`, `ms_sit_all_equal`, `ms_sit_published_drawn`) have no GREEN step.

0C / 3I / 7M / 1N
