# PR130 integration of master (PR131): report (Sonnet xhigh)

Outcome: STOPPED at step 4. Steps 1 to 3 are done and committed locally; nothing is pushed. The receipt
cannot be re-archived the way the brief assumes, because the mutation evidence is bound to a runtime that the
PR's own folds (not only the merge) already changed. Worktree
`/scratch/code/shibboleth/mr-w14s2-plan-analysis-build`, branch `build/w14-stage2-plan-analysis`.

STOPs: 1 (below).

## Step 1: merge (done), commit afab8d65

- Start head `18ef8a5784d91fdee4dca8e87e6a0a4118253c5a` (matches the brief); `git fetch origin`;
  origin/master `c51d1898`, remote branch head `f1338672` (unchanged).
- `git merge --no-ff origin/master`: auto-merged `design/TRACE_mr_v0_1.md`; ONE conflict,
  `design/FOLLOWUPS.md` (both sides appended blocks at end of file). No other conflict.
- Resolution: base text, then master's added text (7 blocks, `w14-s2-epochless-destination-pointer` through
  `w14-stage2-fixed-shape-fix-wd-deferred-minors`, 95 lines after the shared blank), one separating blank, then this
  branch's block `w14-stage2-plan-build-review-deferred-minors` (12 lines). Checked: result is 6523 lines; against
  HEAD it is 96 pure additions, 0 deletions; against origin/master it is 19 additions, 0 deletions (this branch's 6-line
  hunk at line 6390 plus the 13-line tail); the last 13 lines equal this branch's tail byte for byte; no conflict markers.
- Committed as `Merge origin/master (PR131) into build/w14-stage2-plan-analysis`.

## Step 2: gate run 1 (done), `GATE_LOG_DIR=/scratch/cache/pr130-integrate-gate/run1`

- Command: `bash scripts/gate-w14s2-plan.sh implementation design/agent-reports/w14-stage2-plan-implementation-evidence/receipt.json`.
- Result: `PASS: toolchain`; `FAIL: inventory (exit 1)`: `preserved test body changed: w14s2_fixed_gift_destination_runs`.
  The script runs under `set -e` and stops at the first failing step, so `evidence` was not reached in this run.
  Output: `/scratch/cache/pr130-integrate-gate/run1.out`; logs `.../run1/`.
- The inventory raises on the first mismatch, so I listed all mismatches with the inventory's own `RUNS.rust_fns`
  and body-hash code (read-only helper `/scratch/cache/pr130-integrate-gate/tools/repin_check.py`): 4 of 127.

## Step 3: re-pin (done), commit a468a2509284422b688f870991cff00ed5b67965

`inventory.py` has no update path (it only checks), so I replaced the four `body_sha256` values in
`design/w14s2-plan-existing-tests.json` by text substitution (4 insertions, 4 deletions, nothing else).
Test in `crates/mr-cli/tests/w14s2_fixed_advice.rs`; old pin = body hash at PR base `11b851a6` AND at PR head
`18ef8a57`; new pin = body hash at origin/master = body hash on this head; body on this head is byte-identical to
its body at origin/master (string equality of the extracted `raw` bodies; helper `tools/bodyat.py`).

| test | old pin (sha256) | new pin (sha256) |
| --- | --- | --- |
| w14s2_fixed_gift_destination_runs | 65015899dd5b1cd303698372fde57fdd5360029030425a3aeddf3a7e9ffee9ed | f9553f27e15657af65f1732e8d6ec71b22d1dbeaea0717acc753b5fe447ef85e |
| w14s2_fixed_owner_destination_runs | 4153edb62c5880d03a39b4027805e654a37b4decb5d4e3a63f525e539dd725a2 | 16cedfd37ceb43c26d748c0d81500c1450b0028630964e6c33609f7209b585c0 |
| w14s2_fixed_unknown_destination_runs | 267a3cc963a4ce7befef09bc0fb81320f4991e3f33e3ab84cfb91ab9041c7520 | 1b315a2a5fcd63da11ded933d1ac82e60109eb42854ce9add1f87b479474d43a |
| w14s2_fixed_address_refusal | 65e5fdb56a3620152f60a80537de7d88d47cf581205a0c403a8275d134b3490d | 19df8074a7d9baf85962e07e367fe83fd5971468b64975e3eefd06e1f6d8e83d |

