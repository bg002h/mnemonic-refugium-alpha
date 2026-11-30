# Whole-diff adversarial review: `--seeds-file` (errata E106), HEAD 9211a81

Reviewer: independent execution review (opus). Base origin/master 25051a06.
Scope: crates/mr-cli/src/{common.rs,lib.rs,seat.rs}, tests/fix_seeds_file.rs,
E106 and TRACE "FIX seeds file". What was already checked by machine was not
re-checked: the 21 tests, clippy, fmt, trace-quote and trace-runs.
Manual probes ran on the built `target/debug/mr` (as uid 0): `/dev/null` was
refused as "not a file" without being opened; a symlink to an own 0600 file
was followed and read; `/proc/self/environ` (0400, own, regular) was read.
Each of these is correct under E106.

**Verdict: 0 Critical, 1 Important (process, not code), 6 Minor.**

## Verified clean (no finding)

- **Capacity, `joined`** (common.rs:1120). For each file, `join_seed_lines` adds
  at most the file's bytes minus (N−1) dropped `\n` plus N commas, so at most
  bytes+1, which is at most 65,537. The BOM strip, the CR trim and the
  `split_at_empty_line` cut only shrink this. The total stays within
  `files.len()*(65,537)`, so the String never reallocates.
- **`read_to_end` on `Take`** (common.rs:1129). The capacity is 65,600 and the
  `take` limit is 65,537. The generic `default_read_to_end` does its 32-byte
  stack probe only when spare capacity is under 32 bytes, or when
  len == cap == start_cap. Neither can happen, so the Vec does not grow and no
  stack copy of a seed is made. `Zeroizing<Vec<u8>>` scrubs the full capacity.
  `from_utf8` and the slicing make no copies.
- **`values`** is empty on entry (`conflicts_with`). The `zeroize()` already
  clears it, so the `clear()` after it is redundant but harmless. The push
  allocates only String headers.
- **No echo.** Errors print `e.kind()` only (common.rs:1081) and never the
  path. `Debug` prints a count (seat.rs:94). There is no panic path. An early
  return drops `joined` and `bytes`, and both are zeroized.
- **cfg.** `O_NOCTTY` exists in libc for Apple targets. The non-unix arms
  compile by inspection: `k` and `meta` are still used, `SEEDS_FILE_NO_MODES`
  is used, and the unix-only imports sit inside `#[cfg(unix)]` blocks. I see no
  unused-item warning under `-D warnings`.
- **Grammar.** CRLF, whitespace-only lines, a final line with no newline,
  leading blanks, and a BOM followed by blanks all behave as E106 states. The
  extra `trim_end_matches('\r')` added to `ask_seeds` changes nothing, because
  `ask_until_empty` already strips `[\n\r]` at the end of a line.
  Leading blanks diverge from the prompt: the prompt stops at a leading blank
  line, while the file skips it. E106 prescribes this, so it is not a defect.
- **The `left` path** (lib.rs:1101). The seeds become `["-"]`, which is exactly
  the `--seeds -` run's value in each refusal case (`create --root x`,
  `--passphrase root…`, and `verify --passphrase`, which verify.rs:65 refuses
  with exit 2). No library call receives a different value than before.
  `fix_seeds_file_left_unread` would catch a missing `["-"]`, because the
  output would differ.

## Important

**I-1. The manual lockstep and `ci/toolkit-manual.rev` are not in the commit.**
CLAUDE.md requires a PR that changes `mr` flags to update the toolkit's
`45-mr.md` and to bump the pin. CI's `manual-mr` lint ("every flag in its
verb's section", ci.yml:369) will fail on `--seeds-file` for all six verbs
against pin 2634d7a. FIX_seeds_file_flag.md:168-171 lists this as a later
step, so the commit is not mergeable until:
1. the toolkit PR merges;
2. the pin moves to toolkit master.

This is not a code defect.

## Minor

**M-1. A macOS anonymous pipe may be refused with advice it cannot follow.**
The rule is in common.rs:1215. I believe Darwin's `pipe_stat` reports a pipe as
mode 0660 (`S_IRUSR|S_IWUSR|S_IRGRP|S_IWGRP`); this is from memory and I have
not checked it. If that holds, `--seeds-file <(…)` and `/dev/stdin` as a pipe
are refused on macOS with "run `chmod 600` on it", which is impossible for an
anonymous pipe. E106 says only "0600 on Linux". Possible fixes:
- verify this on macOS;
- or name `--seeds -` as the way out when the descriptor is a FIFO.

**M-2. Several refusal branches are never exercised, because the tests run as
uid 0.**
- The uid check ("a file of another user", common.rs:1208) never fires: every
  file the tests make is root's own. It has no TRACE row.
- The fstat re-check after open (common.rs:1124-1125) is untested.
- The device refusal is untested. I confirmed `/dev/null` by hand only.

The TRACE row for `fix_seeds_file_mode_refused` (L14745) and the test's doc
say the file is refused "before anything is read". The test shows only that
the content is not echoed. It does not show the order in which the checks and
the read happen.

**M-3. `fix_seeds_file_fifo` can hang instead of failing**
(fix_seeds_file.rs, the `ok` branch). Suppose a regression made the 0600 FIFO
refused before `open`, by the path-check or the uid check. The writer thread
would then block forever in `open(write)`, and `w.join()` would never return.
The test would hang rather than fail. Possible fixes:
- open the writer end with `O_NONBLOCK` in a retry loop;
- or add a join timeout.

**M-4. Many `--seeds-file` arguments can abort the run** (common.rs:1120).
`files.len() * 65,537` is reserved up front. 40,000 `--seeds-file` arguments
ask for about 2.6 GB, and an allocation failure aborts rather than giving a
refusal. Only the user can trigger this, but capping the count (for example at
16, the seat maximum) would make it a clean exit 1.

**M-5. The swapped-order check in `fix_seeds_file_two_files` is weak.** It
asserts only that "seed 1 → seat @0" is absent from stdout. That also passes if
the swapped run fails for any reason, for example if the second file is
silently dropped. The forward run does prove both files are read, so this is
not a false PASS of the row. Also, FIX_seeds_file_flag.md:150 says
"not verify: passed", which is not what the test asserts.

**M-6. The path is checked and then opened, with a gap between**
(common.rs:1091-1103). Someone with write access to the parent directory can
swap the path for a device or a FIFO after the check:
- A swapped-in device is opened once. The open has `O_NOCTTY` but no
  `O_NONBLOCK`, so a device whose open has side effects (a tape rewind, a
  modem) acts once before the fstat re-check refuses it.
- A swapped-in foreign FIFO blocks the open, so `mr` hangs. Nothing leaks.

E106 accepts this window. Adding `O_NONBLOCK` to the open, then clearing it
with `fcntl` after the fstat passes, would close it at little cost.
