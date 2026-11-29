batch-3 plan: 849 lines, 11 steps, 25 rows, 0 must-decides

# mr-batch-3 slim build plan, author report (plan PR #120, branch `plan/batch-3`)

Author: Opus, xhigh, 2026-10-29. Brief `coordinator/briefs/batch-3-plan-author.md`.
Worktree `/scratch/code/shibboleth/mr-plan-batch-3`, from `spec/batch-3` at `532a6354` (GREEN, held).
Builds `CARGO_TARGET_DIR=/scratch/cache/batch-3-plan-target`, Rust 1.85.0 on PATH, never `--release`.

## Commits (each pushed)

- `3dfd2970` FOLLOWUPS: new `mr-batch-3-spec-r2-deferred-minors` (r2 M-1, M-2, N-1; titles verbatim, checked by script 3/3; `deferred-minor`, owning phase "mr-batch-3 build"; M-1 marked pre-answered by the plan's rows).
- `3a5eed17` `design/PLAN_build_batch-3.md` (849 lines, no code) and `design/PLAN_build_batch-3-coverage.tsv`.
- `5b69cb31` `scripts/plan-gate-batch-3.sh` (371 lines), its gate output and RED demo in the message.
- This report.

## The plan

- **Steps (11):** 0 (worktree, re-check); 1 AT5 (3a, the Critical); 2 AT4 (4); 3 label ties (1); 4 `upgrade` (5); 5 `verify` parentage (6); 6a/6b/6c the tip in a rerun (7) by verb group (`create`; `address`/`member`/`current`; `export` with `--height`); 7 toolkit manual; 8 bookkeeping and phase close. RED then GREEN per step; step 1 has a golden commit between them (the four fj3 hashes copied from §13).
- **Rows: 25 new.** The 17 TRACE B3 rows plus 8 plan rows:
  - two pre-answer r2 M-1: `b3_rerun_tip_export_coin_warning_text` (d) and `b3_rerun_tip_export_mixed_text` (b);
  - six cover a sentence no TRACE row asked: `b3_at4_at5_hot_seat_text` (with a hot seat), `b3_extra_plate_later_card_for_spend_runs` (member every form), `b3_extra_plate_later_card_export_unchanged`, `b3_upgrade_funded_unsearched_md1_keys_text` (without `from_keys`), `b3_rerun_tip_test_network_forms_text` ((b) and (d) test-network forms), `b3_rerun_tip_bare_verbs_text` (`lost-or-stolen`, `decode`).
  - Each row names its RED state and one mutant. The gate list holds 51 names: the 25, the 12 tests that change, 13 controls and `every_test_file_is_listed` (count 2).
- **Tests that change:** all of §13's list, each in its step's RED. The three signature-only tests and `fj1_add_at5_text`/`fj1_succ_at4_at5` follow D3: the signature moves in the RED with the parameter unused.
- **TRACE D2:** the 8 plan rows go into TRACE's B3 section in their step's RED, each with a `trace-runs-rows.txt` class. No new allowlist line. Step 8's count row: B3 25 rows (P 6, W 5, O 14), Total 3,629 to 3,654.
- **Coverage map: 146 entries.** 78 name a row, 39 "covered by" existing tests, 21 name a step (non-test obligations), 8 "not this plan's". All 146 quotes occur in the spec (script).
- **Build impact (1)-(9):** each mapped to the GREEN that closes it (§7). (8) closes at the landing.

## Finding by measurement (decided as process, D1; the reviewer should check it)

TRACE's COIN0 fixture says `SeedSpec::tag(i, m13b_common::TAG)`. Measured at `532a6354` with a throwaway test (worktree removed):
- With those seeds, `mr address <COIN0> --network signet …` exits 1: "mr: seat @0, letter A: no given seed has its fingerprint; seed 1 has this letter but fp 472e815c, not the card's 5bd0c5f2: …".
- With pr54's seeds (`m11_common::TAG`, the card's own owners), signet gives exit 0 (shape id cb627467). Mainnet with 972000/1793000000 gives TRACE's GREEN exactly: `address (receive, index 0, shape 0 (id cb627467)): bc1qu3w0hrdan…h6msc5`.

The plan uses `m11_common::TAG`, and RED 6b corrects the TRACE line. No product text is affected.

Other measurements the plan rows rest on (same probe, `mr` and `mk` from `532a6354`):
- **CO's odd form in `export` with a tip:** exit 1. It prints today's bare (b) 7 times: 5 on stderr, 2 on stdout. Its second remedy, followed on mainnet, gives exit 0.
- **COIN0 `export` with the signet tip:** exit 0, the bare (d) once. Followed on mainnet: exit 0, no warning.
- **`lost-or-stolen` and `decode` on COIN0:** the bare (d).
- **U5K/U5KS (fully keyed):** today's no-`<k>` text.
- **COA `export --card CO` with XP0 and L:** exit 0. Card 1's seat @0 line is untied, card 2's "tied by `--seat-check`".
- **COA `member --for-spend`:** exit 0, the untied line on stderr.
- **COA's fingerprints:** [Some(1b2d827a), None, Some(c022b94b)].
- **HNQ1:** AT4 shows FP_SEATS "@0, @1 and @2"; its shape 1 uses the hot seat.
- **The test-network (b) on MULTI on main, and (d) on a coin-1 card on main:** today's bare forms. (d) followed on signet: exit 0.

