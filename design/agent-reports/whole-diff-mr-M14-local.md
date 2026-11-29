# Whole-diff review: M14 Core regtest end-to-end (e808d37..f37b773, toolkit 412c3017)

## Verdict: RED (0 Critical, 5 Important)

The GREEN code is correct. `decode`'s seat-fingerprints line works on every card shape I tried: full TLV, no TLV, a chunked 8-seat card (2 strings), a card with three seats at one shared path, and a fully keyed card. The `--for-spend` help and the manual text are right. Most rows test their rule.

The verdict is RED for three reasons:
- one row assertion cannot fail (I-1);
- two E49 facts are wrong or are not pinned the way the erratum says (I-2, I-3);
- one branch a row names is never reached (I-4);
- the repo's standard phase-close gate reports the M14 rows as passing on the owner's machine while 27 of them never run (I-5).

**What I ran.** I worked in my own worktree at `f37b773`, now removed. Probe logs and scripts are in `/scratch/code/shibboleth/m14-review-probes/`.

| Run | Core | Result |
|---|---|---|
| Baseline | v31.1 | 29/29 passed |
| 4 more baseline reruns | v31.1 | 29/29 each |
| Split-chain row | Satellite 0.2.4 (Core 25) | passed; the plain `/64/*` spelling is accepted, `<64;65>` is refused with "A function is needed within P2WSH" |
| No env vars, the repo's gate as written | the `PATH` Core (Core 25 first) | 29/29 "passed", 27 of them `skipped:` lines (I-5) |

Seven source mutations, each run against the whole M14 binary:

| Mutation | Rows that caught it |
|---|---|
| m1: open refusal moved after every other guardrail | step2_open_row_slot0, no_open_slot_destination, open_row_kept_off_slot0 |
| m2: `decode`'s fingerprint line dropped | decode_seat_fingerprints, hot_device_lost |
| m3: `member --for-spend` prints `"timestamp": "now"` | sweep_stock_core, ended_row_new_set |
| m4: recipe prints `older()` sequence + 1 | sweep_older_sequence |
| m5: "rows that qualify" dropped | open_row_kept_off_slot0, no_open_slot_destination, travel_row_to_slot0 |
| m6: `--lockup-no-window` never needed | lockup_window_longest_lead only; destination_repeats_consents did **not** catch it (m-1) |
| m7: `--for-spend` skips the open test | core_split_chain |

Under m6, `migration_per_member` also failed, with "bitcoind did not start". That is the harness's broken retry (m-3), not the mutation.

Other probes:
- step3 with `--bundle-card` in place of `--sibling` still passes (I-1).
- `current` refuses with "ends within the heir's scan" at the default `--min-lead 30d` on a negatively shifted slot (I-2).
- `verify --seeds` with an extra seed that fills no seat exits 0 and does not mention it. This confirms E49 (1)'s claim.

## Critical

None.

## Important

**I-1: step (3)'s "a sibling, not a bundle card" check can never fail.**
- **Where:** `crates/mr-cli/tests/m14_regtest.rs:2235-2237`, `m14_regtest_hot_lost_step3_new_set`:

  ```rust
  // A sibling, not a bundle card: the new card's bundle never lists it.
  let o = n.card.run(&core, "decode", &[]);
  lacks(&o, id);
  ```

- **What:**
  - `id` is the 16-hex set id from `create`'s "set id:" line.
  - `decode`'s bundle checklist prints a bundle card as `` `mr1` set {set_id_prefix:08x}… `` (`crates/mr-codec/src/kits.rs:1827`; `set_id_prefix: u32`, `header.rs:336`). That is only the first 8 hex digits, so the 16-hex id can never appear.
  - The assertion therefore passes whether or not the new card lists the compromised cards. This is the one sub-rule of the TRACE row (§7a "each also as `--sibling`, not `--bundle-card`, which would list a compromised card on the new card's bundle for good") that the test claims to check.
- **Reproduction (probe9):** I replaced `siblings(...)` in `base()` with `--bundle-card <s1>` and `--bundle-card <s2>`. `create` mints, and `decode` of the new card prints:

  ```
  also scan: `mr1` set f1955e37…; `mr1` set f294151a…; …
  ```

  The test still passes (1 passed).
