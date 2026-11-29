plan-r2-s4: 0C/0I/2M/1N

# W-14 stage 1 build plan, review r2, slice S4 (Steps 7-9, §6-7, toolkit manual, bookkeeping)

Reviewer: Opus, slice S4 of `briefs/w14-stage1-plan-r2-slices.md`. Plan `plan/w14-stage1` at `8af937ce`.
The fold under review is `d72f6799` (fold r1, author Opus xhigh). I read the plan at `8af937ce` (its
plan file is byte-identical to `d72f6799`'s) and worked read-only. I probed the r1 controller replay
(`mr-w14s1-ctl-replay`: its built `mr` is `db819150`, its toolkit tree `ace3fd25`, its gate logs
`target/gate/`) and both fold logs. Scratch work was under `/scratch/cache/w14s1-plan-r2-s4/` and has
been removed. I did not replay the plan.

## What I checked and found right

**1. The fold's own text, and the replay.**
- **I-1 is closed.** At `8af937ce`, `ci/code-docs-check.sh` prints `code-docs check: ok (407 files
  scanned, 1143 docs files)` and exits 0. `sha256sum --check --strict ci/shared-ci.sha256` passes, and
  `ci/code-docs-exempt.txt` is not one of its hashed files. The plan commits change only one file
  outside `design/`, and it is `ci/code-docs-exempt.txt` (`git diff --name-only 96fcc847..HEAD`). That
  matches §1 L96-98, §3.4, close-msg and step 9's PR body. The replay's build head also prints `ok`.
  - The `decide` job's five steps (ci.yml L103-112) are exactly 7.2's five lines. Its Decide step is
    left out, and §7 says so; `ci/run-decision.sh` L36 says "It always exits 0".
- **I-2 is closed.** I extracted all 31 `sh` blocks with the replay's own parser: 27 replayed plus
  step 9's four. The `sh` blocks of `2da5c954`, `d72f6799` and `8af937ce` hash identical, so the
  replayed text is the text under review.
  - A static scan of every block, step 9's included: no block reads a variable that it does not set.
    The only names read and never assigned are `HOME` and `PATH`, in step 0's export line. No quoted
    heredoc reads the environment.
  - The r1-text run (`w14s1-plan-fold1-r1chk.log`) fails exactly the two r1 blocks: 7.2 with
    `RED: unbound variable`, rc 0, and 8.3 with `P: unbound variable`, rc 127. So the check can fail on
    the defect it is for.
- **`replay_plan.py`'s claims hold for this plan.** I probed it on a synthetic plan:
  - A block reading a name that an earlier block set, with that name exported by the caller: the
    filter removed it, and the block failed (rc 127).
  - `Y=$(echo "$Z")` with `Z` unset: caught through the `unbound variable` match, at rc 0.
  - A pipeline subshell: caught the same way.
  - Gaps in those claims are in N1. None of them occurs in the plan's blocks.
- **The code-docs counts cell still binds.** `code-docs exit 0` and the literal `ok (` bind. The
  counts move as the fold says: at the plan head the docs count is one more than the measured 1142,
  for the fold author report.

**2. Step 7's gate against repo `CLAUDE.md` "Phase close" and every CI job.**
- Every Phase-close item is in 7.2: nextest, doc tests, fmt, clippy, rustdoc, vendor-freshness,
  trace-quote-check, the rows by exact name, and regtest.
- Every CI job is in 7.2 or step 8:
  - ci.yml: `decide` (5 checks), `test` linux, `clippy`, `fmt`, `doc`, `vendor-freshness`, `regtest`
    (Core 31.1, nix path present) and `manual-mr` (step 8's `lint.sh` call, with the
    `MR_BIN unset` guard).
  - trace.yml: its one job's four checks.
- CI's global `RUSTFLAGS: "-D warnings"` is covered by clippy `--all-targets --all-features -D
  warnings`. Windows and macOS are in §7.
- The 74 and the 12 are counted by commands: the filters print `74 74 12` from TRACE itself, then the
  Summary lines. The 12 in 7.2 are §1's 12, name for name.

**3. Step 8 (toolkit).**
- **Flag rows.** I compared the flag rows of the built `mr` (`db819150`) with the chapter at
  `ace3fd25` for `create` and `lost-or-stolen` `--root-letters <[N:]L,…>` and `--grown <none>`, and
  for `create` and `upgrade` `--horizon <years>`. Value names and help text match, cell for cell. The
  T blocks did not change after r1.
- **Toolkit CI.** `manual.yml`'s steps are all in 8.2: the guard self-test, `make audit`, the
  flag-lint mutation test, pdf and html.
  - Locally, markdownlint-cli2, cspell and lychee are installed, and the replay's audit log shows all
    three ran, as in CI.
  - `ci/doc-flag-lint.test.sh` is not docs-only (`ci/docs-only-paths.txt`), so the toolkit PR also
    runs `rust` and `release`. Its code is toolkit master `1291015a`, whose 11 workflow runs all
    succeeded (`gh run list --commit`).
- **Lockstep order.** Step 9 opens the toolkit PR before the build PR. The pin moves only at the
  coordinator's landing. This matches the architect's landing steps 5-6.
- **Branch names.** `build/w14-stage1-manual` does not exist yet, so step 8's `-b` works. §1's
  `build/mr-w14-stage1-manual` is taken by the author's tree `mt-w14s1-sec-t` (see M-1 below).

**4. Bookkeeping.**
- B1 and B2 name a GREEN for every `owed-to-build` item. Item (10) closes at landing, with Z1 adding
  the toolkit PR number.
- 7.3's closing check (`0`, then the nine (P) lines) binds the runs-lint allowlist.
- At the plan head the placeholder grep prints `FOLLOWUPS.md:1` and `TRACE_mr_v0_1.md:0`, which is
  what 7.1 expects, even with the fold's new FOLLOWUPS entry.
- `w14s1-runs-changed-allowlisted-rows` is `resolved` (D11). Its 10 drops are forced by `0 stale
  allowlist entries`, and 634 - 32 - 10 + 9 = 601 matches 7.2's misses.

**5. Sonnet-proof procedure.**
- No hidden step dependency remains: no variable crosses blocks, and every block that works outside
  the build worktree `cd`s itself (8.2, 8.3, 9.1, 9.4).
- All 31 blocks parse under `zsh -n`. None has an unquoted glob, an `echo` with a backslash, or a
  reliance on word splitting.
- §6's stop points are reachable: every gate line is echoed.
- Step 9, read by eye:
  - It opens draft PRs only. No merge, no rebase, no ready-for-review.
  - It never touches `spec/w14-stage1` or `plan/w14-stage1`, and the build branch comes from
    `origin/plan/w14-stage1`.
  - Each of its blocks sets what it reads (`TPR`, `W`, `F`).

## Re-grade of deferred minors in text the fold touched (none is now C or I)

- **S4 M-4 (vacuous flag loop) stays Minor, now weaker.** Under §5's rule, `MRB=` sits in the loop's
  own block. `$MRB --version` runs just above the loop. The pages script uses `check=True`, and the
  `MR_BIN unset` count follows, so a broken `MRB` already shows three times.
- **S4 N-2, N-3 and N-4 stay Nit.** Their sentences are unchanged. N-4's Expected lists all 27 names.
- **S1 M4 = S2 M2 = S3 M2 = S4 M-2 (checker name) stays Minor.** L883 and L887 still name
  `design/plan-w14s1-check.py`, "written by step 1, edit R1"; edit R209 writes
  `design/w14-tools/stage1steps.py`. The fold's new §5 paragraph sits beside them but did not change
  them. The L883 template is a ```text block, so it is never run. The worst case is a §6 stop.
- **S1 M5 = S4 M-1 (toolkit branch) stays Minor.** L76 is unchanged, and its name is taken locally.
  Step 8's name works.
- **S1 M2 = S3 M1 ("lowest") is outside this slice.** The fold did not touch its text, so I did not
  re-grade it.

## Minor

- **M1 [fold r1] The fold's FOLLOWUPS entry names an owner that cannot burn it down.**
  - **Where:** `w14-stage1-plan-r1-deferred-minors`, FOLLOWUPS L5561: "Owning phase: the W-14 stage 1
    build".
  - **Problem:** the build's implementer may change FOLLOWUPS only through the plan's blocks (§6).
    B1-B7 do not touch this entry, and no step closes or moves it. When the build closes it is overdue
    ("an item whose owning phase has already passed is overdue", standard workflow). Some of its
    items will outlive the plan: S1 M1-M3, S1 N2, S2 M1, S2 N4 and S3 N1 are test-coverage gaps, not
    plan text.
  - **Impact:** none on the build.
  - **Fix (J1's wording, `mr-fold-j1-plan-r3-deferred-minors`):** "Owning phase: the W-14 stage 1
    build's whole-diff review (the coordinator closes each line the build made moot, the plan-text
    items among them, and moves the rest to the W-14 stage 2 spec); the stage 1 implementer does not
    edit this entry."
- **M2 [fold r1] §5 now requires each block whole in one tool call, but gives no timeout.**
  - **Where:** §5 L856-864.
  - **Problem:** the implementer's Bash tool cuts a foreground call at 120 s by default (600 s
    maximum). The replay measured these blocks with a warm shared target:
    - the base suite alone: `Summary [ 161.160s]`;
    - step 7's four blocks: 3 min 33 s;
    - step 8: 3 min 47 s.
    - The implementer's own worktrees build cold, and 8.2 includes a cold toolkit build.
  - **What happens:** a cut-off 8.2 cannot be re-run. On a re-run, `worktree add -b` finds the branch
    already there, and T's `--check` finds its edits applied. Nothing has been committed or pushed
    by then.
  - **Why Minor:** it fails closed, with a §6 stop and nothing pushed. Conditions: (a) the call uses
    the default limit and does not run in the background; (b) the cut-off block is 8.2, or the
    implementer re-runs a block rather than stopping.
  - **Fix:** after "as one call of a fresh shell", add: "with your tool's longest timeout (600000 ms)
    or in the background, waiting for it to end; a block cut off before its last line is a stop (§6):
    never run it again".

