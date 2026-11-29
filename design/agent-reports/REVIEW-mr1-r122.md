# REVIEW-mr1-r122 — journeys round 4, r121 Important re-check

Scope: `git diff 220caa09..13dd9c27 -- design/SPEC_refugium_mr1.md` (commit 13dd9c27, "Spec journeys r4: fold r121 Important findings"), re-checked against r121 I1-I4. r121's Minors and Nits are deferred by design and not re-reported. Context read: §5 first receivable epoch (L5750-5778), §5c heir test and `hot` rerun (L6640-6760), §5c seating (d) and the hot parent (L7430-7560, L7655-7690), §6 deadline guardrail and `upgrade`'s (0, 0) sweep (L9300-9330, L9500-9645), §7 `member` heir's shape (L12205-12240), §7a recipe destination and migrate on spend (L13700-13735, L13890-13915), status entry (L3538-3566). Build cross-check: `origin/claude/project-thread-o0042a:crates/mr-cli/src/create/policy.rs` (L122-163: `deadline_verdict` is called only at `first`). Line numbers are those of the spec at 13dd9c27.

## Verdicts on r121 Important

| r121 | Verdict | Reason |
|---|---|---|
| I1 (§5 and the status entry disagree on J5) | **partly** | The status entry, Build impact (5) and §5 now agree that J5's refusal stands at a first-receivable epoch 0, as in `create`. But reverting the carve-out also dropped the half r121 asked to keep: §5 no longer names the deadline guardrail among the tests that do not run at a *non-receivable* epoch 0, so the literal rule runs it there on slot ≥ 1 rows. See new I-1. |
| I2 ((0, 0) deadline guardrail reads as refusing) | **resolved** | L5765-5767 says that at (0, 0) the guardrail does not refuse, and that `upgrade` prints and issues, matching §6 L9583-9591 ("It still issues the card"). The §5c heir test that r121 also named is not a §5a/§6 check, so §5's sentence never covered it, and §5c L6698-6701 already says "at epoch 0 only warns". Nothing contradicts. |
| I3 (setting the hot child aside misroutes an owner) | **resolved, with a regression** | The owner in r121's example (cold seed C only on a locked path, plus the hot child, hot path open) now finds the shape only with the hot child set aside, so the run cannot be told and gets both destinations. The owner is no longer told "never this card's". But the fix withholds the heir's line from that class, against r121's recommended fix. That takes back the protection R4-14 gave an heir who holds the hot child. See new I-2. |
| I4 (Build impact (5) promises unspecified behaviour) | **resolved** | Build impact (5) is now "none for J5", which matches the build (`policy.rs:161` tests only `first`) and §5's first-receivable case. r121's suggested test (J5 card at tip 267300 refused identically by `create` and `upgrade`) is not listed under (7). That is optional and not re-reported. |

Counts (new): 0 / 2 / 2 / 0

## Critical

None.

## Important

### I-1. §5 now runs the deadline guardrail on slot ≥ 1 rows at a non-receivable epoch 0, contradicting its own r3 rationale and the build

- **Where:** L5756-5772.
- **Quoted text:** "every check that §5a and §6 run at the first receivable epoch also runs at epoch 0, except §6's open, reorder, far-lock and lock-up window tests on rows of slot 1 and up, … and not at epoch 0 unless it is that epoch (*default*, journeys r3: a `keep shift:-1` row's epoch-0 deadline lies before the tip, and testing it there asked for `--open-slot` and `--accept-deadline` for a member no upgraded coin sits at). At (0, 0) itself the deadline guardrail does not refuse … Where epoch 0 is also the first receivable epoch, a row of slot 1 and up meets every test there as in `create`, the deadline guardrail included".
- **Why it is wrong:**
  - §6's deadline guardrail is a check `create` runs at the first receivable epoch "on every row" (L9559-9567). It is not in the exception list, so by the main sentence it runs at epoch 0 on every slot ≥ 1 row, whether or not epoch 0 is receivable. Only (0, 0) is spared (L5765).
  - In the usual `upgrade` case (epoch 0 "usually not in a receivable epoch", L5757), slot ≥ 1 deadlines at epoch 0 are typically past or inside `--min-lead`. So almost every upgrade with a delta and a slot ≥ 1 row would be refused without `--accept-deadline`, for members no upgraded coin sits at.
  - That is exactly what the r3 parenthetical says it removed ("asked for … `--accept-deadline`"). It also differs from the build, which runs `deadline_verdict` only at `first` (`policy.rs:161`), and from status Build impact (5) "none for J5".
  - The new sentence "Where epoch 0 is also the first receivable epoch, … the deadline guardrail included" suggests that the guardrail is otherwise left out, but the rule never says so. A port following the rule refuses.
  - r121 I1's fix asked for exactly this clause ("§5 now names the deadline guardrail among the tests not run at a non-receivable epoch 0"). The revert dropped it together with the wrong half.
