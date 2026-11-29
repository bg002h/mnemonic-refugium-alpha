# Whole-diff review: journeys fix list items 3, 4, 5 (`export`), r3

**Verdict: RED** (0 Critical, 1 Important, 1 Minor, 4 Nit)

Scope: mnemonic-refugium `b620839` (RED), `f7af053` (GREEN), `d6ce9ef`
(docs: E51 item 4 erratum to spec L10585, TRACE, FOLLOWUPS) and toolkit
`7b7ebf0` (`docs/manual/src/40-cli-reference/45-mr.md`). This round covers
the owner ruling (Brian, 2026-10-01 14:28: the printed calls go through
`bitcoin-cli -stdin`, up to 1,000 descriptors a call) and the fold of r2's
r2-M-1, r2-M-2 and r2-N-1 to r2-N-4. The earlier reports are
`whole-diff-mr-JF-items-3-5-r1.md` and `-r2.md`.

## Method

- **Diffs read:** I read the three commits in full, apart from the
  snapshot bodies, where I checked only the call lines. I also read the
  toolkit manual diff.
- **Core source:** I checked the call semantics against Bitcoin Core's
  own source, fetched from GitHub at `v29.0` and `master`:
  `src/bitcoin-cli.cpp` (`CommandLineRPC`, the `-stdin` block and the
  `-rpcclienttimeout` default), `src/rpc/client.cpp` (the conversion
  table), `src/serialize.h`, `src/httpserver.{h,cpp}` and
  `src/univalue/lib/univalue_read.cpp`.
- **fish facts:** I took these from the fish source docs (`master`):
  `doc_src/fish_for_bash_users.rst` §Heredocs and `doc_src/language.rst`
  §Quotes.
- **Build:** I made a detached worktree of `d6ce9ef` at `/home/claude/wt/r3`,
  with its own `CARGO_TARGET_DIR` and `CARGO_INCREMENTAL=0`. I ran mr-cli
  `jf_items` (28 passed), `m12_export_heir`, `m12_golden` and mr-codec
  `jf_items` (9 passed). All were green.
- **Real output:** a throwaway test file (a copy of `jf_items.rs` with
  one dump test) wrote the real stdout and heir file of two runs: the
  3-of-5 default run with `--heir-file`, and the same with `--history`.
- **Shell probes:** I used a stub `bitcoin-cli` that records argv and
  stdin.
- **Shells:** only `bash` 5.2.21 and `dash` (`/bin/sh`) are installed.
  **`zsh` and `fish` are not installed**, and per the brief I installed
  nothing. `script(1)` was used to get a pty for the interactive probes.
- **Clean-up:** the worktree, target, probe files and fetched sources
  have been removed. The shared checkout was not touched, apart from
  this report.

## Probe results

