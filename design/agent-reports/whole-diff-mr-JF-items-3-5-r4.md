# Whole-diff review: journeys fix list items 3, 4, 5 (`export`), r4

**Verdict: GREEN** (0 Critical, 0 Important, 2 Minor, 2 Nit)

Scope: the r3 fold, mnemonic-refugium `b8ed84e` (RED), `2dcb682` (GREEN),
`f20c18c` (docs: E51 item 4 r3 fold, TRACE, FOLLOWUPS, run.sh/README) and
toolkit `9883282` (`docs/manual/src/40-cli-reference/45-mr.md`). Owner
ruling: calls go through `bitcoin-cli -stdin`, 1,000 descriptors a call;
Brian's shell is fish. Printed form under review:
`printf '%s\n' '<json>' | bitcoin-cli [opts ]-stdin <command>`.
Earlier rounds: `whole-diff-mr-JF-items-3-5-r{1,2,3}.md`.

## Method

- **Diffs:** I read all three commits and the toolkit diff in full, apart
  from the snapshot bodies. For those I checked the call lines and the
  note line, and counted them.
- **Build:** a detached worktree of `f20c18c` at `/home/claude/wt/r4`,
  with its own `CARGO_TARGET_DIR` and `CARGO_INCREMENTAL=0`. nextest is
  not installed on this box, so I used `cargo test`.
  - mr-cli `jf_items`: 37 passed. `m12_golden` and `m12_export_heir`:
    5 and 7 passed. mr-codec `jf_items`: 14 passed. 0 failed.
  - `cargo fmt --check`: clean.
- **Real output:** a throwaway copy of `jf_items.rs` with one dump test
  wrote the stdout and heir file of the 3-of-5 preset's default run with
  `--heir-file`, and the same run with `--history`.
- **Shell probes:** a stub `bitcoin-cli` that records argv and stdin.
- **Authoritative text:** I fetched from upstream sources.
  - fish (`fish-shell` master): `doc_src/language.rst` §Quotes and
    §Comments, `doc_src/cmds/printf.rst`, `doc_src/fish_for_bash_users.rst`
    §Heredocs, and `CHANGELOG.rst`.
  - zsh (`zsh-users/zsh` master): `Doc/Zsh/grammar.yo` §Quoting and
    §Comments, `builtins.yo` (`printf`), `expn.yo` (history expansion).
    The zsh.sourceforge.io site was refused by the proxy.
- **Shells installed:** `bash` and `dash` (`/bin/sh`) only. **zsh and fish
  are not installed**, and per the brief I installed nothing.
- **Clean-up:** the worktree, target, probe files and fetched docs are
  removed. The shared checkout is untouched, apart from this report.

## Probe results

| Probe | Result |
|---|---|
| Real output, all four texts (default stdout and heir file, `--history` stdout and heir file) | Calls: 2, 2, 1 and 3. Each holds exactly one note, before its first call. 0 CR, 0 `<<'EOF'`. Every JSON parses and holds no `'` and no `\`. Lines are 322,534 to 332,055 bytes. Each ends `' \| bitcoin-cli -stdin scantxoutset start` or `… -rpcwallet=<name> -stdin importdescriptors`. |
| Each real call line, saved to a file, run by `bash` and `dash` (`<name>` replaced by `w`) | rc 0. argv `-stdin scantxoutset start` or `-rpcwallet=w -stdin importdescriptors`. stdin is byte-identical to the JSON plus `\n`. |
| Synthetic 333 kB line (3,000 objects) holding `` `id` ``, `$(id)`, `$def`, `*`, `!`, `~`, `%`, `{a,b}`, `<0;1>` and `#` (in mid-word and at word start, `#x` after a space), under `sh`, `bash` and `dash`, as a file and on stdin | rc 0, byte-identical. No expansion, and no comment inside the quotes. |
| A 20,000-byte line pasted on a pty into `cat > got` (`script(1)`) | **`got` is 4,096 bytes**: the canonical-mode cut, the same as dash's. See r4-M-1. |
| The whole `--history` heir file run as a script (`dash h.txt`, `bash h.txt`; isolated directory, PATH = the stub only) | rc 2. Lines 1-3 tried `mr`, `tip:` and `card` (not found). Line 4 (`horizon: 10 years (the default)`) is a syntax error. No call ran. See r4-M-1. |

## Point 1: r3-I-1 is fixed

