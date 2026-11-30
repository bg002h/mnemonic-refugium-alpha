# FIX: `--seeds-file <file>` (mr reads the seeds from a private file; FOLLOWUP `mr-create-seeds-from-file`)

Author: Claude (Opus), 2026-11-28. Class: secret handling (no funds path; the seeds read are the
seeds `--seeds -` reads). Track: full (a new flag; spec erratum, TRACE rows, build, whole-diff
review, toolkit manual lockstep, manual pin). Base: mnemonic-refugium origin/master
`25051a06bbbcb6f18ca884d6b32809d27ad8df50`. Owner ruling: Brian 2026-11-28 21:12Z, option (c) of
`design/FIX_sec_seeds_from_file.md` §7 STOP-1 ("1 c": "a dedicated `--seeds-file PATH` flag").

Erratum number: **E106** (E105 is claimed by open PRs 249 and 250; the merge that lands second
renumbers to the next free number, text unchanged).

## 0. R0 fold (2026-11-28; supersedes §2-§5 where they differ)

Review `design/agent-reports/review-fix-seeds-file-r0.md` (0 C, 3 I, 7 M). The built erratum E106
in `design/SPEC_ERRATA_mr_v0_1.md` is the normative text. Folded:

- **I-1** every buffer holding a seed is sized once (`Vec::with_capacity(64 KiB + 64)` above the
  `take` limit; `joined` sized for all files), so no reallocation frees an unscrubbed copy.
- **I-2** a FIFO is mode-checked like a file: a named FIFO others can open is refused. An
  anonymous pipe (`<(…)`, `/dev/stdin` a pipe) reads 0600 on Linux and is read. Row
  `fix_seeds_file_fifo` covers 0600, 0644 and `/dev/stdin`.
- **I-3** rows added: `upgrade` in `fix_seeds_file_every_verb`; `fix_seeds_file_seed_language`;
  `fix_seeds_file_left_unread` (a run E92 has ask nothing reads no file and keeps its seeds value
  the unread `-`, so it meets the `--seeds -` run's refusal byte for byte). The synopses are not
  edited; the erratum says how to read them, and the rows cover every verb.
- **M-1 / M-6** the file's grammar is the prompt's: the seeds end at the first empty line
  (leading blank lines skipped), and any text after it is refused ("has text after an empty
  line"), so a stdin file of seeds, an empty line and a passphrase is never read as seeds. Row
  `fix_seeds_file_text_after_empty_line`.
- **M-2** every check runs on the path before the open (a device is never opened; a FIFO others
  can reach is refused before its open waits) and again on the descriptor; `O_NOCTTY`.
- **M-3** the erratum says the mode check does not see macOS extended ACLs.
- **M-4** the mode refusal adds "(on a drive without file modes, copy it to a private file on
  this computer's own disk first)".
- Whole-diff review (`agent-reports/whole-diff-mr-seeds-file.md`, 0 C, 1 I = the manual lockstep, done in the toolkit PR): its M-4 folded (at most 16 files, row `fix_seeds_file_too_many`). Open for Brian or a later round: on macOS an anonymous pipe may read 0660, so `<(…)` would be refused there (unverified); the other-user refusal and the fstat re-check are untested because CI and the cloud run as root.
- Not folded: M-5 (root running `mr` on a user's file is refused as another user's, as
  `--heir-file` refuses it); M-7's R8-18 hint (`--seeds-file a b` already fails as a stray card
  argument).

## 1. Why, and the concern it answers

E92 took seeds off the command line: `--seeds -` asks for them on stdin. `--seeds - < FILE`
already works and is pinned (`fix_seeds_stdin_from_file`), but stdin redirection has three costs:

1. it uses stdin, so a run that also asks a passphrase (`create`/`upgrade --passphrase <n>=-`)
   has to put the passphrase in the same file, after the seeds and an empty line;
2. a multi-seed wallet whose seeds sit in one file per seed (toolkit `convert --phrase-out-dir`,
   toolkit PR 232, writes one 0600 `seed-<date>-<fp>.txt` per phrase) has to be concatenated
   first (`cat a b | mr …`), which an operator gets wrong in order or blank lines;
3. `mr` cannot see the file, so it cannot refuse one any user of the machine can read.

The fix doc's recommendation (a) rested on "a seed file on disk is the residue the prompt
avoids". That stays true, so the flag does not invite a file: it reads one the user already
keeps, refuses a file others can read, and says on stderr that the file is a plaintext copy.
`mr` never writes a seeds file, and every command `mr` prints keeps `--seeds -` (no printed
command changes).

## 2. Behaviour (normative text is the erratum, §3)

- **Flag.** `--seeds-file <file>`, on every verb that takes `--seeds` (`create`, `upgrade`,
  `verify`, `member`, `address`, `export`), beside `--seeds` in `SeedArgs`. Repeatable: the files
  are read in the order given, each file's seeds after the previous file's, so seed positions
  (`--passphrase <n>=-`, `--seed-language <n>=…`, `--accept-12-word <n>`) count across the files
  in that order. It conflicts with `--seeds` (clap, exit 2): seeds come from one place.
- **Contents.** UTF-8 text, the prompt's grammar: one seed per line (a line's commas also
  separate seeds), a seed's words separated by spaces, or an ms1 plate. Line ends `\n` or
  `\r\n`; empty or blank lines are skipped anywhere (a file has an end; no empty line ends it);
  one leading UTF-8 byte-order mark is skipped. The bare-words file toolkit PR 232 writes (the
  words, one `\n`) is one seed. The lines are joined by commas into the one `--seeds` value the
  library reads, exactly as `ask_seeds` joins the prompt's lines, so every seed refusal, the
  ms1-piece join and the 12-one-word-seeds rule are unchanged.
