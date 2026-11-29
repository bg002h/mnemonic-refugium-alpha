### Step 8: the toolkit manual (Build impact (13), letter T)

#### Items

- Build impact **(13)**: bg002h/mnemonic-toolkit's `mr` chapter
  (`docs/manual/src/40-cli-reference/45-mr.md`) in lockstep (§3.1 D12):
  {{TITEMS}}
- The edit blocks T1 to T{{NT}} below are the toolkit commit the plan's
  toolkit author made and checked (§3.1 D12), generated from it by the
  same tool as every other step's.

#### The run

```sh
git -C /scratch/code/shibboleth/mnemonic-toolkit fetch origin
git -C /scratch/code/shibboleth/mnemonic-toolkit rev-parse --short=8 origin/master
```

Expected: `c6563779` (any other hash: go on; the next block's `HEAD is
now at` line then names that hash, and its `plan-edits … --check` line
decides). Then:

```sh
git -C /scratch/code/shibboleth/mnemonic-toolkit worktree add -b build/mr-batch-2-manual /scratch/code/shibboleth/mt-b2-manual origin/master
cd /scratch/code/shibboleth/mt-b2-manual
P=/scratch/code/shibboleth/mr-b2-build
python3 $P/scripts/plan-edits.py $P/design/PLAN_build_batch-2.md --step T --root . --check | tail -1
MRB=$(cd $P && cargo metadata --locked --format-version 1 --no-deps | python3 -c 'import json, sys; print(json.load(sys.stdin)["target_directory"])')/debug/mr
CLIS={{CLIS}}
$MRB --version
test -x $CLIS/mk && test -x $CLIS/md && test -x $CLIS/ms && echo pinned-clis-present
python3 $P/scripts/plan-edits.py $P/design/PLAN_build_batch-2.md --step T --root .
{{TRUN}}
git status --short
```

Expected: {{TEXP}} Any other result: stop and ask, and commit nothing.

Then write `$P/target/gate/manual-msg.txt` (below, the attribution lines
last) with your file-editing tool and:

```sh
P=/scratch/code/shibboleth/mr-b2-build && cd /scratch/code/shibboleth/mt-b2-manual && test -s $P/target/gate/manual-msg.txt && git add {{TFILES}} && git status --short && git commit -F $P/target/gate/manual-msg.txt && git push -u origin build/mr-batch-2-manual && echo manual-pushed
```

Expected: {{TCOMMITEXP}}, the commit, then `manual-pushed`.
`$P/target/gate/manual-msg.txt`:

```text
manual(mr): mr-batch-2 in lockstep (mr spec §12 Build impact (13))

In lockstep with bg002h/mnemonic-refugium's mr-batch-2 build (branch
build/batch-2): {{TMSG}}
```

#### The edits of step 8 (letter T)

Paths are relative to the toolkit worktree (`--root .` above).

{{TBLOCKS}}
