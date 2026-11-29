# Whole-diff review: mr M9 (guardrails, spec §6)

- **Reviewer:** independent adversarial whole-diff review (plan §6 gate 4).
- **Diff:** worktree `/home/claude/wt/mr-m9`, branch `m9-guards`, `cddb756..2b232a9`
  (`a921954` RED, `dc0d44d` GREEN, `2b232a9` docs). 30 files, +9051 / −5.
- **Inputs read:**
  - plan §0, §3 M9 (and M3, M5, M10-M13 for how the guardrails are used), §4, §6 and §13;
  - TRACE (75 `m9_` rows), FOLLOWUPS, errata E26 and E27;
  - spec `a3897e5`: §6 in full (L4399-4827), §3 L1455-1476 (the consent bit), §4 L2044-2062, §5 L2340-2392, §5a L2550-2605, §7 L4840-4885 (tip), L5287-5300 (spending cost) and L5945-5990 (e_hi), §10 L6885-6900;
  - the vendored md-codec `tree.rs` (`InternalKey`);
  - Bitcoin Core `src/kernel/chainparams.cpp` (master, fetched from GitHub).

## Verdict

**NOT GREEN: 0 Critical, 2 Important, 5 Minor, 6 Nit.**

Both Importants are really owner decisions on the spec. Each has a recommended default, and each also needs work on the M9 side before M11-M13 wire the guardrails:
- **I1:** the literal 9/11-minute rates make a row that *lengthens* a wait "open".
- **I2:** the spec's cost self-check is false for every `thresh`, so `tree_costs` refuses every `thresh` template.

The rest of the phase is sound:
- every worked number re-derives by hand;
- the decision-point construction is exact;
- the anchors are verified;
- earlier phases are untouched;
- every gate is green.

## Gates (each run once, output captured)

| Gate | Result |
|---|---|
| `cargo test --locked --workspace --all-targets --all-features` | EXIT 0: 394 passed, 0 failed. 2 tests ignored, both from earlier phases: `flag_coverage_every_synopsis_flag_has_a_row` (M11) and `m2_port_bch_sweep_full_two_error` (on demand). |
| `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` | EXIT 0 |
| `cargo fmt --all --check` | EXIT 0 |
| `RUSTDOCFLAGS='-D warnings' cargo doc --locked --no-deps` | EXIT 0 |
| `ci/repro/vendor-freshness.sh` | EXIT 0: vendor satisfies Cargo.lock; both git sources are grounded (miniscript 98 files). |
| All 75 M9 TRACE rows by exact name | 75 of 75. Each row's test ran and passed; there are 76 `m9_` tests, the rows plus `m9_guard_clamped_is_named`. A naive `awk` split first counted 74, because row L6895's cell contains an escaped `\|`. By exact name, all 75 are present. |
| Corpus regeneration | `mr vectors --out <tmp>` and `diff -r` against the committed tree: identical, 264 files. |

The build ran inside the worktree. `target/`, the gate logs, the scratch copy and the probe tests have been deleted. The worktree is clean.

## Independent verification

### Tip anchors (E27): all three verified

Block explorers are blocked by the egress policy: mempool.space, blockstream.info, blockchain.info, blockcypher, blockchair, btcscan and mempool.emzy.de all returned 403 on CONNECT. GitHub is reachable.

- **signet: genesis 1,598,918,400. Verified.** `chainparams.cpp` L537: `CreateGenesisBlock(1598918400, 52613770, 0x1e0377ae, …)`.
- **testnet3: genesis 1,296,688,602. Verified.** `chainparams.cpp` L284: `CreateGenesisBlock(1296688602, 414098458, 0x1d00ffff, …)`.
- **mainnet: block 840,000 at 1,713,571,767. Verified cryptographically.**
  - Core's `m_assumeutxo_data` (L192-195) gives the block's hash: `0000000000000000000320283a032748cef8227873ff4872689bf23f1cda83a5`.
  - I took the header fields from a GitHub-hosted dump (`Caximorris/MatiTradingBot` `block_840000.json`): version 710926336, prev `…918494ab`, merkle `031b417c…a5894f`, time 1713571767, bits 386089497, nonce 3932395645. The same timestamp also appears in `ordinals/ord` docs.
  - I rebuilt the 80-byte header from those fields and double-SHA256'd it. The result equals Core's hash exactly, so the timestamp is authenticated by proof of work, not by trusting the dump.
  - The date is 2024-04-20 00:09:27 UTC. The block's median time past is 1,713,570,208, about 26 minutes earlier, which is irrelevant against 180 days.

