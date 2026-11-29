# mr-codec API build plan: author's report

**Artifact:** `design/PLAN_build_mr-codec-api.md` (6,713 lines), branch
`plan/mr-codec-api`, base master `94757414` (spec merge, mr #102). Plan
commits `e3985d53` (the plan, its tools and the FOLLOWUPS update) and
`7d6037b9` (MD-P1 and one expected-output fix; prose only). Draft PR
#103. Author: Opus, medium effort, 2026-10-19. Tools, all committed
under `design/mr-codec-api/plan/`: `gen-blocks.py` (edit blocks from the
replay), `plan.in.md` + `assemble.py` (the plan), and `run-block.py` (runs
one `sh` block in bash, so the plan works from fish).

**⚠ One must-decide is open (plan §9 MD-P1); the build waits for it.**
Brian's 2026-10-19 correction, relayed mid-replay: entropy comes from a
file via stdin, never argv. Spec §8.2's PAR-5 and PAR-6 give the
bacon/zebra words to `mr create --seeds` in argv, and `mr` has no stdin
form for `--seeds`. Root mode's stdin needs a letter-A root, which no test
wallet has (MD-10). Options: (a) build as specced, with the rule binding
the next round; (b) a spec change that rewrites PAR-5/PAR-6; (c) a stdin
`--seeds`, which is excluded as a flag change. **Recommend (a).** No other
printed command or new test in the plan puts entropy in argv.

## Coverage

- Spec §5 steps P0, P1, P2, B1 to B5, C1, P5 and P6 are each one commit,
  in the spec's order and commit shapes. C1 is one pure-move commit made
  by `api-move-apply.py` and checked by `api-move-check.py`.
- The plan has 220 edit blocks (S 6, R 89, I 76, V 10, O 11, H 4, T 2,
  A 20, Y 2) and 24 run blocks. Each gate ends in a checker that prints
  `step-ok`. Step 11 is the phase close, then push and draft PR (F-2), and
  stops there. Its closing text requires that the build's whole-diff
  reviewers get Appendix P, the moves.tsv rows, spec §6.4 and the
  blame-sample rule.
- **The spec wins over the replay in two places** (Y blocks, `SPEC_FIXES`):
  - PAR-3 now asserts T9's five checks; the replay checked only two counts
    and the first descriptor's two ends.
  - PAR-5 asserts that `io.stderr()` is the prompt alone; the replay only
    checked that the prompt was a prefix.

  Neither change alters any count. Everything else was checked equal to
  the spec: the stub modules, the `cli_stub` impl blocks, `TerminalIo`,
  the wrappers, `ReportWrite`, `run_args` and the P2 helpers, with
  differences only in rustfmt wrapping.
- **Decisions D1 to D12 (plan §3):**
  - The gate runs in CI's environment (`RUSTFLAGS=-D warnings`,
    `MR_REQUIRE_SHELLS=fish,zsh`). `api-move-apply.py` and the api-items
    build run without `RUSTFLAGS`.
  - Regtest runs at every commit that changes `crates/`, plus P0.
  - Every count is exact (a larger count is a STOP too).
  - C1 gets three more checks: the apply list exactly, the added
    `pub use` and `#[allow(unused_imports)]` lines, and `lib.rs`'s lines.
  - The phase close checks: 26 tests by exact name, no dependency, vendor,
    CI, mr1-spec or TRACE change, no RNG words, and test wallets only.

## Replay (plan gate)

The plan file was replayed verbatim in the kept worktree
`/scratch/code/shibboleth/mr-api-plan-replay`, local branch
`replay/mr-codec-api-plan`: `94757414` plus the stand-in `6ed295e8`
(the plan commit `e3985d53` cherry-picked), on toolchain 1.85.0
(clippy 0.1.85, rustfmt 1.8.0). Deviations from the printed plan:
- Step 0's `git worktree add` targeted the replay path and branch.
- The trailer files held this session's lines.
- F-2 (push and PR) was not run.

Gate logs are in `target/gate/` of that worktree.

