**⚠ STOP at step 3 (gate): `cargo fmt --all --check` fails on the patch hunks. Steps 4 to 7 not run; nothing pushed.**

# Fold of review-w1b-memlock r1 into W1b (mr PR #194)

Authoring model: Claude Haiku 5.5, model id `claude-haiku-5-5`.
Worktree: `/scratch/cache/wt-mr-w1b-memlock`, branch `build/w1b-memlock`.
Start head: `a934e5947` (review report commit), matched the brief.

## Commits

- Step 1 and 2, test commit `b2d6d8bda` (`test: W1b review r1 I-1, I-2 rows`): `git apply` of `/scratch/cache/rv-w1b-rows.patch` (checked to apply, hunks unedited) plus the three TRACE_mr_sitting.md edits (`ms_w1b_sit_locked_at_start`, `ms_w1b_valve_unlocks`, new `ms_w1b_valve_tui_once` row), each old string matched exactly once.
- Step 6 report commit: see the log for its sha (committed alone, not pushed).

## Gate (step 3), each log in `/scratch/cache/fold-w1b-r1/`

- `cargo nextest run --locked -p mr-sitting -j 8`: rc=0, 228 passed, 0 skipped. New row `tui::ms_w1b_valve_tui_once` PASS. `closing::ms_w1b_valve_unlocks` and `rootchild::ms_w1b_sit_locked_at_start` PASS.
- `cargo fmt --all --check`: **rc=1 (FAIL)**. Diffs are in the patch's own hunks: `closing.rs:575` (the `let at = ...` and `assert!(ls[at + 1]...)` lines), `rootchild.rs:369` (`rw_p = it.next()...`) and `rootchild.rs:376` (`assert!(bad.is_empty(), ...)`), `tui.rs:750`, `:763`, `:769` (the `wait_screen` closures and the `let n = rows...` chain). The brief says not to edit the patch or its hunks, so I did not run `cargo fmt` to fix them.
- `cargo clippy --locked --workspace --all-targets -- -D warnings`: rc=0.
- `python3 scripts/test_trace_quote_check.py`: rc=0.
- `python3 scripts/trace-quote-check.py`: rc=0.
- `python3 scripts/test_trace_runs_check.py`: rc=0.
- `python3 scripts/trace-runs-check.py`: rc=0.

The two unit-test scripts are run by `.github/workflows/trace.yml` alongside the two checks the brief names, so they are included.

## RED by plant (step 4)

Not run. The brief stops at the gate failure.

## STOPs

1. **Gate fmt (rc=1).** The brief gives the patch hunks as fixed text and forbids editing them, so I cannot make fmt pass without departing from the brief. Decision needed: either the coordinator approves a rustfmt-only reflow of those hunks (a text change the brief does not give), or the patch is accepted with the fmt job failing. Until then the head is not gate-green.

Steps 4 (RED plants), 5 (FOLLOWUPS commit) and 7 (push) were not run because of this STOP.

## Findings

- Important (1): the fmt failure above. No Critical.


## Continuation

Model: Claude Haiku 5.5, model id `claude-haiku-5-5`. Head at start: `1545f7492` (over test commit `b2d6d8bda`), matched the continuation brief.

### Commit

- `15d10796b` `style: rustfmt the W1b review r1 rows`: `cargo fmt --all` (rc=0). `git diff --stat` touches only `crates/mr-sitting/tests/closing.rs`, `rootchild.rs`, `tui.rs` (38 insertions, 11 deletions). The hunks are line-break reflows of the patch's own lines; no test text, name, string or assertion changed. Log: `/scratch/cache/fold-w1b-r1/fmt-apply.log`.

### Gate on `15d10796b` (step 3, each log in `/scratch/cache/fold-w1b-r1/`)

