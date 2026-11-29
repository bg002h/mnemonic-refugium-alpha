# Whole-diff review: JF2 items R2-1, R2-2, round 2

**Scope.** The review r1 fold, mnemonic-refugium `c36297e..854642e` (RED
`df1c697`, GREEN `ad7286d`, docs `854642e`), and toolkit `fdefaad`
(`docs/manual/src/40-cli-reference/45-mr.md`). I also re-read the whole batch
diff `69f6353..854642e` to check whether the fold broke anything. Inputs: the
r1 report (`whole-diff-mr-JF2-items-1-2-r1.md`: 0C/1I/2M/2N), errata E52
"review r1 fold", and TRACE.

**VERDICT: GREEN, 0 Critical / 0 Important / 2 Minor / 2 Nit.**

## Gates run (on 854642e, this checkout)

- `CARGO_INCREMENTAL=0 cargo test --locked --workspace --no-fail-fast`, run
  once and captured to `target/tmp/jf2b1-r2.txt`: **1,889 passed, 0 failed,
  30 ignored**, exit 0. This matches the count in E52, TRACE and FOLLOWUPS.
- `cargo fmt --check`: clean. `cargo clippy --locked --all-targets -- -D
  warnings`: clean.
- The batch's 11 TRACE rows, run by exact name (`-- --exact`; nextest is not
  installed here): **11 of 11** passed. Nine are in `mr-cli --test jf2_items`
  and two (`jf2_2_read_key_merged_records_hint`,
  `jf2_2_unhardened_record_warning`) are in `mr-codec --test jf2_items`. Every
  TRACE row name exists as a test function, and the 4 new rows match their
  TRACE rows.
- CI for `854642e` (run 36976188013) passed linux, windows, clippy, fmt, doc,
  vendor, and **regtest (Bitcoin Core 31.1)**. macOS was skipped, as on
  earlier runs. The RED commit `df1c697` failed CI, which is expected.

## External facts checked against source (Bitcoin Core v31.0 and v31.1)

I fetched `src/common/args.cpp`, `src/common/settings.cpp`,
`src/common/config.cpp`, `src/bitcoin-cli.cpp`, `src/chainparamsbase.cpp` and
`src/util/exception.cpp` at tag v31.0. `args.cpp` and `bitcoin-cli.cpp` are
byte-identical at v31.1. The `settings.cpp` changes at v31.1 touch only
settings-file write and error texts.

- `GetChainArg` (`args.cpp` L822-852) reads each of `-regtest`, `-signet`,
  `-testnet` and `-testnet4` through `common::GetSetting(..., section "",
  get_chain_type=true)`. That call merges the command line and the config
  file's default section into **one** value. For chain-type settings, the
  later (command-line) value wins (`settings.cpp` L166-169, L190-193). It then
  adds `GetArg("-chain").has_value()`, also one merged value, and throws past 1
  (L839-840).
  - **Boolean, same network** (`signet=1` in the file, `-signet` printed):
    one setting, count 1, **accepted**. This also holds for `testnet=1` with
    `-testnet`, `regtest=1` with `-regtest`, and `testnet4=1` with a
    hand-substituted `-testnet4`.
  - **Boolean, another network** (`testnet4=1` with `-testnet`): count 2,
    **refused**.
  - **`chain=` in the file plus a printed boolean**, for any chain, the same
    one included: count 2, **refused**.
  - **`-chain=X` on the command line plus `chain=X` (or `chain=Y`) in the
    file**: `-chain` is one merged setting, count 1, **accepted**, and the
    command line wins. **`-chain=X` on the command line plus a boolean line in
    the file**: count 2, **refused**. Neither printed form, the boolean or
    `-chain=`, agrees with both styles of file, so keeping the boolean option
    and adding a note is a sound reading.
  - E52's corrected sentence ("any `chain=` line … for the same chain or
    another, and another network's boolean line … make Core refuse every
    printed call; only the same network's boolean line … agrees") is
    **correct**.
- Where the throw happens. See M-2 below: E52 cites the wrong line and the
  wrong print path. The user-visible text and the exit code are as the note
  says.
- Fish safety. The note is prose in the heir file's head and on stdout. The
  manual says outright "do not run the heir file itself, which is not a
  script", and the call lines are copied with `grep '^printf '`, which no
  note line matches (they start `network`/`bitcoin.conf:`). The remedy, "drop
  `-signet`", removes one bare word from a call. What remains is the
  already-reviewed single-quoted JSON plus bare options, which is still valid
  in bash, zsh, sh and fish.

## Critical

None.

## Important

None.

## Minor

**M-1. The bitcoin.conf note tells a user whose file selects a *different*
network to drop the option. That points the calls at the wrong chain.**

