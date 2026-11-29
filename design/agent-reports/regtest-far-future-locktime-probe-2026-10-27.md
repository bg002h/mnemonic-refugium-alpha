# Regtest far-future locktime probe (W-14), 2026-10-27

Question (owner): "Re: 1 bit wire change: can you run a local testnet to test whether or not this actually works? I suspect 2038 is the latest year that can be represented by date."

Setup. Core `Bitcoin Core version v25.0.0` (`/usr/local/bin/bitcoind`, `-regtest`, rpc 28443), datadir `/scratch/code/shibboleth/w14-regtest-probe/datadir2`. `mr` built with `cargo build --locked -p mr-cli` into `/scratch/code/shibboleth/w14-regtest-probe/target` (`mr 0.1.0-dev (b52a5ac7)`). Spec/repo files not edited. Scripts and raw artefacts are in the probe dir (`mrc.sh`, `bip32.py`, `rawcltv.py`, `mine_to.sh`, `msprobe/`). Test seeds: BIP-39 "abandon x11 about" and "legal winner ... yellow", regtest only.

## 1. What the horizon bits limit

Spec L10205 / L10342 / L10422-10428: the field is 5 bits holding **whole years** (11 ... 31; absent = 10), and it replaces the 10-year default span of the heir's scan (e_hi) and the owner guardrails. It does not store a date and does not store an epoch count.
Epoch locks come from `D_k(e) = A_k + e*Delta_k` (spec L12426), so the number of epochs the scan covers is (years * blocks-per-year at the **9-minute block conversion**, spec L10915) / delta; the horizon bounds how many years ahead of the tip are scanned, and the 2038 bound is a separate limit on time-kind `D(e)` values only.

Verdict: the horizon bits limit a span in years (hence indirectly the number of epochs scanned), never a calendar date; the 2038 date limit belongs to time-kind locks, not to this field.

## 2. Time-based limit

(a) rust-miniscript as vendored (`vendor/miniscript`, 13.0.0; `src/primitives/absolute_locktime.rs`: `MAX_ABSOLUTE_LOCKTIME = 0x7FFF_FFFF`, `MIN = 1`). Probe crate `msprobe` with a path dependency on the vendored crate, `Miniscript::<PublicKey, Segwitv0>::from_str("and_v(v:pk(K),after(N))")`:

```
after(1) -> OK
after(499999999) -> OK
after(500000000) -> OK
after(2147483647) -> OK
after(2147483648) -> ERR absolute locktimes in Miniscript have a maximum value of 0x7fffffff; got 0x80000000
after(4294967295) -> ERR absolute locktimes in Miniscript have a maximum value of 0x7fffffff; got 0xffffffff
```

(b) `mr` (built from this repo head). Cards made with `mr create TEMPLATE --network regtest --height 973352 --time 1793000000 --delta-seconds 31536000 ... --preset none` plus keys, roles, seeds. Results:

- template `after(1900000000)`, 1-year delta, default horizon: accepted, with `warning: slot 0 ends at epoch 7 (time 2,120,752,000, ≈ 2037-03-15)` and `a time delta: this set's time locks end by 2038-01-19 in this release (§5); `create` suggests heights`.
- same plus `--horizon 15`: exit 1,
  `mr: the time delta's deadlines end at epoch 7 (time 2,120,752,000, ≈ 2037-03-15), before the tip plus the horizon (15 years): use heights (a time delta covers a 15-year horizon only while the tip is before 2023-01-19)` / `why: funds received after the set ends need a new set to leave by` / `override: --accept-set-end`.
- template `after(2147483647)`: accepted, `warning: slot 0 ends at epoch 0 (time 2,147,483,647, ≈ 2038-01-19)`.
- template `after(2147483648)` or `after(4294967295)`: exit 1, `mr: template: md1 cannot carry this template: the descriptor does not parse (the parser's text would quote the template, so it is not shown)`.
- `--epochs --anchor-time 2147483648`: exit 1, ``mr: `--anchor-time 2147483648`: an anchor time is 500,000,000 … 2,147,483,647 (0x7FFF_FFFF, 2038-01-19), the most a time lock can be (§4)``.
- `--epochs --anchor-time 2147483647`: exit 1, `mr: the time anchor 2,147,483,647 (≈ 2038-01-19) is beyond the tip plus the horizon (10 years)` / `override: --accept-anchor`.