- **Fix:**
  - Assert on the prefix as `decode` prints it: `lacks(&o, &format!("set {}…", &id[..8]))`.
  - Better, assert there is no `` `mr1` set `` entry at all on the "also scan:" line.
  - Add a negative control in the same test (the `--bundle-card` run above must show the prefix), so the check is proven able to fail.
  - Optional, for the spec thread: `create` accepts a `--compromised` card as `--bundle-card` without a word. A warning would cost nothing.

**I-2: E49 (3)'s premise is false. "Ends within the heir's scan" fires at an ordinary `--min-lead` on a negatively shifted slot.**
- **Where:**
  - `design/SPEC_ERRATA_mr_v0_1.md`, E49 (3);
  - TRACE "M14 build log" note ("'ends within the heir's scan' only past a `--min-lead` beyond the scan");
  - FOLLOWUPS `mr-spec-errata-e49` (3);
  - test `m14_regtest_i1_ended_row_new_set` (b), `m14_regtest.rs:1576-1585`.
- **What:**
  - E49 (3) says the best lead within e_hi is at least the horizon whenever the slot has an epoch past e_hi. It concludes that the refusal "fires only for a `--min-lead` longer than the scan", and it asks the spec thread to consider restating the condition.
  - That reasoning holds only for slots whose `after()`s are not moved earlier. Spec §6 (~L7484-7487) names the exception itself: "For a slot with negative j, meeting the lead may need an epoch past e_hi; `current` then answers e_hi and prints the shorter lead achieved."
  - For such a slot the lead at e_hi can fall below any `--min-lead`. The refusal then fires exactly as the spec text has it, so the spec text is right and the erratum would mislead the spec thread.
  - The row's (b) case reaches the refusal only through an owner with `--min-lead 11y`. It does not cover the realistic route.
- **Reproduction (probes 4-7):**
  - Setup: `wsh(or_d(pk(@0),and_v(v:pkh(@1),after(6000))))`, Δ = 3,000 blocks, regtest, row `keep shift:-k`, then `mr current --height 200 --time 1790000000 --slot 1 --min-lead 30d`.
  - k = 150, `--lead 10y`: "slot 1: epoch 193", "lead 2.3 years: the most the heir's default scan covers".
  - k = 193, `--lead 1y`: epoch 193, "lead 0.0 years: …". The lead shown is rounded down by `years_down`; at 30d it still answers 193.
  - k = 194 or 196, `--lead 30d`: exit 1, "mr: this slot ends within the heir's scan: move to a new set".
- **Fix:**
  - Restate E49 (3): the refusal fires when a slot's `after()`s are moved earlier far enough (a negative shift, or a to-deadline row) that its lead at e_hi is under `--min-lead`, or when `--min-lead` exceeds the scan.
  - Drop the suggestion that the spec's condition needs restating, and correct the TRACE build-log note and FOLLOWUPS (3) to match.
  - Pin the realistic case in `m14_regtest_i1_ended_row_new_set`: a row `keep shift:-k` with `--min-lead 30d` refused with `ENDS_WITHIN_SCAN`, then the driver's `Dest::NewSet`.

**I-3: E49 (4)'s Core 30.99/31.1 acceptance fact is "pinned" by a test that passes either way.**
- **Where:** `m14_regtest.rs:819-824`:

  ```rust
  eprintln!("Core {}: multipath spelling: {info:?}", core.version);
  if info.is_err() {
      return;
  }
  ```

  E49 (4) ("Pinned by `m14_regtest_core_split_chain`") and README.md's run table make the same claim.
- **What:**
  - For any Core ≥ 29, if `getdescriptorinfo` refuses `<64;65>`, the test returns early and passes.
  - The fact E49 (4) hands to the spec thread and to md's coordinator table is not enforced: Core v31.1.0 and v30.99 accept `importdescriptors` of a member's `<64;65>` spelling and derive the same addresses as the split-chain pair.
  - The committed logs do not carry the evidence either. `m14-core-v31.1-v30.99-v25.0.log` and `m14-core-v30.99.log` are nextest runs without `--success-output`, so the `eprintln!` line and Core 25's error text appear in neither.
  - I saw "Core 310100: multipath spelling: Ok(… multipath_expansion …)" only by rerunning with `--success-output immediate`.
