C=0 I=3 M=5 N=0

# Review r1: JF8 run-what-you-print backfill (8dfd13b4..b0b9ddd1, toolkit bb685fba)

Reviewer: independent, adversarial, read-only. Worktree `mnemonic-refugium-review-runprint` at b0b9ddd1. Scope narrowed mid-review by owner ruling (2026-10-06 21:25 UTC, "stop reviewing at 0C/0I"): Criticals and Importants are reported in full; Minors already found are listed briefly and were not hunted.

## Findings

### I-1. `jf8_rp_c8_the_md_notes_followed_give_the_command_that_md_runs` skips its md-cli run silently

`crates/mr-cli/tests/jf8_runprint.rs:1015-1021`:

```rust
match crate::jf8_pr64::run_md(&cmd) {
    Some((rc, t)) => { assert_eq!(rc, 0, "{cmd}: {t}"); assert!(t.contains("wsh(or_d("), "{t}"); }
    None => eprintln!("no md-cli binary: {cmd} not run"),
}
```

`run_md` returns `None` when `MR_TEST_MD_BIN`, or `/scratch/cache/ci-tools/bin/md` by default, is not a file. `.github/workflows/ci.yml` installs no md-cli, so in CI the printed `md descriptor` command is never run and the row still passes. Its other half (the `--as descriptor` parenthesis) does run. Table line 40 claims "md-cli exits 0 with the descriptor"; in CI that claim is a false PASS. Measured: with `MR_TEST_MD_BIN=/nonexistent/md` the row passes and prints `no md-cli binary: … not run`.

### I-2. Table line 41 counts two silently skipping rows as "already run"

Line 41 (the md descriptor command, `mr-cli/src/member.rs:686`) is marked "yes" on `jf8_pr64::jf8_pr64_8_plates_for_every_seat_print_the_from_mk1_command_and_md_runs_it` and `jf8_pr64_8_a_fully_keyed_card_prints_the_plain_command_and_md_runs_it`. Both have the same `None => eprintln!("no md-cli binary: {cmd} not run")` arm (`jf8_pr64.rs:1332` and `:1397`). Without md-cli each row only checks that the text is present, which is a pin. So the line's only "run" coverage is absent in CI. This is the class the whole-round review found, and it reaches this table's "already run" count: the true count is 28 lines plus one that is env-dependent, not 29.

### I-3. `jf8_b_advice::follow` falls back to an in-process mint, so printed `mk encode` commands are not run in CI

`crates/mr-cli/tests/jf8_b_advice.rs:218-244`: when `mk_bin()` finds no binary (`MR_TEST_MK_BIN`, else `/scratch/cache/ci-tools/bin/mk`; CI has neither), `follow` skips `sh -c` and mints only through `mint_in_process`. That parses just `--xpub`, `--origin-fingerprint`, `--origin-path` and `--policy-id-stub` from the printed text. An unknown or extra flag, or a shell-level defect, is never seen.

Mutation proof (scratch copy): I appended ` --bogus` to the printed bag-step route at `mr-codec/src/kits.rs:2567`.
- With mk 0.13.0 present, `jf8_rp_b4a_bag_step_route_run_under_mk_mints_the_kit_plate_in_both_forms` FAILS (jf8_b_advice.rs:233, mk exit != 0).
- With `MR_TEST_MK_BIN=/nonexistent/mk`, the same row PASSES.

Affected rows whose advice line is a printed `mk encode` command:
- `jf8_rp_b4a_*` (line 12)
- `jf8_rp_d8_the_record_offers_mk_encode_*` (line 48)
- the already-run `jf8_b_advice::jf8_pr64_9_printed_commands_followed_literally_pass_verify` (line 11, which printed "no mk-cli binary" 9 times in the no-tools run)

The table says "real mk runs the line" for each of them. The plate's outcome is still asserted, so the row is degraded rather than empty, but the printed command itself is not run. Under the rule, that is a pass without running. Rows that use `follow` only to mint kit plates for other assertions (c2, c11 ×3, `jf8_badv_m3`, b4b, d25, whose `mk encode` text the test builds itself) are not advice runs and are not counted here.

Suggested direction (not prescribed): make md and mk required when `CI` or a `MR_REQUIRE_TOOLS` flag is set (panic instead of `eprintln!`), and install md 0.20.3 and mk 0.13.0 in the CI job, mirroring `MR_REQUIRE_BITCOIND`.

