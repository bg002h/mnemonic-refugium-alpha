#!/usr/bin/env python3
"""Section H scratch: run H-planowned.md's part_h on a copy of the worktree's
design/ (planowned.py's rep/rep_in_entry), then the TRACE quote check there."""
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

WT = Path("/scratch/code/shibboleth/mr-j3-sec-H")
D = WT / "target/h-planowned"
if D.exists():
    shutil.rmtree(D)
(D / "design").mkdir(parents=True)
(D / "scripts").mkdir()
for f in ["SPEC_refugium_mr1.md", "TRACE_mr_v0_1.md", "FOLLOWUPS.md"]:
    subprocess.run(["git", "-C", str(WT), "show", f"c54b294f:design/{f}"], check=True,
                   stdout=open(D / "design" / f, "w"))
for f in ["trace-quote-check.py", "trace-quote-allowlist.txt"]:
    subprocess.run(["git", "-C", str(WT), "show", f"c54b294f:scripts/{f}"], check=True,
                   stdout=open(D / "scripts" / f, "w"))
os.chdir(D)
src = Path("/scratch/code/shibboleth/mr-j3-parts/planowned.py").read_text()
src = src.split("def part_q")[0]
g = {}
exec(src, g)
md = Path("/scratch/code/shibboleth/mr-j3-parts/H-planowned.md").read_text()
code = re.search(r"```python\n(.*?)```", md, re.S).group(1)
exec(code, g)
g["part_h"]()
for p, t in g["TEXT"].items():
    Path(p).write_text(t)
print("part_h applied:", sorted(str(p) for p in g["TEXT"]))
r = subprocess.run([sys.executable, "scripts/trace-quote-check.py"], capture_output=True, text=True)
print("quote check exit", r.returncode)
print(r.stdout[-1500:], r.stderr[-800:])
t = Path("design/TRACE_mr_v0_1.md").read_text()
for n in ["fj3_at48_time_and_both_forms", "fj3_at48_chain_cards_order", "fj3_at48_older_epoch_once", "fj3_at48_r_empty_destroyed_rerun"]:
    print(n, t.count(f"| {n} | |"))
f = Path("design/FOLLOWUPS.md").read_text()
print("step H lines:", f.count("- **J3 plan, step H:**"))
