plan fold r1: closed 2/2; 29 M/N deferred

# W-14 stage 1 plan, fold r1 (mr PR #113): review r1's two Importants

Fold author and architect (Opus). Input: review r1 (four slices at `81f866a3`,
persisted `f532e071`). Fold commit `d72f6799` (plan, `ci/code-docs-exempt.txt`,
`design/plan-w14s1-parts/replay_plan.py`, FOLLOWUPS). Plan lines at `d72f6799`.

## What changed

- **S4 I-1.** `ci/code-docs-exempt.txt` gets `# Not run by CI: W-14 stage 1's
  plan-assembly scripts.` and `^design/plan-w14s1-parts/`, as J3's entry does.
  - §1 L96-99 and §3.4 L424-431 name the CI file change.
  - 7.2 runs the `decide` job's five checks (L3901-3905) and prints their tails
    (L3934). The table gets the five exits (L3941) and a new row (L3947).
  - close-msg (L3982-3983) and step 9's PR body (L4889-4892) name the CI
    files. So does #113's description.
- **S4 I-2.**
  - L3872: the re-pins block sets `RED` and prints `RED <hash>` (L3887-3888).
  - L4197-4199: step 8's first Expected no longer has the reader run a command
    before `P` exists.
  - L4205: the second block runs `--step T --check` itself (L4251-4254).
  - L4277: the commit block sets `P`.
  - §5 L856-864: each block runs whole in a fresh shell, after `cd` to the
    build worktree and step 0's two exports, and no block reads a variable
    another block set.
- **Replay.** `replay_plan.py` runs each `sh` block in its own bash under
  `set -u`: cwd the worktree, §5's exports first, the environment less every
  block-assigned name. It prints one `----- block` line per block (plan line,
  rc), then `replay: <n> blocks run, <k> failed`. It exits 1 if a block exits
  non-zero or prints `unbound variable`. Its docstring and §7 (L4955-5000)
  name its blind spots: step 9, and branches not taken.
- **FOLLOWUPS** `w14-stage1-plan-r1-deferred-minors` (`deferred-minor`, owner:
  the W-14 stage 1 build) lists the 29 findings, 24 distinct.

## Decisions

1. **Per-block replay, not a static check.** The replay runs blocks the way
   the implementer's tool does, with no variable or cwd carried between them.
   Bash itself decides what is a read (`eval`, heredocs, subshells), so no
   parser or allowlist has to be kept up to date. Both signals are needed: in
   the r1 run, 7.2 exited 0 because its unbound read was in a pipeline
   subshell and the block went on (the J3 mishap). Only the
   `unbound variable` match caught it. Cost: reads that never run are not
   seen. Step 9's four blocks were read by eye; each sets what it reads.
2. **Environment filtered.** Every name a block assigns is removed from the
   inherited environment (PATH kept), so a stray export cannot hide a missing
   assignment. None of this session's variables was removed.
   `REPLAY_CARGO_TARGET_DIR` sets the target directory (the default is unchanged).
3. **Code-docs counts are not pinned.** The build head printed `ok (411 files
   scanned, 1142 docs files)`, not S4's 1138. S4 measured `db819150`, which
   lacks the four r1 reports, and the count grows with every report the
   branch adds. 7.2's row now reads `ok (… files scanned, … docs files)`, like
   `mr 0.1.0-dev (…)`; `code-docs exit 0` still binds. This cell changed after
   the replay. The replay's parser extracts byte-identical `sh` blocks from
   the replayed `2da5c954` and from `d72f6799` (sha256 `0a50da86…` for both).
4. **Duplicates listed once, citing each slice.** There are three, more than
   the brief named: S1 M4 = S2 M2 = S3 M2 = S4 M-2 (the checker's name);
   S1 M5 = S4 M-1 (the toolkit branch); S1 M2 = S3 M1 ("lowest").
5. **S3's out-of-slice note was never graded.** It is filed in the entry for
   review r2 to grade, not fixed: §3.3 says r1 M7 leaves "no printed command
   fails as printed", yet `w14s1_at28_root_off_card_not_named` pins exit 2
   (r1 M7 is spec-settled). Fold r1 touched text where S4 M-4, N-2, N-3 and
   N-4 sit. My re-grade: none becomes C or I.

## Gate: changed replay, steps 0-8, fresh detached worktree of `2da5c954`

The worktree has been removed. Log: `/scratch/cache/w14s1-fold1-replay.log`.

- **Step 0:** `11 True`; 12 × `1`; D 13 and E 56 apply; `base exit 100`;
  `4229 tests run: 4217 passed, 12 failed, 34 skipped` (exactly the 12).
- **RED:** `4301 tests run: 4125 passed, 176 failed, 34 skipped`.
- **GREEN:** each ends `step-ok` (passed / failed): W 4158 / 143, H 4173 / 128,
  C 4194 / 107, P 4279 / 22, L `4301 tests run: 4301 passed, 34 skipped`.
- **Step 7, exits and counts:** `RED 0eaaf000`. Every exit line is `exit 0`:
  nextest, doc, fmt, clippy, rustdoc, vendor, `run-decision-test`, `shared-ci`,
  `code-docs-test`, `code-docs`, `merge-check-test`, trace(-tests),
  runs(-tests), plan-edits-tests, identity and identity-i. `74 74 12`;
  `74 tests run: 74 passed, 4261 skipped`; `12 tests run: 12 passed, 4323
  skipped`; regtest `31 tests run: 31 passed, 0 skipped`.
- **Step 7, the `decide` job's lines:** `run-decision tests: 52 passed,
  0 failed`; `code-docs-check.test.sh: 41 passed, 0 failed`;
  `code-docs check: ok (411 files scanned, 1142 docs files)`;
  `pr-merge-check tests: 23 passed, 0 failed`.
- **Step 7, TRACE checks:** `… 0 new, 189 allowlisted; 0 stale allowlist
  entries; 0 unparsed` and `… 0 new, 601 allowlisted; 0 stale … 0 not listed;
  0 unparsed`. Closing check: `0`, then the nine (P) lines.
- **Step 8:** `plan-edits: all 38 edit(s) of step T apply (--check: nothing
  written)`; applied 38; `flags-checked`; `pages: 26 checked, 0 differ`;
  `manual-mr exit 0`, `[lint] OK`; `audit exit 0` (62 transcripts);
  `15 passed, 0 failed`; pdf and html `exit 0`; `manual-pushed`.
- **Result:** `replay: 27 blocks run, 0 failed`; `replay rc=0`.

**The r1 text (`81f866a3`), steps 7-8,** run on a fresh worktree at that
replay's GREEN L `8c529d50`. Log: `/scratch/cache/w14s1-plan-fold1-r1chk.log`.
- `block 7.2 (plan line 3853) rc=0 FAIL`: `RED: unbound variable`.
- `block 8.3 (plan line 4245) rc=127 FAIL`: `P: unbound variable`.
- `replay: 7 blocks run, 2 failed`; `replay rc=1`.

**Plan head `d72f6799`:**
- `test_plan_edits.py` `OK`; D, E and B `--check` all apply; both TRACE test
  suites `OK`.
- `trace-quote-check`: 0 new, 214 allowlisted, 0 stale, 0 unparsed.
  `trace-runs-check`: 0 new, 634 allowlisted, 0 stale, 0 unparsed. Both exit 0.
- The five `decide` checks exit 0 (`code-docs check: ok (407 files scanned,
  1142 docs files)`).
- #113's `run decision` passes on GitHub (run 40691559010).
