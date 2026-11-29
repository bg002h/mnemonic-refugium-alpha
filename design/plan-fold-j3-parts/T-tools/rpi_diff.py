#!/usr/bin/env python3
"""Diff the spec's §5c root-mode procedure copy against the manual's copies.
Usage: rpi_diff.py SPEC MANUAL"""
import sys, difflib
NAMES = ["The offline computer", "Choosing a root passphrase", "The first sitting",
    "When create refuses a root", "When a day-0 check fails", "Where each item is stored",
    "Restoring from the root plate", "Re-minting a lost card", "Recovery without mr",
    "Rehearsing the root", "Rehearsing a seed's passphrase", "A forgotten passphrase",
    "An heir spending"]
spec = open(sys.argv[1], encoding="utf-8").read().split("\n")
man = open(sys.argv[2], encoding="utf-8").read().split("\n")
s0 = next(i for i, l in enumerate(spec) if l.startswith("### 5c. "))
s1 = next(i for i, l in enumerate(spec) if l.startswith("### 5d. "))
idx = []
for n in NAMES:
    hits = [i for i in range(s0, s1) if spec[i] == "  " + n]
    idx.append(hits)
# take the last run of 13 headings in order
starts = []
prev = -1
for h in idx:
    c = [i for i in h if i > prev]
    starts.append(c[0]); prev = c[0]
# end of the last: first line after with indent < 2 that is nonblank
e = starts[-1] + 1
while e < s1 and (spec[e] == "" or spec[e].startswith("  ")):
    e += 1
starts.append(e)
total = 0
for k, n in enumerate(NAMES):
    sb = [l[2:] if l.startswith("  ") else l for l in spec[starts[k]:starts[k + 1]]]
    while sb and sb[-1] == "": sb.pop()
    h = next(i for i, l in enumerate(man) if l.startswith("#### ") and l.endswith(". " + n))
    a = man.index("```text", h) + 1
    b = man.index("```", a)
    mb = man[a:b]
    d = list(difflib.unified_diff(mb, sb, f"manual {n}", f"spec {n}", lineterm="", n=0))
    if d:
        total += 1
        print("\n".join(d))
print(f"procedures differing: {total}; spec block lines {starts[0]+1}-{starts[-1]}")
