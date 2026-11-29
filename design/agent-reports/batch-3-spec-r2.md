r2: 0C/0I/2M/1N

# mr-batch-3 spec, review r2 (spec PR 118, `spec/batch-3` at `d01d6646`, base `dd7cf5c7`)

Reviewer: Opus, independent, 2026-10-29. I worked read-only on the worktree. The scope was the whole of `git diff dd7cf5c7..HEAD -- design/ scripts/`: spec §13 and the sections its items name, E61, TRACE "mr-batch-3" (17 rows), FOLLOWUPS, WORDING_REVIEW and the three script lists. I checked it against architect `batch3-grade` (1), (3a), (4) and (8), `batch2-wd-r1` (5)-(7), and `batch3-md1` (the fold).

**Probes.**
- **Setup.** I used a detached worktree at `d01d6646` under `/scratch/cache/batch3-r2/`. Three throwaway tests, appended to `p13s_items.rs` there, dumped these fixtures:
  - CO, COA, COn and COnA, with RB, RB′, F2r0, K1, <C>, <F>, XP0 and XP0′;
  - U, an unrelated set with letter B at seat @0;
  - AX.
- **Commands.** Every command below ran on the installed `mr 0.1.0-dev (dd7cf5c7)` and `mk 0.13.0`. That is the same code as the head, since the PR changes no `crates/`.
- **Restore.** The shared target's `debug/mr` was a `7d86f073-dirty` build before I started. I rebuilt it from the real worktree, and `mr --version` now prints `d01d6646`.
- **Cleanup.** I removed the worktree with `git worktree remove --force` and the directory with `rm -r --`. Nothing tracked was edited and nothing was committed.

**Verdict.**
- **Faithful.** All six fixes match their architect texts. I checked this by script, and each architect sentence occurs verbatim in the spec: item (1)'s two sentences, (3a)'s clause, (4)'s clause, (5)'s <k>, and (6)'s two texts.
- **Fold.** The fold's two pieces close what they name; both are measured below.
- **Sonnet.** I found no product point left for Sonnet to decide.
- **Safety.** No fixed text prints a wrong card, seat binding or policy key, an unrunnable command or a false PASS in any case I could reach.

## Critical / Important

None.

## Minor

### M-1 [fold] B3-MD1 (c) gives `export` the tip form of texts (b) and (d) when its run is given `--height`, and no row pins either

- **Location.** Spec §7 `--network` *The tip in a rerun* L26648-26652 ("and in `export` when its run is given `--height` and `--time`"), §13 Build impact (6), and TRACE `b3_rerun_tip_export_runs`.
- **What the fold added and pinned.**
  - (c), the rerun line on AX, is pinned by that row.
  - (a), on `export`'s stdout seat line, is pinned by `jf8_pr63_9a` (*Tests that change*).
- **What nothing pins.**
  - (d), the coin-type warning, in an `export` run given `--height` on an explicit-path card. `pr54_export_coin_type_warning_tagged_per_card`, the only `export` run of (d), passes `--epochs`, so it pins the bare form.
  - (b), the mixed-network second remedy, in such a run.
- **Severity.** This is a coverage gap, not a known failure. A build that left `export`'s (d) bare would pass the suite. On a card with an epoch axis, that bare rerun followed with the run's own tip narrows the default scan with exit 0. That is the harm B3-MD1 (c) exists to stop: the architect measured "epochs 0 … 0" for "epochs 0 … 4", and I re-measured it on AX.
- **Why Minor.** The rule is one verb-wide condition, so the risk is a build slip, not an undecided point. The spec text decides it. Everything fails safe: no command is wrong as printed.
- **Fix text.** In `b3_rerun_tip_coin_warning_text`, add a leg:

  > `mr export <COIN0> --network signet --seeds <the three seeds> --height 323000 --time 1793000000`: exit 0, stderr's coin-type warning ending "rerun with `--network main` and a mainnet tip in `--height` and `--time`"; `pr54_export_coin_type_warning_tagged_per_card`'s `--epochs` run keeps "rerun with `--network main`" (lacks "--height")

### M-2 [fold] Secret handling (never C or I): I-1's "keep none of these with this kit's seeds except each device record" tells the creator to keep a passphrase seed's device record with its ms1 plate

