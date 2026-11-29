r1: 0C/8I/4M/2N

# W-14 public-plan implementation, whole-diff review R1, slice s2 (tests that can fail)

Reviewer: independent Claude read (model line overridden by the parent: not Sol).
Frozen head `f133867225fd0fb0f86e927fded5f1a3a557438c` (`git rev-parse HEAD` verified, worktree clean before
this report; branch `build/w14-stage2-plan-analysis`, accepted plan base `11b851a6`). Platform CI 41231570662 and TRACE
41231570701 are completed/success on this head (parent-verified, not re-checked). Nothing in the reviewed tree was edited;
this report and `design/agent-reports/whole-diff-w14-stage2-plan-r1-s2-probes/` are the only new files, uncommitted.
During the review the branch HEAD advanced to `d3af9bd8` (the parent's docs-only commit of the other slice's report; I did not read it);
`git diff f1338672 HEAD -- crates Cargo.toml Cargo.lock vendor` is empty, so every finding applies to both.

## Answer to the slice question

**Outcome: the production code is right on everything I probed, but the reviewed tests do not prove it.**
No Critical and no production defect found within the cases probed: 38 reviewer probes written from the spec (all pass on the unmodified head)
exercise every rule below, and the actual-route extraction reads as behaviour-preserving. But 190 hand-built source
substitutions (198 runs, eight re-run against the whole codec suite) show that for eight themes the 19 `w14s2_plan_*` public tests, the 3 private tests and (for shared helpers)
the other 1,220 codec tests all stay green when a spec rule is deleted or broken. Per the 2026-10-31 rule a survivor
that removes a spec rule or TRACE-row behaviour is at least Important. Every Important below has a named probe test that
passes on the head and fails on the mutants; those probes are the exact corrections.

Every new test is alive: each of the 19 public and 3 private tests fails under at least one mutant that breaks the
behaviour it names (table at the end). The parent's eight accepted mutants all reproduce in my harness and fail the
intended test only (`parent-*` rows), so those eight are sound.

## Evidence base (executed, not read)

Own scratch copies of `git archive HEAD` (seven lanes, each its own `CARGO_TARGET_DIR`, none shared with the parent),
Rust 1.85.0 on PATH, `cargo nextest run --locked --offline`, default profiles (opt-level 2, debug assertions kept, no
`--release`). A mutant is one exact-once text substitution, run, then restored; killed means a test FAILS; 0 of the
198 runs hit a compile error. First batch ran the real `codec_tests` binary; later batches ran a byte-identical copy of
`w14s2_plan.rs` (sha256 `b31601df…6e8b`, equal to the worktree) as its own small test target, so rebuilds stayed cheap.
Raw commands, harness, all mutant definitions (`mutants/*.py`), probes (`probes/r1s2_probe.rs`), per-mutant patch and gzip
logs (`results/<name>/`), the classification (`results/killmap2.txt`) are in the probes folder; `commands.txt` lists them.

Result classes over the 198 runs (`results/killmap2.txt`): KILLED 98, PROBE-ONLY 61 (survive the reviewed suite, die only to
a reviewer probe), SURVIVED 39 (neither: 17 M-1, 1 I-8b, 8 M-2, 2 M-3, 11 N-2).

Already filed, not re-reported: CountingUnavailable never emitted; three new `.expect` sites in `kits/refuges.rs`;
`pending()` scaffold; duplicate union test and scans; room>255 pre-check wording; four `normalize.rs` messages with
numbers glued to words; phase-close commit lacks the TRACE matched count.

## Important findings