FOLLOWUPS `mr-tip-anchor-refresh` can record that the values are now verified. It remains open only for moving the anchor to a recent block. Core's list goes up to 965,000 (`00000000000000000001595977e6…`).

### 1. Worked numbers, re-derived independently (own Python, not the crate)

Every figure below matches both the crate and its test comments.

| Figure | Mine |
|---|---|
| e_hi for `after(952560)`, Δ 26,280, tip 900,000 | target 1,513,200; (560,640 // 26,280) + 1 = **22** |
| e_hi, 25-year horizon | 55 |
| e_hi at tips 917,520 / 917,519 | 23 / 22 |
| e_hi on the time axis | 8; last epoch E = 11 |
| Scan cost, S = 32 | 1,472 descriptors, 1,472,000 scripts, 2 calls, 147,200-script probe, 274 s |
| Scan cost, S = 6 | 276 descriptors, 1 call, 71 s |
| §4 minimum-delta example | e_hi 35 → 36 epochs, 2,304 descriptors, 425 s ≈ 7 min |
| Exhaustive scan | last epoch (499,999,999 − 952,560) // 16,384 = 30,459, so 30,460 epochs; 1,949,440,000 scripts; 341,169 s ≈ 3.95 days |
| Horizon | 584,400 blocks (10 years); 1,811,640 (31 years); 28,800 blocks of margin |
| Far-lock thresholds | 5 × 365.25 × 86,400 / 660 = 239,072.7 → 239,073 blocks; 157,788,000 s |
| Rate examples | 5 · 52,560 · 660 = 173,448,000; 4 → 138,758,400; 65,535 · 660 = 43,253,100 |
| Lock-up window | 1.8e9 − 1,794,700,000 − 4,320 · 660 = 2,448,800 |
| Open exact decision | t > D − 17,984 = 1,242,016 |
| Narrow interval | t < 1,244,368; E_1 = 30,440 |
| Reorder (a) | 1,797,300,000 / 1,794,000,000; gaps 2.7e6-6e6 |
| Reorder (b) | T0 + 1,480,000; gaps 4.52e6-6e6 |
| `--min-lead` 30 days | ⌈2,592,000 / 600⌉ = 4,320 blocks |
| Minimum deposit | 451 WU · 250 = 112,750 sat |
| Latest tip for a time delta | 2³¹ − 1 − 315,576,000 = 2028-01-19 |

**Are the expected values independent?** Yes, apart from a few vector checks:
- The RED commit `a921954` holds every test with its hand derivation in comments.
- GREEN `dc0d44d` changed only `m9_props.rs`'s case counts; no expected value moved.
- A few vector checks compare vector text with the crate's own output (Nit n5).

### The flagged spec figures: which is right

- **"1 epoch ≈ 114 days" against 102.**
  - 16,384 · 540 / 86,400 = 102.4, so 102 days at 9 minutes.
  - 16,384 · 600 / 86,400 = 113.8, so 114 days at 10 minutes. That is also 9,830,400 s, the time minimum.
  - §4 L2048 itself says "16,384 blocks (about 114 days at 10 minutes per block)". The spec is internally split: §4's 10-minute gloss against §6's rule "durations use 9 minutes".
  - **The code follows §6's rule and is right under it.** The example should read "≈ 102 days" for a 16,384-block Δ (Nit n2).
- **Vault "about 109 vB" against 116.75.**
  - By hand: the `multi_a(2,…3)` leaf script is 3·33 + 3 + 1 + 1 = 104 bytes.
  - The witness is 1 + 2·65 + 1 + 105 + a control block.
  - With the vault's two leaves the control block is 65 bytes plus its length byte, 66 in all, giving 303 witness WU; plus 164 WU for the input, 467 WU = 116.75 vB.
  - 108.75 vB is the single-leaf form.
  - **The code is right.** The spec's figure is the leaf with no sibling.
- **`set-wait:1008` typed for 100,800.**
  - §5a L2427 limits set-wait to v ∈ 1…65,535 and applies it only to `older()`.
  - 100,800 is out of range, and in the transposed template the heir's unit is an `after()`.
  - **The spec text cannot be literal; the code's reading (set-wait:1008 on the decay lock's `older(52560)`) is reasonable.**