(c) Core 25.0 on regtest, key = a wallet pubkey:

```
getdescriptorinfo wsh(and_v(v:pk(KEY),after(2147483647)))  -> ok, checksum s9w6ulm3
getdescriptorinfo wsh(and_v(v:pk(KEY),after(2147483648)))  -> error -5 "A function is needed within P2WSH"
getdescriptorinfo wsh(and_v(v:pk(KEY),after(4294967295)))  -> error -5 "A function is needed within P2WSH"
deriveaddresses (with checksum) of the 2147483647 form      -> bcrt1qpn76j0uh3ncd...zqf06k
tr(KEY,and_v(v:pk(KEY),after(...)))  any N -> error -5 "Miniscript expressions can only be used in wsh" (N=2147483647), "... is not a valid descriptor function" (N=2147483648, 4294967295)
```
(Core 25 has no tr() miniscript at all; deriveaddresses without a checksum says "Missing checksum" and is not informative, so the derivable case was run with the checksummed descriptor.)

Verdict: hypothesis confirmed for the descriptor/miniscript layer: time-kind `after()` is capped at 2^31-1 = 2038-01-19 03:14:07 UTC in rust-miniscript, `mr` and Core alike.

## 3. Height-based far future (H = 2,812,952)

Rate first: with regtest defaults Core mined only ~65 blocks/s (10k blocks in 154 s, slowing as the chain grew), projecting past 12 hours. Cause: regtest's default `-checkblockindex` re-checks the whole index per block. Restarted with `-checkblockindex=0 -checkmempool=0 -dbcache=2000` (a fresh datadir): ~14,000 blocks/s, so the full H was reached in about 3.5 minutes; the 90-minute fallback (H = 1,260,000) was not needed and H = 2,812,952 was used as briefed.

Time handling: regtest block time = max(MTP+1, mocktime) and a block more than 2 h past the node's clock is rejected (`time-too-new`). At 14k blocks/s the chain would outrun the clock, so `mine_to.sh` calls `setmocktime(MTP+3000)` before each 5,000-block batch.

Key and script: wallet-held key, descriptor `wsh(and_v(v:pk(tpubD6Nz.../0/77),after(2812952)))#4dfme980`, address `bcrt1q6aaumwtjwxnys7r70ppcj639xr3nhscfwu8z920me2cxtu028jvqzkwda5`, funded with 1 BTC (txid `2984a4dce0d2ee82d5b8ed9af89aecd6039f19ca64a42bb90eaafeb32a9b56dd`). Spend built with `createrawtransaction` (nLockTime 2812952, sequence 0xfffffffe), signed with `signrawtransactionwithwallet`: `{"complete":true}`, witness has 2 items.

`testmempoolaccept` of that one signed spend, at each tip:

```
tip=5102     (chain start)   {"allowed":false,"reject-reason":"non-final"}
tip=2812950  next=2812951    {"allowed":false,"reject-reason":"non-final"}
tip=2812951  next=2812952    {"allowed":false,"reject-reason":"non-final"}   (= H-1)
tip=2812952  next=2812953    {"allowed":true,"reject-reason":null}           (= H)
tip=2812953, 2812954         {"allowed":true}
```
Sent and mined: spend txid `0b1f222994db8042f82726d54453ee05e069904e41b48f4b7ac4db13cbfd3281`, `{"confirmations":1,"locktime":2812952}`. Note the off-by-one a reader may trip on: a tx with nLockTime = H is final once the **tip** is H (it is mined in block H+1), so "accepted at H-1" in the brief reads "accepted at tip H".

The 500,000,000 boundary:
- vendored rust-miniscript: `AbsLockTime 499999999 : is_block_height=true is_block_time=false`; `500000000 : is_block_height=false is_block_time=true`; `2147483647 : is_block_time=true`. A lock mixing the two kinds is refused: `Contains a combination of heightlock and timelock`.
- Core: `after(499999999)` and `after(500000000)` both parse as wsh descriptors; together in one and_v: `... is not sane: contains mixes of timelocks expressed in blocks and seconds`.
- Consensus, raw CLTV scripts `<n> CLTV DROP OP_TRUE` in P2WSH, tip height 2.8M, MTP 1.79e9: n = 499999999 `{"allowed":false,"reject-reason":"non-final"}` (read as height 499,999,999, far ahead of the tip); n = 500000000 `{"allowed":true}` (read as the time 1985-11-05, long past).

