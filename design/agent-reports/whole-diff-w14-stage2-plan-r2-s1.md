r2-s1: 0C/7I/4M/2N

# PR130 scoped re-review r2, slice 1 (Sonnet 5.5 xhigh)

Question: does fold r1 (`f50fc72a`) add tests that can fail for the behaviour each names, and which of the
30 surviving `plan_analysis` mutants are real gaps? Target `3f6af6d2`, own worktree, Rust 1.85.0,
`cargo nextest run --locked -p mr-codec`, never `--release`. Baseline reproduced: 22/22 plan tests pass.

Method. Every proposed assertion was run (a) on the unmutated head (must pass) and (b) with exactly its
mutant applied from `mutants.out/diff/` (must fail). Probe bodies in the "Fix texts" section are the code
that was run, moved verbatim. Mapping mutants 308/309/310 were also compared by differential fuzz
(36,120 two-shape plans, full `mappings` Debug dump, original vs each mutant: 0 differing lines for
308/309/310, 16,746 for 321).

## ESCALATE

ESCALATE (to Opus): graph.rs:126:25, 126:42, 127:25, 190:25, 191:25 map to the root/seat/creator
funds-path rules. Measured effect of mutant 126:25 on a RootChild naming undeclared root 999: creator
becomes `KnownUnderPlan(NoHeldSeatOrRegrowPath)` (a negative W-LOUD verdict on an invalid graph, root
attribution silently dropped by `roots.iter().position`); 190:25 on an undeclared hot parent gives a known
creator verdict and known alone rows; 116:69 on a lettered Root gives `Regrow{..}` known. Please have an
Opus agent confirm the Important grade and the fix texts for I-1, I-2, I-3.

## Part (b): the 30 survivors