| Probe | Result |
|---|---|
| Real 3-of-5 import block (331,982-byte JSON line), as a script on stdin and as a file, under `bash` and `dash` | rc 0. argv = `-rpcwallet=w -stdin importdescriptors`. stdin is byte-identical to the JSON line plus `\n`. |
| Synthetic 1,000-object block (3,387,000-byte line) with `$HOME`, `` `id` ``, `$(id)`, `\n`, `!`, `<0;1>`, `*`, `#` in it, under `bash` and `dash` (stdin script and file) | rc 0. Byte-identical, with no expansion. |
| The same 3.4 MB block pasted into an interactive `bash -i` on a pty | Byte-identical. It took about 23 s through readline. |
| The real 332 kB block pasted into an interactive `dash -i` on a pty | **Truncated to 4,095 bytes plus a newline.** This is the canonical-mode tty line limit, because dash has no line editor. See r3-M-1. |
| `printf '%s\n' '<json>' \| bitcoin-cli … -stdin …` with the 3.4 MB and the real 332 kB argument, under `bash` and `dash` | rc 0, byte-identical. `printf` is a builtin, so `execve`'s `MAX_ARG_STRLEN` does not apply. |
| Real output: JSON lines | None contains `'`, `\` or `\r`. Every one parses. Every block ends with `EOF`. stdout and the heir file have no CR. |
| Real output: stdout against the heir file (default run) | The two scan blocks are identical (322,478 and 323,054 bytes). |
| Real output: stdout against the heir file (`--history` run) | The import block is identical. The heir file adds the quick-scan blocks, by design. |

## Core semantics (point 2): correct

- **The `-stdin` block** (`bitcoin-cli.cpp`, master L1600-1608, v29
  L1257-1264) runs `while (std::getline(std::cin, line))
  args.push_back(line);`. It runs after the leading switches are skipped
  and after the optional `-stdinrpcpass` and `-stdinwalletpassphrase`
  reads. The printed calls use neither of those options, and the
  passphrase one is refused unless the command is `walletpassphrase`.
- **Arguments.** For `scantxoutset` the arguments become `["start",
  json]`. `client.cpp` `{ "scantxoutset", 1, "scanobjects" }` converts
  the second one from JSON. For `importdescriptors` they become
  `[json]`, converted by `{ "importdescriptors", 0, "requests" }`. Both
  entries are unchanged on master.
- **Trailing lines.** The heredoc yields exactly `json\n`. `getline` gives
  one line, and no empty trailing argument is added, because the final
  newline does not start a new line. A stray CR would be harmless to the
  parse too: `\r` is JSON whitespace, which `univalue_read.cpp` skips
  after the value.
- **Options.** `-rpcwallet` is an ordinary switch read by
  `RpcWalletName(gArgs)`, so its position among the options before the
  command does not matter. `-named` is not used.
- **Timeout.** `-rpcclienttimeout` defaults to 900 s. A full main call of
  1,000,000 scripts is estimated at about 175 s (§7: 145 µs per script
  plus 30 s), well under it.

## Batch caps (point 3): correct

- **`call_batches`** (`crates/mr-codec/src/export.rs:134-163`) counts
  exactly `call_array`'s bytes: 2, plus each object, plus 2 per
  separator. It cuts at `per = MAX_BATCH_SCRIPTS / scripts_each`, which
  is 1,000 main objects or 10,000 probe objects, or at
  `MAX_CALL_JSON_BYTES`, whichever comes first.
- **The byte cap.** `MAX_CALL_JSON_BYTES` = 33,554,432 − 4,096. That
  matches `MAX_SIZE` (`serialize.h`, `0x02000000`), which v31 passes to
  `evhttp_set_max_body_size`, and master's `MAX_BODY_SIZE{32_MiB}`.
  `bitcoin-cli` rewrites the value compactly (UniValue `write()`, no
  indent), so the body is shorter than the printed line plus the
  envelope.
- **Boundary rows.** These sit at `CAP-2` (accepted) and `CAP-1`
  (refused) and are correct.
- **stdout against the heir file.** They are identical on the default
  run (probed above). `jf4_export_scan_call_stdin_form` pins this with
  `heredocs(&h) == heredocs(&t)`.

## r2 folds (point 4): correct and not vacuous

- **r2-M-1** (`export.rs:556-561`): the remedy adds ", without
  `--heir-file`, which covers the whole run" only when `--heir-file` is
  given. The row asserts the text with the flag and its absence without
  it. It fails on the pre-fold build, because the text is new.
- **r2-M-2** (`export.rs:588-595`): after the refusal check, each
  `no_member` line goes to stdout, to a warning and to `head`. It cannot
  print twice, because the refusal path returns. The row
  (`jf3_export_zero_member_card_warned`) asserts both stdout and stderr
  on an exit-0 run, and that card 2 is still scanned. The pre-fold build
  was silent, so the row fails on it. The heir-file `head` part is
  unpinned: see r3-N-2.
- **r2-N-1:** TRACE records the row as a pin.
- **r2-N-2** (`export.rs:577-579`): the `--history` sentence is now added
  in either branch. The row asserts it on the I-1 refusal (branch 1) and
  its absence without `--history`.
- **r2-N-3:** the manual paragraph on a multi-card refusal is present.
- **r2-N-4** (`export.rs:477-490, 596-598`): the count line is deferred
  to `discovery_print`. The row is guarded both ways: `lacks` on the
  refused run, and `has(&o, "child discovery: ")` on a run that scans.

## Core row (point 5): will run in the regtest job, once CI runs this commit

- **The row.** `jf4_regtest_printed_scan_call_runs` is `#[ignore]`d in
  `m14_regtest`. It runs from `scripts/regtest-spend/run.sh`, with
  `--run-ignored all` over the whole binary and `MR_REQUIRE_BITCOIND=1`
  (so a missing Core fails it), against Core 31.1, whose
  `-stdin`/`scanobjects` code is unchanged.
