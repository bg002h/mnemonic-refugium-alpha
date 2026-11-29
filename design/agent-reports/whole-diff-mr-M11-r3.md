# Whole-diff review r3: confirmation of the M11 r2 fold

- **Repo:** `/home/claude/refugium-build`, branch `claude/project-thread-o0042a` at `f5f59fa`
- **Fold commits:** `8cf5584` (RED), `b91bc3b` (GREEN), `f5f59fa` (docs, TRACE)
- **Diff reviewed:** `git diff 380ec3b f5f59fa`, plus mnemonic-toolkit `1df6dff` against `b2a5c65` (`45-mr.md`)
- **r2 report:** `design/agent-reports/whole-diff-mr-M11-r2.md` (GREEN with fixes: 2 Important, 2 Minor, 2 Nit)
- **Reviewer:** the r2 reviewer, 2026-09-29.
  - No source file was modified.
  - The probes used the built `target/debug/mr` and the fixture strings r2 left in `target/tmp/r2probe/`.
  - The existing `target/` was reused. Nothing was built with `--release`, and nothing was written under `/tmp`.

## Verdict

**GREEN with fixes: 0 Critical, 0 Important, 3 Minor, 2 Nit (all new).**

- **r2 findings:** all six are fixed.
  - N-I-1 and N-I-2 were probed with the `mr` binary.
  - N-m-1, N-m-2, N-n-1 and N-n-2 were checked by reading the diff and by probes.
- **New findings:** none is a safety regression. The one that users will hit most is cosmetic but confusing (N3-m-1). The clap-error scrub also replaces the verb name and substrings of clap's own text, because `member`, `address`, `current`, `verify`, `repair` and `upgrade` are BIP-39 words.
- **The kept `units` behaviour:** the template-parse error can leak a secret in practice (N3-m-2). It quotes a bare xprv, a WIF key, hex entropy, or a phrase joined by hyphens.

## Gates

Each gate ran once, with its output captured to a file. nextest is not installed, so the test gate is the CLAUDE.md fallback. Every gate exited 0.

| Gate | Result |
|---|---|
| `cargo test --locked --workspace` | **1,035 passed, 0 failed, 1 ignored**: 1,032 plus r2's 3 rows |
| `cargo test --locked --doc` | 1 passed |
| `cargo fmt --check` | clean |
| `cargo clippy --locked --all-targets -- -D warnings` | clean |
| `RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features` | clean |
| `bash ci/repro/vendor-freshness.sh` | OK: md-codec 433 files, miniscript 98, both grounded |
| TRACE rows by exact name | **225 of 225 `ok`**, each once. That is every `m11_*` name in a TRACE table row, less the 8 file-prefix entries and the retired `m11_member_forspend_network_warn`, which leaves 222 and matches TRACE's M11 count, plus the 3 M10b E44 confirm rows |

## r2 findings

| r2 | Status | Evidence |
|---|---|---|
| **N-I-1** an ms1 string given as the card is echoed | **Fixed** | See the first probe list below |
| **N-I-2** a write error exits 0 | **Fixed** | See the second probe list below |
| **N-m-1** comma-joined phrases, a forgotten verb, a flag value | **Fixed**, with the gaps in N3-m-1 and N3-m-3 | See the third probe list below |
| **N-m-2** the manual's Secrets row | **Fixed**, with two statements still too strong (N3-m-2, N3-m-3) | toolkit `1df6dff` names every refused kind, the `units` caveat, the usage-error scrub and argv. The Streams row now names the write-error rule |
| **N-n-1** the guard is English-only and splits on single spaces | **Fixed** | `secret_hits` checks runs of every BIP-39 list. It flags 4 or more words between whitespace of any kind, and 12 or more between any non-letters. The self-test plants tab-separated, double-spaced and comma-joined phrases, a French phrase and four French words |
| **N-n-2** the order in `print` | **Fixed** | The `Report::print` doc pins the fixed order |

