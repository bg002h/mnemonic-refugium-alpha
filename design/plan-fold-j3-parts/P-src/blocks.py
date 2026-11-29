#!/usr/bin/env python3
"""Section P's block tool. `check FILE.md REPO`: for each edit block, report
whether its WITH/TEXT occurs in REPO's file as it now stands.
`sync-append FILE.md REPO BASE_REV`: set each append block's TEXT to the
file's text after BASE_REV's content (the appended tail)."""
import re, subprocess, sys
def blocks(md):
    t = open(md, encoding="utf-8").read()
    out = []
    for m in re.finditer(r"^#### Edit ([A-Z]\d+): `([^`]+)` \((\w[\w-]*)\)\n", t, re.M):
        i = m.end()
        bl = []
        for _ in range(2 if m.group(3) in ("replace", "insert-before", "insert-after") else 1):
            a = t.index("````", i); a = t.index("\n", a) + 1
            b = t.index("\n````\n", a - 1) if t[a:a+4] != "````" else a - 1
            b = t.index("\n````\n", a - 1)
            bl.append((a, b + 1)); i = b + 6
        out.append((m.group(1), m.group(2), m.group(3), bl))
    return t, out
cmd, md, repo = sys.argv[1:4]
t, bs = blocks(md)
if cmd == "check":
    for bid, path, op, bl in bs:
        f = open(f"{repo}/{path}", encoding="utf-8").read()
        a, b = bl[-1]
        print(bid, path, op, "present" if t[a:b] in f else "ABSENT", f.count(t[a:b]))
elif cmd == "sync-append":
    base = sys.argv[4]
    new = t
    for bid, path, op, bl in reversed(bs):
        if op != "append": continue
        f = open(f"{repo}/{path}", encoding="utf-8").read()
        old = subprocess.run(["git", "-C", repo, "show", f"{base}:{path}"], capture_output=True, text=True, check=True).stdout
        assert f.startswith(old), path
        a, b = bl[0]
        new = new[:a] + f[len(old):] + new[b:]
        print(bid, "synced")
    open(md, "w", encoding="utf-8").write(new)