## Machine checks (run on this branch)

**Resolution.**
- 38 backticked paths: all resolve (`b3_items.rs` and this report are new; the toolkit and coordinator paths resolve in their repos).
- 102 snake_case names: every one occurs in `crates/`, `scripts/`, `ci/`, the spec, TRACE or FOLLOWUPS, except the 8 new plan rows.
- The 17 TRACE B3 rows sit at L7559-L7575.
- 26 existing gate rows: each matches its count (`cargo nextest list`: 1 each; `every_test_file_is_listed` 2).
- 87 «…» quotes of the plan: 87 found in the spec or TRACE.
- Toolkit chapter lines cited at `eddc20f7`: L40, L4129-L4138, L4378-L4392, L4899, L6597-L6607 (grep).
- The md-codec rev `6cf6599a…` is in `Cargo.lock`. Toolkit master is still `eddc20f7`.

**The gate at this head** (`bash scripts/plan-gate-batch-3.sh`, once, before its commit; contents identical):
```
PASS  1  clippy 0.1.85 (4d91de4e48 2025-02-17); cargo-nextest 0.9.140
PASS  2  Summary [  90.772s] 4336 tests run: 4336 passed, 34 skipped
OWED  3  51 rows: 26 PASS at their counts; 25 MISSING: b3_at5_unchecked_text … (the 25 new rows)
PASS  4  doc tests: 3 passed, 0 failed
PASS  5  cargo fmt --check
PASS  6  cargo clippy -D warnings
PASS  7  cargo doc -D warnings
PASS  8  vendor-freshness: OK -- vendor/ satisfies Cargo.lock and both git sources are grounded.
PASS  9  trace-quote-check 0 new/191 allowlisted/0 stale; trace-runs-check 0 new; both test suites OK
OWED 10  16 owed "test not found: b3_" lines; 2 B3 entries in scripts/trace-quote-allowlist.txt
PASS 11  coverage map: 146 entries: 78 row, 39 covered by, 21 step, 8 not this plan's
PASS 12  plan: 17 TRACE B3 rows, all in the gate's 51 rows; 87 «…» quotes, 87 found
PASS 13  decide job: 5 checks
PASS 14  toolkit manual lint of the mr chapter at eddc20f7
PASS 15  regtest: Summary [  45.677s] 31 tests run: 31 passed, 0 skipped
RESULT: OWED (2 steps owe build work; nothing failed)   -> exit 3
```
New rows MISSING and the owed ledger lines are the expected plan-time state; everything else is green. Re-run after the script was staged: steps 11, 12 and 13 PASS (code-docs-check scans the tracked script).

**RED demonstration** (broken inputs in the scratchpad, removed):
- `GATE_STEPS=11 GATE_COVERAGE=<one quote altered>`: exit 1, `[gate] FAIL 11: coverage map: … BAD line 8: quote not in the spec: "A label's value ties the same chain key on the POSITIONAL card"`.
- `GATE_STEPS=3 GATE_PLAN=<every_test_file_is_listed count 3>`: exit 1, `[gate] FAIL 3: 51 rows: 25 PASS at their counts; FAIL: every_test_file_is_listed (want 3 PASS, got 2 PASS, 0 FAIL)`.

## Must-decides

None. B3-MD1 was decided (c) by the architect. The deferred minors are pre-answered in plan §3 as the brief asked.

## What the gate does not cover (for the review brief)

- Whether each row's test asserts its TRACE Rule cell and the plan's text (review).
- The mutants (plan §4, run by hand at each GREEN).
- That a RED's rows fail for the reason the plan gives (the builder pastes the lines).
- CI's Windows and macOS jobs.
- The toolkit repository's own CI: its manual workflow's audit, the flag-lint mutation test, and the PDF/HTML builds.
- Printed text in the toolkit chapter (its lint checks flags only).
- FOLLOWUPS statuses (plan step 8 greps them). The gate does not read `design/FOLLOWUPS.md`, so it needs no code-docs exemption.

Rows still uncovered, by choice (plan §11):
- `create` and `upgrade` printing text (d);
- `member --for-spend`'s (d);
- (a) followed to a pass (spec r1 M-2, deferred);
- (c)'s "for another network" form.

## Scratch

The probe worktree `/scratch/cache/batch3-plan-probe/wt`, its directory and target, and the build and list logs were removed (`git worktree remove --force`, `rm -r --`). The gate run removed its Core extract `run.9e19dz`. The designated target `/scratch/cache/batch-3-plan-target` is kept, with the gate logs in `plan-gate-batch-3/`.
