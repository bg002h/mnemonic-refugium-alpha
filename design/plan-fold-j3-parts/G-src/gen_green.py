#!/usr/bin/env python3
"""Section G: writes G-green.md = green_head.md + rows table + the edits
(green-edits.md, from gen_edits.py) + run block + green_tail.md + checks."""
import pathlib
d = pathlib.Path(__file__).parent
parts = [(d/"green_head.md").read_text(), (d/"green_rows.md").read_text(),
         "#### The edits of step 6 (letter G)\n\n" + (d/"green-edits.md").read_text(),
         (d/"green_run.md").read_text(), (d/"green_tail.md").read_text(),
         (d/"green_checks.md").read_text()]
(d.parent/"G-green.md").write_text("\n".join(p.rstrip("\n") + "\n" for p in parts))
print("wrote G-green.md")
