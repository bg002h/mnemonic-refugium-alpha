#!/usr/bin/env python3
"""J3-PLAN-OPEN answers' fold: §7's record of the replay and its gaps."""
import pathlib
import sys

P = pathlib.Path("/scratch/code/shibboleth/mr-j3-parts")


def rep(old, new):
    p = P / "lead-s7.md"
    s = p.read_text()
    if s.count(old) != 1:
        sys.exit(f"lead-s7: {s.count(old)} of {old[:90]!r}")
    p.write_text(s.replace(old, new))


rep("""**What the plan's own gate ran** (the lead, on a scratch worktree of the
base, `/scratch/code/shibboleth/mr-j3-replay`: `cea58b14`, which holds
master `1ae6382c`'s code, with this PR's plan-owned edits and this plan
committed on it; toolchain 1.85.0, clippy 0.1.85, `MR_REQUIRE_TOOLS=1`):""",
    """**What the plan's own gate ran** (the answers' fold, re-run in full on
this file as folded; the lead's first replay, on `cea58b14` before the
answers, gave the counts of the built-A plan: §7 of the author's report.
The fold's replay ran on a fresh scratch worktree of master `1ae6382c`,
`/scratch/code/shibboleth/mr-j3-fold-replay`, with this PR's design files
(the plan-owned edits, the answers' plan-owned edits and this plan)
committed on it; toolchain 1.85.0, clippy 0.1.85, `MR_REQUIRE_TOOLS=1`):""")
rep("""the plan gives them. Step 0: every check as expected, but `0` for the
`J3-PLAN-OPEN … ANSWERED` count (no answer yet; the answers' fold makes
it 9); the base `4012 tests run: 4012 passed, 35 skipped`. Step 1: D
(14), R (85), E (19) applied; the capture `kits.json` 8,716 bytes,
sha256 `02002d3a…0a56`; the count row (Total 3,329 → 3,511; FJ3 182);
build, fmt, clippy, rustdoc 0; the quote check `0 new … 0 stale`; 183
`fn fj3_`; `4194 tests run: 3999 passed, 195 failed, 36 skipped` (the
182 rows and the 13 rewritten tests; no J3 row passes at RED). Then each""",
    """the plan gives them. Step 0: every check as expected (the
`J3-PLAN-OPEN … ANSWERED` count `9`); the base `4012 tests run: 4012
passed, 35 skipped`. Step 1: D (14), R (90), E (19) applied; the capture
`kits.json` 8,716 bytes, sha256 `02002d3a…0a56`; the count row (Total
3,329 → 3,515; FJ3 186); build, fmt, clippy, rustdoc 0; the quote check
`0 new … 0 stale`; 187 `fn fj3_`; `4198 tests run: 3999 passed, 199
failed, 36 skipped` (the 186 rows and the 13 rewritten tests; no J3 row
passes at RED). Then each""")
rep("""The same steps were run earlier from the section files themselves, in
the same order (the trial replay, `/scratch/code/shibboleth/mr-j3-trial2`),
with the same counts at every step; each section's author also ran its
own rows, with mutations, in its own worktree (each step's "Machine
checks"). The §2 check prints `14 True`.""", """Before the answers, the same steps were run from the section files
themselves (the trial replay, `/scratch/code/shibboleth/mr-j3-trial2`)
and from this file (`/scratch/code/shibboleth/mr-j3-replay`), with the
built-A counts at every step; each section's author also ran its own
rows, with mutations, in its own worktree (each step's "Machine
checks"). The answers' code and rows were first measured on the built-A
replay's final tree (b97cf64d) with every answer applied (4200 tests
run: 4200 passed; fmt, clippy, rustdoc 0) and their 14 mutations run
there (`design/plan-fold-j3-parts/open-fold/mut-results.txt`): each
killed by the rows the steps name. The §2 check prints `14 True`.""")
rep("""  a seat), K's guard (it does not check AT52's heir list; rows do), L-Q1
  and H-Q1 (no fixture reaches them), and the two audited readers no
  fixture reaches (Q5).""", """  a seat), K's guard (it does not check AT52's heir list; rows do), Q1
  (no addendum shape can use the hot seat: unobservable), Q8's
  `fewest_with` order of the sets (no CLI fixture has two alternatives of
  two or more seats; the codec row pins `h_letters` only), AT17's list
  counting the `--sibling` cards' letters (no fixture runs out of letters
  with a `--sibling`), and the two audited readers no fixture reaches
  (Q5).""")
rep("""- **The open questions' other options** (§3.2): the plan is built and
  measured for each recommendation only (Q9: for A, the frozen text,
  though B is recommended); another answer needs a plan fold.""", """- **The J3-PLAN-OPEN answers' other options** (§3.2): the plan is built
  and measured for each answer only; another answer needs a plan fold.""")
print("s7: ok")
