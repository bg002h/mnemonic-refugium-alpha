# Whole-diff review r2: JF items 9, 10, 11 (the review r1 fold)

**Reviewer:** independent adversarial reviewer (Claude Opus 5.5), 2026-10-01.

**Scope.**
- `mnemonic-refugium` commits `9a691c5` (RED), `f1db7a6` (GREEN) and `b163763` (E51, TRACE, FOLLOWUPS). Diff base: `ab9c501`.
- Toolkit `bafaa09` (`docs/manual/src/40-cli-reference/45-mr.md`).

**Inputs.**
- `design/agent-reports/whole-diff-mr-JF-items-9-10-11-r1.md`.
- `design/SPEC_refugium_mr1.md`, which is normative.
- Plan D7 (plan L34).
- E51 "items 9, 10, 11: review r1".

## Verdict

**GREEN: 0 Critical, 0 Important, 1 Minor, 3 Nits.**

## Method

**Worktree and probes.** I built `mr` in a detached worktree of `b163763` at `/home/claude/wt/rv2-9-10-11`, with `CARGO_TARGET_DIR` inside it and `CARGO_INCREMENTAL=0`. I then ran a scratch test file that was not committed, `crates/mr-cli/tests/probe_r2.rs`, which reuses `m11_common`, `m12_common` and `m13b_common`.

**Full suite (not completed).** I tried one full-suite run (`cargo test --locked --workspace`, because nextest is not installed in this box). It **did not complete**: linking failed with "No space left on device" once the shared disk filled. I removed the worktree at once and did not retry. The suite result therefore rests on the GREEN commit's recorded gate: TRACE reports 1,809 passed, 0 failed and 30 ignored. The new rows' behaviour was checked independently by the probes below. `cargo fmt --check` is clean.

**Cleanup.** The worktree and its target have been removed.

## r1 findings: each one re-probed

**r1-I-1 (fixed).** J7 F1's own order and the reverse both exit 0:
- `verify --network testnet --seeds S --keys P1 P2 <card>`;
- `verify --network testnet --keys P1 P2 --seeds S <card>`;
- `mr --network testnet verify --seeds S --keys P1 P2 <card>`, with `--network` global and before the verb.

How the fix works:
- **The fix itself:** `flag_at.or(Some(out.len()))` (`crates/mr-cli/src/main.rs:266-270`) keeps the insertion point at the run's first flag.
- **Run boundaries:** any non-variadic flag resets the point.
- **Rows:** `jf9_verify_card_after_seeds_then_keys`, `…_keys_then_seeds` and `jf9_chunked_card_across_seeds_and_keys` cover the fix. Each compares stdout with the card-first run, so none of them is vacuous.

**r1-I-2 (fixed).** I upgraded an md1 at `m/48'/0'/0'/2'` with `--network signet`.
- **The upgrade:** exits 0 and warns "the md1 card's origin paths carry coin type 0' (mainnet), but --network is signet: the new card keeps the md1's paths as written …".
- **Read verbs on signet:** the card's `decode`, `verify --keys`, `member --epoch 0 --slot 0`, `address --index 0` (`tb1q…`), `export` and `current --lead 30` all exit 0. Each prints "warning: this card's origin paths carry coin type 0' (mainnet), but --network is signet: the card is read on signet, as given; if the wallet is on mainnet, rerun with `--network main`".
- **Non-coin paths:** an md1 at `m/0'/0'/0'` and `m/0'/0'/1'` upgrades on signet, and `address` derives a `tb1` address with the same warning.
- **Mixed coin types:** paths at `m/48'/0'` and `m/48'/1'` give no warning on either side, upgrade or read. `paths_coin` gives `None`, so the two sides agree.
- **Explicit `--network main`:** a `m/48'/1'` card read with `--network main` given exits 0 with the "…, as given" warning.
- **Convention refusal kept:** `Md1ConventionOtherNetwork` still refuses. Probe: `Paths::ConventionCoin(0)` with `--network signet` exits 1, "the md1 card's origin paths are the Refugium path convention written out with coin type 0', not signet's …". `ConventionCoin(1)` exits 0.
- **Spec basis:** this matches D7, "Read-side verbs work on any network", and spec L8541-8543: the network is detected "only through a given seed or plate, whose network is checked (§7 `member`), or through an address the user checks against the one they funded".

