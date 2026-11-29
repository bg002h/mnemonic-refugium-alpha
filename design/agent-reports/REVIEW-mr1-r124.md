# REVIEW-mr1-r124 — journeys round 4, r123 re-check

Scope: `git diff f159f132..33447d28 -- design/SPEC_refugium_mr1.md` (commit 33447d28), re-checked against r123 I-1, M-1, M-2 and N-1 and r122's leftover M-1, with r121-r123 as background. r121's Minors M1-M9 and Nits N1-N7 are deferred by design and are not re-reported; this fix makes none of them worse.

Context read:
- §5: the epoch axis and `D_k(e)` (L5675-5690), validity (L5683-5735), the first receivable epoch and `upgrade`'s epoch 0 (L5758-5787).
- §5a: the op table, `shift` (L5820-5833), and "Why no halving of `after()`" (L6064-6068).
- §5c: the kit rule and the heir test (L6625-6660), the hot-parent refusals (L6905-6916, L7110-7140), and the parent note for a co-signer (L8785-8800).
- §1a: L3960-3970.
- §6: the deadline guardrail (L9541-9600).
- §7 `member`, the heir's shape (L12221-12256).
- §7a, the recipe destination (L13730-13745).
- The status entry (L3538-3575).

Line numbers are those of the spec at 33447d28.

## Verdicts on r123 (and r122 M-1)

