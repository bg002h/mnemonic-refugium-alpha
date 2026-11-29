## 2. The items and where each is built

The GREEN steps (§5) are, in order: **M** `member --for-spend` in card
seats and the cross-verb audit (step 2), **L** the codec `lost.rs`, what
`mr lost-or-stolen` computes (step 3), **V** the verb, its checks, the
tip line, AT36, AT37 and the triage frame (step 4), **O** the verdict
and the plain-item lines (step 5), **G** destroyed items, carriers and
gone seats (step 6), **S** AT47, the successor command (step 7), **H**
AT48, the older-epoch line and "E and S" (step 8), **K** kit notes, the
destination rule and §7a's rows (step 9), **P** the pages (step 10);
then **B** bookkeeping and the phase-close gate (step 11), **T** the
toolkit (step 12), the draft PRs and the hand-off (step 13). Each
FOLLOWUPS line is closed by the GREEN commit after which every row it
names passes (the latest §4.3 home of its rows, or the step that builds
the last part it names when that is later); step 11's edits write that
commit's hash into it.

<ITEMTABLE>

The command check that every numbered item maps to a step (run by the
author; step 0 runs it again):

```sh
python3 - <<'PY'
import re
plan = open("design/PLAN_build_fold-j3.md").read()
table = plan[plan.index("| Item | What |"):]
table = table[: table.index("\n\n")]
items = re.findall(r"^\| \*\*\((\d+)\)\*\* \|", table, re.M)
print(len(items), sorted(set(map(int, items))) == list(range(1, <NITEMS> + 1)))
PY
```

Expected: `<NITEMS> True`.
