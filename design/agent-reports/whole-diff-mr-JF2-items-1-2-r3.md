# Whole-diff review: JF2 items R2-1, R2-2, round 3 (Minor/Nit fold re-check)

**Scope.** mnemonic-refugium `05cb1ef..dfaeb10` (RED `ae8c386`, GREEN `d135a88`,
docs `dfaeb10`) and toolkit `fd58f1b` (`45-mr.md`), folding M-1, M-2, N-1, N-2 of
`whole-diff-mr-JF2-items-1-2-r2.md`.

**VERDICT: GREEN, 0 Critical / 0 Important / 0 Minor / 1 Nit.**

## Gates (this tree)

- `cargo fmt --check` clean. `cargo clippy --locked --all-targets -- -D warnings` clean.
- JF2 rows by exact name (`cargo test -p mr-cli --test jf2_items`, `-p mr-codec --test
  jf2_items`; nextest is not installed here): 9 + 3 = **12 of 12 passed**, including the
  new `jf2_1_conf_note_drop_only_own_network` (1 in TRACE, 1 test function). The full
  suite was not rerun (1,890/0/30 on this tree, as stated).
- Snapshot diffs: 4 files, 1 line changed in each (`--numstat` 1/1), all the
  `bitcoin.conf:` line; no other line moved. (`export_kfact_refused` untouched.)
- Probes: none needed beyond source reading; `target/tmp/review-jf2b1-r3/` (Core v31.0
  sources) removed.

## Core v31.0 source (fetched: `args.cpp`, `config.cpp`, `chaintype.cpp`, `bitcoin-cli.cpp`, `exception.cpp`)

- `ChainTypeFromString` accepts exactly `main`, `test`, `testnet4`, `signet`, `regtest`.
  So `chain=test` is the correct testnet3 value, `chain=testnet4` testnet4. The note's
  `chain=signet` / `chain=regtest` / `chain=test` / `chain=testnet4` are right.
- `GetChainArg` (`args.cpp` L822-852): one merged setting per boolean option
  (command line + file), plus `-chain`; throws past 1 (L839-841) with the quoted text,
  verbatim as in the note.
- `ReadConfigFiles` (`config.cpp` L146-162): after parsing the main file, unless the
  command line negates `-includeconf`, calls `GetChainTypeString()` (L162), which calls
  `GetChainArg`; no `try` in `config.cpp`, so the throw leaves `AppInitRPC`
  (`bitcoin-cli.cpp` L182 call; L188 `SelectBaseParams` never reached) and reaches
  `main`'s catch (L1342-1344) -> `PrintExceptionContinue` (`EXCEPTION: %s` block, stderr),
  `EXIT_FAILURE`. **E52 M-2 correction matches Core**, including "not as `Error: ...`"
  and the `bitcoin in AppInitRPC()` line. (Only when a conf file exists and parses.)

## Advice in each case

- Own network selected in conf (`chain=signet`, `chain=test`/`chain=testnet4`,
  `testnet4=1` on testnet, `chain=regtest`): the printed option makes count 2, Core
  refuses; dropping it leaves the file's choice = the run's network. Correct. A boolean
  of the run's own network (`signet=1` beside `-signet`) is one merged setting, accepted,
  and rightly not listed.
- Another network in conf (`chain=` other, or e.g. `testnet4=1` on signet, `signet=1`
  on testnet/regtest): refused too; the note now says keep the option and why (node on
  another chain). Correct, and fixes r2 M-1.
- No chain in conf: no refusal, calls run as printed; both clauses are conditional
  ("if yours selects ..."), so nothing misleads. Main prints no option and no note.
- Testnet counting testnet4 as the run's network follows the recorded owner ruling.

## r2 findings: fold verified

- **M-1** fixed: `conf_note` (codec `export.rs`) per network; the CLI test helper, the
  four snapshots, E52, TRACE, manual (testnet in full; signet/regtest differences stated)
  all carry the same text. Row pins all four networks.
- **M-2** fixed: E52 r1-fold I-1 corrected in place, M-2 record accurate against source;
  `conf_note` doc comment cites `config.cpp` L162.
- **N-1** fixed: grep of `design/`, `crates/`, excluding `agent-reports/`, for
  "card's network" / "card's chain": remaining hits are unrelated senses (SPEC L991, L4533,
  ERRATA L4995, L5310, rotation draft, `repair.rs` NETWORK help) or the two erratum
  paragraphs that describe the old wording (E52 L6410, L6498). Heading, amendment note,
  TRACE row and FOLLOWUPS R2-1 now say "the run's `--network`".
- **N-2** fixed: manual example order equals `m12_golden__export_oh_plates.snap`
  (tip, network, card, rule, horizon, epochs, seat, seatings, network note, bitcoin.conf,
  descriptors, this run, [scan window / Core version elided], calls note, main, probe,
  `--next`, elided tail), elisions marked `...`.

## Nit

**N-1.** The note is now one ~700-character line on stdout and in the heir file. Correct
and pinned, but long; a future wording pass could split it. No action required.

## Critical / Important / Minor

None.
