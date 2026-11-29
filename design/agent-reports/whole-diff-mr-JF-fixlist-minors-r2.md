# Whole-diff review: JF fix-list Minors and Nits (r2)

Range: the r1 fold, `a789ef6..3d4df36`: RED `60917fb`, GREEN `f2c6f7a`,
docs `3d4df36`, plus toolkit `70f6c1e`
(`docs/manual/src/40-cli-reference/45-mr.md`). HEAD at review time was
`6a050a3` (a FOLLOWUPS-only commit on top). Reviewer: independent
adversarial reviewer, run as root in the shared checkout. No source was
edited.

## Verdict

**GREEN: 0 Critical, 0 Important, 1 Minor, 2 Nit.**

**Suite.** `cargo test --locked --workspace --no-fail-fast` was run once
at HEAD (nextest is not installed on this box) and captured to the
scratchpad: **1,873 passed, 0 failed, 30 ignored**, exit 0. This matches
TRACE's fold paragraph.

All 10 rows the fold adds or tightens ran by exact name and passed, 10
of 10:

- the six new rows: `jfm_export_heir_file_fifo_mode_kept`, `jfm_export_heir_file_symlink_followed`, `jfm_export_heir_file_refused_before_output`, `jfm_heir_plan_other_owner_refused`, `jfn_round_remedy_capitals`, `jfn_units_bad_md1_names_units`;
- the four tightened rows: `jfm_repair_unquoted_groups_named`, `jfm_export_epochs_clamped_said`, `jfm_msg_compromised_member_names_for_spend`, `jfn_upgrade_word1_at_i`.

`cargo fmt --check` and `cargo clippy --locked --all-targets -D warnings`
are clean. No file the fold touched has a CR, in this repo or in the
toolkit's `45-mr.md`. The m14 Core rows were not run.

**Safety.** Every probe was made inside the scratchpad, or in a
`/tmp/mr-r2-probe-nobody` folder that uid 65534 created for itself and
that was removed afterwards. No system path was given to `mr`, and
nothing outside the scratchpad was chmod'ed or chown'ed. `/dev/null` is
still `crw-rw-rw-`.

## (1) r1-I-1: fixed

These probes use the real `export` command line that
`jfm_export_heir_file_symlink_followed` runs, captured with strace.

| Case | Who runs `mr` | Result |
|---|---|---|
| New file | root, umask 022 | 0600, exit 0, not said "replacing" |
| New file | root, umask 0277 | 0400 (umask only narrows), written in full, since the fd was opened for writing |
| New file | uid 65534 | 0600, owned by nobody |
| Own regular file, mode 0644 | root | 0600, replaced, "replacing the file that was there" |
| Own file, mode 0400 | uid 65534 | refused before any stdout (Permission denied), content kept |
| Another user's file, 0666, uid 4242 | root | refused before any stdout, naming the flag; content and mode kept |
| Symlink to that file | root | same as the row above |
| FIFO, mode 0644, with a reader | root | written through; mode kept; not said "replacing"; the reader got the heir text |
| FIFO with no reader | root | blocks before any output, as a shell's `>` does; the FIFO is not opened early and is never truncated or chmod'ed |
| Own char-device node (`mknod c 1 3` in the scratchpad), mode 0644 | root | written through, mode kept |
| Folder; symlink to a folder; dangling link; missing folder; symlink loop (ELOOP); a parent that is a file (ENOTDIR) | root | each refused before any stdout, exit 1. The dangling link's target is not created. |

**TOCTOU.**
- **Create** uses `create_new` (O_CREAT|O_EXCL), which never follows a link planted after the check. A race fails with EEXIST.
- **Replace / WriteThrough** opens without O_TRUNC and then classifies the *opened* file again (`f.metadata()` is fstat), so a swap after the check cannot make `mr` truncate or chmod another user's file or a device. O_NOFOLLOW is not needed: following the link is the owner's chosen behaviour, and the decision is made on the opened inode.
- A hard link to another user's inode is refused, because the owner check is on the inode.

**`unsafe { libc::geteuid() }`.**
- `libc` is already a `[target.'cfg(unix)'.dependencies]` entry, so no vendor change was needed.
- The call and its non-unix twin are `#[cfg]`-gated.
- The source-scan exception in `m13a_fold_r5.rs` (L581-583) removes exactly the squashed string `unsafe{libc::geteuid()}`. Any other `libc::` in a non-`noecho` file still trips the scan.

**Windows.** This was read, not cross-compiled (no Windows target is
installed). Every unix-only use is gated: `owner()`, `effective_user()`,
the `mode`/`PermissionsExt` blocks and the `posix` alias. Off unix,
`owner = euid = 0`, so every regular file is "own" (Replace), and
`set_len` and `create_new` are portable. No import becomes unused off
unix.

## (2) The other r1 findings: fixed

- **r1-M-1:** `check_not_split` returns `GroupsSplit` only when every later non-`mr1` argument is at most `GROUP_MAX` (12) characters. The CLI hint (`common.rs:431`) now uses the same constant. The row covers both `repair` and `decode` with a full-length `nr1…`.
  - **The m8 vector is correct:** `m8_chunk_vec_md_hrp_refused`'s `repair.refusal` is again "string 1: the string does not start with the prefix mr1". That is byte-identical to the text before E51 (checked against the vector's history at `255298e`). Chunk 1 is a full md1 string, so it is longer than 12 characters and is refused as that string.
