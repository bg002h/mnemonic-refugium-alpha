r1: 0C/3I/4M/0N

# W-14 stage 2 public-plan build — independent whole-diff review r1, slice 1

Reviewer: independent Claude reviewer (Opus), read-only.
Worktree `/scratch/code/shibboleth/mr-w14s2-plan-analysis-build`, branch
`build/w14-stage2-plan-analysis`, frozen head `f133867225fd0fb0f86e927fded5f1a3a557438c`
(confirmed with `git rev-parse HEAD` before starting). Runtime source `51ed0859`;
accepted plan base `11b851a6`; old admitted runtime `5b9a17bb`.
Gate receipt: `design/agent-reports/w14-stage2-plan-full-gate/receipt.json`
(gate_exit 0; 23 new tests; 127 preserved; 4499 runtime PASS, 34 skipped; 31 Core).
The parent machine-checked platform CI 41231570662 and TRACE 41231570701; I did not
re-run them.

**One question:** does the build faithfully implement the focused public-plan
contract, with no false known spend or identity answer and no regression in actual
create/output? And do the acceptance tests and evidence prove the required
distinctions?

**Answer:** on every route I read and probed, the production analyzer and the
actual-route refactor are correct. I found no false known answer and no actual
admission, callback or output regression. The acceptance tests do **not** prove
several spec-required distinctions. For each one, I deleted the production guard in
a compiled mutant. Each mutant passed all 22 codec plan tests and returned
KnownUnderPlan where the spec requires Invalid (or `true`). That gives three
Importants, all closed by test-only folds. No production change is required.

Already reported by the earlier static Claude read and **not re-reported** here:
- CountingUnavailable never emitted.
- Three new `.expect` sites in kits/refuges.rs.
- The `pending()` scaffold.
- The duplicate union test and scans.
- The wording of the room>255 pre-check message.
- Four normalize.rs messages with numbers glued to words.
- The phase-close commit lacks the TRACE matched count.

I found none of these to be C/I in my scope.

---

## I-1 — The 257-slot aggregate layout boundary is never exercised; deleting its guard passes every test

- **Tag:** new implementation. The test came in `d93217f1` (public RED authoring)
  and the guard in `fb99f074`, both by the parent implementer (Codex). It is not
  an inherited fixture and not a response fold.
- **Contract:** plan §"Explicit plan cases", for the `w14s2_plan_policy` companion:
  "total=sum+room, including256 valid versus257 invalid **where other bounds are
  met**". The TRACE `w14s2_plan_invalid` Rule cell also requires ">256total".
- **Location:** `crates/mr-codec/tests/w14s2_plan.rs:1934–1939`.
  - The only 257 case is `room = Some(256)` on a one-slot shape.
  - The room-only pre-check at `crates/mr-codec/src/plan_analysis/normalize.rs:403`
    (`policy.room > 255`) refuses it first, so the case never reaches the aggregate
    guard at `normalize.rs:666` (`if total > 256`).
  - `w14s2_plan_invalid` has no total>256 case.
- **Scenario (executed):**
  - The mutant changes only `if total > 256 {` to `if false && total > 256 {`
    (`probes/mutant-total256.patch`).
  - It passes all 22 codec plan tests: 19 `w14s2_plan::*` and the 3 private
    `plan_analysis::tests::*`. The run ends "22 tests run: 22 passed".
  - Input: two one-slot shapes with `room = Some(255)`. The mutant returns
    `layout = Known(PlanLayout { room: 255, total_slots: 0, .. })` and a Known
    `timing` with `Selected(0)`.
  - That is a false known layout and timing for a 257-slot first card, which create
    refuses. The `0` comes from the fallback at `normalize.rs:696`.
  - Production refuses the same input correctly:
    `Invalid([(InvalidPolicy, "policy.room", None, "sum of shape slots and room exceeds256")])`.
    Room 254 gives `Known(total_slots: 256)`.