### 2. Arithmetic

**Exactness.**
- All comparisons are `i128`, with blocks at 540, 600 or 660 s.
- Time locks on the height axis never occur, because `axis_of` picks height only when every lock is block-based.

**Ties.** "Not before" is implemented as strict `<` in:
- the open test: `m < t + thr`, `s ≥ t + thr`, `m + thr < s`;
- the reorder test: `p0 < q0 && qm < pm`;
- the removal reorder: `o < p0`.

**Completeness of `decision_points`.** Every opening has the form `max(c, t + r)`. For a comparison of two openings, one offset by k, the only order changes are at `t = c_a − r_b + k`, `t = c_b − r_a − k`, or the slope point `c − r` (k = 0, r its own wait). The function emits `c − r ± k` over all constants, all waits (including 0) and all offsets (including 0), so that is a superset of these points.
- In the open test, both `t + thr` (as a wait of `thr`) and the offset `thr` are supplied.
- Between consecutive points every comparison is constant, so the half-unit midpoints and both ends decide exactly.
- The unbounded window adds `last + 1`.
- **No counterexample can fall strictly between tested points.**
- Probe: I replaced the midpoints with the left point. 8 `m9_guard` tests failed, so the construction is exercised.

**Overflow.**
- The new modules are clean.
- `scan_cost` and `Symbolic` saturate. Delta 0 is refused by `Evaluator` (`DeltaZero`).
- **One pre-existing M3 overflow is reachable through M9** (Minor m2).

### 3. Clock

- There are no clock reads anywhere in `crates/`.
- `Cargo.lock` has no `chrono`, `time`, `jiff`, `humantime`, `coarsetime`, `quanta` or `instant` crate.
- The scan test is shown to catch a planted read.
- **It is not alias-robust, however** (Minor m5).

### 4. Row checks

- **Member row check.** The order is:
  1. no path (NUMS and Liana key-path-only give no key path, since only `InternalKey::Slot` is spendable, per md-codec `tree.rs:23-31`);
  2. same-type mixing (height with time `after()`, blocks with seconds `older()`, per §4 L2064);
  3. sorted-fragment backstop;
  4. type;
  5. sanity.

  It runs at epoch 0 and E_s in `writer_table`, and at the first receivable epoch in `writer_policy`. It matches §5a L2583-2600.
- **Duplicate rule.** It compares the rendered script at e = 0 and e = 1, with an offset that keeps symbolic values above every minimum. There are no false duplicates, but clamp-induced true duplicates are missed (Nit n6).
- **Decode stays lenient.**
  - `writer_table` is called only by the writer (`writer_policy`) and by `corpus_m5`'s "writer" field.
  - Recovery goes through `Evaluator::from_walk` and `rows::resolve`, which are untouched.
  - M5's `m5_row_corpus_committed` byte-identity test passes, so the stricter `writer_table` changed no M5 vector.
  - M5's property floors still pass.

### 5. Spend weights, by BIP-141 witness arithmetic

The input is 41 non-witness bytes · 4 = 164 WU. I derived these by hand and they match:

| Template | Witness (WU) | Input (WU) | vB |
|---|---|---|---|
| `wpkh` | 1 count + 73 sig + 34 key = 108 | 272 | 68.0 |
| `tr()` key path | 1 + 65 = 66 | 230 | 57.5 |
| `wsh(multi(2,…3))` | 1 + 1 dummy + 2·73 + (105-byte script + 1) = 254 | 418 | 104.5 |
| `tr(NUMS,multi_a(2,…3))` | 1 + 130 + 1 + 105 + 34 = 271 | 435 | 108.75 |
| owner-heir `wsh` (`or_d(multi, and_v(v:pkh, after))`) | script 138: 105 + IFDUP NOTIF 2 + v:pkh 25 + 4 + CLTV + ENDIF; witness 1 + 1 + 146 + 139 = 287 | 451 | 112.75 |
| heir tap leaf | 1 + 65 + 40 + 34 = 140 | 304 | 76.0 |
| heir tap leaf with a sibling | 32 bytes more of control block | 336 | 84.0 |

I also hand-counted `wsh(thresh(2,pk,s:pk,s:pk))`: script 111, witness 1 + 146 + 1 + 112 = 260, so 424 WU. The planner agrees; `max_weight_to_satisfy` does not (I2).

### 6. Earlier tests and vectors

- The diff touches only `m9_*` tests, their vectors and the manifest (+64 lines, no deletions).
- Every pre-M9 vector is byte-identical, and the regeneration diff is empty.
- The API changes are new in M9 (`paths.rs` is a new file). No earlier assertion was weakened.
- `eval.rs` only gains accessors.

### 7. Property test

- **The property is meaningful.**
  - Opening is a max over locks, so an added lock or a removal can only delay a path.
  - The floors check every class it claims to cover: removals, additions, clamps and ranges.
  - A positive control over `open`, short set-waits, negative scales and shifts must find at least 50 opens.
- **Case counts.** Raising them to 1,000 and 4,000 to meet unchanged floors is legitimate.
- **The narrowing is exactly the E26 rate artifact.** I confirmed that the property really fails outside it (see I1).
- **Mutation probe.** I changed `paths::opening` to take the *min* of fixed locks instead of the max, in a scratch copy. `m9_guard_open_monotone_property` failed and shrank to `"keep keep add-deadline-height:0 add-deadline-height:-1"`. The property catches a real regression.

### 8. Printed texts

These match the spec verbatim:
- "spendable immediately by";
- "deposit before \<date\> or the order inverts";
- "deposit at least N days before the deadline";
- "an heir's default scan will not find this; tell them to use `--horizon` or `--exhaustive`";
- both minimum-deposit lines;
- "unlocked here: …; locked at slots …";
- the epoch-less line (S written out);
- the "unrecoverable until" line with the set id substituted, and the other §6 closing lines;
- "funds at this row then leave by a new set, §7a";
- the tip line;
- "an heir's default scan may not reach members funded with this tip";
- the §3 consent-bit warning.

The prints deferred to M11-M13 are listed in FOLLOWUPS `mr-m11-m13-guard-flags`.

One content gap: the consented hand-out print omits some paths (Minor m1).

### 9. Panics

- I probed every guard function with tips at `i64::MIN`/`MAX`, −1, 0, the range edges, leads 0 / `from_days(u32::MAX)` / 30 days, epochs up to `u64::MAX`, and horizons up to `u32::MAX`.
- The only panic is M3's `first_receivable_epoch` (Minor m2).
- With that line saturated in a scratch copy, 2,448 probe combinations ran clean.

## Findings

### Important

**I1 [owner decision on the spec]: the 9/11-minute rates alone make a changed path "open", even when the row lengthens the wait.**
- **Where:** `guard.rs:2173-2182` (`open_test`: the member at `Rate::Fast`, slot 0 at `Rate::Slow`) and `paths.rs:563` (a height converts as `t0 + (v − h0)·r`).
- **What the code does.** It follows the literal §6 L4411-4416 ("each side converts all of its blocks, including a path's own locks of both kinds, at that side's rate").
  - On the time axis, the *same* `after(H)` converts to `(H − h0)·540` at the member and `(H − h0)·660` at slot 0.
  - These are the same chain event, yet they are 120 s per block apart.
  - That exceeds the 2,016 · 660 = 1,330,560 s threshold once H is more than 11,088 blocks (about 77 days) past the tip, which is at every epoch ≥ 1 with any Δ ≥ 16,384.
