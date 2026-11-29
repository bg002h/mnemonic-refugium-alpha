# Whole-diff review r2: confirmation of the M11 review fold

- **Repo:** `/home/claude/refugium-build`, branch `claude/project-thread-o0042a` at `218899f`
- **Fold commits:** `615a203` (RED), `083dc87` (GREEN, Important), `bbea14a` (GREEN, Minor and Nit), `a9734df` (docs), `40584fa` (`--for-spend --help`), `52d2642` (master merge: E43, E44), `0f62165` (E44 checks), `218899f` (TRACE build log)
- **Diff reviewed:** `git diff 487461b..218899f`, skipping `design/SPEC_refugium_mr1.md` and the spec thread's review reports; plus mnemonic-toolkit `b2a5c65` against its parent `8aa1a9d` (`45-mr.md`)
- **r1 report:** `design/agent-reports/whole-diff-mr-M11.md` (GREEN with fixes: 0 Critical, 3 Important, 9 Minor, 7 Nit)
- **Reviewer:** independent confirmation reviewer (r2), 2026-09-29. No source file was modified. The probes used the built `target/debug/mr` and a throw-away test file, `crates/mr-cli/tests/zz_r2_probe.rs`, that only wrote fixture strings to `target/tmp/r2probe/`. It ran once and was deleted before this commit. The existing `target/` was reused, with no `--release` and nothing under `/tmp`.

## Verdict

**GREEN with fixes: 0 Critical, 2 Important, 2 Minor, 2 Nit (all new).**

- **r1 findings:** all 19 are fixed, or recorded where they were deferred (m-7, m-8).
- **I-1 is fixed.** Probed with the `mr` binary, a keyed seat keeps the card's key and the warning is true.
- **I-2 is fixed** as far as the process can reach. What the process cannot reach (argv, and the raw copies clap makes while parsing) is stated honestly in E45.
- **I-3 is only partly fixed.** A seed phrase is no longer echoed. An **ms1 seed string** given where the card goes still is, by four verbs, and the fold's new manual Secrets row says `mr` never prints one (N-I-1).
- **n-5 went too far.** The fix treats every stdout write error as a closed pipe, so a full disk or an I/O error now exits 0 with the output missing (N-I-2). This is a regression from the old exit 101.
- Both Important findings are local fixes in `crates/mr-cli/src/common.rs`.

## Gates

Each gate ran once, with its output captured to a file. nextest is not installed, so the test gate is the CLAUDE.md fallback. Every gate exited 0.

| Gate | Result |
|---|---|
| `cargo test --locked --workspace` | exit 0: **1,032 passed, 0 failed, 1 ignored**. This matches the TRACE fold build log |
| `cargo test --locked --doc` | 1 passed |
| `cargo fmt --check` | clean |
| `cargo clippy --locked --all-targets -- -D warnings` | clean |
| `RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features` | clean |
| `bash ci/repro/vendor-freshness.sh` | OK: md-codec 433 files, miniscript 98, both grounded |
| M11 and fold TRACE rows by exact name | **222 of 222 `ok`**, each exactly once (`cargo test --locked -p mr-cli -p mr-codec -- --exact <222 names>`). The names are every `m11_*` name in a TRACE table row. That is 219 once the 8 file-prefix entries (`m11_address`, …) and the retired `m11_member_forspend_network_warn` are dropped, which matches TRACE's "219 live M11 rows". Add the 3 M10b E44 confirm rows. Every name is defined in the crates |

## r1 findings

