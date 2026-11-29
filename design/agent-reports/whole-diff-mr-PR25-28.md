# Whole-diff review r1: spec PR 25 to 28 build (`407f95e..c20a062`, merged at `ef0ec3f`)

Verdict: RED, 0C / 1I / 3M / 3N

The RED comes from one Windows CI hazard. Every spec item is built correctly, and the full gate passes on HEAD ef0ec3f.

## Critical
None.

## Important
**I-1. `m11_member_for_spend_recipe_canonical_strings` runs `sh` with no `#[cfg(unix)]`, so it will probably fail on the Windows CI job.**
- Where: crates/mr-cli/tests/m11_member.rs:1801-1809 (`run_pasted`, `Command::new("sh")`) and the test at :1811-1857.
- Every other test in this crate that spawns a shell is `#[cfg(unix)]`: `run_in` (jf_items.rs:572), `run_script` (jf2_items.rs:~232), and the shell-row helpers. The one other bare `Command::new("sh")` is in the `#[ignore]`d m14 file.
- Failure scenario: CI `test (windows)` runs `cargo nextest run --workspace --all-targets`, and push and PR runs default to the self-hosted Windows VM. ci/self-hosted/README.md §3 installs "Git for Windows (it also provides `bash`)". Git for Windows' default install puts only `Git\cmd` on PATH, which has no `sh.exe`, so `.expect("run sh")` panics and the test fails. Hosted `windows-latest` does put `Git\bin` on PATH, so a `runners: github` run may pass. I could not check the VM's PATH from here, so this is likely rather than proven.
- Fix: put `#[cfg(unix)]` on the test and on `run_pasted` / `printed_member_command`. The canonical-string assertion could stay cross-platform as a separate non-shell check.

## Minor
**M-1. The FIFO classification is covered only when the tests run as root.**
- Mutating `is_fifo` (export.rs:227-231) to return `false` makes every FIFO a `Device`, so another user's FIFO is written through again.
- That mutant is caught only by `m12_export_heir_file_other_fifo_refused`. That test returns early ("not root…") when `chown` fails, which it does on every CI runner: they run as non-root, with no sudo.
- The unit row `m12_heir_plan_other_fifo_refused` tests `heir_plan` alone and still passes under the mutant (confirmed). On CI, the real `heir_kind_of`→`Fifo { owner }` path is never checked.
- Suggestion: add a unix unit test that runs `mkfifo` and asserts `heir_kind_of(&metadata) == HeirKind::Fifo { owner: effective_user() }`. It needs no root.

**M-2. `--heir-file /dev/stdout` is refused when the anonymous pipe was created by another uid, and the message misleads.**
- Where: export.rs:177-187 and 199-210.
- `/dev/stdout` resolves to an anonymous pipe. That pipe's owner is whoever created it, which can differ from the euid when running under `sudo … | gpg`, inside containers (`docker run --user`), or with `setpriv`.
- I confirmed this here: `setpriv --reuid=65534 stat -L /dev/stdout` under a root-created pipe gives `fifo uid=0`.
- `mr` now refuses it with "the `--heir-file` path is a file of another user". This matches the spec's letter ("a terminal or the user's own pipe is written through"; "another user's … FIFO, root included").
- The threat the rule targets, a FIFO planted at a path, cannot apply to an anonymous pipe. A pipe-specific text, or an exemption for `pipe:[…]` fds, is a question for the spec thread.

**M-3. The TRACE's Spec PR 28 build log miscounts the manifest change.**
- Where: design/TRACE_mr_v0_1.md:4340, which says "102 entries lose `"Q1"`".
- 189 entries lose Q1: 102 `["Q1"]` become `[]`, and 87 `["Q1","Q35"]` become `["Q35"]`.
- The manifest diff itself is correct. A structural diff shows the old manifest with every `"Q1"` removed equals the new one exactly.