- **When.** At the seeds' turn: after every argv refusal of `--seeds` and `--passphrase` (E92),
  before E91's passphrase prompts, and not at all in a run whose own argv refusal follows (the
  `left` cases of `seeds_from_stdin`: `create` with a `--root` other than `-` or a `root…`
  passphrase, `verify` with `--passphrase`). No seeds prompt is printed; stdin stays free for the
  passphrase prompts.
- **Checks on the opened file** (on the open descriptor, `fstat`, so a path swapped after the
  check is not read; symbolic links are followed, as for `--keys-file`). Each refusal names the
  file by its place among the `--seeds-file` values (`<k>`, from 1), never by its path or
  content (E47: a path is no public value; toolkit PR 232's names carry a fingerprint). Exit 1
  for each:
  - cannot open or read: "`--seeds-file` <k>: cannot read the file: <io error kind>";
  - not a regular file or a FIFO (a folder, a device, a socket): "`--seeds-file` <k> is not a
    file: give the path of a file holding the seeds";
  - (unix) owned by another user: "`--seeds-file` <k> is a file of another user: a seeds file is
    private to whoever runs `mr`: give a file of your own";
  - (unix) a regular file whose mode gives the group or others any access (`mode & 0o077 != 0`):
    "`--seeds-file` <k> can be read or written by other users (mode <ooo>): a seeds file is
    private: run `chmod 600` on it, or type the seeds at the prompt with `--seeds -`". A FIFO
    (`<(…)` process substitution) is not mode-checked: it holds nothing on disk;
  - larger than 64 KiB (65,536 bytes; a FIFO is read up to one byte past that): "`--seeds-file`
    <k> is larger than 64 KiB: a seeds file holds seed words or ms1 plates, one seed per line";
  - not UTF-8: "`--seeds-file` <k> is not UTF-8 text: a seeds file holds seed words or ms1
    plates, one seed per line" (no byte quoted);
  - no seed (empty, or blank lines only): "`--seeds-file` <k> holds no seed".
- **Notice.** After every file is read, one stderr line, at once (an `Io` line, before the
  report): "note: the seeds were read from `--seeds-file`; a seeds file is a plaintext copy of
  each seed in it: keep it on this offline computer, and delete it when it is no longer needed".
  On a system without unix modes (Windows) a second line first: "note: `mr` cannot check who can
  read a file on this system: make sure only you can read the `--seeds-file` file". Stdout and
  the exit status are the `--seeds -` run's.
- **Secrets.** The file's bytes are read into a zeroizing buffer and the joined text is moved
  into the `--seeds` value as `ask_seeds` does; nothing of the content is ever printed (the
  existing `seed <n> read as <language>` stderr line for a non-English seed is the library's and
  unchanged).
- **Unchanged.** The library (`mr_codec::api`, `SeedRequest`) is not changed: it still takes the
  seeds' text from in-process callers, so refugium-wallet's mr-codec pin and mr-gui are
  unaffected. No exit code meaning, no printed command, no other text changes. `--seeds -` is
  kept and stays what `mr` prints.

## 3. Spec delta (`design/SPEC_refugium_mr1.md`, `design/SPEC_ERRATA_mr_v0_1.md`)

1. Errata, appended after E104:

   > ## E106 (erratum): `--seeds-file <file>` reads the seeds from a private file (owner ruling 2026-11-28)
   >
   > §5c (Recovery from seeds: seating by letter), §7 Input and output, every verb that takes `--seeds`. E92 left one way to give seeds, the prompt of `--seeds -`; a file was given as stdin (`--seeds - < FILE`), which takes stdin from the passphrase prompts, makes a set of one-seed files a `cat` away, and lets `mr` read a file every user can read. `--seeds-file <file>`, repeatable and refused beside `--seeds` (exit 2), reads the seeds from each file in the order given, in the prompt's grammar (one seed per line, a line's commas also separating seeds; blank lines and one leading byte-order mark skipped), at the seeds' turn of E92 and never in a run that E92 has ask nothing; no prompt is printed. Each file is checked on its open descriptor and refused (exit 1), named by its place `<k>` among the `--seeds-file` values and never by its path or content: unreadable ("`--seeds-file` <k>: cannot read the file: <error>"), not a regular file or a FIFO ("… is not a file: give the path of a file holding the seeds"), on unix another user's ("… is a file of another user: a seeds file is private to whoever runs `mr`: give a file of your own") or a regular file with any group or other permission ("… can be read or written by other users (mode <ooo>): a seeds file is private: run `chmod 600` on it, or type the seeds at the prompt with `--seeds -`"), larger than 64 KiB ("… is larger than 64 KiB: a seeds file holds seed words or ms1 plates, one seed per line"), not UTF-8 ("… is not UTF-8 text: …", the same advice), or holding no seed ("… holds no seed"). A run that read its files prints on stderr, at once, "note: the seeds were read from `--seeds-file`; a seeds file is a plaintext copy of each seed in it: keep it on this offline computer, and delete it when it is no longer needed", preceded, where `mr` cannot read file modes, by "note: `mr` cannot check who can read a file on this system: make sure only you can read the `--seeds-file` file". `mr` never writes a seeds file, and every command it prints keeps `--seeds -`; wherever a synopsis shows `--seeds …`, read `--seeds - | --seeds-file <file> …`. The library's request is unchanged. Justification: Brian 2026-11-28 ("1 c", FIX_sec_seeds_from_file §7 option (c)); FOLLOWUPS `mr-create-seeds-from-file`.

