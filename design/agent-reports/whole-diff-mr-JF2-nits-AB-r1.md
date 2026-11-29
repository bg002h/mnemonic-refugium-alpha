# Whole-diff review r1: JF2 Nits batches A and B

Scope: `345535b..2d02f83` (A: c5f6331, ea76d5d, ff50473, 8432c8a; B: 9beb865, e2e7f15, cbc9072, 2d02f83; 62f9635 CI; 125385b merge) plus toolkit `0c06ed4`, `c891844` (45-mr.md).
Items: R2-30 ... R2-45, R2-47 ... R2-55, R2-S4, R2-S5, R2-S7, R2-S8; M3 review r1 folds M-1 ... M-4, N-1, N-3, N-4.

**VERDICT: NOT GREEN, 0 Critical / 1 Important / 5 Minor / 3 Nit. 2,000 passed, 0 failed, 30 ignored.**

## Gates run

- `CARGO_INCREMENTAL=0 cargo test --locked --workspace --no-fail-fast` (one run, `target/tmp/jf2nits-r1.txt`): 2,000 passed, 0 failed, 30 ignored (summed over every `test result` line, doc tests included).
- `cargo fmt --check`: clean. `cargo clippy --locked --all-targets -- -D warnings`: clean.
- TRACE rows by exact name: all 35 new test names (batch A 16 = 14 in the A table + M-3/M-4 rows listed under the B table; batch B 18; plus `jf2_s3_...`) each match exactly one passing test. Counts in the TRACE batch notes (16 and 18) are right.
- CI (GitHub): run 316 on `125385b` all green: Linux leg (fish and zsh required, "Install fish and zsh" correctly skipped on self-hosted), Windows leg, clippy, fmt, doc, vendor, and `regtest (Bitcoin Core 31.1)` (3 min 8 s, includes `m14_regtest_sweep_sendall`). Run 317 on `2d02f83` (docs only): fmt, regtest, doc green; test/clippy/vendor jobs were still in progress when read, nothing red.
- Vectors: 12 vector files changed (8 batch B + 4 batch A), every hunk is an intended text change. Snapshots: only intended text.

## Important

### I-1. `sendall` recipe sweeps the whole wallet for no-lock and absolute-lock paths (`handout.rs` `recipe_sendall`, `spend_recipe` step (1) text)

For a path with no relative lock the printed command has no `inputs`:
`bitcoin-cli -rpcwallet=WALLET_NAME -named sendall recipients='["DESTINATION"]' options='{"locktime":1312560,"psbt":true}'`.
Step (1) of the same recipe tells the reader to "import every member to be swept in one call", so the wallet holds several members. `sendall` without `inputs` spends every spendable UTXO of the wallet, not "this member's". The command then:
- sweeps other members' coins to the DESTINATION that was chosen for this member (the destination rule differs per member: open slot, compromised hot child, migration epoch), or
- builds a transaction whose single `locktime` is wrong for another member's input (a later `after()`; the signers cannot finalize it, `sendrawtransaction` says non-final).
The pre-batch text (`sendall` "with `inputs` and `locktime`") scoped the sweep. Only the relative-lock branch names inputs, and only because it needs `sequence`. The regtest row passes because its wallet holds one member.
Fix: print `inputs` (txid/vout, no `sequence` when the path has no relative lock) for every path, or say in the text that the wallet must hold only the swept member's coins (and drop "import every member ... in one call" from the sendall variant). Add a two-member regtest row.
Severity: failure is mostly loud (non-final / incomplete PSBT), but the over-sweep to the wrong destination is possible when the same signers can sign the other member too.

## Minor

### M-1. The relative-lock `sendall` line has a trailing "(one object per UTXO)" that breaks paste (`handout.rs` `recipe_sendall`)
The line ends `options='{...}' (one object per UTXO)`. `bash -n` on it: `syntax error near unexpected token '('`; in fish `(...)` is a command substitution. The doc comment on `spend_recipe` promises each step "pastes into bash, zsh, dash and fish". The reader must edit TXID/VOUT anyway, so the failure is loud, but the parenthesis is on the command line. Move it to the path line above or its own prose line. `jf2_s5_forspend_recipe_runnable_commands` pins the parenthesis. Nothing parses the recipe in fish/zsh (the shell rows cover export calls only), which is why it passed.

### M-2. The older() `sendall` form (`inputs` with `sequence`) is never run against Core
`m14_regtest_sweep_sendall` runs only the @1 absolute path (no `inputs`). The printed `{"inputs":[{"txid":...,"vout":...,"sequence":N}]}` option (sequence = `older` value; time locks `value | 1<<22`, BIP 68) is correct on reading (Core `sendall` takes `inputs[].sequence`; v2 transactions by default; `locktime` and `psbt` are valid options), and the older-sequence row uses `walletcreatefundedpsbt`, not `sendall`. Add a regtest row that executes the printed older() line.

### M-3. Rerun command drops consent flags (`member.rs` RecipeCall)
`head`/`tail` print the card, network, epoch, slot, `--for-spend`, tip, and `--keys`/`--seeds` placeholders only. A run that needed `--open-slot` (still required under `--for-spend`), `--accept-stub-mismatch` or `--accept-unconfirmed-seeds` prints a rerun that refuses. Loud, not wrong, but the step reads as complete.