- **Where:** `crates/mr-codec/src/export.rs` `conf_note` (the
  `format!` text: "…or another network's line such as `testnet4=1`), Core
  refuses a second choice (…): drop `{flag}` from each call here, and the
  file's choice applies"). The same text is in the manual (`45-mr.md` export
  paragraph and example) and in E52 "review r1 fold" I-1.
- **Problem:** On testnet, the example `testnet4=1` is exactly the case where
  dropping `-testnet` is right, because testnet4 shares keys and addresses. On
  signet and regtest, "another network's line such as `testnet4=1`" means the
  user's node is **not** on the run's network. Before the fold, Core's refusal
  protected that user. Now `mr` tells them to remove the option, "and the
  file's choice applies". `scantxoutset` then scans testnet4's UTXO set for
  signet descriptors. A tpub descriptor is valid on both chains, so the scan
  runs, finds nothing, and can read as "no funds". This affects only the test
  networks: main prints no option and no note.
- **Repro (by source):** `bitcoin.conf` contains `testnet4=1`, and the run is
  `mr export … --network signet`. The printed `… | bitcoin-cli -signet -stdin
  scantxoutset start` is refused (count 2). With `-signet` dropped as the note
  says, the call reaches the testnet4 node and returns `"success": true` with
  no UTXOs.
- **Fix (wording only):** limit the remedy to a file that selects the run's
  network. For example: "…if it selects this network (a `chain=signet` line),
  drop `-signet` …; if it selects another, this node is not on signet". On
  testnet: "a `chain=test` or `chain=testnet4` line, or `testnet4=1`". The r1
  report suggested the broader wording, so this is a refinement of r1's own
  fix, not a fold error.

**M-2. E52 "review r1 fold" I-1 misplaces where Core throws and how it prints
the error.**

- **Claim in E52:** "`bitcoin-cli` reads its config files (L182,
  `ReadConfigFiles`) before it selects the chain (L188,
  `SelectBaseParams(gArgs.GetChainType())`, whose exception it prints as
  'Error: …' and exits 1, L189-191)".
- **What the source shows:** `ArgsManager::ReadConfigFiles` itself calls
  `GetChainTypeString()` (`common/config.cpp` v31.0 L162), right after it
  parses the main config file (L146-149) and before it resolves the includes.
  `GetChainTypeString` calls `GetChainArg`, so with a conflicting file the
  throw happens **inside** `ReadConfigFiles`, at L182 of `bitcoin-cli.cpp`.
  L188 is never reached. `config.cpp` has no `try`, so the exception reaches
  `main`'s `catch` around `AppInitRPC` (`bitcoin-cli.cpp` L1337-1348). That
  `catch` prints it through `PrintExceptionContinue`
  (`util/exception.cpp`): `************************` / `EXCEPTION:
  St13runtime_error` / `Invalid combination of -regtest, -signet, -testnet,
  -testnet4 and -chain. Can use at most one.` / `bitcoin in AppInitRPC()`. It
  is not printed as `Error: …`.
- **Impact:** None on the code or the printed note. The note quotes only the
  message, which appears verbatim, and the exit status is still
  `EXIT_FAILURE`. The erratum, however, says it was "checked against Core's
  source", and its provenance is wrong. CLAUDE.md requires external protocol
  facts to be correct against source text.
- **Fix:** correct the sentence in E52, for example "`ReadConfigFiles`
  (`bitcoin-cli.cpp` L182) itself evaluates the chain (`common/config.cpp`
  L162) once the file is parsed; the throw reaches `main`'s catch
  (L1342-1344), which prints it in an `EXCEPTION:` block and exits 1".

## Nit

**N-1. "The card's chain option" remains in the design records that N-2's
fold did not cover.** These are the E52 R2-1 heading
(`SPEC_ERRATA_mr_v0_1.md` L6163, "names the card's network"), L6248, the
TRACE row for `jf2_1_export_calls_name_network` (`TRACE_mr_v0_1.md` L3455),
and FOLLOWUPS R2-1 (L667). r1 N-2 named only the manual and the code comments,
and both are fixed. If these are left as they are, the reader has to know that
they mean the run's `--network`.

**N-2. The manual's export example places the call notes one block early.**
`45-mr.md` (example, after `# epochs 0 … 7 …`) shows the two notes straight
after the epochs line. Real stdout (`m12_golden__export_oh_plates.snap`) has
the `seat @0/@1: confirmed …` and `seatings: …` lines between them. The
example elides other lines elsewhere, but here it implies an order the code
does not produce.

## r1 findings: fold verified

- **I-1 (bitcoin.conf conflict). Fixed.** `export::conf_note` prints on
  signet, testnet and regtest, and not on main (`chain_option` empty). It
  appears once on stdout and once in the heir file, directly after the network
  line and the testnet note (heir file lines 2-3/2-4). It quotes Core's
  message character for character (`args.cpp` L840). The testnet note now
  ends ", unless your bitcoin.conf selects the network (next line)", and the
  bitcoin.conf line is the next line in both outputs. The owner's
  "-testnet plus note" ruling is kept. The E52 R2-1 sentence was corrected in
  place and is accurate (see above). `jf2_1_export_conf_chain_note` covers all
  four networks and the heir file position. Remaining issues are wording only
  (M-1, M-2).
