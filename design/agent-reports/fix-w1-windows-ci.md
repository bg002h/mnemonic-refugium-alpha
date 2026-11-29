# Fix: W1 Windows test job red (mr master run 44433240928)

Model: Claude Sonnet 5.5 (claude-sonnet-5-5).

## Root cause (workflow / runner state, not the tests or the attributes)

- Failures: 24 of 4779 tests, all in `mr-codec::codec_tests` `sitting::ms_plan_*` and `sitting_s2::probe_plan_*` (nextest summary line: "24 failed"); no other Windows failure in the log. Panic sites: sitting.rs:1347 (x12, `swap()`), :1358 (x3), :1366, :1749; sitting_s2.rs:46, 62, 73, 91, 96, 106, 120.
- The message at sitting.rs:1366: `plan-full parses: FileError { line: 1, reason: "not this file's text: a carriage return" }`. So the included fixtures hold CRs.
- `.gitattributes` has `crates/mr-sitting/tests/fixtures/** text eol=lf` (f1214843a, an ancestor of f2ec1a65e). A fresh checkout would give LF. The `test-windows` job runs on the self-hosted runner `refugium-ci-windows` (log of run 44431919867), whose workspace persists.
- Log of the failing run: the workspace was at `b50558a Merge 49791fb7e... into 0e8fb60c7` (the earlier W1 PR run, pre-attribute, fixtures written as CRLF by autocrlf), then `git checkout --force -B master refs/remotes/origin/master`. The fixture blobs are identical in both commits, so git leaves the working files alone; the new eol attribute is never applied. `git clean -ffdx` and `reset --hard HEAD` do not rewrite them either. The same stale workspace explains W1b PR run 44443375560.
- The earlier green PR run 44431919867 had a workspace at 7c59c8c (no fixtures), so the fixtures were newly written, as LF.

## Fix

`.github/workflows/ci.yml`, job `test-windows`: a step after checkout, `git rm --cached -r --quiet .` then `git reset --hard --quiet` (then `git status --short`), which re-checks-out every tracked file under the current attributes. Not production code; no holder-visible change. Edits `.github/` because the cause is there (stated in the PR description).

## Linux reproduction (closest possible)

Clone with `core.autocrlf=true`, checkout 49791fb, then f2ec1a65e:
- after the move: `i/lf w/crlf attr/text eol=lf plan-full.txt` (stale CRLF, attribute set: the bug).
- RED: `cargo nextest run --locked -p mr-codec -j 8 -E 'test(ms_plan_example_parses)'` rc=100, `plan-full parses: ... a carriage return`.
- Apply the step's two commands (1.4 s): `i/lf w/lf`, `git status` clean.
- GREEN: `-E 'test(/ms_plan_|probe_plan_/)'` rc=0, 27 passed.

## Runs in the worktree (head = origin/master + this change)

- `cargo nextest run --locked -p mr-codec -j 8`: rc=0, 1323 passed, 1 skipped.
- `cargo fmt --all --check`: rc=0. `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`: rc=0.
- `actionlint .github/workflows/ci.yml` and a YAML parse: rc=0 (actionlint present, no output).

## What only CI proves

- That the Windows runner's Git Bash runs the new step (`shell: bash`) and that its `reset --hard` rewrites the stale fixtures. The Linux reproduction shows git's behaviour, not the runner's.
- That the full Windows job is then green (only the 24 tests are known to fail; a different stale-file effect elsewhere would show only there).
- The PR's own Windows run starts from whatever workspace state the runner holds; a green run there is the proof.

## STOPs

None. Judgement: the step lives in the workflow rather than a test-side CR strip, because the tests are meant to read the exact fixture bytes (strict readers refuse CR).

Counts: Critical 0, Important 0, Minor 0.