The set equals the controller's four and the inventory's own mismatch set (127 rows, 4 mismatched; after the
re-pin 0 mismatched). `python3 -I scripts/w14s2-plan/inventory.py` now prints
`{"paragraphs": 105, "plan_legs": 7, "preserved_tests": 127, "schema": 44, "tests": 23}`. No test body changed.
Committed as `test: re-pin PR130 preserved tests changed on master by PR131`.

## Step 4: re-archive: STOP

`python3 -I design/agent-reports/w14-stage2-plan-implementation-evidence/assemble.py` failed in its audit, before
writing `receipt.json`: `ValueError: mutation base differs from candidate runtime`. `git status` is clean after it
(the repacked `.gz` files were byte-identical, nothing written).

Cause (checked with `scripts/w14s2-plan/evidence.py`'s own `runtime_files`):
- `audit()` requires, for every mutation record, `runtime_files(base_commit) == runtime_files(working tree)`
  (`crates`, `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`). All eight records have `base_commit`
  `51ed0859caf71f97439dfd6877384064f0716ca1`.
- Runtime files differing between `51ed0859` and this head (15): the 11 master changed (`handout.rs`,
  `advice_runs/mod.rs`, `fj1_guard.rs`, `fj3_member.rs`, `fj3_pages.rs`, `jf3_items.rs` x2 (cli and codec), `jf4_items.rs`,
  `pr34_journeys_r4.rs`, the `member_oh_for_spend_slot1` snapshot, `w14s2_fixed_advice.rs`) plus 4 changed by this PR's own
  folds after the receipt: `plan_analysis/paths.rs`, `plan_analysis/tests.rs`, `tests/jf_items.rs`, `tests/w14s2_plan.rs`.
- The receipt was therefore already stale before the merge: at remote head `f1338672` the receipt's top-level
  `runtime_files` equals the runtime and all mutation bases match; at local head `18ef8a57` neither holds (same four
  files). The brief's premise that only the top-level `runtime_files` map would change is wrong: the mutation records
  (control run, mutant run, discovery, patch, decisive assertion) are bound to a candidate runtime and cannot be
  carried to a new one by re-packing.
- Making the audit pass needs fresh mutation evidence on the integrated runtime: `design/agent-reports/w14-stage2-plan-mutations/runner.py`
  (8 mutants in `evidence.MUTANTS`, each a compiled control run and a compiled mutant run in an isolated worktree on
  Rust 1.85), then new `base_commit` values and a rewritten `mutations` section, touching the mutation folders and
  `mutations/**` archives, not only `receipt.json`. Pointing `base_commit` at the new head without re-running would
  record runs that did not happen, so I did not.

The brief decides none of this ("Anything else is a STOP"), so I stopped. The tree is as left after step 3.

## Steps 5 to 7: not run

Step 5's first item (gate script with every step PASS, `evidence` included) cannot pass without a valid receipt.
I did not run the other step 5 checks, did not commit a receipt, did not push, and did not start CI.

## State left behind

- Local head `a468a250` (merge `afab8d65` + re-pin); remote branch still `f1338672`; working tree clean; no untracked files
  other than this report.
- Scratch: `/scratch/cache/pr130-integrate-gate/` (run1 logs, `run1.out`, two read-only helper scripts in `tools/`);
  `/scratch/cache/FOLLOWUPS.{conflicted,resolved}.*` (pre- and post-resolution copies).
- Decision needed from the coordinator: whether to regenerate the eight mutants on the integrated runtime (and who
  authors that), or another route for the evidence.

STOPs:
1. Step 4: the evidence audit cannot pass without re-running the mutation evidence on the integrated runtime (see above).