- **Failure scenario** (my probe, template `EXACT_TIME` = `and_v(v:after(1260000), older(time 10 units))`, Δ 16,384, tip (1,255,000, T0)):
  - `keep set-wait:20` and `keep scale:+2` both **lengthen** the wait, so the member is strictly later than slot 0.
  - `open_at_tip` still reports them open ("earlier than at slot 0 by more than the threshold") at epochs 1 and 3.
  - `open_handout` returns **Refuse** at those epochs.
  - Every hand-out from such a row therefore needs `--open-slot`, and a marked row's consent bit is set for a path that never opens early.
- **What it contradicts.** Two explicit spec statements:
  - §6 L4522: "adding a lock … never opens a path earlier than slot 0's";
  - the open test's purpose: "some key can spend sooner than the template allows".
- **How the tests handle it.**
  - `m9_props` was narrowed to avoid exactly this case.
  - The r10 M4 case of the transposed-unit vector relies on it (m4).
- **Scope.** Paths that carry a height `after()` and a time-based `older()`. A time `after()` with a block `older()` keeps the intended bias, because only relative waits convert there.
- **Recommended default** (for an erratum and the owner):
  - On the time axis, convert every *absolute height* at the nominal 600 s on both sides.
  - Keep the 9/11-minute bias for relative block waits only: the uncertainty the bias models is how long a relative wait takes, and a height is one event for both sides.
  - This restores the §6 monotone property, and `m9_props` can then draw the full pool.
  - Until the owner rules, record it in E26 as an owner question rather than a settled default.

**I2 [owner decision on the spec, plus M9 work]: `cost::tree_costs` refuses every `thresh` template, because the spec's self-check is false for `thresh`.**
- **Where:** `cost.rs:102-108` and `self_check` at `cost.rs:246`.
- **What fails.** The check against `max_weight_to_satisfy()` (spec §7 L5295: "a mismatch is a bug, never printed as a figure") does not hold for `thresh` in the pinned miniscript. My probe (planner largest vs 164 + `max_weight_to_satisfy`):

  | Template | Largest | 164 + max | Error |
  |---|---|---|---|
  | `wsh(thresh(2,pk,s:pk,s:pk))` | 424 (hand count: 424) | 495 (overestimates by one signature) | `CostSelfCheck` |
  | `wsh(thresh(2,pk,s:pk,sln:older(144)))` | 399 (hand: sig + sig + dissat `[01]` 2 WU + script 86 + count 1 = 235 → 399) | 397 (**under**estimates) | `CostSelfCheck` |
  | `wsh(thresh(3,pk,s:pk,sln:older,sln:after))` | — | — | `CostSelfCheck` |
  | `wsh(thresh(2,pk,s:pk,a:pkh))` | — | — | `CostSelfCheck` |
  | `wsh(or_d(multi,and_v(v:thresh(1,pkh,a:pkh),older)))` | — | — | `CostSelfCheck` |
  | `tr(NUMS,{thresh(2,pk,s:pk,s:pk),…})` | — | — | `CostSelfCheck` |

- **Failure scenario.**
  - `thresh` is a spec-admitted shape: §6 L4436 requires "a `thresh` with locks" vectors, and the decaying-multisig `thresh(k, …, sln:older(n))` is common.
  - Once M13 wires the cost, `create` or `member` on such a card either errors ("a bug") or prints no spending cost and no minimum deposit, which §6 requires.
- **A second, M9-side defect.** A collapsed `thresh` path (E26) carries the union of its subsets' keys as planner assets. The planner then returns the *cheapest* subset, not that path's largest. So the minimum deposit ("ten times the member's largest input weight") can be understated even where the check happens to pass.
- **Coverage.** No test costs a `thresh`.
- **Recommended default.**
  1. Cost `thresh` per satisfying subset (no collapse for costing), and take the per-path maximum.
  2. Replace the equality self-check with an independent witness-size computation, or keep the equality only for `thresh`-free members.
  3. Add an erratum: `max_weight_to_satisfy` is not exact for `thresh`.
  4. Add a `thresh` cost test and vector.

### Minor

