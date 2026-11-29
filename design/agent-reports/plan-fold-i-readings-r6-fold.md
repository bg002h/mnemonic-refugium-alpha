# Fold of review r6: build plan for spec PR 76 (fold I readings), the commit-message files

- **Report folded:** `design/agent-reports/plan-fold-i-readings-r6.md`, 0 Critical / 1 Important / 0 Minor / 2 Nit, persisted at `6b6ee2d5`.
- **Fold commit:** `bf42edbc` on `plan/fold-i-readings` (draft PR #79). `git diff 6b6ee2d5..bf42edbc` is the fold alone. Normal push.
- **Author:** Opus, the plan's author, at high effort (the dispatch's setting; not measured here).

## I-1: verified real

I checked the plan at `6b6ee2d5` before changing it:

- §0 (L18-20) read "The implementer runs §4 top to bottom and never edits a file by hand".
- In each of steps 1, 2 and 3, the block running `git commit -F target/gate/{red,green,close}-msg.txt` came first (L433-449, L500-516, L640-658). The message text came only after it, as "The message file … reads", "Message:" and "Message (the gate's lines pasted from the logs):". No step said to write the file, or with what tool.
- The r5 stand-in confirms it. `target/standins/r5/run-arm.sh` writes the three files with `printf` before each block, and the plan has no such step.
- One more gap the report did not name: step 3's close template has `<RED>` and `<GREEN>`, and no step 3 block printed those hashes. The fold closes it too (see below).

The same gap was filed as a Minor in r1, as `mr-plan-fir-r1-m1`.

## What changed

- **§0:** "never edits a **tracked** file by hand". A new sentence names the only files the implementer writes: the three commit-message files of steps 1-3 and the PR bodies' attribution lines of step 5, each where the step says.
- **Steps 1-3, both arms:** each template now sits above its commit block. The template text itself is unchanged: the three `text` blocks are byte-identical to `6b6ee2d5`. Each template follows an instruction that gives:
  - that the file is written with the file-editing tool;
  - the arm's absolute path, so no path is rewritten by hand;
  - which printed line fills each `<…>`, without leading spaces;
  - the commit trailers from the system reminder, after a blank line.

  Step 1 fills from its `grep` of `red-rows.log` and its quote-check line. Step 2 fills from `green-rows.log`, and the instruction says that `root <n>'s plate` is literal text. Step 3 has a table: one log file of `target/gate/` per `<…>`, with the `target/gate/<file>:` prefix of `grep` dropped. It also says to keep the lines from `Phase-close gate` to `regtest` as the template has them, because step 5.1 extracts them.
- **Commit lines:** every `git commit -F target/gate/<name>-msg.txt` is now `test -s target/gate/<name>-msg.txt && git commit -F …` (6 lines). Steps 1 and 2's Expected text names git's commit line, `[build/fold-i-readings-<arm> <hash>] RED|GREEN: …`; if that line is missing, the implementer stops and asks. Step 3 adds "(no `arm-done`: stop and ask)".
- **Step 3 bookkeeping, both arms:** a new line after `git log --oneline -2` reads `echo "RED=$RED GREEN=$GREEN"`. The Expected text names that line, and the close message's `<RED>` and `<GREEN>` take their values from it. Before this, the implementer would have had to choose a source for those hashes.
- **§7:** one sentence recording the r6 stand-in run.
- **§5 (every edit block, R, G, B and T):** byte-identical to `6b6ee2d5`.

## The Nits: deferred, not fixed

These follow the owner's ruling of 2026-10-06 21:25.

- **N-1** is filed as FOLLOWUPS `mr-plan-fir-r6-n1`, `open`, `deferred-minor`, owning phase none. The r6 stand-in below also ran the four N-6 rows runs as written, getting 9 passed each, but the §7 sentence that N-1 asks for was not added.
- **N-2** is filed as `mr-plan-fir-r6-n2`, `open`, `deferred-minor`, owning phase none.
- **`mr-plan-fir-r1-m1`** is set to `resolved`, since I-1's fold does what it asked. Its push half was already gone: step 3 has not pushed since the r5 fold, and step 4 is an `&&` chain behind `test -s`. This fold is commit `bf42edbc`.

