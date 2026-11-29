# REVIEW-mr1-r123 — journeys round 4, r122 re-check

Scope: `git diff 13dd9c27..f159f132 -- design/SPEC_refugium_mr1.md` (commit f159f132), re-checked against r122 I-1, I-2, M-1 and M-2, with r121 as background. r121's Minors M1-M9 and Nits N1-N7 are deferred by design and are not re-reported; this fix makes none of them worse.

Context read:
- §5, the first receivable epoch and `upgrade`'s epoch 0 (L5753-5780).
- §5c: the heir test and the `hot` rerun (L6640-6760), the heir and hot-parent refusals (L6905-6910, L7110-7135), seating (d) (L7439-7580), and the hot-parent seed rule (L7669-7680).
- §6: the open test (L9275-9290), the far-lock test (L9494-9500), the deadline guardrail (L9541-9567) and `upgrade`'s (0, 0) sweep (L9575-9595).
- §7 `member`, the heir's shape (L12210-12245).
- §7a, the recipe destination (L13722-13737).
- The status entry (L3538-3568).

Build cross-check: `origin/claude/project-thread-o0042a:crates/mr-cli/src/create/policy.rs` L122-163. The loop calls `deadline_verdict(ev, first, s, …)` once for every slot, at the first receivable epoch only.

Line numbers are those of the spec at f159f132.

## Verdicts on r122

