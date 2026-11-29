# Fold of review r1: build plan for spec PR 76 (fold I readings)

- **Report folded:** `design/agent-reports/plan-fold-i-readings-r1.md`, C/I/M/N = 0/3/6/6 (reviewed `7d505ffc`).
- **Fold commit:** `9e05752e` on `plan/fold-i-readings` (draft PR #79), one commit.
- **Author:** Opus 5.5, the plan's author. Effort is whatever the dispatch set; it is not stated here as fact.
- **Base:** the branch was rebased from `3e8edd0a` onto `origin/master` `69014623` (force-pushed with lease on `4bfe7099`). The plan, script and both earlier reports came through byte for byte (`git diff --stat 4bfe7099 d3204eb4` on those paths is empty). Pre-rebase shas: report commit `4bfe7099`, reviewed head `7d505ffc`. Post-rebase: report commit `d3204eb4`, so `git diff d3204eb4..9e05752e` is the fold alone.

## Findings and actions

| r1 id | Reproduced? | Action |
|---|---|---|
| I-1 | Yes. On `69014623`, `--step B --check` printed `B9 design/FOLLOWUPS.md: FAIL: its find block occurs 0 times, not once`. PR 78 changed only `design/FOLLOWUPS.md`. | Rebased onto `69014623`. B9's find block is master's Status line; its replacement ends `… were built by \`mr-fold-i-readings\` (GREEN \`<GREEN>\`))`, with no FI-12 clause. §1 "Base commit" names `69014623`, and step 0's `git diff --stat` runs against it. Code, spec, TRACE and allowlist are unchanged from `3e8edd0a`, so the spec-line citations "at `3e8edd0a`" still hold. §7 records the re-run. R1-R15, G1-G6 and B1-B8 apply unchanged. |
| I-2 | Yes. A fresh Bash call resolves `/usr/bin/cargo` 1.98.1 and `clippy 0.1.98`, and starts in the caller's directory. The tool runs zsh, which matches the plan's POSIX assumption. | Every shell block of step 0 (second block) and steps 1, 2 and 3 now starts with `cd /scratch/code/shibboleth/mr-fold-i-readings-build && export PATH=$HOME/.rustup/toolchains/1.85.0-…/bin:$HOME/.cargo/bin:$PATH && cargo clippy --version`, and the expected clippy line is restated. §1 gives that setup line. §4 adds "Run each fenced block as one Bash call; never split a block across calls". The step 3 gate writes `target/gate/clippy-version.txt`, and the close message pastes that file in place of the hard-coded "clippy 0.1.85". Step 3's placeholder `grep` moved into the apply block, because an inline command run on its own would also lose the cwd. Steps 4 and 5 are unchanged: step 4 already runs `cd`, and neither runs cargo. |
| I-3 | Yes. The new `scripts/test_plan_edits.py` failed 2 of 3 tests on the old script: `--subst GREEN=` exited 0 and wrote `resolved ` with no hash. | `plan-edits.py` now refuses an empty VALUE with exit 2 and `plan-edits: --subst 'GREEN=': VALUE is empty`, and its docstring says so. After the fix the test passes 3 of 3, and `--step B --subst RED= --subst GREEN= --check` on the real plan exits 2. The reviewer's extra step 3 hash-length and post-apply count greps were not added, since the dispatch scoped I-3 to the script and its test. |
| M-1 to M-6, N-1 to N-6 | Not checked (not folded). | One FOLLOWUPS entry each, listed below. |

One defect came from the fold itself and was caught by its own gate. The first draft of the M-2 entry quoted the literal `` `resolved <RED>` ``, which made step 3's placeholder grep print a line once B had been applied. The entry was reworded to "by the RED commit" before the commit, and the B apply plus grep was re-run (grep empty).

## Gate (69014623 + the fold, edits applied in the worktree, `target/` in the worktree, then reverted)

| Run | Result |
|---|---|
| step 0 | `clippy 0.1.85 (4d91de4e48 2025-02-17)`; diff --stat empty; quote check 3649 rows, 192 pieces: 0 new, 192 allowlisted, 0 stale; R 15, G 6, B 11 apply (`--check`) |
| RED (R applied, 15 edits / 6 files) | fmt clean; quote check 189 allowlisted, 0 new, 0 stale; `Starting 9 tests`; `9 tests run: 2 passed, 7 failed`; reasons as in step 1 (5 seats rows `no line`; the T6 row's whole text plus `mr: no kit holds seed D`; the hot note's `no note equals:`) |
| GREEN (G applied, 6 edits / 3 files) | fmt clean; `9 tests run: 9 passed` |
| B applied (11 edits / 3 files, stand-in hashes) | placeholder grep empty |
| nextest | exit 0, `3717 tests run: 3717 passed, 31 skipped` |
| doc | exit 0, `test result: ok. 1 passed; 0 failed` |
| fmt / clippy `-D warnings` (0.1.85) | exit 0 / exit 0 |
| vendor-freshness | exit 0, `vendor-freshness: OK -- vendor/ satisfies Cargo.lock and both git sources are grounded.` |
| trace-quote-check / its tests | exit 0, `3656 rows … 189 pieces: 0 new, 189 allowlisted); 0 stale allowlist entries; 0 unparsed` / `OK` |
| rows by exact name | exit 0, `9 tests run: 9 passed` |
| retired row | exit 4, `0 tests run`, `error: no tests to run` |
| regtest (nix Core 31.1) | exit 0, `31 tests run: 31 passed, 0 skipped`, `== Bitcoin Core daemon version v31.1.0` |
| toolkit manual (`4d703bb4` + T1-T5, 5 edits / 1 file) | `markdownlint-cli2`, `cspell`, `lychee --offline` exit 0 on `45-mr.md`. The full `make -C docs/manual lint` with `MR_BIN` set to the gate-built `mr` exits 2 on 10 `44-mk-cli.md` marker FAILs (`mk-cli after 0.13.0` vs pinned 0.14.0). The same 10 fail on clean `4d703bb4`, so they are pre-existing and none is in `45-mr.md`. |
| `scripts/test_plan_edits.py` | `Ran 3 tests`, `OK` |

After the revert, the branch differs from `69014623` only in the plan, `scripts/plan-edits.py`, `scripts/test_plan_edits.py`, `design/FOLLOWUPS.md` and the reports.

## FOLLOWUPS entries added (status `open` (tag `deferred-minor`), companion `mr-fold-i-readings`, owning phase none)

| Entry | r1 id |
|---|---|
| `mr-plan-fir-r1-m1` | M-1 commit-message files written after the block that reads them; push after a failed commit |
| `mr-plan-fir-r1-m2` | M-2 items (4) and (11) closed by the RED commit, not GREEN |
| `mr-plan-fir-r1-m3` | M-3 "the status file" unnamed |
| `mr-plan-fir-r1-m4` | M-4 step 5.3 deferred-minor line has no template |
| `mr-plan-fir-r1-m5` | M-5 T6 and hot-note rows use root 1 only |
| `mr-plan-fir-r1-m6` | M-6 no seats-lines row on a hot-seat card |
| `mr-plan-fir-r1-n1` | N-1 spec lines one off in R12 and §1 |
| `mr-plan-fir-r1-n2` | N-2 locale encoding and universal newlines in `plan-edits.py` |
| `mr-plan-fir-r1-n3` | N-3 `--step ""` matches every edit |
| `mr-plan-fir-r1-n4` | N-4 G2's ragged doc comment |
| `mr-plan-fir-r1-n5` | N-5 R10's retired-row Quote "—" style |
| `mr-plan-fir-r1-n6` | N-6 `'<the step 1 filter>'` placeholder |

## Addendum: I-3 remainder (fold commit `b907c4c9`)

The coordinator widened I-3 to cover r1's step 3 checks. Step 3 now chains `test ${#RED} -eq 8 && test ${#GREEN} -eq 8 && echo hashes-ok && python3 scripts/plan-edits.py … --step B …`, so B does not apply without two 8-digit hashes. After the placeholder grep it counts `resolved $RED` = 2 (B1, B5) and `resolved $GREEN` = 4 (B2, B3, B4, B8) in FOLLOWUPS, and ``RED `$RED`, GREEN `$GREEN` `` = 1 (B10) in TRACE.

One deviation from r1: its pattern ``grep -c "resolved \`$GREEN\`"`` counts **0**, because the B edits write `` `resolved <GREEN>` `` with the backtick before "resolved". It would always fail, so the plan uses `resolved $GREEN`.

Gate on 69014623 plus the fold: R and G were committed as temporary RED and GREEN commits, and step 3's block, taken verbatim from the plan with only the `cd` path swapped, ran under zsh. It printed `hashes-ok`, 11 applied, an empty placeholder grep and counts 2, 4 and 1; a short RED stops the chain with exit 1. The rest of the gate was unchanged: nextest 3717/3717 (31 skipped); doc 1 passed; fmt and clippy 0.1.85 clean; vendor OK; quote check 189 allowlisted, 0 new, 0 stale; rows 9/9; retired row 0 run (exit 4); regtest 31/31 on Core v31.1.0; `test_plan_edits.py` 3/3. On the toolkit, T1-T5 plus the three linters passed. The full `make lint` was not re-run because the T blocks did not change. The temporary commits were reset away and no force-push was used.

## Correction (2026-10-11, r4 fold, from the coordinator)

The gate table above calls the 10 `44-mk-cli.md` marker FAILs of the full toolkit `make lint` "pre-existing" on clean `4d703bb4`. They are not pre-existing on toolkit master: CI's `make lint` is green against the pinned mk-cli-v0.13.0, and the local FAILs came from the dev-build `~/.cargo/bin/mk`. The fix is to run the lint with `MD_BIN`, `MK_BIN` and `MS_BIN` set to `/scratch/cache/ci-tools/bin/{md,mk,ms}` (tag builds). Run that way with the build's `mr`, it exits 0 (measured in the r4 fold). Source: toolkit `design/agent-reports/mk-cli-lint-pr100-review-round-1.md`. The text above is left as written.