**r1-M-1 and r1-M-2 (fixed).**
- **What changed:** every `mr` command printed for a card now names `MR1_CARD` and `--network <net>`. This covers:
  - the checklist (`guard.rs:2047`);
  - the kits' extra-plate line (`kits.rs:1000`);
  - the typed-letter line (`seating.rs:2947`);
  - the unconfirmed-seed warning (`seating.rs:2540`);
  - the order of a move (`sibling.rs:992`);
  - the non-English plate check (`seedrun.rs:49`);
  - the `mr current` hint (`policy.rs:174`).
- **Upgrade's sweep lines** inline the card and `--network` (`uprun.rs:507-521`).
- **Remaining `` `mr …` `` texts** describe a verb's behaviour and are not commands to run:
  - `MINT_WITH_FINGERPRINT`;
  - `create.rs:1708`;
  - `history.rs:1388`;
  - `handout.rs:548`;
  - `export.rs:810` (`<the same arguments>`).
- **Shell safety:** `MR1_CARD`, `HEIGHT`, `TIME`, `LEAD`, `E` and `I` hold no `<`, `>`, `$`, quote or glob character, so they are inert in bash, zsh, dash and fish. The angle-bracket placeholders are excluded from this review per choice (b).
- **The printed `current` hint runs:** `mr current <card> --network signet --height H --time T --lead 30` exits 0, as printed with its words filled in.

**r1-N-1 (fixed).** The guard plants the valid grouped plate again (`m13a_guard/mod.rs:223-240`), and it searches only for groups past `ms10entr` that hold a non-hex character.
- **Chance matches:** the guard reports a piece only when it appears in the planted run and *not* in the baseline run (`shown`, `mod.rs:116`). A chance match in an xpub or address therefore counts only if the planted run prints a seed-derived value the baseline does not. The fingerprint is the only such value, and it is hex.
- **Effect:** the filter removes exactly the false positives r1 described.

**r1-N-2 (fixed).** I ran `verify` with two plates grouped at sizes 1 to 5, with these separators: comma, comma-space, space, a hyphen on one plate with commas on the other, and a size-1 comma plate followed by an unbroken plate.
- **Result:** all 21 runs exit 0, and the n=2 comma stdout equals the unbroken run's.
- **Why the boundary is sound:** `starts_ms1` uses the fact that `1` is not a bech32 character. A plate's data can never spell `ms1`, so two plates are never joined, and one plate is never split at a data `m`/`s` (I checked the size-1 cases `…m,s` + `m,s,1`).

**r1-N-3 (fixed).** A mixed-case plate is refused with "mr: seed 1: the plate mixes upper and lower case (BIP 93: a codex32 string is entirely one or the other)".

**Leak checks.** In every one of these refusals, no 6-character window of either plate appears in stdout or stderr:
- the mixed-case plate;
- a typo, refused as "invalid short checksum (input withheld)";
- a dropped group and a bad character, each refused as "string length N outside v0.1 set …".

**r1-N-4 (fixed).** `jf17_lockup_window_one_epoch_two_paths` is present. TRACE records that it was checked with the deduplication guard reverted. I did not re-mutate it.

**r1-N-5 (fixed).**
- **The calls:** `rescanblockchain` and `getwalletinfo` carry `-rpcwallet=WALLET_NAME`, and the note says "in each `bitcoin-cli` call".
- **The other calls need no wallet:** `scantxoutset` is not a wallet RPC, and `createwallet` names its wallet itself.