| Mutant | Grade | Reason | Fix |
|---|---|---|---|
| graph.rs:116:69 `\|\|`->`&&` | I-1 real gap | Root with a letter and Root filling a seat each alone are accepted (measured: known `Regrow`). Spec §5 "A Root has no seat letter", "A root never fills a seat". Killed by both probes. | F-1 in `w14s2_plan_root_hot` |
| graph.rs:126:25 | I-2 real gap | RootChild naming an undeclared root accepted; no check left for unknown root (A implied by C, B' removed). Spec §5 "RootChild names that Root"; TRACE `w14s2_plan_invalid` "unknown references". | F-2 in `w14s2_plan_invalid` |
| graph.rs:126:42 `==`->`!=` | I-2 real gap | `groups.len() == by_id.len()` is true for unique IDs; flipped, the unknown-root test never fires. Same probe kills it. | F-2 |
| graph.rs:127:25 | I-2 real gap | Drops both the unknown-root and the non-Root-root tests (`B' && C` is always false). Needs both probe targets. | F-2 |
| graph.rs:190:25 | I-3 real gap | HotChild with an undeclared parent accepted (self-parent stays caught by the third term). Spec §5 "HotChild names an ordinary Independent or seated RootChild parent". | F-3 in `w14s2_plan_root_hot` |
| graph.rs:191:25 | I-3 real gap | `B && C` always false: a Root (or other ineligible kind) as hot parent also accepted. Needs both probes. | F-3 |
| graph.rs:312:29 `&&`->`\|\|` | M-1 real, minor | Hot-seat structural errors gain a refuge ID when the seat is in two refuges (or ids are duplicated). Spec §5 "refuge ID when uniquely attributable". Likelihood test: needs a hot seat in 2+ refuges and a hot-structure failure; fails closed. | F-4 |
| graph.rs:427:30 `&&`->`\|\|` | I-4 real gap | "Root-made seat must be listed" check runs on partial holdings/bindings: Incomplete becomes Invalid. Spec §5 "Incomplete when necessary holdings are missing", §2 "Do not invent errors in an unentered field". Either probe kills it. | F-5 in `w14s2_plan_partial` |
| holders.rs:182:45 `+`->`*` | N-1 hook-only | `record()` is a no-op outside `cfg(test)`; only the test observation's path field (never read) changes. Not equivalent in tests: `s.1` is unasserted. | F-12 |
| holders.rs:257:60 `==`->`!=` | I-5 real gap | Single-refuge holder issues lose the refuge ID; observable on the `CollaboratorLimit` issue. Spec §2 "Locations carry the refuge ID when unambiguous". | F-6c |
| holders.rs:257:75 `==`->`!=` | I-5 real gap | Same location, `count != 1`. | F-6c |
| normalize.rs:57:56 `==`->`!=` | I-5 real gap | `refuge_location` returns no refuge for a single refuge. The fold's two-refuge assertions (`Some(1001)`) pass under it (others-count is 1 there); only a single-refuge case discriminates. | F-6a |
| normalize.rs:308:17 | equivalent | `used.len() > 32` is dead (parser caps typed seats at @31, so at most 32 stored seats; verified: `@32` is InvalidTemplate); `used != expected` <=> `mapped != used` (mapped is always 0..=max(used)). Fuzz: 0 diffs in 36,120 cases. | none |
| normalize.rs:309:17 | equivalent | `b && c` with b <=> c is just b. Fuzz: 0 diffs. | none |
| normalize.rs:310:17 | equivalent | `numbering.len() != mapped.len()` is always false (extend_first_numbering is injective), so the term is `c && false`; `used != expected` still catches every gap. Fuzz: 0 diffs. | none |
| normalize.rs:321:38 guard->true | M-2 real, minor | Only affects gap-numbered later shapes: the per-seat `seats.typed[i]` issue for an unreferenced typed seat disappears; the aggregate `seats` InvalidMapping remains (fact variant and code unchanged). 16,746 fuzz lines differ. Needs a gap-numbered later shape and a declared unreferenced seat. | F-7 |
| normalize.rs:343:5 `error_slot`->Some(1) | I-6 real gap | Every row error maps to row 1's source line, and slot-less errors gain a line. The fold's line assertions only use slot 1. Spec §3 "preserve source/one-based error line". | F-8 |
| normalize.rs:375:17 delete `field` | I-6 real gap | DeltaMissing-class errors from rows are reported at `refuges.slots`, not `refuges.axis` (measured on `after(1260000)` + `shift:1`, no delta). | F-8 |
| normalize.rs:381:9 delete TooManyPaths arm | N-2 equivalent (unreachable) | No admissible public input reaches it: `writer_structure` omits `slot0_path_limit` (writer_table only); a 15-of-30 thresh with a row stays Known (one collapsed path); 16 units cannot reach 4096 collapsed paths (paths.rs:39 doc; spec §8.5 calls near-limit probes non-admissible). | none (optional seam test) |
| normalize.rs:500:33 delete `line` | I-6 real gap | The `check_op_argument` issue (e.g. `set-wait:0`) loses its line; a sibling `OpRefused` issue still carries it, so the fold's `any(line==3)` passes. First issue in the vector has no line. | F-8 |
| normalize.rs:516:42 `\|\|`->`&&` | M-3 redundant guard | A lone zero delta is also reported by `create::axis_presence` (normalize.rs:545, "the height delta is zero") at the same field and code. Only differs when the template is unusable (axis_presence not run). Two unusual conditions. | F-9 |
| normalize.rs:525:17 `\|\|`->`&&` | M-3 redundant guard | A lone out-of-range anchor is also reported by `axis_presence` ("an anchor height is 1 ... 499,999,999"). Same residual case as 516. | F-9 |
| normalize.rs:619:67 `&&`->`\|\|` | I-7 real gap | Absent custom delta reports `CatalogueDefault` instead of `Explicit(None)`, and an explicit catalogue delta reports `CatalogueDefault` instead of `Explicit`. Spec §4 "Absent custom delta is Explicit(None)". | F-10 |
| paths.rs:52:9 | M-4 | `tree != &ev.walk().root` is never true (slot-0 tree is a clone of `ev.walk.root`), so the mutant removes clause A (`tree != &walk.root`, the same-tree check). `ChangedSlotZero` also changes `next_id`, so clause C masks it. No public input reaches this. | F-11 (`SwappedIds`) |
| paths.rs:53:9 | M-4 | Clause C (`template_id_limit != next_id`) never tested alone. | F-11 (`NextIdOnly`) |
| paths.rs:54:9 | M-4 | Clauses C/D joined; `ev.axis() != shape.axis` never tested. | F-11 (`NextIdOnly`, `ChangedAxis`) |
| paths.rs:55:9 | M-4 | Clauses D/E joined; slot-count mismatch never tested. | F-11 (`ChangedAxis`, `ExtraRow`) |
| paths.rs:56:9 | M-4 | Clauses E/F joined; the row clause. `ExtraRow` kills it by an index panic in `ev.row(1)`; a clean F-alone fault needs a template with a lock (not built). | F-11 (`ExtraRow`) |
| paths.rs:230:60 `==`->`!=` | I-5 real gap | `NoQualifyingEpoch` (and other path-fact) issues lose the refuge ID on a single refuge. Spec §2 location rule; `w14s2_plan_no_epoch` asserts only the code. | F-6b |
| paths.rs:230:75 `==`->`!=` | I-5 real gap | Same location, `count != 1`. | F-6b |

Grades: I-n = Important finding n (grouped by shared fix); M-n = Minor; N-n = Nit. Counts: 0C / 7I / 4M / 2N
(I-1..I-7, M-1..M-4, N-1, N-2). 30 mutants = graph 8 + holders 3 + normalize 12 + paths 7: 26 are killed by the
fix texts below (graph 8; holders 257 x2 and 182, the latter only through the cfg(test) hook; normalize 57, 321,
343, 375, 500, 516, 525, 619; paths 52-56 and 230 x2), 3 are equivalent (normalize 308/309/310) and 1 is
unreachable from any public input (normalize 381).

## Fix texts (each run: passes on the head, fails with its mutant)

F-1 (kills 116:69), append to `w14s2_plan_root_hot`:
```rust
    // §5: a Root has no letter and never fills a seat; each alone is InvalidRoot at the Root.
    let mut root_letter = root_request("wsh(multi(2,@0,@1))", 2);
    entered(&mut root_letter.groups)[2].letter = PlanInput::Declared(Some('F'));
    invalid_at(&analyze(&root_letter).refuges[0].creator, PlanIssueCode::InvalidRoot, "groups.origin", 2);
    let mut root_seated = root_request("wsh(multi(3,@0,@1,@2))", 3);
    entered(&mut root_seated.groups).remove(2);
    entered(&mut root_seated.seats)[2].group = PlanInput::Declared(PlanId(700));
    entered(&mut root_seated.roles)[1].held_groups = PlanInput::Declared(vec![group(0), group(1)]);
    invalid_at(&analyze(&root_seated).refuges[0].creator, PlanIssueCode::InvalidRoot, "groups.origin", 2);
```
F-2 (kills 126:25, 126:42, 127:25), append to `w14s2_plan_invalid`:
```rust
    // §5: a RootChild must name a declared Root (undeclared id; a RootChild is not a Root).
    for target in [PlanId(999), group(0)] {
        let mut req = root_request("wsh(multi(2,@0,@1))", 2);
        if let PlanSeedOrigin::RootChild { root, .. } = entered(&mut entered(&mut req.groups)[1].origin) {
            *root = target;
        }
        invalid_at(&analyze(&req).refuges[0].creator, PlanIssueCode::InvalidRoot, "groups.origin", 1);
    }
```
F-3 (kills 190:25, 191:25), append to `w14s2_plan_root_hot`:
```rust
    // §5: a HotChild parent must be a declared Independent or seated RootChild.
    let mut no_parent = hot_parent_request('M');
    entered(&mut no_parent.groups).pop();
    entered(&mut no_parent.roles)[0].held_groups = PlanInput::Declared(vec![]);
    invalid_at(&analyze(&no_parent).refuges[0].creator, PlanIssueCode::InvalidHot, "groups.origin", 0);
    let mut root_parent = root_hot_request();
    if let PlanSeedOrigin::HotChild { parent, .. } = entered(&mut entered(&mut root_parent.groups)[2].origin) {
        *parent = PlanId(700);
    }
    invalid_at(&analyze(&root_parent).refuges[0].creator, PlanIssueCode::InvalidHot, "groups.origin", 2);
```
F-4 (kills 312:29, Minor), append to `w14s2_plan_root_hot`:
```rust
    // §5: with the hot seat in two refuges no hot error names a refuge.
    let mut two = request(custom("wsh(multi(2,@0,@1))", 800), 2);
    two.refuges.push(refuge(1_001, custom("wsh(multi(2,@0,@1))", 801)));
    entered(&mut two.groups)[1] = PlanGroup {
        id: group(1),
        letter: PlanInput::Declared(Some('H')),
        origin: PlanInput::Declared(PlanSeedOrigin::HotChild {
            parent: group(0), origin: PlanOrigin::Current, words: 12, index: PlanIndex::Declared(0),
        }),
    };
    match &analyze(&two).refuges[0].creator {
        PlanFact::Invalid(issues) => {
            let hot: Vec<_> = issues.iter()
                .filter(|i| i.code == PlanIssueCode::InvalidHot && i.field == "groups.origin").collect();
            assert!(!hot.is_empty() && hot.iter().all(|i| i.refuge.is_none()), "{hot:?}");
        }
        other => panic!("{other:?}"),
    }
```
F-5 (kills 427:30), append to `w14s2_plan_partial`:
```rust
    // §5/§2: missing role holdings or a missing seat binding stay Incomplete, never Invalid.
    let mut missing_holdings = root_request("wsh(multi(2,@0,@1))", 2);
    entered(&mut missing_holdings.roles)[1].held_groups = PlanInput::Unentered;
    incomplete(&analyze(&missing_holdings).refuges[0].creator);
    let mut missing_binding = root_request("wsh(multi(2,@0,@1))", 2);
    entered(&mut missing_binding.roles)[1].held_groups = PlanInput::Declared(vec![group(1)]);
    entered(&mut missing_binding.seats)[1].group = PlanInput::Unentered;
    incomplete(&analyze(&missing_binding).refuges[0].creator);
```
F-6a (kills normalize.rs:57:56), append to `w14s2_plan_partial`:
```rust
    // §2: a single refuge with a unique id is named by its issues.
    let mut one = request(custom("wsh(pk(@0))", 800), 1);
    one.refuges[0].name = PlanInput::Declared(Some(String::new()));
    match &analyze(&one).counts.refuges {
        PlanFact::Invalid(issues) => assert!(
            issues.iter().any(|i| i.field == "refuges.name" && i.input_index == Some(0)
                && i.refuge == Some(PlanId(1_000))), "{issues:?}"),
        other => panic!("{other:?}"),
    }
```
F-6b (kills paths.rs:230:60/75), in `w14s2_plan_no_epoch` after the `unavailable(&result.refuges[0].paths, ..)` line:
```rust
    match &result.refuges[0].paths {
        PlanFact::Unavailable(issues) => assert!(
            issues.iter().any(|i| i.code == PlanIssueCode::NoQualifyingEpoch
                && i.refuge == Some(PlanId(1_000)) && i.field == "refuges" && i.input_index == Some(0)),
            "{issues:?}"),
        other => panic!("{other:?}"),
    }
```
F-6c (kills holders.rs:257:60/75), in `w14s2_plan_collaborators`, replace the `Unavailable` arm's assertion of the final `match &row.cells[0]` (budget_fixture(true)) with:
```rust
        PlanFact::Unavailable(issues) => {
            assert!(issues.iter().any(|i| i.code == PlanIssueCode::CollaboratorLimit
                && i.refuge == Some(PlanId(1_000)) && i.field == "refuges" && i.input_index == Some(0)),
                "{issues:?}");
        }
```
F-7 (kills 321:38, Minor), append to `w14s2_plan_invalid`:
```rust
    // §4: a typed seat the gap-numbered plan does not use is located at seats.typed[1].
    let mut gap = request(custom("wsh(pk(@0))", 800), 1);
    gap.refuges.push(refuge(1_001, custom("wsh(pk(@2))", 801)));
    gap.seats = PlanInput::Declared((0..3u8).map(|k| PlanSeat {
        id: seat(k), typed: k, group: PlanInput::Declared(group(0)) }).collect());
    invalid_at(&api::analyze_create_plan(&gap, Network::Signet).mappings,
        PlanIssueCode::InvalidMapping, "seats.typed", 1);
```
F-8 (kills 343:5, 375:17, 500:33), append to `w14s2_plan_policy`:
```rust
    // §3: a row error's line follows its own slot; an axis error from rows names the axis, no line;
    // every issue of a bad argument keeps its line.
    let mut slot2 = request(custom("wsh(and_v(v:pk(@0),older(144)))", 800), 1);
    slot2.refuges[0].slots = PlanInput::Declared(PlanSlots::Rows(PlanText {
        id: PlanId(810), text: "# c\nset-wait:1\n\noff\n".into() }));
    match &analyze(&slot2).refuges[0].normalized {
        PlanFact::Invalid(issues) => assert!(issues.iter().any(|i| i.code == PlanIssueCode::InvalidRows
            && i.source == Some(PlanId(810)) && i.line == Some(4)), "{issues:?}"),
        other => panic!("{other:?}"),
    }
    let mut no_delta = request(custom("wsh(and_v(v:pk(@0),after(1260000)))", 800), 1);
    no_delta.refuges[0].slots = PlanInput::Declared(PlanSlots::Rows(PlanText {
        id: PlanId(810), text: "shift:1\n".into() }));
    match &analyze(&no_delta).refuges[0].normalized {
        PlanFact::Invalid(issues) => assert!(issues.iter().any(|i| i.code == PlanIssueCode::InvalidAxis
            && i.field == "refuges.axis" && i.line.is_none()), "{issues:?}"),
        other => panic!("{other:?}"),
    }
    let mut arg = request(custom("wsh(and_v(v:pk(@0),older(144)))", 800), 1);
    arg.refuges[0].slots = PlanInput::Declared(PlanSlots::Rows(PlanText {
        id: PlanId(810), text: "# c\n\nset-wait:0\n".into() }));
    match &analyze(&arg).refuges[0].normalized {
        PlanFact::Invalid(issues) => assert!(!issues.is_empty() && issues.iter()
            .all(|i| i.source == Some(PlanId(810)) && i.line == Some(3)), "{issues:?}"),
        other => panic!("{other:?}"),
    }
```
(343:5 is killed by the first two; 375:17 by the second; 500:33 by the third.)

F-9 (kills 516:42, 525:17, Minor), append to `w14s2_plan_policy`:
```rust
    // §2: axis arithmetic is validated even when the template is unusable.
    for (b, s, h, t) in [(Some(0), None, None, None), (None, Some(0), None, None),
                         (Some(52_560), None, Some(0), None), (None, Some(31_536_000), None, Some(499_999_999))] {
        let mut req = request(custom("not a template", 800), 1);
        req.refuges[0].axis = PlanInput::Declared(PlanAxis {
            delta_blocks: b, delta_seconds: s, anchor_height: h, anchor_time: t, epochs: true });
        match &analyze(&req).refuges[0].normalized {
            PlanFact::Invalid(issues) => assert!(
                issues.iter().any(|i| i.code == PlanIssueCode::InvalidAxis), "{b:?}{s:?}{h:?}{t:?}: {issues:?}"),
            other => panic!("{other:?}"),
        }
    }
```
(The two-case form of this was run: probes `probe_n516_zero_delta_beside_a_bad_template` and `probe_n525_bad_anchor_beside_a_bad_template`, each killing its mutant.)

F-10 (kills 619:67), append to `w14s2_plan_catalogue`:
```rust
    // §4: absent custom delta is Explicit(None); an explicit catalogue delta is Explicit.
    assert_eq!(
        known(&analyze(&request(custom("wsh(pk(@0))", 800), 1)).refuges[0].normalized).delta_blocks,
        PlanValue { value: None, source: PlanValueSource::Explicit });
    let mut explicit = request(PlanTemplate::Catalogue(PlanCatalogue::OwnerHeir), 2);
    entered(&mut explicit.refuges[0].axis).delta_blocks = Some(52_560);
    assert_eq!(
        known(&analyze(&explicit).refuges[0].normalized).delta_blocks,
        PlanValue { value: Some(52_560), source: PlanValueSource::Explicit });
```
F-11 (kills paths.rs:52..56, Minor): in `plan_analysis/paths.rs` add `Fault` variants `SwappedIds, NextIdOnly, ChangedAxis, ExtraRow` and `inject` arms:
```rust
        Some(Fault::SwappedIds) => { // clause A alone: same ids, different tree
            let mut walk = shape.template.walk.clone();
            let root = walk.root.id;
            let child = walk.root.children_mut()[0].id;
            walk.root.id = child;
            walk.root.children_mut()[0].id = root;
            shape.evaluator = crate::eval::Evaluator::from_walk(walk, shape.axis, shape.rows.clone())
                .expect("swapped-id fixture still builds an evaluator").with_chain(layout.total_slots, base);
        }
        Some(Fault::NextIdOnly) => { // clause C alone
            let mut walk = shape.template.walk.clone();
            walk.next_id += 1;
            shape.evaluator = crate::eval::Evaluator::from_walk(walk, shape.axis, shape.rows.clone())
                .expect("next-id fixture still builds an evaluator").with_chain(layout.total_slots, base);
        }
        Some(Fault::ChangedAxis) => { // clause D alone
            let mut axis = shape.axis;
            axis.delta_height = Some(1);
            shape.evaluator = crate::eval::Evaluator::from_walk(shape.template.walk.clone(), axis, shape.rows.clone())
                .expect("axis fixture still builds an evaluator").with_chain(layout.total_slots, base);
        }
        Some(Fault::ExtraRow) => { // clause E alone
            shape.rows.push(crate::eval::Row::identity(shape.template.walk.units.len()));
        }
```
and list the four after `Fault::NoWitness,` in `w14s2_plan_invariant_faults` (`plan_analysis/tests.rs`). Control passes (all four give
`InternalInvariant`); each of mutants 52, 53, 54, 55, 56 fails `w14s2_plan_invariant_faults` with them.
F-12 (kills holders.rs:182:45, Nit), in `w14s2_plan_collaborator_budget` (`plan_analysis/tests.rs`) after the `Some(65_536)` assertion:
```rust
            assert_eq!(
                steps.iter().find(|s| s.0 == PlanId(300)).map(|s| s.1),
                Some(1),
                "observations name the one-based path number"
            );
```

## Part (a): do the fold's added tests fail for the behaviour they name?

Twenty source breaks, each a one-line substitution naming the behaviour of one fold-added assertion, run
against the fold head (`w14s2_plan` tests, lib test for B19). All twenty fail; the failing call site, taken from
backtraces/messages, lies inside a fold-added hunk of `w14s2_plan.rs` (hunks 141-152, 199-207, 216-230, 319-334,
437-467, 573-757, 976-1042, 1155-1195, 1245-1375, 1602-1723, 1818-1918, 2135-2219, 2383-2428, 2472-2524,
2719-2731, 2865-2874) unless stated.

| Break (file) | Fold item | Fails at |
|---|---|---|
| B01 `OwnerHeirTr => 0` (normalize) | catalogue wrapper column (s2 I-1) | 206 (is_tr assert) |
| B02 path seats in local order (paths) | mapping stored order (s2 I-5) | 331 |
| B03 `.take(1)` holder rows (holders) | repeated (person, role) holders (s2 I-5) | 455 |
| B04 counts.paths skips unavailable refuge (paths) | partial I-6(a) | message "expected unavailable NoQualifyingEpoch, got KnownUnderPlan(1)" (old test has no `counts.paths` assertion) |
| B05 field order refuges before tip (issues) | partial I-6(b) | 606 |
| B06 cosigner may hold nothing (graph) | invalid I-3 | 995 |
| B07 `:` allowed in a person name (normalize) | invalid names | 1029 |
| B08 `revocable_gift` always false (holders) | gift_never I-2 | 1261 |
| B09 cosigner may hold root-made seat (graph) | root_hot I-3 | 1611 ("expected invalid InvalidRoot, got KnownUnderPlan(Regrow ..)") |
| B10 last legal root index refused (graph) | pending I-3 window | 1866 |
| B11 root masks may overlap (graph) | pending masks | 1886 |
| B12 `apply(true)` (normalize) | timing I-4 accept_tip | 2146 ("expected invalid InvalidTip, got KnownUnderPlan(PlanTip ..)") |
| B13 time lock `<` not `<=` tip (paths) | timing I-7 | 2178 |
| B14 `WaitSeconds` clamps to one unit (paths) | timing 20-unit wait | `assert_eq!` failure; the old 1-unit case (512) still passes under this break, so the failing assertion is the fold's |
| B15 default budget 65_535 (api/plan.rs) | collaborators I-8(a) | 2506 |
| B16 slot cap 257 (normalize) | policy s1 I-1 | message shows `room 255` layout Known: the fold's `invalid(&over.layout, ..)` |
| B17 witness groups sorted by id (holders) | needs I-5 | 2731 |
| B18 `signs_nothing` judged against every refuge (holders) | collaborators I-5 | message "bob holds no seat of refuge 1" (fold's own) |
| B19 `.unwrap_or(path.keys.len())` (paths) | `Fault::NoWitness` | lib `w14s2_plan_invariant_faults` (tests.rs:121/161) |
| B20 `.then_some(id)` -> `Some(id)` (normalize) | partial I-6(c) 5/5b duplicate ids | 706 |

False-PASS hunt over all 937 added lines: no assertion on a value just built from the code under test; loops are
non-vacuous (each is preceded by a passing control or a `known()`/`invalid` that panics on the wrong variant);
`assert_ne!(path_both.opens, path_small.opens)` guards the equality assertion beside it; the budget fixtures were
re-derived (sum C(17,1..8) = 65,535, first size-9 subset is candidate 65,536; last is 89,845). Two assertions are
weaker than their stated claim and are the only part-(a) weaknesses: (1) partial I-6(c) case 4 and case 7 assert
`refuge == Some(1_001)` on a two-refuge request, which also passes when `refuge_location` is broken (see I-5);
(2) the WaitSeconds `Opens` text assertion accepts "2 hours", "3 hours" or "2.8" (disjunction), harmless but loose.
Neither is a test that cannot fail for a behaviour it names beyond I-5.

## Not re-reported / out of scope

Part-(a) weaknesses beyond the above were not found. The r1 Minors/Nits, the gate-evidence failure on the fold head,
and the 16 slice-2 survivors are untouched. Re-graded deferred minors in touched text: none touched.