| Step | sha | nextest (passed, 34 skipped) | doc tests | golden (compared, differ 0) | regtest |
|---|---|---|---|---|---|
| P0 | `d4cd077a` | 4207 | 1 | n/a | 31/31 |
| P1 | `8ed5e0f8` | 4207 | 1 | 15525 (two runs, same digest `5b06d6c4…`) | n/a |
| P2 | `a6f21f0b` | 4207 | 1 | 15525 | 31/31 |
| B1 | `5e9dbe66` | 4207 | 1 | 15525 | 31/31 |
| B2 | `a3ce2048` | 4207 | 1 | 15525 | 31/31 |
| B3 | `84273521` | 4207 | 1 | 15525 | 31/31 |
| B4 | `c1a86428` | 4207 | 1 | 15525 | 31/31 |
| B5 | `57cc0c16` | 4207 | 1 | 15525 | 31/31 |
| C1 | `f41735a6` | 4207 | 1 | 15525 | 31/31 |
| P5 | `2a315f04` | 4219 | 3 | 15525 | 31/31 |
| P6 | `7c1ef065` | 4228 | 3 | 15534 (15557 runs) | 31/31 |

- Every step printed `step-ok`. fmt, clippy `-D warnings`, rustdoc
  `-D warnings`, vendor-freshness and the quote check (0 new, 189
  allowlisted, 0 stale) and its tests all exited 0.
- C1:
  - The apply list equals spec §5.5 (`apply-list-ok`).
  - `api-move-check: ok (23686 lines moved, in order)`.
  - 13 re-exports, 13 `#[allow(unused_imports)]` lines and 1
    `#[doc(hidden)]`.
  - Its `crates/` tree is byte-identical to the spec replay's C1
    `4562e504`.
- P5 RED: `error[E0432]: unresolved imports \`mr_codec::api\`,
  \`mr_codec::api\``. P6 RED: `9 tests run: 9 passed, 3064 skipped`.
- F-1: 11 subjects; the 26 named tests passed; 0 dependency/CI/spec
  changes; 0 RNG words; seeds are bacon and zebra only; the Core cache
  was removed.
- Plan fixes the replay forced, each followed by a re-replay of what it
  touched:
  - ENV now exports `G`.
  - The P1-count grep was anchored (`; compared:`), because it also
    matched "not compared".
  - F-1 expects `api.rs:2`.
  - The final plan's run blocks and edit blocks equal the replayed copy
    (checked by parsing both).
- Before the replay, a dry check applied S to H at `94757414` and T, A
  and Y on the replay's C1. Every tree equalled the spec replay's commits,
  except `api_parity.rs` (D2). The rustfmt stability of D2's text was
  checked.

## FOLLOWUPS reconciliation

Plan §4 disposes of all 46 items of `mr-codec-api-spec-r1/-r2/-r3-deferred-minors`
item by item. Each entry's "Owning phase" line now records the outcome:
- **Fixed by the plan** (closed when the build lands): 25 items.
  - r1: api N-2, build M-2, M-3, M-4, M-5, N-1, moves M1, M2, M4, N1,
    tests M-2, M-3, N-1, N-2, N-3.
  - r2: api M-2, build M-1, moves M1, M2, tests M-2, M-3, M-4.
  - r3: build N-1, N-2, moves M1.
- **Re-parked to "API r2 spec"** (spec text, stub text, provenance tooling,
  or tests beyond §8.1): 20 items.
- **Re-parked to "GUI lane M":** r1 api M-2.
- **Re-parked to "build review":** r1 moves M5, plus r1 moves M2's
  residual.

No item stays owned by the plan phase.

## Not covered

- F-2 (push and draft PR) was not replayed.
- CI on a build head was not run, including the Windows and macOS legs.
- The plan's prose was not machine-checked; its blocks are what ran.
- The API's correctness beyond spec §8's tests and the golden run.
- Which side of the move a `use` path leaves (the compiler's part).
- A base later than `94757414`.
- MD-P1's options (b) and (c).
