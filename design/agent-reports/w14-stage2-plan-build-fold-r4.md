# PR130 fold r4 (transcription fold, Haiku high): report

Commit: 9fc5b50b (on build/w14-stage2-plan-analysis, parent 26b72462). Two files only; not pushed.

## Fix applied

- Source: design/agent-reports/whole-diff-w14-stage2-plan-r3-scoped.md, I-1 Rust block (report lines 37-66), appended
  byte-for-byte (then `cargo fmt`, which changed nothing in the block) to fn `w14s2_plan_invalid`
  in crates/mr-codec/tests/w14s2_plan.rs, lines 1095-1124, after the F-2 loop (1080-1094) and before the function's
  closing brace (now line 1125). No test function added.
- design/FOLLOWUPS.md: block `w14-stage2-plan-build-r3-deferred-nits` (N-1, N-2) appended after one blank line,
  byte-for-byte from the brief's BEGIN/END block.

## G5 / G6 (graph.rs line 130, each reverted; `git diff --quiet -- crates/mr-codec/src crates/mr-cli/src` exit 0)

- G5 (+ `PlanSeedOrigin::Independent`): w14s2_plan_invalid FAILS (exit 100), panic at w14s2_plan.rs:147 (invalid_at).
- G6 (+ `PlanSeedOrigin::HotChild { .. }`): w14s2_plan_invalid FAILS (exit 100), panic at w14s2_plan.rs:147 (invalid_at).

## Check outputs

1. Fix test, `-E 'test(/(^|::)w14s2_plan_invalid$/)'`: 1 run, 1 passed, 1245 skipped.
   `-E 'test(/w14s2_plan/)'`: Summary `22 tests run: 22 passed, 4512 skipped`.
2. `cargo fmt --check`: exit 0. `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
   `python3 scripts/w14s2-plan/test_inventory.py`: Ran 20 tests, OK.
3. `scripts/gate-w14s2-plan.sh implementation .../receipt.json` (GATE_LOG_DIR=/scratch/cache/pr130-fold-r4-gate/):
   PASS toolchain, inventory, inventory-selftests, evidence-selftests, spec-bindings, trace-legs, preserved-compiled,
   compiled, outcomes, signature. FAIL evidence: `FAIL: runtime inputs changed since evidence` (expected; the 8
   mutants are regenerated after this fold). Receipt untouched. Gate exit 1.
   Whole workspace `cargo nextest run --locked` (captured to /scratch/cache/pr130-fold-r4-gate/nextest.txt):
   Summary `4500 tests run: 4500 passed, 34 skipped`, exit 0, 0 FAIL lines.
4. `git diff --stat`: 2 files (crates/mr-codec/tests/w14s2_plan.rs +30, design/FOLLOWUPS.md +10). `git diff --check`: clean.

## Procedural note (not a STOP)

My first gate run refused with "log destination already exists": I had created
/scratch/cache/pr130-fold-r4-gate/ myself with mkdir and parked my scratch logs there. The gate script requires
GATE_LOG_DIR to be absent. I moved my scratch files to /scratch/cache/pr130-fold-r4-scratch/, removed the empty
directory, and reran the gate once. The gate's results above come from that single run. The gate's files now sit in
/scratch/cache/pr130-fold-r4-gate/.

## STOPs

STOPs: none.
