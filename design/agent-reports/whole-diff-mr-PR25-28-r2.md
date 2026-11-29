# Re-check r2: spec PR 25 to 28 build, r1 I-1 fold and M-2 (`1291b33..e075985`)

Verdict: RED, 0C / 1I / 1M / 3N

The I-1 fold is complete, and the M-2 behaviour is correct against every attack I tried. The RED comes from one thing: the build gets past the single-writer source scan by using spellings the scan does not ban. The scan still passes, so its guarantee no longer holds.

## Critical
None.

## Important
**I-1. The M-2 GREEN fix (`95951f2`) avoids the single-writer source scan by respelling the code. The scan now misses a raw-descriptor write to stdout or stderr from any file.**
- **Where.**
  - crates/mr-cli/src/export.rs:316-317: `unsafe { std::os::fd::BorrowedFd::borrow_raw(fd) }` then `try_clone_to_owned()` into a `File`.
  - export.rs:284 and :300: `/proc/self/fd/{fd}` and `/proc/self/fdinfo/{fd}`.
  - The scan's banned list is at crates/mr-cli/tests/m13a_fold_r5.rs:536-563.
- **The scan's own claim.** It says "no other file names a standard stream, a raw descriptor or a printing macro, however it is spelled". It bans `from_raw_fd`, `AsRawFd`, `libc::` and `/dev/fd`.
  - `BorrowedFd::borrow_raw` is a raw-descriptor call.
  - `/proc/self/fd` is the same namespace as `/dev/fd`.
  - Neither is banned. The scan already has the right mechanism for heir-file exceptions: the `export_only` exact-text anchors, each with a rationale. That was bypassed.
  - The first GREEN (`5bd7708`) used `libc::fcntl` and `from_raw_fd`, and the scan caught it. The fix commit's subject is "keep export.rs free of raw descriptor calls". TRACE:4390 says "`export.rs` still names no raw descriptor call for the single-writer source scan". Both statements are false.
- **Failure scenario, proven.** I appended a function to member.rs that writes through `BorrowedFd::borrow_raw(1)` and opens `/proc/self/fd/2`. `m13a_fold_r5_single_writer_source_scan` still passed (log pr25-r2-scanprobe.txt; reverted afterwards).
  - A later change could therefore print secret-derived text to stdout from any verb, bypassing E47's allowlist, and this guard would not catch it.
  - There is no live leak today: the heir bytes are the descriptor set, sent to a path the user chose.
- **Fix.**
  - Add `borrow_raw`, `BorrowedFd`, `OwnedFd`, `try_clone_to_owned` and `/proc/self/fd` to `banned`. Better still, ban `/proc/` outright.
  - Anchor export.rs's exact texts in `export_only`, with the usual "one occurrence" assertion and a rationale.
  - The export.rs unit test module uses `OwnedFd::from(...)` and `/proc/self/fd`. Those need anchors too, or a non-scanned helper.
  - Correct TRACE:4390 and the commit narrative in the next docs commit.

## Minor
**M-1. The post-open recheck on the `Pipe` route has no test. Dropping it (mutant D1) survives every row, root or not.**
- **Where.** export.rs:548-563. `heir_kind_of_dup` re-plans whatever kind the duplicate has.
- **Mutant D1.** I replaced `heir_kind_of_dup(&f, fd)?` with `HeirKind::AnonPipe { fd }`. All export unit rows and all `jf_items` heir rows pass, both as root and as uid 999.
- **Design gap behind it.** On a `Pipe` plan, a duplicate that is now a regular file of the user's own would be re-planned as `Replace`. The code would then chmod it to 0600 and truncate it (`replaced` = true).
- **Reachability.** Only `mr` itself can change its own fd between `heir_check` and `write_heir`, so this is not reachable today. That is why it is Minor.
- **Fix.**
  - On a `Pipe` plan, accept only `HeirKind::AnonPipe`. Refuse anything else; never re-plan to `Replace`.
  - Add a unit row that calls `write_heir(path, HeirPlan::Pipe { fd })` with `fd` on a non-pipe (a regular file, or a named FIFO). This needs no root.

