#!/usr/bin/env python3
"""Print a manual Flags table from `mr <verb> --help` on stdin: one row per argument and
option (but -h/--help), the flag cell as clap prints it, the help text verbatim with every
<x> outside a code span written \\<x\\> and every | written \\|."""
import re, sys
sys.path.insert(0, __file__.rsplit("/", 1)[0])
text = sys.stdin.read().split("\n")
rows, cur = [], None
sec = None
for l in text:
    if l in ("Arguments:", "Options:"):
        sec = l; continue
    if sec is None or not l.strip():
        if not l.strip():
            sec = sec if sec else None
        continue
    m = re.match(r"^ {2,}((?:-[a-zA-Z], )?--[a-z][a-z0-9-]*(?: <[^>]+>)?(?:\.\.\.)?|\[[^\]]+\](?:\.\.\.)?|<[^>]+>(?:\.\.\.)?)  +(\S.*)$", l)
    if m:
        cur = [m.group(1).strip(), m.group(2).strip()]
        rows.append(cur)
    elif cur and l.startswith("      "):
        cur[1] += " " + l.strip()
def esc(t):
    out, code = [], False
    for part in re.split(r"(`)", t):
        if part == "`":
            code = not code; out.append(part)
        elif code:
            out.append(part)
        else:
            out.append(re.sub(r"<([^<>\s][^<>]*)>", r"\\<\1\\>", part))
    return "".join(out).replace("|", "\\|")
print("| Flag | Purpose |")
print("|---|---|")
for f, h in rows:
    f = re.sub(r"^-[a-zA-Z], ", "", f)
    if f in ("--help", "--version"):
        continue
    print(f"| `{f}` | {esc(h)} |")