## Nit
- **N-1.** crates/mr-codec/tests/m4_common/mod.rs:90 still says "under the provisional encoding (Q1)". U's encoding has been normative since `5a12acd`, and Q1 is now closed. A few other test comments keep "Q1" as a historical label (m4_header.rs:2257, 2316; m8_chunks.rs:2175), which is harmless.
- **N-2.** The heir-file TOCTOU path holds up. After `open`, `write_heir` reclassifies the opened fd with `fstat`, under the new rule, before any write. So another user's FIFO swapped in after `heir_check` is refused before a byte is written. Paths through symlinks are refused too (tested).
  - The leftover risk is a hang, not a leak: a swapped-in reader-less FIFO blocks the `WriteThrough` open. This is unavoidable under the spec's "a FIFO with no reader waits", and was there before this build.
  - There is no O_NOFOLLOW, by design: links are followed like a shell's `>`. `Create` uses O_CREAT|O_EXCL, which does not follow a planted link.
- **N-3.** `m12_export_heir_file_other_fifo_refused` spends about 10 s in `join_fifo_reader`'s 5 s poll, twice. Its header comment has one over-long line (fmt passes, since it is a comment).

## What I checked
**Gate on HEAD ef0ec3f.** Outputs are in /home/claude/refugium-build/pr25-review-*.txt.

| Command | Result |
|---|---|
| `cargo test --locked --workspace --no-fail-fast` | EXIT 0: 2155 passed, 0 failed, 31 ignored |
| `cargo test --locked --doc` | 1 passed |
| `cargo fmt --check` | EXIT 0 |
| `cargo clippy --locked --all-targets -- -D warnings` | EXIT 0 |
| `RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps --workspace` | EXIT 0 |
| CI's doc variant, `--document-private-items --all-features` | EXIT 0 (pr25-review-rustdoc-private.txt) |
| `bash ci/repro/vendor-freshness.sh` | OK: md-codec 433 and miniscript 98 files grounded |

**Root-only rows.** This box runs as root, so `m12_export_heir_file_other_fifo_refused` ran its full path (`chown` 4242, `mknod` 1,3 device) and passed. So did `jfm_export_heir_file_unwritable_refused_before_output`, whose FIFO is now chowned to 65534.
- On non-root CI the m12 row skips correctly (`chown` returns EPERM, then early return), so it does not fail; the gap is M-1. The jfm change matters only as root.
- If the `mknod` fails, the device case is skipped.
- Windows: `is_fifo` and `is_socket` have non-unix stubs, both integration tests are `#[cfg(unix)]`, and the unit row is portable. I found no compile hazard by inspection; I could not cross-check, since no Windows target or toolchain is installed. The runtime hazard is I-1.

**Mutation tests.** Log: pr25-review-mutation.txt. I reverted each GREEN change, ran the row, and restored with `git checkout`; the tree is clean afterwards. Each mutant fails the named row(s):

| GREEN change reverted | Rows that fail |
|---|---|
| another user's FIFO written through again | `m12_heir_plan_other_fifo_refused` (and the integration row) |
| `is_fifo` returns `false` | only the root-run `m12_export_heir_file_other_fifo_refused` (M-1) |
| `member` prints `a.card` as typed | `m11_member_for_spend_recipe_canonical_strings` |
| plates note says `--network mainnet` | `m11_verify_plates_for_mainnet_network_main` |
| `fee_rate` dropped | `m11_member_for_spend_sendall_fee_rate` |
| `fee_rate` moved before `psbt` | `m11_member_for_spend_sendall_fee_rate` |
| step (3) leads with walletcreatefundedpsbt again | `m11_member_for_spend_recipe_leads_with_sendall` |
| `VERSION` set to 1 | `m1_q1_closed_layout_normative` |
| `SET_ID_TAG` changed | `m7_id_setid_hash`, `m7_id_corpus_committed`, `m7_id_bundle_self_ref_refused` |

