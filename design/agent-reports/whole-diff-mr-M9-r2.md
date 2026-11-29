# Whole-diff review r2: mr M9 fold (guardrails, spec §6)

- **Reviewer:** independent adversarial confirmation review of the M9 fold (plan §6 gate 4).
- **Diff:** worktree `/home/claude/wt/mr-m9`, branch `m9-guards`, `2b232a9..abf1476` (`23c7fe8` RED, `1a6b7ee` GREEN, `abf1476` docs). 21 files, +1832 / −208.
- **Inputs:** r1 (`whole-diff-mr-M9.md`), errata E26-E28, FOLLOWUPS, and spec `a3897e5` §6 L4399-4827 and §7 L5287-5300.

## Verdict

**NOT GREEN: 0 Critical, 1 Important, 1 Minor, 1 Nit.**

The fold closes r1's I1 symptom, I2, and every Minor and Nit. But the rate rule it adopted is unsafe in the dangerous direction:
- It now reports false "not open" and false "not reordered" for rows that the spec's rule flags, and that really do open earlier when blocks come at 9 minutes (I1-r2).
- Part of the cause is **my own r1 recommendation**, "an absolute height converts at 600 s on both sides". The fold implemented that correctly, and extended it with the shared-lock exact comparison. Both halves share one flaw: exactness is only valid when a lock is compared *with itself*, but the rule applies it whenever a lock appears on one side.

## Gates (each run once, output captured)

| Gate | Result |
|---|---|
| `cargo test --locked --workspace --all-targets --all-features` | EXIT 0: 400 passed, 0 failed. 2 tests ignored, both from earlier phases (M11 flag coverage; the on-demand BCH sweep). |
| clippy `-D warnings` | EXIT 0 |
| `cargo fmt --all --check` | EXIT 0 |
| `RUSTDOCFLAGS='-D warnings' cargo doc --locked --no-deps` | EXIT 0 |
| `ci/repro/vendor-freshness.sh` | EXIT 0 |
| All 75 M9 TRACE rows by exact name | 75 of 75 ran and passed. There are 82 `m9_` tests: the rows plus 7 fold tests. |
| Vector regeneration | `mr vectors --out <tmp>` and `diff -r`: identical, 265 files. No pre-M9 vector is touched anywhere in `cddb756..m9-guards`. |

`target/`, the logs, the probe copy and the regenerated vectors have been deleted. The worktree is clean.

## Finding

### Important

**I1-r2 [owner decision on the spec]: the new rate rule hides real early openings and real reorders.**

**Where:**
- `paths.rs` `lock_opening`: an absolute height or time converts at `Rate::Nominal` whatever the side.
- `paths.rs` `opening_against`: a shared lock converts at nominal.
- These are used by `guard.rs` `open_test`, `reorder_at`, `far_delays` and `early_lines`.

**What the rule assumes.** The fold's reasoning is: "a height is one chain event for both sides", and "a lock both paths share compares exactly". That is true only when the lock is compared **with itself**, meaning it binds both the member's opening and slot 0's opening.

**What actually happens.** Each side's opening is the max over *its own* locks. When the member's binding lock is a shared lock (or an absolute height), and slot 0's binding lock is a *different* event, the two are two different events. The spec's 9/11-minute bias exists exactly for that case: which comes first depends on the unknown block rate. Taking the member's lock at 600 s instead of 540 s errs toward "not open", the dangerous direction.

**Probes** (scratch copy, the code as committed):
- **A. A shared block wait against a changed time deadline.**
  - Template: `wsh(or_d(pk(@0),and_v(v:pk(@1),and_v(v:after(1800000000),older(20000)))))`, time Δ 9,830,400, row `keep shift:-1`, tip time 1,787,000,000.
  - The member's heir path opens at max(1,790,169,600, t + 20,000 blocks). Slot 0's opens at max(1.8e9, t + 20,000 blocks).
  - Under the spec's rule (member at 540 s): the member opens at t + 10.8M and slot 0 at t + 13.0M. That is 2.2M s = 25 days earlier, more than the 1,330,560 s threshold, so **open**. The pre-fold code agreed.
  - The fold takes the shared `older(20000)` at 600 s: t + 12.0M, 1.0M apart. Result: **not open**, and hand-out **passes** without `--open-slot`.
  - With blocks at 9 minutes, the heir key really can spend 25 days before slot 0's.