- **Expected:** a case where room is in bounds (≤255) and the shape sum plus room
  is exactly 257. That case must fail if the aggregate guard is removed or moved by
  one.
- **Exact correction:** in `w14s2_plan_policy`, immediately after the
  `for (room, total) in [(0, 1), (255, 256)]` loop, add:
  ```rust
  let mut two = control.clone();
  two.refuges.push(refuge(1_001, custom("wsh(pk(@0))", 801)));
  entered(&mut two.policy).room = Some(254);
  assert_eq!(known(&analyze(&two).layout).total_slots, 256);
  entered(&mut two.policy).room = Some(255);
  let over = analyze(&two);
  invalid(&over.layout, PlanIssueCode::InvalidPolicy);
  invalid(&over.refuges[0].timing, PlanIssueCode::InvalidPolicy);
  ```
  `control` is the one-slot owner-heir shape. The second shape is a one-slot
  custom shape, so the total is room+2.
- **Optional hardening (M-4):** build `layout_value` only when `total <= 256`,
  instead of a `0` fallback.

## I-2 — "Duplicate deterministic child" (TRACE `w14s2_plan_pending_indices` Rule cell) has no test

- **Tag:** new implementation. The test came in `d93217f1`, by the parent
  implementer (Codex).
- **Contract:**
  - Spec §5: "Two distinct IDs cannot claim the same (parent/root, word length,
    index) deterministic child … Supplied-index consistency still applies across
    different letters."
  - The spec §10 row and the TRACE Rule cell list "Duplicate deterministic child …
    invalid" first among the pending_indices invalid cases.
- **Location:**
  - The production guard is `crates/mr-codec/src/plan_analysis/graph.rs:161–162`
    (`|| !children.insert((*root, 24, *n))`).
  - None of the declared-index cases in `w14s2_plan_pending_indices`
    (`tests/w14s2_plan.rs:1107–1192`) reaches it:
    - some use distinct indices (274124/274125);
    - some use the same letter B, which the separate `root_letters` guard at
      `graph.rs:149` refuses first;
    - the rest are window or hot-domain cases.
  - No case gives two root children different letters and the same supplied index.
- **Scenario (executed):**
  - Fixture: root 700 grows B@0 and D@1, both `PlanIndex::Declared(274_124)`, and
    the heir holds both.
  - Production returns
    `Invalid([(InvalidRoot, "groups.origin", Some(1), "invalid or duplicate deterministic root child index")])`.
  - The distinct-index control (274124/274125) returns
    `Known(Regrow { path: 1, roots: [700: [B, D]] })`.
  - The mutant replaces the guard with `|| (!children.insert((*root, 24, *n)) && false)`,
    keeping the insertion side effect (`probes/mutant-dupchild-gift.patch`). It
    passes all 22 codec plan tests.
  - On the duplicate fixture, the mutant returns the false known
    `Known(Regrow { path: 1, roots: [700: [B, D]] })` (`probes/mutant-dupchild-gift-run.log`).
- **Exact correction:** in `w14s2_plan_pending_indices`, after the
  `for bad_index in [274_123, 278_220]` loop, add one case:
  1. Start from `complete`.
  2. Set `groups[0]` (B) and `groups[1]` (D) to
     `RootChild { root: PlanId(700), origin: Current, index: PlanIndex::Declared(274_124) }`,
     keeping letters B and D.
  3. Assert `invalid(&analyze(&req).refuges[0].creator, PlanIssueCode::InvalidRoot)`,
     with an issue whose `field == "groups.origin"` and `input_index == Some(1)`
     (the second child).

  Keep the existing distinct-index `selected` case as the passing control.

## I-3 — Five spec §5 refusals and the revocable-gift `true` direction have no discriminating test, though the coverage map assigns them to named tests

- **Tag:** new implementation. Tests came in `d93217f1`/`dd46834e` and holder
  checks in `1cf599e5`, all by the parent implementer (Codex).