2. §5c, the sentence "with `--seeds -`, which asks for them on stdin (E92): …" gains, after "(E92)":
   ", or with `--seeds-file <file>`, which reads them from a file only its owner can read (E106)".
   TRACE quotes at L17201/L17213 ("which asks for them on stdin", "one per line up to an empty
   line") stay substrings.
3. §7 Input and output, after "`--seeds -` asks for them on stdin, before every other question
   (§5c, E92)": " or `--seeds-file <file>` reads them from a file only its owner can read (E106)".
   The quotes "seeds are never taken on the command line" and "before every other question" stay
   substrings.

## 4. Build

- `crates/mr-cli/src/seat.rs` `SeedArgs`: `seeds_file: Vec<PathBuf>`, `#[arg(long, value_name =
  "file", conflicts_with = "seeds")]`, help "A file of seeds, readable only by you: one seed per
  line (words or an ms1 plate), as at the `--seeds -` prompt; repeat for each file, in seed
  order". `take_request`/`request` destructure it (the library never sees it; the CLI empties it
  after reading). `Debug` shows the count only.
- `crates/mr-cli/src/common.rs`: `read_seeds_files(files: &[PathBuf], values: &mut Vec<String>)`
  and the refusal texts; `SEEDS_FILE_NOTE`, `SEEDS_FILE_NO_MODES`. Reading: `File::open`,
  `file.metadata()` (fstat), the checks, then `take(65_537).read_to_end` into
  `Zeroizing<Vec<u8>>`, `std::str::from_utf8`, BOM strip, then the same line join as
  `ask_seeds` (factored into one `join_seed_lines`).
