Claude Sonnet 5.5 (claude-sonnet-5-5)

# W1b build: mr-sitting under the 8 MiB memory lock, option B (light track)

Worktree `/scratch/cache/wt-mr-w1b-memlock`, branch `build/w1b-memlock`, from origin/master 2d461b5ed. Source: the
architect report `architect-w1b-memlock.md` (coordinator commit 56dc2e2f9). Scope: S1-S5, S7, S8. S6 (per-language
word index) is not built; filed as `w1b-memlock-m4`. Spec texts 3 and 4 (W1T) left to the coordinator.
Logs: `/scratch/cache/build-w1b-memlock/`.

## Commits (all trailers name Claude Sonnet 5.5, claude-sonnet-5-5)
- 8f188587a test(RED): rows R1, R1b, R2, R3 and the two flips (ms_start_hardening_real, ms_walk_hardening_secret_paths)
- 56be93103 fix S2: `mallopt(M_ARENA_MAX,1)` first in `main`; `WORKER_STACK` = 1 MiB
- 86ec28c20 fix S3: `install_signals_with`, `SIGNALS_STACK` 64 KiB, handlers only after a good spawn
- a9fef7f0d fix S4: `lock_writable` (mlock2 MLOCK_ONFAULT of each rw?p map line, then mlockall FUTURE|ONFAULT)
- d53ad0cbb fix S5: `valve.rs` (global allocator, munlockall once, `take_report`), shown by `LineUi::say` and `Tui::say`
- aaec09fe8 fix S7: spec §3.3 step 4 + valve sentence, §2.1; §18.2 and TRACE flips; TRACE rows R1, R1b, R2, R3;
  CLAUDE.md hazard and api.rs:6,95 "(mr-sitting: 1 MiB, measured)"
- 06846680d design: FOLLOWUPS `w1b-memlock-m4`, `-m5`, `-m6`, `-n1`
- the report commit follows alone.

## RED (run on 8f188587a, logs red-final.log, red-plant-r2.log)
- FAIL wipe::w1b_signals_tests::ms_w1b_signals_spawn_fails: `assertion left == right failed: signal 2, left: 94889666801872 right: 0`
  (R3's seam in the RED commit keeps the head's order; S3 reorders it)
- FAIL rootchild::ms_w1b_lock_holds_8m, rootchild::ms_w1b_sit_locked_at_start, rootchild::ms_start_hardening_real,
  walk::ms_walk_hardening_secret_paths: ST-HARD-01 `lock its memory in RAM (Cannot allocate memory (os error 12))`
- `Summary 6 tests run: 1 passed, 5 failed`; the one pass is R2 (head: the lock fails at the call, RED by plant only).
- R2 plant (lock step B without the allocator's retry, reverted): FAIL closing::ms_w1b_valve_unlocks,
  `memory allocation of 33808 bytes failed`.

## GREEN
S3: `PASS ms_w1b_signals_spawn_fails` (1 run). S4: 5 run, 5 passed (R1, R1b, both flipped rows, ms_start_hardening_warning).
S5 (whole mr-sitting suite, s5.log): `Summary 227 tests run: 227 passed`, all four ms_w1b_ rows PASS.

## Build gate on the final head (each command its own log, `rc` at the end)
| job / command | log | rc | summary |
|---|---|---|---|
| test: `cargo nextest run --locked -j 8 --workspace --all-targets --all-features --no-fail-fast` | nextest-ws | 0 | 5028 tests run: 5028 passed, 34 skipped (no timeouts) |
| test: w14s2 inventory self-test, `nextest list`, `w14s2-api-inventory.py --nextest-json` | api-inv-test, api-inv | 0, 0 | ok |
| test: `cargo test --locked --workspace --doc --all-features` | doctest | 0 | ok |
| parity: `cargo nextest run --locked -j 8 -p mr-sitting -E 'test(/^parity::/)'` | parity | 0 | 69 passed |
| clippy `-D warnings`; fmt `--check` | clippy, fmt | 0, 0 | clean |
| doc, `RUSTDOCFLAGS="-D warnings"` | doc | 0 | ok |
| vendor-freshness + its test | vendor1, vendor2 | 0, 0 | (4/4) OK |
| decide: run-decision-test, shared-ci sha256, code-docs-check.test, code-docs-check, pr-merge-check.test | rundecision-test, shared-ci, codedocs-test, codedocs, merge-check-test | 0 each | 52 passed; code-docs ok (529 files) |
| trace workflow: quote-check test + run, runs-check test + run | trace-quote*, trace-runs* | 0 each | 0 new, 0 stale |
| regtest: Core 31.1 via ci/regtest/get-core.sh (pinned SHA ok), `scripts/regtest-spend/run.sh` | regtest | 0 | ok |
| manual-mr: `cargo build --locked --bin mr`, toolkit lint.sh at pin e43333df (on toolkit master first-parent) | manual-build, manual-lint | 0, 0 | `[lint] OK`, root-shaped 17 cases |

Notes: the manual lint was run with `~/.local/bin` off PATH, because a local cspell checks 0 files and fails the lint where CI has no cspell
CI installs none of those tools.
Mutation gate not run (brief). The CI mutation self-tests that exist (run-decision, code-docs, pr-merge-check, trace checks) all ran.
Left to CI: `test-windows` and `test-macos` (this host is Linux; `mr-sitting` compiles to its ST-START-10 stub there; the Windows job is skipped on a draft).
No `.github/` edit; no manual change (no printed text or flag moved); no `ci/toolkit-manual.rev` bump.

## Findings status
M-1 (signals thread) and M-2 (stick text at default limit) are closed by this build. M-3 is the coordinator's. M-4, M-5, M-6, N-1 filed.

## Choices to check (not product text; the report left the identifier or placement open)
- Names: `WORKER_STACK` (main.rs), module `valve.rs` with `Valve` and `take_report()`, `lock_writable` (hardening.rs).
- TUI half of S5: the report's scratch code hooked only `LineUi::say`. Here `take_report()` returns the ST-HARD-01 text and `Tui::say` pushes it as lines
  of the current screen before the text (spec §3.7 wording "a line of the current screen"); no TUI row covers it (R2 is line mode).
- R3's seam exists in the RED commit with the head's order, so R3 fails there; the architect planted instead.
- The `W1B_MEMLOCK` env read in `tests/common/mod.rs` (R2's 3 MiB limit) is the architect's helper, kept.
- The spec's own §18.2 table holds `ms_start_hardening_real` (flipped); the other four rows are plan rows and live in TRACE only.

STOPs: none.

C / I / M / N: 0 / 0 / 0 / 0
