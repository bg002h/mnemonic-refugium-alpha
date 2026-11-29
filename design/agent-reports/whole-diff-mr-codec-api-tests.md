wd-tests: 0C/0I/0M/1N

# Whole-diff review, slice `tests`: mr-codec API build (PR #104, head ba1d2bf0, base 030b2747)

Reviewer: Opus, medium effort. Read-only in the build worktree. The
mutations ran in a scratch clone at ba1d2bf0
(`/scratch/code/shibboleth/review-apibuild-tests-copy`, target
`/scratch/code/shibboleth/review-apibuild-tests-target`). Both are removed.
Scope: P1 (the golden corpus), P6 (PAR-1..9), T13, the phase-close gate (F-1),
and the regtest wiring.

## The one question, for this slice

**Can the golden or parity tests miss a byte change in `mr`'s output?**
The parity tests alone can miss one, and that is by design: PAR compares
`mr` against the API, and since P5 both run the same moved code. The golden
run is the guard against drift from the base, and it catches a one-byte
change that every parity test passes (mutation G below). Outside the golden
run's reach are only the blind spots that spec §7 and `run.sh`'s header
already declare:

- the 23 runs it does not compare (terminal or closed streams, special heir
  files, `--version`, and the two stdin-amount tests). The list is the same
  at P1 and P6 (sorted diff empty), and each of those runs still asserts on
  the candidate;
- the `#[ignore]`d regtest rows;
- argv paths that no test runs.

The other file `mr` writes, `vectors --out`, comes from
`mr_codec::corpus`, which the diff does not touch. `TerminalIo` (the
terminal path the golden run does not compare) only delegates to the
unchanged `common::ask*`, `out::Sink::stderr` and `export::heir_check` and
`write_heir`. I found no undeclared blind spot.

## Checks

1. **Spec vs code.**
   - PAR-1..9 (`crates/mr-cli/tests/api_parity.rs`): each argv, stdin,
     request and expectation was compared with the §8.2 table, item by item.
     PAR-3 makes T9's five checks (D2). PAR-5 pins `io.stderr()` as the
     prompt alone: it asserts `err == prompt + o.stderr()`, and `parity()`
     asserts `err == said + o.stderr()`. Requests use `default()` and then
     assignments for Create and Verify, and a literal for Export and
     Address. The file is listed in `tests/all.rs` before `b1_items`.
   - T13 (`crates/mr-codec/tests/api.rs:268`) matches §8.1: PAR-2's request
     with an upper-case digest, run on a `STACK_BYTES` thread, gives code 0
     and `verify: passed`.
   - P1: `golden-P1.txt` holds two runs, each with `mr runs: 15548;
     compared: 15525; differ: 0; not compared: 23`, and the same digest in
     both (D10).
   - P6's golden log shows `compared: 15534` (the base's 15525 plus the 9
     parity runs) with `differ: 0`.
   - Regtest at P0, P2, B1..B5, C1, P5 and P6: each log has `Bitcoin Core
     v31.1.0` and `31 tests run: 31 passed, 0 skipped`. `run.sh` sets
     `MR_REQUIRE_BITCOIND=1`, so a missing Core fails every row and cannot
     skip it.
   - The baseline worktree is clean at f8f8b786, and its binary prints
     `mr 0.1.0-dev (f8f8b786)`.
   - Since the last gate (e7d36d96), the head adds only the build report.
2. **False PASS.** One mutation each checker catches:
   - **G (run):** a trailing space added to `verify.rs`'s `horizon: …
     field)` line. Golden filtered to `api_parity::`, minimum 1: `9 tests
     run: 9 passed`, then `compared: 9; differ: 4`, golden exit 1. Golden
     catches a byte change that the parity tests pass.
   - **T13 (run):** `lower(&mut req.digest)` removed from `api::verify`.
     T13 FAILS.
   - **PAR (run):** `self.said.push('\n')` removed from `ScriptedIo::ask`.
     PAR-5 FAILS, and so do T1 and T4. Run A gave `21 tests run: 17
     passed, 4 failed`.
   - **GATE-3:** `ok_g` requires `compared == C` exactly and `differ == 0`.
     A nextest summary that holds `failed` no longer matches the regex
     (`no summary`, FAIL). `ok_r` requires the 31/31 string, and the regtest
     exit is checked.
   - **F-1:** a mistyped or missing test name gives a count other than 26;
     a moved test under a wrong path changes the `app::` list; a manifest
     or vendor change gives a non-zero count.
3. **Advice lens.** The tests add no printed text. Golden `differ: 0` at
   every gate covers the printed text of what moved.
4. **Randomness.** Searched every added `crates/` line of the whole diff
   for `rand|rng|osrng|thread_rng|getrandom|nonce|salt|random`: 0 hits.

## Findings

- **N-1** [build]: F-1's RNG check uses `\b(rand|rng|osrng|getrandom|nonce|salt)\b`.
  It would miss a word such as `thread_rng` or `random` on a line without
  `rand`, because `_` is a word character. A wider search of the whole diff
  found 0 such words, so nothing is missed today.
