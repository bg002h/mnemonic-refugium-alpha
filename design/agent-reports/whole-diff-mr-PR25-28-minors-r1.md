# Re-check (Sonnet): spec PR 25 to 28 build, r1-r3 Minors fold (`fb96031..0a21ff8`)

Verdict: GREEN, 0C / 0I / 1M / 1N

Every claim in the fold checks out and r1 M-1, M-3, N-1, r2 M-1, N-2, N-3 and r3 M-1 to M-4 are closed. I found no Critical or Important issue. The tree is clean (`git status` empty; all mutations were reverted with `git checkout`).

## Critical
None.

## Important
None.

## Minor
**M-1 (new): the `process::Command` ban misses a brace-grouped import.**
- Location: `crates/mr-cli/tests/m13a_fold_r5.rs`, the `BANNED` entry `process::Command`.
- Scenario: `use std::process::{Command, Stdio};` squashes to `process::{Command,Stdio}`, which does not contain `process::Command`.
- I appended that import plus `Command::new("sh").stdout(Stdio::inherit())` to `member.rs`. `m13a_fold_r5_single_writer_source_scan` still passed.
- This is a drift-guard hole, consistent with the doc's "ordinary spellings only" caveat, and the doc already tells reviewers to catch deliberate respellings. The fix would be to ban `Command::new` or `{Command` as well. Not blocking.

## Nit
**N-1:** `m13a_fold_r5.rs` has a stale phrase in the `scan_bites` test. Its comment says "so it cannot write to stdout or stderr", which sounds like a proof, but the new honest doc comment says otherwise. Cosmetic only.

## What I checked

**1. Claims and mutants** (logs in `/home/claude/refugium-build/minors-r1-mut.txt` and `minors-r1-mut2.txt`)

Each mutant fails the intended row.
- C1 (`dup2` removed from `BANNED`): `scan_bites` fails.
- C3 (`/dev/tty` removed): `scan_bites` fails.
- C4 (`out.rs` allowed `dev/`): `scan_bites` fails.
- C5b (`noecho.rs` allowed every spelling): `scan_bites` fails.
- C9 (lines containing `//` dropped): `scan_bites` fails.
- D1 (recheck disabled in `write_heir`): `m12_write_heir_pipe_plan_refuses_non_pipe` fails.
- The `minors-mutation.log` `is_fifo=false` mutant, which I did not rerun, is credited to `m12_heir_kind_of_own_fifo` and `m12_heir_anon_pipe_fd_detected` there.

Count pins: each extra call in `export.rs` is caught by the matching pin.
- An extra `dup_fd(` call gives 7 against the pinned 6.
- An extra `PROC_SELF_FD` use gives 11 against 10.
- An extra `fd_access_mode(` call gives 4 against 3.
- An extra `PROC_SELF_FDINFO` use trips the `PROC_SELF_FD` pin (11 against 10), because that count includes the `PROC_SELF_FDINFO` uses.
- `std::process::Command::new("sh")` in `export.rs` is flagged as `process::Command`.
- A second `Command::new("mkfifo")` fails the "found exactly once" anchor assert.
- `process::Command` and `print!` in `member.rs` are each flagged.

**2. r2 M-1 security path** (`export.rs` `write_heir`, lines 568-585)
- Order on a `Pipe` plan: `dup_fd`, then `heir_kind_of_dup`, then the refusal. Nothing is opened by path, chmodded, truncated or written before the refusal.
- The `Pipe` arm never reaches `Replace`.
- The `plan == Replace` blocking step, the chmod and the truncate sit after the match, and the refusal returns before them. `replaced` is false for `AnonPipe`.
- The refusal text names `--heir-file` and quotes no value. The test checks content "keep\n" and mode 0644 are unchanged after the refusal.
- Test runs as root (uid 0):
  - `m12_export_heir` binary: 7 passed.
  - `jf_items`: 139 passed, including the heir rows.
  - `export::` unit tests: 9 passed.
  - `m13a_fold_r5`: 22 passed.
  - Captured in `minors-r1-a.txt` and `minors-r1-b.txt`.

**3. Bans on legitimate code**
- `noecho.rs`:
  - The scan reads the whole file text, not cfg-aware, so the Windows module is already covered. It passes.
  - Windows uses `GetStdHandle`, `STD_INPUT_HANDLE`, `windows_sys`, `GetConsoleMode`, `SetConsoleMode` and `SetConsoleCtrlHandler`. Only `GetStdHandle` and `windows_sys` need exceptions, and both are excepted.
  - `unsafe extern "system" fn` and `extern "C" fn` do not match the `... {` block bans.
  - It uses `libc::STDIN_FILENO`, which is not banned.
- `out.rs` keeps its streams and macros, and the negative rows prove it.
- The `export.rs` `mkfifo` and `cat` anchors are exact strings, each required exactly once. They do not permit any other spawn (checked above).

**4. Windows build**
- No Windows target is installed, so I reviewed by reading.
- The new `Pipe` arm uses only `HeirKind`, `dup_fd` (a non-Linux stub exists) and `heir_kind_of_dup` (compiled everywhere), and `?` converts `io::Error` to `HeirWriteError`.
- The `mkfifo` helper and the new tests are `cfg(unix)` or `cfg(linux)`, and every caller of the helper is under the same cfg, so there is no unused import or dead code.
- Clippy with `-D warnings` and `cargo fmt --check` are clean on Linux (`minors-r1-lint.txt`).

**5. TRACE and FOLLOWUPS**
- Row names `m12_heir_kind_of_own_fifo` and `m12_write_heir_pipe_plan_refuses_non_pipe` match the test functions exactly.
- My parse of the M12 phase column gives 147 at `fb96031` and 149 at `0a21ff8`, with P 24 to 25 and A 36 to 37. The table's M12 149 and Total 1,683 are consistent (I trusted the prior-total arithmetic).
- The 189-entry claim is verified from `fc96b4833`'s manifest diff: 189 lines lose `"Q1"`, 102 become `[]` and 87 keep Q35.
- FOLLOWUPS item (5):
  - The cited commits `95951f2`, `95b3651`, `5bd7708` and `6b83037` all exist.
  - The spec clauses it quotes ("as `open(2)` would check it…", "`/dev/stdout` behaves as its target…") exist at spec L12309 and L12321.
  - The N-3 description matches the code: `canonicalize(p.parent())` against `/proc/<pid>/fd` only.

**6. Gate evidence** (`/home/claude/refugium-build/minors-*.log`)
- `minors-test.log`: summing every `test result` line gives 2163 passed, 0 failed, 31 ignored. It was run with `cargo test`, not nextest.
- Fmt, clippy, doc, rustdoc and vendor-freshness all end `exit 0`.
- `minors-mutation.log` matches my reruns.

My own capture files are `/home/claude/refugium-build/minors-r1-{a,b,lint,mut,mut2}.txt`.