## Nit

- **N1 [fold r1] §7 and `replay_plan.py`'s docstring leave three replay blind spots unstated.**
  Measured on the synthetic plan:
  - **The shell.** The replay ran bash. §5 allows zsh, and the session shell here is
    `SHELL=/usr/bin/zsh`. One fragile spot: 7.1's `"$RED"^` fails under `setopt extendedglob` (`zsh: no
    matches found`). That option is off in the session snapshot.
  - **Names assigned by `read`.** They are not removed from the inherited environment. A caller's
    `R=leak3` reached a later block's read, and it passed.
  - **Names assigned nowhere.** These pass straight through from the caller's environment.

  None of these occurs in the plan's 31 blocks: they all parse under `zsh -n`, none uses `read`, and
  the only names never assigned are `HOME` and `PATH`.

  Also, §5 says the replay "runs every block so", but step 9's four blocks are not run.

  **Fix:**
  - §7's variable-read bullet adds: "The replay ran bash, not zsh (each block parses under `zsh -n`;
    none was run in zsh); a name a block assigns only by `read` or `eval`, or reads without assigning,
    keeps the caller's value."
  - §5 changes "runs every block so" to "runs every block of steps 0 to 8 so".

## Out of slice (ungraded)

- #113's CI run 40691559010 at `d72f6799` failed its `vendor/ satisfies Cargo.lock` job. The cause was
  a network timeout fetching rust-miniscript `ff4732e5`, not the plan. Re-run that job before #113's
  checks are read as green.
