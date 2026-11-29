## 2. The items and where each is built

The GREEN steps (§5) are, in order: **W** walk 2b (step 2), **H** the
horizon's high bit (step 3), **C** every printed `mr child --check`
names `--letters`, and RPI's four sections (step 4), **P** the per-root
`--root-letters`, `--grown none`, their texts and the J2/J3 pages (step
5), **L** the later-card line on every card of a set with a root, and
G31 (step 6); then **B** bookkeeping and the phase-close gate (step 7),
**T** the toolkit (step 8), the draft PRs and the hand-off (step 9).
Each FOLLOWUPS line is closed by the GREEN commit after which every row
it names passes (the latest §4.3 home of its rows, or the step that
builds the last part it names when that is later); step 7's edits write
that commit's hash into it.

| Item | What | Built in | Closing GREEN |
|---|---|---|---|
{{ITEMROWS}}

The command check that every numbered item maps to a step (run by the
author; step 0 runs it again):

```sh
python3 - <<'PY'
import re
plan = open("design/PLAN_build_w14-stage1.md").read()
table = plan[plan.index("| Item | What |"):]
table = table[: table.index("\n\n")]
items = re.findall(r"^\| \*\*\((\d+)\)\*\* \|", table, re.M)
print(len(items), sorted(set(map(int, items))) == list(range(1, 11 + 1)))
PY
```

Expected: `11 True`.