- **The code.** `stdin_call` (`crates/mr-codec/src/export.rs:181-194`)
  prints `printf '%s\n' '<json>' | bitcoin-cli {opts}-stdin {command}`.
  It refuses a JSON text holding `'`, `\`, `\n` or `\r`
  (`Error::CallNotShellSafe`).
- **POSIX sh, bash, dash:** single quotes are fully literal, and `printf`
  is a builtin, so no `execve` limit applies. Verified by running the real
  calls and the synthetic one above.
- **zsh** (`grammar.yo` §Quoting): "All characters enclosed between a pair
  of single quotes … are quoted. A single quote cannot appear within single
  quotes unless the option RC_QUOTES is set". `printf` is a builtin whose
  escapes are read "in the format", and only `%b`, not `%s`, reads them in
  the argument (`builtins.yo:1420-1428`). History `!` expansion does not
  occur "inside single quotes" (`expn.yo:81-84`), and the JSON has no `!`
  anyway. In a non-interactive or `INTERACTIVE_COMMENTS` shell, a comment
  is "a word beginning with" `#`. A quoted `#` is not a word start.
  **Sound from the docs. Not run.**
- **fish:**
  - **Quotes** (`language.rst` §Quotes): "Between single quotes, fish
    performs no expansions", and "the only meaningful escape sequences in
    single quotes are `\'` … and `\\`". The JSON holds neither, which the
    refusal guarantees.
  - **printf** (`cmds/printf.rst`): it is "the fish builtin `printf`",
    "imported from the printf in GNU Coreutils version 6.9". Escapes are
    read in the format (`\n` is listed). `%s` prints "a string" and `%b`
    alone interprets escapes in the argument. Inside fish single quotes,
    `'%s\n'` keeps its `\n` for printf to read, as in POSIX.
  - **Pipes:** a builtin piped to an external command is ordinary fish.
  - **Comments** (§Comments): "Anything after a `#` until the end of the
    line is a comment". This is tokenizer-level, so a `#` inside quotes
    is not one.
  - **Limits:** neither `language.rst` nor `printf.rst` documents a line,
    token or builtin-argument length limit. A builtin's argument never
    goes through `execve`, so `ARG_MAX` does not apply. I found no source
    text bounding a 1 MB argument either way. **Sound from the docs. Not
    run** (see r4-M-2).
- **The refusal's reach.** `CallNotShellSafe` is unreachable for any
  legitimate export (point 2), so it costs nothing. If it ever fires, it
  fires before the heir file is written: `export.rs:625-633` builds the
  file in memory and writes it last. So no half-written file is left.
- **Interactive paste.** fish's and zsh's line editors read in raw mode,
  so the 4,095-byte canonical cut does not apply to them. I did not verify
  their paste speed with a 330 kB line.

## Point 2: no legitimate export can hit the refusal

- **What goes into the JSON.** It is built only from `scan_object` and
  `import_object` (`export.rs:81-100`). Their keys are fixed (`desc`,
  `range`, `active`, `timestamp`). There is no label key, and spec §7
  says "no label". Ranges are integers.
- **Where the descriptors come from.** Every descriptor comes from one of
  two places:
  - `ex::h_form` (`crates/mr-cli/src/export.rs:1244`), the members;
  - `ex::account`, whose `descriptors` are `h_form`ed
    (`crates/mr-codec/src/export.rs:724`). Those are the bundle-list and
    discovery accounts (`crates/mr-cli/src/export.rs:1532, 1633`).
- **What `h_form` leaves.** It replaces every `'` with `h`. What remains
  is miniscript fragments, key origins `[fp/…h]`, xpub/tpub base58,
  `/0/*`, `<0;1>`, `,` and `#` with its checksum. None of these is `"`,
  `\`, `'` or a control character. `serde_json` escapes only `"`, `\` and
  control characters, so no `\` appears.
- **The real output agrees.** No `'` and no `\` in any of the eight real
  JSON texts.
- **`#` at word start.** The checksum's `#` is inside the single-quoted
  token, so it is no comment in sh, bash, dash, zsh or fish. Probed in
  bash and dash with `#` both after a space and in mid-word.

## Point 3: the `CALLS_AS_SCRIPT` note

- **What it says is true.** "each call below is one line"; "dash cuts it
  at 4,095 bytes"; and `sh <file>` or `fish <file>` on a file holding
  only a call line runs it (verified for `sh`).
- **It appears once per output, before the first call.** That holds in
  all four real texts and in the four snapshots
  (`try_seatings`, `oh_plates`, `oh_history`, `r21_seeds`).
- **"The line" means one call line, not the heir file.** Running the
  heir file as a whole is the wrong reading:
  - **sh and bash** fail at the `epochs …`/`horizon … (…)` line (line 4
    or 5, a syntax error), and no call runs. Earlier lines only try to
    run `mr`, `tip:` and `card`. A `mr` installed on the heir's PATH would
    be run twice (`` `mr` `` and `mr export heir file: …`) and refuse its
    arguments. That is harmless.
  - **fish** reads `(…)` as command substitution, not a syntax error. The
    prose has unbalanced `'` ("UTXO's", "entries'") and `<…>` and `;` in
    it. I could not run what fish would do with the file.