- **What it does.** `Core::cli_shell` single-quotes the path, datadir and
  port, mirroring `cli_raw`, and adds `-regtest`. The block goes to `sh`
  on stdin. `fund` mines a block, so the UTXO is in the set that
  `scantxoutset` reads. The row checks `success == true` and
  `total_amount > 0.99`. Only the main call's range [0, 999] holds index
  0, so the funds are not double-counted.
- **The `head` assert.** The row asserts that every `bitcoin-cli` line
  equals the scan head. No other stdout line starts with `bitcoin-cli`
  without `--history` (checked in the snapshots).
- **When it runs.** `ci.yml` triggers only on `main`, `master` and `ci/**`
  pushes and on PRs, so the row runs at staging or PR, not on this
  branch. I could not run it here.
- **What it does not cover.** It exercises `sh` = dash on the runner,
  non-interactively. It says nothing about fish (r3-I-1) or about
  interactive paste (r3-M-1).

## Findings

### r3-I-1: the printed call form cannot be run in fish, the owner's shell

`crates/mr-codec/src/export.rs:180-192` (`stdin_call`, `<<'EOF'`). Also:

- the manual, toolkit `docs/manual/src/40-cli-reference/45-mr.md:906`
  ("three lines to paste into a POSIX shell");
- E51 item 4, `design/SPEC_ERRATA_mr_v0_1.md:4385-4386` ("A POSIX shell
  is still assumed (the heredoc, as the single quotes were)").

**Why it fails.** fish has no here-documents. Its own docs say: "fish
does not have `<<EOF` "heredocs"" (`doc_src/fish_for_bash_users.rst`,
§Heredocs). I could not run fish, because it is not installed. From the
docs, fish rejects the `<<` line, so no printed call runs as pasted.

**Why it is a regression.** The old form `bitcoin-cli scantxoutset start
'<json>'` was valid fish: single quotes perform no expansion in fish,
and the JSON holds no `'` or `\`. So E51's "as the single quotes were"
is wrong for fish. The ruling restored the 1,000-descriptor calls but
dropped a shell the old form worked in.

**Scenario.** Brian, or any fish user, or a heir on fish, pastes the
three lines from stdout or the heir file and gets a fish syntax error. No
scan runs. The heir file is meant as "the fallback that needs no `mr`
tool", and its reader must now know to start `bash` first. Nothing on
stdout, in the manual or in the heir file says so. Nothing wrong is ever
scanned, but the recovery route fails for the owner's own shell, so this
is Important.

**Fix.** The owner chooses one of two options.

- **(a) The portable form.** Print `printf '%s\n' '<json>' | bitcoin-cli
  [opts] -stdin <command>`.
  - **Verified here:** I verified this form under bash and dash with a
    3.4 MB argument and with the real 332 kB line. `printf` is a builtin
    in bash, dash, zsh and fish, so no `execve` limit applies. Core
    still reads the JSON as one stdin line.
  - **Unverified:** fish parses single quotes with only `\'` and `\\`
    as escapes (`language.rst` §Quotes). The emitted JSON contains
    neither, as checked on the real output. A `debug_assert!` and a test
    should pin that invariant beside the existing `\n`/`\r` one. I did
    not verify fish's behaviour with a multi-hundred-kB token in its
    interactive editor.
- **(b) Keep the heredoc and say so.** Add a printed note before the
  first call, and the same in the heir file, the manual and E51: "the
  calls are POSIX shell (bash, zsh, sh): fish has no here-documents, so
  run them in `bash`". Correct E51's "as the single quotes were".

