### Step 13: the draft PRs and the hand-off (letter Z)

Run in the build worktree, after step 12 pushed the toolkit branch. The
toolkit PR first (its body names the refugium branch), then the
refugium PR (its body names the toolkit PR's URL):

```sh
gh -R bg002h/mnemonic-toolkit pr create --draft --base master --head build/mr-fold-j3-manual --title "manual: mr chapter, refugium fold J slice J3" --body-file target/gate/manual-pr-body.txt > target/gate/manual-pr.txt 2>&1; echo "manual-pr exit $?"; cat target/gate/manual-pr.txt
```

Expected: `manual-pr exit 0` and the toolkit PR's URL.
`target/gate/manual-pr-body.txt` (written with your file-editing tool
before the command): the toolkit commit message of step 12, then the
line "Lockstep with bg002h/mnemonic-refugium branch build/fold-j3 (its
draft PR follows); draft until that PR merges. It documents the new
flag `mr lost-or-stolen --sibling <mr1>` (J3-PLAN-OPEN Q7).", then the attribution
lines of your session's system reminder. Then write
`target/gate/pr-body.txt` (below, `<toolkit PR URL>` the URL just
printed, the attribution lines last) and:

```sh
gh pr create --draft --base master --head build/fold-j3 --title "fold J slice J3: loss and theft (build)" --body-file target/gate/pr-body.txt > target/gate/pr.txt 2>&1; echo "pr exit $?"; cat target/gate/pr.txt
```

Expected: `pr exit 0` and the refugium PR's URL. `target/gate/pr-body.txt`:

```text
Fold J slice J3 build: spec "Fold J, slice J3" (§5f), Build impact (1)
to (<NITEMS>), plan design/PLAN_build_fold-j3.md.

Draft: the mandatory whole-diff adversarial review runs on this head
before the PR leaves draft. The toolkit manual's mr chapter changes in
lockstep: <toolkit PR URL> (draft). No .github/ or CI change; no
dependency change.

Phase-close gate (step 11): <the close commit's gate lines, copied>
```

Then FOLLOWUPS (11) and the J3-PLAN-OPEN Q7 manual line (each closed by
the toolkit PR's number) and the status file:

```sh
TPR=$(grep -oE '/pull/[0-9]+' target/gate/manual-pr.txt | grep -oE '[0-9]+')
echo "$TPR"
python3 scripts/plan-edits.py design/PLAN_build_fold-j3.md --step Z --subst TPR=$TPR
git add design/FOLLOWUPS.md && git commit -F target/gate/z-msg.txt && git push && echo pushed
```

Expected: the toolkit PR's number; `plan-edits: applied 2 edit(s) of
step Z to 1 file(s)`; the commit and `pushed`. `target/gate/z-msg.txt`:

```text
fold J slice J3: FOLLOWUPS (11) and the Q7 manual line closed by toolkit PR <TPR>
```

(the attribution lines last). Then set the status file and stop
(J3 plan review r1 `tail` I-1: the path, the fields, the commit and the
push are scripted, as J2's step 10.4 is):

```sh
cd /scratch/code/shibboleth/refugium-coordinator/coordinator && git pull -q && W=/scratch/code/shibboleth/mr-fold-j3-build && F=status/mr-fold-j3-build.md && printf '%s\n' "# mr-fold-j3-build" "Repo / branch / head: mnemonic-refugium / build/fold-j3 / $(git -C $W rev-parse --short=8 HEAD)" "PR: $(grep -oE 'https://[^ ]+/pull/[0-9]+' $W/target/gate/pr.txt) (draft); toolkit manual: $(grep -oE 'https://[^ ]+/pull/[0-9]+' $W/target/gate/manual-pr.txt) (draft)" "State: ready for review" "Next step: the coordinator runs the whole-diff review (Opus), the folds and the offer" "Waiting on: the coordinator" "Updated: $(date -u '+%Y-%m-%d %H:%M UTC')" > $F && grep -q '^State: ready for review$' $F && git add $F && git commit -m "status: mr-fold-j3-build ready for review" -- $F && git push origin coordinator && echo status-pushed
```

Expected last line: `status-pushed` (any other last line: stop and ask,
§6). This plan scripts no review, offer or merge.

#### Edit Z1: `design/FOLLOWUPS.md` (replace)

````text
<Z1FIND>
````

````text
<Z1WITH>
````

#### Edit Z2: `design/FOLLOWUPS.md` (replace)

````text
AT47's letters and line 2a: `owed-to-build`.
````

````text
AT47's letters and line 2a: `resolved` (bg002h/mnemonic-toolkit PR <TPR>).
````