- **The gap.** The note does not say how to get the line into a file
  without pasting, or not to run the heir file itself. See r4-M-1.

## Point 4: the r3 folds

- **r3-M-1:** the note is printed, and the row
  `jf4_export_calls_script_note` checks it once, before the first call,
  on stdout and in the heir file, with and without `--history`. It is not
  vacuous: the note is new text. The advice is incomplete (r4-M-1).
- **r3-N-1:** `run.sh:14-15` and `README.md:19-20` no longer give a
  count. Correct.
- **r3-N-2 ("unreachable"): sound.** I checked each step:
  - **Slot 0 is always derivable.** Its shape is the template root itself,
    pushed as `Ok` unconditionally (`eval.rs:428-431`), so slot 0 is never
    a `slot_refusal`.
  - **Its epoch 0 is valid.** `check_epoch0` (`card.rs:1218-1232`, run on
    decode at `card.rs:935`) refuses any card whose non-refused slot has
    an invalid epoch 0.
  - **Validity is monotone, so a card has a member at its lower bound.**
    `last_valid_epoch` is "the largest e for which members (0, s) … (e, s)
    are all valid" (`eval.rs:631-641`). So the slot attaining the card's
    `set_last_valid_epoch` is valid on every epoch from 0 to that value.
  - **Every non-narrowed range starts in that interval.** The default,
    `--exhaustive` and epochless ranges start at 0. `--epochs x..y` is
    refused when `x > last` for *that* card (`export.rs:397-403`), which
    runs before `no_member` is computed (`:434`). `hi = min(y, last) ≥ x`.
  - **So a full range always counts at least one member.**
  - **What remains is narrowed, and `--heir-file` refuses narrowed runs.**
    The comment at `export.rs:594-598` is accurate.
- **r3-N-3:** `export.rs:582-585` appends the caveat under `--heir-file`
  only. The row `jf3_export_history_next_heir_file_caveat` asserts the
  full sentence and that no heir file is written. It fails before the
  fold, because the text is new.
- **r3-N-4:** `stub_dir` (`jf_items.rs`) writes once per process via
  `OnceLock`. The temporary file is pid-named, `sync_all`ed and dropped,
  then renamed into place. Rust's `File::create` sets `O_CLOEXEC`, so a
  forked child holds the fd only until it execs.
  - **The retry.** It covers the remaining window: dash and bash exit 126
    for an exec errno other than ENOENT/ENOTDIR, ETXTBSY included, and
    the pipeline's status is `bitcoin-cli`'s.
  - **Shared paths.** Only this one test uses the stub, so under nextest
    no two processes race on the record files.

## Point 5: the Core row

- **How it is run.** `jf4_regtest_printed_scan_call_runs`
  (`m14_regtest.rs:2683-2742`) is `#[ignore]`d. CI's `regtest` job runs
  `scripts/regtest-spend/run.sh "$MR_BITCOIN_BIN"`, which runs
  `cargo nextest run -p mr-cli --test m14_regtest --run-ignored all` with
  `MR_REQUIRE_BITCOIND=1`. So the row runs against Core 31.1, and a
  missing Core fails it.
- **What it runs.** It replaces the first `' | bitcoin-cli ` with
  `' | <cli_shell()> `. That cannot match inside the JSON, which has no
  `'`. `cli_shell` (`m14_common/mod.rs:194-202`) single-quotes the path,
  `-datadir` and `-rpcport` and adds `-regtest`, so the options still
  precede `-stdin`. The script goes to `sh` (dash on the runner) on its
  stdin.
- **What it asserts.** `n >= 2` and `found > 0.99`. Main and probe do not
  double-count, because only the main range holds index 0. No stdout line
  starts with `bitcoin-cli`: the note starts "each call", and the
  `--history` prose is not printed without `--history`.
- **When it runs.** As r3 found, `ci.yml` triggers on `main`, `master`,
  `ci/**` and PRs, so the row runs at staging or PR. I could not run it
  here.
- **The shell row.** `jf4_export_printed_call_runs_in_sh` runs in the
  ordinary `test` job (`cargo nextest run --workspace --all-targets`).
  There, only `sh` and `bash` exist on `ubuntu-latest` (r4-M-2).

## Point 6: docs, allowlist, CRLF, vacuity

- **E51 item 4, r3 fold** (`SPEC_ERRATA_mr_v0_1.md:4387-4514`):
  - The struck "as the single quotes were" now has its correction.
  - The fish and zsh quotations match the upstream text I fetched,
    including the RC_QUOTES remark.
  - The serde_json claim is correct.
  - The N-2 argument is sound (above).
  - "zsh and fish are verified against their documentation only, not run"
    is honest.
