# REVIEW-mr1-r125 — journeys round 4, r124 re-check and sweep

Scope: `git diff 33447d28..1099244d -- design/SPEC_refugium_mr1.md` (commit 1099244d), re-checked against r124 I-1, M-1, M-2 and N-1, with r121-r124 as background. It ends with a final sweep of the whole round-4 fold, `git diff 413a4d93..1099244d`. r121's Minors M1-M9 and Nits N1-N7 are deferred by design and are not re-reported. This fix makes none of them worse.

Context read:
- Status entry and Build impact (L3536-3577).
- §5: `D_k(e)` and the anchor (L5677-5690), the first receivable epoch and `upgrade`'s epoch 0 (L5760-5788).
- §5a: the op table, evaluation steps 2-3 and the clamp (L5818-5890).
- §5c: the kit roles, the refusal order (L7119-7140), the extra plates paragraph (`upgrade`'s roles work as here, L7011), and the heir/co-signer parent rule (L8787-8800).
- §6: the deadline guardrail (L9550-9580).
- §7 `--network` (L10210-10230).
- §7 `upgrade`: "roles and kits … hot seat and hot wallet … work exactly as in `create`" (L11596-11615), the binding check and the md1 given back (L11765-11912).
- §7 `member`'s heir's shape (L12221-12256).
- §7a (L13737-13745).

Line numbers are those of the spec at 1099244d.

## Verdicts on r124

| Item | Verdict | Reason |
|---|---|---|
| r124 I-1 (universal "D(e − 1), closer than the lead" claim; Build (5) vector inherits it) | **resolved, with a new Minor** | §5's parenthetical (L5774-5776) now says only "at the first receivable epoch every row still meets it as in `create`". That is true for any row and any template, and it matches §6 (L9561-9564), which tests each member's actual locks. The false claim is gone. Build (5)'s second test (L3572-3574) now needs one lock kind and the template's only `after()`. That `after()` is therefore the anchor A (L5679-5682), so the shifted lock at e is `A + (e − 1)·Δ = D(e − 1)`. With e ≥ 1 that is below tip + lead, since e − 1 is not receivable, so §6 refuses it. The r41-template and two-kind counter-examples no longer fit the vector. One gap remains: the second test no longer says that epoch 0 is not receivable. See new M-1. |
| r124 M-1 ("the parent being the owner's alone" false for co-signers) | **resolved** | L12239-12242 now reads "no heir role may list the parent (`create` and `upgrade` refuse one, §5c), so the run is the owner's or a co-signer's". `create`'s refusal is at L7137 and L8787-8797, with no override. `upgrade` inherits it: its "roles and kits … hot seat and hot wallet … work exactly as in `create`" (L11598-11615), and §5c says the same (L7011). The co-signer case (L8797-8800) is now named. r124's residual case is a person outside any role who holds the creator's kit after the owner. It is not covered and was optional. It stays rare, because the executor is a helper with no seed (L6929-6930). |
| r124 M-2 (both the words and the parent given) | **resolved** | "A run whose hot seat is filled from a given parent seed, its own words given or not, counts the hot child" (L12238-12240). The parent rule now plainly overrides the double test when both are given, which is r124's suggested default. Build (2)'s "(a parent given counts it)" (L3564) agrees. |
| r124 N-1 (the unshifted row must change another unit) | **resolved** | "a row of slot 1 that leaves its deadline unshifted (and changes another unit)" (L3570-3571). That row is no longer slot 0's script, so (P) at L6040-6043 does not refuse it. A small residue remains: see new N-1. |

Counts (new): 0 / 0 / 1 / 2

## Critical

None.

## Important

None.

I checked these claims and found them sound:

- **`upgrade` refuses an heir role listing the hot child's parent.** Yes. §7 `upgrade` runs roles, kits and the hot seat "exactly as in `create`" (L11598-11615), and `create`'s refusal order includes "an heir listing the hot child's parent" (L7137), with no override (L8787-8789).
- **`upgrade` cannot add a hot child so that an heir's existing listing slips through.** It cannot, because the role table is the run's own `--role` input and is checked as a whole.
- **The one-kind `shift:-1` vector, where e ≥ 1, is refused, including where the template's `after()` equals the anchor.**
  - The template's only `after()` of the sole kind *is* A (the header's `anchor_height` or `anchor_time` is used only when the template has none, L5680-5682).
  - The lock at e is `A + (e − 1)·Δ` (step 2, L5867-5869). It is unclamped, since it is at least A, which is at least 1.
  - It is in range, since it is below D(e).
  - It is below tip + lead, because e − 1 exists (validity is non-decreasing) and is not receivable. With one kind, "not receivable" means D(e − 1) < tip + lead (L5760-5763).
  - It is not set by `open`, so §6's exclusion (L9564-9567) does not apply.
  - §6 refuses a lock "closer than `--min-lead`" (L9563). This agrees with "at least `--min-lead` after" at equality.
