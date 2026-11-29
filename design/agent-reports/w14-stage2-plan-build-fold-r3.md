# PR130 fold r3 report (Sonnet 5.5 xhigh)

Commit `da7a0f77` on `build/w14-stage2-plan-analysis` (parent `9d4cfcae`), not pushed. Edited: the spec,
`crates/mr-codec/tests/w14s2_plan.rs`, `crates/mr-codec/tests/jf_items.rs`. Production diff empty.

**Outcome: Part A and Part B are done and both mutants are killed, but the PR130 gate is RED on this commit
(STOP 1 below): the new §5 paragraph is pinned by a coverage matrix and a self-test count that the brief did not
let me edit.**

## Part A (transcription)

- Spec: the architect's "Spec text" paragraph (`architect-w14s2-plan-g1-g2.md`, Q3, lines 90-98 of that file),
  copied by `sed` from the report, inserted after the "derived keys ... public structural check." line and its
  blank line. Now `design/SPEC_w14_stage2_plan_analysis.md` lines 267-275, blank line 276, "Count all uniquely
  declared group IDs" at 277. It is 9 lines, 10 inserted with the trailing blank.
- `w14s2_plan.rs`: fold r2's three replacement blocks replaced by r2-s1 F-1, F-2, F-3, text copied from
  `whole-diff-w14-stage2-plan-r2-s1.md` "Fix texts" through a script, then re-wrapped by `cargo fmt` only
  (the reviewer text is single-line style; rustfmt splits `invalid_at(...)` over lines, no token changed):
  - F-2 in `w14s2_plan_invalid`: comment at line 1080 (the `for target in [PlanId(999), group(0)]` loop).
  - F-1 in `w14s2_plan_root_hot`: comment at line 1776.
  - F-3 in `w14s2_plan_root_hot`: comment at line 1795.
  The `root_issue` and `hot_issue` closures and the "r2-esc" comments are gone (grep: no matches).

## Part B (judgement): r2-s2 I-3 and I-4

Placement: option (b), a new `#[test]` `jf13_min_signers_within_path_restriction_and_andor` in
`crates/mr-codec/tests/jf_items.rs` (lines 323-353, directly after `jf13_min_signers_within_past_cap`, whose body
is unchanged). It holds the same two checks, inputs and expected values as the r2-s2 report and fold r2's patch,
nothing else (plus two comment lines naming I-3 and I-4).

Why not (a): the checks call `Evaluator::min_signers_within(0, &path, &keys)` on a `Path` from
`path_of(&e, leaves, lockless)` and assert `Option<usize>` values (`None`, `Some(2)`, `Some(1)`). The public plan
API (`analyze_create_plan`) has no entry for an evaluator, a path or a key set, and returns plan facts, so the
same inputs and expected values cannot be written through it. `signs` is only reachable there through a
`Quorum::Over` request, which would be a different check.

Why (b) is accepted: `scripts/w14s2-plan/inventory.py` hashes only the 127 preserved bodies by name; a new,
differently named function in the same file changes none of them. Proven: with the new test present,
`inventory` and everything after it passed in the scratch run (below). The test is not a W14S2PLAN name, so the
23-test inventory is unchanged.

## Mutant-kill evidence

The diffs in `mutants.out/diff/` are cargo-mutants style (`+++` line is a description), so `git apply` fails
with `error: replace >= with < in signs: No such file or directory`. I used `patch -p0` and `patch -R -p0`,
as r2-s2 did. Control on the head: the new test passes (`1 test run: 1 passed`).

| mutant | applied | result of the new test | revert |
|---|---|---|---|
| `paths.rs` line 1324 col 19 (`>=` to `<`, I-3) | `patch -p0` | FAIL at `jf_items.rs:330:5`: `left: Some(2)`, `right: None` (the first I-3 assertion, `left` path with keys 3,4) | `patch -R -p0`; `git diff -- crates/mr-codec/src` is 0 lines; no `.orig`/`.rej` |
| `paths.rs` line 1385 col 13 (delete `Tag::AndOr` arm, I-4) | `patch -p0` | FAIL at `jf_items.rs:346:5`: `left: None`, `right: Some(2)` (the first I-4 assertion, `xy` path with keys 0,1) | same |

Logs: `/scratch/cache/pr130-fold-r3/kill-1324.log`, `kill-1385.log`. I did not re-run the F-1..F-3 mutants
(116:69, 126:25, 126:42, 127:25, 190:25, 191:25); the brief asked for the two above only.

## Check outputs

1. `cargo nextest run --locked -E 'test(/w14s2_plan/) | test(/jf13_min_signers_within_past_cap$/) |
   test(/jf13_min_signers_within_path_restriction_and_andor$/)'`: `Summary [0.727s] 24 tests run: 24 passed,
   4510 skipped` (22 matching W14S2PLAN tests + the preserved jf13 test + the new one; `plan_analysis_cli_parity`
   is in the CLI binary and not matched by this filter).
2. `cargo fmt --check` exit 0. `cargo clippy --locked --all-targets -- -D warnings` exit 0.
   `python3 scripts/trace-quote-check.py`: `187 rows with a quote the spec does not hold (189 pieces: 0 new,
   189 allowlisted); 0 stale allowlist entries; 0 unparsed`.
   `bash scripts/gate-w14s2-plan-spec.sh`: passes `check.py --self-test`, `trace-quote-check.py`,
   `trace-runs-check.py` and `ci/code-docs-check.sh`, then exits 1 at the next line,
   `git diff --quiet 5b9a17bb... -- crates Cargo.toml Cargo.lock vendor rust-toolchain.toml .github`. That step
   fails for the whole build branch (21 production/test files differ from the baseline), not because of the spec
   change; `gate-w14s2-plan.sh` says the historical spec gate is replaced on build branches by
   `check.py --self-test`, which passes.
