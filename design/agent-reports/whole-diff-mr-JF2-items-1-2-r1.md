# Whole-diff review: JF2 items R2-1, R2-2, round 1

**Scope.** mnemonic-refugium `69f6353..97476bf` (RED `8ccd947`, GREEN
`8751e4e`, docs `97476bf`) and toolkit `2412907`
(`docs/manual/src/40-cli-reference/45-mr.md`). Sources: FIXLIST-r2 R2-1 and R2-2;
errata E52; TRACE "Journeys re-run fix log (phase JF2, errata E52)".

**VERDICT: NOT GREEN, 0 Critical / 1 Important / 2 Minor / 2 Nit.**

## Gates run (on 97476bf, this checkout)

- `CARGO_INCREMENTAL=0 cargo test --locked --workspace --no-fail-fast`, one run
  captured to `target/tmp/jf2b1-review.txt`: **1,885 passed, 0 failed, 30
  ignored**, exit 0. This matches the GREEN commit's count, so the final tree
  agrees with it.
- `cargo fmt --check`: clean. `cargo clippy --locked --all-targets -- -D warnings`: clean.
- The 7 TRACE rows by exact name: **7 of 7** passed. Six are in
  `mr-cli --test jf2_items` and one is `jf2_2_read_key_merged_records_hint` in
  `mr-codec --test jf2_items`. `cargo-nextest` is not installed in this
  container, so the rows ran under `cargo test -- --exact`. Every TRACE row name
  exists as a test function.
- CI for `97476bf` (run 36972213985) passed every job: linux, windows, clippy,
  fmt, doc, vendor, and **regtest (Bitcoin Core 31.1)**. That job runs
  `scripts/regtest-spend/run.sh` with `MR_REQUIRE_BITCOIND=1` and
  `--run-ignored all`, so `jf4_regtest_printed_scan_call_runs` ran against
  Core. It was not skipped. I could not download the job log (the blob store
  returned 403).

## External facts checked against source

- Bitcoin Core `src/chainparamsbase.cpp`, at tags v28.0 and v31.0 and on master:
  `-testnet` is "Use the testnet3 chain. Equivalent to -chain=test. Support for
  testnet3 is deprecated …". It is still present on v31.0 and master.
  `-testnet4` is present from v28.0 (v27.0 has no `testnet4`). `-signet` and
  `-regtest` are present. E52's claims here are correct.
- `src/bitcoin-cli.cpp` v31.0: `-stdin` and `-rpcwallet` are options (L107-108).
  `ReadConfigFiles` (L182) comes before `SelectBaseParams(gArgs.GetChainType())`
  (L188). The command line's leading `-` arguments are options, so
  `bitcoin-cli -testnet [-rpcwallet=W] -stdin <method>` is well-formed.
- `src/common/args.cpp` v31.0 `GetChainArg` (L822-852). See I-1.
- fish documentation, "Quotes": "Between double quotes, fish only performs
  variable expansion and command substitution in the `$(command)`." Single
  quotes allow only `\'` and `\\`, and `[` is not a fish glob. In bash, zsh and
  POSIX sh, double quotes treat only `$`, `` ` ``, `\` and `"` specially, and
  bash and zsh also treat `!` specially when interactive. A record holds only
  hex, `/`, digits, `'`, `h`, `[`, `]`, `@`, `=` and base58 (alphanumerics), so
  no character in it is special inside double quotes in any of the four
  shells. A base58 xpub can never contain `!`, `$` or a backtick. zsh and fish
  are not installed here; the rows skip them, and TRACE and E52 say so.

## Critical

None.

## Important

**I-1. A `chain=` line in `bitcoin.conf` makes every printed call fail, and E52
states the opposite.**