- **Reproduction:** read the code above. Any Core ≥ 29 that refuses the spelling yields PASS.
- **Fix:**
  - Assert acceptance for the versions E49 (4) names (`core.version >= 300_000` must accept). Leave 29.x as "unproven" (log only), as the spec's table does.
  - Rerun the committed logs with `--success-output immediate`, or `--no-capture` for the split-chain row, so they show the multipath line, Core 25's refusal text and the version.
  - Small add-on: before asserting Core 25's refusal, assert that the same descriptor without `<64;65>` is accepted by `getdescriptorinfo` (probe8: Core 25 returns checksum `w3cadk7p`). That proves the refusal is the multipath spelling and not something else.

**I-4: the short-window row's "refused again → new set" branch is never reached, and E49 (2)'s e_hi case is never exercised.**
- **Where:**
  - TRACE row `m14_regtest_i1_lockup_window_longest_lead` ("…rerun (1); refused again → new set");
  - the `Migration::run` window branch, `m14_regtest.rs:1015-1037`;
  - E49 (2) ("Pinned by `m14_regtest_i1_lockup_window_longest_lead`").
- **What:**
  - The only test of the branch takes the success path, which I logged (probe2): `current --slot 1 --lead 10y` answers "slot 1: epoch 117" with exit 0, then the rerun at 10y and `address --epoch 117` succeed.
  - `Dest::NewSet("the lock-up window is short at every destination epoch")` is never returned by any test.
  - `current` never answers e_hi in this run: the output has no "lead … the most the heir's default scan covers" line, because 10y is met within e_hi, which has 180 days of slack. So E49 (2)'s reading ("when it answers e_hi … the build's driver takes that epoch") is not what the pinned test exercises.
  - The driver also never reads the printed "lead achieved" (`None if o.status.success() => Some(HORIZON)`). It reruns at the literal horizon.
- **Reproduction:**
  - probe2's log: `[current 30d] [address e1] [current 30d] [address e1] [current 10y] [current 10y] [address e117]`, e = 117, and no "the most the heir's default scan covers" line.
  - grep: `the lock-up window is short at every destination epoch` occurs only in the driver.
- **Fix:**
  - Add a fixture where the window stays under `--min-lead` at every destination epoch, so the rerun is refused again and the driver returns `NewSet`; assert that it does and that `current --lead <horizon>` was run.
  - Separately, add a fixture where `current --lead <horizon>` answers e_hi with "lead … the most the heir's default scan covers". A negative shift does it (see I-2). Have the driver read that printed lead.
  - If no admitted card can make the window short at every epoch, say so in E49 (2) and the TRACE row instead of claiming the branch.

**I-5: the repo's phase-close gate reports the M14 rows as passing while 27 of them never run.**
- **Where:**
  - `crates/mr-cli/tests/m14_common/mod.rs:35-47, 127-143` (skip rule);
  - CLAUDE.md "Phase close" (`cargo nextest run --locked`, TRACE rows by exact name, with no `MR_BITCOIN_BIN`/`MR_REQUIRE_BITCOIND`);
  - FOLLOWUPS `mr-m14-regtest-in-ci`, which covers cloud CI only.
- **What:**
  - On the owner's machine, `PATH` has Bitcoin Satellite (Core 25) at `/usr/local/bin`, ahead of `/usr/bin/bitcoind`, which is also Satellite 0.2.4.
  - Without the env vars, every row with minimum 260000 prints `skipped: the bitcoind on PATH … is Core 250000…` and returns. Nextest reports it as PASS, and "by exact name: M14 29 of 29" holds.
  - From M15 on, a regression in any §7a behaviour these rows pin passes the standard gate on this machine unseen. The README documents the skip-as-pass, but nothing ties the repo's gate to the env vars.