| r122 | Verdict | Reason |
|---|---|---|
| I-1 (deadline guardrail run at a non-receivable epoch 0 on rows of slot ≥ 1) | **resolved** | L5764-5766 now name "§6's deadline guardrail on those rows" among the tests not run at epoch 0 unless it is the first receivable epoch. This matches the J5 sentence (L5771-5776), the (0, 0) sentence (L5769-5771), the status entry (L3551-3553) and the build (`policy.rs` runs `deadline_verdict` only at `first`). Nothing in §6 contradicts it. However, the test vector this fix added to Build impact (5) is wrong; see new I-1. |
| I-2 (heir's line withheld from the hot-seat "cannot be told" class) | **resolved** | L12239-12243 now print both destinations and the heir's line, with the parenthetical "(the seeds given, the hot child set aside, sign no path of slot 0 that is open today, only a later one)". The status entry (L3544-3545) and Build (2) (L3561-3563) say the same. |
| M-1 (§7, §7a and Build (2) define the class differently; the "only counted" case has no verdict) | **partly** | §7a (L13729-13731) and Build (2) are now narrowed to "only the test with it set aside", which matches §7, so the three definitions agree. The second half of r122's fix was not done. When only the counted test finds the shape, no verdict is given. Example: the run's only seed is the hot child (or its parent), and the hot path is locked. The counted test finds the shape; the set-aside test has no seed left. The rule says the run is "tested twice" but not what follows when the two tests differ this way. This stays a Minor and is not re-counted. |
| M-2 ("given the hot child" does not cover a child derived from a given parent) | **resolved** | L12227-12229 now read "a run whose seeds fill the hot seat (the hot child's words, or its parent's seed, from which `mr` derives it)". That is accurate per §5c (d), L7439-7460: the child is derived from each given seed of the entry's parent letter, and fills the hot seat only when its letter and its fingerprint match, or when it is the unique candidate on a card without a Fingerprints TLV. "Fill" is the right verb for those conditions. The fix chose the "seated" reading, not r122's suggested "always counted" reading. See new M-1 and M-2 for the leftover inconsistencies. |

Counts (new): 0 / 1 / 2 / 1

## Critical

None.

## Important

### I-1. Build impact (5)'s new test vector expects an issue that the body refuses: a `keep shift:-1` row fails the deadline guardrail at every first receivable epoch, not only at epoch 0

- **Where:**
  - L3566-3567, Build impact (5), the new vector.
  - L5766-5769, the r3 rationale in §5, now cited for the deadline guardrail as well.
  - L5771-5776, the J5 sentence.
- **Quoted text:**
  - Build (5): "(5) none for J5 but a test: a `keep shift:-1` card whose epoch 0 is not receivable upgrades without `--accept-deadline`".
  - §5: "… and §6's deadline guardrail on those rows, none of them at epoch 0 unless it is that epoch (*default*, journeys r3: a `keep shift:-1` row's epoch-0 deadline lies before the tip, and testing it there asked for `--open-slot` and `--accept-deadline` for a member no upgraded coin sits at)".
- **Why it is wrong:**
  - The rows of slot ≥ 1 still meet the deadline guardrail at the first receivable epoch e, "as in `create`" (L5762-5766). That is also what the build does: `deadline_verdict(ev, first, s, …)` runs for every s.
  - A `keep shift:-1` row at epoch e carries the deadline D(e − 1), since a shift gives "another epoch's deadline … per unit" (L6058-6059).
  - The first receivable epoch is by definition the *smallest* e whose deadlines are all at least `--min-lead` after the tip (L5753-5756). So, for the shifted kind, D(e − 1) is before tip + lead whenever e ≥ 1, and on a single-kind card it always is.
  - A card whose epoch 0 is not receivable has e ≥ 1. Its `keep shift:-1` row is therefore refused at e, without `--accept-deadline`, by the rule §5 keeps, exactly as `create` refuses it.
  - The vector as written therefore contradicts the body. A builder who writes it will find it fails. If they then make it pass, by skipping the guardrail for rows of slot ≥ 1 in `upgrade`, they drop a check the spec keeps.
  - The r3 rationale is wrong in the same way for the guardrail. For a `shift:-1` row, the epoch-0 carve-out changes only which epoch the refusal names, never whether `--accept-deadline` is needed. The carve-out does real work only for rows whose lock at e is receivable but whose epoch-0 lock is not, such as an unshifted `keep` row or a positive shift.
  - For the same reason, the J5 sentence's "so a `keep shift:-1` row whose epoch-0 deadline has passed is refused as `create` refuses it" is true but reads as if the refusal depended on epoch 0 being first receivable. It does not.
- **Fix:**
  - Replace the vector in Build impact (5) with: "(5) none for J5 but a test: on a card whose first receivable epoch is e ≥ 1, an unshifted `keep` row of slot 1, whose epoch-0 deadline lies before the tip, upgrades without `--accept-deadline`; a `keep shift:-1` row on the same card is refused at epoch e (not 0), as `create` refuses it".
  - In §5's parenthetical, either keep the r3 rationale for the open test only and give the guardrail its own example ("an unshifted row's epoch-0 deadline lies before the tip, though its deadline at the first receivable epoch does not"), or add "a `shift:-1` row meets the guardrail at the first receivable epoch all the same, its lock there being the epoch before's deadline".

## Minor

### M-1. The §7 rationale for the new class is false for a run given the hot child's parent, which no heir lists

- **Where:** L12227-12236, against §5c L6907-6908 and L7115-7117, L7130.
- **Quoted text:**
  - §7: "A run whose seeds fill the hot seat (the hot child's words, or its parent's seed, from which `mr` derives it) is tested twice … the run **cannot be told** (§7a's recipe): an heir whose kit holds the hot child … and an owner whose cold paths are all locked (§5c) give the same seeds".
  - §5c: "an heir never lists the hot child's parent, which §5c's refusals below refuse with no override".
- **Why it is wrong:**
  - The "same seeds" argument holds for the child's words, which both an heir listing `hot` and the owner can give. It does not hold for the parent, which `create` refuses on any heir role with no override.
  - A run with the parent and a cold seed on locked paths is therefore, by the card's roles, the owner's (or a creator-kit holder's). It is still printed as "cannot be told", with both destinations and the heir's line.
  - The result is safe, since the owner is offered "the address `mr address` gave". But it is noisier than needed, and the stated reason does not cover the case.
  - If the intent is the residual case of an heir who inherits the creator's kit after the owner, the spec should say so. Then the choice is deliberate, not an accident of "fill".
- **Fix:** Either count a parent-derived child always, as r122 M-2 suggested ("…; a child derived from the parent's seed is counted only, since no heir lists the parent, §5c"), or keep the double test and add "and a run given the parent may be an heir who has the owner's kit after the owner (*default*)".

### M-2. The status entry and Build (2) still say "a run given the hot child"

- **Where:** L3542 ("the heir's shape is tested with the hot child set aside and counted") and L3561 ("`heir_shape` tests a run given the hot child with it set aside and counted").
- **Why it is wrong:** §7 now tests "a run whose seeds fill the hot seat", the parent's seed included. "Given the hot child" is the literal reading r122 M-2 flagged: it leaves the parent-derived case out of the build's to-do list. That is the case whose vector differs (see M-1).
- **Fix:** In Build (2), write "tests a run whose seeds fill the hot seat (the child's words or its parent's seed) with the hot child set aside and counted", and add a vector to (7): the parent plus a cold seed on locked paths, with the hot path open, gives `SweepTo::Unknown` and the heir's line, or whatever M-1 settles.

## Nit

### N-1. The parenthetical reads oddly on a run given the parent

- **Where:** L12240-12241, "(the seeds given, the hot child set aside, sign no path …)".
- **Why it is wrong:** A run that gave the parent gave no hot child. The parent signs only through its child, since its letter is free on the card (L7564-7566), so the meaning is right, but the reader is told to set aside something they did not give.
- **Fix:** Use "(the seeds given, the hot child and its parent set aside, …)", or "(the seeds given, leaving out the hot seat, …)".

## Other questions weighed (no finding)

- **§5's list against its (0, 0) and J5 sentences.** These agree:
  - The deadline guardrail still runs on the slot-0 row at epoch 0, because the main clause keeps every other check.
  - At (0, 0) it does not refuse (L5769-5771, §6 L9582-9590).
  - Where epoch 0 is first receivable, rows of slot ≥ 1 meet it as in `create` (L5771-5776).

  No contradiction remains, apart from the misleading J5 example noted in I-1.
- **Could the heir's line mislead an owner whose cold paths are all locked into sweeping out of the card?**
  - The line is conditional ("if you are an heir spending after the owner …").
  - The migrate-on-spend advice prints beside it.
  - §7a's cannot-be-told destination (L13728-13734) offers "the address `mr address` gave" first, and the heir alternative only as "if you are an heir".

  An owner who reads either output is offered the right destination. Even a wrong sweep sends to the owner's own wallet, so it loses no funds. Not a finding.
- **Interplay with "A co-signer of an open k-of-n never gets the line".** A cannot-be-told run needs the seeds, minus the hot child, to sign no open path. By hot-seat rules 3 and 4, the hot key is alone in its branch. Such a run can therefore never co-sign an open k-of-n, so the two rules do not collide.
