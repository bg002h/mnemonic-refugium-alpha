plan-r1-s4: 0C/2I/8M/4N

# W-14 stage 1 build plan, review r1, slice S4 (Steps 7-9, §6-7, toolkit manual, bookkeeping)

Reviewer: Opus, slice S4 of `briefs/w14-stage1-plan-r1-slices.md`. Plan `plan/w14-stage1` at `81f866a3`
(plan `1e4eb8b4`, plan-owned edits `497d8f43`). Probed the controller's replay (`mr-w14s1-ctl-replay`,
commits `2d328db4`..`db819150`; toolkit replay `mt-w14s1-ctl-replay` at `ace3fd25`) and a scratch
detached worktree at `db819150` (removed). Read-only otherwise.

## What I checked and found right

- 7.2 against `CLAUDE.md` "Phase close" and `trace.yml`: every item is there (nextest, doc tests, fmt,
  clippy, rustdoc, vendor-freshness, both TRACE checkers and their tests, regtest via Core 31.1, the 74
  W14S1 rows and the 12 by exact name with the counts printed: `74 74 12`, then the Summary lines).
  Each of the 74 row names and each of the 12 is exactly one `fn` in the tests at `db819150`, so the
  count 74 or 12 means every row ran (measured with a script over `crates/*/tests`).
- Step 8: the six changed flag rows (`create`/`lost-or-stolen` `--root-letters <[N:]L,…>` and
  `--grown <none>`, `create`/`upgrade` `--horizon <years>`) match `mr <verb> --help` at `db819150`
  in value name and help text, cell for cell. The 112 added chapter lines have no code span with a
  backslash. All 36 `--root-letters` lines at `1291015a` were checked: T touches 27 of them, and the 9
  it leaves are prose whose wording did not change. The `mr --help`/`create`/`upgrade`/`lost-or-stolen`
  help diffs between the base and the build are all covered by pages, rows or T3g. Lockstep order: the
  toolkit PR is opened first, and the `ci/toolkit-manual.rev` bump is left to the coordinator, as
  landing steps 5-6 say.
- Bookkeeping: each of B2's 32 runs-owed rows first passes at the GREEN its edit names (from the
  replay's `{red,W,H,C,P,L}.log` FAIL lists). B1's closing letters agree with §2 and §4.3's homes. At
  `db819150` the allowlist has 0 `"test not found: w14s1_`, and the base's 10 dropped D11 lines are
  gone. No W-14 item stays `owed-to-build`. Edit Z1 applies after B (`plan-edits --step Z --check`: 1
  edit applies).
- Step 9: draft PRs only. No merge, no rebase, no ready-for-review. It never touches
  `spec/w14-stage1` or `plan/w14-stage1`.

## Important

### I-1 [plan] Step 7's gate leaves out CI's `decide` job, and one of its checks fails at the build head (and fails now on PR #113)

- **Where:** 7.2 (L3870-3911), which claims "CI's jobs as `.github/workflows/ci.yml` and `trace.yml`
  run them; RULES 'Build gate = full CI'". Also §1 L19 ("CI is red on the 12 … by design"), §1 L96-97
  and step 9's PR body at L4858 ("No .github/ or CI change"), and §7, which does not list the gap.