3. `GATE_LOG_DIR=/scratch/cache/pr130-fold-r3-gate/real-run bash scripts/gate-w14s2-plan.sh implementation
   design/agent-reports/w14-stage2-plan-implementation-evidence/receipt.json`, exact output:
   ```
   PASS: toolchain
   FAIL: inventory (exit 1), /scratch/cache/pr130-fold-r3-gate/real-run/inventory.log
   FAIL: coverage missing/stale/duplicated/reordered
   ```
   See STOP 1. Whole workspace `cargo nextest run --locked` (log
   `/scratch/cache/pr130-fold-r3/workspace.log`): `Summary [95.504s] 4500 tests run: 4500 passed, 34 skipped`.
4. `git diff --stat`: only the spec (`+10`), `w14s2_plan.rs` (`+33/-47` net 80 lines changed) and `jf_items.rs`
   (`+31`): `3 files changed, 74 insertions(+), 47 deletions(-)`. `git diff --check` exit 0.

## STOPs

**STOP 1 (gate red): the new §5 paragraph is pinned in two files outside this brief's edit list.**
The architect's ruling and brief both said no TRACE change and no build-impact item; neither mentioned these.
- `design/w14s2-plan-coverage.tsv` lists every spec body paragraph in order (`coverage()` compares
  `(section, quote)` with `paragraphs(spec)`) with sequential ids `C001..C105` and `targets` (owners).
- `scripts/w14s2-plan/test_inventory.py:74` pins `'paragraphs':104`.

Not applied, because the new row's `targets` and the id renumbering are not decided by the brief and the files
are not on the edit list. Proof that this is the only blocker, in a scratch worktree
(`/scratch/cache/pr130-fold-r3/wt`, now removed) holding the commit's three files plus the two changes below:
- New row `C047`, section `5`, quote = the new paragraph (taken from `paragraphs(spec)` so it is exact), targets
  `w14s2_plan_root_hot;w14s2_plan_invalid` (my guess, for the architect to confirm), and the old `C047..C105`
  renumbered `C048..C106`. Patch: `/scratch/cache/pr130-fold-r3/coverage-row.patch`.
- `test_inventory.py:74`: `'paragraphs':104` to `105`. Patch:
  `/scratch/cache/pr130-fold-r3/test-inventory-count.patch`.
- Gate result there (`/scratch/cache/pr130-fold-r3-gate/scratch-run2.out`): toolchain, inventory,
  inventory-selftests, evidence-selftests, spec-bindings, trace-legs, preserved-compiled, compiled, outcomes and
  signature all PASS (discovery, selected-discovery, runtime exit 0); `evidence` FAIL with exactly
  `FAIL: runtime inputs changed since evidence` (expected). `full-linux` and `preserved-outcomes` come after
  `evidence` in the script, so they did not run in either gate run.
- An earlier scratch run (`scratch-run.out`, before the count change) stopped at `inventory-selftests` with
  `AssertionError: ... 'paragraphs': 105 ... != ... 'paragraphs': 104`, which is how the second pin was found.

Decision needed from the coordinator or architect: who adds the coverage row (targets, id renumbering) and the
count change, in the scoped re-review's fold or a one-line follow-up commit. It is a fix to pinned bookkeeping,
not a product rule; the spec text itself is the architect's, unchanged.

## Notes

- A scratch file `/tmp/_x` was written once by mistake (a nine-line copy of the paragraph) and removed at once.
- Scratch worktree removed with `git worktree remove --force` (no hook blocked it).
- `/scratch/cache/pr130-fold-r3/` holds the working files, logs and the two patches;
  `/scratch/cache/pr130-fold-r3-gate/` holds the gate logs.

## r3b (coordinator decision on STOP 1)

Commit `b83315a2` (on top of `da7a0f77`, not pushed): `design/w14s2-plan-coverage.tsv` and
`scripts/w14s2-plan/test_inventory.py` only (`2 files changed, 60 insertions(+), 59 deletions(-)`). Both patches
applied unchanged with `git apply` (`coverage-row.patch`: new row C047, section 5, targets
`w14s2_plan_root_hot;w14s2_plan_invalid`, old C047..C105 renumbered C048..C106; `test-inventory-count.patch`:
`'paragraphs':104` to `105`). Targets confirmed by the coordinator.

Gate, `GATE_LOG_DIR=/scratch/cache/pr130-fold-r3-gate/r3b-run`, output in
`/scratch/cache/pr130-fold-r3-gate/r3b-run.out`:
```
PASS: toolchain
PASS: inventory
PASS: inventory-selftests
PASS: evidence-selftests
PASS: spec-bindings
PASS: trace-legs
PASS: preserved-compiled
PASS: compiled
PASS: outcomes
PASS: signature
FAIL: evidence (exit 1), /scratch/cache/pr130-fold-r3-gate/r3b-run/evidence.log
FAIL: runtime inputs changed since evidence
```
`status.tsv` also shows discovery, selected-discovery and runtime at exit 0. As expected, `evidence` is the only
failure, with exactly `runtime inputs changed since evidence`. `full-linux` and `preserved-outcomes` come after
`evidence` in the script and do not run.

`python3 scripts/trace-quote-check.py`: `187 rows with a quote the spec does not hold (189 pieces: 0 new, 189
allowlisted); 0 stale allowlist entries; 0 unparsed`. `git diff --check` exit 0.

STOP 1 is closed by this commit. STOP 2 (`gate-w14s2-plan-spec.sh` fails branch-wide at the
`git diff --quiet 5b9a17bb -- crates` step) is noted by the coordinator and needs nothing. STOPs in r3b: none.
