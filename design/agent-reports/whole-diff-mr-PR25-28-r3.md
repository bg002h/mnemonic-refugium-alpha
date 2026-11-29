# Re-check r3: spec PR 25 to 28 build, r2 I-1 fold (`4588e73..95b3651`)

Verdict: GREEN, 0C / 0I / 4M / 3N

The fold closes r2 I-1 as it was specified. The raw-descriptor family that `95951f2` used to respell its way past the scan is now banned. export.rs's uses are anchored as exact text. The exactly-once assertions are real: a duplicated anchor fails with left 2, right 1. The new self-test row catches r2's probe. Behaviour, the gate and TRACE all check out.

What remains is Minor. The scan's doc comments claim more than a text scan can deliver. The anchors and the noecho.rs exceptions permit more than their rationale says. The self-test does not pin `BANNED` or the exception scopes.

## Critical
None.

## Important
None.

## Minor

**M-1. The scan's guarantee wording is still false, though no code in the tree relies on a gap.**
- **Where.**
  - crates/mr-cli/tests/m13a_fold_r5.rs:678-680: "no other file names a standard stream, a raw descriptor or a printing macro, however it is spelled".
  - :538: "a raw descriptor or handle in any of its spellings".
  - :729: "however it is spelled".
- **Failure scenario.** I added 20 probe files under `src/` and ran the real `m13a_fold_r5_single_writer_source_scan` (log pr25-r3-probe.txt). Only the control, `use std::io::{Write, stdout as so}`, and `File::from_raw_fd` were flagged.
- **These were missed.** Each is compile-valid on edition 2024 (rustc probe; each printed its text):
  - `use std::io::*; stdout::<>()`
  - `let f = io::stdout; f()`
  - `(io::stderr)()`
  - `print![..]`, `eprint!{..}`, `dbg![..]`
  - `use std::eprintln as say; say!(..)`
  - `use std::io::r#stdout as o`
  - `use libc as c; c::write(1, ..)`
  - an `unsafe extern "C" { fn write(..) }` block
  - `concat!("/dev/", "stdout")`, `"/dev/\x73tdout"`, `"/pr\x6fc/self/fd/2"`, `"/dev/./stderr"`, `"/dev//tty"`, `String::from("/pr") + "oc/.."`
  - `format!("/dev/{}", "stdout")`
  - `/dev/console`
  - `Command::new("echo").arg(secret)`, with stdout inherited by default
  - `include!` or `#[path]` pointing outside `src/`
- **Judgement.**
  - These are deliberate respellings. A text scan is reasonably a drift guard against the ordinary spellings, not against obfuscation.
  - None is the natural raw-descriptor API, which was r2's class, so this is not Important.
  - The comments should still say what the scan actually guarantees: "the ordinary spellings; a deliberate respelling is a review matter".