**N-I-1 probes.** Each of the 7 verbs was given an ms1 string, an mk1 string, a phrase joined by commas and one joined by tabs, as its card argument.
- Each probe exits 2 and names only what the value looks like; no seed word or secret is echoed.
- A French 12-word phrase is refused the same way.
- `member`, `address` and `current` also refuse an xprv, hex entropy or a hyphen-joined phrase without echoing it.
- A bare `5` still gets the named-flags hint.
- Valid invocations are unchanged: `decode` and `units` of a real card exit 0, as does `--help`.

**N-I-2 probes.**
- **Writes to `/dev/full` exit 1** with `mr: cannot write the output: No space left on device (os error 28)`. This holds for `decode`, `member --for-spend`, `repair`, `--help`, `member --help` and `--version`.
- A verb that is already failing keeps its own code.
- **A real broken pipe exits 0,** with no panic and no write-error line. Probed with `| head -c1` on `decode`, `member --for-spend` and `--help`, and with stderr piped into `head -c1`.
- The `/dev/full` row checks both a verb and `--help`.

**N-m-1 probes.** In every case below, the value is replaced by `<seed words (n words, not echoed)>` or `<an ms1 string …>`, and the exit code stays 2:
- a phrase with the verb forgotten, whether space-, tab- or comma-joined, English or French;
- a phrase given as a single-word "verb";
- a phrase given as the value of `--epoch`, `--epoch=…`, `--network`, `--lead`, `--as` or `--set-id`;
- a phrase given as an unknown `--flag`.

`--seed-language "1=<phrase>"` is the exception: see N3-m-3.

**clap error rewriting.**
- **Exit codes are kept:**
  - `e.exit_code()` is passed through: 2 for usage errors;
  - `--help`/`--version` go through `e.print()`: 0, or 1 on a write error;
  - `mr` with no arguments exits 2 and prints its help to stderr, as before.
- **A valid invocation cannot become an error.** `Cli::try_parse` has the same grammar as `parse`, and the scrub runs only on the `Err` arm.
- **Non-secret messages are mostly kept.** Examples: `unrecognized subcommand 'decod'` with its "similar subcommand" tip, `invalid value 'x' for '--epoch <E>'`, and `invalid value '1,2,3d' …`. The loss is described in N3-m-1.

**Other flag values checked.** Keys from `--keys` and `--keys-file` (a phrase, `@0=<phrase>`, an ms1 string), `verify --against` with a phrase or ms1 string, and a `--seeds` phrase that fails (bad checksum, 23 words, a mistyped word). All of these fail with texts that echo nothing.

## New findings

### Minor

**N3-m-1: the clap-error scrub replaces the verb name and substrings of clap's own text.**
- **Where:** `crates/mr-cli/src/common.rs:314-336` (`scrub_clap_error`).
- **What happens:**
  - Every argv token that `seed_like` accepts is replaced everywhere in the rendered text by plain substring `replace`, and that includes the subcommand token.
  - `member`, `address`, `current`, `verify`, `repair` and `upgrade` are BIP-39 English words. So every usage error of those six verbs reads, for example, `Usage: mr <seed words (1 word, not echoed)> --epoch <E> --slot <S> …`.
  - Probed on `mr member`, `mr address` and `mr repair` with arguments missing, on `--sedes=…`, and on an unknown flag.
  - A one-word flag value is replaced inside clap's own text too. `mr decode <card> --network sign` prints `use main, <seed words (1 word, not echoed)>et, testnet or regtest`.
- **Failure scenario:** a user who mistypes a flag is told they typed seed words where the verb goes. They lose the verb name from the Usage line. They may also think a secret was involved when none was, and get alarmed.
- **Fix:**
  - Never scrub a token that is a subcommand name, a flag name or a possible value.
  - Replace only whole quoted occurrences (`'…'`, `"…"`, `` `…` ``) rather than substrings.
  - Add a row that `mr member` with arguments missing still prints `Usage: mr member`.

