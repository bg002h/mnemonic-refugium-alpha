# R0 review: design/FIX_seeds_file_flag.md (`--seeds-file`, E106)

Reviewer: independent R0 (Claude Opus 5.5), 2026-11-28, against the working tree (it holds a draft
build; cited where it shows a design gap). trace-quote-check: 0 new misses.

Verdict: **0 Critical, 3 Important, 7 Minor.** Not GREEN until the Importants are folded.

## Important

**I-1. Reading into growing buffers leaves unzeroized seed copies on the heap.** Design §4: "`take(65_537).read_to_end` into `Zeroizing<Vec<u8>>`"; the draft does `Zeroizing::new(Vec::new())` (common.rs read_seeds_files) and accumulates every file into `Zeroizing::new(String::new())`. `read_to_end` grows the Vec by reallocation (and, when the spare capacity is under 32 bytes, through a stack probe buffer); each freed old allocation still holds the seed bytes, and `Zeroizing` scrubs only the final one. Same for `joined` across lines and files. Scenario: a 24-word file's 32/64/128… byte intermediates are freed unscrubbed (core dump, swap). `ask_seeds` avoids this for `joined` by pre-sizing (`String::with_capacity(text.len())`, common.rs:1042). Fix: `Vec::with_capacity(SEEDS_FILE_MAX as usize + 2)` before the read (no realloc and no probe while the `take` limit is below capacity), and size `joined` once (sum of file lengths, or join per file into a pre-sized buffer). State it in §2 "Secrets".

**I-2. A named FIFO is exempt from the mode check, so other users can read the seeds.** Design §2: "A FIFO … is not mode-checked: it holds nothing on disk". A named FIFO made with `mkfifo` under umask 022 is 0644: any user can open its read end and race `mr` for the bytes the writer sends, so part or all of the seeds go to them. It also falsifies the spec text added to §5c/§7, "from a file only its owner can read". Only anonymous pipes (`<(…)`, `/dev/fd/N`) are safe, because no other user can open them. Fix: mode-check FIFOs too. On Linux an anonymous pipe's pipefs inode reads 0600 and passes. Where a platform reports wider bits for an anonymous pipe, tell anonymous pipes from named FIFOs as `--heir-file` already does (`HeirKind::AnonPipe`, export.rs:178-180, the `/dev/fd`/`/proc/self/fd` link reading `pipe:[…]`). Also add a row with a 0644 named FIFO.

**I-3. The TRACE rows do not cover the design's own claims, and the synopsis gate is bypassed.** The erratum does not edit the §7 synopses ("wherever a synopsis shows `--seeds …`, read `--seeds - | --seeds-file`"), so `tests/synopses.txt` and `flag_coverage.rs` demand no `m<phase>_<verb>_flag_seeds_file` row. That is acceptable only if the FIX rows cover what that gate would have covered. They don't:
- `upgrade` has its own `seeds_from_stdin` arm (lib.rs:1081-1085) but appears in no row (`fix_seeds_file_every_verb` names member, address, export and create).
- §4 says "the `--seed-language` … refusal reads the value vector after the file is read … (checked by test)", but §5 has no such row.
- No row covers the `left` cases. The draft sets `seeds = ["-"]` when the files are left unread (lib.rs diff), and that is what keeps the library's later checks the same: `create.rs:2160/2182 !a.seeds.seeds.is_empty()`, seedrun.rs:130, and `create`'s `ask_passphrases(seeds_given)`, create.rs:497. The design never says this. Without it, `create --root X --passphrase 1=- --seeds-file F` reaches a different path from the `--seeds -` run. Add the rule to §2 "When" and a row comparing the two runs.
- No row covers verify's parentage form with `--hot-parent-passphrase yes`, a second stdin reader.

Add the rows, or edit the synopses and add flag rows.

## Minor

**M-1. The spec text contradicts the erratum's grammar.** The §5c insertion says the file is read "in the same form", followed by "one per line up to an empty line". E106 skips blank lines anywhere. Say "blank lines skipped" for the file form.

**M-2. Opening blocks or has side effects before any check.** `File::open` on a named FIFO with no writer hangs forever. On a device node (tape, serial) the open itself acts before the "is not a file" refusal. Open with `O_NONBLOCK` (custom_flags), fstat, then clear the flag with `fcntl`.

**M-3. The design's mode check misses ACL-only grants on macOS.** It is sound on Linux: POSIX ACL grants show in the group bits, and `fstat` runs on the open descriptor, so there is no TOCTOU. Symbolic links are followed and the target's owner is checked, which is fine. macOS extended ACLs do not show in the mode. Note it in the design.

**M-4. A file on a filesystem without modes is refused with advice that fails.** On vfat/exFAT (a USB stick mounted by udisks, fmask 022 → 0644) or a WSL `/mnt/c` file (0777), the refusal says "run `chmod 600`", which does nothing there. Add "or copy it to a private file on this computer's own disk".

**M-5. `sudo mr …` or root is refused as "a file of another user".** This matches the `--heir-file` precedent (export.rs:210-215, "root included"), but the text does not say why. Consider "(you are running `mr` as another user)" when euid is 0.

**M-6. A stdin file reused as a seeds file reads its passphrase as a seed.** The documented stdin workaround is seeds, an empty line, then the passphrase. Given as `--seeds-file`, the passphrase line becomes a seed: blank lines are skipped, not a terminator. Library seed refusals are positional and quote no word (seeds.rs:619-626), so it does not leak, but it is confusing. Consider refusing content after a blank line.

**M-7. Smaller process and usability points.**
- §5 lists "all rows" in `trace-runs-rows.txt` as "not printed". CLAUDE.md reserves that class for rows the advisory check flags. Listing unflagged rows does no harm, but list only flagged ones.
- `--seeds-file a b` makes `b` the card positional. Add `--seeds-file` to the R8-18 "takes one value: repeat the flag" hint.
- Toolkit PR 232's format ("words + one `\n`, 0600") could not be checked: the local toolkit checkout (d72a18b) has no `--phrase-out-dir`. Cite the PR's own test.

## Checked and sound

- Refusals name `<k>`, never the path. `e.kind()` carries no path.
- `Debug` prints the count only.
- The `--seeds-file` prefix does not match `VARIADIC` (lib.rs:349-351).
- `conflicts_with = "seeds"` gives exit 2. No clap `requires` or `conflicts` names `seeds` elsewhere.
- The library's emptiness checks (seat.rs:230, verify.rs:618, seat.rs:446) see the joined value.
- E92 ordering holds: `seeds_check` and `passphrase_keys` run before the read.
- The trace quotes stay substrings.
