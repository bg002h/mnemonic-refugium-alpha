# Whole-diff review r1: JF items 9, 10, 11, the items 7, 8, 17 r1 fold, and the WALLET_NAME placeholder

**Reviewer:** independent adversarial reviewer (Claude Opus 5.5), 2026-10-01.

**Scope.**
- `mnemonic-refugium` commits `8021897` (RED), `585cef0` (GREEN), `34e792a` (doc fix) and `82c864a` (E51, TRACE, FOLLOWUPS). Diff base: `3e80889`.
- Toolkit `4aca7fc` (`docs/manual/src/40-cli-reference/45-mr.md`).

**Inputs.**
- `/mnt/project-files/journeys/FIXLIST.md` items 9-11.
- Journey reports J1, J3, J5, J6 and J7.
- `design/agent-reports/whole-diff-mr-JF-items-7-8-17-r1.md`.
- `design/SPEC_refugium_mr1.md`, which is normative.
- BIP 93, fetched from `bitcoin/bips` master.

## Verdict

**NOT GREEN: 0 Critical, 2 Important, 2 Minor, 6 Nits.**

## Method

**Probes.** I built `mr` in a detached worktree of `82c864a` at `/home/claude/wt/rv-9-10-11`, with `CARGO_TARGET_DIR` inside it and `CARGO_INCREMENTAL=0`. I then ran two scratch test files that were not committed: `crates/mr-cli/tests/probe_rv.rs` and `crates/mr-codec/tests/probe_rv11.rs`. The worktree and its target have since been removed.

**Not rerun.** I did not rerun the full suite. The probes cover the claims below.

**TRACE.** All 20 new TRACE rows exist as test functions: 15 in the CLI and 5 in the library. The kinds are P 12, W 3 and O 5, which matches TRACE.

## Findings

### r1-I-1 (Important): a card typed after two variadic flags is still swallowed, including J7 F1's own command

**Where:** `crates/mr-cli/src/main.rs:247-251`. The relevant code is `flag_at = variadic.then_some(out.len())`, followed by `out.insert(at, …)`.

**How it fails.** The card is inserted just before the *latest* `--keys`/`--seeds` flag. When that flag directly follows another variadic flag's values, the insertion point falls among those values. clap then gives the card to the first flag. A worked example:
- **Typed:** `verify --seeds S --keys K1 K2 <mr1>`.
- **Rewritten to:** `verify --seeds S <mr1> --keys K1 K2`.
- **Result:** `--seeds` = [S, mr1], and no positional is left.

**Probed, both orders:**
- `mr verify --network testnet --keys P0 P1 --seeds S <mr1>` exits 2 with "the following required arguments were not provided: <mr1>...".
- `mr verify --network testnet --seeds S --keys P0 P1 <mr1>` exits 2 with the same error.

**Why it matters.**
- J7 F1's reproduction is exactly `mr --network testnet verify --set-id … --seeds "$(cat alice.txt)" --keys … … … $(cat card23.txt)`. FIXLIST item 9 is therefore not fixed for the case that was reported.
- Using `verify` with both seeds and plates is the main way to check a kit.
- These texts all state that a card after `--keys`/`--seeds` is the card, which is false in this case:
  - E51 item 9 ("each value of `--keys` or `--seeds` that starts `mr1` … moves to just before that flag … so it is the verb's positional card");
  - the FOLLOWUPS entry;
  - the manual's Card input row ("`--keys` and `--seeds` take every value up to the next flag, but an `mr1` string among their values … is read as the card").
- No row covers two variadic flags. Each `jf9_*` row uses only one of them.
- No secret is ever echoed. The failure is loud: exit 2, as before the fix.

