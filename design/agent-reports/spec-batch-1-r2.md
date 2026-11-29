# Spec batch 1 (PR 81), review round 2

Reviewer: independent adversarial review (Opus, high effort). Scope:
`git diff ebc0b73e b25bd93f` (r1 fold `1c84b6bd` + `caf3564c`, M2 fold
`209c21fc`, I1 ruling fold `5adbeca9`) on `spec/batch-1` at head
`b5279573`, plus anything that text touches or contradicts elsewhere in
the PR. The master merge (`b5279573`, PRs 79/80) was checked only for
contradictions with this PR; I found none.

Fold accounting: every finding below is tagged with the fold commit that
wrote its text. All folds were authored by Opus agents at high effort.
None is pre-existing except where marked.

## Machine-checked by this reviewer

- The step-0 markers, by `git show <rev>:<path> | grep -c`:
  - `^\*\*Spec PR 76 build\*\*` in TRACE: `0` on `69014623`, `4c3c412c`
    and `b5279573`.
  - `fi_create_root_t6_no_role_form` in TRACE: `0` on the same three.
  - `design/PLAN_build_create-speed.md`: absent on all three.
  - The spec-PR marker `The mask refusal, no-role (…`: `0` in both files
    on `4c3c412c`, `1` in both on `b5279573`.
  - The readings plan writes the paragraph in its edit B10
    (`PLAN_build_fold-i-readings.md:1824-1836`) and the row in its edit
    R12. Both go to TRACE, so both checks can fail.
- The coordinator's `gh` command, run on a known branch:
  `gh pr list --repo bg002h/mnemonic-refugium --state merged --head
  plan/fold-i-readings --json number,mergeCommit` gives
  `[{"mergeCommit":{"oid":"4c3c412c…"},"number":79}]`. `git merge-base
  --is-ancestor 4c3c412c origin/master` exits 0. The coordinator worktree
  shares the refugium repo's object store
  (`/scratch/code/shibboleth/mnemonic-refugium/.git`), so `<base>`
  resolves there.
- No merged PR has a head branch name containing `speed`, `create` or
  `build` except PR 75 (`claude/fold-i-build`) and PR 62
  (`claude/ci-speedup-7vflsb`). PR 60 ("mr: faster create and decode")
  was `claude/project-thread-rll0ki`. So there is no collision today
  (see M1).
- `seeds::match_word` (`seeds.rs:504-521`) and the prefix index
  (`:222-231`): only words of 4 or more letters get a prefix entry. The
  lint's `pfx[substr(w,1,4)]` also adds 3-letter keys, but the
  `length(t[i]) == 4` guard means they never match. The two are
  equivalent for ASCII input.
- T13 has 17 `expect` lines and computes its "OK: %d cases" count.
  Every "16 cases" in the plan is now "17", except §7's historical line,
  which says "(17 since review r1's fold, below)".
- `N0`/`S0` appear only at step 0 and in step 3's table
  (`N0+14 … S0 skipped`), so the moved baseline feeds the same value.

## r1's Importants: closed?

- **I1: closed, as ruled.**
  - The readings build is now checked by two TRACE markers. Each is `0`
    on master today and is written only by that build's edits R12 and
    B10, so each check can fail.
  - The wrong create-speed citation is gone. No reference to
    `PLAN_mr_guard_sweep_speed.md` is left in the plan.
  - The create-speed build is checked by a coordinator stop that always
    fires. The coordinator answers it from `gh` with an ancestor check,
    and escalates to Brian on no PR, more than one PR, or a merge that is
    not an ancestor of the base. The FOLLOWUPS entry
    `mr-batch-1-create-speed-marker` owns the later check that can fail.
  - This matches Brian's I1 ruling (status `mr-batch-1.md`). §4's
    "stop and ask" definition, §1 *Base*, step 0 and §6 all state the
    exception the same way.
- **I2: closed.** The baseline lines now sit before the `touch`
  (`PLAN_build_batch-1.md:435-437`). A paragraph says why. The Expected
  paragraph lists the outputs in the new order, and "a baseline exit
  other than 0" is a stop. §7 records `base exit 0`, 3710 tests, with the
  baseline before the `touch`.
