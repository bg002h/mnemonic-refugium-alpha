# PR130 whole-diff r1 fold (tests only): build report

Fold commit `f50fc72a` on `build/w14-stage2-plan-analysis` (local, not pushed), on top of `b0d0aeae`.
Fold author: Sonnet 5.5, xhigh. Report is uncommitted. **0 STOPs.**

**Outcome: all 11 Importants (s1 I-1..I-3, s2 I-1..I-8) are closed by test-only additions. All 72 mutants the two
reports name as surviving now fail at least one of the 22 codec plan tests, at an assertion the fold added (two
explained exceptions below). The implementation gate passes every step before `evidence`; `evidence` fails with
exactly `runtime inputs changed since evidence`, as the brief expects.**

## Change summary

- `crates/mr-codec/tests/w14s2_plan.rs`: +937 lines, 0 deleted. No new `#[test]` function, no new TRACE row. New private
  non-test helpers: `invalid_at` (code + field + list index assertion), `gift_plan`, `hot_parent_request`,
  `budget_fixture`. Every probe expectation was ported as written; none failed on the unmodified head, so no STOP.
  Where a probe had no control, a passing control was added in front of the refusal (additive, never weaker).
- `crates/mr-codec/src/plan_analysis/paths.rs` (+3) and `plan_analysis/tests.rs` (+1): the `#[cfg(test)]`
  `Fault::NoWitness` seam, applied exactly as `probes/seam-nowitness.patch` (`patch -p1`). `git diff f1338672..HEAD`
  outside `tests/w14s2_plan.rs` shows only those four lines.
- `cargo fmt --all --check`, `clippy -D warnings --all-targets` (mr-codec, then workspace in the gate): clean.

Where the reports named no test function, the placement follows the coverage map (`design/w14s2-plan-coverage.tsv`):
accept_tip -> `timing` (C016/C035); counts.paths omission, issue order and issue locations -> `partial` (C040, C012);
person-name characters, empty holdings, missing creator, undeclared person, direct Root holding -> `invalid` (C042);
T6 cosigner/no-role, Gift/hot child, two hot children, hot-letter collisions -> `root_hot` (C042/C044/C045);
root-child letter A, root-mask overlap, independent reuse of a root letter, window upper edge, duplicate deterministic
child -> `pending_indices` (C043/C044); revocable_gift true cases -> `gift_never` (C054); signs_nothing and the default
budget -> `collaborators` (C051/C064); seat holders -> `people_groups` (C050); witness group order -> `needs` (C052);
later-shape path seat order -> `mapping` (C050). Each target is listed in the TSV for that sentence.

## Importants, tests changed, mutants and kill result

Kill logs: one `run.log` per mutant under `/scratch/code/shibboleth/pr130-fold-r1-mutants/results/<mutant>/` (nextest
output with the panic text); the per-mutant assertion text is in the second table.