- `cargo nextest run --locked -p mr-sitting -j 8` (`nextest.log`): **rc=100, FAIL**. Summary: 171/228 run, 170 passed, 1 failed. The failing test is `start::ms_sit_wipe_on_sigterm` (`crates/mr-sitting/tests/start.rs:390`, added in `3e42f328f`, not touched by this patch). The output printed `warning: the plates file could not be wiped (No such file or directory ...)` where the test expects the ST-END-03 line. The run was cancelled after this failure, so the rest of the suite did not run and the count of 228 was not reached.
- Re-run of that one test alone, three times (`rerun-sigterm-1.log` to `-3.log`): rc=0 each, 1 passed. The failure did not reproduce in isolation, which points to a race under `-j 8` load. I did not investigate or change it (not in the brief).
- `cargo fmt --all --check` (`fmt.log`): rc=0.
- `cargo clippy --locked --workspace --all-targets -- -D warnings` (`clippy.log`): rc=0.
- `scripts/test_trace_quote_check.py` (`test-trace-quote-check.log`): rc=0.
- `scripts/trace-quote-check.py` (`trace-quote-check.log`): rc=0.
- `scripts/test_trace_runs_check.py` (`test-trace-runs-check.log`): rc=0.
- `scripts/trace-runs-check.py` (`trace-runs-check.log`): rc=0.
- The new row `tui::ms_w1b_valve_tui_once` and the rows `closing::ms_w1b_valve_unlocks` and `rootchild::ms_w1b_sit_locked_at_start` were not reported as failing in the run; the run stopped before the full list, so the full pass of the row is not confirmed by the full run. (Each of the three rows passed in the first folder's run on `b2d6d8bda`.)

### RED by plant (step 4)

Not run. The brief requires all gate commands to pass before step 4, and the nextest gate did not pass.

### FOLLOWUPS (step 5), push (step 7)

Not run.

## STOPs

1. **Gate nextest (rc=100).** `start::ms_sit_wipe_on_sigterm` failed once under `-j 8` on `15d10796b`. The brief says the gate must pass (all pass), so I stopped. The test is outside the patch and passed 3/3 when run alone. Decision needed: re-run the full gate on the same head (a flake check), or accept the flake and file it, or fix the test's wipe race (a text change the brief does not give). Nothing is pushed.

## Findings

- Important (1): the nextest gate failure above (flaky test outside the patch; gate not green). The fmt failure from the first folder is resolved by `15d10796b`.

## Continuation 2

Model: Claude Haiku 5.5, model id `claude-haiku-5-5`. Head at start: `9c7f00906` (the first continuation's report commit), matched the brief.

### Gate (step 3)

Not re-run, as the brief says. The coordinator's five full `-p mr-sitting -j 8` runs on `15d10796b` (228/228 each) are step 3's nextest gate by its ruling. Their logs are in `/scratch/cache/fold-w1b-r1/flake/`, `head-1.log` to `head-5.log`. The `ms_sit_wipe_on_sigterm` failure from the earlier run is recorded as pre-existing (the ruling's 480-run repro), so it is not counted again here.

### RED by plant (step 4)

Unplanted, the three rows pass on `9c7f00906`: 3 passed (`/scratch/cache/fold-w1b-r1/red/base.log`).

- **(a)** `crates/mr-sitting/src/hardening.rs`: after the `perms` check in `lock_writable`, added `if !l.ends_with("[heap]") { continue; }` (only the `[heap]` line is locked). Run: `-E 'test(ms_w1b_sit_locked_at_start)'`. **FAIL** (rc=100, `/scratch/cache/fold-w1b-r1/red/a-plant.log`). Failing lines:
  - `thread 'rootchild::ms_w1b_sit_locked_at_start' panicked at crates/mr-sitting/tests/rootchild.rs:380:5:`
  - `unlocked rw-p mappings:`
- **(b)** `crates/mr-sitting/src/tui.rs`: deleted the `take_report` block in `Tui::say`. Run: `-E 'test(ms_w1b_valve_tui_once)'`. **FAIL** (rc=100, `/scratch/cache/fold-w1b-r1/red/b-plant.log`). Failing lines:
  - `thread 'tui::ms_w1b_valve_tui_once' panicked at crates/mr-sitting/tests/tui.rs:788:5:`
  - assertion "left == right" failed: Seed C (bob, cosigner)

Both plants were reverted with `git checkout --` and `git status --short` is clean.

### FOLLOWUPS (step 5): STOP, nothing written

The brief does not give the exact entry text for step 5, so I did not write `design/FOLLOWUPS.md`:

- The brief names an `Owned` field, and `design/FOLLOWUPS.md` has no such field. The W1 section's bullets (`w1b-memlock-m4` to `-n1`, lines 8923-8926) use a `(deferred-minor; <area>)` tag and free text. The brief gives no area tag for `w1b-memlock-r1-ma`, `-mb`, `-mc` or `-na`.
- The brief gives `sit-sigterm-double-wipe` a Status `open` and an Owning phase, but the bullet form has no Status field, and the brief gives no type tag for it.

Decision needed: the exact bullet text for the five entries (area tags, what `Owned` means, and whether the sigterm entry is `deferred-minor` or another type).

### Steps 6 and 7

This report is committed alone. Nothing is pushed: step 5 did not run, and the earlier folders also did not push on a STOP.

## STOPs (continuation 2)

1. **Step 5 format.** The FOLLOWUPS entry text and tags are not exact in the brief (see above). Nothing committed for step 5 and nothing pushed.

## Findings (continuation 2)

- No new Critical or Important. The step 5 question is a STOP, not a finding. The Important (1) above is the coordinator-ruled pre-existing sigterm race.


Counts: 0C/1I/0M/0N
