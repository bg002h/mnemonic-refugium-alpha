#!/usr/bin/env python3
"""J3 plan review r2 fold: §7's record of the fold's replay and its gaps
(lead-s7.md), its numbers from the fold's replay step logs. Run once, after
refresh_counts.py."""
import pathlib, re, sys
P = pathlib.Path("/scratch/code/shibboleth/mr-j3-parts")
G = pathlib.Path("/scratch/code/shibboleth/mr-j3-r2fold-replay/target/gate")
def rep(name, old, new):
    p = P / name; s = p.read_text()
    if s.count(old) != 1:
        sys.exit(f"{name}: {s.count(old)} of {old[:90]!r}")
    p.write_text(s.replace(old, new))
t0, t1 = (G / "replay-step0.log").read_text(), (G / "replay-step1.log").read_text()
base = re.search(r"Summary \[[^\]]*\] (.*)", t0).group(1)
red = re.search(r"Summary \[[^\]]*\] (.*)", t1).group(1)
nr = re.search(r"applied (\d+) edit\(s\) of step R", t1).group(1)
fj3 = re.search(r"^FJ3: (\d+)", t1, re.M).group(1)
tot = re.search(r"^new: \| \*\*Total\*\* \|  \| \*\*(\d+)\*\*", t1, re.M).group(1)
nfn = [l for l in t1.splitlines() if re.fullmatch(r"\d+", l)]
s = (P / "lead-s7.md").read_text()
a = s.index("**What the plan's own gate ran**")
b = s.index("<REPLAYTABLE>")
head = f"""**What the plan's own gate ran** (the review r2 fold, re-run in full on
this file as folded; before it, the answers' fold's replay and the lead's
first replay gave the earlier counts: §7 of `plan-fold-j3-open-fold.md`
and of the author's report; the review r1 fold's replay,
`plan-fold-j3-r1-fold.md`). The fold's replay ran on a fresh scratch
worktree of master `1ae6382c`, `/scratch/code/shibboleth/mr-j3-r2fold-replay`,
with this PR's design files (the plan-owned edits of every fold and this
plan) committed on it; toolchain 1.85.0, clippy 0.1.85,
`MR_REQUIRE_TOOLS=1`: every step's `sh` blocks taken from this file and
run verbatim, in order, one shell per step (`replay-plan.py` in the
lead's parts, `design/plan-fold-j3-parts/`); only step 0's worktree
creation, every `git push`, the toolkit branch's name and path were
redirected to scratch, and the commit message files were written with
the first line the plan gives them. Step 0: every check as expected (the
`J3-PLAN-OPEN … ANSWERED` count `9`); the base `{base}`. Step 1: D (14),
R ({nr}), E (19) applied; the capture `kits.json` 8,716 bytes, sha256
`02002d3a…0a56`; the count row (Total 3,329 → {int(tot):,}; FJ3 {fj3}); build,
fmt, clippy, rustdoc 0; the quote check `0 new … 0 stale`; {nfn[-1]} `fn fj3_`;
`{red}` (the {fj3} rows and the 13 rewritten tests; no J3 row passes at
RED). Then each GREEN step, each printing `step-ok` with build, fmt,
clippy, rustdoc and doc tests at exit 0:

"""
s = s[:a] + head + s[b:]
p = P / "lead-s7.md"; p.write_text(s)
rep("lead-s7.md", """leg was split by home (D19), and this file's replay is the second.""",
"""leg was split by home (D19), and that file's replay was the second. The
review r2 fold's code and rows were measured on the r1 fold's replay
head `2dc2f49c` (`/scratch/code/shibboleth/mr-j3-r2-dev`) with every r2
fix applied (`4202 tests run: 4202 passed, 34 skipped`; fmt, clippy,
rustdoc 0; `design/plan-fold-j3-parts/r2-fold/dev.diff`), and its
mutations run there against every `fj3_` row (`r2-fold/mut-results.txt`),
each killed by the rows the steps name (D20); this file's replay is that
fold's.""")
rep("lead-s7.md", """  the r1 reports' Minors (row gaps among them) are filed
  `deferred-minor`, not folded.""", """  the r1 reports' Minors (row gaps among them) are filed
  `deferred-minor`, not folded. From the review r2 fold: AT48's <path>
  is G2's walk, pinned by one thresh leg (a `thresh` with a lock child);
  a `thresh` of sub-policies and a `tr()` key path in AT48 are not
  reached by a row; the r2 reports' Minors are filed `deferred-minor`.""")
print("ok", base, red, nr, fj3, tot, nfn[-1])