**Fix.**
- Keep the insertion point across a run of adjacent variadic flags: `flag_at = if variadic { flag_at.or(Some(out.len())) } else { None }`. A non-variadic flag still resets it.
- Add rows for:
  - `--seeds … --keys … <mr1>` (J7 F1's order);
  - `--keys … --seeds … <mr1>`;
  - a chunk set split across both flags.

### r1-I-2 (Important): `CardCoinType` refuses, with no override, a card that `upgrade` mints on the same network

**Where:**
- `crates/mr-codec/src/network.rs:519-531` (`check_card_network_while`, the explicit-path branch);
- `crates/mr-codec/src/upgrade.rs:203-214` (`admit`). This checks the coin type only for an md1 whose paths are the Refugium convention written out (`Md1ConventionOtherNetwork`).

**Probe.** I ran `Up::new(OH)` with `paths = SharedAt(m/48'/0'/0'/2')` and `network = Signet`.
- `mr upgrade … --network signet` exits **0** and prints the new card with its checklist.
- `mr decode <card> --network signet` then exits 1: "this card's origin paths carry coin type 0' (mainnet), but --network is signet: rerun with `--network main`".
- `mr member <card> --network signet --epoch 0 --slot 0 …` fails the same way.

**Failure scenario.** An owner rehearses §7a on signet by upgrading their real BIP-48 md1. D7 makes signet the only network open to `upgrade`.
- The build mints the card, then refuses to read it on the network it was minted for.
- The only remedy it offers is `--network main`. That derives `bc1` addresses, mainnet dates and `xpub`s for a wallet whose coins are on signet, which is the silent-wrong-network outcome item 10 set out to remove.
- `upgrade`'s own printed (0, 0) sweep commands (`uprun.rs:507-510`, which append `--network signet`) cannot run as printed.

**Other cards caught by the same rule.** Any explicit path whose second component happens to be a hardened `0'` or `1'` without being a SLIP-44 coin type is classified the same way. An example is Core's legacy `m/0'/0'/k'`, or `m/0'/1'/k'` for change. There is no override.

**Spec.**
- Plan D7 (plan L34) says "Read-side verbs work on any network".
- Spec §7 L8541-8546 leaves wrong-network detection on a TLV card to "a given seed or plate, whose network is checked … or through an address the user checks".
- E51 item 10 reads a coin type into a hard refusal that neither text calls for, and it does not reconcile this with what `upgrade` admits.

**Fix.** Pick one rule and apply it on both sides.
- **Option (a):** `upgrade` refuses an md1 whose explicit paths all carry the other network's coin type. This is D7's own rule ("no mainnet card"), and should use the same text as `CardCoinType`. If you take this option, keep the read-side refusal.
- **Option (b):** make `CardCoinType` a warning, or give it an override.

Either way, add a row asserting that an `upgrade`-minted card reads on the `--network` it was minted with.

### r1-M-1 (Minor): printed `mr` commands carry no `--network`, so item 10 makes them fail as printed

**Where:**
- `crates/mr-codec/src/guard.rs:2037-2066` (`unengraved_lines`: the checklist's `mr verify <mr1> …` lines);
- `crates/mr-cli/src/create/policy.rs:171` ("choose your receiving epoch with `mr current --lead <your lead>`");
- the typed-letter line, `seating.rs:2946`.

**Scenario.** Every card this release mints is for a test network (D7). Item 9's purpose was that the checklist's lines run as printed once the card is filled in (E51 item 9: "none ran as printed"). With item 10, each of them now exits 1 with `NetworkNotGiven` on a path-convention card. The probe's `upgrade` output shows the closing checklist and the `mr current` hint without `--network`.

The refusal explains itself and names the flag, hence Minor.

**Fix.** Append ` --network <net>` to each printed `mr` command when the network is not main, as `uprun.rs:507-510` already does. Alternatively, print one checklist line: "add `--network <net>` to every `mr` command for this card".

### r1-M-2 (Minor): other printed `mr verify` commands still name no card

**Where:**
- `crates/mr-cli/src/create/sibling.rs:966`: "(2) … run `mr verify --digest {digest}` and `mr verify --keys` at each kit". This is a numbered step with a concrete digest, the same form as the checklist line item 9 fixed.
- `crates/mr-codec/src/seating.rs:2540`: "check with `mr verify --seeds … --keys …`".
- `crates/mr-cli/src/create/seedrun.rs:49`: "check it with `mr verify --seeds <the plate>`".
- `create.rs:1697` ("`mr verify --seeds` and `mr export --seeds` cannot match …") and `seedrun.rs:29` (`mr verify --keys`) name the verb's behaviour, not a command to run. They can stay as they are.

**Scenario.** Run as printed, each of the three commands exits 2 with "<mr1> not provided". This is FIXLIST item 9's second half, and it appears on the sibling/rotation and passphrase paths.

**Fix.** Write `mr verify <mr1> …` in those three places, with `--network` per r1-M-1. If the spec quotes any of them, record it under E51 item 9.

### r1-N-1 (Nit): the guard no longer plants a *valid* grouped ms1 plate

**Where:** `crates/mr-cli/tests/m13a_guard/mod.rs:223-234`.

**What changed.** The "ms1 in groups of 4" shape now plants a checksum-broken plate, so the run refuses it. The guard therefore no longer checks the output of a run that *accepts* a grouped plate. That run is the new path item 11 opens.

**Assessment.** Refusal-side coverage is not weakened: `jf11_ms1_grouped_refusal_no_echo` covers the same case. The reason given, that a 4-character group can recur by chance in the printed fingerprint, is real for groups made only of hex characters.

**Fix.** Keep a valid plant, and search only for groups that contain a bech32 character that is not hex (one of `qpzry9x8gtvwsjnkhmual` minus hex digits). A fingerprint cannot contain such a group by chance.

### r1-N-2 (Nit): group sizes 1 and 2 are not read as ms1

**Where:** `crates/mr-codec/src/seeds.rs` (`is_ms1` is applied before `ms1_unbroken`).

**Background.** ms-cli allows any `--group-size N` (toolkit `43-ms.md:87`).

**Probe.** At sizes 1 and 2, with a space, hyphen or comma separator, the input is "ms 10 en…" or "m-s-1-0…". It never starts with a contiguous `ms1`, so it is read as words and refused with "these words are not a valid BIP-39 phrase in any wordlist". The refusal is misleading but leaks nothing. Sizes 3 and above work.

**Fix.** Test `is_ms1` on the separator-stripped text, or state in the manual and E51 that the groups must be 3 or more characters.

### r1-N-3 (Nit): a mixed-case refusal quotes one character of the plate

**Probe.** An upper-case plate with one lower-case comma group is refused with "seed 1: codex32 parse error: InvalidCase(Upper, 'l')".

**Assessment.** This is ms-codec's text, and an unbroken mixed-case plate already produced it. It is now easier to reach from a grouped plate. It contradicts E51 item 11's "a refusal quotes nothing of the plate", although one character is negligible.

**Fix.** Map `InvalidCase` to a fixed text, "mixes upper and lower case (BIP 93)".

### r1-N-4 (Nit): no row pins the r1-N-2 deduplication

**Where:** `crates/mr-codec/src/guard.rs:1290`.

**Gap.**
- `es.len()` chooses "epoch" or "epochs" (`guard.rs:1305`).
- `jf17_lockup_window_epochs_text_runs` tests `epochs_text`, which deduplicates on its own.
- So reverting the `g.1.last() != Some(&e)` guard leaves every row green.

**Fix.** Add a library row with two paths that share keys and are short at one epoch, and assert "epoch e".

### r1-N-5 (Nit): the WALLET_NAME note covers only the import calls

**Where:** `crates/mr-codec/src/export.rs` (`RESCAN_RULE`).

**What's missing.** The `bitcoin-cli rescanblockchain` and `getwalletinfo` lines that follow carry no `-rpcwallet`. When more than one wallet is loaded, which is the normal case once `createwallet` has run beside a default wallet, Core refuses them with "Wallet file not specified".

**Fix.** Print them as `bitcoin-cli -rpcwallet=WALLET_NAME …`, and say "each call" in the note.

**Placeholder itself: confirmed correct.** It contains no `<`, `>`, `$`, quote or glob character, so it is inert in bash, zsh, dash and fish.

### r1-N-6 (Nit): `upgrade --sibling-keys` swallows an md1 typed after it

**Where:** `crates/mr-cli/src/main.rs:248-250`, which rewrites only `--keys`/`--seeds`.

**Scenario.** `upgrade`'s `--sibling-keys` also takes `num_args = 1..` (`upgrade.rs:58`), and none of its values starts with `md1`. So `mr upgrade --sibling mr1… --sibling-keys K <md1>` still exits 2.

**Fix.** Add `--sibling-keys` to the list for `upgrade`, or document the limit.

## Checked and sound

**Item 9: misclassification.**
- **What moves:** only a value that starts with `mr1` or `md1` (either case, leading whitespace allowed). It moves only:
  - among the values of `--keys`/`--seeds`;
  - for the verbs that have a card positional;
  - before any `--`.
- **What cannot match:**
  - **Seeds and keys.** No seed (ms1 or words) or key (mk1, a `[fp/path]xpub` record, `@i=`) can match, so no secret moves.
  - **Files.** `--keys` takes no file paths; `--keys-file` is a different flag, since `strip_prefix("--keys")` gives `-file`, which is not `=`.
  - **Values of other flags.** A card that is the value of another flag (`--sibling`, `--bundle-card`, `--heir-file`, `--digest`) is not moved, because any other flag resets `flag_at`.
- **Other spellings and global options:**
  - **`--keys=K` / `--seeds=S`.** clap takes one value after `=` (probed: `--keys=P0 P1 <mr1>` refuses P1 as a positional, which was already the case). Moving the card in front of it is harmless, and `--seeds=S <mr1>` exits 0.
  - **Global `--network`.** `--network` and `--network=` before the verb are skipped correctly (probed, exit 0).
- **Error positions:** usage errors use the original argv (`clap_message(&e, args, …)` with `arg_position` over the typed line), so positions are given as typed.
- **Snapshots:** the ten changed snapshots differ only in the checklist lines and the WALLET_NAME lines.

**Item 10.**
- **Detection:** `NETWORK_GIVEN` reads `ValueSource::CommandLine` from either level, so `mr --network main decode` reads the card (probed).
- **Exemptions:** `units` and `create --sibling` are exempt, for the reasons given.
- **Wrong-network plates:** these now name the flag, and the text matches the manual.
- **Core and M15 rows:** the regtest rows append `--network regtest`. The M15 scripts and docs contain no `mr` read command without `--network`.

**Item 11.**
- **Spec text:** BIP 93 L82, "a codex32 string MUST be entirely uppercase or entirely lowercase", is quoted correctly. BIP 93 says nothing about display grouping.
- **Splitting and joining:** `join_ms1_groups` never joins two seeds that each start with `ms1`, and never joins words, since they contain a space.
  - Probe: a second seed typed without its `ms1` HRP is appended to the first and refused by length, without being read.
  - Probe: typos, a dropped group and a missing middle group are each refused as "invalid short checksum (input withheld)", with no 4-character window echoed.
- **Zeroization:** the old string is zeroized after the join, and the output is held in `Zeroizing`.

**Batch 3 fold.**
- **r1-M-1:** `date_tip` reaches `deadline_span` and `member_unlocks`. The tip line dates from `tip.time` only.
- **r1-N-1:** the floored lead in `older_lines` is correct.
- **r1-N-2:** the deduplication is correct, because the epoch loop is the outer loop.
- **r1-N-3 and r1-N-4:** the rows and the count are present.
- **r1-N-5:** the wording is in E51 and the manual.

**Hygiene and docs.**
- **Whitespace:** no CRLF anywhere in the diff or the toolkit commit, and `git diff --check` is clean.
- **Manual:** it matches the build, except for the Card input row (r1-I-1) and the explicit-path row (r1-I-2).

## Counts

0 Critical, 2 Important (r1-I-1, r1-I-2), 2 Minor (r1-M-1, r1-M-2), 6 Nits (r1-N-1 … r1-N-6). **NOT GREEN.**
