#!/usr/bin/env python3
"""Merge the sections' TRACE edits line by line: each section's changes
(difflib against the base) applied to the running text, every changed run
of lines found by its old text (exactly once) or, for an insertion, put
after the line before it. Usage: merge_trace.py <worktree> <base commit> <branch>..."""
import difflib, subprocess, sys
wt, base, brs = sys.argv[1], sys.argv[2], sys.argv[3:]
R = "/scratch/code/shibboleth/mnemonic-refugium"
F = "design/TRACE_mr_v0_1.md"
show = lambda c: subprocess.run(["git", "-C", R, "show", f"{c}:{F}"], capture_output=True, text=True, check=True).stdout.split("\n")
b = show(base)
cur = list(b)
for br in brs:
    v = show(br)
    for tag, i1, i2, j1, j2 in difflib.SequenceMatcher(a=b, b=v, autojunk=False).get_opcodes():
        if tag == "equal":
            continue
        old, new = b[i1:i2], v[j1:j2]
        if old:
            hits = [k for k in range(len(cur) - len(old) + 1) if cur[k:k + len(old)] == old]
            assert len(hits) == 1, (br, tag, old[:1], len(hits))
            k = hits[0]
            cur[k:k + len(old)] = new
        else:
            prev = b[i1 - 1]
            hits = [k for k, l in enumerate(cur) if l == prev]
            assert len(hits) == 1, (br, "insert after", prev[:80], len(hits))
            # skip lines other sections already inserted right after prev
            k = hits[0] + 1
            cur[k:k] = new
        print(f"{br[:8]}: {tag} {len(old)} -> {len(new)} line(s)")
open(f"{wt}/{F}", "w").write("\n".join(cur))