Verdict: height-based `after(2812952)` works on a real node 35 yearly epochs past the tip (non-final at H-1, accepted and mined at H), and 499,999,999 is the last height; 500,000,000 and up is read as a time.

## 4. `mr` with a long horizon

Flag: `--horizon <years>` ("The heir's default scan horizon in years (11 … 31; 10 is the default, written by omitting the field)"). Template `wsh(or_d(pk(@0/**),and_v(v:pkh(@1/**),after(1000000))))`, `--delta-blocks 52560` (one yearly epoch), tip 973,352:

```
--horizon 31 : exit 0   "the heir's default scan (horizon 31 years): epochs 0 … 35, 72 descriptors for 1 slot, about 72 s"
--horizon 32 : exit 1   mr: `--horizon 32`: the horizon field holds 11 … 31 years (§3)
--horizon 35 : exit 1   mr: `--horizon 35`: the horizon field holds 11 … 31 years (§3)
--horizon 63 : exit 1   mr: `--horizon 63`: the horizon field holds 11 … 31 years (§3)
--horizon 10 : exit 1   mr: `--horizon 10`: the horizon is at least 11 years; 10 is the default and is written by omitting the field, and no card sets a horizon below it (§3)
(no --horizon): exit 0  "the heir's default scan (horizon 10 years): epochs 0 … 12, 26 descriptors for 1 slot, about 65 s"
```
With the anchor at 980,000 (just past the tip) `--horizon 31` also gives `epochs 0 … 35`. Reason (spec L10915): the scan converts years to blocks at 9 minutes per block (more blocks per year than the 52,560-block epoch), plus the 180-day margin, so 31 years already reaches epoch 35 for a 52,560-block delta.