### M-4. R2-55 family left half done (`seating.rs`, `export.rs:1645`, `seat.rs:198`, `create/sibling.rs`)
"seat @0, letter A: ... give seat 0's mk1 plate with `--keys`" (vector `m10a_refuse_seat_no_fingerprint_match` and `m10a_refuse_seat_candidates`) now mixes `@0` and `0` in one sentence. Many other card-seat texts still print bare numbers ("seat {seat}: the card carries its xpub ...", "seat {i}: ...", `export` "seat {i}", "card letter X for seat {seat}"). FIXLIST scoped R2-55 to the missing-seat line, so this is a consistency gap, not a missed item; fix at least the same-sentence mix.

### M-5. "(any time, an open row)" is keyed on height <= 1, not on the row (`tip.rs height_when`)
A template literally written `after(1)` that is not an open row would also be labelled "an open row". The data (`LockOrigin::Open`) is available at the call sites in `guard.rs`/`describe.rs`; use it or word the text "(any time)".

## Nit

- N-1. TRACE: the two M3-review rows (`jf2_m3r1_m3...`, `jf2_m3r1_m4...`) sit under the Batch B table but are counted in Batch A (16). The counts are right; the placement is confusing.
- N-2. CI: the hosted step runs `sudo apt-get install -y fish zsh` without `apt-get update`; a stale hosted image index can fail it. The `test-macos` job sets no `MR_REQUIRE_SHELLS` (fine, but unstated). The YAML itself is sound: job-level `env: ${{ matrix.shells }}` with `''` on windows is read as empty by `jf_items.rs`, and the `if:` matches only hosted Linux.
- N-3. `m14_regtest_sweep_sendall` comment says Core "is not run in the authoring environment"; CI did run it green on 125385b, so the comment is stale after this review.

## Hunted items that hold

- (1) Recipe validity otherwise: `createwallet` with `-named wallet_name=... disable_private_keys=true blank=true descriptors=true` is valid for Core 25-31; `tr -d '\n' < import.json | ... -rpcwallet=W -stdin importdescriptors` is valid (`-stdin` reads one argument per line); `-named sendall recipients='[...]' options='{...}'` argument names and JSON are right (`recipients`, `options.locktime/inputs/psbt`); `psbt` is right for a watch-only wallet; quoting is single-quoted JSON, no heredoc and no `$(...)`; the network option comes from `export::bitcoin_cli` (testnet note and bitcoin.conf lines printed first); only public descriptors and placeholders (`SEEDS`, `MK1_PLATES`) are printed, no seed or key echo. Sequence reasoning (blocks: value; seconds: value | 1<<22; max over locks) and locktime (`max` of absolute locks; wallet default replaceable gives a non-final sequence) match BIP 65/68/112 and the spec.
- (2) `height_when`: "(reached)" at height <= tip is right. A transaction with nLockTime L is final in a block of height > L (`IsFinalTx`: `nLockTime < nBlockHeight`), so at tip == H the next block (H+1) accepts `after(H)`. The "past (spends in the next block)" text for a deadline at the tip (R2-50) agrees with E48 (a), and the manual line matches the code. The guardrail still passes a deadline == tip at lead 0 (pre-existing, not changed).
- (3) R2-31: only passing guardrail lines are filtered; refusals return earlier and consented warnings go to `checks.warnings`, so they keep their text. R2-32 `create` and `export` share one estimator. R2-38 grouping and `slot_ranges` are right for non-adjacent slots. R2-42: no parse error echoes the value (named by fault kind). R2-49 `wait_text`: year branch at >= 0.95 years, days below. R2-52: `mk1` plates do not match the `mr1` prefix, so hoisting is safe. R2-53, R2-54 (exit codes pinned, manual table consistent with E51), R2-S7 (position 0 is the first symbol after `mr1`; checked against the spec L4022/L4044 example, `p` at position 2), R2-S8 (`decode` hot seat) are correct.
- (5) Every `#[ignore]`d row in `m14_regtest.rs` was checked against each changed text (`deadline:`, `years)`, `opens`, `then ... after each`, block/second nouns, `seat N`, `does not exist`, `spending cost`, scan-time, recipe lines, WALLET_NAME note, `retired`, `sendall`): the only affected strings were `deadline height` (updated) and the `sendall` row (updated in cbc9072). `printed_sendall_options` reads the first quote after `options='` and the JSON has no single quote, so the printed options JSON is what the row passes to Core. No other ignored row (`m14_common`, `m2_bch_exhaustive_sweep`) depends on a changed text.
- (6) Re-pinned tests, 12 vectors, snapshots: intended changes only (`stress_create` snapshot lost 548 lines of duplicate spending-cost blocks by R2-38 grouping, as expected).
- (7) CRLF handled in the new tests (`replace("\r\n","\n")`); Windows leg green. FOLLOWUPS entry text matches the tree (counts, commit ids, and the owner choices for R2-54).
