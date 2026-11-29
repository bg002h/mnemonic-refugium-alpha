# Whole-diff review r3: M14 r2 fold and the regtest CI job (fa2a74e..64ea1d2, toolkit 3ea98af4)

## Verdict: RED (0 Critical, 1 Important)

The toolkit fold closes r2's n-1. The new `regtest` job runs the 29 M14 rows against Core 31.1, and `get-core.sh` fails closed when run by itself. The workflow step that calls it does not. A failed download or SHA-256 mismatch leaves the step green with an empty `MR_BITCOIN_BIN`, and `run.sh` then falls back to whatever `bitcoind` is on `PATH`, with no check at all. Everything else is Minor or Nit: an unverified cache hit, three stale docs, and a partial race fix.

## What I ran

All work was in `/scratch/code/shibboleth/m14-r3-scratch/`. Neither worktree was modified.

- **Diffs:** `git diff fa2a74e..64ea1d2 -- . ':!design/agent-reports'` (refugium) and `git diff 18c6f803..3ea98af4` (toolkit), read in full.
- **n-1:** compared against `crates/mr-cli/src/decode.rs:135-150` and `m14_decode_seat_fingerprints` (`m14_regtest.rs:2640-2680`).
- **get-core.sh:** I used a copy whose only change was `URL=file:///scratch/code/bitcoin-core-release/bitcoin-31.1-x86_64-linux-gnu.tar.gz`.
  - Fresh cache: "…tar.gz: OK", "v31.1.0", rc 0.
  - Cached: no hash check, rc 0.
  - Wrong pin (`SHA256=0000…`): "FAILED", rc 1, empty stdout. `dl.*` was removed and no `bitcoin-31.1/` was created.