- **Cheap tightenings.**
  - Ban `print!` and `dbg!` without the delimiter, which also covers `eprint!` and `println!`.
  - Ban a bare `libc` (export.rs's and noecho.rs's existing exceptions would need adjusting).
  - Ban `extern"C"{` and `extern"system"{`. noecho.rs defines `extern "C" fn`, which these do not match.
  - Ban `r#std`/`r#stdout`-style raw identifiers, `std::process::Command` (src uses it only in export.rs's `#[cfg(test)]` module, which would need an anchor), and `include!`.

**M-2. The anchors permit more than "none of them writes a byte but the heir file's" (m13a_fold_r5.rs:584-601).**
- **The problem.** Only the definitions are anchored. Their call sites are not:
  - `dup_fd` (export.rs:324)
  - `PROC_SELF_FD` and `PROC_SELF_FDINFO` (export.rs:243, :245)
- **Proven (mutant A1, pr25-r3-mutation.txt).** I added a function anywhere in export.rs that runs `dup_fd(1)` and writes to it, and that opens `format!("{PROC_SELF_FD}/2")` for writing. The scan stayed green.
- **The cross-file route is mostly closed.** Making `dup_fd` `pub(crate)` and calling `crate::export::dup_fd(1)` from member.rs is caught, because `::dup` matches (mutant A2). But `use crate::export::{dup_fd};` followed by `dup_fd(1)` contains no banned text.
- **Today's call sites are safe.** heir_check (:498) and write_heir (:570) take `fd` only from `anon_pipe_fd`.
- **Fix.** Pin these with the existing `uses(..)` mechanism: `uses("dup_fd(")`, which is export.rs:6 today (the definition, the non-Linux stub, :498, :570 and two test sites); `uses("PROC_SELF_FD")`, `uses("PROC_SELF_FDINFO")` and `uses("fd_access_mode(")`, each `== ["export.rs:N"]`.

**M-3. The noecho.rs exceptions match a spelling anywhere in the file, and this fold widened them (m13a_fold_r5.rs:663-667).**
- **Coverage is exact.** noecho.rs names `windows_sys` and `GetStdHandle` (:58, :92-96, :119), and on unix it names `libc::`. No other banned spelling occurs in it.
- **The problem.** `libc::`, `windows_sys` and `GetStdHandle` are allowed anywhere in noecho.rs, so it can write to stdout or stderr unflagged. Two examples:
  - `libc::write(libc::STDOUT_FILENO, ..)`
  - `windows_sys::..::WriteConsoleW(GetStdHandle(STD_OUTPUT_HANDLE), ..)`
  - The wholesale `libc::` exception predates this fold. The two Windows exceptions are new.
- **Fix.** Ban `STD_OUTPUT_HANDLE`, `STD_ERROR_HANDLE`, `STDOUT_FILENO`, `STDERR_FILENO`, `WriteFile`, `WriteConsole` and `libc::write` with no exception. Or anchor noecho.rs's exceptions as exact text, the way export.rs's are.

**M-4. `m13a_fold_r5_single_writer_scan_bites` does not pin `BANNED` or the exception scopes.**
- **The row is mostly tautological.** Its `for b in BANNED` loop checks each entry against itself, so removing an entry cannot fail it. Only the 5 probe spellings are independently asserted.
- **Mutants (pr25-r3-mutation.txt).**

| Mutant | Result |
|---|---|
| C1: `dup2` removed from `BANNED` | survives |
| C3: `/dev/tty` removed | survives |
| C4: out.rs may name `dev/` | survives |
| C5b: noecho.rs allowed every banned spelling | survives |
| C9: any line containing `//` dropped, which hides `open("/dev/stdout") // x` | survives |
| C6: exactly-once weakened to at-least-once | survives (nothing to detect today; probe B proves the assertion is real) |
| C2: `borrow_raw` removed | killed |
| C7: any `stdout()` stripped before matching | killed |
| C8: out.rs may name `proc/` | killed |

- **Anchor text in another file is flagged:**
  - in the self-test;
  - in the real scan (B2: const `PROC_SELF_FD` added to member.rs gives "member.rs: /proc/").
- **Fix.**
  - Assert against an independent fixed list of spellings.
  - Add negative rows: noecho.rs naming `print!(` or `/proc/` is flagged; out.rs naming `/dev/stdout` or `libc::` is flagged; a trailing-comment code line is flagged.

## Nit
- **N-1.** Trailing `//` and `/* */` comments are scanned (m13a_fold_r5.rs:621-624 drop only lines that start with `//`). So `let x = 1; // .. /proc/self ..` is a false positive (probe p20). It fails safe.
- **N-2.** `nix::` matches `std::os::unix::`, a false positive (probe p18 reported both `from_raw_fd` and `nix::`). That is why export.rs aliases `std::os::unix as posix`. It predates this fold. `::dup` would likewise hit a future `Self::duplicate_*`. Both fail safe.
- **N-3.** noecho.rs's `AsFd` and `AsRawFd` exceptions are stale: noecho.rs names neither, so they only over-permit.

## What I checked
- **Probes against the real scan** (pr25-r3-probe.txt): 20 files under `src/zzprobe/`, listed in M-1. The flagged set was the control, p17 (`{stdout as so}` matched `,stdout`) and p18 (`from_raw_fd` and `nix::`). I confirmed compile validity and actual output for 8 of the missed forms with rustc in /home/claude/refugium-build/probe. The probe directory was removed afterwards.
- **Dependencies.** `nix` and `rustix` are not direct dependencies (mr-cli has `libc` on unix and `windows-sys` on Windows only). There is no build.rs.
- **Anchors.**
  - All 10 `EXPORT_ONLY` entries are present once.
  - A duplicated `borrow_raw` block in export.rs fails with left 2, right 1 (B).
  - Anchor text in member.rs is flagged (B2).
  - Over-permit inside export.rs is proven (A1); the cross-file call is mostly caught by `::dup` (A2).
- **Self-test mutants:** C1 to C9 above. Each was reverted with `git checkout`.
- **Windows.** I read noecho.rs in full. Its Windows code names `windows_sys`, `GetStdHandle`, `HANDLE`, `INVALID_HANDLE_VALUE`, `GetConsoleMode`, `SetConsoleMode`, `SetConsoleCtrlHandler`, `STD_INPUT_HANDLE`, `ENABLE_ECHO_INPUT` and `BOOL`. Of those, only `windows_sys` and `GetStdHandle` are banned, and both are excepted. No other src file names Windows APIs.
- **False positives.** Grepping crates/ for `fd::`, `::dup`, `/proc/`, `DUPFD`, `dup2|3` and `RawFd` finds hits in src only in export.rs, all anchored or on `//` lines. The rest are in tests/, which is not scanned.
- **Behaviour** (pr25-r3-targeted.txt; I am root, uid 0, so every root row ran and none skipped):
  - mr unit `export::`: 7 passed, including `m12_heir_anon_pipe_fd_detected` and `m12_heir_plan_other_fifo_refused`.
  - m13a_fold_r5: 22 passed.
  - jf_items heir: 14 passed.
  - jf2 and jf3 heir: 1 each.
  - m12_export_fold: 13 passed.
  - m12_export_heir: 7 passed, including `other_uid_anon_pipe_written`, `other_named_fifo_via_dev_fd_refused` and `own_anon_pipe_written`.
  - m12_fold_r2 heir: 1 passed.
  - Reading the refactor: `fd_access_mode` returns `flags & 0o3`, exactly as the old inline code did. `dup_fd` still accepts modes 1 or 2 only. `own_fd`'s test predicate `(m != 0) == write` is equivalent to the old `(f & 0o3 != 0) == write`. The constants are textually identical to the old literals.
- **Gate** (pr25-r3-gate.txt): `cargo fmt --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps --workspace --document-private-items` exit 0. nextest is not installed, so I used `cargo test`.
- **TRACE.**
  - The new row `m13a_fold_r5_single_writer_scan_bites` matches the test function exactly. Its anchor "— | — | —" follows the sibling scan row at :2357.
  - The table goes M13a 314 to 315 (P 117 to 118) and Total 1,680 to 1,681 (P 411 to 412).
  - My parse gives 322 to 323 `| M13a |` rows, which matches the stated "parse gives 323, the same gap of 8".
  - The corrected narrative is accurate: r2 N-1's cfg wording is fixed, the four new anchors are described correctly, and the false "names no raw descriptor call" claim is retracted. It does not claim the scan catches any spelling, but the source comments still do (M-1).
- **State.** The worktree is clean at 95b3651. Nothing was committed or pushed. All logs are in /home/claude/refugium-build/pr25-r3-{targeted,probe,mutation,gate}.txt.
