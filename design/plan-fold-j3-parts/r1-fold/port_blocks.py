#!/usr/bin/env python3
"""J3 plan review r1 fold: port the dev tree's changed top-level items
(GREEN P bbeeedf5 -> dev HEAD) into the parts, each old item replaced
where it occurs exactly once among the parts' .md files. New items are
listed, not placed (the fold places them in new or extended edit blocks).
Usage: port_blocks.py [--apply]"""
import pathlib, re, subprocess, sys
W = "/scratch/code/shibboleth/mr-j3-r1-dev"
P = pathlib.Path("/scratch/code/shibboleth/mr-j3-parts")
files = subprocess.run(["git", "-C", W, "diff", "--name-only", "bbeeedf5", "HEAD", "--", "crates"],
                       capture_output=True, text=True).stdout.split()
def items(t):
    return re.split(r"\n\n(?=(?:///|//!|#\[|pub |fn |const |use |impl |// ))", t)
parts = {p: p.read_text() for p in P.glob("*.md") if not p.name.startswith("PLAN_build")}
apply = "--apply" in sys.argv
for f in files:
    old = subprocess.run(["git", "-C", W, "show", f"bbeeedf5:{f}"], capture_output=True, text=True).stdout
    new = (pathlib.Path(W) / f).read_text()
    oi, ni = items(old), items(new)
    so, sn = set(oi), set(ni)
    gone = [x for x in oi if x not in sn]
    added = [x for x in ni if x not in so]
    import difflib
    sm = difflib.SequenceMatcher(a=oi, b=ni, autojunk=False)
    for tag, a1, a2, b1, b2 in sm.get_opcodes():
        if tag == "equal":
            continue
        olds, news = oi[a1:a2], ni[b1:b2]
        key = lambda x: (re.findall(r"fn ([a-z0-9_]+)\(", x) or [x.splitlines()[0]])[0]
        om = {key(x): x for x in olds}
        for n in news:
            k = key(n)
            if k not in om:
                print(f"NEW in {f}: {k} ({n.count(chr(10)) + 1} lines)")
                if apply:
                    (P / "r1-fold" / "new-items").mkdir(exist_ok=True)
                    (P / "r1-fold" / "new-items" / f"{k}.rs").write_text(n + "\n")
                continue
            o = om.pop(k)
            if o.rstrip("\n") == n.rstrip("\n"):
                continue
            hits = [(p.name, s.count(o)) for p, s in parts.items() if o in s]
            print(f"{tag} {f}: {k} -> hits {hits}")
            if apply and len(hits) == 1 and hits[0][1] == 1:
                p = P / hits[0][0]
                parts[p] = parts[p].replace(o, n)
                p.write_text(parts[p])
        for k in om:
            print(f"GONE in {f}: {k}")