| r1 | Status | Evidence |
|---|---|---|
| **I-1** a binding displaces a keyed seat | **Fixed** | `seat.rs` `apply_bindings`: under `sc.keyed_xpub(seat)`, a matching key only adds a confirmation, and any other key is set aside and `continue`s. **Binary probe**, on a fully keyed testnet `wsh(multi(2,@0,@1,@2))` with `member --for-spend --keys "@0=<plate of another letter-A seed>" <B> <C>`: exit 0, and stdout is **byte-identical** to the run without the binding (`[5bd0c5f2/499'/1'/0']tpubDC2Q4x…`, the card's key). The only extra stderr line is `warning: seat 0: the card carries its xpub and plate 1 derives another: set aside, not seated`, and it is true. There is no "binds" or fingerprint-disputed line. The result is the same with a fingerprint-less wrong plate, and on a card keyed only at `@0` with plates for `@1` and `@2`. A binding at the wrong path is still refused (exit 1). A bound plate with the card's key but a foreign fingerprint gives the same output and warnings as the unbound run (confirmation plus the library's fingerprint-disputed pair), so it is consistent. Rows `m11_fold_forspend_binding_keyed_seat_{set_aside,confirms}` compare stdout with the unbound run, so they fail if the key moves |
| **I-2** seed words in plain `Debug` strings | **Fixed** | `SeedArgs` has no `Clone` and has a manual `Debug` (`[n seeds]`). Its `Drop` zeroizes `seeds`. `read` moves `set.prints` (a `Zeroizing<Vec<String>>`) into `Report.seed_prints` with `mem::take`, never copying it. `append` on a second read moves only the `String` headers. `Report`'s manual `Debug` prints a line count. No other `derive(Debug)` in `mr-cli` holds `SeedArgs` or the prints, and no `r.note` carries seed text. The unit rows fail on a leak: a derived `Debug` on `SeedArgs`, or a revert to `r.note(p.clone())` (the notes are in `Report`'s `Debug`), puts the words into `format!("{:?}")`, and `leaked` then finds them as whole tokens. `zeroize` is now used. E45 honestly says that argv and clap's parse copies are outside `mr`'s reach |
| **I-3** words echoed, manual false | **Partly fixed**: see N-I-1 | Every verb refuses a 24-word phrase given as its card argument with exit 2, and the output holds 0 of its words. The verbs are `decode`, `verify`, `repair`, `units`, `member`, `address` and `current`. The same holds for Capitalised and UPPER-case phrases, newline-joined phrases, and `--seeds=w1 w2 …` unquoted ("1 word, not echoed"). **Valid cards are not refused:** `mr1`/`MR1`-prefixed values skip the check entirely, and `decode` and `units` of a real testnet card (and `decode` of its upper-case form) exit 0. A bare integer still gets the named-flags text. Not covered: an ms1 string, and the Minor cases in N-m-1 |
| **m-1** guard misses words | **Fixed** | `secret_hits`: each fixture seed's words and entropy hex (the BIP-85 child's included) and any run of 4 or more space-separated BIP-39 English words. `m11_golden_guard_self_test` plants each kind and checks the entropy against `test_entropy`. A 12-word or longer leak printed in the §5c form ("…English: w1 w2 …") is a run of 12 or more, so it is caught. The threshold of 4 is still safe for the prose, since 3-word runs pass. See N-n-1 |
| **m-2** for-spend tip check | **Fixed** | `member.rs` pushes only `tip_line` under `--for-spend`. `m11_fold_forspend_no_tip_check` covers a far-off tip and one below the anchor on mainnet, and the non-for-spend refusal. The manual's Tip row and `--help` say so |
| **m-3** `#k` ordinal | **Fixed; matches md** | md-cli at `6cf6599`, `seat/partition.rs:247` `order_and_seat`, sorts the seated cards by `mk_codec::bytecode::encode_bytecode`, and `seat/input.rs:500` numbers them `i + 1`, group-wide per chunk-set id, with duplicates collapsed. mr (`member.rs` `seat_directives`) decodes each plate, encodes its bytecode, sorts and dedups those sharing the id, and prints the 1-based position. Both lock mk-codec 0.5.0 with the same checksum. The row checks both supply orders against the computed order |
| **m-4** retired vs compromised | **Fixed** | `address.rs` decides on the hot seat's own single-key path in (e,0) and (e,s). E45 records the argument that this is equivalent. The row covers off, other-seat off, a scale row, and slot 0 |
| **m-5** clap-only flag rows | **Fixed** | The four rows now show that French needs consent, and that with consent another key is read (member: seat 0's key; address: the address, plus typed French words reading the same seed) |
| **m-6** foreign flag in advice | **Fixed** | `plates::stub_advice` is per verb, and only `upgrade` names `--funded-address`. The row and the m10a/m9 vectors are updated |
| **m-7** CI never checks `mr` | **Recorded** | FOLLOWUPS `mr-m11-manual-ci-mr-bin`, open (toolkit). It gives the reason: the repo is private with no release |
| **m-8** bindings in `mr-cli` | **Recorded** | FOLLOWUPS `mr-m12-forspend-bindings-library`, open (M12). It names the I-1 logic as part of what moves |
| **m-9** checklist form | **Fixed** | `kits.rs` `bundle_checklist` prints one `; `-joined line. E45 records the md1 item's text |
| **n-1** lead below `--min-lead` | **Fixed** | Prints the `--min-lead` as given. The branch cannot be reached with whole-day minimums |
| **n-2** slot label | **Fixed** | See the snapshot `current_time_ended` |
| **n-3** plural | **Fixed** | — |
| **n-4** compromised before decode | **Fixed** | The card is read first |
| **n-5** EPIPE panic | **Over-fixed**: see N-I-2 | A closed pipe no longer panics (the row passes, and `\| head -1` exits 0) |
| **n-6** comma parsing | **Fixed** | Strict groups of three in the whole part only |
| **n-7** manual paraphrase | **Fixed** | toolkit `b2a5c65`: every Flags table quotes `--help` |

**E43/E44 bookkeeping.** The errata status lines, FOLLOWUPS `mr-spec-errata-e43` (`resolved b161326`) and `mr-spec-errata-e44` (`resolved 6b0e7d1`) agree with the merge. The three M10b confirm rows are real behavioural assertions against `history.rs` (reverse order with the parent seated: one letter-only print; newer and same-index `--compromised`: the newer and shares-index texts, the same child: the compromised text; the `--hot-on` hot-seat exemption), and all three pass by exact name. The TRACE count arithmetic (201 + 18 = 219; 1,011 + 21 = 1,032) matches this run.

## New findings

### Important

**N-I-1: an ms1 seed string given where the card goes is echoed in full, which contradicts the fold's own manual row and E45.**
- **Where:** `crates/mr-cli/src/common.rs:226-244` (`CardString::parse_ref`); the `units` template error path (`mr-codec`'s miniscript parse error quotes the token); mnemonic-toolkit `45-mr.md:36`.
- **What happens:** `seed_like` catches only values that hold a BIP-39 word. An ms1 string holds none, so:
  - under `mr1_only` it falls through to "`` `{s}` is not an mr1 string …``";
  - `units` passes it on to the template parser, whose error quotes it.
- **Probe, with a fixture seed's ms1 string as the only positional:**
  - `mr member ms10entrsqq… --epoch 0 --slot 0 …` exits 2, and stderr holds the whole ms1 string. `address` and `current` do the same.
  - `mr units ms10entrsqq…` exits 1 with "`unrecognized name 'ms10entrsqq…'`".
  - `decode`, `verify` and `repair` do not echo it ("does not start with the prefix mr1").
- **Failure scenario:** a user mixes up the positional and `--seeds` with an ms1 plate. That is the same mistake I-3 guarded against for words, and ms1 is the manual's recommended seed form. The seed is then in their terminal scrollback, and in any bug report or support paste. The manual, as changed by this fold, says "`mr` never prints … an ms1 seed string", so the user has no reason to treat that stderr as secret.
- **Fix:** in `CardString`, never echo a non-`mr1` value. Refuse any value whose first token starts with `ms1` (case-insensitive) with a no-echo text, as for words. Keep the echo only for a value that is all ASCII digits (the bare-integer hint). Add an ms1 case, for all seven verbs, to `m11_fold_card_arg_seed_phrase_refused`.

**N-I-2: the n-5 fix swallows every stdout write error, so a failed write exits 0 (regression).**
- **Where:** `crates/mr-cli/src/common.rs:155-158` (`Sink::text` sets `closed` on *any* `write_fmt` error); `main.rs:239` returns the verb's code regardless; E45 "A closed pipe" and the manual's Streams row describe only the closed pipe.
- **Probe:**
  - `mr decode <card> > /dev/full` (ENOSPC) prints nothing and exits **0**.
  - `mr member … --for-spend … > /dev/full` exits **0**, and the `importdescriptors` JSON is lost.
  - At `487461b`, `println!` panicked here with exit 101.
- **Failure scenario:** an heir scripts `mr member … --for-spend > import.json && bitcoin-cli importdescriptors "$(cat import.json)"` on a nearly full disk. `mr` reports success with an empty or truncated file. Recovery goes on with a missing or partial import, and nothing says the tool failed. The exit-code contract (manual "Exit codes") is what scripts rely on.
- **Fix:** treat only `ErrorKind::BrokenPipe` as a quiet stop. On any other error, record it and have `main` exit nonzero (1, or 101 as before). Add a row that writes to `/dev/full` on Linux (`cfg(target_os = "linux")`) and expects a nonzero exit.

### Minor

**N-m-1: two further echo paths for a seed phrase.**
- **Where:** `common.rs:185` (`seed_like` splits on whitespace only), `:241`; clap's top-level subcommand error.
- **What happens:**
  - A phrase joined by commas (`w1,w2,…,w24`, easy to produce, since `--seeds` itself is comma-separated) is one token and not a word. `member`, `address` and `current` echo it whole.
  - `mr "<24 words>"` with the verb forgotten gets clap's "unrecognized subcommand '<24 words>'", in full.
  - A phrase given as a flag value (`--epoch "<words>"`) is echoed by clap's invalid-value error. This one is unlikely.
- **Failure scenario:** as in I-3, a pasted stderr leaks the seed.
- **Fix:** the first case is closed by N-I-1's "never echo a non-`mr1` card value". For the second, a custom `Cli` error hook, or an `external_subcommand` catch-all that refuses without echo. Otherwise, record it in E45 as outside `mr`'s reach, next to argv.

**N-m-2: the manual's Secrets row states more than the build delivers.**
- **Where:** toolkit `45-mr.md:36`.
- **What happens:** besides N-I-1, "A card argument that looks like seed words is refused … without being echoed" is true only for whitespace-separated phrases (N-m-1).
- **Fix:** amend the row together with the N-I-1 and N-m-1 fixes, in lockstep.

### Nit

- **N-n-1:** `crates/mr-cli/tests/m11_golden.rs` `secret_hits` checks only English runs, split on single spaces. A French or Japanese words line, or words separated by double spaces or tabs, would pass. No golden uses a non-English seed today. Comparing against every language's list and splitting on any whitespace would close this.
- **N-n-2:** `Report::print` now prints all seed prints before every note (`common.rs`, `print`). Before the fold they came in push order. No golden changed, so no note precedes a seed read today. The ordering is now a property of the struct rather than of the call order. A doc line would pin it.

## Checks that passed (evidence)

- The I-1 set-aside line prints exactly once. It reaches stderr through `seating.set_aside`, and the unbound path is unchanged.
- `seed_like` does not refuse a valid card:
  - every `mr1…` value (either case) bypasses it;
  - a card chunk given with a stray leading space reaches the old error path, as before;
  - `units` templates are single tokens with no BIP-39 word. Spaced templates fail at the parser, before and after the fold.
- `SeedArgs::drop` runs: the args move into the worker closure and drop at its end. Only clap's exit paths skip it, and those run before any seed is read.
- The manual (`b2a5c65`) Tip and Streams rows match the build for the closed-pipe case. The flag tables quote `--help`.