- **TRACE:** three new rows, each named for its test function. The four
  edited rows describe the `printf` form, and their gate notes match the
  commit message. **FOLLOWUPS:** the summary line matches.
- **Manual** (`45-mr.md:921-934, 987-989, 1047-1048`): it matches the
  output. The example's note line is the exact `CALLS_AS_SCRIPT` text,
  and the call line is in the form printed. One nuance is over-stated:
  r4-N-1.
- **Allowlist:** the new outputs are fixed text (the note, the error) and
  the already-printed public JSON. No secret is added.
- **CRLF:** the heir file is joined with `\n`, and the real output has no
  `\r`. `call_blocks`, `note_before_calls` and the Core row normalise
  `\r\n` first.
- **Vacuity:**
  - `call_blocks` now *asserts* that no line starts `bitcoin-cli`, holds
    `<<'EOF'` or is `EOF`. So a revert to the heredoc fails every
    `call_blocks` user rather than skipping it.
  - `stdin_form` asserts `n > 0`.
  - `jf4_stdin_call_printf_form` reaches each refusal branch: `'`; `"`,
    which serde escapes to `\"`; `\`; `\n`; `\r`.
  - The shell row asserts `seen == (2, 2)`.
  - The one soft spot is that absent shells are skipped silently: r4-M-2
    and r4-N-2.

## Findings

### r4-M-1: the note does not give a way to save the line that works, nor say not to run the heir file

`crates/mr-codec/src/export.rs:202` (`CALLS_AS_SCRIPT`); the same text is
in the manual (`45-mr.md:930-934, 1047`) and in E51.

**Scenario: saving the line in the terminal.** A user on dash, or a heir
who has just been told pasting is unsafe, will most likely save the line
by pasting it into `cat > call.sh`. The terminal cuts that paste the same
way. Probed: a 20,000-byte paste into `cat > got` on a pty gave a
4,096-byte file. `sh call.sh` then stops on the unterminated quote and
nothing runs. That is safe and loud, but the advice fails in exactly the
case it was written for.

**Scenario: running the heir file.** A heir who reads "save the line to a
file and run it with `sh <file>`" may run the heir file itself, since it
is already a file.
- **sh and bash:** they stop at line 4 or 5 with a syntax error, after
  trying `mr`, `tip:` and `card`.
- **fish:** it reads the prose's `(…)` as command substitutions, and its
  behaviour on the file is unverified.

**Fix.** Name the extraction and the boundary. For example: "… rather
than pasting it: `grep '^printf ' <file> > calls.sh` takes the call lines
from the heir file, or from this output saved with `> out.txt`; replace
`<name>`, then run `sh calls.sh` or `fish calls.sh`. Do not run the heir
file itself." Update the manual in lockstep, and the row's `SCRIPT_NOTE`.

### r4-M-2: fish (and zsh) are never executed, here or in CI

`crates/mr-cli/tests/jf_items.rs` (`shells()`, `jf4_export_printed_call_runs_in_sh`);
`.github/workflows/ci.yml:76`, the `test` job.

**Why it matters.** r3-I-1 exists because of fish, the owner's shell.
The row runs fish only "where present", and neither this box nor
`ubuntu-latest` has fish or zsh. So the support rests on documentation
alone. I found no fault in it (point 1), but a fish-specific surprise
would ship unseen. That could be a tokenizer limit on a 330 kB token, a
fish-version printf difference, or `--no-config` behaviour.

**Fix.** In CI's `test` job, add `sudo apt-get install -y fish zsh`.
Give the row an env switch (for example `MR_REQUIRE_SHELLS=1`) under which
a missing `zsh` or `fish` fails instead of being skipped, and set it in
CI. As an alternative, have Brian run the row once on his machine with
fish installed, and record the result in TRACE.

### r4-N-1: the manual says bash's readline takes a long paste "whole"

The text is at toolkit `45-mr.md:932` ("bash's readline takes it whole").
E51 r3-M-1 itself records that in bash "a paste sent before the prompt
was ready was cut at about 4 kB". **Fix:** "bash's readline usually takes
it whole".

### r4-N-2: `shells()` treats any failure as "not installed"

`jf_items.rs`, `shells()`: `<shell> <flags> -c true` failing for any
reason drops the shell silently. A broken fish or zsh is skipped as
absent, as is a fish older than 3.3.0, which lacks `--no-config` (fish
`CHANGELOG.rst`, 3.3.0). That is a narrow case: Ubuntu 22.04's 3.3.1 has
the flag. **Fix:** skip only on `ErrorKind::NotFound` from `spawn`, and
fail on any other non-success.