- **Contract:**
  - Spec §5 (C042): "a Gift directly holding a HotChild is invalid … Heir, gift and
    cosigner roles have nonempty explicit holdings … direct holdings of a Root
    source are invalid".
  - Spec §5 (C044): "Root-made letters retain the current T6 cosigner/no-role
    restrictions. These are InvalidRoot when entered data contradicts them".
  - Spec §6 (C054): "Revocable-gift retains the existing full-path containment
    predicate, independently of quorum satisfaction."
- **Coverage claim versus tests:** `design/w14s2-plan-coverage.tsv` maps:
  - C042 to people_groups/invalid/partial/root_hot;
  - C044 to pending_indices/invalid/root_hot;
  - C054 to holds_not_alone/regrow/gift_never/partial/root_hot.

  None of these tests builds any of the inputs below. Every `revocable_gift`
  assertion in the plan tests checks `false`, `Incomplete` or `InvalidHot`
  (`tests/w14s2_plan.rs:846, 866, 1068, 2307`).
- **Production guards:**
  - `graph.rs:365–367`: empty heir/gift/cosigner holdings.
  - `graph.rs:386`: direct Root holding.
  - `graph.rs:392`: cosigner holds a RootChild (T6).
  - `graph.rs:401`: Gift holds a HotChild.
  - `graph.rs:427–437`: T6 no-role.
  - `holders.rs:231–235`: the revocable-gift wiring.
- **Scenario (executed), production results** (`probes/role-probes-production.log`,
  `probes/gift-probe-production.log`):

  | Case | Input | Production result |
  | --- | --- | --- |
  | R1 | Cosigner holds root-made B | `Invalid(InvalidRoot, roles[2], "root-made seats cannot be cosigner seats")` |
  | R2 | No role lists root-made D | `Invalid(InvalidRoot, groups.origin[1], "root-made seat must be listed by a role")` |
  | R3 | Heir directly holds Root 700 | `Invalid(InvalidRoot, roles[1], "roots belong implicitly to the creator; no direct root holdings")` |
  | R4 | Heir with explicit empty holdings | `Invalid(InvalidPeople, roles[1], "holdings do not match this role")` |
  | R5 | Gift directly holds hot child M | `Invalid(InvalidHot, roles[1], "gift cannot directly hold a hot child")` |
  | G1 | Creator holds the lockless `pk(@0)`; gift holds the deadline path | `revocable_gift = Known(true)` |
  | G2 | Creator holds 2 seats of a lockless 2-of-3 (quorum met, path not contained) | `Known(false)` |

- **Mutants:** two were run.
  - The five §5 guards disabled together (`probes/mutant-role-rules.patch`). It
    passes all 22 codec plan tests (`probes/mutant-role-rules-run.log`). R1–R5 all
    become KnownUnderPlan:
    - R1 creator `Regrow`, with alone cells;
    - R2 and R3 `Regrow`;
    - R4 `Holds`;
    - R5 creator `Holds`, `revocable_gift Known(true)`, and the gift `Alone` on both
      paths.
  - `gift: gift && false` (in `probes/mutant-dupchild-gift.patch`). It passes all
    22 codec plan tests, and G1 becomes `Known(false)`.

  These are false known answers for plans the spec declares Invalid, or a false
  `false`. No acceptance test detects them.