## Advice table: the fixed checklist line, followed literally

The line is taken from `create`'s closing checklist and its placeholders are filled by text substitution. Where the clause applies and the kit holds no mk1 plate, ` --keys THEIR_KIT_MK1_PLATES` is removed as the clause says. Each command was run with `bash -c`, `fish -c` and `zsh -c` (MULTI 2-of-3, testnet).

| Card (roles) | Holder | Clause printed | Kit plates | bash | fish | zsh |
|---|---|---|---|---|---|---|
| alice=creator:A, bob=cosigner:A,B,C | bob (co-signer, every seed) | yes | none | verify: passed | verify: passed | verify: passed |
| + dave=cosigner:B | bob | yes | none | passed | passed | passed |
| + dave=cosigner:B | dave (co-signer with plates, 2 values) | yes | 2 | passed | passed | passed |
| + carol=heir:C, `--heir-card carol=open` | bob | yes | none | passed | passed | passed |
| same | carol (open heir) | yes | 2 | passed | passed | passed |
| + carol=helper | bob | yes | none | passed | passed | passed |
| same | carol (helper) | n/a | - | the line does not address a helper; a plain helper has no checklist line (only an executor does) | | |
| kits(true) + carol=open (every kit holds a plate) | bob, carol | no (spec text unchanged) | 1 / 2 | passed | passed | passed |
| kits(true), carol sealed | bob | no | 1 | passed | passed | passed |
| `--no-fingerprints`, bob=cosigner:A,B,C (device-record form, outside the fix) | bob | no (`"THEIR_DEVICE_RECORD"` keeps `--keys` non-bare) | none | passed* | passed* | passed* |
| `--no-fingerprints` + dave=cosigner:B | bob, dave | no | none / 1 | passed* | passed* | passed* |

\* with one quoted record per held seat; see M-5.

The row `jf8_rp_c11_the_cosigner_line…` also checks that the line as printed, with its placeholders empty, exits 2.

Logic check. `closing_keys_may_be_empty` zips `roles` with `kits.kits`, which `build_kits` builds in role order, so the two are aligned. `Kit::mk1` is empty exactly when the role covers every seat; an executor-mode heir is excluded as closed. When every seat is covered, the kit needs a record if and only if some seat is undeclared, and in that case `device_record` and `keys_may_be_empty` are never both true. So the clause never strips `--keys` from a line that also carries `"THEIR_DEVICE_RECORD"`. No wrong card or bare `--keys` was found: **no Critical.**