- **N-1 (notes on a refused run). Fixed.** `crates/mr-cli/src/export.rs`:
  the network line is printed early, and `call_notes` is printed only after
  the `nothing to export`/no-member refusal (the only `return Err` before the
  calls). Between that point and the calls, `run` has no early `return Ok`. A
  refusal by `quick_calls`/`history_calls` after the notes (JSON with `'` or
  over-size) is unreachable in practice. The heir file is written only on the
  calls path, so its head keeps both notes after the network line.
  `export_kfact_refused.snap` loses the note, and
  `jf2_1_export_refused_run_no_call_notes` pins that.
- **M-1 (manual `--keys '@i=<key>'`). Fixed.** `45-mr.md` L61 now reads
  `--keys "@i=<key>"`. No remaining `'@`/`'[` record form: the only match is
  L319, `--seat '@m=…'`, which is an mk1 id and not a record.
- **M-2 (stripped records). Fixed, as a warning.** `plates::unhardened_record_warning`
  fires when a record has at least one path step and none of them hardened.
  It does not fire for plates, for the master's empty path, or for any path
  with a hardened step. `keys::one` calls it, so `--keys`, `--keys-file` and
  `--sibling-keys` are all covered. All 7 call sites thread `Report` through:
  address, create (twice: `read_all` and `keys.read`), export, member, verify,
  and `KeyArgs::read`. The `r` that shadowed `md_codec` in `sibling::read_one`
  was renamed to `decoded`. No leftover call uses the old signature, because
  clippy and the build pass.
  - **Output order:** the warning goes to `Report::warnings` (stderr, deduped)
    and adds no stdout line. Key reading produced no warnings before, so the
    order of existing warnings is unchanged when no record is unhardened. The
    snapshots confirm no other movement.
  - **E47:** the text names `{what}: key {position}` and quotes no record,
    path or key. The example path in the hint is a fixed literal.
  - **False positives:** `upgrade` cards keep an md1's explicit paths (§3
    L3882-3884), and md1 does not require hardening. A user who supplies such
    a key, or a `--sibling-keys` key of an md1 sibling, at an all-unhardened
    origin path gets a warning on every run. Standard descriptor-wallet
    origins (BIP 44/48/49/84/86, and Refugium's own) all have hardened
    steps, so this is a rare corner. The warning is stderr only, does not
    change the exit code, and is phrased conditionally ("if a shell stripped
    its `'`s"). That is acceptable, not noisy. Its clause "unlike every
    Refugium path" is true of the convention. The owner's choice of warn
    versus refuse is recorded in FOLLOWUPS.
  - **Scope of the shell scenario:** a record with an odd number of `'`s,
    typed unquoted on its own, leaves the shell waiting at a continuation
    prompt and never reaches `mr`. The two reachable cases are both covered:
    merged records (R2-2's hint) and stripped records (this warning).
- **N-2 ("the run's `--network`"). Fixed** in the manual (two places), in the
  code comments (`export.rs` x2, `codec export.rs` `chain_option`, the
  `m14_regtest.rs` comment) and in the test comments. The design records are
  not changed (N-1 above).

## Whole batch re-read (69f6353..854642e): nothing broken by the fold

- **Snapshots:** each of the 5 changed `m12_golden` export snapshots changes
  only as intended. The testnet note is removed from its old position (after
  `network:`) and re-added, with its new clause, after the seating lines. The
  bitcoin.conf line follows it. `export_kfact_refused` loses the note. No
  descriptor, call, JSON or count line changed.
- **The testnet note's text** is pinned identically in
  `jf2_1_export_network_line`, `jf2_1_export_conf_chain_note`'s helper,
  `export::TESTNET4_NOTE`, the manual and E52.
- **The Core row** `jf4_regtest_printed_scan_call_runs` reads no note line
  (`m14_regtest.rs` grep). Its node has no `bitcoin.conf`, so the conflict
  cannot occur there, and Core 31.1 CI passed it.
- **E52 fold spec citations** are correct: §3 L3797-3806 (the path
  convention), L3882-3884 ("Cards without the convention"), and §7
  L8806-8808 ("a key at any other path is refused, naming the path to export
  it at").
- **Manual vs code:** the bitcoin.conf note, the amended testnet note and the
  warning text (with an ellipsis) match the code verbatim.
- **TRACE:** 4 new rows. Their names, kinds and spec lines are consistent with
  the tests, and the fold log in TRACE quotes 1,889 and "4 of 4".
