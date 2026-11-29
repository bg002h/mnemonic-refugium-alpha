- Whether a row checks its rule beyond §4.5's measured mutations. Known
  limits: `kits.rs:3707`'s open-holder guard has no killing mutation (D15);
  the two r3 I-2 tests pass at RED by design (D16; S2.M6 kills both);
  `fj1_kit_at53_runs` is re-quoted only and passes at RED (S3.M7 kills
  it); the (P) rows' runs are judged by their tests, not by
  `trace-runs-check.py` (§4.4).
- `kits.json`'s 28 new hashes are the author's measurement: the check that
  only AT53 changed (each output with its AT53 lines put back hashes to the
  recorded base, 28 of 28) ran on the author's build
  (`design/plan-b2-parts/s3_kits_rehash.rs`), not in the replay or in CI.
- The D and C blocks' two corrected doc lines were not replayed (the one
  replay ran before the fix); the corrected series' build, fmt, clippy,
  rustdoc and suite ran on the build branch (its close commit).
- The steps' prose: the blocks and commands are what ran.
- A variable read that the replay never ran: one on a branch a block did
  not take, or in step 9 (not run; read by eye: each block sets every
  variable it reads).
- CI's macOS and Windows test jobs, and the `decide` job's Decide step
  itself (the five checks after it run in 7.2).
- A base other than the plan's head, the toolkit after `c6563779`, and
  pinned CLIs other than those at `/scratch/cache/w14s1-sec-t-clis`.
- Step 9 (the PRs, the status file) and the coordinator's landing.
- The cli half of `scripts/api-stub-check.sh` (a pre-existing failure,
  measured the same at the base: 46 E0034, 15 E0592; FOLLOWUPS
  `api-stub-check-cli-stub-duplicates`).
- Printed text the toolkit's lint does not compare
  (`verify-examples-skips-mr`): checked by the toolkit author's own scripts
  (every page equal to `mr procedure`; 13 of 13 new quote segments found in
  `mr`'s source), not by a CI job.
