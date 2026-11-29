#!/usr/bin/env python3
"""Whether two plan files carry the same edit blocks and the same `sh`
blocks per step (what the replay runs). Usage: blocks_equal.py A B"""
import re
import sys

sys.path.insert(0, "/scratch/code/shibboleth/mr-plan-fold-j3/scripts")


def sh(t):
    steps, cur, inb, buf, in4 = {}, None, False, [], False
    for l in t.split("\n"):
        if not inb and l.startswith("````"):
            in4 = not in4 if (l == "````" or not in4) else in4
            continue
        if in4:
            continue
        m = re.match(r"^### Step (\d+):", l)
        if m and not inb:
            cur = int(m.group(1)); steps.setdefault(cur, []); continue
        if re.match(r"^## [0-9]", l) and not inb and not l.startswith("## 5."):
            cur = None
        if l.startswith("```sh") and cur is not None and not inb:
            inb, buf = True, []; continue
        if inb and l == "```":
            steps[cur].append("\n".join(buf)); inb = False; continue
        if inb:
            buf.append(l)
    return steps


def edits(t):
    import importlib.util
    spec = importlib.util.spec_from_file_location("pe", "/scratch/code/shibboleth/mr-plan-fold-j3/scripts/plan-edits.py")
    pe = importlib.util.module_from_spec(spec); spec.loader.exec_module(pe)
    return pe.parse(t)


a, b = (open(f).read() for f in sys.argv[1:3])
ea, eb = edits(a), edits(b)
sa, sb = sh(a), sh(b)
print("edit blocks:", len(ea), len(eb), "equal" if ea == eb else "DIFFER")
print("sh blocks:", sum(map(len, sa.values())), sum(map(len, sb.values())), "equal" if sa == sb else "DIFFER")
if sa != sb:
    for k in sorted(set(sa) | set(sb)):
        if sa.get(k) != sb.get(k):
            print("step", k, "differs")
