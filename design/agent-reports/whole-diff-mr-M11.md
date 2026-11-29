# Whole-diff review: M11 (read-side CLI)

- **Repo:** `/home/claude/refugium-build`, branch `claude/project-thread-o0042a` at `3345aba`
- **Diff reviewed:** `git diff e206afa..3345aba -- . ':!.github'` (the `.github` change is PR 10's, out of scope), plus mnemonic-toolkit `git diff origin/master...8aa1a9d` (branch `claude/project-thread-o0042a`)
- **Spec:** `9c0dc44`; errata E1-E44 binding, E45 judged below
- **Reviewer:** independent adversarial whole-diff reviewer, 2026-09-29. No source file was modified; probes ran in a throw-away detached worktree (removed), with `target/` inside the repo.

## Verdict

**GREEN with fixes: 0 Critical, 3 Important, 9 Minor, 7 Nit.**

- The verbs match the spec closely. Every probe of the pinned texts, exit codes, the 660 s / 540 s rule and the 2038 tip came out right.
- The TRACE count is honest (201 of 201), and every gate passes.
- The three Important findings are each fixable locally:
  - I-1: `member --for-spend` lets an `@i=` binding replace the key of a seat that the card's Pubkeys TLV keys. It then prints a descriptor that is not the card's member.
  - I-2: the CLI copies secret seed words out of the library's zeroized buffers into plain `Debug` strings.
  - I-3: the manual promises that words never appear in output. `mr` prints them, as the spec requires.

## Gates

Each gate ran once, with its output captured to a file. nextest is not installed, so the test gate is the CLAUDE.md fallback.

| Gate | Result |
|---|---|
| `cargo test --locked --workspace` | exit 0: 1,011 passed, 0 failed, 1 ignored (matches the TRACE build log) |
| `cargo test --locked --doc` | 1 passed |
| `cargo fmt --check` | clean |
| `cargo clippy --locked --all-targets -- -D warnings` | clean |
| `RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features` | clean |
| `bash ci/repro/vendor-freshness.sh` | OK (md-codec 433 files, miniscript 98, grounded) |
| M11 TRACE rows by exact name | **201 of 201**, each `ok` exactly once in the captured run. TRACE's live M11 count is 201: 195 phase-column rows plus 6 whose name sits in another column; `m11_member_forspend_network_warn` is retired. Every name is defined exactly once, under `#[test]`, with no `#[ignore]` |
| toolkit `tests/lint.sh` with `MR_BIN` set | OK |
| toolkit `tests/lint.sh` with `MR_BIN` set, `--keys-file` renamed in a copy of `45-mr.md` | FAILS, 6 flag errors (see §Manual) |

## Important

### I-1: `member --for-spend` overrides a Pubkeys-TLV-keyed seat with a bound plate, printing a descriptor that is not the card's member

**Where:** `crates/mr-cli/src/seat.rs:217-296` (`apply_bindings`; the overwrite is at :277).

**What happens.** Under `--for-spend`, each `@i=` binding unconditionally replaces `seating.seats[i]`, even when seating filled seat i from the card's Pubkeys TLV. The spec says otherwise (§7 `member`): "A seat the card's Pubkeys TLV keys is filled from it in every mode, and a plate given for it must carry … the same key, or `member` refuses (with `--for-spend` it sets the input aside with `export`'s warning)".

**Probe.**
- Card: fully keyed `wsh(multi(2,@0,@1,@2))`, testnet.
- Command: `member --for-spend --keys "@0=<a plate of another letter-A seed at @0's path>" <B plate> <C plate>`.
- Result: exit 0, with four contradictory warnings:
  - "seat 0 … fingerprint-disputed";
  - "`@0=` binds plate 1, where the rule seated the card's xpub";
  - "seat 0: the card carries its xpub and plate 1 derives another: set aside, not seated".
- The `importdescriptors` JSON on stdout then carries the *other* seed's xpub under the card's origin `[5bd0c5f2/499'/1'/0']`.
- The same run without the binding prints the card's key. The two descriptors differ.

**Failure scenario.** An heir in recovery binds a wrong plate to a keyed seat. The binding is allowed because for-spend "accepts bindings that may differ from the rule". They import a watch-only wallet that never sees the set's UTXOs, or build a sweep policy for the wrong key. The output says the plate was "set aside, not seated" while the plate is in fact used.

**Fix.** In `apply_bindings`, when `sc.keyed_xpub(seat)` is `Some(x)`:
- a bound key with another key and chain code is set aside, with the existing warning, and never seated;
- one that agrees only adds its confirmation.

Add a RED row, for example `m11_member_forspend_binding_keyed_seat_set_aside`. See also m-8: this logic belongs in the library.

### I-2: the CLI copies seed words and seed strings into plain, `Debug`-derived, never-scrubbed strings

**Where:**
- `crates/mr-cli/src/seat.rs:89-91` (`r.note(p.clone())`);
- `crates/mr-cli/src/common.rs:51-58` (`#[derive(Debug, Default)] pub struct Report { … pub notes: Vec<String> … }`);
- `crates/mr-cli/src/seat.rs:18-23` (`#[derive(Args, Debug, Default, Clone)] pub struct SeedArgs { pub seeds: Vec<String> … }`);
- `crates/mr-cli/Cargo.toml:25` (`zeroize` declared, never used in `mr-cli`).

**What happens.**
- For a word seed, `read_seeds` puts "seed 1 read as English: <all 24 words>" in `SeedSet::prints`. That text is spec-mandated (§5c), and the library holds it as `Zeroizing<Vec<String>>` with a redacting `Debug`. M10a's AB M-7 fold even pre-sized the buffer so that no unscrubbed copy is left.
- The CLI then clones every line into `Report.notes`: an ordinary `Vec<String>`, never zeroized, whose derived `Debug` prints the words.
- `SeedArgs.seeds` holds the raw ms1 strings or words the same way, and is `Debug` and `Clone`.
- The `zeroize` dependency added in `01c91e7` is dead.
- Nothing prints these structs today. But one `{:?}` of a `Report` or of `SeedArgs`, in a future error path, a `dbg!` or a panic payload, leaks a seed. The words also outlive the run in freed heap memory, which undoes M10a's scrubbing.

**Fix.**
- Keep seed prints in a `Zeroizing<Vec<String>>` field of `Report` (or print them straight from the `SeedSet`), with a hand-written redacting `Debug`.
- Give `SeedArgs` a manual `Debug` that prints `[n seeds]`.
- Wrap the clap-owned strings in `Zeroizing` after parsing, or clear them once read.
- Use the `zeroize` dependency or drop it.
- Add a unit test that `format!("{:?}", report)` after a words run holds no word.

### I-3: the manual promises "Seeds, entropy, words and private keys never appear in output or errors"; `mr` prints them

**Where:**
- mnemonic-toolkit `docs/manual/src/40-cli-reference/45-mr.md:36` (the Conventions "Secrets" row);
- `crates/mr-cli/src/handout.rs:128-136` (`parse_card_string`).

**What happens.**
- **Words on stderr.** `mr verify <card> --seeds "<words>"` prints "seed 1 read as English: <24 words>" on stderr. The spec requires this (§5c: "prints the expanded words … so they can be checked against the backup"), so the manual's claim is false for every words run.
- **Seed phrase echoed back.** `member`, `address` and `current` parse the card with `parse_card_string`, whose error echoes the value twice. A user who forgets `--seeds` and passes a quoted phrase as a positional gets the whole phrase back in the clap error (probed: `mr member "<24 words>" …` prints the words twice). With `--seeds=w1 w2 …` unquoted, the second word is echoed.

**Failure scenario.** A user trusts the manual and pastes a failing run's stderr into a bug report or a support chat.

**Fix.**
- Manual: say that `mr` prints a words seed back on stderr ("seed n read as <language>: <words>") for checking, and that stderr must be treated as secret whenever seeds are given.
- Code: have `parse_card_string` name only the argument's position, or its first three characters, never its value.

## Minor

- **m-1: the snapshot secret guard misses words.**
  - Where: `crates/mr-cli/tests/m11_golden.rs:289-317`.
  - `m11_golden_no_secret_in_snapshots` checks only the fixture seeds' ms1 strings, tokens starting `ms1`, and `xprv`/`tprv`.
  - Probe: appending "seed 1 read as English: <seed A's 24 words>" to `m11_golden__address_oh.snap` left the test **passing**. Appending seed A's ms1 made it fail.
  - It also never checks entropy hex, or the hot fixture's BIP-85 child (`A/A13/24/0`), whose words no check covers.
  - Fix: also reject each fixture seed's `test_words` phrase, and any run of 12 or more consecutive BIP-39 English words; reject the entropy hex; cover the child specs.
- **m-2: `member --for-spend` still runs the tip check, warn-only.**
  - Where: `crates/mr-cli/src/member.rs:101`, `crates/mr-cli/src/handout.rs:43-51`.
  - The spec says "`decode`, `verify` and `member --for-spend` never run it". The build runs `export`'s warn-only mode instead.
  - Probe: a mainnet for-spend run with an inconsistent tip prints two tip warnings, one advising "use a current release or `--accept-tip`". Nothing is blocked, but the reading is not in E45, and the manual's Tip row does not mention it.
  - Fix: skip `check_tip` under `--for-spend` and print only the tip line, or record the reading in E45 and the manual.
- **m-3: `member --as md1`'s `#k` ordinal does not follow md's.**
  - Where: `crates/mr-cli/src/member.rs:329-363` (`seat_directives`).
  - `#k` is "the order the plates were given". md's `#k` is the ordinal from md's own auto-partition of a collided chunk-set id, which is invariant under supply order (descriptor-mnemonic `md-cli/src/seat/input.rs:500`, test `row8_ordinal_assignment_is_invariant_under_supply_order`).
  - Scenario: two plates share a chunk-set id and are given in the order opposite to md's partition. mr prints `@i=<id>#1` for the card md calls `#2`, and md then seats or refuses the other card.
  - Fix: compute the ordinal as md does (canonical partition order), or print no `#k` and say so. Add a row with two colliding plates.
- **m-4: `address --compromised` chooses "retired" only when the row drops the hot key everywhere.**
  - Where: `crates/mr-cli/src/address.rs:81-98`.
  - The choice is `dropped_keys(ev, s).contains(hot)`: every use of the hot key must be gone. A row that switches off the hot seat's own path while the hot key survives in another path (for example inside a multi) gets the "keeps the hot path" refusal, not the spec's "at a row that switches the hot path `off`, **only**" retired text.
  - Both refuse, so no funds move, but the wrong text sends the user down the wrong §7a branch.
  - Fix: decide on the paths the hot seat alone signs (§5c's hot path), not on the dropped keys.
- **m-5: four flag rows only prove that clap parses.**
  - Where: `m11_member_flag_seed_language` and `m11_member_flag_accept_seed_language` (`m11_member.rs:786`, `:808`); `m11_address_flag_seed_language` and `m11_address_flag_accept_seed_language` (`m11_address.rs:456`, `:464`).
  - They assert only exit 2 on an unknown language, a non-numeric position, or the flag without `--seeds`. They would still pass if `member` or `address` dropped the language options on the way to `read_seeds`. (`verify`'s rows are real.) Several other F rows are exit-code-only too, for example `m11_member_flag_compromised` and `m11_member_flag_min_deposit`, but their behaviour is pinned by the O/P rows.
  - Fix: mirror `m11_verify_flag_seed_language`: a French reading refused without consent and read with it.
- **m-6: the stub-mismatch refusal names a flag `member` and `address` do not have.**
  - Where: `crates/mr-codec/src/error.rs:734`.
  - The refusal says "… or confirm the keys with `--funded-address <addr> --index I`". That flag is `upgrade`'s alone; the M10a text now reaches users through M11.
  - Fix: take the advice clause per verb.
- **m-7: CI never checks the `mr` chapter.**
  - Where: toolkit `docs/manual/tests/lint.sh`, `.github/workflows/manual*.yml`.
  - `MR_BIN` defaults to empty and no workflow sets it, so `45-mr.md` drift is never caught in CI, only by hand. The CLAUDE.md lockstep rule then rests on memory.
  - The gate logic itself is sound (see §Manual).
  - Fix: a FOLLOWUPS item, or a CI step that builds `mr` and passes `MR_BIN`.
- **m-8: `--for-spend` binding semantics live in `mr-cli`.**
  - Where: `crates/mr-cli/src/seat.rs:217-296`.
  - `apply_bindings` decides library questions: binding a key over the rule, the fingerprint-disputed mark, and the undecided-seat refusal. M12's `export` needs the same bindings ("accept … `@i=` bindings that may differ from it"), and the Go port reads the library.
  - I-1 is a bug in exactly this code.
  - Fix: move it into `mr_codec::seating`, behind a `SeatingInputs.bindings`.
- **m-9: the bundle checklist does not use the spec's one-line form.**
  - Where: `crates/mr-codec/src/kits.rs:1773-1784`.
  - It prints one "also scan: …" line per entry. The spec's quoted form (§3, L2832) is one line of `;`-joined items. The md1 item's text ("the md1 wallet whose policy id starts …") is also the build's own.
  - E45 records only the order.
  - Fix: add both to E45 as readings, or print the spec's form.

## Nit

- **n-1:** `crates/mr-codec/src/current.rs:297`. With a `--min-lead` that is not whole days (for example `36h`), `.max(min_lead)` can print a lead below the minimum. `days_count` floors 36 h to "1 day".
- **n-2:** `crates/mr-cli/src/current.rs:155`. Without `--slot`, slot 0's refusal has no slot label, while a marked row's gets "wallet at slot s:". "this slot ends at …" is then ambiguous next to a refused wallet row.
- **n-3:** "the card has 1 slots" (the slot-out-of-range text) needs a singular.
- **n-4:** `member --compromised` refuses before the card is decoded, so a mistyped card gets the compromised text rather than the checksum error.
- **n-5:** `println!` panics on EPIPE (`mr decode … | head -1` on large output), which exits 101 with a panic message. Consider `writeln!` with the error ignored.
- **n-6:** `parse_duration` strips every comma, so `1,2,3d` is accepted as 123 days.
- **n-7:** The manual's flag descriptions paraphrase `--help`. The flag names match exactly (lint-checked); the descriptions are not verbatim.

## Checks that passed (evidence)

- **660 s decides, N is printed at 540 s rounded down (E31/E33).**
  - The block-lock rows cannot tell 660 s from 600 s, so I probed time locks. `older()` of 2,598 × 512 s = 1,330,176 s warns "after 15 days". 2,599 units (1,330,688 s) does not. The threshold is 2,016 × 660 = 1,330,560 s, closed.
  - `after(tip + 1,300,000 s)` warns "after 15 days".
  - The counting reading holds: a 2-of-3 gets no line; OH gets `@0` "now".
- **`current`.**
  - The following are pinned with spec text, and the tests are real: the binary search; `open` locks ignored; a clamped lock counted; the branch-only note; the e_hi cap ("lead 8.0 years", "10.7 years"); "ends within the heir's scan"; the longest-lead refusal (2,770 days, and `2,770d` fed back reaches epoch 12); "this slot ends at <date>"; the epoch-less answer; marked rows; I1 same-slot and open-row lines; the `older()` lines in days, hours and under-an-hour forms; the exact-seconds lead test; the 2038 tip on height, time and mixed cards.
- **`verify` fails on a stub mismatch.** It names the plate and both stubs, and sets a surplus plate aside (`m11_verify_stub_mismatch_fails`).
- **The hash-fragment warning** is on `decode`, `verify` and `member --for-spend` (exact text), and absent from `units`.
- **The `policy_warnings` wiring (a24489d) is meaningful.**
  - I restored `a24489d^`'s `decode.rs`, `verify.rs` and `member.rs` under the new test: `m11_cli_rowcheck_fail_skip_named` then **fails** ("missing … timelock mixing …").
  - Each of the three verbs has its own exact-text assertion.
  - The hand-out `lacks` assertion is weak but harmless.
- **Signer-facing output.**
  - `m11_member_policy_signer_exact_xpubs` compares each `policy key @i` with `[fp/path]xpub` built by `Xpriv::new_master` + `derive_priv` (rust-bitcoin, as a device derives): real depth, parent fingerprint and child number, on cards with and without fingerprints, from seeds and from plates.
  - The network is right: `]xpub` on main, `]tpub` on signet (the vector).
  - A disputed seat goes only through `display_only`, under `--for-spend`; any other `for_registration` error refuses.
  - Card-only seats print the spec's line and the seat check.
- **Architecture.**
  - `mr-codec`'s manifest is unchanged: no CLI dependency.
  - The 64 MiB worker thread is sound: `Cli::parse` runs on main, so clap exits with 2; the worker returns the verb's code; `join()` maps a panic to 101 after the default hook prints it.
- **Portability.**
  - Every new file read either normalises `\r\n` or splits with `str::lines()`, which strips `\r`. The files are `keys.rs`, `flag_coverage.rs`, `m11_golden.rs`, the `.card.txt` reader, and the help check (`split_whitespace`).
  - Snapshots are pinned LF by `.gitattributes`, and the golden runner normalises outputs.
  - Scratch files go under `CARGO_TARGET_TMPDIR` via `Path::join`.
  - Nothing in the goldens is time- or locale-dependent.
- **Thousands separators.**
  - Heights, block counts, sat amounts, deltas, dates' anchors, the `current` days and the tip line all carry separators.
  - Script text, `locktime`/`sequence` field values, indexes ("index 1000"), epochs and hex ids do not.
  - No violation found in `describe.rs`, `handout.rs`, `current.rs` or the 19 goldens.
- **Flag coverage** is live for 60 verb × flag pairs, with a tightened matcher and a self-test. `mr <verb> --help` defines every synopsis flag of `verify`, `member`, `address` and `current`, and nothing extra but `--keys-file`, `--network` and `--help`.

## E45 judged

- **Erratum 1 is a genuine spec defect.** In the §5c keyed-card vector at L5034-L5038, the template is `wsh(multi(2,@0,@1,@2))` keyed for `@0` only. `member --for-spend --seeds A,B` has no key for `@2`, and a descriptor needs every key.
- **Erratum 2 is a genuine spec defect.** §7 L7305 lists `decode` among the verbs that take records, but `decode`'s synopsis (L8136) takes no `--keys`.
- **The readings are defensible and none contradicts the spec.** One of them is a real design choice rather than a forced reading: `current --min-lead` converted at 540 s a block. `current --min-lead 30` means 4,800 blocks, while `member`/`address --min-lead 30` means 4,320 (§6's 600 s). It is conservative, since `current` refuses earlier, and it serves §7a's "one threshold for both". The manual documents the syntax difference but not the conversion.
- **Missing from E45:** the for-spend tip check (m-2) and the checklist line form (m-9).

## Manual (mnemonic-toolkit `8aa1a9d`)

- The `MR_BIN` change cannot weaken the md/ms/mk/mnemonic gate.
  - Unset: only the `^mr( |$)` lines leave `listed_verbs`, and `exposed_verbs` drops only `leaves mr`. The other four compare as before, and a WARN names the skip.
  - Set: `mr` is compared both ways and every missing flag is an `err`.
- Verified by running `lint.sh` with `MR_BIN` set:
  - it passes as committed;
  - with `--keys-file` renamed in a copy of the chapter it FAILS with 6 flag errors (3 undocumented, 3 undefined);
  - the same copy with `MR_BIN` unset only WARNs for `mr`.
- `create`, `upgrade` and `export` are described as not yet available. The chapter makes no claim that an unbuilt verb works.
- **Defects:** I-3 (the Secrets row); m-2 (the for-spend tip check is not mentioned); the missing passphrase support is not mentioned (FOLLOWUPS `mr-m11-passphrase-prompt` is a v0.1-blocker, and a user with a passphrase seed gets a confusing seating refusal); m-7 (no CI gate).

## Bookkeeping

- **TRACE:** the M11 status and build log are honest. The claim of 201/201 and 1,011 passed / 0 failed / 1 ignored matches this run exactly.
- **Plan:** §M11's build status marks this review open.
- **FOLLOWUPS:** the statuses are accurate.
  - `mr-flag-coverage-trace-names` is narrowed correctly.
  - `mr-bip388-seated-xpubs`' M11 part is resolved at `e21d2f7` with the signer-exact row.
  - The new `mr-m11-passphrase-prompt` and `mr-m13a-forward-seeds-route` are real open items, tiered as blockers.
  - `mr-spec-errata-e45` is open for the spec thread.
- **Needed follow-ups:** the fold should record I-1 as open work for M11 (it is in scope), and m-3/m-7 if they are deferred.
