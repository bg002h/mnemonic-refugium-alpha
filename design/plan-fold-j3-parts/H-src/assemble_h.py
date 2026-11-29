#!/usr/bin/env python3
"""Section H: assemble H-green.md and H-red.md from H-src."""
import subprocess
from pathlib import Path

SRC = Path("/scratch/code/shibboleth/mr-j3-parts/H-src")
OUT = Path("/scratch/code/shibboleth/mr-j3-parts")
edits = subprocess.run(["python3", str(SRC / "mkedits.py")], capture_output=True, text=True, check=True).stdout
red = subprocess.run(["python3", str(SRC / "mkred.py")], capture_output=True, text=True, check=True).stdout
g = [
    (SRC / "green-head.md").read_text(),
    (SRC / "green-rows.md").read_text(),
    "#### The edits of step 8 (letter H)\n\n"
    "H1 and H2 are appends (each section's texts and codec items go at the\n"
    "end of the shared files, under their own heading); H3 replaces\n"
    "`sweep.rs` from its `use` line to its end.\n\n" + edits,
    (SRC / "green-run.md").read_text(),
    (SRC / "green-decisions.md").read_text(),
    (SRC / "green-notcovered.md").read_text(),
    (SRC / "green-machine.md").read_text(),
]
(OUT / "H-green.md").write_text("\n".join(x.rstrip("\n") + "\n" for x in g))
(OUT / "H-red.md").write_text(red)
print("written")
