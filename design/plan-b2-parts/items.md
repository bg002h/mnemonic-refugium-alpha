## 2. The items and where each is built

The GREEN steps (§5) are, in order: **O** the orders and the kit notes
(items 1, 2, 3 and 12; step 2), **F** AT4 (item 4; step 3), **N** AT53,
the "For a co-signer" page and AT81 (items 5 and 11; step 4), **U** the
seat-key procedure and `upgrade` (items 6, 7 and 9; step 5), **C** the
coin texts and the row-path words (items 8 and 10; step 6); then **B**
bookkeeping and the phase-close gate (step 7), **T** the toolkit (step 8),
the draft PRs and the hand-off (step 9). Each FOLLOWUPS line is closed by
the GREEN commit after which every row it names passes (the latest §4.3
home of its rows, or the step that builds the last part it names when
that is later); step 7's edits write that commit's hash into it.

| Item | What | Built in | Closing GREEN |
|---|---|---|---|
{{ITEMROWS}}

The command check that every numbered item maps to a step (run by the
author; step 0 runs it again):

```sh
python3 - <<'PY'
import re
plan = open("design/PLAN_build_batch-2.md").read()
table = plan[plan.index("| Item | What |"):]
table = table[: table.index("\n\n")]
items = re.findall(r"^\| \*\*\((\d+)\)\*\* \|", table, re.M)
print(len(items), sorted(set(map(int, items))) == list(range(1, 14 + 1)))
PY
```

Expected: `14 True`.