- **Location.** Spec §5d AT4 L21674-21677, E61 item 3 and WORDING_REVIEW B3-W2.
- **What the text says.** Read literally, "keep none of these with this kit's seeds except each device record this kit kept before this run" makes the device record the one thing kept with the kit's seeds.
- **The exposure.** At Alice's COnA kit, that record is RB. Its fingerprint and xpub sit beside seed B's ms1 plate ("ms1 plates: seed B, seed C, seed F"). Together they give an offline test of B's passphrase.
- **The conflict.** The same kit's notes say "never store the ms1 plate of a passphrase-protected seed with that seed's mk1 plate or with a card that carries its fingerprint: each gives an offline test of passphrase guesses". `member` prints "this output carries your seeds' keys: never keep it beside your seeds".
- **Pre-existing root.** §6's `--no-fingerprints` note already asks "keep the device record of every seat with the creator's kit". The fold's wording makes "with this kit's seeds" explicit, and AT4 and AT5 now rest on it.
- **Severity.** Secret handling, per the 2026-08-27 ruling. I log it as a follow-up and it does not gate.
- **Suggested text, for a later round.** "except each device record this kit kept before this run: keep it where the kit notes keep it, apart from the seeds' ms1 plates, for the next `mr address`, `mr verify` and `mr member` run".

## Nit

- **N-1 [fold] TRACE B2 row `p13s_at4_text`'s span is stale.** Its Rule (L7445) still describes the pinned span as running "to "once the addresses are taken,"". After I-1 that anchor falls mid-sentence, before "keep none of these … `mr member` run,".
  - No effect today. §13 *Tests that change* says `S2_AT4` takes the clause "its last instruction included", and the test pins the line whole.
  - Fold r1 left this row unedited on purpose, as batch 2's. Re-word it when the build re-quotes the B2 rows.

## Fold-specific checks

- **I-1 closes its loop (measured).** I walked COnA at Alice's kit with the kept records, following the new text literally, so `@1=<K1>` is included for "every other seat … that this kit's seeds fill". Each step ran twice in a row:
  - **AT4, session 1.** `mr verify` exits 0 with "record 1 → seat @0, sc:152b-…" and "record 3 → seat @2, sc:d37f-…". `mr address` exits 1 and prints "mint it from the record: `mk encode …`". I minted the plate with the real `mk encode`, and the plate in place of "@0=RB" gives exit 0, "address (receive, index 0, shape 0 (id f25a3090)): tb1qw3utdk…".
  - **AT5, seat @2 and seat @0 lines.** With "@0=RB", exit 1 and the `mk encode`. With its plate, exit 0, "policy (for registration on a signer holding seat @2):", policy key @0 tpubDCnNZtA1…YphLN (the right one), and stderr "seat 0: plate 1 carries no master fingerprint: …", as the rationale quotes.
  - **AT4, session 2** (index 1). Exit 0, tb1qm0cvkgwu2nvqnfkd6xjd3a7ts4x4uqzw3zyl3z20a0kc546whqrqjzeycy.
  - **AT5 again.** The same right key.
  - **Result.** Nothing the second session needs is discarded by the first. The minted plates and the `--seat-check` values are re-made each session.
