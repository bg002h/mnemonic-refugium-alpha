# Fold: W-14 s3 whole-diff s1 I-1

- RED commit: test w14s3_create_seat_keyed_by_other_roots_child_refused (w14s3_cli.rs). Failed on old code: left Some(0), right Some(1) (run minted). Expected text built from mr_codec::error::t20c (seat 0, letter B, root 1, matched seat 1 D, no fact line).
- GREEN commit 16b621ed: rootrun.rs:560 `&& named_by(r)`; `named_by` was in scope. No printed text or flag changed, so no toolkit manual change.
- Gates: fmt clean; clippy --all-targets -D warnings clean; nextest --workspace --locked -j 8: 4548 passed, 34 skipped; plan-w14s3-gate.sh green G8: PASS.
- FOLLOWUPS commit 9a0035f4: `w14s3-wd-minors` (s1 M-1..M-4, s2 M1, M2).
- Mutation gate: STARTED on head 9a0035f4 (103 mutants, ~9 min each at 6 jobs, hours to finish; not done when this report was written). Out: /scratch/cache/mutation-gate/w14s3-wd-fold, log /scratch/cache/build-w14s3-logs/mut.txt; summary line not yet available.
0C/0I/0M
