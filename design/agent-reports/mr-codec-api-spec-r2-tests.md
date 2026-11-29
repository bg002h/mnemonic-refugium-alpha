r2-tests: 0C/0I/4M/2N

# mr-codec API spec, review r2, slice `tests` (sections 7, 8, 11, 12)

Reviewer: independent adversarial reviewer (Opus, medium), 2026-10-19.
Spec worktree `/scratch/code/shibboleth/mr-spec-codec-api`, head `7e9e9391`,
base `f8f8b786`. Read-only there and in the replay worktrees. Probes ran in a
`git clone --shared` of the replay at P6 `fd21864f`, with
`CARGO_TARGET_DIR=/scratch/code/shibboleth/review-api-r2-tests-target`, on
the pinned 1.85.0 (`cargo 1.85.0` checked). Clone, target and logs were
removed afterwards.

## r1 tests-slice findings: fixed?

- **r1 C-1 (T12 could not fail): fixed.** At `fd21864f`, `api.rs`'s module
  doc holds the `no_run` / `compile_fail` pair as section 8.1 prints it, by
  value (MD-13). `cargo test --doc`: `api (line 10) - compile ... ok`,
  `api (line 19) - compile fail ... ok`, 3 doc tests. The pair bites: if
  `network` is removed the `no_run` test fails, and if it becomes an
  `Option` the `no_run` test fails on the type.
- **r1 I-1 (golden passed vacuously under `CARGO_TARGET_DIR`): fixed.**
  `run.sh` takes the target from `cargo metadata` and takes a minimum.
  Probe with `CARGO_TARGET_DIR` set and a baseline that appends `x` to
  stdout, filter PAR-9: `mr runs: 1; compared: 1; differ: 1`, exit 1. The
  real baseline with filter `api_parity::`: `compared: 9; differ: 0`,
  exit 0. Section 5.8 passes `<P1 compared>`, and section 12 has the
  short-count STOP.

## What was probed (tests slice)

- **Is the P5/P6 re-replay green?** At `fd21864f`:
  `-E 'test(/^api::/) | test(/^api_parity::/)'` ran 21 tests, all passed,
  with 4241 skipped. 21 + 4241 = 4262 = 4228 + 34, which matches section
  5.8's P6 count. Doc tests: 3 passed. `cargo fmt --all --check`, clippy
  `-D warnings` and rustdoc `-D warnings` are all clean.
  `d12baed7..fd21864f` adds only `tests/api_parity.rs` and its `all.rs`
  lines, so P5's source is covered too. Not re-run (token diet): the full
  nextest, the full golden, vendor-freshness and trace at these commits.
- **Do the new tests bite?** I mutated a copy of the replay at
  `fd21864f` and ran the 21 tests:
  - Removing `lower(&mut req.digest)` from `api::verify`: T13 fails.
  - Changing `"mr: "` to `"mr:"` in `Outcome::stderr`: T7 and PAR-6 to
    PAR-9 fail.
  - Removing `report.drop_usage_quiet()` in `api::finish`: nothing fails.
    This mutation is equivalent: the only producer of usage-quiet lines is
    `member.rs` L733 (hand-out), which is not on any API path. Not a
    finding.
  - Removing `lower(&mut req.set_id)`: nothing fails (M-1).
  - Removing `lower(&mut req.kits_updated)`: nothing fails (M-1).
  - Dropping the `\n` from `ScriptedIo::stderr_line`: nothing fails (this
    is r1 tests M-1, still deferred).
- **Does the restore set use only the test wallets, and does it run as
  printed?** The restore set and every PAR argv are bacon and zebra only.
  Through the golden wrapper, the nine PAR runs give the same output from
  the base binary and the P6 binary, and the tests' expectations hold. On
  the base binary, `verify CARD --digest 688C769B7ED82CEE` and
  `--set-id 2137A84B584E5429` both print `verify: passed`, which is
  MD-13's premise.
- **Section 11.** `trace-quote-check` reports 0 new and 0 stale, with 189
  allowlisted pieces. `api-move-check.py --self-test` reports 1 pass case
  and 12 fail cases. Both agree with section 11.
- **Section 12.** Section 12 has STOPs for entropy, printed-text changes,
  flag and help changes, mr1 spec, TRACE and vector changes, golden diffs
  and short counts, inline secrets, and open must-decides. The two gaps
  are the deferred r1 tests M-2 below.

## Critical

None.

## Important

None.

## Minor

- M-1 [fold 56ece33b] Section 3.1 says "a value in either case gives
  `mr`'s outcome (MD-13 (a); T13)", but T13 pins only `digest`. Dropping
  the `set_id` or the `kits_updated` lower-casing passes every test (see
  the probes). The code is the normative stub, so this is a gap in
  coverage, not a test that cannot fail. Fix: T13 also sets
  `set_id: Some("2137A84B584E5429".into())`, with the same expectation.
- M-2 [fold, records] The MD-13 addendum's re-replay counts (P5 4219, P6
  4228, golden 15534) have no persisted log. `replay-tools/gate-logs/P5`
  and `/P6`, and the scratchpad `logs/P5` and `/P6`, are the superseded
  `82766392` and `368d7b92` runs (4218 and 4227, no `api_verify_digest_upper_case`). My
  targeted probes above confirm the parts I ran; the full suite and golden
  at `d12baed7` and `fd21864f` are unlogged. Fix: re-run `gate.sh` on both
  and keep the logs, or say in the fold record that the counts are
  unlogged.
- M-3 [pre-existing] Section 8.2 prints PAR-1 to PAR-9 as argv only; each
  request literal is left to the implementer to derive (for example
  `--height` is `tip.height` in `address` but top-level `height` in
  `export`). The replay also read PAR-3's "the descriptors of T9" as a
  prefix and suffix check on `d[0]`, which is weaker than T9. This fails
  closed: a wrong mapping that changes output fails the parity assertion,
  and section 5.7 makes that a STOP. Unusual conditions: the implementer
  maps a flag to the wrong field, and the field does not change output.
  Fix: say "PAR-3 asserts exactly T9's five checks", and print each
  PAR request's named fields.
- M-4 [re-grade of r1 tests M-2, touched by the fold] This stays Minor.
  Section 12 still has no STOP for a seed or root other than the seven
  test wallets, or for a new `mr-codec` dependency or `vendor/` change.
  Section 8 names every fixture and section 2.2 says there is no new
  dependency, so a Sonnet implementer has no reason to hit either.

## Nit

- N-1 [fold] Section 11 says "the 20 new test names free".
  `api-spec-check.py`'s `NEW_TESTS` holds 21 (T13 was added), and section 8
  names 21. It should say 21.
- N-2 [pre-existing] Section 7 says a run is not compared when its
  `--heir-file` "exists and is not a readable regular file". The wrapper
  also skips any heir path under `/dev/` or `/proc/`, whether or not it
  exists. (`mr vectors --out` files are not compared either; that verb is
  not on any moved path.)

## Re-graded r1 deferred minors whose text the fold changed

- tests M-2 (touched: the golden-count STOP was added): still Minor (M-4
  above).
- None of the other deferred items in this slice's text (tests M-1, M-3,
  N-1 to N-3) had their text changed by the fold. None is now C or I.

## Design concerns (ungraded)

- After P5, `mr` itself runs through `api::*`. Parity therefore checks
  only the request mapping, `ScriptedIo` against `TerminalIo`, and
  `Outcome`'s rendering, not the moved logic. The golden run against the
  base binary carries that load, and it bites (probed).
