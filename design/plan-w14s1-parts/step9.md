### Step 9: the draft PRs and the hand-off (letter Z)

Run in the build worktree, after step 8 pushed the toolkit branch. First
push the build branch, then the toolkit PR (its body names the refugium
branch), then the refugium PR (its body names the toolkit PR's URL):

```sh
cd /scratch/code/shibboleth/mr-w14s1-build
git push -u origin build/w14-stage1 > target/gate/push.txt 2>&1; echo "push exit $?"
gh -R bg002h/mnemonic-toolkit pr create --draft --base master --head build/w14-stage1-manual --title "manual(mr): W-14 stage 1 in lockstep" --body-file target/gate/manual-pr-body.txt > target/gate/manual-pr.txt 2>&1; echo "manual-pr exit $?"; cat target/gate/manual-pr.txt
```

Expected: `push exit 0`; `manual-pr exit 0` and the toolkit PR's URL.
`target/gate/manual-pr-body.txt` (written with your file-editing tool
before the command): the toolkit commit message of step 8, then the line
"Lockstep with bg002h/mnemonic-refugium branch build/w14-stage1 (its draft
PR follows); merge this first, then that PR's `ci/toolkit-manual.rev` moves
to toolkit master (the coordinator's landing).", then the attribution
lines of your session's system reminder. Then write
`target/gate/pr-body.txt` (below, `<toolkit PR URL>` the URL just
printed, the attribution lines last) and:

```sh
gh pr create --draft --base master --head build/w14-stage1 --title "W-14 stage 1: derivation and record grammar (build)" --body-file target/gate/pr-body.txt > target/gate/pr.txt 2>&1; echo "pr exit $?"; cat target/gate/pr.txt
```

Expected: `pr exit 0` and the refugium PR's URL. `target/gate/pr-body.txt`:

```text
W-14 stage 1 build: spec §11.1 (spec PR #112), Build impact (1) to (11),
plan design/PLAN_build_w14-stage1.md.

Draft: the mandatory whole-diff adversarial review runs on this head
before the PR leaves draft. It carries spec PR #112 and the plan PR; it is
never rebased (only the coordinator moves its base). The toolkit manual's
mr chapter changes in lockstep: <toolkit PR URL> (draft); CI's manual-mr
job stays red here until that PR merges and ci/toolkit-manual.rev moves
to toolkit master (the coordinator's landing). No .github/ or CI change;
no dependency change.

Phase-close gate (step 7): <the close commit's gate lines, copied>
```

Then FOLLOWUPS (10) gets the toolkit PR's number, and the status file:

```sh
TPR=$(grep -oE '/pull/[0-9]+' target/gate/manual-pr.txt | grep -oE '[0-9]+')
echo "$TPR"
python3 scripts/plan-edits.py design/PLAN_build_w14-stage1.md --step Z --subst TPR=$TPR
git add design/FOLLOWUPS.md && git commit -F target/gate/z-msg.txt && git push && echo pushed
```

Expected: the toolkit PR's number; `plan-edits: applied 1 edit(s) of step
Z to 1 file(s)`; the commit and `pushed`. `target/gate/z-msg.txt`:

```text
W-14 stage 1: FOLLOWUPS (10) names toolkit PR <TPR>
```

(the attribution lines last). Then set the status file and stop:

```sh
cd /scratch/code/shibboleth/refugium-coordinator/coordinator && git pull -q && W=/scratch/code/shibboleth/mr-w14s1-build && F=status/mr-w14s1-build.md && printf '%s\n' "# mr-w14s1-build" "Repo / branch / head: mnemonic-refugium / build/w14-stage1 / $(git -C $W rev-parse --short=8 HEAD)" "PR: $(grep -oE 'https://[^ ]+/pull/[0-9]+' $W/target/gate/pr.txt) (draft); toolkit manual: $(grep -oE 'https://[^ ]+/pull/[0-9]+' $W/target/gate/manual-pr.txt) (draft)" "State: ready for review" "Next step: the coordinator runs the whole-diff review (Opus), the folds and the landing" "Waiting on: the coordinator" "Updated: $(date -u '+%Y-%m-%d %H:%M UTC')" > $F && grep -q '^State: ready for review$' $F && git add $F && git commit -m "status: mr-w14s1-build ready for review" -- $F && git push origin coordinator && echo status-pushed
```

Expected last line: `status-pushed` (any other last line: stop and ask,
§6). This plan scripts no review, offer, merge or landing: the pin
`ci/toolkit-manual.rev` moves only after the toolkit PR merges, a step of
the coordinator's landing.

#### Edit Z1: `design/FOLLOWUPS.md` (replace)

````text
  - **(10)** the toolkit manual's `mr` chapter in lockstep (stage 1's lines; its doc-flag-lint and mutation test as CI runs them): built on the toolkit branch `build/w14-stage1-manual` (plan step 8, its draft PR); it closes when that PR merges (landing, the coordinator's), when `ci/toolkit-manual.rev` moves.
````

````text
  - **(10)** the toolkit manual's `mr` chapter in lockstep (stage 1's lines; its doc-flag-lint and mutation test as CI runs them): built on the toolkit branch `build/w14-stage1-manual` (plan step 8, bg002h/mnemonic-toolkit PR <TPR>); it closes when that PR merges (landing, the coordinator's), when `ci/toolkit-manual.rev` moves.
````
