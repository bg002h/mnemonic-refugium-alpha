### Step 9: the draft PRs and the hand-off (letter Z)

Run in the build worktree, after step 8 pushed the toolkit branch. First
push the build branch, then the toolkit PR (its body names the refugium
branch), then the refugium PR (its body names the toolkit PR's URL):

```sh
cd /scratch/code/shibboleth/mr-b2-build
git push -u origin build/batch-2 > target/gate/push.txt 2>&1; echo "push exit $?"
gh -R bg002h/mnemonic-toolkit pr create --draft --base master --head build/mr-batch-2-manual --title "manual(mr): mr-batch-2 in lockstep" --body-file target/gate/manual-pr-body.txt > target/gate/manual-pr.txt 2>&1; echo "manual-pr exit $?"; cat target/gate/manual-pr.txt
```

Expected: `push exit 0`; `manual-pr exit 0` and the toolkit PR's URL.
`target/gate/manual-pr-body.txt` (written with your file-editing tool
before the command): the toolkit commit message of step 8, then the line
"Lockstep with bg002h/mnemonic-refugium branch build/batch-2 (its draft
PR follows); merge this first, then that PR's `ci/toolkit-manual.rev`
moves to toolkit master (the coordinator's landing).", then the
attribution lines of your session's system reminder. Then write
`target/gate/pr-body.txt` (below, `<toolkit PR URL>` the URL just
printed, the attribution lines last) and:

```sh
cd /scratch/code/shibboleth/mr-b2-build
gh pr create --draft --base master --head build/batch-2 --title "mr-batch-2: twelve printed-command and wrong-data fixes (build)" --body-file target/gate/pr-body.txt > target/gate/pr.txt 2>&1; echo "pr exit $?"; cat target/gate/pr.txt
```

Expected: `pr exit 0` and the refugium PR's URL. `target/gate/pr-body.txt`:

```text
mr-batch-2 build: spec §12 (spec PR #115), Build impact (1) to (14),
plan design/PLAN_build_batch-2.md.

Draft: the mandatory whole-diff adversarial review runs on this head
before the PR leaves draft. It carries spec PR #115 and the plan PR; it is
never rebased (only the coordinator moves its base). The toolkit manual's
mr chapter changes in lockstep: <toolkit PR URL> (draft); CI's manual-mr
job stays red here until that PR merges and ci/toolkit-manual.rev moves
to toolkit master (the coordinator's landing). CI files:
ci/code-docs-exempt.txt exempts design/plan-b2-parts/ (plan §3.4), and
ci/toolkit-manual.rev moves at landing; no .github/ change; no dependency
change.

Phase-close gate (step 7): <the close commit's gate lines, copied>
```

Then FOLLOWUPS (13) gets the toolkit PR's number, and the status file:

```sh
cd /scratch/code/shibboleth/mr-b2-build
TPR=$(grep -oE '/pull/[0-9]+' target/gate/manual-pr.txt | grep -oE '[0-9]+')
echo "$TPR"
python3 scripts/plan-edits.py design/PLAN_build_batch-2.md --step Z --subst TPR=$TPR
git add design/FOLLOWUPS.md && git commit -F target/gate/z-msg.txt && git push && echo pushed
```

Expected: the toolkit PR's number; `plan-edits: applied 1 edit(s) of step
Z to 1 file(s)`; the commit and `pushed`. `target/gate/z-msg.txt`:

```text
mr-batch-2: FOLLOWUPS (13) names toolkit PR <TPR>
```

(the attribution lines last). Then set the status file and stop:

```sh
cd /scratch/code/shibboleth/refugium-coordinator/coordinator && git pull -q && W=/scratch/code/shibboleth/mr-b2-build && F=status/mr-batch-2-build.md && printf '%s\n' "# mr-batch-2-build" "Repo / branch / head: mnemonic-refugium / build/batch-2 / $(git -C $W rev-parse --short=8 HEAD)" "PR: $(grep -oE 'https://[^ ]+/pull/[0-9]+' $W/target/gate/pr.txt) (draft); toolkit manual: $(grep -oE 'https://[^ ]+/pull/[0-9]+' $W/target/gate/manual-pr.txt) (draft)" "State: ready for review" "Next step: the coordinator runs the whole-diff review (Opus), the folds and the landing" "Waiting on: the coordinator" "Updated: $(date -u '+%Y-%m-%d %H:%M UTC')" > $F && grep -q '^State: ready for review$' $F && git add $F && git commit -m "status: mr-batch-2-build ready for review" -- $F && git push origin coordinator && echo status-pushed
```

Expected last line: `status-pushed` (any other last line: stop and ask,
§6). This plan scripts no review, offer, merge or landing: the pin
`ci/toolkit-manual.rev` moves only after the toolkit PR merges, a step of
the coordinator's landing.

{{ZBLOCK}}
