r1-late: 0C/1I/6M/5N

# mr-codec API build plan, review r1, slice "late"

Reviewer: Opus, medium effort, 2026-10-19. Read-only, in
`/scratch/code/shibboleth/mr-plan-codec-api` (head 8da7efe7). Scope: step 9
(P5), step 10 (P6), the gate as it runs at P5/P6 (§5.3, §5.4), step 11
(F-1 phase close, F-2 push and draft PR, the hand-off), and the FOLLOWUPS
reconciliation (plan §4 and the three FOLLOWUPS entries).

## What was probed (no replay)

- GATE-3's checker, extracted from the replay's `target/gate/block-GATE-3.sh`
  and run on a COPY of the replay's P6 logs: unchanged gives `step-ok`; each
  of these mutations gives `step-FAIL`: golden `differ: 1`; regtest
  `30 passed, 1 failed`; doc tests `2 passed`; trace `1 stale allowlist`;
  the `vendor` exit line removed; nextest `35 skipped`; `N=4227`. GATE-1 removes the
  verdict file, so COMMIT's `step-ok` check cannot read a stale verdict.
- A15 (`crates/mr-codec/src/api.rs`) equals the replay's P5 file byte for
  byte, and equals the stub's `api` module (less indent and
  `use super::stub;`, `stub::` read as `crate::`) token for token but for
  rustfmt's trailing commas and argument wrapping. A18's appended text equals
  the stub's `io` module from `/// The refusal \`ScriptedIo\` gives` to its end,
  token for token. A1-A14 match spec §4.3's P5 `run_args` body; A10/A11
  drop exactly main.rs's two `#[allow(dead_code)]` lines; A16/A17/A19 are
  spec §5.6 step 3's three unlinks; A20 places `pub mod api;` before
  `#[doc(hidden)]`.
- T2 checked against spec §8.1 T1-T11, T13 (values, codes, stack thread); Y2 against
  §8.2 PAR-1..PAR-9 (argv order, stdin, request fields, `seeds` as one
  `String` per value, `Stdio::null()`); D2's PAR-3 five checks and PAR-5
  `io.stderr()` = prompt alone (via `parity`'s stderr equality plus the
  test's own equality) are present.
- The replay's F-1 values reproduced on `replay/mr-codec-api-plan`: `Summary 26
  tests run: 26 passed`; dependency-path diff `0`; RNG grep `0`; the only
  non-`crates/` file in the build diff is `design/mr-codec-api/golden-P1.txt`.
  The red logs give `9 tests run: 9 passed, 3064 skipped` and the E0432 line as printed.
- FOLLOWUPS: 48 items in the three entries (24 + 18 + 6, counted by script).
  All 48 appear in plan §4's table and in the entries' "Owning phase" lines.
  25 are fixed and 23 re-parked (21 to API r2 spec, 1 to GUI lane M, 1 to build
  review), plus r1 moves M2's residual. Every re-park names an owner.
  I checked each "fixed" item against its step; the gaps are M-2 to M-4 below.

## Important

### I-1 [pre-existing] trace.yml never runs on the build PR; the hand-off says the PR's checks run it

**Location:** step 11, F-2's PR body ("CI green on the head, every job of
ci.yml and trace.yml"), and the closing list item 1 ("CI must be green on
the head for every job of `.github/workflows/ci.yml` and `trace.yml` ...
(the PR's own checks run them)"). Spec §5.8: "push the head to a `ci/**`
branch".

**Failure:** `trace.yml` triggers on `push` and `pull_request` only for
changes under `paths:` (TRACE, `SPEC_refugium_mr1.md`, the three
trace-quote scripts and `trace.yml` itself). The build changes none of
them: the replay's build diff is `crates/` plus
`design/mr-codec-api/golden-P1.txt`, and D11/F-1 require it. So no trace
check appears on the PR, and a push to a `ci/**` branch (the spec's route) does not start one either. The plan's
precondition for leaving draft cannot be met as printed. The coordinator
must decide what to do: wait, call it green, or dispatch it. Nothing wrong
ships, because GATE-2 runs `trace` and `tracetest` at every commit. But
the false "(the PR's own checks run them)" is a point left undecided, and
the likelihood test does not apply because this happens on every run.

**Fix text:** in the closing list item 1, replace "(the PR's own checks
run them)" with:
"(the PR's own checks run `ci.yml`; `trace.yml` does not run on this PR,
because its `paths:` filter matches no file the build changes. Start it with
`gh workflow run trace.yml --ref build/mr-codec-api`, and wait until
`gh run list --workflow trace.yml --branch build/mr-codec-api --limit 1`
shows it completed with success)". In F-2's PR body, change the first "Not done" line to
`echo "- CI green on the head: every job of ci.yml (the PR's checks), and trace.yml started by gh workflow run trace.yml --ref build/mr-codec-api (its paths filter skips this PR), the Windows test leg included."`

## Minor

- M-1 [fold] MD-P1 is ruled (8da7efe7), but the Status paragraph still says
  "The build does not start before Brian rules on §9's MD-P1", and §9's lead still says
  "One is open; the build waits for it." 8da7efe7 also edited only the
  assembled plan, not `design/mr-codec-api/plan/plan.in.md`, so the next `assemble.py` run drops the ruling. Fails closed: the implementer asks.
- M-2 [pre-existing] Plan §4 and the FOLLOWUPS entries mark 25 items as "fixed (closed when its build lands)", but no
  step and no hand-off line closes them. Step 11 commits only `crates/`, and the
  entries stay `deferred-minor`. Add a hand-off line naming who updates the
  three entries after merge.
- M-3 [pre-existing] The r1 moves M2 residual (an unprinted `pub`) is
  re-parked to the build review. The hand-off only says "reads the 8 R-VIS lines with
  `git diff -w <C1>^ <C1>`", which cannot find a ninth. `api-move-check.py`
  L74 strips `pub`/`pub(crate)`/`pub(super)`, so the move check
  passes it. Add: "and checks that no other `+` line under
  `crates/mr-codec/src/app/` gains a `pub` its removed twin lacked".
- M-4 [pre-existing] The r2 tests M-2 disposition ("fixed: the plan replay keeps
  every gate log, `target/gate/` of the replay worktree") points at an
  untracked, gitignored directory in a local worktree, which is not persisted. The build's
  commit messages do persist the summary lines, so cite those instead.
- M-5 [pre-existing] F-1's no-change diff omits `crates/mr-codec/tests/vectors`
  (440 files) and the insta `.snap` files. §1 and §7 forbid a vector change, and
  COMMIT's `git add -A crates` would commit one, for example with `INSTA_UPDATE` set in the
  environment. Add both paths to F-1's `git diff --stat` list.
- M-6 [pre-existing] F-1's `Summary 26 tests run: 26 passed` (the CLAUDE.md
  phase-close count) is written to no commit and no PR body, only to the
  coordinator report. Add F-names' Summary line to F-2's PR body.

## Nits

- N-1 The author report's counts are wrong: "46 items", "20 items" to API r2 spec. The actual
  counts are 48 and 21. The table and FOLLOWUPS are complete.
- N-2 GATE-3 does not check golden's `not compared: 23`, and its summary
  line hard-codes "Core 31.1" without reading the version from the log.
- N-3 The module doc of the `tests/api.rs` T2 block says "T1 to T11" and omits T13.
- N-4 F-2 runs `gh pr create` even when `push exit` is not 0. It fails closed.
- N-5 F-1's RNG regex `\b(rand|rng|…)\b` misses `thread_rng` and `StdRng`
  (word-character neighbours). A new RNG crate is still caught by the
  `Cargo.lock` check.