- **B. An absolute height against a time wait** (my r1 recommendation).
  - Template: `wsh(or_d(pk(@0),and_v(v:pk(@1),and_v(v:after(1260000),older(4219694)))))`: a height deadline 20,000 blocks out and a time `older` of 25,390 units = 12,999,680 s.
  - Row `keep set-wait:1`, tip (1,240,000, T0).
  - The member's path binds on the height, slot 0's on the time wait. Spec rule: the height at 540 s gives t + 10.8M against 13.0M, so **open**.
  - The fold: t + 12.0M, so **not open**; hand-out passes.
- **C. The reorder test.**
  - Template: `wsh(or_d(pk(@0),or_i(and_v(v:pkh(@1),older(10000)),and_v(v:pkh(@2),after(1800000000)))))`, time Δ 9,830,400, row `keep keep to-wait:11000`, tip time 1,795,000,000.
  - At slot 0, P (@2, after 1.8e9) opens before Q (@1, `older(10000)` at 600 s, t + 6.0M).
  - At the member, P waits 11,000 · 512 = 5,632,000 s. Q is shared and unchanged:
    - at the spec's 9 minutes, Q = t + 5.4M, before P: **an inversion at the tip**, which the pre-fold code also found;
    - the fold takes Q at 600 s, t + 6.0M: `reorder_at` returns **0 inversions**.
- **The r1 probe itself is fixed.** `EXACT_TIME` with `keep set-wait:20`, `keep scale:+2` or `keep set-wait:5` is not open at epochs 0, 1 or 3, and hand-out passes. Probe D, a row that shortens a shared `older()` under a binding time deadline, is correctly not open.

**Scope.** Only comparisons on the time axis: a path that mixes a block-based lock with a time lock, or a pair of paths of different kinds, where the member's (or Q's) binding lock and slot 0's (or P's) binding lock are different events. These are ordinary rows: a `shift:-1` of a time deadline, a `set-wait`, a `to-wait`.

**What does hold.**
- **The monotone property is now true in full, not just tested.** An added lock or a removal leaves every slot-0 lock shared, so both sides take the shared locks at 600 s and the member's max can only rise. `m9_props` over the full pool is sound. This is the one case where exactness applies: the slot's binding lock is also present at the member.
- **The false "not open" direction was introduced by the fold.** Probes A-C were caught before it.

**Recommended default (for the owner).** Decide each comparison at **one common block rate ρ for every block conversion on both sides**, and report open (or reordered) if it holds for **some** ρ in [540, 660].
- This is the "one chain" model:
  - a lock compared with itself cancels at every ρ, so the r1 artifact cannot recur and the monotone property holds;
  - different events keep the spec's bias, because probes A, B and C each hold at ρ = 540.
- **For an exact decision.** At a fixed deposit, each opening is a max of affine functions of ρ. It is enough to evaluate ρ = 540, ρ = 660 and each ρ where two affine pieces of one opening cross. These are rationals, so use exact fractions or scaled integers.
- **An integer shortcut.** Evaluating at ρ ∈ {540, 600, 660} closes all three probes. Confirm it is exact, or take the breakpoints.
- **Keep the spec's own choices unless the owner changes them.** The reorder's slot-0 order stays decided at 600 s. The threshold stays at 11 minutes on the time axis.
- **Owner questions to put:**
  1. Replace per-side rates with "∃ common ρ"?
  2. Does the threshold scale with ρ (2016·ρ) or stay fixed at 660?
- **Until the owner rules**, the safer interim default is the spec's literal per-side rates, which err toward refusing. Reverting would bring back r1's false "open", which the owner could accept knowingly. The fold's rule is the only one of the three that fails silently.
- **Records to correct.**
  - E28 §1 says the rule "restores" L4522 and describes the bias as staying only on changed waits. That misses this class; add it as an owner question.
  - FOLLOWUPS `mr-spec-fold-m9-owner-rulings` item 1 should put the question as "per-side rates vs a common rate". It should say that r1's recommended default (the absolute height at 600 s) was itself unsafe, and give probes A-C as the evidence.

## Minor

**m1-r2: `thresh` costs now have no machine cross-check.**
- **Where:** `cost.rs`, the `has_thresh` guard around `self_check`.
- **What changed.** With a `thresh`, no check runs. Before the fold, the spec's "never printed as a figure" backstop covered every member.
- **The risk.** The per-subset planner values are pinned by tests only for the four hand-counted templates. A planner regression on another `thresh` shape would print silently.
- **Fix:** for `thresh` members, add a loose sanity bound, e.g. the largest path ≤ 164 + `max_weight_to_satisfy()` + 73. Or record in E28 that the figure is unchecked for `thresh`, as owner information.

## Nit

