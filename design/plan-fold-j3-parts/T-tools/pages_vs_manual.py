#!/usr/bin/env python3
"""Compare each page of PAGES (the script's stdout: title, empty line, body; pages
separated by an empty line, titles given) against the manual's `### <title>` text block.
Usage: pages_vs_manual.py PAGES MANUAL TITLE..."""
import sys
pages = open(sys.argv[1], encoding="utf-8").read()
man = open(sys.argv[2], encoding="utf-8").read().split("\n")
titles = sys.argv[3:]
# split pages by known titles
lines = pages.rstrip("\n").split("\n")
starts = []
for t in titles:
    c = [i for i, l in enumerate(lines) if l == t and (i == 0 or lines[i - 1] == "") and i + 1 < len(lines) and lines[i + 1] == ""]
    starts.append(c[0])
bad = 0
for k, t in enumerate(titles):
    end = starts[k + 1] - 1 if k + 1 < len(titles) else len(lines)
    page = lines[starts[k]:end]
    h = [i for i, l in enumerate(man) if l == "### " + t]
    if len(h) != 1:
        print(f"{t!r}: {len(h)} manual headings"); bad += 1; continue
    a = h[0] + 2
    assert man[a] == "```text", (t, man[a])
    b = man.index("```", a + 1)
    if man[a + 1:b] != page:
        bad += 1
        import difflib
        print("\n".join(difflib.unified_diff(man[a + 1:b], page, "manual", "pages", lineterm="", n=0)))
    else:
        print(f"{t!r}: equal ({len(page)} lines)")
print("pages differing:", bad)
