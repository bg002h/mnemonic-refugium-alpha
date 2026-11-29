The replay (`design/plan-b2-parts/replay_plan.py`): every step's `sh`
blocks taken from this file and run verbatim, in order, each block in a
fresh bash of its own as §5 says, under `set -u`, cwd the replay worktree,
with §5's two `export` lines first and the caller's environment less every
name a block assigns (`NAME=`, `for NAME in`); a block fails when it exits
non-zero or bash prints `unbound variable`. It ran once, on the scratch
worktree `/scratch/cache/batch2-plan/wt1` of the draft plan commit
`07852c54` (`0f9ba643` and this plan, before the two fixes below),
`CARGO_TARGET_DIR=/scratch/cache/batch2-plan-target`, toolchain 1.85.0
(clippy 0.1.85), `MR_REQUIRE_TOOLS=1`, `MR_REQUIRE_SHELLS=fish,zsh`, the
toolkit worktree `/scratch/cache/batch2-plan/tk1`. Only these were
redirected: step 0's worktree creation, the build worktree's path, the
toolkit worktree's branch and path, every `git push`; step 9 was not run.
Result: `replay: 26 blocks run, 0 failed`, and every step printed the
expected lines §5 gives: the base `4304 tests run: 4301 passed, 3 failed,
34 skipped` with exactly the 3; step 1's counts (D 27, R 82, E 14 blocks;
`12`, `13`, `0`; the count row; `32`), RED `4336 tests run: 4273 passed, 63
failed, 34 skipped`, `table rows: 65 failing: 63` and the two named; steps
O, F, N, U, C each `step-ok` (later rows 47, 43, 21, 11, 0), the page's
SHA-256; step 7's gate (nextest `4336 tests run: 4336 passed`, the 32 B2
rows and the 3 by exact name, regtest Core v31.1 `31 tests run: 31
passed`, CI's `decide` job's five checks, the API stub's base failure);
step 8's toolkit checks. Two lines it printed otherwise, both fixed in this
plan since: (1) `rustdoc exit 101` at step 1.5, at each GREEN step and at
7.2, from `row_path_words`' doc comment linking two private functions
(`count_words`, `literal_simplify`; `rustdoc::private_intra_doc_links`):
the D and C blocks now write those names without link brackets (two doc
lines, the same line count), and the author's corrected series passes
`RUSTDOCFLAGS="-D warnings" cargo doc …` (exit 0) at its head; (2) step 8's
pages check counted the seat-key page as differing (`pages: 26 checked, 1
differ`): its section opens with prose, so the check now compares that
page's first text block (`pages: 27 checked, 0 differ`, measured on the
replayed chapter). Before the replay, each block set was generated from
the author's commit series and checked by applying it (`gen_edits.py`
rebuilds each commit's files from its blocks or stops). No second replay
was run: by the coordinator's change (Brian, 2026-10-28) the author's
series is the build, branch `build/batch-2`, whose own phase-close gate is
in its close commit.