- **r1-M-2:** the Secrets row of the manual now reads "refused by every verb but `units`, which reads an md1 card (below)".
- **r1-M-3:** the start-past-the-end check moved ahead of the card loop and runs over every card in `runs`. It names "card N" when there are several. The row pins an empty stdout.
- **r1-N-1:** one extra colliding seat is now singular ("seat … collides").
- **r1-N-2:** `Numbering::line` merges the typed number into a following parenthesis. Other seat-plus-parenthesis texts that pass through `nb.line` also read well, for example `plates.rs:482`, `kits.rs:657/660` and `error.rs:987`: "@1 (typed @0, seed 2)". A seat with no mapping, for example "has no seat @3 (its seats are …)", is left as it is.
- **r1-N-3:** `--round @j=R`, `--word1 @j=WORD` and `@i=WORD` are in capitals. No backquoted remedy fragment still has `@j=<…>`. What remains in `<…>` are statements of a value's form, which the amended rule names.
- **r1-N-4:** `units` maps the md1 reader's refusal to "`units` can read".
- **r1-N-5:** the row now runs `member --compromised` and asserts the line on stderr and an empty stdout.

## (3) No regression

- **Changed rows are not weakened:**
  - `m13a_*` pins follow the new texts exactly.
  - The m8 vector is the restored text.
  - `jfm_export_epochs_clamped_said` gained an assertion.
- **Allowlist (E47):**
  - Every new refusal names the path by its flag, never by the path itself.
  - `io::Error`'s Display carries no path.
  - The new epoch refusal quotes only the number the user gave and the card's number.
- **Bookkeeping:** TRACE's "6 new and 5 reworded" is right: five table rows are rewritten, of which four are tightened rows plus the renamed heir row. E51's commit list is consistent.

## Findings

### r2-M-1 (Minor): an unwritable folder, an unwritable FIFO or device, and a socket still fail after the whole export has printed

`crates/mr-cli/src/export.rs`: `heir_check` (about L223-260), whose doc
comment says "a path the user cannot write, fails here and not after
the whole export has printed". The `HeirPlan::Create` arm checks only
that the folder exists. The `WriteThrough` arm checks nothing.
`HeirKind::Special` includes sockets.

**Reproduced** (exit 1, with 47 stdout lines printed first, then
`mr: cannot write the heir file (`--heir-file`): …`):
- as uid 65534, a new file in its own 0555 folder (EACCES);
- as uid 65534, a new file in a root-owned 0755 folder (the repo root; nothing was created);
- as uid 65534, its own FIFO at mode 0444 (EACCES);
- as root, a Unix socket in the scratchpad (ENXIO, os error 6).

Nothing is damaged: no chmod and no truncation, and the run still
refuses. But the behaviour contradicts three texts:
- the doc comment above;
- the manual ("The path is checked before anything is printed: … a file you cannot write … refused");
- E51 r1-I-1's "a FIFO, a device or a socket: written to as it is". A socket can never be written by `open(2)`.

**Fix:**
- **Sockets:** split them out of `Special` (`FileTypeExt::is_socket`) and refuse them up front, naming the flag.
- **Create:** test that the folder is writable. One way is `faccessat(dir, W_OK|X_OK, AT_EACCESS)`, admitted through the source scan like `geteuid`. Another is to do the `create_new` + 0600 open in `heir_check` and keep the `File` for the run, removing it if the run later refuses.
- **WriteThrough:**
  - for a FIFO, probe-open it `O_WRONLY|O_NONBLOCK`: EACCES is a refusal; ENXIO (no reader yet) is fine and does not consume a reader;
  - for a device, use `access(W_OK)` with AT_EACCESS.
- **Rows:** add a unit row for the socket kind. Add CLI rows that run when the test is not root, or are dropped to uid 65534 with `setpriv` when it is.
- **Or, if the late failure is accepted:** narrow the doc comment, the manual and E51 to what is checked.

### r2-N-1 (Nit): the missing-folder case is not pinned "before any output"

E51 r1-I-1 cites `m12_export_flag_heir_file` for the missing-folder
refusal "before any output". That row (`m12_export_heir.rs:44-48`) checks
only exit 1 and "cannot write the heir file". The probe shows stdout is
empty today, but nothing pins it.

**Fix:** add `assert!(out(&o).is_empty())`, or its local equivalent, to
that row.

### r2-N-2 (Nit): a lost race reads oddly

`export.rs` `write_heir`, the re-check after `open`. If the path changes
between the check and the write to another user's file, the refusal is
wrapped twice: "cannot write the heir file (`--heir-file`): the
`--heir-file` path is a file of another user: …".

A related case: a FIFO swapped in where a regular file was planned is
opened without O_NONBLOCK and blocks. Both need a race, and neither
damages anything.

**Fix (optional):** return the plan's refusal unwrapped (a typed error,
not `io::Error::other`). Open a `Replace` plan with O_NONBLOCK, then
clear it with `fcntl` once the file is classified as regular.