- `crates/mr-cli/src/lib.rs` `seeds_from_stdin`: each arm also yields the verb's `seeds_file`;
  when non-empty (and not `left`), `read_seeds_files` in place of `ask_seeds`.
- The `--seed-language` / `--accept-seed-language` "without `--seeds`" refusal reads the value
  vector after the file is read, so a file counts as `--seeds` there (checked by test).

## 5. TRACE rows (`design/TRACE_mr_v0_1.md`, new section "FIX seeds file (errata E106)"; tests in
`crates/mr-cli/tests/fix_seeds_file.rs`)

| Row | What it pins |
|---|---|
| `fix_seeds_file_reads` | `verify --seeds-file F` (0600, the two OH seeds one per line, a trailing blank line, CRLF on one line): exit 0, "seed 1 → seat @0", "seed 2 → seat @1", "verify: passed"; no seeds prompt; the plaintext note on stderr; no seed word in the output |
| `fix_seeds_file_two_files` | two one-seed files (the toolkit `--phrase-out-dir` shape: words + one `\n`) in order: the same run; in the other order: not "verify: passed" (positions follow the file order) |
| `fix_seeds_file_every_verb` | `member`, `address`, `export` and `create` read the file as `--seeds -` reads stdin (exit and stdout equal to the stdin run's) |
| `fix_seeds_file_conflicts_seeds` | `--seeds - --seeds-file F`: exit 2 |
| `fix_seeds_file_mode_refused` | a 0644 and a 0640 file: exit 1, the mode text with `(mode 644)` / `(mode 640)`, no prompt, no seed word, no path |
| `fix_seeds_file_not_a_file` | a folder: exit 1, "is not a file" |
| `fix_seeds_file_missing` | a missing path: exit 1, "`--seeds-file` 1: cannot read the file:" and not the path |
| `fix_seeds_file_empty` | empty and blank-only files: exit 1, "holds no seed" |
| `fix_seeds_file_too_large` | a 65,537-byte 0600 file: exit 1, "larger than 64 KiB" |
| `fix_seeds_file_not_utf8` | a 0600 file with a 0xff byte: exit 1, "is not UTF-8 text" |
| `fix_seeds_file_fifo` | a FIFO fed the seeds: exit 0, "verify: passed" |
| `fix_seeds_file_passphrase_on_stdin` | `create --seeds-file F --passphrase 1=-`: the passphrase is asked on stdin (prompt "seed 1's passphrase (not shown):"), no seeds prompt |
| `fix_seeds_file_second_file_refused` | file 1 fine, file 2 0644: exit 1 naming `--seeds-file` 2 |

All rows are "not printed" in `scripts/trace-runs-rows.txt` (no row is about a command `mr`
prints). Quotes are checked by `scripts/trace-quote-check.py`.

## 6. Lockstep

- Toolkit `docs/manual/src/40-cli-reference/45-mr.md`: a `--seeds-file <file>` row after the
  `--seeds -` row; the Secrets row names the file form; `docs/manual/tests/cli-subcommands.list`
  if it lists flags. One toolkit PR, merged first.
- `ci/toolkit-manual.rev`: set to toolkit master once that PR merges (CI's `manual-mr` job fails
  on the mr PR until then; expected).
- FOLLOWUPS `mr-create-seeds-from-file`: closed by this build's GREEN commit.
- No mnemonic-gui mirror (mr is not in its schema); refugium-wallet unchanged (no library change,
  printed commands unchanged).