**n1-r2: the planner can pick a cheaper satisfaction.**
- `subset_paths` gives each subset's keys as planner assets. If a subset's key also appears in another branch of the member, the planner may satisfy that cheaper branch instead of the subset, and the subset under-reports.
- This is not reachable in the four vectors, but it is worth a line in E28.

## Checks confirmed

**I2, `thresh` costing: sound, apart from m1-r2 and n1-r2.**
- My hand counts (BIP-141 witness, miniscript satisfaction):
  - `thresh(2,pk,s:pk,s:pk)`: script 35 + 2·37 + 2 = 111; witness 1 + 73 + 73 + 1 + 112 = 260; **424**.
  - `thresh(2,pk,s:pk,sln:older(144))`: `sln:older(144)` = SWAP IF 0 ELSE ⟨90 00⟩ CSV 0NOTEQUAL ENDIF, 10 bytes; script 85.
    - The key pair: 1 + 146 + 2 (the dissatisfied `l:` pushes `01`) + 86 = 235, so **399**.
    - A key and the lock: 1 + 73 + 1 + 1 (the satisfied `l:` takes the ELSE branch, an empty push) + 86 = 162, so **326**.
  - The decaying `thresh(3,…,sln:older(52560))`: 52,560 = 0xCD50 needs 3 bytes plus the push; script 123.
    - Three keys: 1 + 219 + 2 + 124 = 346, so **510**.
    - Two keys and the lock: 1 + 146 + 1 + 1 + 124 = 273, so **437**.
- The per-path maximum groups subsets by the same lock nodes and `leaves ⊆ path.leaves`. That is correct, and the `a:multi` case shows the collapsed path now reports 437, not the cheapest 365.

**m1, the consented print.**
- `early_lines` prints every changed path that is within the threshold or earlier than slot 0's by any amount.
- The `exact_decision` vector's `handout_consented` changed only for this, from pass to warn with the new line.
- The rates inside `early_lines` inherit I1-r2.

**m2, `first_receivable_epoch` (M3 API).**
- `first_receivable_epoch(tip, lead) -> Option<u64>` keeps its signature and its behavior, except that an overflowing tip plus lead now gives `None` instead of panicking or wrapping.
- The new `try_first_receivable_epoch` returns `TipLeadOverflow`, and every `Ctx` guard uses it.
- The `e_k` division moved to `i128`.
- No earlier test changed, and M3's tests all pass.

**m3, the drift gate.** `m9_corpus_committed` byte-compares every M9 vector (10 files).

**m4, the later-epoch case.**
- `TRANSPOSED_WAIT` with `to-wait:1 keep` is decided on the height axis, with no rate involved.
- I re-derived it: open iff D(e) > t + 32,016. At epoch 0 that needs t < 1,227,984, below the tip, so it is not open there. At epoch 1, D = 1,312,560 gives t < 1,280,544, which matches the vector's `(1242000, 1280544)`. It is a genuine later-epoch opening.

**m5, the clock scan.**
- It is token-based over code with comments and strings blanked.
- It flags `Instant` and `SystemTime` anywhere (so `use … as X` is caught at the import), `std::time::` / `core::time::` naming anything but `Duration`, `libc::time`, `clock_gettime`, and the `time` crate by path.
- It scans every `crates/*/src`, every `build.rs`, every manifest and `Cargo.lock` for 12 clock and date crates, including a `package =` rename.
- 12 planted reads are caught; 5 clean cases (comments, strings, raw strings, `Duration`) pass.

**n1 through n6.**
- n1: `FarPath.leaves` is used for the date lookup.
- n2: E26's 114/102 wording is fixed.
- n3: the `TooManyPaths` text and E26 now call it a work bound.
- n4: the floor rounding is documented.
- n5: the TRACE note is softened.
- n6: the clamped duplicate rule checks 0, 1 and each clamp's b − 1, b, b + 1.
  - Values only rise with e, so a clamp can only end, never begin.
  - Every affine piece contains two consecutive checkpoints, or is a single epoch that is checked, so the test is exact.
  - The test uses `shift:-10000` and `shift:-20000` over 9,488 epochs.

**Vectors.**
- `m9_cost_vec_thresh` is new (424; 399/326; 510/437).
- `ownwallet_exact_decision` changed only in its consented print (m1).
- `transposed_units` case 4 changed only for the genuine later-epoch case (m4).
- The manifest only grows.
- No pre-M9 vector changed.

**E28 and FOLLOWUPS.**
- E28 §2 (`thresh`) and §3 (overflow) are accurate and complete for the owner.
- E28 §1 and FOLLOWUPS item 1 are accurate about what the code does, but they overstate its safety (see I1-r2). E27 and `mr-tip-anchor-refresh` correctly record the verified anchors.
