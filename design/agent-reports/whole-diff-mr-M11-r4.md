# Whole-diff review r4: confirmation of the M11 r3 fold

- **Repo:** `/home/claude/refugium-build`, branch `claude/project-thread-o0042a` at `42ae21d`
- **Fold commits:** `fd08146` (RED), `cdc4272` (GREEN), `42ae21d` (docs); toolkit `b34d6a9` (`45-mr.md`)
- **Diff reviewed:** `git diff f21dc13..42ae21d`
- **r3 report:** `design/agent-reports/whole-diff-mr-M11-r3.md` (3 Minor, 2 Nit)
- **Method:** adversarial probes of the built `target/debug/mr`. No source file was modified; the existing `target/` was reused, nothing was built with `--release`, nothing was written under `/tmp`.

## Verdict

**GREEN.** 0 Critical, 0 Important, 0 Minor, 2 Nit (new, cosmetic). All five r3 findings are fixed and no regression was found.

## Gates (each run once, output captured under `target/tmp/r4/`)

| Gate | Result |
|---|---|
| `cargo test --locked --workspace` | 1,039 passed, 0 failed, 1 ignored (exit 0) |
| `cargo fmt --check` | clean |
| `cargo clippy --locked --all-targets -- -D warnings` | clean |
| M11 TRACE rows by exact name (`-- --exact <names>`) | 227 names in TRACE M11 rows, 226 `ok`; the one absent is the retired `m11_member_forspend_network_warn`. 226 live rows, as expected |

## r3 findings

| r3 | Status | Evidence |
|---|---|---|
| **N3-m-1** scrub eats verb names | **Fixed** | `member`, `address`, `current`, `verify`, `repair` with arguments missing or an unknown flag print `Usage: mr <verb> ...`. `--network sign` lists `signet` intact (the user's own `sign` is replaced, see N4-n-2). A 12- or 24-word seed is not echoed as a bare token, a flag value, after `=`, comma-joined, hyphen-joined, as an unknown `--flag`, as `--flag=`, in `--lead`, `--epoch`, `--as`, or as an unknown subcommand. |
| **N3-m-2** `units` quotes secrets | **Fixed** | `units` given an xprv, a tprv, WIF (compressed, uncompressed, testnet), hex of 32, 64 and 128 digits, a hyphen-joined and a comma-joined 24-word phrase prints only the kind. A real template still works. Inside a template, `wsh(ms1...)` becomes `<an ms1 string (not echoed)>`; the key parser's own errors do not quote keys. |
| **N3-m-3** `--seed-language "1=<words>"` | **Fixed** | Space-, comma- and hyphen-joined 12/24 words: each word is replaced (comma-joined shows twelve `<seed words (1 word...)>` tokens, ugly but safe). |
| **N3-n-1** argv copy | **Fixed** | `main.rs` copies argv into `Zeroizing<Vec<String>>` on the `Err` arm only (see N4-n-1 for a residual). |
| **N3-n-2** closed stdout | **Fixed (recorded)** | E45 states it truthfully. `strace` of `mr --version` with fd 1 closed: `poll(...) = 1 ([{fd=1, revents=POLLNVAL}])`, then `openat("/dev/null", O_RDWR) = 1`, before the `write(1, ...)`. That is std's `sanitize_standard_fds`, so the claim is accurate for std on Unix. The Windows sentence is a std property as stated. Toolkit `b34d6a9` matches. |

## Regression checks

- Valid invocations are unchanged: the scrub runs only on `Try::Err`; `--version`, `decode --help`, `units` of a template and `decode` of a card work.
- Non-secret messages stay readable: `unrecognized subcommand`, `invalid value ... for '--epoch <E>'`, the usage lines and the `use main, signet, testnet or regtest` list are intact.
- Panic probes (`units` and the scrub with `é`, `日本語(`, lone quotes, `é=,,'"`, unbalanced quotes) exit cleanly with no panic; the string slicing in `redact_secrets` and `scrub_clap_error` stays on char boundaries.

## Findings

### Nit

**N4-n-1 (residual copy).** `crates/mr-cli/src/common.rs`, `scrub_clap_error` (the `cands: Vec<(String, String)>` built from `c.to_owned()`), and `main.rs` (`e.render().to_string()` and the `text` result).
- Failure scenario: on a usage error the seed-looking values are copied again into plain `String`s that are not zeroized. The process exits at once, so the exposure is only a core dump or swap image in that instant.
- Fix, if wanted: hold `cands` and `text` in `Zeroizing`. E45 could say "argv and clap's copies" also covers the scrub's candidates.

**N4-n-2 (readability).** `common.rs` `scrub_clap_error`: a one-word non-secret value that is a BIP-39 word is hidden. `mr decode <card> --network sign` prints `invalid value '<seed words (1 word, not echoed)>'`.
- Failure scenario: the user's typo is not shown back, so a `sign` for `signet` looks like a seed leak. The rest of the message (`use main, signet, testnet or regtest`) still says what to do.
- Fix, if wanted: do not treat a lone word as seed-like when scrubbing a flag value that clap already quotes (require 2 or more words, as `secret_kind` does).