| Item | Verdict | Reason |
|---|---|---|
| r123 I-1 (Build (5)'s vector expected an issue the body refuses; r3 rationale wrong for the guardrail) | **partly** | The vector (L3569-3572) now uses an unshifted row that upgrades clean, and it expects the `shift:-1` row to be refused at e. The r3 rationale (L5770-5775) now gives the general reason and says the `shift:-1` row still needs `--accept-deadline` at e. On a one-kind, one-`after()` card this matches §6 and the build. The new sentence, though, states as universal that the shifted lock is "D(e − 1)" and "closer than the lead". That is false on a template with a second `after()` of the kind, including the spec's own r41 vector template, and on a two-kind card. See new I-1. |
| r123 M-1 (the "same seeds" rationale is false for a parent-given run) | **resolved, with a new inaccuracy** | It took r123's option (a). A run whose hot seat is filled from a given parent counts the hot child (L12238-12241), and only the child's own words trigger the double test (L12234-12238). The stated reason, "the parent being the owner's alone (`create` refuses an heir role listing it, §5c)", holds for heirs: §5c refuses an heir listing the parent with no override (L7137, L8785-8797; `upgrade`'s roles work the same, L7011). It is not true of co-signers, whom §5c lets list the parent with only a print (L8798-8800). See new M-1. |
| r123 M-2 (status entry and Build (2) said "given the hot child") | **resolved** | The status entry (L3541-3546) and Build (2) (L3563-3566) say "the hot child's own words", Build (2) adds "(a parent given counts it)", and §7a (L13739-13740) agrees. Build (7) still has no explicit parent-given vector. It is covered by "(7) tests for each", so this is not re-reported. |
| r123 N-1 (the parenthetical asks the reader to set aside a hot child they did not give) | **resolved** | The line is now printed for the cannot-be-told case only on a run given the child's own words (L12234-12238, L12247-12249), so "the hot child set aside" always names something given. |
| r122 M-1 leftover ("only the counted test finds it" had no verdict) | **resolved** | "The test with it counted decides, except that when only the test with it set aside finds the shape the run cannot be told" (L12236-12238) now covers all four outcomes. Both tests find the shape: heir. Counted only: heir. Neither: no line. Set-aside only: cannot be told. This matches §5c, where the counted test is the binding one and the `hot` rerun is the override's. |

Counts (new): 0 / 1 / 2 / 1

## Critical

None.

## Important

### I-1. "a `keep shift:-1` row still needs `--accept-deadline` at the first receivable epoch e, where its lock D(e − 1) is closer than the lead" is false whenever the shifted `after()` is not the binding kind's anchor, and Build (5)'s vector inherits it

- **Where:**
  - §5, L5773-5775: "a `keep shift:-1` row still needs `--accept-deadline` at the first receivable epoch e, where its lock D(e − 1) is closer than the lead, as in `create`".
  - Build impact (5), L3569-3572: "… while a `keep shift:-1` row is still refused at the first receivable epoch".
- **Why it is wrong:** The first receivable epoch tests only the deadline functions `D_k(e) = A_k + e·Δ_k` (L5758-5761). Here A_k is the *smallest* `after()` of kind k, or the header anchor (L5677-5682). A shifted unit's lock at e is its own `H + (e − 1)·Δ_k` (L5682, L5827), which equals `D_k(e − 1)` only when H = A_k. Two configurations break the claim:
  1. **A second `after()` of the same kind.** Take the spec's own r41 template (L6820): `tr(UNSPENDABLE(liana),{pk(@0),{and_v(v:pk(@1),after(1300000)),and_v(v:pk(@2),after(1260000))}})`, with Δ = 65,536, lead 4,320 and tip 1,258,000.
     - D(0) = 1,260,000 is less than 1,262,320, so epoch 0 is not receivable and e = 1.
     - A row with `shift:-1` on the `after(1300000)` branch has the lock 1,300,000 at e = 1. That is about 38,000 blocks past tip + lead.
     - §6's guardrail (L9562-9564) does **not** refuse it, and `upgrade` issues the card without `--accept-deadline`.
     - Any template whose shifted `after()` sits at least the shortfall above the anchor behaves the same way.
  2. **A two-kind card** (height and time deltas both carried, L4280-4285, L5712).
     - The first receivable epoch is the smallest e at which *every* in-range kind clears the lead (L5758-5761). It can be set by the kind that is not shifted.
     - A `shift:-1` height lock at e is then `D_h(e − 1)`, which may lie far beyond tip + lead when the time kind alone failed at e − 1.

  The build is unaffected. `deadline_verdict` checks the member's actual locks (r123's cross-check). The danger is in the text:
  - The normative-sounding parenthetical misleads.
  - The test vector is under-specified. A vector built on the r41 template or on a two-kind card fails.
  - A builder who then "fixes" the code to make it pass would add a refusal §6 does not have, or would key the guardrail on `D_k(e − 1)` instead of the lock.

  This is the same class as r123 I-1, in a narrower case.
- **Fix:**
  - In §5, write: "a `shift:-1` lock at e is its `after()` one epoch earlier, `H + (e − 1)·Δ_k`, which on a card whose shifted `after()` is the anchor of the only kind is `D(e − 1)`, closer than the lead, so such a row still needs `--accept-deadline` at e, as in `create`; a shifted `after()` above the anchor, or of a kind that did not set e, may clear the lead and is then not refused".
  - In Build (5), pin the vector: "… while, on a one-kind card whose shifted `after()` is the anchor, a `keep shift:-1` row is still refused at the first receivable epoch; and on the r41 template (§5c), a `shift:-1` on the `after(1300000)` branch at a tip where e = 1 is not".

## Minor

### M-1. "the parent being the owner's alone" is false: a co-signer may list the hot child's parent

- **Where:** §7 `member`, L12238-12241: "A run whose hot seat is filled from a given parent seed counts the hot child, the parent being the owner's alone (`create` refuses an heir role listing it, §5c)".
- **What §5c says:**
  - `create` refuses an *heir* listing the parent (L7137, L8785-8797). `upgrade` works the same, since its roles and kits are §5c's (L7011).
  - For a **co-signer** it only prints: "co-signer <name> holds seed <L>, the hot child's parent, and so the hot path and the cheap hot wallet" (L8798-8800). §1a lists the refusal as "a parent that an heir lists or that no role lists" (L3967-3969).

  So the parent is in no heir's kit, but it is not "the owner's alone".
- **Effect:** The rule's outcome is still sound:
  - A co-signer is never an heir. A co-signer that holds the parent holds the hot path today, so counting the child is the honest reading.
  - The residual case is a person who holds the owner's creator kit after the owner. Counting can route that person to the current epoch with no heir's line. This happens only when that kit's seeds sign no open cold path, which is rare, since the creator's kit normally lists every seed (L3645-3646).

  Only the stated reason is wrong. No role-heir can be routed into the current epoch by this rule. A role-heir can give the parent only if `create` admitted it, and `create` refuses that with no override.
- **Fix:** Write "the parent being in no heir's kit (`create` and `upgrade` refuse an heir role listing it, §5c; a co-signer listing it holds the hot path today)". Optionally add "(*default*: a person holding the owner's kit after the owner is told as the owner)".

### M-2. A run given both the hot child's own words and its parent falls under both rules

- **Where:** §7 `member`, L12234-12241.
- **Why it is a problem:** "A run given the hot child's own words is tested twice …" and "A run whose hot seat is filled from a given parent seed counts the hot child" both apply when both are given. Seating admits that run, because the parent-derived child agrees with the hot seat that the words fill. Such a run can come from a person holding the creator's kit (the parent) and an heir's `hot` kit, or from a role that lists both, such as a creator listing `hot`.
- **Effect:** The two rules give different verdicts in the one case that matters. When the set-aside test alone finds the shape, the first rule says cannot be told and the second says counted, with no line.
- **Fix:** Add "a run given both counts the hot child, the parent being given (*default*)". This follows the rule's own rationale: whoever holds the parent is no heir.

## Nit

### N-1. Build (5)'s "unshifted `keep` row" must differ from slot 0 somewhere else

- **Where:** L3569-3571, "an unshifted `keep` row of slot 1 whose epoch-0 deadline has passed upgrades without `--accept-deadline`".
- **Why:** A row that is `keep` on every unit produces slot 0's script at every epoch, and §5a refuses it (P) (L6040-6043). The vector as literally read would be refused before the guardrail is reached.
- **Fix:** Write "a row of slot 1 that keeps its `after()` unit unshifted (and changes another unit, e.g. `scale:-1` on an `older()`)".

## Other questions weighed (no finding)

- **Does §5's paragraph read consistently end to end?** Yes, apart from I-1:
  - The main clause keeps every epoch-0 check.
  - The exceptions (open, reorder, far-lock, lock-up window, and the deadline guardrail on rows of slot ≥ 1) run only from the first receivable epoch.
  - The (0, 0) sentence says the guardrail never refuses (0, 0) itself (§6 L9586-9592 agrees).
  - The J5 sentence covers the case where epoch 0 is the first receivable epoch.
  - "asked for `--open-slot` or `--accept-deadline`" correctly pairs the open test's consent with the guardrail's.
- **Boundary between "at least `--min-lead` after" (L5760) and "closer than `--min-lead`" (L9563).** These agree at equality: a lock exactly at the lead is receivable and is not refused.
- **Is the `shift:-1` refusal at e certain on a one-kind, one-`after()` card?** Yes:
  - e ≥ 1, so the lock `D(e − 1)` is not clamped.
  - e − 1 is not receivable, so `D(e − 1)` < tip + lead.
  - The lock is not `open`-set, so §6's exclusion does not apply.
- **Could the counted-decides rule route a role-heir into the current epoch?**
  - An heir that lists `hot`: the set-aside-only outcome is "cannot be told", with both destinations and the heir's line.
  - An heir that does not list `hot` gives no hot child, so it gets a single test.
  - An heir can never give the parent, since §5c and `upgrade` refuse it with no override.

  The only exposure is M-1's non-role holder of the creator's kit.