- **Reproduction (noenv.log):** `env -u MR_BITCOIN_BIN -u MR_REQUIRE_BITCOIND cargo nextest run --locked -p mr-cli --test m14_regtest` gives "29 tests run: 29 passed, 0 skipped". The log has 27 `skipped: the bitcoind on PATH` lines.
- **Fix:** do one of these, and record it in CLAUDE.md:
  - make the phase-close gate (CLAUDE.md, plan §6) run with `MR_BITCOIN_BIN=<verified Core ≥ 26> MR_REQUIRE_BITCOIND=1`, or run `scripts/regtest-spend/run.sh`, and quote its count;
  - or invert the default: skipping needs an explicit `MR_ALLOW_NO_BITCOIND=1` (cloud CI sets it), and a too-old Core on `PATH` fails rather than skips.

  Widen FOLLOWUPS `mr-m14-regtest-in-ci` (or file a new item) to cover the local gate as well as CI.

## Minor

**m-1: `destination_repeats_consents` never shows that `--lockup-no-window` binds at a destination, and its log check is tautological.**
- **Where:** `m14_regtest.rs:1355-1371`.
- **What:**
  - Row 2's kit lists `--lockup-slot`, `--lockup-no-window` and `--reorder-slot`. At its destination (e = 2), only `--lockup-slot` is needed.
  - The "refused naming a kit flag" assertion is an `any`, so the `--lockup-no-window` (and row 2/3 `--reorder-slot`) clause of the row is never exercised.
  - `logged.contains(f)` checks the driver's own log, which `Migration::address` builds from `m.consents = kit`, so it cannot fail.
  - Mutation m6 (window consent ignored) is not caught by this row.
- **Reproduction (probe1):**

  ```
  s=2 e=2 without --lockup-no-window: code 0
  s=2 e=2 without --reorder-slot: code 0
  s=3 e=2 without --reorder-slot: code 0
  s=1 without --reorder-slot: exit 1
  s=2/3 without --lockup-slot: exit 1
  ```

- **Fix:** pick row 2's wait and Δ so the window is short at E′ too, and assert that the run without only `--lockup-no-window` is refused with "override: --lockup-no-window". Drop the log-contains loop, or replace it with that per-flag refusal check.

**m-2: `i1_no_open_slot_destination`'s flag scan checks the test's own driver.**
- **Where:** `m14_regtest.rs:1483-1495`.
- **What:** `Migration` never adds those flags, and `consents` is empty here, so the loop cannot fail. The row's real coverage is that `run()` reaches `Dest::Member` without them (m1 and m5 caught it). "Never derived with `--for-spend`" is checked only as printed text.
- **Fix:** drop the loop, or keep it with a comment that it is documentation. The real check is that the destination `address` succeeds without any of the four flags; assert that explicitly per run.

**m-3: `Core::start`'s port-race retry is dead after the first failure.**
- **Where:** `m14_common/mod.rs:99-155` with `Drop` at 388-401.
- **What:**
  - On a failed start, `core` goes out of scope at the end of the loop iteration, and `Drop` runs `remove_dir_all(&self.dir)`.
  - Every retry then spawns `bitcoind -datadir=<removed dir>`, which exits at once with "Specified data directory … does not exist". All 5 attempts fail, then `panic!("bitcoind did not start")`.
  - The result is a spurious failure: safe in direction, but the comment's retry claim is false.
- **Reproduction:** under m6, `m14_regtest_migration_per_member` panicked "bitcoind did not start" after 1.2 s (5 attempts). This was 1 flake in 13 full runs. `bitcoind -regtest -datadir=<missing>` gives exactly that error, exit 1.
- **Fix:** `std::mem::forget` is wrong here. Instead, recreate the dir at the top of each attempt (`create_dir_all` inside the loop), or give `Core` a flag so `Drop` keeps the dir for a failed attempt.

**m-4: `move_new_set` does not exercise the row's "every kit … extra plates at their places" or "keep … plates and extra plates".**
- **Where:** `m14_regtest.rs:1840-1923`.
- **What:**
  - The old and new cards have no extra plates.
  - `verify --digest` and `verify --keys` run once, not per kit with that kit's seeds.
  - The order of steps is just the order the test runs them, so no assertion can fail on order.
  - The row's short rule names the extra plates and every kit.
