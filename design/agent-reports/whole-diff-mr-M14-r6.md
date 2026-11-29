# Re-check r6: M14 r5 fold (ceda2ef)

## Verdict: GREEN (0 Critical, 0 Important)

## What I ran
Scratch in `/scratch/code/shibboleth/m14-r6-scratch/`; worktree untouched.
- Read `git show ceda2ef` and the full get-core.sh (line-numbered).
- `RUNNER_TEMP=/nonexistent get-core.sh c`: mktemp fails, rc 1, stdout empty (`out=$(mktemp ...)` is a bare assignment, so `set -e` aborts before any download, copy or check).
- Junk file as the cached tarball: `FAILED`, rc 1, stdout empty; the failed run's `run.XXXXXX` stays behind in the cache.
- Order checked: copy then `sha256sum -c` then `tar` on the same private copy; on download, check precedes the cache `cp`/`mv`. Every step is under `set -euo pipefail`, and stdout gets only the final echo.
- Not redone, per the brief: keep.txt survival, per-run dirs, tampered cache, no recursive delete.

## r5 findings
- m-1 (recursive delete of `$cache/run`): closed. The script has no delete at all; each run uses its own `mktemp -d`.
- n-1 (two local runs share a directory): closed, same reason.
- n-2 (FOLLOWUPS note on the `test (windows)` wait): closed. `mr-ci-regtest-needs-test` now says regtest waits about 2 minutes on `test (windows)`, citing r5 n-2.

## Critical
None.

## Important
None.

## Minor
- Off a runner, a failed run (bad hash, failed download) also leaves its `run.XXXXXX` in the cache, and a tampered tarball copy sits inside it. The usage says "each run leaves its own ... for the caller to remove", which covers this, though it does not say failed runs leave one too. Documentation only; no fail-open or data effect.

## Nit
None.

Usage text matches the behaviour (deletes nothing; runner extract goes to RUNNER_TEMP; local run leaves `CACHE_DIR/run.XXXXXX`). FOLLOWUPS text matches the diff.
