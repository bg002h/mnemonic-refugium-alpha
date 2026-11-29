# M15 private-signet change: adversarial review r1

Scope: `git diff origin/claude/project-thread-o0042a..HEAD` (459ae11, a8ddead):
`scripts/signet-rehearsal/{run.sh,selftest.sh,README.md}`; plus `/scratch/m15-sw/sw-hwi`.
Reviewer: independent agent, read-only.

**Verdict: 0 Critical / 0 Important / 5 Minor / 4 Nit.** I found no path that mines,
funds, signs or broadcasts on the wrong chain, and no false PASS in a recorded
TRACE row.

## Checked by me (commands run, not inferred)

- `PUBLIC_CHALLENGE` (run.sh:30) is byte-equal to `getblockchaininfo .signet_challenge`
  of `/scratch/bitcoin-signet`.
- The private node reports `chain=signet`, `signet_challenge=51`, 0 connections, tip 149. Its
  conf has `signet=1` at top level, and `[signet]` has `rpcport=38432`, `listen=0`, `connect=0`,
  `dnsseed=0`, `fixedseeds=0`. The public node is on 38332. `~/.bitcoin/bitcoin.conf`
  (mainnet) has no signet or rpcport lines.
- selftest.sh: 14/14 ok.
- hwilib 3.2.0: `signtx` returns `{"psbt", "signed": result != psbt}`. `main()` prints JSON
  and exits 0 on error. `DEVICE_CONN_ERROR = -3`. sw-hwi matches all three.
- sw-hwi: an unknown fp gives `{"error": ..., "code": -3}`. A non-hardened path gives an error
  JSON. An uppercase fp and the `'` notation both work. It returns
  `tpubDCGUF2Kjffqe8cLgb…` for bacon @0, which is equal to the run1 keys file. Run1 addresses
  (0,0) and (1,0) appear verbatim in `crates/mr-cli/tests/m15_offline.rs:341,347`.
- run1 transactions, decoded:
  - The addwait spend has version 2, locktime 0, vin sequence 3.
  - The heir tx has locktime 143 and sequence 0xfffffffd.
  - The addwait descriptor is `wsh(andor(pk(B),tv:older(3),…))`, so every path needs older(3).

## Wrong-chain analysis (no finding)

- Every Core call goes through `cli()` with a fixed `-datadir`. The main loop now runs
  `guard` before **every** stage (run.sh:489), including `fund`, which used to skip it.
- `guard` checks `chain=signet`. With `PRIV=1` it also requires challenge `51` and 0 peers.
  Otherwise it requires the pinned public challenge.
- If either node is down, the fallback cannot reach the other node or mainnet: a failed
  `cli` in `guard` exits (set -e on `i=$(…)`, or the empty string is not `0`). A wrong
  endpoint fails the challenge check.
- `mine` refuses unless `PRIV=1`. All three callers (`stage_mine`, `stage_fund`,
  `stage_heir_final`) run after `guard`, so `PRIV=1` together with a guard pass implies the
  OP_TRUE node.
- `FUND_WALLET` is used only under `PRIV=1`.
- sw-hwi only calls `decodepsbt`/`descriptorprocesspsbt`, which do not broadcast. It calls
  them on `SW_DATADIR`, which defaults to the private node.

## Minor

**M1. run.sh:322: a failed `sendtoaddress` in `fund` is swallowed.**
`echo "fund … $(cli … sendtoaddress …)" | log`: under `set -e` a failing command
substitution inside an `echo` argument does not abort.
- Scenario: `m15-fund` is empty or locked → the stage prints `fund (0,1) tb1q…: ` with no
  txid, mines a block anyway, logs balances and "succeeds". `spend` later dies with
  "no confirmed UTXO", so this is not a false PASS, but the fund row is wrong.
- Fix: `t=$(cli … sendtoaddress …)` as its own assignment, then echo.