- **I3: closed.**
  - Rule W now counts the four-letter prefixes in all of these places:
    - the spec (`SPEC_refugium_mr1.md:13820-13822`);
    - plan §2's table and prose (`:229-243`);
    - T11's comment (`:2236`);
    - T12's header, BEGIN block and W test (`:2268-2276`, `:2308`,
      `:2317`);
    - T13's new case `words-22-prefixes`;
    - T14;
    - the refugium FOLLOWUPS entry (`FOLLOWUPS.md:2300`).
  - "as `mr` reads both" agrees with spec `:13521` (Latin lists matched
    by 4-letter prefix).

M2 fold (`209c21fc`): "four" is right. The four are presets, card_seats,
member_values and default_shape. one_shape_none and not_on_refusal PASS,
and the three compromised rows have their own sentence.

## Critical

None.

## Important

None.

## Minor

- **M1** (from `5adbeca9`) `PLAN_build_batch-1.md:401-409`: the
  coordinator's check can be wrong in two ways.
  - It can pass on a stale PR. It accepts "the one PR listed" on the
    plan's branch whose merge is an ancestor of the base, but sets no
    lower bound. If the create-speed plan names a branch that an older
    merged PR used, the coordinator replies "merged" for that old PR.
    Fix: also require `git merge-base --is-ancestor <create-speed plan's
    merge sha> <build merge sha>` (the build merged after its plan).
  - It always falls through to Brian for an A/B build. The readings
    precedent named one branch and built A/B arms on `-sonnet`/`-opus`
    branches, so a single "branch from the plan" would list no PR.
    Fix: say "the branch, or each A/B arm branch, the plan names".
  - Also say where the coordinator reads the file from (`git show
    origin/master:design/PLAN_build_create-speed.md`), since the
    `coordinator` branch does not carry it.
- **M2** (from `5adbeca9`; the term is pre-existing at `:356`)
  `:396`, `:410`: "Write in the status file" and "Write the reply's PR
  number and merge sha in the status file" now make an unnamed file
  carry the audit record of the create-speed check.
  - HANDOFF's convention (`status/<workstream>.md`) does not name the
    workstream.
  - The readings plan (`PLAN_build_fold-i-readings.md:327-328`) settled
    the same point differently: "an arm never writes the status file".
  - Fix: name it (for example "the coordinator's
    `status/mr-batch-1-build.md`"), or say "report to the coordinator,
    who records it", and put the PR number and merge sha in step 3's
    close-commit message too.
- **M3** (from `1c84b6bd`) `:386-388`: the step-0 TRACE counts map only
  `0` to "stop and ask". A `2` (for example, if the create-speed build
  touches the row) is not covered by any rule, so Sonnet must decide.
  Fix: "any TRACE count other than `1` …: stop and ask".
- **M4** (from `1c84b6bd`) `FOLLOWUPS.md:2355-2363`
  (`mr-spec-batch-1-r1-deferred-minors`): the entry's owning phases
  conflict with the plan's rules.
  - It assigns M3, M4, M7, N1, N2 and N3 to "the batch 1 build, step
    1/3/4". Each is a plan correction, but the plan gives no edit block
    for any of them, and the implementer "never edits a file by hand".
  - So an implementer who follows `/scratch/code/CLAUDE.md`'s
    "on entering a phase, reconcile first" meets a conflict. §6's last
    bullet ("any change seems needed outside §5's blocks") turns that
    into a stop rather than a wrong edit. That stop is why this is Minor.
  - Untouched, M4 ships wrong manual prose (T2) and these phase-owned
    items pass their owning phase still open.
  - Fix: make those owning phases "the batch 1 pre-build plan re-check
    (an Opus plan edit; the implementer does not act on this entry)",
    the same phase as `mr-batch-1-create-speed-marker`.

## Nit

- **N1** (from `1c84b6bd`) `:2320`: T12's W message still says "a run
  of 22 or more BIP-39 English words" when the run it reports is made of
  prefixes.
- **N2** (from `1c84b6bd`) `:2367-2368`: T13's header says each rule is
  tested "at its threshold and one below it", but there is no
  21-prefix pass case.
- **N3** (from `5adbeca9`) `:397`: `git rev-parse HEAD` is given in
  prose, not in a fenced block, unlike every other step-0 command.
- **N4** (from `5adbeca9`) `:392`: the antecedent of "Its branch, TRACE
  phase row …" is ambiguous. It should read "The create-speed build's
  branch …".

0 / 0 / 4 / 4