**N3-m-2: `units` quotes a bare private key, entropy or a punctuation-joined phrase.**
- **Where:** `crates/mr-cli/src/units.rs:20` (the template path); `common.rs:213` (`seed_like` splits on whitespace and commas only); toolkit `45-mr.md:36`.
- **What happens:** `units` passes on any non-`mr1` value that does not look like seed material, and the template parser's `unrecognized name '<value>'` quotes it. Probed:
  - a bare `xprv9s21…` and a WIF `L1aW4a…` are quoted in full;
  - 32-hex-digit entropy is quoted in full;
  - a hyphen-joined 24-word phrase is quoted in full.
  - Private descriptors (`wpkh(xprv…/…)`, `tr(xprv)`, `wpkh(L1…)`) do *not* leak: the key parser's errors do not quote the key.
- **Judgement:** it can leak in practice, though less plausibly than on `member`, because the user has to hand a secret to the template verb.
  - The toolkit manual's Secrets row opens with "`mr` never prints a private key, entropy …". The `units` caveat later in the row ("may quote one that looks like none of these") does not undo that sentence for a reader who stops at it.
  - `mr units <xprv>` is a plausible slip: `units` accepts "template|mr1", and a user may try their "key" to see what it holds.
- **Fix:** on a `units` template-parse error, quote nothing when the value has no `(`, since a bare token is never a template. Alternatively:
  - add to `seed_like`'s refused kinds: tokens starting `xprv`/`tprv`/`yprv`/`zprv`, base58 of 51-52 characters, and all-hex runs of 32, 64 or 128 digits;
  - split phrases on any non-letter.

  Then reword the manual's first sentence to match.

**N3-m-3: a seed-looking value that a value parser quotes only in part escapes the scrub.**
- **Where:** `common.rs:314` (candidates are the whole arg and the `--flag=` value only); `crates/mr-cli/src/seat.rs:55` (`parse_seed_language` quotes the `<lang>` part).
- **Probe:** `mr member <card> … --seeds x --seed-language "1=<24 words>"` prints `unknown wordlist language "animal dish alarm … now"`, with all 24 words.
- **Failure scenario:** unlikely, since it needs a phrase typed into `--seed-language`. But the manual now says "A usage error never echoes a seed-looking argument", and here one does.
- **Fix:** also scrub the parts of each argument split on `=`. Better, after replacing, redact any run of two or more BIP-39 words, and any `ms1` token, still left in the rendered text.

### Nit

- **N3-n-1:** `crates/mr-cli/src/main.rs:230-254` collects the whole argv, `--seeds` values included, into a plain `Vec<String>`. It is dropped without being zeroized. This is a new copy of the seeds that `mr` itself makes, which goes against what I-2 fixed. E45 concedes argv and clap's copies, but not this one. Wrap it in `Zeroizing<Vec<String>>`, or collect only on the error arm.
- **N3-n-2:** with stdout closed (`mr decode … >&-`), `mr` exits 0 and writes nothing. Rust's `std::io::stdout` silently accepts writes to a closed stdout (EBADF), so `Sink` never sees an error. This is a std property, not the fold's. A one-line mention next to E45's write-error reading would make the reading complete.

## Checks that passed (evidence)

- **Write-error mapping.** `main` maps a success (or `REPAIR_CORRECTED`) with a recorded write error to `FAILURE`, and keeps a failing verb's code. `Sink` flushes stdout after each write, so the error is seen before `main` returns; the end-of-run flush that std ignores is not relied on.
- **The `seed_like` card refusal cannot refuse a valid card.** `mr1`/`MR1` values (after leading whitespace) return before any check. mk1 and md1 strings are refused with a pointer to `--keys`.
- **TRACE and E45 bookkeeping.**
  - r2 added 3 rows, so the M11 count is 222 (201 + 18 + 3), and all 225 pass by name.
  - E45's two new readings match the probed behaviour, except for the gaps above.