- **Exact correction (test-only).** Each new case starts from a passing control.
  - In `w14s2_plan_invalid`, add to the `0..8` InvalidPeople loop or a new loop:
    - an `Heir`, a `Gift` and a `Cosigner` role, each with
      `held_groups = Declared(vec![])` → `InvalidPeople`;
    - on `root_request("wsh(multi(2,@0,@1))", 2)`, a role holding Root group 700
      → `InvalidRoot`.
  - In `w14s2_plan_root_hot`, or a new block in `w14s2_plan_invalid`, assert
    `invalid(&creator, code)` for each of:
    - (a) a `Cosigner` holds root child `group(0)` while the heir keeps `group(1)`
      → `InvalidRoot`;
    - (b) the heir holds only `group(0)`, leaving root-made D unlisted
      → `InvalidRoot` at `groups.origin`, index 1;
    - (c) the `actual_parity` `hot_plan` fixture plus a `Gift` role holding
      `group(0)` (hot child M) → `InvalidHot`.
  - In `w14s2_plan_gift_never`, or a new gift block, add the positive and the
    quorum-only negative:
    - `wsh(or_i(pk(@0),and_v(v:pk(@1),after(1260000))))`, delta 52560. The creator
      holds `group(0)` and a Gift holds `group(1)`. Expect
      `revocable_gift == KnownUnderPlan(true)`.
    - `wsh(or_i(multi(2,@0,@1,@2),and_v(v:pk(@3),after(1260000))))`, delta 52560.
      The creator holds `group(0), group(1)`, a Gift holds `group(3)` and a
      Cosigner holds `group(2)`. Expect `KnownUnderPlan(false)` while the creator's
      path-1 cell is `Alone`.

  These expected values are the production outputs above. They follow directly
  from the §5/§6 predicates, not from shared helpers.

---

## Minors (reported for later ownership; not fixed this round)

- **M-1 — spec ambiguity, fails closed.** An Unentered refuge name makes
  `counts.refuges` Incomplete, because `normalize.rs:65` adds Missing to the
  count's problems.
  - Probe P2: `counts.refuges = Incomplete([(Missing, "refuges.name", Some(0))])`,
    while `counts.people = Known(1)`.
  - Spec §3 says "A context-independent declaration count is computed whenever its
    list/IDs are valid, including known zero in an unfinished plan". The §4 table
    lists "identity/name validity". Either reading is defensible, and the code
    withholds rather than fabricates.
  - Owner: the later GUI spec or a spec erratum, to decide whether an unentered
    name blocks the refuge count.
- **M-2 — vacuous projection leg.** The private `w14s2_plan_invariant_faults`
  child-not-parent leg cannot fail.
  - The test (`plan_analysis/tests.rs`, `project_witness` call) supplies a closure
    that already maps seat 0 to child 402/H. Parent 401/B is never an input, so the
    assertion "never parent401/B" has nothing to reject.
  - Mutant `needs-parent-or-letter-order` exercised only letter re-ordering. The
    plan's "Needs witness uses parent" half was never mutated.
  - It is harmless today. The hot-seat test forces quorum-1 hot paths, so no public
    or admitted Needs witness can contain the hot seat. The plan route's
    seat-to-group map (`holders.rs::project` via `graph.seats`) is the same one the
    actual-parity seat-view assertion `seats[0].group == group(0)` pins.
  - Owner: the next change to the neutral projection. Drive the leg from a graph
    built with parent 401 (for example `graph::validate` on a private fixture), not
    from a closure that already gives the answer.
- **M-3 — handoff no longer explicit.** `design/HANDOFF_w14.md` dropped the
  paragraph that listed the later GUI obligations:
  - stable refuge IDs and generations, with per-refuge consent invalidation;
  - reanalysis on actual keys and a fresh tip;
  - actual create run first with the override false;
  - the complete W-LOUD set checked before an identical-input `true` retry;
  - final outcome and semantic comparison before any minted state.

  Only generic wording remains: "all GUI consent/comparison obligations" and the
  stage table's "consent invalidation". FOLLOWUPS `w14-plan-build-4` says these
  obligations are "preserved in handoff". The stage-table row "Public-plan analysis
  API … build RED | Review hot-seat correction" is also stale. Spec §9/§10 still
  carry the obligations, so nothing normative is lost. Owner: the parent, before
  closing `w14-plan-build-4`. Restore the paragraph verbatim from
  `11b851a6:design/HANDOFF_w14.md:57`.