- **The workflow line under `bash -e`** (the step's logged shell is `/usr/bin/bash -e {0}`, line 5710 of the run log): with the wrong-pin script, the step gave rc 0 and wrote `MR_BITCOIN_BIN=` to the env file. `bash --noprofile --norc -eo pipefail` behaves the same.
- **`run.sh ""`** with a stub `bitcoind` (prints "v99.0.0 UNVERIFIED") and a stub `cargo` on `PATH`: it picked the stub's directory, printed "== … v99.0.0 (UNVERIFIED, from PATH)", and invoked `cargo nextest run … --run-ignored all` with `MR_BITCOIN_BIN=<stub dir> MR_REQUIRE_BITCOIND=1`. rc 0.
- **CI logs:**
  - Run 36810677366 (64ea1d2, runner `refugium-ci-linux-2`) reported "29 tests run: 29 passed, 0 skipped". Its get-core step took about 10 ms and printed only the version line. **No SHA-256 check ran in that run**; it was a cache hit.
  - The check ran ("…/actions-runner-2/_work/_tool/bitcoin-core/dl.jqu4dB/…tar.gz: OK") in run 36810240110 (2b7ec96), on the same runner instance. The brief's "after the sha256 check printed OK" is true of that earlier run, not the green one.
  - The tool cache is per runner instance (`actions-runner-N/_work/_tool`). Instance 1 (`refugium-ci-linux`) has not yet completed a regtest job.
- **Repo visibility:** `gh repo view` reports PRIVATE.
- **Stale-doc sweep:** grep for "CI does not", "cloud CI" and `regtest-in-ci` across the plan, TRACE, errata, CLAUDE.md, `scripts/` and `ci/self-hosted/README.md`.

## r2 n-1 status

**Closed.** At `45-mr.md:99-101` the manual now says `"@i none" for a seat the TLV leaves out, "@i none (00000000)" for one it declares 00000000, and "none" when the card has no Fingerprints TLV`. This matches `decode.rs:142` (`@{i} none (00000000)`), `:144` (`@{i} none`) and `:137` ("seat fingerprints: none (the card has no Fingerprints TLV)"), as well as the test's assertions `@1 none` and `@2 none (00000000)`, TRACE L2739 and errata E49 (1). No other manual text gives the old wording. One test-comment leftover is listed as Nit n-1.

## Critical

None.

## Important

### I-1: a failed Core download or SHA-256 mismatch does not fail its step, and the job falls back to an unverified `bitcoind` on `PATH`

- **Where:** `.github/workflows/ci.yml`, the `regtest` step "Bitcoin Core 31.1 (pinned SHA-256)":
  `run: echo "MR_BITCOIN_BIN=$(bash ci/regtest/get-core.sh)" >> "$GITHUB_ENV"`.
  It interacts with `scripts/regtest-spend/run.sh:30-34`: `bin=${1:-${MR_BITCOIN_BIN:-}}`, and an empty value means `command -v bitcoind`.
- **What:**
  - `errexit` does not see a failing command substitution inside `echo`'s argument. `echo` succeeds, so the step passes and writes `MR_BITCOIN_BIN=` (empty).
  - The next step runs `run.sh ""`. The empty argument and the empty variable both fall through to `PATH`. Whatever `bitcoind` is found there runs the 29 rows with `MR_REQUIRE_BITCOIND=1`, and nothing checks it.
  - So the pinned hash is a refusal that does not refuse. The archive's contents never run (`get-core.sh` itself fails closed), but the job's guarantee is "Core 31.1 (pinned SHA-256)", and its name says the same. That guarantee holds only as long as no `bitcoind` is on the runner's `PATH`, and nothing in `ci/self-hosted/README.md` or the job ensures that.
  - Possible outcomes:
    - Today's runner VM probably has no `bitcoind` on `PATH`. The job then fails, but with a misleading error ("run.sh: no bitcoind: give CORE_BIN_DIR…") under a green "pinned SHA-256" step.
    - On a host with Core ≥ 26 on `PATH`, it passes with an unverified Core.
    - On a host with Core 25 on `PATH` (like the owner's machine, Satellite at `/usr/local/bin`), every row fails with a "below this test's minimum" message rather than a hash error.
- **Reproduction:** from `/scratch/code/shibboleth/m14-r3-scratch/`:
  ```sh
  sed 's/^SHA256=b80d/SHA256=0000/' gc-local.sh > gc-bad.sh
  bash -e -c 'echo "MR_BITCOIN_BIN=$(bash gc-bad.sh $PWD/cache2)" >> envf'; echo $?   # 0; envf: MR_BITCOIN_BIN=
  MR_BITCOIN_BIN= PATH=$PWD/fakebin:/usr/bin:/bin bash -e -c \
    'bash .../scripts/regtest-spend/run.sh "$MR_BITCOIN_BIN"'                          # uses fakebin/bitcoind (v99.0.0 UNVERIFIED)
  ```
- **Fix:** do both of the following.
  1. Make the step propagate the failure: `bin=$(bash ci/regtest/get-core.sh)` on its own line (a bare assignment carries the substitution's status under `-e`), then `echo "MR_BITCOIN_BIN=$bin" >> "$GITHUB_ENV"`.
  2. Make `run.sh` refuse an explicitly empty argument, e.g. `if [ $# -gt 0 ] && [ -z "$1" ]; then echo "run.sh: CORE_BIN_DIR is empty" >&2; exit 1; fi`, so that no caller can fall back to `PATH` by accident.

  Optionally, have the job assert that the `== Bitcoin Core daemon version v31.1.0` line names the tool-cache path.

## Minor

### m-1: a cache hit runs the cached `bitcoind` without re-checking anything

- **Where:** `ci/regtest/get-core.sh:29` (`if [ ! -x "$dir/bin/bitcoind" ]`) and `:37` (`"$dir/bin/bitcoind" -version`).
- **What:**
  - The SHA-256 is checked only on download. After that, any executable at `$RUNNER_TOOL_CACHE/bitcoin-core/bitcoin-31.1/bin/bitcoind` is executed and trusted for every later run on that runner instance.
  - Run 36810677366 is exactly that case: no hash check happened in the green run.
  - The cache persists across runs, branches and PRs on a self-hosted runner. Any job on that instance can replace the binary, and every later run on every ref uses the replacement, which could be a stub that makes the rows pass.
  - Mitigations: the repo is private, runners are repo-scoped and unprivileged in VMs, and a job that can write the cache can already run arbitrary code as the runner. That is why this is Minor rather than a compromise path. Still, the check's own comment says "the pin is the trust anchor", and on a cache hit the pin anchors nothing.
  - Atomicity is fine. `mktemp -d` is under `$cache`, so `mv` is a same-filesystem rename, and a partial extract never lands at `$dir`.
- **Reproduction:** `bash gc-local.sh <cache>` twice: the second run prints no "OK". Replacing `<cache>/bitcoin-31.1/bin/bitcoind` with a script makes the third run execute that script.
- **Fix:** keep the verified tarball in the cache and re-run `sha256sum -c` on it every time (about 0.3 s for 90 MB), extracting fresh into the job's temp dir. Alternatively, pin SHA-256s of the extracted `bin/bitcoind` and `bin/bitcoin-cli` and check them on every run.

### m-2: `needs: test` fixes the nextest-install race within a run, not across runs, and it couples regtest to the Windows leg

- **Where:** `.github/workflows/ci.yml`, `regtest.needs: test`, and its comment.
- **What:**
  - The race is between two Linux runner instances on one VM. `needs: test` serialises only this run's `test (linux)` and `regtest`. A concurrent run can still collide, because the `concurrency` group differs between a `ci/**` push and its PR, and between two PRs.
  - `needs` waits on the whole matrix:
    - A Windows VM that is off holds `regtest` in the queue.
    - A Windows-only failure skips `regtest`, so its result is unknown in that run.
  - Neither yields a false pass; the run is red or pending. This is flakiness plus a reporting gap.
- **Reproduction:** read only; push to `ci/x` and open its PR at the same time.
- **Fix:** document the trade-off in the comment. A fix that holds across runs would give each instance its own install-action temp (e.g. `TMPDIR`/`RUNNER_TEMP` per instance in `.env`), or would drop `needs` and use a per-runner lock.

### m-3: stale documents after the CI job

- **Where and what:**
  - `design/IMPLEMENTATION_PLAN_mr_v0_1.md:1771-1772` still says "CI does not run the job (FOLLOWUPS `mr-m14-regtest-in-ci`, the CI thread's)".
  - `ci/self-hosted/README.md`:
    - L8: the Linux runner's job list lacks `regtest`.
    - L57: "the Linux runner takes five jobs per push"; it is now six.
    - L119: "That's six jobs, or seven"; it is now seven, or eight.
    - The job also needs outbound HTTPS to bitcoincore.org from the VM. That is already true under NAT, but it is unstated.
  - `design/FOLLOWUPS.md` `mr-m14-regtest-in-ci`: the entry had two halves. The Resolution covers the CI half only. The second half ("The repo's CLAUDE.md 'Phase close' line does not say so yet: the owner's to change") is dropped without saying whether it stays open. CLAUDE.md L24-27 is unchanged.
- **Reproduction:** `grep -n "CI does not" design/IMPLEMENTATION_PLAN_mr_v0_1.md`; `sed -n 6,10p;57p;119p ci/self-hosted/README.md`.
- **Fix:**
  - Update the plan sentence to name the `regtest` job.
  - Update the README job list and counts.
  - In the Resolution, either say the CLAUDE.md line remains the owner's (and keep it as an open item), or note that it is closed.

## Nit

### n-1: the test comment still calls a declared `00000000` plain "none"

- **Where:** `crates/mr-cli/tests/m14_regtest.rs:2661`: `// A declared 00000000 is no fingerprint (errata E47): "none".`
- **What:** this is the same wording difference r2 n-1 fixed in the manual. The assertion a few lines below expects `@2 none (00000000)`.
- **Fix:** change it to `"@i none (00000000)"`.

### n-2: FOLLOWUPS status lacks its commit

- **Where:** `design/FOLLOWUPS.md`, `mr-m14-regtest-in-ci`, `Status: resolved`.
- **What:** the file's convention (L16, L23) is `resolved <COMMIT>`.
- **Fix:** `resolved 64ea1d2` (or the merge commit).

Secret handling: nothing found. The job handles no key material, uses `permissions: contents: read`, and its stderr shows only the hash line and the Core version.
