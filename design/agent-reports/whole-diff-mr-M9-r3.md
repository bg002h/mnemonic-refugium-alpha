# M9 whole-diff review, r3 (confirmation of the r2 fold)

- **Scope:** `git diff abf1476..m9-guards` on `m9-guards` (worktree `/home/claude/wt/mr-m9`): `d74d4dc` RED, `79cd90e` GREEN, `2c538a5` docs.
- **Reviewer:** independent adversarial whole-diff reviewer (r1 and r2 author).
- **Date:** 2026-09-28.

**Verdict: NOT GREEN.** The findings are 0 Critical, 1 Important, 2 Minor and 1 Nit.

The common-rate rule, the thing r2's I1-r2 asked for, is correct and exact. I found no mismatch in 55,886 independently brute-forced cases, including 3,383 conditions that hold only at an interior ρ. Per-leaf costing and the 331 / 382 / 447 hand counts are right. The one Important finding is the new `thresh` backstop. Its premise, that `max_weight_to_satisfy()` overestimates a `thresh` by at most one signature, is false. As a result it refuses legitimate templates: a flat `thresh` of multisigs, and any nested `thresh`.

## 1. The common-rate rule (I1-r2)

### Exactness argument

**Encoding.** Each opening is the maximum of affine pieces a·t + b·ρ + c. `lock_piece` builds them:

- a time lock, on the time axis: (0, 0, v);
- a height: (0, v − h0, t0);
- a block wait: (1, v, 0);
- a 512-s wait: (1, 0, 512v);
- the deposit: `DEPOSIT`.

On the height axis a remaining conversion is written at 600 s. No lock reaches it, so it is inert.

**Regions.** Each test is a union over pieces j of the other side:

- "short": ∀i mᵢ < t+thr ∧ t+thr ≤ s_j;
- "earlier": ∀i mᵢ+thr < s_j;
- reorder: one region per (Q0 piece, Pm piece);

The union is taken over the pieces j, with the ρ bounds added: [540, 660] and the t bounds. Each region is then a convex polygon in (t, ρ).

**`span`.** It enumerates the pairwise intersections of the boundary lines, keeps those that satisfy every closed constraint, and reads the t-extent from them.

**Strict conditions.** The region is declared nonempty exactly when:

- the closure is nonempty, and
- no strict constraint's line contains the whole closure.

This is right for a convex polygon, whose relative interior misses a strict constraint's line only when that line contains all of it.

- A point or a segment lying on a strict line is empty.
- A segment crossing the line keeps its open part.
- Reporting the closure's extent as the infimum and supremum is the intended convention: the infimum is rounded down and the supremum up, which is E26's convention wherever the bounds are integers.

**Arithmetic.** It is all integer. Products are compared in 256 bits (`cmp_products`), and nothing is sampled. On overflow the result is `Error::GuardArithmetic`: the checked operations return it rather than wrapping (read, not separately probed).

### Independent brute force (my own Python, exact `Fraction`s)

**Harness.** In a scratch copy I wrote the crate's `span` and `max_gap` results as JSON lines. The oracle is independent: for every sampled deposit t it intersects the feasible ρ interval exactly, with strictness respected. It checks five things:

- a false `None` (a feasible point exists, but the crate says empty);
- a `Some` whose midpoint is infeasible while the extent has no feasible deposit;
- ends outside the closure;
- an extent too wide;
- a feasible deposit outside the reported span.

For `max_gap` it checks the ends, every crossing rate, and a ρ grid in steps of 1/8.

**Results.**

| Set | Cases | Nonempty spans | Interior-ρ-only | Mismatches |
|---|---|---|---|---|
| `open_regions`-shaped: random time, height, block and 512-s pieces, several per side; thr ∈ {0, 512, 1000, 2016, 5000}; widths 0 / 1 / 7 / 500 / 5000 | 35,886 | 5,918 | 1 | **0** |
| Targeted interior-ρ: 1–4 random constraints each crossing at ρ ∈ [530, 670] at the mid deposit; strict and non-strict mixed; jitter −3..+3 s (so exact ties at the threshold occur in both strictnesses); k ∈ {0, 512, 2016} | 20,000 | 12,685 | 3,382 | **0** |

**Coverage.** Together the two sets cover the r3 brief's probes:

- several pieces crossing inside the interval;
- a condition true only at an interior ρ;
- ties exactly at the threshold;
- a mix of 512-second and block waits.

There is no false "not open" and no false "not reordered": no false `None` and no feasible point outside the span. There is also no `max_gap` underestimate, so no false "not too far".

### Probes A–C and the r1 probe

These are now pinned in `tests/m9_guard.rs`, and I re-derived their headline numbers:

- **A** (shared `older(20000)`, a time deadline with `shift:-1`): at ρ = 540 the heir opens 2,200,000 s early. The crate says open and refuses.
- **B** (a height deadline 20,000 out against `set-wait:1`): 2,199,680 s early at ρ = 540. The crate says open.
- **C** (shared `older(10000)`, `to-wait:11000`): the crate reports the inversion at the tip. The deposit span (1,795,000,000, 1,797,408,000) matches a hand solve of the two regions.
- **r1** (`EXACT_TIME`, `keep set-wait:20` / `scale:+2`): the shared lock cancels at every ρ, and the crate says not open.
- **Set-wait boundary** (a): 2100 and 2463 are open; at 2464 the tie is exact, and the crate says not open ("a tie is not before"), which is correct.

### Per-side rates kept where §6 wants them

`paths::lock_opening` is back to per-side `Rate`. Its only users are `lockup_window` / `lockup_verdict` (the earliest path at 660 s, the others at 540) and the printed dates (540 s). The open, reorder and far-lock tests no longer call it: they use `lock_piece`. The reorder fixes slot 0's order at 600 s (§6 L4419). The far-lock shift's j·Δ of a height stays at 660 s, and the threshold stays at 2016·660, both flagged to the owner.

## 2. `thresh` costing

### Per-leaf costing and hand counts

The checks:

- `tap_leaf_ids` walks the leaves depth first, left to right, and is checked against `tr.leaves()` (a count mismatch is an error).
- `PathAssets.leaf` restricts `provider_lookup_tap_leaf_script_sig` to the subset's own leaf.
- The 331 / 382 / 447 hand counts check out:
  - leaf A: 1 + 65 + 35 + 66 = 167, giving 331;
  - leaf B: its script is 83 bytes (84 with the length byte);
    - the key pair: 1 + 65 + 65 + 2 + 84 + 66 = 283, giving 447;
    - a key and the lock: 1 + 65 + 1 + 1 + 84 + 66 = 218, giving 382.

I also checked leaf order on an unbalanced 3-leaf tree, `tr(NUMS,{and_v(v:pk(@3),older(144)),{pk(@4),thresh(3,pk(@0),s:pk(@1),s:pk(@2),s:pk(@5))}})`. The crate gives 335, 363 and 604, and my hand counts agree:

- depth 1: 1 + 65 + 39 + 66 = 171, giving 335;
- depth 2, `pk`: 1 + 65 + 35 + 98 = 199, giving 363;
- depth 2, `thresh`: script 144 (145 with the length byte), 1 + 195 + 1 + 145 + 98 = 440, giving 604.

The ordering is correct.

### The ±73 WU backstop: see I1-r3

## Findings

### Important

**I1-r3. The `thresh` backstop refuses legitimate templates.** `crates/mr-codec/src/cost.rs:353-369` (`THRESH_TOLERANCE_WU`, `thresh_backstop`), called at `cost.rs:164-165`; stated in E28 §2 (`design/SPEC_ERRATA_mr_v0_1.md`, "With a `thresh`, a loose backstop").

- **The premise is false.** The backstop assumes that 164 + `max_weight_to_satisfy()` lies within one signature (73 WU) of the true largest path. At the pinned rev, miniscript's overestimate for `thresh` grows with the shape: about one signature per multi-signature sub or nesting level.
- **Probes.** Each run through `tree_costs` in a scratch copy:

  | Template | Largest (crate = hand) | 164 + mw | Diff | Result |
  |---|---|---|---|---|
  | `wsh(thresh(2,multi(2,@0,@1),a:multi(2,@2,@3),a:multi(2,@4,@5)))` | 684 | 827 | 143 | **refused** |
  | `wsh(thresh(2,pk(@0),s:pk(@1),a:thresh(2,pk(@2),s:pk(@3),s:pk(@4))))` | 575 | 718 | 143 | **refused** |
  | `tr(NUMS,{thresh(2,pk(@0),s:pk(@1),a:thresh(2,pk(@2),s:pk(@3),s:pk(@4))),pk(@5)})` | 612 | 744 | 132 | **refused** |
  | three-level nested `thresh` (7 keys) | 728 | 943 | 215 | **refused** |
  | flat `thresh` k-of-5 of `pk`s, decaying variants, `or_d` of two `thresh` | — | — | 0–71 | pass |

- **Hand checks for the first two rows.**
  - Row 1: the script is 221 bytes (222 with the length byte). Two satisfied 2-of-2s cost 2·147, and one dissatisfied multi costs 3, so the witness is 1 + 294 + 3 + 222 = 520 and the largest is 684.
  - Row 2: the script is 188 bytes (189 with the length byte). @0 plus the inner pair gives 1 + 73 + 1 + 147 + 189 = 411, so the largest is 575.
  - 718 would need a fourth signature, which no satisfaction has.