- **M-4 — plausible-default fallback.** `normalize.rs:696` reads
  `total_slots: if total <= 256 { total as u16 } else { 0 }`. That builds a
  plausible `0`, which becomes visible as soon as the guard at `:666` is bypassed
  (shown under the I-1 mutant). Spec §8.4 says "never emit a plausible default".
  Today the value is unreachable, because `layout_issues` is non-empty whenever
  `total > 256`. Owner: optionally the I-1 fold; leave `layout_value = None` when
  `total > 256`.

## Design concern (ungraded)

The analyzer returns KnownUnderPlan holder facts for two role layouts that actual
create always refuses:
- an heir or gift role directly holding the hot parent (actual: `HotParentHeir`);
- a hot parent that no role lists (actual: `HotParentUnlisted`).

Probe P3 shows both, against actual `create_typed`. The public "complete" fixtures
`root_hot_request` and `pending_indices` use Bob (Heir) holding parent B, a layout
actual create always refuses. Spec §5 names only Gift-holds-HotChild, so the code
follows the spec. The stage-2 GUI spec should decide whether these become
InvalidHot or a W-* note.

---

## Examined cases and evidence

**Read in full:**
- Spec `SPEC_w14_stage2_plan_analysis.md` (562 lines) and the accepted plan
  `PLAN_build_w14-stage2-plan-analysis.md`.
- The analyzer: `api/plan.rs`, the `api.rs` entry, `plan_analysis.rs`, and its
  `issues.rs`, `normalize.rs`, `paths.rs`, `graph.rs`, `holders.rs` and `tests.rs`.
- Shared and actual code: `spending.rs`, the `paths.rs` CountingFailure diff, the
  `guard.rs` and `rows.rs` extractions, the `app/create.rs` and `shapes.rs` diffs,
  and the `kits/refuges.rs` diff.
- Tests and scripts: all of `tests/w14s2_plan.rs`, the `api_parity.rs` companion,
  and the `scripts/w14s2-plan` diffs.
- Bookkeeping: FOLLOWUPS w14-plan-build-1..4, the HANDOFF diff, the TRACE plan-leg
  augmentations, and coverage rows C042/C044/C054/C057.
- The preservation inventory: the late-tier, callback and epoch owners.
- Mutation evidence: the README with all eight source patches and their decisive
  assertions.
- The implementation proof, and both inherited-fixture diagnoses with their
  responses.

**Actual-route preservation, checked by diff equivalence (no regression found):**
- `parse_rows_text`: the messages, CRLF handling, width check and line numbers
  are unchanged.
- `later_template_text` matches the old `renumber`+`canonical_order` closure.
  `extend_first_numbering` matches the old code: `stored_to_typed.contains_key(c)`
  is equivalent to `first.values().any(==c)`, and the max chain is unchanged.
- `writer_table` still runs `slot0_path_limit` and then `writer_structure`, in the
  same order. `writer_policy` keeps its body, with `writer_epoch_check` extracted.
- `min_signers_within` keeps its lossy None/Err contract: a tree error is Err;
  Limit and Unsupported are Ok(None). The `signs` recurrence changes only Option to
  Result.
- `refuges.rs`:
  - `satisfied_legacy` is equivalent to
    `min_signers_within(...).ok().flatten().is_some()`, via the same `View::local`
    mapping.
  - `fewest_legacy` keeps both fallbacks.
  - `held_by`, `seats_of` and `creator_verdict` are logically unchanged.
  - `revocable_gift`: `when=="any time"` is equivalent to `opens.is_empty()`. The
    gifted test over `r.seats` is equivalent to the old any-path test, because path
    keys are a subset of `v.seats()`.
  - `fewest_others`: the union pre-check equals the old last candidate, since
    satisfaction is monotone.
  - `reason_parts`: projected letters and root numbers are unchanged.