Sibling sweep. I grepped `mr-cli/src` and `mr-codec/src` for `--keys THEIR…`, `--keys …KIT…` and `EXECUTOR_KIT_PLATES`. Results:
- guard.rs:2957 (changed).
- guard.rs:2992 (executor: a helper's kit holds every seat's plate).
- guard.rs:3101 (always carries `"THEIR_DEVICE_RECORD"`).
- kits.rs:2303 (record).
- kits.rs:2374/2379/2405 (executor's kit plates).
- kits.rs:2394 (open heir: create refuses an heir holding every seed).
- kits.rs:2911 (sealed heir: same).
- sibling.rs:1226 (ST-C9, spec-verbatim; it is bare at a co-signer kit holding every seed, but it already lacks `--seeds` there).
- seating.rs (already fixed).
- verify.rs:895 `HEIR_FALLBACK` (always has `"HEIR_RECORD"`; ruled out the same way but not listed in the sweep, M-4).

Every sibling is either changed or correctly ruled out.

## Silent-skip list (all of jf8_runprint.rs and every file holding an "already run" row)

I grepped jf8_runprint, jf8_items, jf8_pr64, jf8_b_advice, jf8_d_items, jf8_c_r1, jf8_c_r2 and the m11/m12/m13a common modules for `return`, `env::var`/`var_os`, `is_file`/`exists`, `#[ignore]`, `cfg(`, `eprintln!` and `Command::new`. I also ran every `jf8_` row (208) with `MR_TEST_MK_BIN` and `MR_TEST_MD_BIN` pointed at missing paths: 208 passed.

1. `jf8_runprint.rs:1020`, `jf8_rp_c8_…`: md run skipped (I-1).
2. `jf8_pr64.rs:1332`, `jf8_pr64_8_plates_for_every_seat_…_and_md_runs_it`: md run skipped (I-2, counted "already run").
3. `jf8_pr64.rs:1397`, `jf8_pr64_8_a_fully_keyed_card_…_and_md_runs_it`: md run skipped (I-2, counted "already run").
4. `jf8_b_advice.rs:241`, `follow`: mk run replaced by an in-process mint (I-3). It reaches `jf8_rp_b4a`, `jf8_rp_d8_the_record_offers…` and the already-run `jf8_pr64_9_printed_commands_followed_literally_pass_verify` as advice runs, and other rows only for kit-plate minting.

Not skips: `jf8_items.rs:526/530` (`right_or_refused` returns its verdict and the callers assert it), `:879/:906` (parser), `m13a_common:151/172`, `m12_common:81/251` (helpers), `jf8_d_items.rs:1292` (asserts that a file exists). No `#[ignore]` and no env gate in any of these files.

## Minors (filed, not hunted)

- **M-1.** `jf8_rp_c12_…` follows the cannot-restore lead only to the kit text: it checks the ms1-plate line and the child's fingerprint on the heir's seat-key line, but nothing restores the child from that plate.
- **M-2.** `jf8_rp_d29_…` expands the library's `card_length_words`, not the `card length` line `create` prints in the kit.
- **M-3.** Table line 14 (`jf8_d_r8_26`): the "typed binding mints the card" half re-runs the fixture's own args. It does not read the `(typed @j)` off the kit lines.
- **M-4.** The sibling sweep does not list `verify.rs:895` `HEIR_FALLBACK`. It is ruled out the same way, since it always carries a record.
- **M-5.** Not a defect of this fix. On a `--no-fingerprints` card a co-signer holding every seed needs one record per seat, but the line's placeholder is the singular `"THEIR_DEVICE_RECORD"` (kit note lines 105-107 say three records). The line passes when each record is given quoted. This is the singular-placeholder class (ST-C8).
- Also noted: the cosigner row's mutation (clause always off) is caught only at the text assertion (line 1301). Its left-out run comes from the test's own `replace` and does not depend on the clause. This is acceptable, because the fix is the clause and the follow is run.

## Verified

- 24/24 `jf8_runprint` rows pass with mk 0.13.0 and md 0.20.3 present. All 208 `jf8_` rows pass with both tools absent, which is the measurement behind I-1 to I-3.
- Mutation spot-checks in a scratch copy (7 rows, all FAIL at the expected site):
  - b9a: signet changed to main in the rerun line; fails at :367.
  - d19: 111 changed to 112; fails at :1636.
  - b9b: recipe value zeroed; step (1) exit at :474.
  - c11 executor: `--keys` changed to `--seeds`; fails at :774.
  - c11 cosigner: `closing_keys_may_be_empty` forced false; fails at :1301.
  - c2: bag label's export loses THEIR_KIT_SEAT_CHECKS; fails at :713, not tied.
  - a1 re-mint note: `--digest` changed to `--set-id`; fails at :1140.
- Plus the I-3 bogus-flag mutation, which fails with mk and passes without it.
- I read all 24 new rows. Apart from I-1, I-3 and M-1/M-2, each executes the printed `mr` command (`run_printed` through `sh -c`) or follows the lead and asserts an exit code, `verify: passed`, the set id and digest, or the next refusal.
- "Already run" spot-check (11 of 29): lines 2, 14, 16, 18, 26, 37, 41, 53, 56, 57, 59. Ten hold. Line 41 is false without md (I-2). Line 14 is weak (M-3).
- The 5 n/a lines (10, 20, 22, 24, 45) print no runnable command: confirmed from their quoted text. Line 47 is not run and is attributed to ST-C11, which the errata cite (E58 N-3, and the backfill subsection at SPEC_ERRATA:14105).
- TRACE: 24 `jf8_rp_*` rows, each appearing once, exactly matching the 24 `#[test]` fns. 216 `#[test]` fns across `jf8_*.rs`, all in TRACE, against JF8 = 216. The Total row's columns 99+1084+125+524+226+215+415 = 2688 = Rows, and the per-phase column sums match the Total row.
- Manual bb685fba: its clause text is byte-identical to the binary's `, leaving `--keys` and THEIR_KIT_MK1_PLATES out when their kit holds no mk1 plate,`, and its condition (no device record; a co-signer holding every seed on a card with fingerprints) matches `closing_keys_may_be_empty`.
- Cleanup: scratch copy, probes and the target dir `/scratch/code/shibboleth/review-target-runprint` were removed. The worktree is unchanged (`git status` clean).