**M2. run.sh:311: a failing `getblockcount` ends `mine` with a false "mined".**
In the `while [ "$(cli getblockcount)" -lt … ]` condition, a failing `cli` gives `[ "" -lt N ]`
(status 2). The loop ends, set -e does not fire in a condition, and `say "mined $n block(s): tip "`
prints.
- Scenario: the node dies mid-mine → the log says mined.
- Fix: read the height into a variable inside the body, or `h=$(cli getblockcount)` before
  each test.

**M3. run.sh:444: `heir_final` (PRIV=1) mines up to L before checking that `heir.hex` exists.**
- Scenario: heir_early was never run, or died before writing the hex → it mines L−h blocks,
  then `cat` fails. The heir card's lock is now in the past, so heir_card must be rerun.
- Fix: `[ -s "$WORK/heir/psbt/heir.hex" ] || die …` before mining. Ideally also require a
  recorded `heir-early ok` row. That precondition is pre-existing, but auto-mining makes skipping
  heir_early cheaper.

**M4. a8ddead / RESULTS-run1.md: the addwait "1 conf → -26 non-BIP68-final" half is not evidence of the card's older(3).**
BIP68 rejects any input with nSequence 3 and fewer than 3 confirmations, whatever its script,
so the refusal is caused by `SEQUENCE=3` itself.
- Q13 addwait is still supported, by the descriptor text (`tv:older(3)` on every path) and by
  acceptance with sequence 3. Nothing on-chain shows the script *requires* it.
- Neither half is recorded in results.tsv: `stage_spend` dies on refusal and records no row,
  so the "early" observation exists only in run1-q13.log.
- Fix: add a negative control that runs the same spend at ≥3 conf **without** SEQUENCE.
  Expect `PSBT incomplete` from the miniscript finalizer, or a script-verify refusal. Record it
  as a row. Also reword the RESULTS line.

**M5. The README does not document `SEQUENCE`.**
The env table (README:42 area) and the PRIV section omit it. README:70 says only "spending
needs nSequence 3".
- Scenario: the operator runs the addwait spend on the public run without it → the stage
  dies "PSBT incomplete". This is a safe refusal, but an unexplained one.
- Fix: add a `SEQUENCE | spend | input nSequence for an older(N) path` row.

## Nit

**N1. sw-hwi: signtx signs every input path the PSBT names for its fingerprint, with no allowlist (e.g. only `499h/1h/*`).**
A PSBT spending `m15-fund` (bacon, `m/86h/1h/0h/…`) would be signed by `--fingerprint 9a6a2580`.
Real HWI devices behave the same, so this is faithful mimicry. A `499h/` prefix check would
make the stand-in stricter than needed but safer.

**N2. sw-hwi: `descriptorprocesspsbt … "ALL"` gives 65-byte SIGHASH_ALL signatures on taproot inputs, where devices use DEFAULT.**
They are still valid. Passing `"DEFAULT"` matches devices and is identical for wsh. This only
matters if a `-tr` preset is run with sw-hwi.

**N3. sw-hwi: `"signed": out != psbt` can be true with no signature if Core only adds metadata (`bip32derivs=true`).**
This is identical to hwilib's semantics, and run.sh's `finalizepsbt … complete` gate catches
any shortfall. A stricter stand-in would compare `partial_signatures` /
`taproot_script_path_sigs` counts before and after.

**N4. The README is stale, and sw-hwi puts tprvs on argv.**
README:77–78 ("Not yet run against a node wallet … watch, fund, spend, migrate, the heir
halves") is stale after run1. sw-hwi passes master tprvs on bitcoin-cli argv (`/proc/*/cmdline`).
The seeds are public, so this is a secret-handling class issue only: non-gating, follow-up at
most.

## Selftest

The 4 new guard tests can fail: each asserts a distinct die message, and the positive test
runs `guard` under `PRIV=1` with challenge 51 and 0 peers. They do not cover:
- `mine`'s loop (the stub has no `generatetoaddress`);
- PRIV `fund`;
- `heir_final` auto-mine;
- SEQUENCE.

This is acceptable for a draft rehearsal script; M1–M3 would be cheap to stub.
