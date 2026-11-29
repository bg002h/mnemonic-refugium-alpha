**⚠ 1 Important (found at the STOP, answered by the architect: mr-7 owes a toolkit manual delta for (a) as well as (b)); STOP Q-1 ruled; the FIX document, its gate and the rows are written and measured.**

# Author report: FIX document for mr-7 (`lost-or-stolen` bounded on large cards)

Brief: coordinator `briefs/xr-fix-mr-7-author.md`. Base: `git rev-parse origin/master` after a
fetch printed `90607ec5f4a9bb2bf04669d305312ddddeadef47` (the brief's base). `git diff --stat
e5f1e816 90607ec5 -- crates` is empty, so the grade report's code line numbers hold.
Worktree `/scratch/cache/wt-mr-fix-lost-bound`, branch `fix/xr-lost-bound`.

**Status: STOPPED before writing `design/FIX_xr_lost_bound.md` and its gate script.** One
product point the decision does not settle blocks part (b), and part (b) is half of the one
document the brief asks for. No FIX document, no gate script and no production code are on the
branch; this report is the only file.

## What was checked

- (a)'s diff `/scratch/cache/xr-s13/plants/I-1-fix-lost-smallest-within.diff` applies clean at
  90607ec5 (`git apply --check`: no output, exit 0). Part (a) is fully decided (grade §4 L109,
  spec sentence in s13 report "Fix (exact text)"); nothing blocks it.
- `fix/xr-codec-refusals` (f10a2073) is still a FIX document only (5 files, no `lost.rs`
  change yet), so the "merge master first" note stands as the brief says.
- Code read: `crates/mr-codec/src/lost.rs` L1211-1288 (`subsets`, `smallest_within`,
  `fewest_with`), L1001-1069 (`Shortfall`, `shortfall`), L1490-1539 (`shortfall_at`);
  `crates/mr-codec/src/lost_text.rs` L8-29 (`h_letters`); `crates/mr-cli/src/lost_or_stolen/sweep.rs`
  L140-200 (`at48_line`). Spec AT48 at `design/SPEC_refugium_mr1.md` L24639-24678.

## STOP Q-1 (blocks (b)): what `<k>` prints when the alternatives were cut at `MAX_KEY_SETS`

The decision (Q2 = yes) prints "the first 8 in today's order and then \" or one of <k> other
sets of <d> seats\"". `<k>` is the number of fewest-size sets past the 8 shown. The same job
also says (b) "collects at most `MAX_KEY_SETS`" (4,096). On any path whose fewest-size sets
number more than 4,096 (the case the job exists for: 16-of-32 has C(32,16) = 601,080,390),
the build knows only that there are more than 4,096; the true `<k>` is not known. The
decision does not say what prints then.

Why the build cannot just count them:
- On `Quorum::Over` paths (no k-of form, `paths.rs` L1138-1139) there is no closed form; the
  count needs a tree test per subset.
- Rate, from the logged growth curve (`/scratch/cache/xr-s13/red_growth3.log`): old
  `openings` at n=24 tests the subsets of 23 candidates up to size 12 (about 5.6 million) in
  3.05 s, about 0.54 µs per test. 601,080,390 tests at that rate is about 325 s (derived from
  the log, not measured separately), past the row's 60 s bound, and a 32-key test costs more
  than a 23-key one.

Readings the builder would have to choose between (none is mine to pick):
1. "or one of more than <k> other sets of <d> seats" when the cap was reached, `<k>` =
   4,096 − 8 = 4,088 (a "more than" wording the decision does not have); the exact form
   otherwise.
2. A different wording with no number when the cap was reached (e.g. "or one of many other
   sets of <d> seats").
3. Print `<k>` as collected − 8 even when cut (a false count; I would advise against).
4. Count exactly with a new counting algorithm over the tree (not bounded in general; not in
   the brief).

The rest of (b) is decided or code-level, and I would write it as follows once Q-1 is
answered (recorded so the rerun does not redo it):
- `fewest_with` walks the d-combinations lazily (the `next_combination` of (a)), d from the
  `min_signers_within` of `u ∪ cand` minus |u| up, and collects at most `MAX_KEY_SETS` + 1 so
  the printer can tell "cut" from "exactly 4,096" without a new field on the public
  `Shortfall` (its doc "Every alternative of that size" changes to say the cap). Order is
  today's (lexicographic by seats, which is `subsets`' and `BTreeSet<BTreeSet>`'s order).
- The 8-cut applies whenever more than 8 sets would print, `Quorum::Sets` paths included (the
  decision's "would list more than 8"; one reading). Existing rows with 9+ alternatives, if
  any, change; the whole-suite run under the fix finds them.
- The joined line, from AT48's grammar (sets joined by " or ", seats by §5d's list join): for a
  9-set card "A and B or A and C or … (8 sets) or one of 1 other set of 2 seats"; for many,
  "… or one of 37 other sets of 2 seats". AT48's form leaves one reading for where " or "
  falls (the cut clause is the ninth " or "-joined item). One wording point I would settle the
  same way as "set": `<d>` = 1 gives "of 1 seat" (singular). If the coordinator wants that
  routed too, it is Q-1b.

## Finding for the coordinator: the toolkit manual does owe a delta

Toolkit origin/master 3982c148 `docs/manual/src/40-cli-reference/45-mr.md` L5626-5628 (*The
triage*): "\<letters\> are the letters of the smallest minimal signing set within the seats
that line counts (ties: the lowest seat numbers), joined as a list". It quotes AT38's
tie-break, which (a) extends, so (a) owes a manual edit of that parenthesis; and it defines
`<letters>` for every line, AT48's included, so (b)'s cut clause needs a sentence there too.
The AT48 "With <letters> as well …" line itself is quoted at L6065 with `<letters>` as a
placeholder. The grade's "only if Q2's line is quoted" understates this: mr-7 owes a toolkit
PR in lockstep for (a) alone. Graded by me as Important for the plan (a missed lockstep
manual delta), not a code defect.


## Incident: this report's commit reached origin/master

`git worktree add -b fix/xr-lost-bound … origin/master` set the branch's upstream to
origin/master, and with `push.default=upstream` the push `git push -u origin fix/xr-lost-bound`
fast-forwarded origin/master from 90607ec5 to 0e092783 (this report's first commit, a
doc-only file under `design/agent-reports/`). I did not force-push or revert: either is another
push to master, which needs the coordinator's word. The branch was then pushed by explicit
refspec (`HEAD:refs/heads/fix/xr-lost-bound`) and its upstream reset. Papercut logged.

## After the ruling (architect `agent-reports/architect-xr-lost-bound-q1.md`)

The coordinator routed STOP Q-1 to the architect; its rulings 1-3 are taken verbatim: 9 sets or
fewer in full; 10 to 4,095 the first 8 then " or one of <k> other sets of <d> seats" (`fmt_int`);
4,096 found, "at least 4,088"; one seat per set " or one of <k> other seats"; the manual's two
hunks (L5626-5627 for (a), L6045-6047 for (b)). Its condition holds: the design caps sets found
(4,096), not tests made, so no second STOP. The report's +1 sentinel (above) is dropped, as the
ruling says.

Written on `fix/xr-lost-bound`:
- `design/FIX_xr_lost_bound.md`: items A (fix (a), the s13 diff as written) and B (fix (b),
  built here), eight `git apply` blocks, the RED table (9 rows), the coverage map, the
  whole-suite run, TRACE (9 rows, Phase `XRLB`, one existing quote shortened), the manual
  delta, the FOLLOWUPS note and what is not in it.
- `scripts/xr-lost-bound-fix-gate.sh`: stages `apply red aonly green` (and `built`), every row
  under `ulimit -v 6000000`, self-test `XR_GATE_BREAK=1`; its header says what it does not
  cover.

Design of (b), code-level (mine): `paths::signs` gains a `free` set (a key of `free` counts 0;
a `multi`'s k less its free keys), and `Evaluator::min_extra_signers_within` (pub(crate)) gives
the exact d with <U>'s seats free, so the lazy walk starts at the fewest size even when <U> is
not empty (plant P2 shows `min_signers_within` alone gives the wrong size). `subsets` is removed.
`h_letters` prints the tail; "at least" iff `alternatives.len() == MAX_KEY_SETS`.

Measured (logs under `/scratch/cache/mr7-logs/`; the FIX pastes the lines):
- Whole suite under the fix (scratch tree, `-j 6`): `Summary [ 477.248s] 4567 tests run: 4567
  passed, 34 skipped` (base 4,558 plus the 9 rows; no test changes). That run had row 3's first
  form (see below). clippy `-D warnings`, `cargo fmt --all --check`, rustdoc `-D warnings`
  with private items, `cargo test --doc` (3 passed): clean on the scratch tree.
- Gate run 1 found row 3 (`fj3_lost_bound_tie_past_cap`, first form on `multi_a(8, …)`)
  PASSing on the base in 40 s (the base's exhaustive answer is the same set): too close to
  the 60 s bound to be a RED. Moved to `multi_a(10, …)` (11-seat sets); the FIX says why.
- Plants P1 (greedy drops from the lowest) and P2 (d counted with <U>) each fail exactly one
  row (3 and 8), measured in the scratch copy.
- Applies after `fix/xr-codec-refusals` (its document at 270de712): its twelve blocks then
  these eight apply with no conflict in a `git archive 90607ec5` copy.

Points for the coordinator:
- **Push incident (above):** origin/master stays at 0e092783 as you directed; every later push
  used `git push origin HEAD:refs/heads/fix/xr-lost-bound`.
- **Catalog row owed (coordinator repo):** `scripts/xr-lost-bound-fix-gate.sh` is a new mr
  script. `scripts/catalog/mnemonic-refugium.tsv` lives in the coordinator repo, so it cannot go
  in this branch's commit; the sibling FIX gates (`xr-codec-refusals-fix-gate.sh`,
  `xr-current-chain-fix-gate.sh`) have no row either. Ready row (tab-separated):
  `mnemonic-refugium	xr-lost-bound-fix-gate.sh	scripts/xr-lost-bound-fix-gate.sh	Gate for design/FIX_xr_lost_bound.md: extracts its blocks and RED table, checks they apply, runs every row under a 6 GB cap on the base (RED), with item A only, and with every block (GREEN).	bash scripts/xr-lost-bound-fix-gate.sh [apply|red|aonly|green|built ...]`
- The test count of (b)'s walk is not capped (by the ruling); FIX section 10 says where that
  could still be slow. No card in the suite reaches it.
- Phase label `XRLB` and the row names are mine (the brief and the grade leave them to the
  author; the grade's `xr_s13_*` names are renamed to the suite's convention as the common
  brief says).
- Gate on `09c42efe`: `GATE: PASS (apply red aonly green)`; row 3 is RED on the base on its
  final form (`FAIL [60.759s]`). Self-test `XR_GATE_BREAK=1 … red green`: row 5 fails in both
  stages, `GATE: FAIL`, exit 1. Both pasted in FIX section 4.

Critical 0 · Important 1 (the manual delta, found at the STOP; ruled and written into FIX section 8) · STOP 1 (Q-1, ruled) · Minor 0 · Nit 0
