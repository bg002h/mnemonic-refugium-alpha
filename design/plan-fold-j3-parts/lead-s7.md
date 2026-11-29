## 7. Gate coverage

**What the plan's own gate ran** (the review r2 fold, re-run in full on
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
`J3-PLAN-OPEN … ANSWERED` count `9`); the base `4012 tests run: 4012 passed, 35 skipped`. Step 1: D (14),
R (92), E (19) applied; the capture `kits.json` 8,716 bytes, sha256
`02002d3a…0a56`; the count row (Total 3,329 → 3,517; FJ3 188); build,
fmt, clippy, rustdoc 0; the quote check `0 new … 0 stale`; 189 `fn fj3_`;
`4200 tests run: 3999 passed, 201 failed, 36 skipped` (the 188 rows and the 13 rewritten tests; no J3 row passes at
RED). Then each GREEN step, each printing `step-ok` with build, fmt,
clippy, rustdoc and doc tests at exit 0:

<REPLAYTABLE>

After P: <AFTERP>

Before the answers, the same steps were run from the section files
themselves (the trial replay, `/scratch/code/shibboleth/mr-j3-trial2`)
and from this file (`/scratch/code/shibboleth/mr-j3-replay`), with the
built-A counts at every step; each section's author also ran its own
rows, with mutations, in its own worktree (each step's "Machine
checks"). The answers' code and rows were first measured on the built-A
replay's final tree (b97cf64d) with every answer applied (4200 tests
run: 4200 passed; fmt, clippy, rustdoc 0) and their 14 mutations run
there (`design/plan-fold-j3-parts/open-fold/mut-results.txt`): each
killed by the rows the steps name. The review r1 fold's code and rows
were measured the same way, on this plan as it stood replayed to step 10
(`/scratch/code/shibboleth/mr-j3-r1-dev`, `4200 tests run: 4200 passed`)
with every r1 fix applied (`4202 tests run: 4202 passed, 34 skipped`;
fmt, clippy, rustdoc 0; `design/plan-fold-j3-parts/r1-fold/dev.diff`),
and its 17 one-line mutations run there against every `fj3_` row
(`r1-fold/mut-results.txt`), each killed by the rows the steps name. Its
first replay found one row that failed at its home step (L I-2's leg 4
in `fj3_at47_chain_flags`, homed S, checked an AT48 line, step H's): the
leg was split by home (D19), and that file's replay was the second. The
review r2 fold's code and rows were measured on the r1 fold's replay
head `2dc2f49c` (`/scratch/code/shibboleth/mr-j3-r2-dev`) with every r2
fix applied (`4202 tests run: 4202 passed, 34 skipped`; fmt, clippy,
rustdoc 0; `design/plan-fold-j3-parts/r2-fold/dev.diff`), and its
mutations run there against every `fj3_` row (`r2-fold/mut-results.txt`),
each killed by the rows the steps name (D20); this file's replay is that
fold's. The §2 check prints `14 True`.

**What the gate does not cover** (reviewer budget belongs here):

- **Whether each row checks its rule** beyond the mutations the
  sections ran: §4.3's Kills column names the one-line mutation each
  row kills; a mutation the authors did not run is said so in its step.
  Known gaps: O's M-O37 and M-O41 (a letter read from the positional
  card instead of the line's card; no fixture tells them apart), S's M8
  (H-R's line and clause: no fixture has a hot seat on a card without
  the path convention), M's `checks.lines` map (no passing verdict names
  a seat), K's guard (it does not check AT52's heir list; rows do), Q1
  (no addendum shape can use the hot seat: unobservable), Q8's
  `fewest_with` order of the sets (no CLI fixture has two alternatives of
  two or more seats; the codec row pins `h_letters` only), AT17's list
  counting the `--sibling` cards' letters (no fixture runs out of letters
  with a `--sibling`), and the two audited readers no fixture reaches
  (Q5). From the review r1 fold: `fj3_flag_sibling_values`' md1 leg
  pins the verb's clap refusal of an md1 value, not that `create`
  takes that md1 card as `--sibling`; `fj3_at50_hot_seat_below_parent`
  has one fixture (HB: the hot seat @0 below its parent's one seat);
  the r1 reports' Minors (row gaps among them) are filed
  `deferred-minor`, not folded. From the review r2 fold: AT48's <path>
  is G2's walk, pinned by one thresh leg (a `thresh` with a lock child);
  a `thresh` of sub-policies and a `tr()` key path in AT48 are not
  reached by a row; the r2 reports' Minors are filed `deferred-minor`.
- **The prose of each step** ("What to build", "Decisions", "Machine
  checks"): it explains the blocks, which the gate applied; where prose
  and block differ, the block is what ran.
- **The J3-PLAN-OPEN answers' other options** (§3.2): the plan is built
  and measured for each answer only; another answer needs a plan fold.
- **CI's macOS job** and anything CI runs that this machine cannot.
- **A base later than `1ae6382c`**: every FIND block was applied against
  it plus the earlier steps; step 0 re-resolves the main citations, and
  a block that no longer applies is a stop.
- **The toolkit at a later `origin/master`** than the commit step 12
  names, and the toolkit PR's merge.
- **Step 13** (the PRs) was not run.
