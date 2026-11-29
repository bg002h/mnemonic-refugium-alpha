# Whole-diff review r3: JF fix-list Minors and Nits, review r2 fold (Sonnet 5.5)

Scope: b0fe0c0..e426b8f (mnemonic-refugium) and toolkit e04b5bf (45-mr.md).
Reviewer model: Sonnet 5.5 (Minor-only re-check, per the owner's token rule).

Note from the orchestrating session: the reviewer ran out of disk before it could
write this file (stale test binaries had filled `target/debug/deps`; about 10 GB of
superseded binaries were removed afterwards). The text below is the reviewer's final
hand-back, persisted verbatim. Its own black-box probes (socket, 0555 folder, FIFO with
and without a reader, setpriv cases by hand) did NOT run; they are carried into the
r4 re-check.

---

VERDICT: GREEN (0 Critical, 0 Important, 0 Minor, 2 Nit), but my review was incomplete and NOTHING IS COMMITTED OR PUSHED. The report file was NOT written. Details below.

Why incomplete: after the suite, fmt and clippy had run, the box ran out of space. Bash failed ("session tasks tmpfs full, 0 MB free"), and the Write tool then failed with ENOSPC on the repo too. design/agent-reports/whole-diff-mr-JF-fixlist-minors-r3.md does not exist and no commit or push happened. Disk was 8.4 GB free on / at the start. I do not know what filled it. All my own output was under target/tmp/review-r3/, which holds suite.txt, plus a few empty probe files (a.txt, df*.txt, ls*.txt) that Bash/Write could not finish writing; I deleted nothing I had not created. Someone needs to free space, then either re-run me or write the report from the text below and commit it with the requested message and trailers.

Done and verified:
- `CARGO_INCREMENTAL=0 cargo test --locked --workspace --no-fail-fast`, run once and captured to /home/claude/mnemonic-refugium/target/tmp/review-r3/suite.txt: 102 result lines, 1,878 passed, 0 failed, 30 ignored, exit 0. This matches TRACE's fold paragraph.
- `cargo fmt --check` ok. `cargo clippy --locked --all-targets -- -D warnings` clean.
- All 5 new rows, the tightened `m12_export_flag_heir_file`, the source scan `m13a_fold_r5_single_writer_source_scan`, and the earlier heir rows (fifo_mode_kept, symlink_followed, refused_before_output, other_owner_refused) show `ok` in suite.txt by exact name. I read them with Grep; I did not re-run them one by one.
- All 5 new test names exist in TRACE with the exact function names.
- `/usr/bin/setpriv` exists and I ran as root, so `jfm_export_heir_file_unwritable_refused_before_output` took its setpriv branch (uid 65534), not the silent early return. It asserts the refusal text and an empty stdout, so it is not vacuous.

NOT done: my own black-box probes (a socket, a 0555 folder, a FIFO with and without a reader, the setpriv cases by hand). The verdict on those rests on reading the code and the rows' own assertions.

Findings (static review of b0fe0c0..e426b8f and toolkit e04b5bf):
- r2-M-1 fixed.
  - `heir_check` (export.rs ~L321-346) runs before the first `r.line` (call at L520), so every refusal precedes stdout.
  - A socket is `HeirKind::Socket` and is refused up front, naming the flag.
  - `heir_access` and `may_write` call `faccessat(AT_FDCWD, ..., AT_EACCESS)`.
  - A new file's folder is checked with W_OK|X_OK ("." for a bare name); an own file, FIFO or device is checked with W_OK.
  - Nothing is opened, so the FIFO reader is not disturbed.
  - Both implementer choices are sound: faccessat instead of a FIFO probe-open (a probe-open's close would give a waiting reader EOF), and no create in `heir_check` (a kept file would be left behind on every later refusal).
  - The `faccessat` and `fcntl` unsafe calls are sound: a NUL-terminated CString that outlives the call (an interior NUL becomes an Err), and a live fd from `&File`.
  - No regression found in own-file 0600 replace, FIFO mode kept, other-user refused or symlink followed.
  - The non-unix branch reads as compiling: `is_socket` is false off unix, `may_write` opens for write without truncating and skips folders, `blocking` is a no-op, and all `libc::` and `posix` uses are cfg(unix). I did not cross-compile.
- r2-N-1 fixed: `m12_export_heir.rs:48` asserts empty stdout.
- r2-N-2 fixed.
  - `HeirWriteError::{Refused, Io}` passes the plan's refusal unwrapped.
  - A Replace plan opens with O_NONBLOCK. A FIFO swapped in with no reader fails at once with ENXIO; with a reader it is classified Special and `blocking()` clears the flag before writing. A regular file is cleared before `set_len` and the write.
  - `jfm_write_heir_lost_race_unwrapped` ran both halves as root (the chown(4242) half and the timed FIFO half).
  - Off root, the other-user half is skipped silently by design, and E51 and TRACE say so.
- Source-scan allowlist: exactly 5 new spellings (faccessat call, `o.custom_flags(libc::O_NONBLOCK);`, the AsRawFd import, two fcntl calls). Other `libc::` and `AsRawFd` uses outside noecho.rs still trip it.
- Docs: E51 r2, TRACE, FOLLOWUPS and the manual sentence match the code.

## Critical
None.

## Important
None.

## Minor
None.

## Nit
- **r3-N-1:** the "folder the user cannot write" case in the unwritable row (jf_items.rs, the `ro` folder, ~L4440-4455) is a root-owned 0555 folder under a root-owned base. uid 65534 could not write it at any mode, so the row proves "refused before output" but does not pin the folder's mode. Repro: change `ro` to 0o777 while it stays root-owned; the row still passes. Fix: chown `ro` to 65534 and take write away with 0555, as the own-file case does. Also, the socket test path under CARGO_TARGET_TMPDIR (`heir_path("s.sock")`) must fit sun_path (108 bytes), so a deep checkout would make `bind` panic.
- **r3-N-2:** the source-scan allowlist is by spelling, not by place (m13a_fold_r5.rs:589-596). `o.custom_flags(libc::O_NONBLOCK);` and the fcntl spellings are admitted in any scanned file. This is how the scan already treats the geteuid entry, so it is not a regression. Optional fix: anchor each entry to export.rs.