- **Failure scenario.** A 2-of-3 of 2-of-2 groups, a common corporate shape, is refused with `Error::CostSelfCheck { largest: 684, max_weight: 663 }`. E28 says of such a refusal "never printed", so the member cannot be costed. Once `create` calls `tree_costs` (spec §7 "Spending cost"), it cannot make that template at all, and the error blames an internal self-check.
- **Why the tests miss it.** `m9_cost_thresh_backstop` only runs four flat `thresh` shapes whose subs are single keys or a single multi.
- **The error is one-sided in practice.** Every case I found where the crate's figure exceeds 164 + mw is small: +2 (399 against 397) and +1 (716 against 715). The large gaps are all mw overestimating.
- **Fix (recommended default; the owner confirms it with E28 §2):**
  - Make the backstop one-sided. Refuse only when `largest > 164 + mw + 73`, since mw is an upper bound up to a few WU of push-size slack. This still catches a planner regression that over-costs.
  - Drop the lower side. The per-subset planner and hand counts are the lower pin.
  - An alternative: scale the lower tolerance by the member's signature count (73 × number of keys).
  - Add the four refused templates above as passing tests with their hand counts.
  - Correct E28 §2's claim that the backstop "catches a planner regression of more than a signature" in both directions.

### Minor

**m1-r3. A `thresh` with two relative locks refuses the whole member as "no satisfaction plan".** `cost.rs:120-125`.

- **The case.** `wsh(thresh(2,pk(@0),s:pk(@1),s:pk(@2),sln:older(144),sln:older(52560)))`, a two-step decaying multisig. The subset {@0, older(144)} gets no plan from miniscript's planner (its non-malleability rules), so `tree_costs` returns `CostPlan("the @0 path has no satisfaction plan")`, and the {older(144), older(52560)} subset is never costed either.
- **Assessment.** This is probably the right outcome: a rust-miniscript wallet could not sign that subset either. But it is undocumented, and the message reads as an internal failure.
- **Fix (recommended default):** keep refusing. Make the message say the path has no non-malleable satisfaction, and list the case in E28 §2.

**m2-r3. The threshold does not scale with ρ, and the far-lock shift stays at 660.** E28 §1, "Kept from §6".

- **Status.** This is not a defect: it is correctly flagged as owner questions (2) and (3).
- **Observation for the owner.** Keeping the threshold at 2016·660 while ρ = 540 is the direction that errs toward "open", which matches §6's intent. Scaling it (2016·ρ) would make the test rate-consistent but slightly less conservative.
- **Recommended default:** keep it as implemented.
- **Fix:** none. The note is for the owner decision record.

### Nit

**n1-r3.** E28 §1 describes the reorder's slot-0 order at 600 s as "Kept from §6". That is accurate (L4418-4420), but a pointer to L4419 would help the owner, since the member side changed from "P at 11, Q at 9" to "some common ρ".

## 3. E28 §1, §2 and FOLLOWUPS `mr-spec-fold-m9-owner-rulings`

**E28 §1 is accurate.**

- It gives probes A–C with the correct numbers.
- It explains why the first fold's rule was unsafe and states the exact decision method.
- It is honest about where the per-side rates are kept (the window, the dates, the far-lock shift).
- It names the fallback and compares the two readings' failure modes.
- It ends with three numbered owner questions and suggested wording, which gives the owner a clear decision.

**E28 §2 is accurate except for the backstop paragraph (I1-r3).** The own-leaf restriction and its unreachability argument, the hand counts and the per-subset enumeration bound are all correct.

**FOLLOWUPS.** The entry now cites r1 and r2, names the new code locations and summarises both defaults and the fallback. It stays a `v0.1-blocker`, which is right. After the I1-r3 fold, update item 2's "within 73 WU … either way".

## 4. Gates (each run once, output captured)

- `cargo nextest run --locked` (workspace): 402 passed, 0 failed, 2 ignored (earlier phases, unchanged).
- `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`, `cargo doc --no-deps`, and the vendor-freshness check: all exit 0.
- TRACE: all 75 `| M9 |` rows were run by exact test name, and all passed (84 `m9_` tests exist).
- Vectors: this fold does not touch them, and regenerating them gives byte-identical output (265 files).
- Cleanup: the worktree's `target/` and all scratch copies, fuzz output and logs were deleted.

## Summary for the coordinator

- **Counts:** 0 Critical, 1 Important (I1-r3, the `thresh` backstop's lower side refuses multisig-in-`thresh` and nested `thresh`), 2 Minor, 1 Nit.
- **Common-rate rule:** exact, and confirmed against an independent brute force with 0 mismatches.
- **Per-leaf costing:** confirmed.
- **Verdict:** NOT GREEN until I1-r3 is folded. The recommended fold is a one-sided backstop plus tests for the four refused shapes.