Format per finding: scenario, location, expected/actual, then the exact correction (probe fn in
`probes/r1s2_probe.rs`, to be added to the named row's test; line numbers are in that file).

### I-1. Catalogue identity is unpinned for five of ten choices (`w14s2_plan_catalogue`)
Scenario: swap the index of any wsh/Tr pair in `plan_analysis/normalize.rs::template_text` (line 119), for example
`OwnerHeir => 1, OwnerHeirTr => 0`. Expected: `OwnerHeirTr` returns the `tr(...)` preset (spec §3 "Catalogue enum maps
one-to-one to current TEMPLATE_PRESETS in its listed order"; TRACE catalogue row "All ten catalogue choices"). Actual: all
19 tests pass. The test (`w14s2_plan.rs:141-195`) pins only seat sets and quorums, which are identical inside each wsh/Tr
pair, and no other test uses a Tr preset. Mutants `cat-swap-{OwnerHeir,TwoOfThreeHeir,ThreeOfFiveTwoHeirs,Gift,GiftSolo}-*Tr`
all PROBE-ONLY. (The OwnerHeir/Gift swap is correctly killed by `timing` and `actual_parity`.)
Correction: in the catalogue loop add an independent `is_tr` column and
`assert_eq!(known(&result.refuges[0].normalized).template.starts_with("tr("), is_tr, "{preset:?}")`
(`probe_catalogue_wrapper_identity`, line 584; `probe_catalogue_owner_heir_vs_gift_locks`, line 596).

### I-2. `revocable_gift` is never asserted known-true; its predicate and plan wiring are unpinned
Scenario: `holders.rs:231` wires `spending::revocable_gift(keys, paths.opens.is_empty(), creator.closed, graph.gift)`.
Expected (spec §6): full-path containment, lockless creator path, gift holder on some path, independent of quorum. Actual:
the only assertions on the fact are `KnownUnderPlan(false)` (`w14s2_plan.rs:846`, `2307`), Incomplete (`866`) and
Invalid (`1068`). Mutants that survive the reviewed suite: `h-gift-const-false` (fact always false),
`revocable-opens-nonempty` (locked paths count as open), `creator-gift-closed` (uses `creator.direct`, ignoring root-made
seats), and in the shared helper `gift-nolock`, `gift-subset`, `gift-any-creator` (the last three also survive the other
1,220 codec tests; mr-cli not run). A GUI that always says "not revocable" would pass.
Correction: `probe_revocable_gift_positive` (280), `..._gift_holds_part_of_path` (289), `..._negative_locked_creator_path`
(297), `..._negative_creator_holds_only_part` (307), `probe_revocable_gift_uses_creator_root_closure` (760): five rows,
one `true` case per branch of the predicate. Add them to `gift_never`.

### I-3. Refusal rules of "Contradictory declarations are invalid" are unproven (`invalid`, `root_hot`, `pending_indices`)
Scenario: delete any one check in `graph.rs`/`normalize.rs`; the contradictory plan is then accepted as known. All of the
following survive 19/19 and die only to a named probe (probe line in parentheses):
- InvalidRoot: cosigner holds a root child (`graph.rs:397`; 457); a role directly holds a Root (389; 464); two roots claim one
  letter (157; 431); an independent group reuses a root-made letter (254; 439); root child letter `A` (145; 471); two child
  groups claim one deterministic (root, index) with different letters (167; 419); root-made seat listed by no role (437;
  575); index window upper edge: 278,219 is a valid index and `g-root-window-upper` rejects it (478).
- InvalidHot: a Gift role holds the hot child (406; 449); two hot children (271; 513); hot letter equal to a non-parent
  occupied letter or to an unseated parent's letter (234; 555).
- InvalidPeople: missing creator is hidden by the orphan-person check, so `invalid` case 2 passes for the wrong reason
  (`g-creator-count` survives; 331; 547); Heir/Gift/Cosigner with empty holdings (373; 535); role naming an undeclared
  person (340; 750).
- Policy/names: shapes plus room above 256 with room ≤ 255 (`normalize.rs:670`; 711); person-name characters `, : # =`
  (only whitespace tested; 702).
Correction: add the listed probes to `invalid`, `root_hot` and `pending_indices` (each is a 5-15 line fixture with a valid
control where needed). Each passes on the head.

### I-4. `accept_tip` consent is inert in every test
Scenario: `normalize.rs:435` `v.apply(p.accept_tip)`. Mutants `n-accept-tip-always` (`apply(true)`) and `n-accept-tip-never`
(`apply(false)`) both survive. Signet and Testnet never yield a Refuse verdict (`tip.rs` enforces only on Main), and the
tests use only those networks, so the spec's named wrong implementation "treat accept_tip as unconditional approval"
(timing plan leg, §3 tip) cannot fail. Correction: `probe_main_tip_refusal_needs_accept` (326): Main, height 900,000,
median time 1,766,851,767 (200 days off the 840,000 anchor): InvalidTip without consent, Known plus notes with consent;
a tip below the anchor stays InvalidTip even with consent.

### I-5. Holder and path attribution distinctions are not pinned
Scenario and survivors (each PROBE-ONLY): `signs-nothing-empty` (`holders.rs:133`, a person holding only another refuge's
seat must read `signs_nothing=true` with empty cells, spec §6; probe 347); `seat-holders-first-only` (SeatView must keep
all (person, role) matches in role order; probe 364); `project-groups-sorted` (Needs `held_groups` must be in first
retained-seat order, but every fixture has group IDs rising with seat number so ID order cannot be told apart; probe 376);
`p-seats-unsorted` (PlanPath.seats ascending stored seat for a multi-key path in a later shape, where local ≠ stored; every
existing multi-key path is in shape 0 or identity-mapped; probe 774). Correction: add the four probes to `gift_never`/
`collaborators`, `people_groups`, `needs` and `mapping` respectively.

### I-6. Status and diagnostic contract: silent omission, ordering and locations
(a) `c-paths-unavailable-ignored` (delete `aggregate.add_fact(&refuge.paths)`, `paths.rs:265`) leaves `counts.paths` Known
as a sum that omits an unavailable refuge, exactly what spec §4 forbids; no test asserts `counts.paths` for a plan with an
unavailable refuge (probe 605). (b) `i-no-sort` and `i-sort-index-first`: spec §2 "order by request field declaration order,
list index, then discovery order" is untested because the one ordering fixture already lists issues in discovery order
(probe 722 uses tip/policy/refuges and groups[1] vs roles[0]). (c) Locations are a machine predicate (spec §2) yet only
four assertions read them: 13 location mutants survive (`l-missing-held-index`, `l-missing-held-field`,
`l-seat-group-field`, `l-seat-undeclared-index`, `l-refuge-loc-index0`, `-always-id`, `-never-id`, `l-template-line`,
`l-template-source`, `l-group-origin-field`, `l-dup-id-index`, `l-groups-missing-field`, `n-dupname-after-first`).
Correction: `probe_counts_paths_never_omits_an_unavailable_refuge`, `probe_issue_order_follows_request_field_order_then_index`,
`probe_issue_locations` (628).

### I-7. Timing conditions and Opens: four spec behaviours unpinned (`w14s2_plan_timing`)
Survivors (PROBE-ONLY): `p-cond-time-false`/`p-cond-time-lt` (a time lock equal to the tip's median time must read
`reached: true` and vanish from Opens; only height locks are tested); `p-cond-min` (conditions keep the strongest, i.e.
largest, lock of each kind; no fixture has two same-kind locks); `opens-wait-min` (Opens shows the larger converted wait);
`opens-wait-seconds-1` (time wait displays ×512 seconds: 512 s and 1 s both print "less than 1 hour", so the existing
fixture cannot tell). Correction: `probe_time_lock_reached_at_tip_time` (405), `probe_two_waits_use_larger_wait_in_opens`
(391), `probe_time_wait_opens_display_uses_decoded_seconds` (783: `older(4194324)` = 10,240 s).

### I-8. Private seams do not reach two spec obligations
(a) Default budget: every private budget run passes `Options.budget = Some(n)`; the production fallback
`holders.rs:28` `PLAN_COLLABORATOR_STEPS` is never exercised with a search. `h-budget-default-huge` (`u32::MAX`) and
`-small` (100) both survive all 22 tests. Spec §6 "allow at most 65536 candidate subsets per cell". Correction:
`probe_default_collaborator_budget_exact_at_65536_and_exhausted_beyond` (815): the private 18-person fixture through the public
API, 0.1 s: With at candidate 65,536; Unavailable(CollaboratorLimit) when the answer is candidate 89,845.
(b) Ok(None) witness: `Fault::Counting` injects only `Err(Limit)`. Restoring the forbidden §8.3 fallback
(`.unwrap_or(path.keys.len())` on `Ok(None)`, `q-count-none-default`) survives. Correction (prototype in
`probes/seam-nowitness.patch`, 4 lines): add `Fault::NoWitness` returning `Ok(None)` and list it in
`w14s2_plan_invariant_faults`; on the head the 3 private tests pass, and with the seam the mutant fails
`w14s2_plan_invariant_faults` (`results/seam-q-count-none-default`).

## Minor (later ownership)

M-1. Seventeen private-seam survivors are unreachable or redundant, not hidden rules: prerequisite clauses `q-axis`,
`q-rows`, `q-slotcount`, `q-map-contains`, `q-map-dup-stored`, `q-map-ids-unique`, `q-map-stored-unique` have no fault at all;
`q-map-len`/`q-map-contig` and `q-tree-eq-walk`/`q-tree-eq-evwalk`/`q-idlimit` cover for each other (each removable alone); `q-enum-other-err`,
`q-lock-domain`; holders-phase `r-holder-count-default`, `r-needs-count-default`, `r-union-count-default` (§8.4 translations
that the proof makes unreachable; a seam is the only way to test them). Likelihood: fails closed, needs impossible input.
M-2. Shared extraction helpers survive all 1,220 other codec tests: `project-letters-skip-root`, `opens-wait-min`,
`opens-wait-seconds-1`, `project-groups-sorted`, `gift-*`. The mr-cli suite (root and gift text) may kill some; I did not run
it. Owner-suite item, but worth one run before acceptance.
M-3. `c-refuges-count-valid-only` (counts.refuges for nine refuges not asserted) and `p-number-0` (only the mr-cli
`plan_analysis_cli_parity` asserts `PlanPath.number`; statically covered, not executed).
M-4. The fourth hot-refusal fixture (`thresh(2,pk(@0),a:or_d(pk(@2),pk(@1)),s:pk(@3))`) fails `hot_seat_test` rule 2, the same rule
as the first (root-only multisig); rules are 2, 3, 4, 2 (executed, `probe_print_hot_refusal_causes`). "Threshold-hidden branch"
is therefore not a distinct rule; no defect.

## Nit

N-1. RED evidence (`w14-stage2-plan-public-red-authoring/assertions.json`) records only the first assertion of each test failing
against the scaffold; it shows RED, not that later assertions can fail (this report's mutants do that).
N-2. Eleven survivors are equivalent or redundant and are listed for the record: `regrow-allow-empty` (a path has keys),
`g-dup-hot-index` (one hot child max), `h-creator-roots-empty-ok`, `h-union-check-removed` (the shared search repeats it),
`i-no-dedup` (`add` dedups), `n-anchor-h-incl`, `n-delta-{blocks,seconds}-zero-ok` (evaluator re-checks),
`g-rootchild-index-lower`, `r-cross-limit-off`, `p-no-prereq-unique` (private faults kill it).

## Examined and sound

Production: the `kits/refuges.rs` extraction (`held_by`, `seats_of`, `creator_verdict`, `reason_parts`, `fewest_others`,
`revocable_gift`, `View::local`/`card` versus `Signs`) is equivalent to the base text; `min_signers_within` keeps its lossy
contract; `writer_epoch_check`, `writer_structure`, `parse_rows_text`, `later_template_text`, `extend_first_numbering` keep
order and message text; no `mr-cli/src` file and no printed string changed, so no advice or command changed (nothing to run).
All existing test files are untouched except additive `all.rs` (+2) and `api_parity.rs` (+174). Route proof: by reading,
the claim that the signing recurrence's states are bounded by the collapsed walker holds (`signs` keys states by lock-ID set
under fresh unique IDs; every `signs` count is at most the walker's); I did not fuzz it. Boundary mutants `r-alt-limit-off`,
`r-counting-limit-gt`, `r-cross-limit-ge` die to `w14s2_plan_counting_boundaries`. The budget off-by-ones `r-budget-gt`,
`r-budget-after` die to `w14s2_plan_collaborator_budget`.

## Every new test can fail (suite-killing mutants, intended cause)

| test | killed by (cause) |
|---|---|
| catalogue | `n-base-no-accum`, `n-total-no-room` (layout S+16), `n-custom-default-delta`, `p-fewest-keylen` (quorum) |
| mapping | `n-later-typed-as-local`, `c-mapping-sort-typed`, `n-mapping-nosort` |
| people_groups | `c-groups-by-letter`, `c-people-count-roles` |
| partial | `i-rank-*`, `i-field-order-rev`, `n-ctx-nonfirst-ok`, `l-detail-propagation`, `i-add-no-dedup` |
| invalid | `g-creator-count-two`, `g-held-dup-ok`, `g-helper-holds-ok`, `g-second-creator-role-ok`, `n-shapes-7/9`, `n-person-dupname-ok` |
| holds_not_alone | `collab-size-desc` |
| gift_never | `signs-nothing-cells`, `h-gift-const-true` |
| regrow | `creator-holds-closed`, `regrow-any-seat`, `creator-regrow-path-number`, `parent-regrow-first-nonempty` |
| root_hot | `closed-all-people`, `hot-parent-grant-off`, `graph-hot-{parent,child}-only`, `alone-no-disjoint-never` |
| pending_indices | `g-hot-index-16-ok`, `g-root-window-lower`, `parent-root-child-index-only`, `project-groups-dup` |
| timing | `opens-reached-ge`, `p-cond-height-lt`, `p-cond-wait-sec-1`, `n-lead-143`, `n-notes-dropped` |
| no_epoch | `parent-no-epoch-zero` |
| limits | `parent-quorum-all-seats`, `p-fewest-keylen` |
| invariants | `c-mapping-sort-typed`, `n-mapping-nosort` |
| collaborators | `collab-size-desc`, `signs-nothing-cells` |
| needs | `witness-desc`, `witness-nodelete`, `needs-creator-roots-all`, `project-root-nofilter`, `parent-needs-parent-or-letter-order` |
| comparison_basis | `b-basis-normalized-room`, `b-network-signet` |
| policy | `n-horizon-10/64`, `n-name-41`, `n-total-255`, `n-own-nodedup`, `n-classic-empty`, `n-anchor-t-excl` |
| actual_parity | `needs-quorum1`, `needs-path-number`, `hot-parent-grant-off`, `seatview-paths-0based` |
| private `invariant_faults` | `parent-collapsed-known-empty`, `parent-missing-map-identity`, `q-unique-limit`, `q-unique-seen`, `q-count-err-default` |
| private `counting_boundaries` | `r-alt-limit-off`, `r-counting-limit-gt`, `r-cross-limit-ge` |
| private `collaborator_budget` | `parent-collaborator-exhaustion-never`, `r-budget-gt`, `r-budget-after`, `r-limit-as-never` |

Not executed: the mr-cli `plan_analysis_cli_parity` test, the platform signature gate, and the mr-cli suite (parent runs
the 18 rows and CI).