| Important | Test function(s) changed | Mutants named by the report(s) | Kill result on the fold head |
| --- | --- | --- | --- |
| s1 I-1 | w14s2_plan_policy | `s1-total256-false`, `n-total-257` | 2 of 2 killed; logs `results/<mutant>/run.log` |
| s1 I-2 | w14s2_plan_pending_indices | `s1-dupchild-nocheck`, `g-dup-root-child-index`, `s1-dupchild-and-gift` | 3 of 3 killed; logs `results/<mutant>/run.log` |
| s1 I-3 | w14s2_plan_invalid, w14s2_plan_root_hot, w14s2_plan_gift_never | `s1-role-rules-all`, `s1-role-empty-holdings`, `s1-role-root-direct`, `s1-role-cosigner-rootchild`, `s1-role-gift-hotchild`, `s1-role-unlisted-rootchild`, `s1-gift-and-false` | 7 of 7 killed; logs `results/<mutant>/run.log` |
| s2 I-1 | w14s2_plan_catalogue | `cat-swap-OwnerHeir-OwnerHeirTr`, `cat-swap-TwoOfThreeHeir-TwoOfThreeHeirTr`, `cat-swap-ThreeOfFiveTwoHeirs-ThreeOfFiveTwoHeirsTr`, `cat-swap-Gift-GiftTr`, `cat-swap-GiftSolo-GiftSoloTr` | 5 of 5 killed; logs `results/<mutant>/run.log` |
| s2 I-2 | w14s2_plan_gift_never | `h-gift-const-false`, `revocable-opens-nonempty`, `creator-gift-closed`, `gift-nolock`, `gift-subset`, `gift-any-creator` | 6 of 6 killed; logs `results/<mutant>/run.log` |
| s2 I-3 | w14s2_plan_invalid, w14s2_plan_root_hot, w14s2_plan_pending_indices | `g-cosigner-rootchild-ok`, `g-direct-root-ok`, `g-root-masks-overlap-ok`, `g-indep-vs-mask-ok`, `g-rootchild-letter-A-ok`, `g-dup-root-child-index`, `g-rootchild-unlisted-ok`, `g-root-window-upper`, `g-gift-hot-ok`, `g-hot-multi-ok`, `g-hot-letter-collision-ok`, `g-hot-collide-others-ok`, `g-creator-count`, `g-heir-empty-ok`, `g-person-unknown-ok`, `n-total-257`, `n-person-comma-name`, `n-person-colon-name`, `n-person-hash-name`, `n-person-eq-name` | 20 of 20 killed; logs `results/<mutant>/run.log` |
| s2 I-4 | w14s2_plan_timing | `n-accept-tip-always`, `n-accept-tip-never` | 2 of 2 killed; logs `results/<mutant>/run.log` |
| s2 I-5 | w14s2_plan_collaborators, w14s2_plan_people_groups, w14s2_plan_needs, w14s2_plan_mapping | `signs-nothing-empty`, `seat-holders-first-only`, `project-groups-sorted`, `p-seats-unsorted` | 4 of 4 killed; logs `results/<mutant>/run.log` |
| s2 I-6 | w14s2_plan_partial | `c-paths-unavailable-ignored`, `i-no-sort`, `i-sort-index-first`, `l-missing-held-index`, `l-missing-held-field`, `l-seat-group-field`, `l-seat-undeclared-index`, `l-refuge-loc-index0`, `l-refuge-loc-always-id`, `l-refuge-loc-never-id`, `l-template-line`, `l-template-source`, `l-group-origin-field`, `l-dup-id-index`, `l-groups-missing-field`, `n-dupname-after-first` | 16 of 16 killed; logs `results/<mutant>/run.log` |
| s2 I-7 | w14s2_plan_timing | `p-cond-time-false`, `p-cond-time-lt`, `opens-time-ge`, `p-cond-min`, `opens-wait-min`, `opens-wait-seconds-1` | 6 of 6 killed; logs `results/<mutant>/run.log` |
| s2 I-8 | w14s2_plan_collaborators (a); w14s2_plan_invariant_faults + Fault::NoWitness seam (b) | `h-budget-default-huge`, `h-budget-default-small`, `q-count-none-default` | 3 of 3 killed; logs `results/<mutant>/run.log` |

`n-total-257` and `g-dup-root-child-index` count toward both a slice-1 and a slice-2 Important; the patches of slice 1 were
rebuilt as exact-once substitutions (`tools/extra_mutants.py`) and the five section 5 guards are also run one by one.

## Per-mutant kill evidence (assertion text read from the logs)

Each line: failing test, panic site in `w14s2_plan.rs` (the assertion helpers `known`, `invalid`, `incomplete`,
`unavailable`, `invalid_at`, `path_sets` carry a scratch-only `#[track_caller]` so the site is the call site), whether the
site is a line the fold added (`new`) or an existing line (`existing`), and the first line of the panic message.

