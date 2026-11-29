# Whole-diff review r4: M14 r3 fold (64ea1d2..9f85342)

## Verdict: RED (0 Critical, 1 Important, 1 Minor, 2 Nits)

The r3 fold closes all six r3 findings in code and docs. The Core step now fails closed in every failure mode I tried, and nothing unchecked runs. The one Important finding is that CI for the fold is red. On the branch-head run (36811697783, merge `73c2146` = 9f85342 + PR #19), 14 of the 29 M14 rows failed. The runner VM ran out of disk ("Free space left: 51 MB") while `regtest` overlapped `test (linux)`, and b5aa12d's removal of `needs: test` is what lets the two jobs overlap. The job failed closed, so this is not a false pass. Still, a red suite blocks the gate.

## What I ran

All work was in `/scratch/code/shibboleth/m14-r4-scratch/`. The worktree was not modified.

- **Diff:** `git diff 64ea1d2..9f85342 -- . ':!design/agent-reports'` and both commit messages, read in full.
- **get-core.sh harness (`run1/t.sh`):** I used copies of the script whose only change was the URL: a `file://` copy of the verified local tarball, a nonexistent URL, and a copy with the pin zeroed. Each one ran inside the workflow step's exact two lines (`bin=$(bash …); echo "MR_BITCOIN_BIN=$bin" >> envf`), under `bash -e` (GitHub's default shell when no `shell:` is set; ci.yml sets no `defaults.run.shell`) and under `bash --noprofile --norc -eo pipefail`.
  - **curl failure:** rc 37 under both shells, env file empty.
  - **Garbage `.part` left in the cache, good URL:** curl overwrites it, the hash prints OK, rc 0.
  - **Bad hash on a fresh download:** "FAILED", rc 1, env file empty.
  - **`RUNNER_TEMP` set to a missing directory, or to a read-only one:** mktemp fails, rc 1, env file empty.
  - **tar failure** (a stub `tar` on PATH that exits 2): rc 2, env file empty.
  - **Tarball with one byte appended, GitHub's `bash` shell:** "FAILED", rc 1, env file empty.
  - **`RUNNER_TEMP` unset:** extracts into `$cache/bitcoin-core-run.*` (184 MB), and the directory is never removed (n-2).
- **install-action at the pinned SHA `9983c65e`** (`main.sh`, fetched via `gh api`): `tmp_dir="${home}/.install-action/tmp"` with `home=$HOME` (L622-642). The download goes to the relative file `tmp` after `cd "$tmp_dir"`. A per-instance `HOME` therefore separates the race's file.
- **CI:** `gh run view 36811697783` and the job logs for 110207950105 (regtest) and 110207950244 (test linux).

## r3 findings

