architect w14-plan-needs-ordering: 1 answered; 0 prior rulings changed; **⚠ 0C/1I/0M/0N (inherited fixture)**

The failure is an inherited acceptance-fixture defect, not a normalization regression.
Keep every admission guard. Fold the exact ordering-block replacement below.

Source identities and scope:
- Frozen product: `build/w14-stage2-plan-analysis`, `1cf599e51e53e608c126bffe8ac480305a97d5ca`.
- Actual admission comparison: `5b9a17bb42f2037449ef0e4026f1dddfebf86aca`.
- Defective ordering fixture first appears in `dd46834e41e1aafe481107e444066cbad838ea7f`,
  before the graph/holder implementation under diagnosis.
- Both locks/manifests are identical: md-codec `6cf6599ab71eb37adef836641095fb3c8756784f`;
  miniscript `ff4732e5f75aa555682343cb180fa72ee3e8e9d5`.
- All cited source lines below are at frozen product unless baseline is named.
  Full source/artifact SHA-256 inventory is [receipt.json](w14-stage2-plan-needs-ordering-probe/receipt.json).
- Sources were detached, clean worktrees beneath
  `/scratch/code/shibboleth/mr-w14-plan-needs-architect-probe-20261031/`.
  Their separate owned targets were `target/` and `target-baseline/`.
  No product code/tests were edited; no suite, GUI, real wallet, or external write was run.

I-1 — the supported ordering control cannot reach its assertion:
`crates/mr-codec/tests/w14s2_plan.rs:1660` substitutes
`wsh(and_v(v:multi(2,@0,@1,@2),or_i(older(144),older(288))))`.
Real `parse_template(..., Keys::Synthetic, Signet)` succeeds and establishes identity
numbering, but `eval::member_analysis` reports only
`sanity_error=Some("Miniscript is malleable")`; type/size errors are absent.
Baseline and frozen `guard::check_member_tree(...,0,0)` both return
`RowCheck { slot:0, epoch:0, reason:"not sane miniscript: Miniscript is malleable" }`.
Their complete check_member_tree function bodies are byte-identical.
The new normalizer correctly surfaces that same failure as InvalidTemplate
(`plan_analysis/normalize.rs:226–235`), before Needs computation.

The precise boundary matters: parser success certifies representability, not sanity
(`template.rs:12–16`); `Evaluator::member_valid(0,0)=true` certifies epoch/lock ranges
only (`eval.rs:923–943`). Neither establishes supported writer admission.
The lock-only `or_i` has no signature-requiring child; its non-malleability rule
requires one (`vendor/miniscript/src/miniscript/types/malleability.rs:263–274`).
The signed outer conjunction does not repair that inner rule.
The actual baseline spending-cost helper also refuses the original:
`cost::tree_costs=Err(CostUnsignable { path:"@0, @1, @2 with older(288)" })`.
Create uses that helper through `app/create/policy.rs:428–440` and refuses its error
(`app/create.rs:2525–2529`, baseline). This probe did not execute full create/CLI.
Thus the inherited RED fixture is Important because it fails invariably and strands
the intended ordering coverage; it is not an actual-baseline defect or a new
normalization defect. No Critical or additional new-implementation Important was found.

Exact next edit, owned by the parent:
Replace only the ordering block in `w14s2_plan_needs`, starting at
`req.refuges[0].template = ...` at frozen line1660 and ending before
`let root = root_request(...)`, with the complete executable
[replacement_block.rs](w14-stage2-plan-needs-ordering-probe/replacement_block.rs).
[replacement.patch](w14-stage2-plan-needs-ordering-probe/replacement.patch) applies cleanly
to frozen product and changes only that test block. Its essential declarations are:

```rust
req.refuges[0].template = PlanInput::Declared(custom(
    "wsh(or_i(and_v(v:multi(2,@0,@1,@2),older(144)),and_v(v:multi(2,@3,@4,@5),older(288))))",
    800,
));
req.seats = PlanInput::Declared(
    (0..6).map(|i| PlanSeat {
        id: seat(i),
        typed: i,
        group: PlanInput::Declared(group(i % 3)),
    }).collect(),
);
entered(&mut req.roles).swap(0, 1);
```

Keep the existing three groups/letters D/B/F and role holdings.
The exact bindings are typed/stored0,1,2,3,4,5 → seat IDs100,101,102,103,104,105 →
group IDs200,201,202,200,201,202. Distinct seats avoid repeated-placeholder rejection;
reusing the same three group identities preserves the people/holdings scenario.
A template-only substitution reusing @0/@1/@2 in both branches fails earlier with
`RepeatedPlaceholder { index:0, count:2 }`, independently reproduced on both sources.

Assert normalized local_to_stored=[0,1,2,3,4,5], then independent paths:
path1 seats[100,101,102], quorum2, older144; path2 seats[103,104,105], quorum2, older288.
Each branch independently has three two-seat signing subsets; both pass real parser,
member sanity, check_member_tree and actual tree_costs on baseline and frozen source.
Replace the old pair-only projection assertion with full PlanNeeds equality:

| Ordered row | path | quorum | person | held_groups | from_roots |
| --- | --- | --- | --- | --- | --- |
| 1 | 1 | 2 | 301 | [200,201] | [] |
| 2 | 1 | 2 | 300 | [201,202] | [] |
| 3 | 2 | 2 | 301 | [200,201] | [] |
| 4 | 2 | 2 | 300 | [201,202] | [] |

Bob precedes Alice after the role swap and unions his two roles; Carol cannot satisfy
either branch. Alice's ascending deletion drops seat0 on path1 and seat3 on path2.
These are explicit expected rows, not expectations copied from a production helper.

Executed evidence:
- Two locked/offline library builds; actual compiler `rustc 1.98.1 (48a229cea)`.
  Final standalone clients explicitly enable debug assertions and overflow checks.
- [run-probes.py](w14-stage2-plan-needs-ordering-probe/run-probes.py): 10/10 expected outcomes.
  Baseline/frozen member clients PASS; baseline/frozen actual-cost clients PASS;
  original exact Needs row FAILS as diagnosed; complete replacement Needs row PASSES.
- That exact-row run also reaches and passes its later root/mixed/ordered-root/hot legs;
  18 other compiled test functions were filtered out, not executed.
- Four compiled wrong-expectation controls fail assertion: person-major row order,
  reversed person order, reversed witness groups, and quorum3. They validate this
  independent oracle; they are not the plan's product-implementation mutant receipts.
- Raw sources, commands, compiler logs, outputs, patch and hashes are preserved in
  [w14-stage2-plan-needs-ordering-probe/](w14-stage2-plan-needs-ordering-probe/).
  Initial toolchain/probe-assumption corrections are retained and identified in its receipt.

No normative text, erratum, coverage ownership, TRACE quote/Rule, or accepted product
ruling changes are needed: focused spec §4/§6/§8/§10 already require supported
admission and these ordering/witness rules. Keep w14s2_plan_needs as owner, the
20-public/3-private/23-final inventory, and the 127 preservation owners unchanged.
The parent must persist this report before the test-only response fold and subsequent
required validation/review. This diagnosis does not accept the whole build.