| Mutant | Important | Failing test, site, assertion text |
| --- | --- | --- |
| `c-paths-unavailable-ignored` | s2 I-6 | `w14s2_plan_invariant_faults` plan_analysis/tests.rs:127:17 (existing) "assertion failed: MissingMapping must withhold aggregate paths"; `w14s2_plan_partial` w14s2_plan.rs:589:5 (new) "assertion failed: expected unavailable NoQualifyingEpoch, got KnownUnderPlan(1)" |
| `cat-swap-Gift-GiftTr` | s2 I-1 | `w14s2_plan_catalogue` w14s2_plan.rs:206:9 (new) "assertion `left == right` failed: Gift -> tr(UNSPENDABLE(liana),{and_v(v:pk(@0),after(1260000)),and_..." |
| `cat-swap-GiftSolo-GiftSoloTr` | s2 I-1 | `w14s2_plan_catalogue` w14s2_plan.rs:206:9 (new) "assertion `left == right` failed: GiftSolo -> tr(UNSPENDABLE(liana),and_v(v:pk(@0),after(1260000)))" |
| `cat-swap-OwnerHeir-OwnerHeirTr` | s2 I-1 | `w14s2_plan_catalogue` w14s2_plan.rs:206:9 (new) "assertion `left == right` failed: OwnerHeir -> tr(UNSPENDABLE(liana),{pk(@0),and_v(v:pk(@1),after(12..." |
| `cat-swap-ThreeOfFiveTwoHeirs-ThreeOfFiveTwoHeirsTr` | s2 I-1 | `w14s2_plan_catalogue` w14s2_plan.rs:206:9 (new) "assertion `left == right` failed: ThreeOfFiveTwoHeirs -> tr(UNSPENDABLE(liana),{thresh(3,pk(@0),s:pk..." |
| `cat-swap-TwoOfThreeHeir-TwoOfThreeHeirTr` | s2 I-1 | `w14s2_plan_catalogue` w14s2_plan.rs:206:9 (new) "assertion `left == right` failed: TwoOfThreeHeir -> tr(UNSPENDABLE(liana),{thresh(2,pk(@0),s:pk(@1),..." |
| `creator-gift-closed` | s2 I-2 | `w14s2_plan_gift_never` w14s2_plan.rs:1328:5 (new) "assertion `left == right` failed: KnownUnderPlan(false)" |
| `g-cosigner-rootchild-ok` | s2 I-3 | `w14s2_plan_root_hot` w14s2_plan.rs:1611:13 (new) "assertion failed: expected invalid InvalidRoot, got KnownUnderPlan(Regrow { path: 1, roots: [PlanRoo..." |
| `g-creator-count` | s2 I-3 | `w14s2_plan_invalid` plan_analysis/graph.rs:475:10 (existing) "checked creator" |
| `g-direct-root-ok` | s2 I-3 | `w14s2_plan_invalid` w14s2_plan.rs:1039:5 (new) "assertion failed: expected invalid InvalidRoot, got KnownUnderPlan(Regrow { path: 1, roots: [PlanRoo..." |
| `g-dup-root-child-index` | s1 I-2, s2 I-3 | `w14s2_plan_pending_indices` w14s2_plan.rs:1844:5 (new) "assertion failed: expected invalid InvalidRoot at groups.origin[1], got KnownUnderPlan(Regrow { path..." |
| `g-gift-hot-ok` | s2 I-3 | `w14s2_plan_root_hot` w14s2_plan.rs:1651:5 (new) "assertion failed: expected invalid InvalidHot, got KnownUnderPlan(Regrow { path: 1, roots: [PlanRoot..." |
| `g-heir-empty-ok` | s2 I-3 | `w14s2_plan_invalid` w14s2_plan.rs:995:9 (new) "assertion failed: expected invalid InvalidPeople, got KnownUnderPlan(Holds)" |
| `g-hot-collide-others-ok` | s2 I-3 | `w14s2_plan_root_hot` w14s2_plan.rs:1715:5 (new) "assertion failed: expected invalid InvalidHot, got KnownUnderPlan(Regrow { path: 1, roots: [PlanRoot..." |
| `g-hot-letter-collision-ok` | s2 I-3 | `w14s2_plan_root_hot` w14s2_plan.rs:1720:5 (new) "assertion failed: expected invalid InvalidHot, got KnownUnderPlan(Holds)" |
| `g-hot-multi-ok` | s2 I-3 | `w14s2_plan_root_hot` w14s2_plan.rs:1707:5 (new) "assertion failed: expected invalid InvalidHot, got KnownUnderPlan(Holds)" |
| `g-indep-vs-mask-ok` | s2 I-3 | `w14s2_plan_pending_indices` w14s2_plan.rs:1902:13 (new) "assertion failed: expected invalid InvalidRoot, got KnownUnderPlan(Holds)" |
| `g-person-unknown-ok` | s2 I-3 | `w14s2_plan_invalid` w14s2_plan.rs:1017:5 (new) "assertion failed: expected invalid InvalidPeople, got KnownUnderPlan(Holds)" |
| `g-root-masks-overlap-ok` | s2 I-3 | `w14s2_plan_pending_indices` w14s2_plan.rs:1886:13 (new) "assertion failed: expected invalid InvalidRoot, got KnownUnderPlan(Regrow { path: 1, roots: [PlanRoo..." |
| `g-root-window-upper` | s2 I-3 | `w14s2_plan_pending_indices` w14s2_plan.rs:1866:13 (new) "278219: Invalid([PlanIssue { code: InvalidRoot, refuge: None, field: "groups.origin", input_index: S..." |
| `g-rootchild-letter-A-ok` | s2 I-3 | `w14s2_plan_pending_indices` w14s2_plan.rs:1916:13 (new) "assertion failed: expected invalid InvalidRoot, got KnownUnderPlan(Regrow { path: 1, roots: [PlanRoo..." |
| `g-rootchild-unlisted-ok` | s2 I-3 | `w14s2_plan_root_hot` w14s2_plan.rs:1629:5 (new) "assertion failed: expected invalid InvalidRoot at groups.origin[1], got KnownUnderPlan(Regrow { path..." |
| `gift-any-creator` | s2 I-2 | `w14s2_plan_gift_never` w14s2_plan.rs:1306:5 (new) "assertion `left == right` failed: KnownUnderPlan(true)" |
| `gift-nolock` | s2 I-2 | `w14s2_plan_gift_never` w14s2_plan.rs:1288:5 (new) "assertion `left == right` failed: KnownUnderPlan(true)" |
| `gift-subset` | s2 I-2 | `w14s2_plan_gift_never` w14s2_plan.rs:1276:5 (new) "assertion `left == right` failed: KnownUnderPlan(false)" |
| `h-budget-default-huge` | s2 I-8 | `w14s2_plan_collaborators` w14s2_plan.rs:2523:18 (new) "KnownUnderPlan(With([PlanId(309), PlanId(310), PlanId(311), PlanId(312), PlanId(313), PlanId(314), P..." |
| `h-budget-default-small` | s2 I-8 | `w14s2_plan_collaborators` w14s2_plan.rs:2506:5 (new) "assertion `left == right` failed" |
| `h-gift-const-false` | s2 I-2 | `w14s2_plan_gift_never` w14s2_plan.rs:1261:5 (new) "assertion `left == right` failed: KnownUnderPlan(false)" |
| `i-no-sort` | s2 I-6 | `w14s2_plan_partial` w14s2_plan.rs:606:13 (new) "assertion `left == right` failed: [PlanIssue { code: InvalidTemplate, refuge: Some(PlanId(1000)), fi..." |
| `i-sort-index-first` | s2 I-6 | `w14s2_plan_partial` w14s2_plan.rs:624:13 (new) "[PlanIssue { code: InvalidGroups, refuge: None, field: "roles.held_groups", input_index: Some(0), so..." |
| `l-dup-id-index` | s2 I-6 | `w14s2_plan_partial` w14s2_plan.rs:690:38 (new) "[PlanIssue { code: DuplicateId, refuge: None, field: "refuges.id", input_index: Some(0), source: Non..." |
| `l-group-origin-field` | s2 I-6 | `w14s2_plan_partial` w14s2_plan.rs:721:42 (new) "[PlanIssue { code: UnsupportedDependency, refuge: None, field: "groups", input_index: Some(1), sourc..."; `w14s2_plan_pending_indices` w14s2_plan.rs:1844:5 (new) "assertion failed: expected invalid InvalidRoot at groups.origin[1], got Invalid([PlanIssue { code: I..." |
| `l-groups-missing-field` | s2 I-6 | `w14s2_plan_partial` w14s2_plan.rs:735:41 (new) "[PlanIssue { code: Missing, refuge: None, field: "people", input_index: None, source: None, line: No..." |
| `l-missing-held-field` | s2 I-6 | `w14s2_plan_partial` w14s2_plan.rs:634:41 (new) "[PlanIssue { code: Missing, refuge: None, field: "roles", input_index: Some(3), source: None, line: ..." |
| `l-missing-held-index` | s2 I-6 | `w14s2_plan_partial` w14s2_plan.rs:634:41 (new) "[PlanIssue { code: Missing, refuge: None, field: "roles.held_groups", input_index: Some(0), source: ..." |
| `l-refuge-loc-always-id` | s2 I-6 | `w14s2_plan_partial` w14s2_plan.rs:706:38 (new) "[PlanIssue { code: InvalidTemplate, refuge: Some(PlanId(1000)), field: "refuges.template", input_ind..." |
| `l-refuge-loc-index0` | s2 I-6 | `w14s2_plan_partial` w14s2_plan.rs:672:38 (new) "[PlanIssue { code: InvalidTemplate, refuge: Some(PlanId(1001)), field: "refuges.template", input_ind..." |
| `l-refuge-loc-never-id` | s2 I-6 | `w14s2_plan_partial` w14s2_plan.rs:672:38 (new) "[PlanIssue { code: InvalidTemplate, refuge: None, field: "refuges.template", input_index: Some(1), s..." |
| `l-seat-group-field` | s2 I-6 | `w14s2_plan_partial` w14s2_plan.rs:646:41 (new) "[PlanIssue { code: Missing, refuge: None, field: "seats", input_index: Some(1), source: None, line: ..." |
| `l-seat-undeclared-index` | s2 I-6 | `w14s2_plan_partial` w14s2_plan.rs:658:38 (new) "[PlanIssue { code: InvalidGroups, refuge: None, field: "seats.group", input_index: None, source: Non..." |
| `l-template-line` | s2 I-6 | `w14s2_plan_partial` w14s2_plan.rs:672:38 (new) "[PlanIssue { code: InvalidTemplate, refuge: Some(PlanId(1001)), field: "refuges.template", input_ind..." |
| `l-template-source` | s2 I-6 | `w14s2_plan_partial` w14s2_plan.rs:672:38 (new) "[PlanIssue { code: InvalidTemplate, refuge: Some(PlanId(1001)), field: "refuges.template", input_ind..." |
| `n-accept-tip-always` | s2 I-4 | `w14s2_plan_timing` w14s2_plan.rs:2146:5 (new) "assertion failed: expected invalid InvalidTip, got KnownUnderPlan(PlanTip { id: PlanId(900), height:..." |
| `n-accept-tip-never` | s2 I-4 | `w14s2_plan_timing` w14s2_plan.rs:2152:5 (new) "Invalid([PlanIssue { code: InvalidTip, refuge: None, field: "tip", input_index: None, source: None, ..." |
| `n-dupname-after-first` | s2 I-6 | `w14s2_plan_partial` w14s2_plan.rs:756:18 (new) "KnownUnderPlan(PlanNormalizedRefuge { id: PlanId(1001), shape: 1, name: Some("Family"), template: "w..." |
| `n-person-colon-name` | s2 I-3 | `w14s2_plan_invalid` w14s2_plan.rs:1029:9 (new) "assertion failed: expected invalid InvalidPeople, got KnownUnderPlan(1)" |
| `n-person-comma-name` | s2 I-3 | `w14s2_plan_invalid` w14s2_plan.rs:1029:9 (new) "assertion failed: expected invalid InvalidPeople, got KnownUnderPlan(1)" |
| `n-person-eq-name` | s2 I-3 | `w14s2_plan_invalid` w14s2_plan.rs:1029:9 (new) "assertion failed: expected invalid InvalidPeople, got KnownUnderPlan(1)" |
| `n-person-hash-name` | s2 I-3 | `w14s2_plan_invalid` w14s2_plan.rs:1029:9 (new) "assertion failed: expected invalid InvalidPeople, got KnownUnderPlan(1)" |
| `n-total-257` | s1 I-1, s2 I-3 | `w14s2_plan_policy` w14s2_plan.rs:2873:5 (new) "assertion failed: expected invalid InvalidPolicy, got KnownUnderPlan(PlanLayout { base: 0, room: Pla..." |
| `opens-time-ge` | s2 I-7 | `w14s2_plan_timing` w14s2_plan.rs:2186:5 (new) "[TimeLock("2027-01-15")]" |
| `opens-wait-min` | s2 I-7 | `w14s2_plan_timing` w14s2_plan.rs:2204:5 (new) "assertion `left == right` failed" |
| `opens-wait-seconds-1` | s2 I-7 | `w14s2_plan_timing` w14s2_plan.rs:2214:42 (new) "less than 1 hour" |
| `p-cond-min` | s2 I-7 | `w14s2_plan_timing` w14s2_plan.rs:2203:5 (new) "assertion `left == right` failed" |
| `p-cond-time-false` | s2 I-7 | `w14s2_plan_timing` w14s2_plan.rs:2178:5 (new) "assertion `left == right` failed: PlanPath { number: 1, seats: [PlanId(100)], quorum: 1, who: Alone,..." |
| `p-cond-time-lt` | s2 I-7 | `w14s2_plan_timing` w14s2_plan.rs:2178:5 (new) "assertion `left == right` failed: PlanPath { number: 1, seats: [PlanId(100)], quorum: 1, who: Alone,..." |
| `p-seats-unsorted` | s2 I-5 | `w14s2_plan_mapping` w14s2_plan.rs:331:5 (new) "assertion `left == right` failed" |
| `project-groups-sorted` | s2 I-5 | `w14s2_plan_needs` w14s2_plan.rs:2731:5 (new) "assertion `left == right` failed" |
| `revocable-opens-nonempty` | s2 I-2 | `w14s2_plan_gift_never` w14s2_plan.rs:1288:5 (new) "assertion `left == right` failed: KnownUnderPlan(true)" |
| `seat-holders-first-only` | s2 I-5 | `w14s2_plan_people_groups` w14s2_plan.rs:455:5 (new) "assertion `left == right` failed" |
| `signs-nothing-empty` | s2 I-5 | `w14s2_plan_collaborators` w14s2_plan.rs:2490:5 (new) "bob holds no seat of refuge 1: PlanAloneRow { person: PlanId(301), signs_nothing: false, cells: [Kno..." |
| `q-count-none-default` | s2 I-8 | `w14s2_plan_invariant_faults` plan_analysis/tests.rs:121:17 (existing) "assertion failed: NoWitness must withhold paths: KnownUnderPlan([PlanPath { number: 1, seats: [PlanI..." |
| `s1-total256-false` | s1 I-1 | `w14s2_plan_policy` w14s2_plan.rs:2873:5 (new) "assertion failed: expected invalid InvalidPolicy, got KnownUnderPlan(PlanLayout { base: 0, room: Pla..." |
| `s1-dupchild-nocheck` | s1 I-2 | `w14s2_plan_pending_indices` w14s2_plan.rs:1844:5 (new) "assertion failed: expected invalid InvalidRoot at groups.origin[1], got KnownUnderPlan(Regrow { path..." |
| `s1-gift-and-false` | s1 I-3 | `w14s2_plan_gift_never` w14s2_plan.rs:1261:5 (new) "assertion `left == right` failed: KnownUnderPlan(false)" |
| `s1-role-empty-holdings` | s1 I-3 | `w14s2_plan_invalid` w14s2_plan.rs:995:9 (new) "assertion failed: expected invalid InvalidPeople, got KnownUnderPlan(Holds)" |
| `s1-role-root-direct` | s1 I-3 | `w14s2_plan_invalid` w14s2_plan.rs:1039:5 (new) "assertion failed: expected invalid InvalidRoot, got KnownUnderPlan(Regrow { path: 1, roots: [PlanRoo..." |
| `s1-role-cosigner-rootchild` | s1 I-3 | `w14s2_plan_root_hot` w14s2_plan.rs:1611:13 (new) "assertion failed: expected invalid InvalidRoot, got KnownUnderPlan(Regrow { path: 1, roots: [PlanRoo..." |
| `s1-role-gift-hotchild` | s1 I-3 | `w14s2_plan_root_hot` w14s2_plan.rs:1651:5 (new) "assertion failed: expected invalid InvalidHot, got KnownUnderPlan(Regrow { path: 1, roots: [PlanRoot..." |
| `s1-role-unlisted-rootchild` | s1 I-3 | `w14s2_plan_root_hot` w14s2_plan.rs:1629:5 (new) "assertion failed: expected invalid InvalidRoot at groups.origin[1], got KnownUnderPlan(Regrow { path..." |
| `s1-role-rules-all` | s1 I-3 | `w14s2_plan_root_hot` w14s2_plan.rs:1611:13 (new) "assertion failed: expected invalid InvalidRoot, got KnownUnderPlan(Regrow { path: 1, roots: [PlanRoo..."; `w14s2_plan_invalid` w14s2_plan.rs:995:9 (new) "assertion failed: expected invalid InvalidPeople, got KnownUnderPlan(Holds)" |
| `s1-dupchild-and-gift` | s1 I-2 | `w14s2_plan_gift_never` w14s2_plan.rs:1261:5 (new) "assertion `left == right` failed: KnownUnderPlan(false)"; `w14s2_plan_pending_indices` w14s2_plan.rs:1844:5 (new) "assertion failed: expected invalid InvalidRoot at groups.origin[1], got KnownUnderPlan(Regrow { path..." |

