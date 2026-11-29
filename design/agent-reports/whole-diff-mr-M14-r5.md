# Whole-diff review r5: M14 r4 fold (5981a9a..HEAD)

## Verdict: GREEN (0 Critical, 0 Important, 1 Minor, 2 Nits)

The r4 fold closes all four r4 findings. CI is green on HEAD (257e874): every job succeeded, and regtest printed the hash OK, `df` at 44% and "29 tests run: 29 passed". get-core.sh stays fail-closed, and its check and extract read the same private copy. The harness's stderr pipe cannot fill on a running node. The one new defect is a Minor one that the n-2 fix introduced. When `RUNNER_TEMP` is unset, `rm -rf "$cache/run"` deletes a `run` directory inside whatever directory the caller passes, including `//run` for `/`. CI never passes an argument, so it does not hold the gate.

## What I ran

Scratch work was in `/scratch/code/shibboleth/m14-r5-scratch/`, and the worktree was not modified. One probe briefly created an empty `~/.cache/bitcoin-core/run` (it happened while `rm` was stubbed); I removed it, and that directory did not exist before.

- **Diff and the four commit messages:** `git diff 5981a9a..HEAD -- . ':!design/agent-reports'`, read in full, along with get-core.sh, `m14_common/mod.rs` (`start_min`, `start_failure`, `wait_ready`, `Drop`) and the ci.yml job graph.
- **get-core.sh with `RUNNER_TEMP` unset, cache in scratch:** a fresh download printed OK and v31.1.0, rc 0. The cache then held only the tarball plus `run/`.
- **rm hazard, real `rm`:** the cache argument was a directory holding the pinned tarball plus `run/keep.txt`. After one run, `keep.txt` was gone.
- **rm hazard, stubbed `rm` and `curl` on PATH:**
  - cache `/` gives `rm -rf //run`, then curl targets `//run/…`.
  - cache `""` falls back to the default, `~/.cache/bitcoin-core/run`.
  - With `HOME=/` and no `RUNNER_TOOL_CACHE`, `mkdir //.cache` fails before any `rm`.
- **stderr volume of a running node:** Core 31.1 with the harness's exact arguments (`-printtoconsole=0` etc.), stderr to a file. The session ran createwallet, mined 300 blocks, did a `sendtoaddress`, then `stop`. stderr was **0 bytes**.
- **CI:**
  - Run 36812790425 (head 257e874) was polled to completion: conclusion success.
  - Regtest job 110212414563 started at 04:01:10, after `test (linux)` (finished 03:59:01) and `test (windows)` (finished 04:01:08).
  - Its log: `…/_temp/bitcoin-core-run.ejJUIM/bitcoin-31.1-x86_64-linux-gnu.tar.gz: OK`, `/dev/vda1 77G 33G 44G 44% /`, `29 tests run: 29 passed, 0 skipped`.
- **Docs:** I grepped README.md, ci/self-hosted/README.md, the plan, CLAUDE.md and FOLLOWUPS for regtest, `needs` and side-by-side claims.

## r4 findings

| r4 | Status | Why |
|---|---|---|
| I-1 (CI red, VM disk full) | **Closed** | `needs: test` is restored, with a comment giving the cause and the exit condition. The CI thread cleaned the VM. CI is green on 1d780e1 (per the brief) and on HEAD 257e874 (run 36812790425, regtest 29/29). The `df -h` step makes the next shortage visible, and FOLLOWUPS `mr-ci-regtest-needs-test` tracks removing the stopgap. |
| m-1 (unchecked tarball cached; check and extract are separate reads) | **Closed** | On download, the tarball lands in the run's own directory and is checked there. It reaches the cache only after `sha256sum -c` passes, via `cp` to `.part` then `mv`, so a bad download never enters the cache. On a cache hit, the tarball is copied into the run's directory (a `mktemp -d` under `RUNNER_TEMP`, mode 0700), and that copy is the one checked and extracted. A change to the cache after the copy cannot run. What remains is a writer with the same UID changing the private copy between check and extract, the same accepted threat class as r3 m-1. |
| n-1 (no `df`) | **Closed** | `- run: df -h / "$RUNNER_TEMP"` sits before `run.sh`, and it shows in the HEAD log. The harness panic now carries bitcoind's stderr and the tail of debug.log (verified by stub, per the brief). |
| n-2 (extract left behind off a runner) | **Closed**, but the fix brings in m-1 below | Off a runner there is one fixed `$cache/run`, emptied each run, so the leftover is bounded at one extract. |