- **The first test (unshifted deadline) passes the guardrail at e.** An unshifted template `after(H)` of the sole kind is at least A, so its lock is at least D(e), which is at least tip + lead.
- **§5's paragraph and the status entry are consistent.**
  - The status entry's J5 sentence (L3551-3555) says a non-receivable epoch 0 is not tested by the guardrail on rows of slot 1 and up, and that (0, 0) is never refused by it. §5 says the same at L5771-5778.
  - The "Where epoch 0 is also the first receivable epoch" sentence (L5778-5783) covers J5's own refusal.
- **R4-21 versus `upgrade`'s mainnet sweep lines (L9638).** There is no conflict. `create` and `upgrade` refuse to mint a mainnet card while Pr is unregistered (L8780-8781), so a mainnet `mr address` sweep line cannot be printed while `address` refuses mainnet.
- **The J7 replacement versus "the md1 given back" (L11817-11830) and the (0, 0) policy-id proof.** The md1-given-back test compares the given md1 with the md1 being upgraded, not with the minted card. The md1-declared `00000000` case is r121 M2, which is deferred.

## Minor

### M-1. Build (5)'s second test no longer requires a non-receivable epoch 0, and with epoch 0 receivable the `shift:-1` row can pass

- **Where:** L3572-3574: "on a card with one lock kind whose only `after()` is shifted `shift:-1`, that row is still refused at the first receivable epoch".
- **Why it is wrong:** The clause opens its own "on a card …", so it does not inherit the first test's "on a card whose epoch 0 is not receivable" (L3569-3570).
  - When epoch 0 is receivable, e = 0. The shifted lock is `A − Δ`, by step 2 (L5868), clamped to the minimum only if it falls below it.
  - `A − Δ` clears the lead whenever D(0) − tip − lead ≥ Δ.
  - Example: a height card with A = 1,300,000, Δ = 26,280, tip 1,258,000 and lead 4,320. D(0) = 1,300,000, so e = 0. The shifted lock is 1,273,720, which is at least 1,262,320, so §6 does not refuse it and `upgrade` issues the card without `--accept-deadline`.
  - A vector built so fails. This is the same class of hazard as r123 I-1 and r124 I-1: a builder may "fix" the code to match. It is graded Minor because §5's normative text is now correct, and the wording "still refused" suggests the first clause's card was meant.
- **Fix:** "… on such a card with one lock kind, whose only `after()` is shifted `shift:-1`, that row is still refused at the first receivable epoch (e ≥ 1, where its lock is D(e − 1))".

## Nit

### N-1. "changes another unit" is unconstrained

- **Where:** L3570-3571.
- **Why:** The first test asserts that the row "upgrades without `--accept-deadline`". Some changes to the other unit would themselves need a flag at e: for example `shift:-1` on a second `after()`, or a negative-j to-deadline or add-deadline. Others meet §6's open, reorder, far-lock or lock-up window test, which runs at e.
- **Fix:** Restore r124's example: "(and changes another unit, e.g. `scale:-1` on an `older()`)".

### N-2. §5's "unless `--accept-deadline`" for J5 omits the clamped case; "meets it" has a loose antecedent

- **Where:**
  - L5780-5782: "a `keep shift:-1` row whose epoch-0 deadline has passed is refused as `create` refuses it, unless `--accept-deadline`".
  - L5775-5776: "at the first receivable epoch every row still meets it as in `create`".
- **Why:**
  - At e = 0 a `shift:-1` lock with A < Δ + minimum clamps to its kind's minimum. That makes the member open (L5871-5872). §6's open test then refuses it too, and `--accept-deadline` alone does not issue it. This is rare for heights. For time, Δ would have to bring A − Δ below 500,000,000.
  - In the second quote, "it" follows "testing it there", where "it" is a row's epoch-0 deadline. The second "it" is meant to be §6's deadline guardrail.
- **Fix:**
  - Write "unless `--accept-deadline` (and `--open-slot` where the lock clamps)".
  - Write "every row still meets the guardrail as in `create`".
