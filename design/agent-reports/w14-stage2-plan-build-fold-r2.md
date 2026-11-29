# PR130 fold r2 (transcription fold), report

Commit: c4a9a89a (on build/w14-stage2-plan-analysis, not pushed). Fold author: Haiku 5.5 high (transcription trial).
Method: fix texts were extracted from the report files by script (byte-exact), applied in brief order, each insert anchored and asserted unique. rustfmt ran on the two test files only.

## Applied (crates/mr-codec/tests/w14s2_plan.rs; line numbers after the fold)

| Fix | Source | Test function | Lines |
|---|---|---|---|
| I-1 (replaces F-1) | escalate "FIX-TEXT CHANGE I-1" | w14s2_plan_root_hot | 1783 |
| I-2 (replaces F-2) | escalate "FIX-TEXT CHANGE I-2" | w14s2_plan_invalid | 1080 |
| I-3 (replaces F-3) | escalate "FIX-TEXT CHANGE I-3" | w14s2_plan_root_hot | 1806 |
| F-5 | r2-s1 Fix texts | w14s2_plan_partial | 775 |
| F-6a | r2-s1 Fix texts | w14s2_plan_partial | 783 |
| F-6b | r2-s1 Fix texts (after the unavailable(paths) line) | w14s2_plan_no_epoch | 2340 |
| F-6c | r2-s1 Fix texts (Unavailable arm replaced) | w14s2_plan_collaborators | 2704 |
| F-8 | r2-s1 Fix texts | w14s2_plan_policy | 3312 |
| F-10 | r2-s1 Fix texts | w14s2_plan_catalogue | 231 |
| r2-s2 I-1 (after the first fixture block) | r2-s2 "Fix:" | w14s2_plan_limits | 2402 |
| r2-s2 I-2 (with `use mr_codec::api::typed::Who;`) | r2-s2 "Fix:" | w14s2_plan_limits | 2445-2446 |

Not applied, per brief: r2-s1 F-4, F-7, F-9, F-11, F-12; r2-s2 M-1, N-1.

## STOP

- **r2-s2 I-3 and I-4 (jf13_min_signers_within_past_cap, crates/mr-codec/tests/jf_items.rs).** The fix texts pass the targeted run, but appending to the function fails the gate's inventory step: `FAIL: preserved test body changed: jf13_min_signers_within_past_cap` (preserved-owner SHA-256 check, baseline 5b9a17bb). Left out; jf_items.rs reverted to head. Diff kept outside the repo at `/scratch/cache/pr130-fold-r2/jf13-r2-s2-i3-i4.patch`. Decision needed: a new test function for these, or a gate-policy change. The brief gives no rule for this conflict.

## Checks (final tree)

- `cargo nextest run --locked -E 'test(/w14s2_plan/) | test(/jf13_min_signers_within_past_cap$/)'`: `Summary [   0.753s] 23 tests run: 23 passed, 4510 skipped` (exit 0; run before and after rustfmt).
- `cargo fmt --check`: exit 0 (after rustfmt on the two test files). `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
- `scripts/gate-w14s2-plan.sh implementation design/agent-reports/w14-stage2-plan-implementation-evidence/receipt.json` (GATE_LOG_DIR=/scratch/cache/pr130-fold-r2-gate/run2): toolchain, inventory, inventory-selftests, evidence-selftests, spec-bindings, trace-legs, discovery, preserved-compiled, selected-discovery, compiled, runtime, outcomes, signature all exit 0. `evidence` exit 1 with `runtime inputs changed since evidence` (expected; receipt not touched).
- `cargo nextest run --locked --workspace`: `Summary [  95.627s] 4499 tests run: 4499 passed, 34 skipped`, exit 0.
- `git diff --stat`: w14s2_plan.rs 249 +-, FOLLOWUPS.md 13 +. `git diff --check`: exit 0.
- FOLLOWUPS block appended byte for byte (12 lines, one blank line before).

## Notes

- The commit title is the brief's title with "r2-s2 I-3..I-4 STOPPED" in place of closure. The brief's title would claim closure that did not happen.
- Check outputs and logs are under `/scratch/cache/pr130-fold-r2/`, outside the repo.
- The gate run needs a fresh GATE_LOG_DIR, since the script refuses an existing directory.

STOPs: r2-s2 I-3 and I-4 (see above).