**r1-N-6 (fixed).** `--sibling-keys` and `--try-seatings` are in `VARIADIC`, with rows `jf9_upgrade_md1_after_sibling_keys` and `jf9_export_card_after_try_seatings`.

## No regression from the fold

**VARIADIC run logic** (`card_out_of_variadics`, `main.rs:217-280`).
- **Where a card goes:** it is inserted only at the index of the run's first variadic flag, so it can never land past a non-variadic flag's value.
- **Probe with a non-variadic flag between:** `verify --seeds S --digest 00 <card>` reads the card, and `--digest` gets `00`, refused as "not the 2 hex digits given".
- **Cards that are values of other flags:** a card typed as the value of `--sibling`, `--card` or `--against` resets the run and stays where it is.
- **What can move:** only values that start with `mr1` (or `md1` for `upgrade`) move. No ms1 plate, BIP-39 word, mk1 plate, `[fp/path]xpub` record or `@i=` key matches, so no secret ever moves.
- **`--try-seatings 3 <card>`:**
  - It still parses K=3: the run is the same as `<card> --try-seatings 3`.
  - `--try-seatings x3 <card>` is refused as "invalid value for '--try-seatings [<K>]' at position 12", so the value after the flag is still read as K.
  - Error positions are the typed ones.

**CoinType warning.**
- **When it fires:** only when every explicit path carries one coin type and that type differs from `--network`'s.
- **Wording:** distinguishes given ("…, as given") from the default ("(the default) … the card is read on main").
- **Card types:** it never fires on a path-convention card or on mixed coin types.
- **`NetworkNotGiven`:** still refuses a path-convention card read without `--network` (`network.rs:166-170`).
- **Allowlist:** `Warning::CoinType` prints only a number and a network name, so it quotes nothing the user typed.

**Snapshots and kit vectors.**
- **Line counts:** 243 removed and 243 added lines across ten `m13a_fold_r5` snapshots, the `m12_golden` history snapshot and seven M10a vectors.
- **Content:** every changed line is a `mr verify` or `mr current` line or one of the two WALLET_NAME lines. Nothing else moved.

**Changed old rows.**
- **What they are:** the pins in `m13a_create_close`, `m13a_create_guard`, `m13a_create_seeds`, `m13a_create_sibling`, `m13b_fold_review`, `m10a_seating`, `m9_guard`, `m12_export_history` and `jf9_*`/`jf4_*`. Each swaps `<mr1>` for `MR1_CARD --network testnet|signet`, or swaps the rescan text.
- **Not weakened:** each still pins the whole line.
- **`m9_guard` `every_error`:** it drops the two `CardCoinType` entries only because the variant is removed.
- **`jf10_card_coin_type_contradicts_network`:** it moves from a refusal pin to a warning pin. It still asserts the full warning text, and `lacks("coin type")` on the matching networks.

**Hygiene.**
- **Whitespace:** no CRLF in the diff, and `git diff --check` is clean.
- **TRACE rows:** all 18 `+` rows (15 new, 3 changed) name test functions that exist exactly once.
- **Kinds:** P 8, W 4 (3 new and 1 changed P to W) and O 6 (4 new and 2 changed), matching TRACE's text.

**Manual (toolkit `bafaa09`).** The Card input, Network and `--seeds` rows, the checklist paragraph and the WALLET_NAME paragraph all match the build as probed.

## Findings

### r2-M-1 (Minor): an explicit-path card read with `--network` not given is never refused, so a signet-upgraded `m/48'/0'` card reads silently as mainnet

**Where:** `crates/mr-codec/src/network.rs:166-184` (`check_card_network_while`). `NetworkNotGiven` applies only when `card.header.path_convention`.