**m1: the consented hand-out print is narrower than the spec.**
- **Where:** `guard.rs:711-716`.
- **Spec:** §6 L4480-4482 says a consented row prints "each path that opens within the short-delay threshold **or earlier than slot 0's**".
- **Code:** it prints only the paths the open test finds (earlier by *more than* the threshold).
- **Scenario:** a consented own-wallet row whose path opens 1,000 blocks before slot 0's prints nothing.
- **Fix:** for a consented row, list every path with `m < t + thr` or `m < s`, with its keys.

**m2: an extreme tip or lead panics in debug and wraps in release.**
- **Where:** `eval.rs:664-665` (M3 code, reached by every M9 `Ctx` guard through `first_receivable_epoch`: `writer_policy`, `row_epochs`, `first_epochs`, `lockup_verdict`, `far_lock_verdict`).
- **Code:** `tip.height + lead.blocks` and `tip.time + lead.seconds` are unchecked `i64` additions.
- **Scenario:**
  - A regtest `--height 9223372036854775807` (no anchor, so the tip check passes) panics under `debug_assertions`.
  - In a release build it wraps, giving a wrong first receivable epoch and wrong guard verdicts.
  - My probe hit it; nothing else in M9 panicked.
- **Fix:** use `saturating_add` there, or give `Tip` a validated constructor (height 0 … 499,999,999, time 0 … u32::MAX) for M11 to use.

**m3: no byte-for-byte drift gate for the nine M9 vectors.**
- **Where:** `tests/m9_*.rs`. M3, M5, M6, M7 and M8 each have a `*_committed` test comparing `corpus::generate()` with the file.
- **Code:** M9's tests read the committed JSON and assert selected fields. The manifest is gated by `m3_frozen_list_corpus_gate`, but unasserted fields (`lines`, `create_verdict` bodies, fees, sweeps) can drift silently.
- **Current state:** I regenerated and diffed them; they are identical today.
- **Fix:** add `m9_corpus_committed`, mirroring `m5_row_corpus_committed`.

