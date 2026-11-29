#!/usr/bin/env python3
"""Step 7's FOLLOWUPS closures (the author's B commit, from which the plan's
B blocks are generated). Usage, from the lead worktree's root:
  python3 -I bookkeeping.py <homes.json>
homes.json maps each B2 row to its home step letter (O, F, N, U, C). Each
closure names its GREEN by a placeholder `<GO>` … `<GC>` and `<RED>`, which
step 7.1 fills with `plan-edits --subst`.
"""
import json
import pathlib
import re
import sys

FU = pathlib.Path("design/" + "FOLLOWUPS.md")
ORDER = "OFNUC"
homes = json.load(open(sys.argv[1]))
s = FU.read_text()


def section(slug):
    a = s.index(f"### `{slug}`")
    b = s.index("\n### ", a + 1)
    return a, b


def rewrite(slug, fn):
    global s
    a, b = section(slug)
    s = s[:a] + fn(s[a:b]) + s[b:]


def g(x):
    return f"`closed` by `<G{x}>` (GREEN {x})"


# Build impact items: the step that builds each, and the latest home of its rows.
ITEM_STEP = {1: "O", 2: "O", 3: "O", 4: "F", 5: "N", 6: "U", 7: "U", 8: "C", 9: "U", 10: "C", 11: "N", 12: "O"}
PAP = json.load(open(pathlib.Path(sys.argv[1]).with_name("pap.json")))  # row -> "R" or "P"
ITEM_ROWS = json.load(open(pathlib.Path(sys.argv[1]).with_name("itemrows.json")))  # "k" -> [rows]


def close_of(k):
    xs = [ITEM_STEP[k]] + [homes[r] for r in ITEM_ROWS.get(str(k), [])]
    return max(xs, key=ORDER.index)


def bi(t):
    for k in range(1, 13):
        t, n = re.subn(rf"(\n  - \*\*\({k}\)\*\* [^\n]*): `owed-to-build`\.", lambda m: f"{m.group(1)}: {g(close_of(k))}.", t)
        assert n == 1, k
    t, n = re.subn(r"(\n  - \*\*\(13\)\*\* [^\n]*); closes when that toolkit PR merges and `ci/toolkit-manual.rev` moves \(the landing's\): `owed-to-build`\.",
                   r"\1: built on the toolkit branch `build/mr-batch-2-manual` (plan step 8, its draft PR); it closes when that PR merges and `ci/toolkit-manual.rev` moves (the landing's).", t)
    assert n == 1
    t, n = re.subn(r"(\n  - \*\*\(14\)\*\* [^\n]*): `owed-to-build`\.", lambda m: f"{m.group(1)}: {g('C')}.", t)
    assert n == 1
    t, n = re.subn(r"\n- \*\*Status:\*\* `owed-to-build`\n", "\n- **Status:** `closed` but item (13), which closes at landing (RED `<RED>`, last GREEN `<GC>`).\n", t)
    assert n == 1
    return t


def ro(t):
    def one(m):
        row = m.group(2)
        h = homes[row]
        extra = "; `runs nothing printed` in its place, plan §4.4" if PAP.get(row) == "P" else ""
        return f"{m.group(1)}: `closed` by `<G{h}>` (GREEN {h}, its row's home{extra})."
    t, n = re.subn(r"(\n  - \*\*\(\d+\)\*\* `(p13s_[a-z0-9_]+)` [^\n]*): `owed-to-build`\.", one, t)
    assert n == 29, n
    t, n = re.subn(r"\n- \*\*Status:\*\* `owed-to-build`\n", "\n- **Status:** `closed` (RED `<RED>`, last GREEN `<GC>`).\n", t)
    assert n == 1
    return t


def pre(t):
    for k in range(1, 13):
        t, n = re.subn(rf"(\n  - \*\*\({k}\)\*\* [^\n]*): `open`\.", lambda m: f"{m.group(1)}: {g(close_of(k))}, Build impact ({k}).", t)
        assert n == 1, k
    t, n = re.subn(r"\n- \*\*Status:\*\* `open` \(spec written; closed item by item by the build's GREEN, Build impact \(1\) to \(12\), `mr-batch-2-build-impact`\)\.\n",
                   "\n- **Status:** `closed` (the mr-batch-2 build, plan `design/PLAN_build_batch-2.md`: RED `<RED>`, last GREEN `<GC>`; each item by its Build impact item's GREEN).\n", t)
    assert n == 1
    return t


def r262(t):
    old = 'Suggested fix: "beside an open holder\'s kit (the creator\'s, a co-signer\'s or an open heir\'s)".'
    assert t.count(old) == 1
    return t.replace(old, old + " **Closed by the mr-batch-2 build (item 2, GREEN O `<GO>`): §5c's clause reads \"held both by an open holder's kit (the creator's, a co-signer's or an open heir's) and by the kit of one or more heirs …\" (review r1 N-3).**")


def jf1(t):
    old = "  - edits-r M-4: [author / pre-existing spec AT81] on a predecessor without fingerprints (HSP), AT81 offers H-R's seed route and record route."
    assert t.count(old) == 1
    return t.replace(old, old + " **Closed by the mr-batch-2 build (item 11, GREEN N `<GN>`): AT81's form for a predecessor with no fingerprint or key at the hot seat (review r1 N-3).**")


rewrite("mr-batch-2-build-impact", bi)
rewrite("mr-batch-2-runs-owed", ro)
rewrite("mr-pre1013-sweep-importants", pre)
rewrite("mr-r262-deferred-minors", r262)
rewrite("mr-fold-j1-plan-r1-deferred-minors", jf1)
FU.write_text(s)
print("bookkeeping: applied")
