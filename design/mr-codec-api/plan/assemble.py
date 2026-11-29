#!/usr/bin/env python3
"""Assembles design/PLAN_build_mr-codec-api.md from plan.in.md and gen-blocks.py's output.

  python3 design/mr-codec-api/plan/assemble.py <blocks dir>

Run from the repository top. In plan.in.md, a line `@@BLOCKS X@@` becomes
the edit blocks of letter X (<blocks dir>/X.md), `@@TOUCH X@@` the step's
`touch` line for its new files (nothing when it has none), and
`@@STATUS X@@` the expected `git status --short` lines, `@@COUNT X@@` the
number of edit blocks of letter X and `@@FILES X@@` the number of files
they edit. Then it checks that
`scripts/plan-edits.py` parses every block and that every run block ID
occurs once (run-block.py's own parser).

What it does not cover: whether the blocks apply (the plan replay applies
them) and the prose.
"""
import re
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
OUT = Path("design/PLAN_build_mr-codec-api.md")


def main():
    bdir = Path(sys.argv[1])
    src = (HERE / "plan.in.md").read_text()

    def sub(m):
        kind, letter = m.group(1), m.group(2)
        if kind == "BLOCKS":
            return (bdir / f"{letter}.md").read_text().rstrip("\n")
        if kind in ("COUNT", "FILES"):
            heads = re.findall(r"^#### Edit [A-Z]\d+: `([^`]+)`", (bdir / f"{letter}.md").read_text(), re.M)
            return str(len(heads) if kind == "COUNT" else len(set(heads)))
        if kind == "TOUCH":
            t = (bdir / f"{letter}.touch").read_text().split()
            return f"touch {' '.join(t)}" if t else ": no new file"
        return (bdir / f"{letter}.status").read_text().rstrip("\n")

    text = re.sub(r"@@(BLOCKS|TOUCH|STATUS|COUNT|FILES) ([A-Z])@@", sub, src)
    left = re.findall(r"@@[A-Z]+[^@]*@@", text)
    if left:
        raise SystemExit(f"assemble: markers left: {left}")
    OUT.write_text(text)
    sys.path.insert(0, str(HERE))
    import importlib
    rb = importlib.import_module("run-block")
    ids = rb.blocks(text)
    sys.path.insert(0, "scripts")
    pe = importlib.import_module("plan-edits")
    edits = pe.parse(text)
    letters = {}
    for e in edits:
        letters[e[0][0]] = letters.get(e[0][0], 0) + 1
    print(f"assemble: {OUT} {len(text.splitlines())} lines; {len(ids)} run blocks; "
          f"{len(edits)} edit blocks {dict(sorted(letters.items()))}")


if __name__ == "__main__":
    main()