| r3 | Status | Why |
|---|---|---|
| I-1 | **Closed** | `bin=$(…)` on its own line carries the substitution's status under `-e`. In every failure mode above, the step exits non-zero and writes nothing to the env file. `run.sh` refuses a given-but-empty argument (L30-33) before the PATH fallback. Even if the step were bypassed, the next step does not run after a failed one (no `if: always()`). CI log: the step printed `…/_tool/bitcoin-core/bitcoin-31.1-x86_64-linux-gnu.tar.gz: OK`, and `run.sh` used `MR_BITCOIN_BIN=/home/runner/actions-runner-2/_work/_temp/bitcoin-core-run.uInQch/bitcoin-31.1/bin`. |
| m-1 | **Closed** (a residue is listed as m-1 below) | Only the tarball is cached. It goes through `sha256sum -c` on every run (seen in the CI log on a cache hit, and in the harness), and binaries are extracted fresh into `RUNNER_TEMP`, which the runner wipes per job. A cached binary can no longer run unchecked. |
| m-2 | **Closed** as stated; it exposed a new problem (I-1 below) | The race was install-action's `$HOME/.install-action/tmp/tmp`, so per-instance `HOME` removes the cross-instance collision, both within one run and across runs. The CI thread's PR #19 (merged at `73c2146`) documents the per-instance `HOME` and `TMPDIR` in `ci/self-hosted/README.md` (L60-61). That text is not in 9f85342 itself. Dropping `needs` also removes r3's Windows-coupling concern. |
| m-3 | **Closed** | Plan L1771-1773 names the `regtest` job. README: the job list includes regtest plus the outbound HTTPS requirement. Counting from ci.yml, the self-hosted Linux runner takes test (linux), clippy, fmt, doc, vendor-freshness and regtest, which is six. Adding test (windows) makes seven, and test (macos) makes eight, as the README now says. FOLLOWUPS splits out the CLAUDE.md half as `mr-claude-md-phase-close-m14` (open, the owner's). CLAUDE.md L24 "Phase close" exists and is unchanged, as that entry says. Plan §6 step 7 exists (L1851). |
| n-1 | **Closed** | `m14_regtest.rs:2661` now reads `"@i none (00000000)"`. |
| n-2 | **Closed** | `resolved 2b7ec96`. 2b7ec96 is the commit that added the job ("CI: a regtest job runs the M14 rows…"). |

## Critical

None. No path executes unverified Core. Every failure mode I tested fails closed with nothing on stdout.

## Important

### I-1: CI for the fold is red: 14 of 29 M14 rows fail because the Linux runner VM runs out of disk while `regtest` and `test (linux)` overlap

- **Where:** run 36811697783 (branch head `73c2146`, parents 9f85342 and PR #19's `6dac221`), job 110207950105 on `refugium-ci-linux-2`.
- **What:**
  - The get-core step succeeded: the hash printed OK and v31.1.0 ran from `_temp`.
  - `run.sh` then reported 15 rows passed and 14 failed. 13 failed with `bitcoind did not start` (`m14_common/mod.rs:155`, five start attempts in about 1 s, so the child exits immediately). The other, `m14_regtest_epochless_restart`, failed with `generatetoaddress … error code: -32603 … ProcessNewBlock, block not accepted` (`mod.rs:232`).
  - At 03:42:28 the job log shows `##[warning]You are running out of disk space … Free space left: 51 MB`. Core refuses to start below its 50 MiB datadir minimum and rejects blocks it cannot write, which matches both failure signatures.
  - `test (linux)` ran on `refugium-ci-linux` from 03:42:03 to 03:44:11, which covers the whole regtest test phase (03:42:23 to 03:43:44). Before b5aa12d, `needs: test` kept these two jobs apart. The last green regtest run (36810677366, 64ea1d2) had that serialisation.
  - The fold's own per-run extraction adds 184 MB under `_temp` per regtest job, a smaller contributor.
- **Why Important and not Critical:** the job fails closed. The 29-row guarantee is not falsely claimed; it is simply not met. Under the project rules, a red suite blocks the gate.
- **Fix (the CI thread's, most likely):** give the Linux VM more free disk. The README specifies 80 GB shared by up to three `CARGO_TARGET_DIR`s plus per-instance Rust installs, and that is evidently tight; pruning old target dirs or growing the disk would both help. Alternatively, reinstate a serialisation between `regtest` and `test (linux)` until headroom is restored. Then show a green run whose regtest log reports "29 tests run: 29 passed". Optionally, have `get-core.sh` or the job print `df -h "$RUNNER_TEMP"` so the next shortage is visible at once.

## Minor

### m-1: the tarball is moved into the cache before it is checked, and checked and extracted in two separate reads

- **Where:** `ci/regtest/get-core.sh`: `mv "$tarball.part" "$tarball"` comes before `sha256sum -c`. `tar -xzf "$tarball"` then re-reads the file.
- **What:**
  - Any bad download (a corrupt transfer, a mirror or MITM serving different bytes, a curl retry that appends) is promoted to `$tarball`. Every later run then fails at the hash and never downloads again. This fails closed, but the cache is stuck until someone deletes the file on the runner VM (harness: corrupting the cached tarball made every run fail).
  - Separately, the bytes that `tar` reads are not the bytes `sha256sum` checked. A writer able to change the cache between the two reads could slip through. That is the same threat class as r3's m-1 (a co-resident job running as the same user), so it does not rise above Minor.
- **Fix:** check `"$tarball.part"`, and `mv` it into place only on OK, removing it on mismatch. To close the window too, copy the tarball into the fresh `$out` first, then check and extract that copy.

## Nit

### n-1: no `df` or space precheck

The script and the job give no hint when disk is the cause; see I-1 above. Printing `df -h` once in the step would have made the cause obvious in the log.

### n-2: an extract left behind when `RUNNER_TEMP` is unset

Off a runner, every call leaves a 184 MB `bitcoin-core-run.*` directory in `$cache` (default `~/.cache/bitcoin-core`). Today only CI calls `get-core.sh`, per `git grep`. Either note the leftover in the usage comment or remove it on a local run.

Secret handling: nothing found. The step handles no key material.