Verdict: current `mr` refuses any horizon above 31 years; but with a 52,560-block yearly delta, 31 years already scans 35 epochs, so the 6th bit is needed only for horizons beyond about 31 years (a 35-year life date from a 50-year-old heir's perspective, or 63-year horizons), not for "35 yearly epochs".

## 5. Faking time with `setmocktime`

Method. `setmocktime` is only the node's clock; block time = max(MTP+1, mocktime) and the only future bound is mocktime+7200 s, so jumping mocktime in one step to the target and mining 6-12 blocks moves the MTP there (the MTP is the median of the last 11 block times). Wallet w2 mined the blocks; coinbase subsidy is 0 at height 2.8M (regtest halves every 150 blocks), so the funding came from the early 50 BTC coinbases of the first wallet, located with `scantxoutset` (probe wallet reload hung on rescanning 2.8M zero-value coinbases, so it was abandoned and a blank wallet `w3` with the same key imported at "now" signed the funding tx).

(a) `wsh(and_v(v:pk(tpubD6Nz...Yi1t/0/5),after(2147483647)))#2ul2eydh`, funded 1 BTC (fund txid `9b86ed79f2972826b12a7b4ed93bd3c487932de4e5a457fdfee0f82aea609ab2`, vout 0). Spend: nLockTime 2147483647, sequence 0xfffffffe, signed by Core's wallet (`complete: true`). `testmempoolaccept` after `setmocktime 2147483647` and one block at a time:

```
before jump: MTP=1795255410 -> non-final
h=2813066..2813070 tip.time=2147483647 MTP 1795255410 / 1795258409 / 1795258410 -> non-final
h=2813071 MTP=2147483647 -> non-final          (lock == MTP is still not final: rule is lock < MTP)
h=2813072..2813076 tip.time=2147483648 MTP=2147483647 -> non-final
h=2813077 tip.time=2147483648 MTP=2147483648 -> allowed
```
Sent and mined: txid `b4bbe01aa79c9b78df257a2a709d303156c23fe42714378aacb8ea7e54c3cfe8`, confirmations 1 at MTP 2147483648, i.e. 2038-01-19 03:14:08 UTC. Header times beyond 2^31 are fine (uint32).

(b) Descriptor layer: no. Core refuses `after(2147483648)` and `after(4294967295)` (step 2c), the vendored miniscript and `mr` refuse them (step 2a/b). `raw()` is accepted only at top level (`wsh(raw(...))` -> "Can only have raw() at top level"), so a P2WSH script with a time lock above 2^31-1 cannot be written as a miniscript or descriptor.

Consensus layer: yes. What I did: `rawcltv.py` builds the witness script `<n> OP_CHECKLOCKTIMEVERIFY OP_DROP OP_TRUE` (n as a minimal script number, 5 bytes above 0x7fffffff, e.g. `05faffffff00b17551` for n=4294967290, `decodescript`: `faffffff00 OP_CHECKLOCKTIMEVERIFY OP_DROP 1`), funds its P2WSH address, then builds the spend by hand (version 2, sequence 0xfffffffe, nLockTime n, witness = [script]) and submits it. Results with `testmempoolaccept` as MTP rose:

```
MTP=2147483648: lock 499999999 non-final | 500000000 allowed | 2147483648 non-final | 3000000000 non-final | 4294967290 non-final | 4294967295 non-final
MTP=2147483701: 2147483648 allowed (nLockTime 2147483648)
MTP=3000000002: 3000000000 allowed
MTP=4294967295: 4294967290 allowed | 4294967295 non-final
```
Mined (after `invalidateblock` of the first max-time block so the txs fit into a block): lock 2147483648 txid `4dfa22834f033b27e1f02394e5161548153eff17ebd9c308a55341a3b6c410cb`, lock 3000000000 txid `f254c93ebb4bc25bbfeb0e3976ed896f59ab8b9d33e572a9a99bc69341e4928f`, lock 4294967290 txid `ce39b7930448ec01425f65d2c81dd7152a917b4224d7559528132e4544247be1` (`{"locktime":4294967290,"confirmations":1,"witness":["05faffffff00b17551"]}` in a block with time 4294967292).

Limits hit.
- 2-hour future rule: a block is refused if its time exceeds the node's clock by more than 2 h, so mining at 14k blocks/s on a fixed clock would stall; worked around by raising mocktime before each batch (and, for the 2038 and 2106 jumps, setting mocktime straight to the target; there is no per-block step limit, only the future bound).
- A restart without the clock: after the first `stop`, `bitcoind` refused to start ("The block database contains a block which appears to be from the future ... Only rebuild the block database if you are sure ...") because the real date was behind the tip. Fix: start with `-mocktime=<tip time>`. The first datadir was abandoned for this reason and a second (`datadir2`) was used.
- Hard ceiling: block time is a uint32. At mocktime 4294967295 six blocks mined, MTP reached 4294967295 and the next block failed: `CreateNewBlock: TestBlockValidity failed: time-too-old, block's timestamp is too early`; `setmocktime 4294967296` and above fail the same way (the time wraps). So chain time and MTP stop at 2106-02-07 06:28:15 UTC and no later block can be created.
- nLockTime 4294967295 can never be satisfied by a time-lock: finality needs lock < MTP, and MTP cannot exceed 4294967295 (it showed non-final at MTP 4294967295). A usable ceiling is 4294967294.

Verdict: consensus accepts a raw CLTV time lock above 2^31-1 (tested at 2147483648, 3000000000 and 4294967290, spent and mined once MTP passed them), but no descriptor or miniscript tool can express one; the chain itself ends at the uint32 time of 2106-02-07.

## Answer to the owner

1. You are right about dates: a time-based `after()` stops at 2147483647 (2038-01-19 03:14:07 UTC) in rust-miniscript, `mr` and Core; `mr` and Core refuse 2147483648 and above (mr's `--anchor-time` text names 2038).
2. Raw consensus allows time locks up to 2106 (tested at 2147483648, 3000000000 and 4294967290, all mined on regtest after faking MTP), but nothing that makes descriptors can express them.
3. Height locks work far past 2038: `after(2812952)`, 35 yearly epochs out, was non-final at tip H-1 and accepted and mined at tip H; heights end at 499,999,999, from 500,000,000 up the number is read as a time.
4. The horizon field counts years (11 ... 31), not dates, so the 6th bit does not interact with 2038; `mr` today refuses `--horizon 32` and up, but a 31-year horizon on a 52,560-block delta already scans epochs 0 ... 35 (scan converts at 9 min/block), so the bit is only needed beyond about 31 years.
5. Practical regtest notes: needs `-checkblockindex=0` (14k blocks/s vs 65), mocktime raised as you mine, and `-mocktime=` on restart.