Either way, add the fish statement to `45-mr.md` in lockstep.

### r3-M-1: pasting into an interactive dash (Debian/Ubuntu `sh`) cuts the JSON line at 4,095 bytes

The affected text is the same stdout, heir file and manual wording as
r3-I-1.

**Probed.** In `dash -i` on a pty, the real 332 kB JSON line reached
`bitcoin-cli` as 4,095 bytes plus `\n`. dash has no line editor, so the
terminal's canonical-mode buffer cuts the line. Core would refuse it as
malformed JSON, so the failure is safe and loud. bash, through
readline, received it whole.

**Severity.** The old one-argument form had the same tty limit, so this
is not a regression. The manual tells the user to "paste into a POSIX
shell", though, and dash, the `sh` of Debian and Ubuntu, is one. The CI
rows pipe the script to `sh` non-interactively, so they cannot see this.

**Fix.** Word the manual and the heir file as "paste into an interactive
bash or zsh". Alternatively, give the file form, which works in every
shell and has no line limit: save the JSON line to a file, then run
`bitcoin-cli … -stdin <command> < call.json`. E51 already mentions this
form for `cmd.exe`.

### r3-N-1: `run.sh` and its README still say "28 Core rows"

The text is at `scripts/regtest-spend/run.sh:14` and in
`scripts/regtest-spend/README.md:19`. `m14_regtest.rs` now holds 30
`#[ignore]` attributes, this row included. **Fix:** update the count,
or drop the number.

### r3-N-2: r2-M-2's heir-file head line is unpinned

`crates/mr-cli/src/export.rs:594` (`head.push(l)`). The only row,
`jf3_export_zero_member_card_warned`, is narrowed (`--next`), and a
narrowed run cannot take `--heir-file`. So the head push, the half of
the fold that restores review M12 m-6, is untested. **Fix:** add a
non-narrowed two-card row whose card 1 has no valid member in its range
(for example with `--epochs` past one card's slots), run it with
`--heir-file`, and assert the "card 1: no member is valid in epochs …"
line in the file.

### r3-N-3: the `--history` sentence repeats `--next` without the heir-file caveat

`crates/mr-cli/src/export.rs:577-579`. With `--history --heir-file
--seeds A` and seat @1 missing, the message first says ", without
`--heir-file`, which covers the whole run", then appends "to scan one's
history, name it with `--next 0:…`" with no caveat. This is harmless,
because the caveat is in the same message. **Fix:** optionally add the
same clause there when `a.heir_file.is_some()`.

### r3-N-4: the stub is written and then executed by the same multithreaded test binary

`crates/mr-cli/tests/jf_items.rs:487-500`. Under `cargo test`, which
uses threads, another test's fork between the stub's `write` and its
close can briefly hold the write fd. Exec of a file open for writing
then fails with ETXTBSY (rust-lang/rust#114554 class). The risk is low,
and none under nextest (one process per test). **Fix:** write the stub
under a temporary name, then `rename` it into place, or retry exec on
ETXTBSY.

## Allowlist and CRLF (point 6)

- **Allowlist:** the new outputs print only public values: descriptors,
  card numbers, epochs, byte counts and fixed text. The `-stdin` form
  adds no secret: the JSON was already printed. `cli_shell` exists only
  in tests.
- **CRLF:** the heir file is joined with `\n` (`export.rs:620`). Every
  new test helper (`call_blocks`, `stdin_form`, `json_args`, the regtest
  row) normalises `\r\n` first. The stdin and stub comparisons read the
  stub's own LF output.

## Documentation (point 6)

E51 item 4, the TRACE rows and FOLLOWUPS match the code: the call form,
the caps, `CallObjectTooLarge`'s text, the changed rows and the commits.
The Core-source claims check out, apart from the sentence corrected
under r3-I-1. The manual `45-mr.md` (toolkit `7b7ebf0`) matches the
output, apart from the fish and interactive-shell gaps (r3-I-1,
r3-M-1).
