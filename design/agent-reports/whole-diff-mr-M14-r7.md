# Re-check r7: M14 r6 fold (739351f)

## Verdict: GREEN (0 Critical, 0 Important)

## What I checked
- `git show 739351f`: one file (ci/regtest/get-core.sh), 3 insertions, 2 deletions, all inside the leading comment block. No executable line changed.
- `bash -n ci/regtest/get-core.sh`: passes.
- New usage text against the script: `out=$(mktemp -d "${RUNNER_TEMP:-$cache}/run.XXXXXX")` runs before any download or hash check, and nothing in the script removes it (no rm, no trap). So off a runner every run, failed (set -e exit on curl or sha256sum) or not, leaves CACHE_DIR/run.XXXXXX. "Up to about 184 MB" is correct: a failed run holds only the tarball copy, and a successful run holds the extract too. "Deletes nothing" holds. On a runner the dir is under RUNNER_TEMP, as the text says.

## r6 Minor
Closed. The usage now says "each run, failed or not, leaves its own CACHE_DIR/run.XXXXXX ... for the caller to remove".

## Critical
None.

## Important
None.

## Minor
None.

## Nit
None.