- **Failure:** `ci.yml`'s `decide` job runs five checks: `ci/run-decision-test.sh`, `sha256sum --check
  --strict ci/shared-ci.sha256`, `ci/code-docs-check.test.sh`, `ci/code-docs-check.sh` and
  `scripts/pr-merge-check.test.sh`. Step 7 runs none of them. `ci/code-docs-check.sh` fails on the plan
  branch: `FAIL design/FOLLOWUPS.md is named at design/plan-w14s1-parts/planowned.py:14: FU = ROOT /
  "design/FOLLOWUPS.md"`. The file came in with WIP commit `a6b3b511`. J3 exempted its parts directory
  (`^design/plan-fold-j3-parts/` in `ci/code-docs-exempt.txt`); this plan does not exempt its own. So
  the build passes its gate and step 9 marks it "ready for review", but the build PR's `run decision`
  check is red, and `scripts/pr-merge-check.sh` refuses the merge (landing step 6). Finding this then
  costs a build fold after review.
- **Shown:**
  - **The script, by commit:** at `96fcc847` it exits 0. At `497d8f43`, `81f866a3` and `db819150` it
    exits 1 with the line above.
  - **On GitHub:** PR #113's run 40677279490 shows `run decision fail`. Its log fails at step "No code
    names a docs file" with the same line.
  - **The other four checks at `db819150`:** each exits 0 (`run-decision tests: 52 passed, 0 failed`,
    the two `OK` hash lines, `code-docs-check.test.sh: 41 passed, 0 failed`, `pr-merge-check tests: 23
    passed, 0 failed`).
  - **The fix, measured:** with the two exempt lines below added at `db819150`, the check prints
    `code-docs check: ok (411 files scanned, 1138 docs files)` and exits 0.
- **Fix text:**
  1. A plan-owned commit on `plan/w14-stage1`, listed in §3.4, appends these two lines to
     `ci/code-docs-exempt.txt`:
     `# Not run by CI: W-14 stage 1's plan-assembly scripts.` and `^design/plan-w14s1-parts/`.
  2. §1 L96-97: replace "No `.github/` or CI file change." with "One CI file change, in this plan's
     commits: `ci/code-docs-exempt.txt` exempts `design/plan-w14s1-parts/` (§3.4); no `.github/`
     change."
  3. Step 9 PR body, L4858: replace "No .github/ or CI change;" with "CI files:
     ci/code-docs-exempt.txt exempts design/plan-w14s1-parts/ (plan §3.4), and ci/toolkit-manual.rev
     moves at landing; no .github/ change;". RULES requires a PR description to name its CI files.
  4. 7.2's block, after the `vendor` line, add:
     ```
     bash ci/run-decision-test.sh > target/gate/decide-rd.log 2>&1; echo "run-decision-test exit $?"
     sha256sum --check --strict ci/shared-ci.sha256 > target/gate/decide-sha.log 2>&1; echo "shared-ci exit $?"
     bash ci/code-docs-check.test.sh > target/gate/decide-cdt.log 2>&1; echo "code-docs-test exit $?"
     bash ci/code-docs-check.sh > target/gate/decide-cd.log 2>&1; echo "code-docs exit $?"
     bash scripts/pr-merge-check.test.sh > target/gate/decide-pm.log 2>&1; echo "merge-check-test exit $?"
     tail -1 target/gate/decide-rd.log; tail -1 target/gate/decide-cdt.log; tail -1 target/gate/decide-cd.log; tail -1 target/gate/decide-pm.log
     ```
     Expected: the five exits 0, then `run-decision tests: 52 passed, 0 failed`,
     `code-docs-check.test.sh: 41 passed, 0 failed`, `code-docs check: ok (411 files scanned, 1138 docs
     files)` and `pr-merge-check tests: 23 passed, 0 failed`. Add "the CI decide job's checks" to
     close-msg's exit-0 line, and add the five to the exit-lines row of 7.2's table.

### I-2 [plan] Two blocks read a shell variable that an earlier block set. The implementer's tool keeps no variables between calls, and the J3 build hit exactly this

- **Where:**
  - L3854, the re-pins block of 7.1, uses `"$RED"`. Only 7.1's first block sets it.
  - L4246, step 8's commit block, uses `$P`. The previous block sets it.
  - L4169, step 8's first Expected, tells the implementer to run `python3 $P/scripts/plan-edits.py …
    --check` "from the new worktree below". No block has set `P` yet. The next block creates the
    worktree and applies the edits, so there is no point at which to run the check.

  A script over every `sh` block of the plan finds only these two blocks, both in this slice.
- **Failure:**
  - In Claude Code, shell state does not persist between Bash calls, and a subagent's cwd resets too.
  - With `RED` unset, `git diff … "^" HEAD` fails with `fatal: bad revision '^'` (measured), and 0
    files are found. The block's Python then writes a "W14S1 re-pinned test files" paragraph with an
    empty list into TRACE. §6 forbids fixing that by hand, so the implementer must stop, at the
    phase-close commit.
  - With `P` unset, `test -s /target/gate/manual-msg.txt` is false. The `&&` chain stops silently, and
    nothing is committed or pushed.
- **Shown:** `design/agent-reports/build-fold-j3.md` "Choices" items 3 and 4 record both mishaps on the
  J3 build, from the same shape:
  - Item 3: `$RED` unset, the empty paragraph inserted, and TRACE hand-repaired.
  - Item 4: `P` unset in a child shell, every `mr` call failed, and the loop still printed
    `flags-checked`.

  The replay hides this. It ran "one shell per step" (§7), with `mkdir -p target/gate` and the env
  vars prepended (`replay_plan.py` L54-55).
- **Fix text:**
  - L3854: insert as the block's first line:
    `RED=$(git rev-parse --short=8 "$(git log -1 --format=%H --grep='^RED: W-14 stage 1')"); test -n "$RED" && echo "RED $RED"`.
    Add to its Expected: "first `RED <the RED hash>`".
  - L4246: prefix the block with `P=/scratch/code/shibboleth/mr-w14s1-build && `.
  - L4169: replace "(any other: run … `--check` first, from the new worktree below; a failure: stop and
    ask, the chapter moved)" with "(any other: go on; the `--check` line of the next block decides)".
    In the next block, right after `P=…`, add
    `python3 $P/scripts/plan-edits.py $P/design/PLAN_build_w14-stage1.md --step T --root . --check | tail -1`,
    Expected `plan-edits: all 38 edit(s) of step T apply (--check: nothing written)` (else stop and
    ask).
  - §5 intro, L843: add "Run each ```sh block whole, in one shell call, with §1's two `export` lines
    first. No block reads a variable that another block set."

