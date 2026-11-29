# Review r6: build plan for spec PR 76 (fold I readings), PR 79

- **Artifact:** `design/PLAN_build_fold-i-readings.md` at `31cd82f0` (branch `plan/fold-i-readings`).
- **Focus:** the r1 N-6 fold, `git diff 79354126..31cd82f0`, then a whole-plan re-check against the current spec.
- **Reviewer:** Opus, high effort, independent of the fold's author.

## Verdict

The plan is **not green**: 0 Critical, 1 Important. The Important is **pre-existing**: no round from r1 to r5 raised it, and the N-6 fold did not touch it. The N-6 fold itself is correct and leaves no blocking finding. Its only residue is two Nits.

## What I checked

**The N-6 fold**
- The four changed lines (L483, L493, L588, L609) carry the same filter string as step 1's L400 and L412. All six occurrences are byte-identical (`grep -oF … | wc -l` = 6).
- No `<…>` placeholder is left in any ```` ```sh ```` block. The only hits are step 3's deliberate `grep -e '<RED>' …` at L547 and L560.
- I extracted L588 and L483 from the plan by line number and re-ran them with `bash -c` in the r5 sonnet stand-in arm, with the toolchain `PATH` of §1:
  - `rows exit 0`, `Starting 9 tests across 5 binaries (3739 tests skipped)`, `9 tests run: 9 passed, 3739 skipped`
  - `exit 0`, the same counts

  These match step 2's Expected and step 3's table. The filter's `$` anchor keeps `…_j3b` from also matching `…_j3b_no_seat_shape`: the count is 9, not 10.

  These re-runs overwrote that stand-in's `target/gate/rows.log` and `green-rows.log`. Both are untracked scratch.

**The branch**
- `plan-edits.py --check` applies R 15, G 6 and B 11 (with `--subst`). `trace-quote-check.py` prints `192 pieces: 0 new, 192 allowlisted); 0 stale allowlist entries; 0 unparsed`.

**Base and spec**
- `origin/master` is still `69014623`, so step 0's base check holds.
- Spec citations spot-checked against the spec file: L10188-10191, L10310-10315, L14105-14107, L18720-18728, L21775-21780 and L22999-23000. All hold the quoted text.

## Critical

None.

## Important

### I-1 (pre-existing): the three commit-message files are never written by any instruction, and §0 forbids writing them

**Where:**
- §0 L18-20: "The implementer runs §4 top to bottom and never edits a file by hand".
- Step 1: the commit block at L433-449 runs `git commit -F target/gate/red-msg.txt`, and only afterwards does L451-454 say "The message file `target/gate/red-msg.txt` reads (…)".
- Step 2: the commit block at L500-516 is followed by "Message:" at L518.
- Step 3: the commit block at L640-658 is followed by "Message (the gate's lines pasted from the logs):" at L665-666.

**Failure, following the plan literally:**
1. A Sonnet implementer running §4 top to bottom reaches the commit block before any text tells it to create the file.
2. `git add` stages the files, `git status --short` prints the expected list, and `git commit -F target/gate/red-msg.txt` fails with `fatal: could not read log file 'target/gate/red-msg.txt': No such file or directory`.
3. No step says who writes the file, when, or with what tool. §0 says the implementer "never edits a file by hand", and only step 5.1 carves out an exception ("with your file-editing tool, append").
4. The implementer must therefore choose: write the file by hand (against §0) and re-run the block, write the message some other way (`git commit -m`, a heredoc), or stop and ask. It meets this choice three times per arm.

The r5 stand-in shows the gap is real: `target/standins/r5/run-arm.sh` L8, L10 and L12 write `red-msg.txt`, `green-msg.txt` and `close-msg.txt` with `printf` *before* running each block. That is a step the plan does not contain.

**Why it is Important:**
- It is an "implementer must choose" point, met in both A/B arms. An arm that stops and asks and an arm that improvises then diverge in a way that has nothing to do with the build, which contaminates the comparison.
- The close message is load-bearing. Step 5.1 extracts `/^Phase-close gate/,/^regtest/` from it into the mr PR body. An improvised close message that drops or rewords those lines gives a PR body without the gate.

**Fix wording:**
1. In §0 L18-20, replace "never edits a file by hand" with "never edits a tracked file by hand (the only files it writes itself are the three commit-message files of steps 1-3 and the PR bodies' attribution lines of step 5, each where the step says)".
2. In each of steps 1, 2 and 3, move the message template above its commit block. Put this sentence before the template (step 1's wording shown):

   > Before the commit block, write `target/gate/red-msg.txt` with your file-editing tool: the text below, with `<Starting line>` and `<Summary line>` replaced by the `Starting` and `Summary` lines that the step's grep of `target/gate/red-rows.log` printed, `<its one line>` by the quote check's line, then a blank line and the commit trailers your system reminder gives ("End git commit messages with:").

   Use `green-rows.log` for step 2. For step 3, fill each `<…>` from the `target/gate/` log that the table's row names, and the toolchain line from `target/gate/clippy-version.txt`.
3. Add `test -s target/gate/<name>-msg.txt &&` before each `git commit -F`, so that a missing file stops the block before anything is committed.

## Minor

None.

## Nit

- N-1 (from the N-6 fold): §7 L1952-1957 says the r5 full builds were each "matching step 3's table", but those runs had the filter pasted in by hand. §7 records no as-written run of the four N-6 lines. Add one sentence: "After the N-6 fold, the four rows runs of steps 2 and 3 were run as written in the r5 stand-in arms: 9 passed each."
- N-2 (from the N-6 fold): FOLLOWUPS `mr-plan-fir-r1-n6` reads "`resolved` by the N-6 fold commit" with no hash. Cite `4e08f767`, as other resolved entries cite theirs.

0 / 1 / 0 / 2
