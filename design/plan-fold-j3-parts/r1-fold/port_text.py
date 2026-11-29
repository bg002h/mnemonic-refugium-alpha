#!/usr/bin/env python3
"""J3 plan review r1 fold: front I-1 (line 2a's copies) and tail I-1
(step 13's status block, §6's path) in the parts. Run once, in order."""
import pathlib, sys
P = pathlib.Path("/scratch/code/shibboleth/mr-j3-parts")
def rep(name, old, new, cnt=1):
    p = P / name; s = p.read_text()
    if s.count(old) != cnt:
        sys.exit(f"{name}: {s.count(old)} of {old[:100]!r}")
    p.write_text(s.replace(old, new))
OLD = ("these letters leave out only what the cards given to this run name: if you have another card on these "
       "origin paths (one the command below takes as `--sibling`), run this again with each such card as "
       "`--sibling` before you make any seed")
NEW = ("these letters leave out only what the cards given to this run name: if you have another mr1 card on these "
       "origin paths (one the command below takes as `--sibling`), run this again with each such mr1 card as "
       "`--sibling` before you make any seed; an md1 card names no letter: give it to the command below only")
for f in ("S-green.md", "S-red.md", "T-green.md"):
    rep(f, OLD, NEW)
rep("S-green.md", """/// `--sibling` (J3-PLAN-OPEN Q7, C+).
pub const AT47_SIBLING_HINT""", """/// `--sibling` (J3-PLAN-OPEN Q7, C+; its mr1 and md1 clauses: J3 plan review
/// r1 `front` I-1).
pub const AT47_SIBLING_HINT""")
rep("S-green.md", """  run name: … before you make any seed", `lost_text::AT47_SIBLING_HINT`,""",
    """  run name: … give it to the command below only", `lost_text::AT47_SIBLING_HINT`,""")
# tail I-1: step 13's status file, scripted
rep("lead-stepZ.md", """(the attribution lines last). Then set the status file
`status/mr-fold-j3-build.md` of the coordinator worktree to "ready for
review", with both PR URLs and the close commit's gate lines (its format:
`status/README.md` there), and stop. This plan scripts no review, offer
or merge.
""", """(the attribution lines last). Then set the status file and stop
(J3 plan review r1 `tail` I-1: the path, the fields, the commit and the
push are scripted, as J2's step 10.4 is):

```sh
cd /scratch/code/shibboleth/refugium-coordinator/coordinator && git pull -q && W=/scratch/code/shibboleth/mr-fold-j3-build && F=status/mr-fold-j3-build.md && printf '%s\\n' "# mr-fold-j3-build" "Repo / branch / head: mnemonic-refugium / build/fold-j3 / $(git -C $W rev-parse --short=8 HEAD)" "PR: $(grep -oE 'https://[^ ]+/pull/[0-9]+' $W/target/gate/pr.txt) (draft); toolkit manual: $(grep -oE 'https://[^ ]+/pull/[0-9]+' $W/target/gate/manual-pr.txt) (draft)" "State: ready for review" "Next step: the coordinator runs the whole-diff review (Opus), the folds and the offer" "Waiting on: the coordinator" "Updated: $(date -u '+%Y-%m-%d %H:%M UTC')" > $F && grep -q '^State: ready for review$' $F && git add $F && git commit -m "status: mr-fold-j3-build ready for review" -- $F && git push origin coordinator && echo status-pushed
```

Expected last line: `status-pushed` (any other last line: stop and ask,
§6). This plan scripts no review, offer or merge.
""")
rep("lead-s6.md", """`status/mr-fold-j3-build.md` of the coordinator worktree
(`/scratch/code/shibboleth/refugium-coordinator`; its format:
`status/README.md` there), and ask Brian; do not choose. Stop when:""",
    """`/scratch/code/shibboleth/refugium-coordinator/coordinator/status/mr-fold-j3-build.md`
(its format: `README.md` in that directory; commit it and push it to the
branch `coordinator`, as step 13's block does), and ask Brian; do not
choose. Stop when:""")
print("ok")