E52 R2-1 (`design/SPEC_ERRATA_mr_v0_1.md`, the bullet ending "…which says the
node is not the card's") says: "A `chain=` line in the user's `bitcoin.conf`
for the same chain agrees with the option; one for another chain makes Core
refuse the combination". Core's source contradicts the first half.

`bitcoin-cli` reads the config files before it selects the chain
(`bitcoin-cli.cpp` L182-188). `ArgsManager::GetChainArg` (`common/args.cpp`
v31.0 L833-841) then counts `chain_arg.has_value()` together with each of
`-regtest`, `-signet`, `-testnet` and `-testnet4` that is true, from the
command line or the config file. If the count exceeds 1 it throws "Invalid
combination of -regtest, -signet, -testnet, -testnet4 and -chain. Can use at
most one."

So a user whose `bitcoin.conf` has `chain=signet` gets a refusal from every
printed `bitcoin-cli -signet …` call, including the same-chain case. Before
this change those calls ran for that user. Only the boolean form in the config
(`signet=1` with `-signet`) agrees.

The testnet note does not help either. A testnet4 node configured as
`chain=testnet4` refuses `-testnet4` as well, so following the note's advice
("write `-testnet4` in its place") still fails. A node with `testnet4=1`
refuses the printed `-testnet` until the user makes that substitution.

The failure is loud, not silent. But nothing `mr` prints says what to do, and
the heir file is meant to be "a fallback that needs no `mr` tool".

- **Repro (by source):** `bitcoin.conf` contains `chain=test`; run
  `printf '%s\n' '[…]' | bitcoin-cli -testnet -stdin scantxoutset start`. The
  result is `GetChainArg` count = 2, and the refusal above.
- **Code:** `crates/mr-codec/src/export.rs:163-176` (`chain_option`),
  `:206-211` (`TESTNET4_NOTE`, testnet only), and
  `crates/mr-cli/src/export.rs:667-673` (where the lines are printed). The
  manual's `45-mr.md` export paragraph, at the hunk starting L1040, has no such
  note either.
- **Fix:**
  - Correct E52: any `chain=` line, or a different network's boolean line,
    conflicts with the printed option.
  - On every network other than main, add one printed line on stdout and in
    the heir file, for example: "if your bitcoin.conf sets `chain=` (or another
    network's option), Core refuses the extra option ('Invalid combination of
    … -chain'): delete it from each call."
  - Extend the testnet note in the same way.
  - Mirror both in the manual.
  - Keep the owner's ruling (`-testnet` plus note); this only adds wording.

## Minor

**M-1. The manual still shows a single-quoted record form one row below the fix.**
`45-mr.md` L61 (at `2412907`) reads ``| `--keys '@i=<key>'` | the key bound to
seat `@i` … |``. A real record in that form, `'@0=[fp/499'/1'/0']xpub'`, breaks
in every shell for the same reason R2-2 fixed in the row above it (L60) and in
the records line. FIXLIST-r2 "Not mr code" names only L60, but this row is the
same class. **Fix:** write it as `--keys "@i=<key>"`.

**M-2. The merged-records hint misses records that the shell stripped of their
quotes without merging them.**
`crates/mr-codec/src/plates.rs:133-169`. `looks_merged` only runs when
`read_key_text` refuses. A record whose `'`s pair off inside itself (an even
number of them, such as a BIP-48 `[fp/48'/1'/0'/2']tpub…` typed unquoted)
arrives as `[fp/48/1/0/2]tpub…`. `parse_record` accepts that record
(`DerivationPath::from_str("m/48/1/0/2")` is valid, `plates.rs:224-229`). It is
then refused later, as a key at the wrong path or a seat with no key, and that
refusal carries no hint. The "path has no hardened step" heuristic
(`plates.rs:160-169`) therefore never fires for the single-record case it was
written for. `mr`'s own records line (three `'` per record) merges records
rather than stripping them, so the line this item fixes is covered (`]` twice).
User-typed records are not covered. **Fix (optional):** in `read_key`, reject
or hint a record whose path has no hardened step. Every seat's path is
hardened (§3), and the spec refuses "a key at any other path" in any case.
Alternatively, record this limit in E52.

## Nit

**N-1.** On a refused run, the testnet note still says "each `bitcoin-cli` call
here carries `-testnet`" when no call follows. See
`crates/mr-cli/tests/snapshots/m12_golden__export_kfact_refused.snap`, exit 1.
E52 records that the network line prints on refused runs, so this only affects
the note's wording.

**N-2.** The manual (`45-mr.md`, "the card's network as Core's chain option")
and the code comments (`export.rs` "the card's chain option") call it the
card's network. It is the run's `--network`: a card stores only a coin type,
which testnet, signet and regtest share. A mismatch is only a warning
(`common.rs:179-188`). E52 is precise here ("carries the run's `--network`");
the manual and the comments are not.

## Checked, no finding

- **No `bitcoin-cli` command is printed without the chain option.** I grepped
  `crates/*/src` for `bitcoin-cli` and for the RPC names. Every command line is
  built through `stdin_call` with `call_options`, `bitcoin_cli`,
  `rescan_prerequisites` or `rescan_rule`. `WALLET_PLACEHOLDER_NOTE` names
  `createwallet wallet_name=…` only as a reference. `member --for-spend`'s §7a
  recipe (`handout.rs:621-660`) names RPCs without a command line and prints
  its own network line. `jf2_1_export_calls_name_network` counts that every
  `bitcoin-cli ` on stdout and in the heir file is followed by the chain flag,
  on all four networks.
- **Option placement.** The chain option comes first, then
  `-rpcwallet=WALLET_NAME`, then `-stdin` and the method, all before the
  method. On main, `call_options` filters out the empty option, so there is no
  double space. `MAX_CALL_JSON_BYTES` is unaffected, because the option is not
  part of the JSON.
- **The Core row.** `cli_shell_no_chain` produces
  `'<bin>/bitcoin-cli' '-datadir=…' '-rpcport=…'`, and the printed `-regtest`
  follows it, so the flag is not doubled. The node is started with `-regtest`
  and has no `bitcoin.conf`, so I-1's conflict cannot occur. Without
  `-regtest`, `bitcoin-cli` would look for mainnet's cookie in the datadir and
  fail, so the row tests that the printed option is present. Core 31.1 CI
  passed it.
- **Shell safety of the printed lines.** The scan and import JSON is still
  single-quoted, and `stdin_call` still refuses `'`, `\` and line breaks. The
  chain option is a bare word. There is no `$(…)` and no heredoc. Each records
  token is `"@i=[fp/path]xpub"`: the quotes balance, `'` inside double quotes is
  literal in all four shells, and there is no `!`, `$`, backtick or `\`.
  `jf2_2_create_records_line_pastes_in_shells` pastes the line through sh,
  bash and dash on stdin and verifies the card.
- **Hint false positives.** mk1 strings never contain `]`. A deliberate
  `"[…]A […]B"` in one value gets the hint, which is correct. A record with a
  `'` but a bad xpub gets no hint; the codec row asserts this.
- **E47.** The hint and the network lines quote no user input and no secret.
  `binding` strips `@i=` before `read_key`, and the refusal names only the
  position.
- **Exit codes.** Unchanged: a refused key still exits 1, and the refused
  export still exits 1.
- **Snapshots.** I paired every changed line. The `printf` lines differ only
  after `| bitcoin-cli` (the JSON is byte-identical). The records lines differ
  only by `"`. The remaining changes are exactly the network lines, the
  footer, `createwallet` and the rescan rule. No other changes are hidden in
  the snapshots.
- **Windows.** Shell helpers and the stub are `#[cfg(unix)]`, and so is
  `records_part` (the Windows dead-code fix). `call_blocks` strips CRLF, and
  the heir file is read with CRLF stripped. Windows CI passed.
- **E52 spec citations** match `SPEC_refugium_mr1.md`: L8509-8510, L8546-8547,
  L10585, L10598-10600, L10653-10654, L10664-10665 and L10752-10755. The
  amendment to E51 item 4 is in place.
- **Manual vs code.** The texts of the network line, the testnet note, the
  footer and the import and rescan calls match the code verbatim.