## Nit
- **N-1.** The TRACE build log at :4405 says "the `/proc` code is cfg'd to Linux, the duplicate to unix". After `95951f2`, `dup_fd` is `#[cfg(target_os = "linux")]`.
- **N-2. FOLLOWUPS `mr-spec-pr25-28-build-residuals` item (5).** It is accurate in substance: the ruling, the four path forms, a named FIFO still refused via a link or `/dev/fd`, Linux only, and the manual at 6422e64. Two gaps:
  - It names only `5bd7708` as the build. The implementation that ships is `95951f2`.
  - It does not say that the spec fold must also amend two clauses: "its write access checked as `open(2)` would check it for the effective user" (the anonymous-pipe route checks the fd's access mode instead) and "`/dev/stdout` behaves as its target … the user's own pipe" (spec L12308-12322).
- **N-3. `/proc/thread-self/fd/N` on another user's anonymous pipe is still refused.** The parent check compares against `/proc/<pid>/fd` only, so that spelling falls back to the FIFO rule. This is conservative and not covered by the manual's list. Harmless.

## What I checked

**I-1 fold (`098e993`).**
- `run_pasted` and the new `m11_member_for_spend_recipe_canonical_strings_paste` are `#[cfg(unix)]`.
- The cross-platform `m11_member_for_spend_recipe_canonical_strings` keeps the canonical-string prefix assertion through `recipe_member_commands`. That function and `printed_member_command` are used by the portable test, so they are not dead on Windows. `use std::process::Output` is still used.
- Across `git diff 407f95e e075985 -- crates`, every spawn of a shell or unix tool (`sh`, `mkfifo`, `mknod`, `cat`, `setpriv`), and every `std::os::unix`, `libc` or `/proc` use, is inside a `#[cfg(unix)]` or `#[cfg(target_os = "linux")]` item.
- In export.rs, the non-Linux stubs exist for `anon_pipe_fd` and `dup_fd`. `anon_pipe_inode` and `own_fd` are used only under linux cfg. `heir_kind_of_dup` consumes `fd` off Linux (`let _ = fd`). `HeirKind::AnonPipe` and `HeirPlan::Pipe` are built and read on every target. I found no dead-code or unused-import hazard by inspection; there is no Windows target here (only x86_64-unknown-linux-gnu).

**M-2 attacks**, run against the real binary as root (it runs `heir_check` before card parsing, so a bogus card shows which way the heir decision went):

| Path given | Outcome |
|---|---|
| `/dev/stdout` on an own pipe | accepted |
| `/dev/stdout` when root's pipe is used by `mr` as uid 65534 | accepted (the ruling) |
| `/dev/stdin` on a read-only pipe | refused: "the descriptor is not open for writing" |
| `/proc/<otherpid>/fd/1` on uid 65534's anonymous pipe | refused as "a file of another user" (the parent `/proc/<pid>/fd` is not ours, so metadata decides) |
| a user symlink to that `/proc/<otherpid>/fd/1` | refused the same way |
| `3>other_fifo` (`/dev/fd/3`) | refused: covered by the root row, and the unit row asserts `None` for a named FIFO through `/proc/self/fd` |
| forged link to the text `pipe:[1]` | `None` (unit row) |
| sockets (`socket:[…]` link) | still refused through metadata |
| the user's own named FIFO | still written through (the `jfm` rows pass) |

- **TOCTOU.** On the `Pipe` route nothing is reopened by path: the fd is duplicated and `fstat`-classified against the inode in its own `pipe:[ino]` link before any byte is written. Other routes classify by metadata only. Residual: see M-1.
- **No /proc.** `canonicalize("/proc/self/fd")` fails, so `anon_pipe_fd` returns `None`. `/dev/stdout` then dangles, and the run refuses it as a link to nothing. That was established by reading the code: my `unshare` with `umount /proc` probe was blocked by a sandbox check, so it was not run.

**Mutation tests** (log pr25-r2-mutation.txt). Each mutant was restored with `git checkout`, and I rebuilt the binaries afterwards.

| Mutant | Rows that fail | Survives on non-root CI? |
|---|---|---|
| A: `anon_pipe_fd` always `None` | `m12_heir_anon_pipe_fd_detected`, plus root-only `..._other_uid_anon_pipe_written` | No (the unit row runs everywhere) |
| B: any `/proc/self/fd` link accepted | unit row, plus root-only `..._other_named_fifo_via_dev_fd_refused` | No |
| C: write-mode check dropped | unit row only | No |
| D1: post-open recheck dropped (kind forced to `AnonPipe`) | none | Yes, survives root and non-root (M-1) |
| D2: inode match dropped (any FIFO is `AnonPipe`) | unit row | No |

- Under mutant B, the root row fails only on its "nothing printed" assertion. The recheck still refused the write, so nothing reached the FIFO.

**Non-root runs** (setpriv uid 999; pr25-r2-nonroot*.txt). The three root-gated rows print their skip message and pass. `setpriv` absence is handled (`--version` probe, then skip). The unit row passes.
- An environment-only artifact: a root-owned `target/tmp/mr-cli-unit/anon-pipe` left by a mutant run made the non-root run hit EEXIST. I removed it; on a clean tree it passes.

**Spec.** L12308-12341: the heir-file text still refuses another user's FIFO "root included". The ruling exempts anonymous pipes. That is not in the spec yet and is recorded in FOLLOWUPS (5) (see N-2).

**Manual.** mnemonic-toolkit 6422e64 `45-mr.md` L1552-1560 matches the code: Linux only, the four path forms, a named FIFO via `/dev/fd` follows the FIFO rule, off Linux refused. Its "cannot write" clause covers the read-only fd case.

**TRACE.**
- The 5 new row names match the tests exactly.
- The anchors are real text: L12324 "user's regular file or FIFO, root included, since a FIFO another", and L12692.
- My parse gives M12 143→147 (P 24→25, A 33→36) and M11 246→247. Overall the delta is +5, matching the table's Total of 1675→1680.
- The pre-existing gap in absolute parse totals is out of scope.

**Gate.**
- The `/home/claude/refugium-build/m2-gate2-*` logs exist (17:19, after HEAD's 17:09 commit). `tests` sums to 2160 passed / 0 failed / 31 ignored over 107 result lines; fmt is empty; clippy finished clean; rustdoc and doc are ok; vendor-freshness is OK (md-codec 433, miniscript 98).
- My own runs: the targeted bins (mr unit `export::`, `jf_items` heir, `m11_member` recipe, the m13a scan) all pass (pr25-r2-targeted.txt). `cargo fmt --check` and `cargo clippy --locked --all-targets -D warnings` exit 0 (pr25-r2-lint.txt).
- `cargo-nextest` is not installed here, so I used `cargo test`.

**State.** Both repos are clean: no commits, no pushes. All logs are in /home/claude/refugium-build/pr25-r2-*.txt.