Exceptions to "killed at a line the fold added":
- `g-creator-count` (s2 I-3): killed through the production `.expect("checked creator")` (graph.rs:475). The new
  missing-creator case in `w14s2_plan_invalid` (w14s2_plan.rs:1005, found by a `RUST_BACKTRACE=1` rerun,
  `results/g-creator-count/run.log`) is the only input with no creator and no other refusal; the old suite never reaches it.
- `q-count-none-default` (s2 I-8b): killed by the existing loop assertion `NoWitness must withhold paths`
  (`plan_analysis/tests.rs`:121), which only runs because the fold added `Fault::NoWitness` to the list (line 112).

## Method and anything the controller should know

- Scratch copies: `git archive` of the fold head into `/scratch/code/shibboleth/pr130-fold-r1-mutants/{base,lane1..6}`, each lane
  with its own `CARGO_TARGET_DIR` (`target1..6`), Rust 1.85.0 first on PATH, `--locked --offline`, default profiles (no
  `--release`, debug assertions kept). No copy, target dir or worktree is under `/tmp`. Scratch-only changes in the lanes: a `[[test]] name = "w14s2"`
  entry (the reviewers' device, so a mutant rebuilds only the lib and two small test crates) and same-line
  `#[track_caller]` on the six assertion helpers (no line shifts; pass/fail unchanged). The product worktree has neither.
- Each mutant: one exact-once substitution (anchor count asserted), then `cargo nextest run -p mr-codec --lib --test w14s2`
  with the 22-name filter from `inventory.py --phase implementation --filter` (public and private codec tests; the 23rd,
  `plan_analysis_cli_parity`, is in mr-cli and runs in the gate), then the file is restored. Mutant list: `tools/names.txt`;
  definitions: the reviewers' `mutants/*.py` plus `tools/extra_mutants.py`; harness `tools/mutate.py`; table `tools/analyze.py`.
- Reruns, so no result is contaminated: a first pass without `#[track_caller]` was stopped and discarded (it is kept as
  `results-pass1-no-trackcaller`); five mutants hit a transient linker error after that stop and were rerun clean
  (`results-link-errors`); `c-paths-unavailable-ignored` ran first on a lane whose baseline had not built, so it was
  rerun after a clean lane baseline. Final state: every lane's `crates/mr-codec/src` equals `base`; unmutated baseline 22 of 22
  on all six lanes.
- Finding for the controller: `c-paths-unavailable-ignored` is also killed by the existing private
  `w14s2_plan_invariant_faults` (plan_analysis/tests.rs:127, "must withhold aggregate paths"). The reviewer listed it
  as surviving because its harness ran that mutant against the public tests only. The new `partial` case still adds the
  public-API kill the spec sentence (C040) needs.
- The cargo-mutants gate that runs separately on the pre-fold head was left alone and kept running throughout.

## Gate summary

Logs: `/scratch/code/shibboleth/mr-w14s2-plan-analysis-build/target/w14s2-plan-gate-fold-r1/` (status.tsv, one log per step, `full-linux/nextest.log`, `full-linux.out`, `step2-summary.txt`).

1. `bash scripts/gate-w14s2-plan.sh implementation design/agent-reports/w14-stage2-plan-implementation-evidence/receipt.json`
   with `GATE_LOG_DIR` = the path above: toolchain, inventory, inventory-selftests, evidence-selftests, spec-bindings,
   trace-legs, preserved-compiled, compiled, outcomes (**23 tests run: 23 passed**), signature: PASS.
   **evidence: FAIL, `FAIL: runtime inputs changed since evidence`, nothing else in `evidence.log`.** The receipt pins
   hashes of every file under `crates/` and the fold edits three of them. The receipt was not edited or regenerated.
2. By hand, same environment as the wrapper: `GATE_STEPS=1,2,4,5,6,7,8,9,13,14,15 scripts/plan-gate-w14-stage2.sh`:
   **RESULT: PASS** (step 2: 4499 tests run, 4499 passed, 34 skipped; step 4 doc tests 3; steps 5 fmt, 6 clippy, 7 doc,
   8 vendor-freshness, 9 trace/quote and printed-command checks, 13, 14 toolkit manual lint, 15 regtest 31 passed).
   Then `inventory.py --preserved-run-log ... --preserved-exit-code 0`: 127 of 127 preserved tests passed. Then
   `git diff --check`: empty.
3. `python3 scripts/trace-quote-check.py`: exit 0 (0 new, 189 allowlisted, 0 stale, 0 unparsed). The 18 W14S2PLAN TRACE
   rows by exact name (`-E test(/(^|::)(...)$/)`): **18 matched, 18 passed** (`/scratch/code/shibboleth/mr-w14s2-plan-analysis-build/target/w14s2-plan-gate-fold-r1/trace-rows.log`).
4. Unmutated fold head in the pristine scratch copy `base/` (mr-codec lib + codec_tests + mr-cli cli_tests, the
   23-name filter): Summary [   9.984s] 23 tests run: 23 passed, 4449 skipped; exit 0 (`/scratch/code/shibboleth/pr130-fold-r1-mutants/logs/baseline-fold-head-23.log`).

## STOPs

None. No probe expectation failed on the unmodified head; no correction needed a production change beyond the
permitted `cfg(test)` seam; no case lacked a coverage-map target.