- **Fix:** In L5759-5761, read "except §6's open, reorder, far-lock and lock-up window tests and its deadline guardrail on rows of slot 1 and up, which … run from the first receivable epoch on, as in `create`, and not at epoch 0 unless it is that epoch". Keep the new J5 sentence as written. Add a test vector to Build impact (7): a `keep shift:-1` row on a card whose epoch 0 is *not* first receivable, upgraded without `--accept-deadline`, is issued.

### I-2. The new "cannot be told" class drops the heir's line, so an heir holding the hot child is again told only to migrate into the current epoch

- **Where:** L12224-12233 (§7 `member`), against §7a L13727-13731 and the migrate-on-spend text L13901-13911.
- **Quoted text:** §7: "When only the test with it set aside finds the shape, the run **cannot be told** … such a run prints both destinations and not the heir's line". §7a: "The heir's line after the migrate-on-spend advice (§7 `member`) is kept beside it, since that advice, printed on every run of a card with an epoch axis but a `--compromised` one, sends to the current epoch". Migrate on spend: "send the change and this member's other UTXOs to the current epoch at the same slot … in the same transaction".
- **Why it is wrong:**
  - With the hot path open today (the common case: hot-seat rules 3 and 4 put the hot key alone in a key-only branch, usually unlocked), the counted test never finds the shape. So **every** run by an heir whose kit holds the hot child now falls in this class.
  - Such an heir gets the unconditional migrate-on-spend advice to send UTXOs to the current epoch, which "any holder of the hot child spends at once" (L12230-12231, the spec's own words). They get no counterweight line; only step (3)'s DESTINATION carries the heir alternative, as an "or".
  - §7a keeps the heir's line exactly because the migrate-on-spend advice points the wrong way for an heir. R4-14's purpose ("so an heir holding the hot path keeps the sweep-out advice", 220caa09 status) is undone for that advice. r121 I3's fix explicitly said the cannot-be-told run "gets … the two-destination text … and the heir line".
  - Printing the line costs an owner nothing, since it is already conditional ("if you are an heir spending after the owner …"). That also separates this class from the older cannot-be-told runs (no seed, plates alone), where withholding it was a deliberate choice.
- **Fix:** Replace "prints both destinations and not the heir's line" with "prints both destinations and the heir's line, its parenthetical reading '(the seeds given, the hot child set aside, sign no path of slot 0 that is open today, only a later one)'". Update the status entry (L3542-3545) to say so. Add a vector to Build impact (7): an heir role listing `hot` with an open hot path, `member --for-spend`, gets `SweepTo::Unknown` and the heir's line.

## Minor

### M-1. §7 and §7a, and Build impact (2), define the new class differently; the "only counted" case has no verdict

- **Where:** L12224-12226; L13721-13722; L3560-3561.
- **Quoted text:** §7 "When only the test with it set aside finds the shape". §7a "the hot child given and deciding the shape". Build (2) "`SweepTo::Unknown` where they differ".
- **Why it is wrong:** The two tests can also differ the other way. With the hot path not open today (for example `and_v(v:pk(@hot),older(4320))`), a run whose only signing seed is the hot child finds the shape when it is counted and not when it is set aside, since nothing is left. §7 gives that case no verdict. §7a and Build (2) make it "cannot be told", and §7's base sentence ("the given seeds are in a minimal signing set …"), read with the child among the given seeds, makes it the heir's shape. Three readings, one run.
- **Fix:** Say in §7 "When the two tests differ, the run cannot be told", matching §7a and Build (2), or narrow §7a and Build (2) to "only the test with it set aside". Also state what a run whose only seed is the hot child gets when the set-aside test has no seed left: "the test with it set aside, given no other seed, does not find the shape".

### M-2. "A run given the hot child" does not say whether a child derived from a given parent counts

- **Where:** L12221-12222; Build impact (2) L3560.
- **Why it is wrong:** §5c seating (d) (L7435-7460) fills the hot seat with a child derived from a given seed of the parent's letter. That is the owner's usual way to sign with the hot seat, since an heir "never lists the hot child's parent" (L6903-6904). Read literally, a parent-derived child is not "given", so the run is tested once. With the derived child counted, the open hot path makes it the owner's run, which is the right answer. A builder who reads "given" as "seated" instead gets cannot-be-told for every owner who gives the parent with locked cold paths. That outcome is safe but noisier, and the two readings give different outputs and vectors.
- **Fix:** Say "a run whose hot seat is filled by a given seed (the hot child's own words; a child derived from the parent's seed is always counted, since no heir holds the parent, §5c)".