## Minor

- **M-1 [plan] The toolkit branch has two names.** §1 L76 says `build/mr-w14-stage1-manual`. Step
  8/9, B1 and Z1 say `build/w14-stage1-manual`. The author's local toolkit branch is
  `build/mr-w14-stage1-manual`, so `-b` with §1's name fails. §6 ("two sentences disagree") forces a
  stop. It fails closed. Conditions: the implementer takes §1's name, and adapts step 8's command to
  use it.
  Fix: L76 to read `build/w14-stage1-manual`.
- **M-2 [plan] The step checker has two names.** §5 intro L865/L869 names it
  `design/plan-w14s1-check.py`. L86, L466 and every step's block run `design/w14-tools/stage1steps.py`.
  That is two sentences disagreeing, so it causes a spurious §6 stop. It fails closed. Conditions:
  the implementer reads §5's text over the blocks, and then stops on it.
  Fix: L865 and L869 to read `design/w14-tools/stage1steps.py` (L869: "written by step 1").
- **M-3 [plan] Step 9 commits with a file it never says to write first.** L4870 runs `git commit -F
  target/gate/z-msg.txt`, but z-msg.txt is described only after the block, with no "write first", and
  its `<TPR>` is computed in the same block. Run in printed order, the commit fails after the Z edit is
  applied. It fails closed: nothing is pushed. Conditions: the implementer breaks the plan's own
  convention (each RED/GREEN message file is also described after its block and written first), and
  does not read ahead.
  Fix: before the block, "First write `target/gate/z-msg.txt` (below; `<TPR>` the number at the end of
  the toolkit PR URL printed above) with your file-editing tool, then:".
- **M-4 [plan] The flag loop can pass vacuously.** L4183: if `$MRB` cannot run, every `--help` is
  empty, `grep '^<'` prints nothing, and the loop still prints `flags-checked` (J3 item 4). The
  manual-mr lint backstops it: same check, with an `MR_BIN unset` guard. Conditions: the block is
  split away from `MRB=`, and `$MRB --version` is not re-run.
  Fix: in the loop, add `"$MRB" $v --help > /dev/null || echo "help-failed: $v";` before `diff`.
- **M-5 [plan] An open sub-item ends up inside a closed entry.** B2 sets `w14s1-runs-owed` to
  `closed`, but its "Also (owning phase: the next PR that changes `scripts/trace-runs-check.py`)" item
  is still open. A status sweep would never find it. It is bookkeeping only.
  Fix: B2's new Status line ends with "; its *Also* item stays open, owned by the next PR that changes
  `scripts/trace-runs-check.py`".
- **M-6 [plan] Step 7 closes an item that only step 8 builds.** B3 closes r1 M5 ("built: plan step
  8", the toolkit chapter) at step 7, before step 8 writes the chapter, and even if the toolkit PR
  never merges.
  Fix: in B3's new disposition, write "M5 built in the toolkit PR (plan step 8); it closes with item
  (10), at landing".
- **M-7 [plan] §6 names no place to persist a stop report.** L4903 does not say where it goes. J3's
  §6 named the status file, committed and pushed. A stop that lives only in a reply is lost on an
  interruption (memory "expect interruption"). It fails closed.
  Fix: "write it in `status/mr-w14s1-build.md` (State: `stopped at step <n>: <what>`), commit it and
  push it to `coordinator` as step 9's last block does".
- **M-8 [plan] No step waits for the PR's CI before "ready for review".** CI's Windows test job (and
  macOS when enabled) cannot run locally (§7). Step 9 sets "ready for review" with CI still pending.
  RULES' build gate allows "locally or as green CI on the head". It fails closed at landing
  (`pr-merge-check.sh`). Conditions: a Windows-only failure exists in a new test, and the coordinator
  starts the review before CI ends.
  Fix: after `pr exit 0`, run `gh pr checks <url> --watch` (after the "no checks reported" retry
  loop from the J1 r2 M-2 fix). Expected: every check passes but `toolkit manual lint of the mr
  chapter` (red until the pin moves) and `cargo test (macos)` (skipped). Anything else: stop and ask.

## Nit

- **N-1 [plan-owned edit]** FOLLOWUPS `w14s1-runs-changed-allowlisted-rows` cites "§3.3 … D11"; D11
  is in §3.1.
- **N-2 [plan]** §1 L97 "bumped by the coordinator … (step 9)" reads as if step 9 bumps it. Change it
  to "(the coordinator's landing; step 9 does not)".
- **N-3 [plan]** 7.1's TRACE paragraph says each listed file changed "for a value walk 2b moves, the
  horizon's high bit or a stage-1 text". Its list includes both `tests/all.rs` files, which change only
  to list the new test files.
- **N-4 [plan]** 7.1's "the 27 files" is not printed by a command. Add `wc -l <
  target/gate/repins.txt`, Expected `27`.

Out of slice (ungraded): none.