**What changed.**
- **Coin type 1' (the usual case):** the fold turns the default-network case of the old `CardCoinType` refusal (`given: false`) into a warning as well. A `m/48'/1'/…` card read with no `--network` now exits 0 on mainnet with a warning. The pre-fold build refused it.
- **Coin type 0':** r1-I-2's own scenario, a mainnet-path md1 upgraded on signet, reads with no `--network` as mainnet with **no warning at all**, because coin 0 equals mainnet's. Probe `decode-default`: exit 0, and the only warning is the shared-path one.

**Why the default is always wrong here.**
- D7 says this release mints no mainnet card: "`create` and `upgrade` refuse `main`". So under D7 the default `main` is never the network of *any* card this build can produce, explicit-path or not.
- That is the same reasoning E51 item 10's first bullet uses to refuse the path-convention case.
- The r1-I-2 reasoning (D7's "Read-side verbs work on any network", L8541-8546) supports reading on a network that is *given*. It does not support defaulting silently.

**Impact is limited.**
- On mainnet, `member`, `address`, `current` and `export` meet the mainnet tip check: a signet tip is refused (probe `address-default`: "tip … disagree by 1,046 days … override: --accept-tip").
- Testnet `tpub` plates are set aside naming the network.
- A signet wallet cannot pay a `bc1` address.
- What remains is `decode`, a seed-only `verify`, and an `address` run with `--accept-tip`. No path loses funds, hence Minor.

**Fix.** Apply the `NetworkNotGiven` refusal (`!given && network == Main && pr_is_provisional`) to every card, before the coin-type check, keeping `--network main` given as the explicit opt-in. Alternatively, record in E51 item 10 that a default-network read of an explicit-path card is only warned, and why.

**Row:** a signet-upgraded `m/48'/0'/0'/2'` card and a `m/48'/1'/0'/2'` card, each read with no `--network`.

### r2-N-1 (Nit): `jf10_coin_type_warns_not_refuses` claims more than it checks

**Where:** `crates/mr-codec/tests/jf_items.rs:788`.

**Gap.** Its comment says it checks that "a path-convention card read with no `--network` is still refused" and that the card "is read on the network given". The body asserts only `Warning::CoinType`'s `Display`.

**Coverage elsewhere:** the CLI rows cover the behaviour.

**Fix.** Call `check_card_network_while` on a path-convention card with `given=false` and expect `Err(NetworkNotGiven)`. Also call it on an explicit coin-0 card read on signet and expect `Ok(Some(CoinType{..}))`.

### r2-N-2 (Nit): no row pins `--try-seatings K <card>`

**Where:** `crates/mr-cli/tests/jf_items.rs:2260`.

**Gap.** `jf9_export_card_after_try_seatings` covers only the K-less form. A change that moved a numeric value, or that stopped treating the token after `--try-seatings` as K, would leave every row green. The probe above shows the current build is right.

**Fix.** Add the card-last run `export … --try-seatings 1 <card>` and compare it with the card-first run, plus `--try-seatings x3 <card>`, which must refuse K by its position.

### r2-N-3 (Nit): upgrade's sweep lines still print `--network` only off mainnet

**Where:** `crates/mr-cli/src/create/uprun.rs:508`, `if card.network != Network::Main`.

**Inconsistency.** E51 choice (c) says "`--network` is printed on every network, `main` included … a printed command then runs as printed on every network". Every other site follows that rule.

**Impact:** none today. Under D7, `upgrade` refuses `main`, so the branch cannot be reached.

**Fix.** Drop the condition so the lines follow the same rule once Pr is allocated.

## Gates (this review's single run)

- **`cargo test --locked --workspace` at `b163763`:** not completed. The link step failed because the disk was full, which is an environment failure, not a test failure. I did not rerun it.
- **Recorded gate:** the fold's own gate (TRACE) is 1,809 passed, 0 failed, 30 ignored.
- **Before the closing gate:** a full run on a machine with room is recommended.
- **`cargo fmt --check`:** ok.

## Counts

0 Critical, 0 Important, 1 Minor (r2-M-1), 3 Nits (r2-N-1 … r2-N-3). **GREEN.**