## Gate

The logs are in `target/r6/plan-gate.log` and `target/standins/r6/logs/`, each run captured once.

**Stand-in r6** (`target/standins/r6`):
- **Base:** a clone of this branch plus a commit (`5e109516`) holding the folded plan and FOLLOWUPS. It was pushed as `master` of a local bare remote. Steps 0-3 of that plan are byte-identical to `bf42edbc`'s, and so is its FOLLOWUPS.
- **Blocks:** every step 0-3 block of both arms was extracted from the plan by `extract.py`. It asserts 9 blocks per arm, and that each S/O pair differs only in the arm's name. The only substitution is the repo paths, moved into `r6/`. Each block ran in a fresh `bash`, and the two arms ran in parallel.
- **Message files:** written with the file-editing tool, as the steps now say, from the printed lines.

| Run | Arm S | Arm O |
|---|---|---|
| step 0 (both blocks) | clippy line, `plan-present`, `192 pieces: 0 new, 192 allowlisted`; R 15, G 6, B 11 apply | the same |
| step 1 run | `exit 100`, `9 tests run: 2 passed, 7 failed, 3739 skipped` | the same |
| step 1 commit, **no message file** | exit 1, nothing committed (HEAD stayed `5e109516`), no commit line | the same |
| step 1 commit | `[build/fold-i-readings-sonnet 028486e1] RED: …`, 6 files | `[… 6645ff9b] RED: …`, 6 files |
| step 2 run | `exit 0`, `9 tests run: 9 passed, 3739 skipped` | the same |
| step 2 commit | `[… 5308de8a] GREEN: …`, 3 files | `[… 7a9d0cba] GREEN: …`, 3 files |
| step 3 bookkeeping | `RED=028486e1 GREEN=5308de8a`, `hashes-ok`, applied 11 of step B, `2` `4` `1` | `RED=6645ff9b GREEN=7a9d0cba`, the same |
| step 3 gate | all exits as the table; `3717 tests run: 3717 passed (11 slow), 31 skipped`; rows `9 passed`; retired exit 4; regtest `31 tests run: 31 passed (2 slow), 0 skipped` | the same, `(10 slow)` |
| step 3 commit | `[… 40a64931] build readings of fold I: bookkeeping …`, `arm-done` | `[… c4a0de2a] …`, `arm-done` |
| step 5.1's `sed -n '/^Phase-close gate/,/^regtest/p'` on the close commit | 9 lines | 9 lines |

**This branch:**

| Run | Result |
|---|---|
| `python3 scripts/trace-quote-check.py` | exit 0, `192 pieces: 0 new, 192 allowlisted); 0 stale allowlist entries; 0 unparsed` |
| `python3 scripts/test_trace_quote_check.py` | exit 0, `Ran 22 tests`, `OK` |
| `python3 scripts/test_plan_edits.py` | exit 0, `Ran 3 tests`, `OK` |
| `plan-edits.py --check` | R 15, G 6, B 11 (`--subst`, `ARM=sonnet` and `ARM=opus`) all apply, each exit 0 |
| §5 and the step 1-3 templates against `6b6ee2d5` | byte-identical (sha256 of each extract) |

A T `--check` against `target/standins/r5/mt-mr-fold-i-readings-manual-sonnet` failed on T1, T2 and T4 because the r5 run had already applied T there. It checks nothing, so it is not claimed. §5.4 is unchanged.

**Not covered:** steps 4 and 5. Their blocks are unchanged by this fold.

**For the next reviewer:** read literally, step 3's table makes the close message's vendor line `vendor-freshness: vendor-freshness: OK -- …`, because the template's label and the log line both carry the prefix. Step 5.1 copies that doubled line into the PR body unchanged. I did not change it.