**Spec conformance.**
- PR 25 (2): `plates.rs:1304`. No other `--network mainnet` text is left in mr sources.
- PR 25 (10): `heir_plan` matches "another user's FIFO refused with the regular-file text; own FIFO and devices written through", root included. Sockets are still refused.
- PR 25 (11): `member.rs:473` uses `canonical_card_strings`. These contain only codex32 characters (separators stripped, lower case), so they are shell-safe when pasted. Other verbs that echo the card (`address`, `current`) already used canonical strings.
- PR 26:
  - Each `sendall` line's options end `,"psbt":true,"fee_rate":FEE_RATE}'`, with FEE_RATE unquoted as a capital placeholder. That is valid JSON once filled, and stays inside the single quotes for bash, zsh, dash and fish.
  - The prose names `"fee_rate"` in sat/vB for walletcreatefundedpsbt. Core's `sendall` options accept `fee_rate` (sat/vB) alongside `psbt`.
  - Q40 doc comments now cite "Accept both"; `CardStubs::shown` keeps the two-stub message as *default*, as the spec says.
- PR 27: step (3) leads with `sendall` and then gives the walletcreatefundedpsbt alternative. Every UTXO is an input, `add_inputs` false, `subtractFeeFromOutputs` [0], a `fee_rate`, and the lock fields are explicit with the `locktime` 0 warning. This matches §7a L12699-12710. The wording is the build's *default*, and FOLLOWUPS records that.
- m14: `printed_sendall_options` asserts the `fee_rate` placeholder and fills in 2. `m14_regtest_sweep_sendall` pins the new opening and `fee_rate` 2. These rows were not run (no bitcoind).
- PR 28:
  - The five constants are renamed with their values unchanged (3, 0, PrefixedSha256, `b"mr1/set"`, 8).
  - The registry holds only `PROVISIONAL_PR` (Q35), and `Question::Q1` is removed.
  - No `PROVISIONAL_` name other than Q35's `PROVISIONAL_PR` / `PR_IS_PROVISIONAL` and the derivation notice is left.
  - No vector bytes changed; only manifest.json changed in tests/vectors, and the committed-corpus tests pass.

**ef0ec3f merge (N3).** It does not touch `handout.rs` or the recipe. Its `member.rs` changes ("your seed" marking, `MIGRATE_ON_SPEND` only when the card has an epoch axis) and `export.rs` changes (message texts, the exhaustive-size hint) do not interact with the heir or recipe changes. The full suite passes after the merge.

**Secrets.** The new output carries only card strings, placeholders (SEED_n, MK1_PLATES, FEE_RATE) and xpub-side data. The new code adds no Debug and prints no seed, word or xpriv.

**TRACE.** I re-parsed 8-column rows, keeping escaped `\|` inside cells and leaving out RETIRED rows.
- From 407f95e to c20a062: M1 6→7 (A +1), M11 243→247 (O +4), M12 141→143 (P +2). The build reports deltas of +1, +4 and +2, which matches.
- Q1-gated rows: 38 at 407f95e (M1 1, M4 17, M6 2, M7 10 with 2 of them "Q1, Q35", M8 3, M11 2, M13a 3), 0 after.
- The reported gap is pre-existing. At 8617ef9 the parse gives M3 98 / M10a 260 / M11 243 / M13a 322, against the table's 97 / 257 / 242 / 314, so it was not introduced here.
- All 7 new row names match real tests exactly, with no duplicate names.
- Each new row's spec anchor matches the HEAD spec text at its cited line: L9416, L12324, L12692, L12689, L12701, L12955.

**FOLLOWUPS and plan.** The Q1 entry is marked resolved at `fc96b48`, and the new residuals entry is accurate.

**Manual.** mnemonic-toolkit `2034056` follows every changed text: the Network row note, the `export --heir-file` FIFO rule, member's canonical strings, step (3) leading with `sendall`, and the `fee_rate` in both routes. HEAD 03741f1 keeps them and is clean. No other chapter prints `mr` recipe or FIFO text.

**State.** Neither repo has commits, pushes or leftover changes.