**m4: the "opens at a later epoch" (r10 M4) cases rest on the I1 artifact.**
- **Where:** `tests/m9_guard.rs:1265` and `:1511`; `m9_guard_vec_transposed_units` case 4; `corpus_m9`.
- **Code:** they use `EXACT_TIME` with `set-wait:5`, which is open at epoch 1 only because of the 540/660 conversion (the test's own comment says "the open verdict there comes from the rates alone").
- **Scenario:** if the owner adopts I1's default, this required vector case vanishes.
- **Fix:** also pin the genuine mechanism. `NARROW`'s `open` on an `after()` beside a relative lock already opens only from epoch 1, on an interval narrower than Δ. Build the transposed vector's fourth case the same way, with `open` or `to-wait` on the heir's `after()` and a relative lock on the path.

**m5: the clock-scan test is alias-blind and does not cover the whole build.**
- **Where:** `tests/m9_tip.rs:67-75` and `:113`.
- **Gaps in what it matches:**
  - it matches `Instant::now`, not `Instant`, so `use std::time::Instant as Clock; Clock::now()` passes;
  - `use std::time::*` plus `SystemTime` is caught, but a bare `std::time::` import is not;
  - `libc::time` / `clock_gettime` and `jiff` are not listed.
- **Gaps in what it scans:**
  - only `crates/*/src/**` is scanned, not `build.rs`, the root `Cargo.toml` or `Cargo.lock`;
  - the manifest check looks for `chrono` only.
- **Fix:**
  - flag `std::time::` other than `Duration`, bare `Instant`, `UNIX_EPOCH`, `libc::time` and `clock_gettime`;
  - scan `build.rs` and every `Cargo.toml`;
  - assert that `Cargo.lock` has no `chrono`, `time`, `jiff`, `humantime`, `coarsetime`, `quanta` or `instant` package.

### Nit

- **n1: the far-lock refusal can print the wrong date.**
  - **Where:** `guard.rs:1304` finds the path for its date by `keys` alone.
  - **Scenario:** two paths with the same key set (the owner's key on the hot path and on a locked recovery path) print the first path's date.
  - **Fix:** carry `leaves` in `FarPath`.
- **n2: the E26 wording on "114 days".**
  - E26 presents 114 against 102 as a spec error. §4 L2048 explicitly glosses 16,384 blocks as "about 114 days at 10 minutes", and 9,830,400 s is also 114 days.
  - Suggest wording E26 as "§4's 10-minute gloss against §6's 9-minute rule; for a 16,384-block Δ print ≈ 102".
- **n3: a writer limit the spec does not have.**
  - **Where:** `paths.rs:41`. `MAX_PATHS = 4096` makes the writer's row check refuse (`TooManyPaths`) a valid but very wide `thresh`.
  - **Fix:** record it in E26 as a work bound.
- **n4: undocumented rounding.**
  - **Where:** `guard.rs:1973-1978`. `time_on` floors a time-lock last hand-out tip onto the height axis.
  - **Fix:** document the rounding direction in E26.
- **n5: the TRACE note overstates independence.**
  - **Where:** `tests/m9_guard.rs:1398`. A few vector checks compare the committed text with the crate's own output (e.g. `case["create_verdict"]["lines"][1] == v.lines[1]`).
  - The note says every expected value is hand-derived. These are code-against-code; the numbers beside them are hand-derived. Soften the note.
- **n6: clamp-induced duplicate rows are missed.**
  - **Where:** `guard.rs:1920-1933` (`Symbolic`).
  - **Scenario:** on a height set with at most about 9,500 epochs, `shift:-10000` and `shift:-20000` on the same `after()` both clamp to `after(1)` at every epoch. §5a L2601 would refuse them as duplicates; this rule does not.
  - Rare, since both rows already need `--accept-clamped`.
  - **Fix:** compare clamped values at every epoch where either clamps, or note the gap in E26.

## Defaults E26 and E27, judged against the spec text

- **Agreed:**
  - path correspondence by template leaves, with the superset fallback, which errs toward "open";
  - the `thresh` collapse for guardrails (not for cost; see I2);
  - a lockless path opening at the deposit;
  - skipping unchanged paths (necessary: without it every unchanged `older()` on the time axis trips the 9/11-minute rates);
  - the end of the hand-out range, which matches L4566-4589;
  - infimum and supremum reporting;
  - "deposit before \<inf date\>", which is safe because the infimum is exclusive or a tie;
  - the reorder gaps;
  - removal reorder, which matches L4434;
  - the lock-up window's axis and safe gap;
  - the per-lock far delay (the general rule at L4640; the literal "gap D − t*" wording is ambiguous, and the code takes the general reading);
  - deadline equality passing;
  - e_hi's caps, which match L5961-5968 exactly;
  - scan-time rounding;
  - duration units;
  - set end at D_k(E_s);
  - the consent-bit warning's GENESIS reference;
  - the member row check's order;
  - the E27 anchors (verified above) and readings.
- **The GENESIS reference is safe.** The warning is meant to test a superset of every range `create` tests. Against a real tip (h_c, t_c), the GENESIS reference moves slot 0's converted heights later, relative to the member's, by 120·h_c. That only makes "open" more likely. So a bit either release wrote never warns, as §3 L1472-1475 requires.
- **Owner decisions:**
  - **Unmarked hand-out reorder that inverts only for later deposits** warns rather than refuses (L4600-4604 can be read either way). I agree with the default: the deposit being handed out is at the tip, and the print tells the owner the date.
  - **"The rates alone can make a path open" and the narrowed monotone property** should be a decision, not a default (I1).
  - **The epoch cap of 100,000** is fine: it is unreachable without `--small-delta`.

## Summary for the fold

The work splits into three kinds:
1. **Owner rulings** on I1 (rates for absolute heights) and I2 (the cost self-check and `thresh` costing), each with the recommended default above, recorded in errata.
2. **M9 code and test changes:**
   - per-subset `thresh` costing and a `thresh` cost vector (I2);
   - the consented-print scope (m1);
   - saturating arithmetic in `first_receivable_epoch` (m2);
   - an M9 corpus drift test (m3);
   - a non-artifact r10 M4 vector case (m4);
   - a wider clock scan (m5).
3. **Nits:** fold as convenient.