## Critical

None. Every path to a binary goes through `sha256sum -c` on the exact bytes that `tar` extracts. A failed download, check, `cp` or `tar` exits non-zero under `set -euo pipefail` with nothing on stdout, and only a checked tarball is ever cached.

## Important

None.

The lens questions were checked and none produced a finding:

- **Pipe blocking:** a full stderr pipe cannot plausibly block a running node. With `-printtoconsole=0`, Core writes to stderr only through its init and abort message boxes. A full wallet, mining and send session wrote 0 bytes, far below the 64 KiB pipe buffer. The pipe stays open in `Core.child.stderr` for the node's life and is dropped in `Drop` after `stop` and `kill`.
- **`start_failure` after kill and wait:** it is correct. The child is reaped first. Rust creates the pipe with `O_CLOEXEC`, so concurrently spawned nodes do not inherit the write end, and `read_to_string` reaches EOF at once. It runs before the attempt's `Drop` removes the datadir, so `regtest/debug.log` is still there. `wait_ready` returns `false` on an early exit via `try_wait`, so a node that dies fast is reported fast.
- **`needs: test` versus the docs:** they are coherent. No doc claims that regtest runs beside `test`:
  - ci/self-hosted/README L57-59 says only that the Linux runner's jobs can run side by side across instances.
  - Plan L1772 names the job without stating an ordering.
  - Plan §6 step 6's "in parallel" is about vector generation.
  - The ci.yml comment, FOLLOWUPS `mr-ci-regtest-needs-test` and commit 1d780e1 agree on the cause (run 36811697783, 81.58 of 82.07 GB, about 68 GB a day of regrowth) and on the exit condition (the auto-clean thread reports).

## Minor

### m-1: off a runner, `rm -rf "$cache/run"` deletes a `run` directory in any directory the caller names

- **Where:** `ci/regtest/get-core.sh`, the `else` branch: `out=$cache/run; rm -rf "$out"`.
- **What:**
  - An explicit `CACHE_DIR` is used as given, with no `/bitcoin-core` appended, so the script removes `<that dir>/run` whatever it is.
  - Reproduced: given a directory holding `run/keep.txt`, one run deleted `keep.txt`.
  - With `/` as the argument, the command is `rm -rf //run`. As a non-root user that fails on root-owned entries but deletes whatever the user owns under `/run/user/$UID` (session sockets, the user bus).
  - `get-core.sh ~` or `get-core.sh ~/.cache` would take `~/run` or `~/.cache/run`.
  - An empty argument is safe: `${1:-…}` falls back to the default.
- **Why Minor:**
  - It does not weaken fail-closed or the hash check.
  - CI sets `RUNNER_TEMP` and passes no argument, so this branch never runs there.
  - `git grep` finds no other caller.
  - It needs an unusual explicit argument from a local user.
- **Fix:** do not delete a generically named path the script did not create. Any of these works:
  - Use `out=$(mktemp -d "$cache/bitcoin-core-run.XXXXXX")` and remove the previous `bitcoin-core-run.*` entries only by that prefix.
  - Name the fixed directory something unmistakably the script's own (`$cache/.get-core-run`).
  - Refuse a cache of `/`.

## Nit

### n-1: two local runs at once share `$cache/run`

Off a runner, a second concurrent invocation's `rm -rf` removes the binaries the first just printed. This is local only, and the outcome is a failure rather than a wrong binary, because whatever is extracted is still checked. The m-1 fix (`mktemp -d`) removes this too.

### n-2: `needs: test` also waits for `test (windows)`

`needs: test` names the whole matrix, so regtest waited for the Windows leg. On HEAD, regtest started at 04:01:10, about 2 minutes after `test (linux)` finished at 03:59:01. The serialisation only needs `test (linux)`. This is r3's Windows-coupling point, back with the stopgap. It costs time only, and it ends when `mr-ci-regtest-needs-test` drops `needs`. The FOLLOWUPS entry could mention it.

Secret handling: nothing found. The diff handles no key material.