- **Fix:** create both cards with extra plates (§5c), verify each kit (each holder's seeds plus the card), and assert that `create` prints the new set's extra-plate places. Or narrow the TRACE row's rule text to what the test checks.

**m-5: the hot-loss rows take X and the children's fingerprints from fixtures, not from what `mr` printed.**
- **Where:** `m14_regtest.rs:2052` (`rederived = SeedSpec::child(0, "A14", 24, 0)`, the same constructor as `x`) and 1972-1976 (the fingerprints computed by the test).
- **What:**
  - The recipe has the owner re-derive X from the child entry and kit notes (`<parent>/<len>/<i>:86:0`), and compare against the lost children's fingerprints, which `create` prints ("the hot child's master fingerprint: {fp}", `hotrun.rs:588`).
  - The tests never read those values from `mr`'s output. A wrong index or fingerprint printed by `mr` would go unseen here.
  - Also, step (3) is run with one retired child only. The "newest card with a child of X's parent when it is not one of them" case is not run.
- **Fix:**
  - Parse the child index from the kit-note device line or child entry, and the fingerprint from `create`'s "the hot child's master fingerprint" line, and use those.
  - Add a step (3) run with two children on the device (both `--retire-child`) and a newer non-compromised card given.

**m-6: the new row's "@i none" branch (partial Fingerprints TLV) is not tested.**
- **Where:** TRACE row `m14_decode_seat_fingerprints`; test `m14_regtest.rs:2386-2417` (full TLV and no TLV only).
- **Fix:** build a descriptor whose `tlv.fingerprints` omits one seat (md1-style), and assert "@1 none". The code path is `decode.rs:139-142`.

**m-7: secret handling (non-blocking per the 2026-08-27 ruling).**
- **Where:** `m14_common/mod.rs:755-783`, 318-325, 349-357.
- **What:** each signer wallet's descriptor carries an account `tprv`, passed on `bitcoin-cli` argv (`importdescriptors`, `walletprocesspsbt`). `import` puts the whole request, `tprv` included, in its panic message.
- **Why it doesn't block:** only the public test seeds are used, and no committed log contains a `tprv`/`ms1` (I grepped both logs).
- **Fix (follow-up only):** if the job is ever pointed at non-test keys, pass RPCs through `-stdin`, and redact `desc` in the panic text.

## Nit

**n-1: `hot_lost_multi_set`'s fallback branch is dead, and its assertion contradicts the spec.**
- **Where:** `m14_regtest.rs:2304-2315`.
- **What:**
  - The `--hot-on <n1>` run succeeds (probe: `success=true`), so the `else` branch never runs.
  - If it did, `assert_eq!(n2.child, Some(xp))` would contradict §7a ("drop `--hot-on`: this replacement takes its own child and its own device").
- **Fix:** delete the branch, or assert `n2.child != Some(x)` and a new device there.

**n-2: wrong section cited for the `--open-slot` rule.**
- **Where:** E49 (6) and the comment at `m14_regtest.rs:742-743`.
- **What:** both cite "§7 `member`" for "an open slot still needs `--open-slot`". That sentence is §6 (spec ~L7461-7462).

**n-3: `run.sh` details.**
- **Where:** `scripts/regtest-spend/run.sh:37-39` and `m14_common/mod.rs:36-41`.
- **What:**
  - The fallback branch expands `"${f[@]}"` from an empty array under `set -u`. That aborts on bash < 4.4, such as macOS `/bin/bash` 3.2.
  - Separately, `MR_BITCOIN_BIN` naming a directory without the binaries silently skips when `MR_REQUIRE_BITCOIND` is unset. A named directory should fail.
- **Fix:** use `${f[@]+"${f[@]}"}`, and treat a named but invalid `MR_BITCOIN_BIN` like a named too-old Core.

**n-4: E49 (4) names the wrong call for Core 25.**
- **What:** E49 (4) says Core 25 "refuses it" next to "`importdescriptors`", but the test checks Core 25 with `getdescriptorinfo`.
- **Fix:** say which call refuses.