- **The `export` tip form runs as printed in every case MD1 names** (AX, measured on today's binary):
  - **With `--height`** (signet tip): exit 1, the warning and "nothing to export". Followed with `--network main` and 900000/1749571767: exit 0, "epochs 0 … 4 …". RED, followed with the run's own tip: exit 0, the impossible-tip warning and "epochs 0 … 0".
  - **With `--epochs 0..0`:** the bare warning. Followed with `--network main`: exit 0, "epochs 0 … 0 (--epochs)".
  - **With `--exhaustive`** (also "without `--height`"): the bare warning. Followed: exit 0, "epochs 0 … 7610 (--exhaustive …)".
  - **With no tip on an axis card:** refused before any rerun prints ("this card has an epoch axis: give the tip …").

  Every value matches TRACE `b3_rerun_tip_export_runs`. The tip-form text itself is the architect's simulation, as the row says.

## Mandatory checks

### 1. Create-input table

The flags come from `--help` of the built `mr` and `mk 0.13.0`. Every flag below exists today. The batch adds no flag.

| Printed command (where) | Flags | Verb requires | Missing / non-existent |
|---|---|---|---|
| AT4 `mr address` (§5d) | `--network`, `--shape`, `--epoch`, `--slot`, `--index`, `--seeds`, `--keys` (now with "SEAT=<kept record>"), `--seat-check`, `--kits-updated`, `--height`, `--time`, `--card` | `--epoch`, `--slot`, `--index`, `--height`, `--time`, mr1 | none (run twice above) |
| AT4 `mr verify` | `--network`, `--card`, `--seeds`, `--keys` | none | none |
| AT4 `--seat-check SEAT=sc:X` | no set id, so it names the positional card | – | parses (run) |
| `mk encode` (printed by `address` and `member`) | `--xpub`, `--privacy-preserving` or `--origin-fingerprint`, `--origin-path`, `--policy-id-stub` | – | none (run) |
| AT5 `mr member` | `--network`, `--shape`, `--epoch 0`, `--slot 0`, `--for-spend`, `--as policy`, `--height`, `--time`, `--seeds`, `--keys` (now "@0=<kept record>"), `--seat-check`, `--card` | `--epoch`, `--slot`, `--height`, `--time`, mr1 | none (run) |
| Item (1) | `address`, `member` (every form) and `verify` with `--seat-check <parent set>:@0=sc:…` and `--card <parent>` | as above | none (RED runs) |
| Item (5) remedy (advice) | `--keys` bindings, `--funded-address`, `--index` | on `upgrade` | none |
| Item (6) `verify` rerun | `--network main` (or `signet`, `testnet`, `regtest`); `--hot-key` re-exported | `verify` has no `--height`, so the bare form is right | none |
| Item (7), texts (a)-(d), tip verbs | `--network`, `--height`, `--time` on `create`, `upgrade`, `address`, `member` (including `--for-spend`) and `current` (whose rerun keeps its required `--lead`) | as listed | none |
| Item (7), `export` | with `--height` (clap: `requires = "time"`, conflicts with `--epochs` and `--exhaustive`), the tip form; without it, the bare form | – | none (run) |
| Item (7), bare forms | `verify`, `export` without `--height`, `lost-or-stolen` (whose `--height` and `--time` run no tip check) | – | none |

A chain run refuses a `--card` from another set ("card 2e78c62aed09f7be names no card given: it is not a later card of this set; ask the sender", measured with U). So item (1)'s tie cannot reach an unrelated set's card.

### 2. Case table (every cell decided)

- **Item (1)**, in `verify`, `member` (every form) and `address`; §13 (i)-(iv), §5d L21562-21571, §7 L26508-26510:
  - **Addendum** (COA with CO's XP0 and label value L): the seat ties. `verify` prints "tied by `--seat-check`" and "verify: passed"; `address` prints its address; `member` exits 0.
  - **Successor:** a kept seat ties, being the same chain key. A replaced seat cannot tie: a seed replacement takes a fresh letter, and a privacy or hot-child replacement a new round, so its path differs (§5d *Which replacement*, *The hot seat on a successor*).
  - **Another number, letter, path or key:** no tie, and today's refusal stands (ii).
  - **A key half or wallet half that differs:** refused by its half, before P's untied refusal (iii).
  - **A value naming no card given:** the warning, and it checks nothing (iv).
  - **`export`:** unchanged.
  - **Roots:** no item (1) rule depends on a root.
- **Item (3a)**, AT5, printed whole on every line:
  - **Seat among <FP_SEATS>** (COA, "@0 and @2"; fingerprints on all used seats): today's route, a copy or a new export, checked by fingerprint.
  - **Not among, "none"** (COnA, no fingerprints), kit keeps the record: the kept record, then a plate with the right key (run).
  - **Not among, kit keeps none:** "register no policy here with that seed".
  - **Not among, a copy of the plate exists:** the copy route, first.
  - **The seat's own signer:** cannot register until the prompt (warned; the text says so).
  - **Some fingerprints** (an addendum's unused parent seat, a `00000000` entry): the same per-seat split.
  - **Addendum or successor:** <FP_SEATS> is the new card's.
  - **Roots:** none of these cells depends on a root.
- **Item (4)**, AT4, per seat with the passphrase seed's letter, and the hot seat where §13 says:
  - **Among <FP_SEATS>:** a new export.
  - **Not among, kept records:** those records for that seat and for every other seat not among them that the kit's seeds fill.
  - **Not among, none kept:** the stop.
  - **After the run:** the records stay kept (I-1, run above).
- **Item (5):**
  - the "bindings" and "no bindings" forms when some key is from `--keys` (U5S; U5P and U5F);
  - today's texts otherwise;
  - the searched form and `funded_elsewhere` are unchanged (matches `upgrade.rs` L913-L929).
- **Item (6):** `Some(0)` gives the mainnet text, every other value the test-network text. `create`'s text is unchanged.
- **Item (7):**
  - five tip verbs, plus `export` with `--height`;
  - bare forms in `verify`, `export` without `--height`, and `lost-or-stolen`;
  - the TLV refusal unchanged;
  - `upgrade` prints none of (a)-(c) (grep: neither `uprun.rs` nor `upgrade.rs` calls the four functions or `seating::`);
  - the call sites I grepped match §7's lists: `coin_remedy` (3), `coin_rerun_alternative` (4), `network_note` (2), `no_seat_line` (2), `Warning::CoinType` (1).

### 3. Advice lens

- **(3a), AT5 with a mistyped passphrase at COnA.** <FP_SEATS> is "none", so the clause allows only the kept RB, or a copy of a plate minted at `create`.
  - RB′'s key (tpubDDaabg…) is reachable only by a new export, which "never from a new export" forbids.
  - I re-ran the Critical's reproduction to confirm that the text, not the code, is what closes it: RB′ gives exit 1 with `mk encode … tpubDDaabg…`, and its plate gives exit 0 and the wrong key.
  - Following the new text, no wrong policy key can be offered.
  - Kits printed before the build keep the old route. That is r1 M-3, deferred, and the fold did not change its text.
- **(4) AT4 at COnA.** Followed literally, twice, it passes (above). On COA (fingerprints), the clause beginning "at a seat not among them" does not trigger for @0, so today's route stands.
- **(1).** CO's extra-plate label value, with `--card <CO>`, is exactly the remedy the untied refusal names. The tie is sound only within one chain, and the chain run enforces that (U, above).
- **(5) and (6).** Each remedy followed leads to a passing run: TRACE `_runs` rows, measured by the architect and the author.
- **(7).** Every rerun I followed with the named tip runs. Today's bare reruns followed with the run's tip fail as the rows' REDs say: COIN0, XM, XO and XK were measured by the author and r1; AX's `export` by me.

### 4. Run what you print

- **Rows that pin text only,** each paired with a `_runs` row: `b3_at5_unchecked_text` and `b3_at4_kept_record_text` (whose tests also run the route, FOLLOWUPS `mr-batch-3-runs-owed` (3) and (5)), `b3_verify_hot_key_coin_text`, `b3_rerun_tip_create_text`, `b3_rerun_tip_read_text` and `b3_rerun_tip_coin_warning_text`.
- **"Not printed":** `b3_upgrade_funded_unsearched_key_text`.
- **Gaps:** r1 M-1 and M-2 (deferred) and M-1 above.
- **Behaviour unchanged by the build.** The `_runs` rows of items (3a), (4), (5) and (6) pin behaviour the build does not change, so they pass at base and their REDs are "today and after". The failing REDs at base are the `_text` rows and item (1)'s two rows; I re-ran those REDs, and every line matches TRACE.
- **Item (1)'s GREEN address** tb1qw3utdk… is the architect's simulated value. It equals what I measured for COnA's index 0. Same template, same keys (XP0's xpub is RB's) and the same chain 4 make it a consistent value.

### 5. Deferred minors in touched text

None is now C or I.

- **`mr-batch-2-spec-r3-deferred-minors`:**
  - **M-1** ("which must say "verify: passed"" against the caveat): COnA's step 1 still ends "verify: passed, but seat @0 is only filled: …" (measured), and the line begins "verify: passed". Stays M.
  - **M-2** (the stop at a seat no shape uses): now the kept record, or "take no address here with that seed", which leaves the shapes that do not use that seat to the other seeds. Fails closed. Stays M.
  - **M-3:** regraded I, now item (4).
- **`mr-batch-2-spec-r2-deferred-minors`** Note (an `upgrade` card's `00000000` passphrase seat): it now takes the kept-record route, or the same stop as before where no record is kept. Stays as filed.
- **`mr-batch-2-build-r1-deferred-minors` S1 M-2** (the `!= 00000000` filter of <FP_SEATS> pinned by no row): the same list now feeds AT5's Critical-fix clause (Build impact (2)).
  - r1's reason for keeping it M, "the seating rule refuses on its fingerprint", is not established. Seating treats a declared `00000000` as "decides nothing" in places (`seating.rs:1532`, `:4134`), and I did not measure a record at such a seat.
  - Even so it stays M. The spec decides the filter exactly, and the build reuses the list `at4` already gets. The defect would need a code slip in existing code, and a missing row is not a false PASS.
  - A `b3_at5_unchecked_text` leg on a card with a `00000000` entry would close it.
- **`mr-batch-2-build-r1-deferred-minors` S3 M-1:** closed by `b3_verify_hot_key_coin_runs`.
- **`mr-fold-j1-spec-r4` r4 M-3** (AT4's KIT_SEEDS at a replaced seed): the clause is untouched by this diff. Loud, and its remedy works. Stays M.
- **`mr-batch-3-spec-r1-deferred-minors` M-1 to M-3:** the fold did not change their text. Not re-reported.

### 6. External facts

- **BIP-39 and BIP-32:** a passphrase changes the seed, hence the master key and its fingerprint (the first 4 bytes of HASH160 of the master public key). "another key" holds.
- **BIP-388:** a signer finds its own key by its `[fingerprint/path]` origin. A plate with no master fingerprint gives a policy its own signer cannot register, and the measured warning agrees.
- **Core:** `getblockchaininfo` `blocks` and `mediantime` are correct.
- **SLIP-44:** coin type 0′ is mainnet, 1′ every test network.
- **mk1:** the printed `mk encode` flags run in mk 0.13.0 (I minted plates with it).

## Design concern (ungraded)

- AT4's and AT5's clauses send the hot seat (and a seat the card keys by xpub) to the kept record or the stop, although a hot device's export involves no passphrase. This is over-restrictive and fails closed. Not measured.
