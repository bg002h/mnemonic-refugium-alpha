#!/usr/bin/env python3
"""J3 plan review r1 fold: §7's record of the fold's replay and its gaps
(lead-s7.md), its numbers from replay 2's step logs. Run once, after
refresh_counts.py."""
import pathlib, re, sys
P = pathlib.Path("/scratch/code/shibboleth/mr-j3-parts")
G = pathlib.Path("/scratch/code/shibboleth/mr-j3-r1fold-replay/target/gate")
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
head = f"""**What the plan's own gate ran** (the review r1 fold, re-run in full on
this file as folded; before it, the answers' fold's replay and the lead's
first replay gave the earlier counts: §7 of `plan-fold-j3-open-fold.md`
and of the author's report). The fold's replay ran on a fresh scratch
worktree of master `1ae6382c`, `/scratch/code/shibboleth/mr-j3-r1fold-replay`,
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
rep("lead-s7.md", """there (`design/plan-fold-j3-parts/open-fold/mut-results.txt`): each
killed by the rows the steps name.""", """there (`design/plan-fold-j3-parts/open-fold/mut-results.txt`): each
killed by the rows the steps name. The review r1 fold's code and rows
were measured the same way, on this plan as it stood replayed to step 10
(`/scratch/code/shibboleth/mr-j3-r1-dev`, `4200 tests run: 4200 passed`)
with every r1 fix applied (`4202 tests run: 4202 passed, 34 skipped`;
fmt, clippy, rustdoc 0; `design/plan-fold-j3-parts/r1-fold/dev.diff`),
and its 17 one-line mutations run there against every `fj3_` row
(`r1-fold/mut-results.txt`), each killed by the rows the steps name. Its
first replay found one row that failed at its home step (L I-2's leg 4
in `fj3_at47_chain_flags`, homed S, checked an AT48 line, step H's): the
leg was split by home (D19), and this file's replay is the second.""")
rep("lead-s7.md", """  with a `--sibling`), and the two audited readers no fixture reaches
  (Q5).""", """  with a `--sibling`), and the two audited readers no fixture reaches
  (Q5). From the review r1 fold: `fj3_flag_sibling_values`' md1 leg
  pins the verb's clap refusal of an md1 value, not that `create`
  takes that md1 card as `--sibling`; `fj3_at50_hot_seat_below_parent`
  has one fixture (HB: the hot seat @0 below its parent's one seat);
  the r1 reports' Minors (row gaps among them) are filed
  `deferred-minor`, not folded.""")
print("ok", base, red, nr, fj3, tot, nfn[-1])