- The 127 preserved owners cover late tiers, callback order and epochless/no-epoch,
  and all PASS in the gate receipt. Examples from the inventory:
  `w14s2_typed_callback_order`, `w14s2_typed_late_unlock`, the
  `w14s2_late_unlock_*` CLI rows and `w14s2_fixed_epochless`.

**Analyzer contract, checked by reading (and by probe where marked):**
- Per-fact dependencies match the §4 table:
  - context gates mappings, layout and normalized;
  - seats feed mappings, which feed paths;
  - group bindings are not needed for paths;
  - holdings are needed only for holder facts.
- Precedence is Invalid > Incomplete > Unavailable. All issues are kept,
  deduplicated, and ordered by top-level field, then index.
- Mapping:
  - shape 0 sets the first-occurrence map;
  - later shapes translate known typed numbers and keep literals;
  - gaps, collisions and aliases are rejected;
  - `typed as u8` is safe, because `MAX_KEYS = 32`.
- Probe P4: a hot seat in a later shape (local 1, stored 2) passes `hot_seat_test`
  on the local walk.
- Graph:
  - closure: root regrowth does not grant the hot seat; holding the parent or the
    child does;
  - root masks and T11m;
  - hot-letter collision;
  - exactly one hot seat, in exactly one refuge.
- The holder predicates match the actual adapter:
  - Holds = direct holdings ∩ refuge seats.
  - Regrow = the first nonempty whole path ⊆ closed holdings, with roots in
    declaration order (pinned by `ordered_roots`).
  - Needs is path-major then person-minor and inclusion-minimal, with `from_roots`
    for the creator only.
  - Revocable gift.
  - The collaborator budget boundary at 65536/65535.
- Inherited fixture corrections `66510680` (Needs ordering) and `1b5b17f6`
  (threshold `a:or_d`): sound, and no guard was weakened. I re-derived the four
  expected Needs rows by hand: Bob holds {0,1,3,4}; Alice's ascending deletion gives
  {1,2} and {4,5}; Carol satisfies neither.

**Commands:**
- Everything ran in the owned directory
  `/scratch/code/shibboleth/review-w14s2-plan-r1-s1/`, with Rust 1.85.0 explicitly
  first on PATH and `--locked --offline`.
- `src/` is a `git archive f1338672` export. The mutants are copies of it, each with
  its own target: `target/` for probes, then `target-mutant/`, `target-mutant2/` and
  `target-mutant3/`.
- The production worktree and its target were not touched.

Runs:
- `cargo nextest run -p mr-codec --test review_probes --no-capture`
  → `probes/run-probes.log` (P1–P4).
- `cargo nextest run -p mr-codec --test review_role_probes --no-capture`
  → `probes/role-probes-production.log`, `probes/gift-probe-production.log`,
  `probes/dupchild-probe-production.log`.
- Mutant I-1 (`probes/mutant-total256.patch`):
  `cargo nextest run -p mr-codec --lib --test codec_tests -E 'test(/^w14s2_plan::/) | test(/^plan_analysis::tests::/)'`
  → 22/22 PASS (`probes/mutant-total256-run.log`). P1 on the mutant
  → `probes/mutant-total256-p1.log`.
- Mutant §5 guards (`probes/mutant-role-rules.patch`): the same 22 plus
  `probe_role_rules` → 23/23 PASS, with R1–R5 Known
  (`probes/mutant-role-rules-run.log`).
- Mutant duplicate-child plus constant-false gift (`probes/mutant-dupchild-gift.patch`):
  the same 22 plus two probes → 24/24 PASS, with D1 `Known(Regrow)` and G1
  `Known(false)` (`probes/mutant-dupchild-gift-run.log`).

Probe sources: `probes/review_probes.rs`, `probes/review_role_probes.rs`.

I made no source or test edits in the reviewed worktree. No commits, pushes,
secrets or devices were used.
