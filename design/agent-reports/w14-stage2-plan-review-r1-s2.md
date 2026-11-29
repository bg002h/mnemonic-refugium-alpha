r1: 0C/3I/0M/0N

Independent whole-artifact round 1, S2; reviewed 2026-10-31. **Do not accept this plan yet: three Important gate defects require correction and re-review.** There is no confirmed product-runtime regression in this documentation/tooling candidate.

Candidate: `2fc6bb7338d7a74e41c57cc7f9ac678c5e06dd3a`, branch `plan/w14-stage2-plan-analysis`, draft PR129, worktree `/scratch/code/shibboleth/mr-w14s2-plan-analysis-plan`. Whole change reviewed against merged specification `633a616029f2c8daefe86342bc90ad5ee436257e`; executable product baseline `5b9a17bb42f2037449ef0e4026f1dddfebf86aca`. The worktree was clean at entry and immediately before report preparation. Product source, manifests, lock, vendor, toolchain and Cargo configuration remain identical to the runtime baseline. Only this report is written in the product worktree; no commit or product edit was made.

The user's later scope instruction limits authorization to remaining Stage 2. Historical broader wording in HANDOFF/progress is not authority for stages 3–5 and is deliberately left frozen. This review stops after its own report. Both reviewers cover the whole artifact; S1 owns deep product-semantic analysis, while this report concentrates on executable acceptance, provenance, clients, TRACE and preservation. All findings below are **[pre-existing]** in the first plan review, not response-fold findings. There is no prior plan-review fold to attribute.

**I-1 [pre-existing] — The mandatory TRACE augmentation makes the mandatory self-test fail.**

Locations: `scripts/w14s2-plan/test_inventory.py:67–80`; `scripts/gate-w14s2-plan.sh:39–49`; plan step 2 and “Explicit plan cases.”

The plan correctly requires seven exact `plan leg:` additions in the step-2 RED commit. Baseline and implementation correctly require the augmented Rules. However, `test_legs_control_and_red_transition` reads the live TRACE and unconditionally expects `legs(..., require_appended=True)` to raise. Once the required additions exist, that call succeeds and the self-test fails at line 70 with `AssertionError: ValueError not raised`. Its subsequent `assertIn(old, trace)` also assumes the original Rule remains present. The runner invokes this self-test before either mode can reach compiled discovery. Thus the ordinary required RED transition cannot pass the supplied baseline gate, and leaving TRACE unaugmented instead fails `--require-legs`.

Reproduction: in isolated reviewer memory, construct precisely the seven additions from the committed JSON, preserving Quotes and original Rules. `legs(spec, augmented_trace, data, True)` returns 7. Running the unchanged self-test against that valid TRACE produces one failure, zero errors, at line 70. Evidence is `trace-transition-probe.txt` and `augmented-TRACE.md` under the reviewer scratch directory below. No analyzer or product mutation is needed to reproduce this defect.

Exact fix: replace the complete `test_legs_control_and_red_transition` method with the following method, indented inside `InventoryTests`. It first validates the live input, then builds explicit original and augmented fixtures, independent of the current phase. The replacement was exercised in memory against both current and exactly augmented TRACE; both runs passed. Retain the separate live `--require-legs` gate.

```python
def test_legs_control_and_red_transition(self):
    data=json.loads((I.ROOT/I.LEGS).read_text())
    self.assertEqual(I.legs(self.spec,self.trace,data),7)
    base=self.trace
    for row in data:
        extra=' '.join('plan leg: '+x['fixture']+' => '+x['expected']+
                       ' Wrong implementation: '+x['wrong'] for x in row['legs'])
        if extra:
            old='| '+row['base_rule']+' | A | W14S2PLAN | '+row['test']+' |'
            full='| '+row['base_rule']+' '+extra+' | A | W14S2PLAN | '+row['test']+' |'
            self.assertEqual(base.count(old)+base.count(full),1)
            base=base.replace(full,old,1)
    self.assertEqual(I.legs(self.spec,base,data),7)
    with self.assertRaises(ValueError): I.legs(self.spec,base,data,True)
    trace=base
    for row in data:
        extra=' '.join('plan leg: '+x['fixture']+' => '+x['expected']+
                       ' Wrong implementation: '+x['wrong'] for x in row['legs'])
        if extra:
            old='| '+row['base_rule']+' | A | W14S2PLAN | '+row['test']+' |'
            full='| '+row['base_rule']+' '+extra+' | A | W14S2PLAN | '+row['test']+' |'
            self.assertIn(old,trace)
            trace=trace.replace(old,full,1)
    self.assertEqual(I.legs(self.spec,trace,data,True),7)
    with self.assertRaises(ValueError):
        I.legs(self.spec,trace.replace('plan leg:','lost leg:',1),data)
```

Add a regression that runs this transition test with both original and augmented live fixtures; do not remove the original-to-augmented negative check. This is Important even though the failure is closed: the ordinary planned command fails after its mandatory preceding step, without unusual conditions.

**I-2 [pre-existing] — A single assertion failure certifies the entire 20-test RED batch, including setup panics.**

Locations: `scripts/w14s2-plan/inventory.py:278–289`; `scripts/w14s2-plan/evidence.py:73–91`; `scripts/gate-w14s2-plan.sh:69–75`; plan step 2 and “Gates and evidence.”

`outcomes` associates FAIL statuses with all expected names, but does not associate their failure diagnostics with those names. The baseline runner then requires only one `assertion.*failed` anywhere in the whole log. `evidence.run` repeats that pooled check, despite its comment that setup/panic failures must not substitute for assertions. The receipt requires no per-public-test decisive excerpt. One correct assertion failure therefore launders nineteen unrelated fixture panics into a mechanically accepted public RED batch. This is distinct from the acknowledged semantic question of whether a particular assertion is a useful discriminator: the other nineteen tests have no assertion failure at all.

Reproduction: a tiny isolated two-package Rust workspace defines the exact 19 codec-public names and the CLI companion, using the required binary/module identities. `w14s2_plan_catalogue` executes `assert_eq!(1, 2)`; the other nineteen tests execute `panic!("fixture setup failed before analyzer call")`. Real nextest listing discovers exactly 20 nonignored selected tests. Real nextest execution returns 100 and reports 20 failures. Both candidate `inventory.outcomes(..., PUBLIC, 'FAIL')` and `evidence.run(..., PUBLIC, 'FAIL')` accept the resulting real discovery/log files. This is a checker probe, not fabricated product discovery and not a runtime implementation claim. It does not purport to pass the full implementation gate, which cannot run before the analyzer exists.

Exact fix text for the plan: insert after “Record every actual cause; a discrepancy is diagnosed, never forced by breaking a valid control.”:

> For every selected RED test, retain its own captured failure block and an exact decisive assertion excerpt keyed by its full binary and module-qualified test name. The gate must associate an assertion panic with each individual FAIL; one test's assertion cannot certify another test's setup panic. Parent review must additionally verify each assertion's supported setup, intended missing behavior and source location. An assertion in fixture setup is not behavioral RED, even when its syntax passes the mechanical check.

Exact checker change contract:

- Add one shared parser in `inventory.py` for the pre-Summary nextest result blocks. Reuse the exact `(suite, full_name)` identities already validated by `outcomes`. Require one captured failure block for every expected FAIL, and an assertion-panic diagnostic within that test's captured stderr. Reject missing, duplicated or unassignable blocks; final-summary repetitions are not new executions. A bare FAIL status and an assertion from another block are insufficient.
- Make baseline `outcomes` call that parser, and remove the runner's global `rg` as the acceptance criterion. Its PASS text must describe mechanically verified per-test assertion failures and retain the separate parent cause review.
- Every archived FAIL run record must add `assertions`, a map keyed by `suite + " " + full_name`, exactly covering its `names`. Each value is a nonempty exact panic-diagnostic excerpt found within that same test's block and containing its assertion failure. `evidence.run` validates this map using the shared parser. Require a mutation's decisive excerpt to belong to its intended discriminator, not another selected test's output.
- Update receipt documentation and synthetic fixtures together. Add a positive control with one assertion block per selected test and negative cases for one assertion plus nineteen setup panics, one missing excerpt, swapped test/excerpt ownership, duplicate blocks and an assertion found only in another test or final-summary text. Preserve independent review of semantic causes; do not claim the parser proves assertion quality.

These are fully specified evidence requirements, not a new product decision. The false mechanical acceptance does not meet the likelihood rule's fail-closed condition and is Important.

**I-3 [pre-existing] — The 127 preservation owners are body-hashed but never required to remain runnable.**

Locations: `scripts/w14s2-plan/inventory.py:223–263`; `scripts/gate-w14s2-plan.sh:53–80`; `design/w14s2-plan-existing-tests.json:3`; plan steps 5–6 and “Test seams and preservation.”

The source inventory deliberately hashes only the body between braces. That is a useful bounded check, but the gate has no complementary compiled/outcome check for these 127 preservation owners. Its compiled checker sees only the 20/23 new names. The delegated full-suite runner accepts successful nextest exit/Summary without requiring the existing names or baseline skip disposition. Adding `#[ignore]` to `jf13_min_signers_within_past_cap`, for example, preserves the body hash and `f.test`, and nextest can successfully run the remaining suite while skipping that preservation obligation. A cfg-disabled module similarly escapes the body check. The existing CI typed/FIXED inventories do not cover this jf13 row.

Reproduction: copy the eight inventoried files to isolated scratch. The original `existing` check returns 127. Add only `#[ignore]` immediately before `fn jf13_min_signers_within_past_cap()` in the copy of `crates/mr-codec/tests/jf_items.rs`; the same check still returns 127. Inspection of the new-name selection and delegated full-suite acceptance confirms there is no later check closing that gap. This does not claim the current candidate has disabled tests: I independently matched all 127 owners against the supplied real discovery and full-suite log, and all 127 are compiled, nonignored and PASS today.

The explicit body-only disclaimer appropriately leaves helpers, imports and fixture meaning to whole-diff review. It does not make compiled presence/nonignored execution an uncheckable property. The new gate already implements those checks for its new rows, and the plan promises missing/ignored tests are failures. Preservation must survive the refactor, not merely be true at this plan's baseline.

Exact fix text: append to the preservation paragraph after “Entire production suite and Core regtests still run; this shortlist does not replace them.”:

> In plan and implementation modes, require every one of the 127 preservation owners to be present exactly once in real compiled discovery, in its recorded binary and module, nonignored and selected for the full regression run, and to have exactly one PASS in that run's pre-Summary outcomes. Baseline mode requires their compiled presence and nonignored status without claiming a new full-suite run. A changed aggregate count is not a substitute for matching these identities. Reuse the already captured full-suite run; do not rerun it for preservation accounting. Body hashes and compiled execution complement, but do not replace, review of helpers, imports, fixtures and snapshots.

Exact checker change contract:

- Extend each existing-test record with `suite` and `full_name`, grounded in the retained real listing: codec paths use `mr-codec::codec_tests`, CLI paths use `mr-cli::cli_tests`; these eight files use `<file stem>::<test>` names. Validate recorded identities against paths and source names.
- Add a separate preserved-discovery check consuming an unfiltered real nextest listing, plus a preserved-outcome check consuming the existing full-suite log. Require exactly one matching leaf/full identity, `ignored == false`, selected status and PASS as specified above; other full-suite tests remain allowed. Do not apply the new-23 exact-selection equality to the full suite.
- Wire these checks into the runner and the future Linux/Windows inventory steps. Keep the 20-public and 23-final inventories unchanged. Obtain a full listing once; reuse it where possible. No new full runtime run is required.
- Add deliberate rejection tests for ignored, cfg-absent, duplicate, wrong-module and missing-PASS preservation owners, including the jf13 case, while showing its unchanged body hash still passes the body-only layer. A new test replacing the lost test's aggregate count must not rescue it.

This is Important because the acceptance mechanism can silently omit a named regression requirement. It is not a current runtime failure, and is not a request to hash every helper or prohibit justified source refactoring.

**Evidence inspected and limits of acceptance.**

Read the assigned brief, live coordinator RULES and whole-artifact review template; applicable workspace/ancestor and product CLAUDE guidance; Refugium guide/workflow/source map/delivery route; frozen W-14 §10; the six architect answers and nine obligations at `4375b697`; all three domain answers at `6f618c7d`; focused accepted spec, API §3.8, main §11.2 entry, normative stub, all 18 TRACE Rule/Quote pairs and the four build debts plus the public-plan prerequisite. Read the entire new plan, coverage/schema/legs/existing-test inventories, runner, inventory/evidence/client/signature programs and both self-test modules, along with whole-diff HANDOFF/progress changes. Source checks followed normalization in `app/create.rs`, structural writer checks in `rows.rs`/`guard.rs`, counting in `paths.rs`, actual closure/collaboration/needs/creator reporting in `kits/refuges.rs`, consolidated test registration, CLI create clap definitions, inherited inventory tools and CI workflow/runner.

| Evidence | Independent check and result | What it does not establish |
| --- | --- | --- |
| Exact Git input | HEAD is the requested full SHA; plan branch correct; whole diff against 633a6160; no runtime/config/vendor changes from 5b9a17bb | Future implementation correctness |
| Local receipt at 1036a7ac | All 65 compressed artifacts were decompressed and SHA256-checked successfully; all 27 recorded inputs match that commit | A receipt hash does not authenticate execution or assertion meaning |
| 1036a7ac to candidate | 26 input files byte-identical; only the plan's draft-status preamble changed in the remaining input; normative/executable plan text is identical | Candidate metadata does not retroactively run an analyzer |
| Inventory | Fresh read-only static call returns 23 tests, 102 body coverage entries, 44 schema items, 127 preserved bodies, 7 legs | Semantic completeness is reviewed separately from ownership presence |
| Existing runtime | Archived full-suite Summary is 4476 PASS/34 SKIP; doctest log has 3 PASS; Core31.1 log has 31 PASS/0 SKIP | Counts alone do not prove named requirements |
| Existing preservation names | Independently joined all 127 source records to actual compiled discovery and pre-Summary full-suite PASS records; none ignored | The future runner does not enforce this yet: I-3 |
| Spec preflight | Six existing-primitives/fixture-shape tests, seven static negatives, one wrong-fixture assertion, two compile-fail calls | Not the new normalizer/analyzer or route proof |
| External stub clients | Final positive constructs/destructures 43 public types and checks one constant; function pointer checked; four E0308 call mismatches and omitted-network E0061 retained | No analyzer invocation; runtime mode remains owed |
| Historical client failure | Initial missing typed imports/Network qualification failure is preserved and superseded by corrected client PASS | No reason to treat historical failed generator output as current acceptance |
| Real missing-test probe | Product compilation succeeded; zero of 23 new tests; ordinary inventory rejected the catalogue name, explicit absence mode accepted | This is proof of rejection, not 23 runtime tests |
| Checker self-tests | Archived 14 inventory and 8 evidence tests passed on pre-RED state; source and negative cases inspected | Synthetic records are checker tests; phase-transition failure is I-1 |
| Six command negatives | Unknown runner/signature/client modes, absent evidence receipt, baseline before TRACE legs and implementation without receipt returned documented failures | Baseline/implementation positive operation is still future work |
| Exact candidate CI | Independently checked hashes of pr/run/jobs/raw runlog artifacts; run 41212765262 and all job heads name 2fc6bb73; 9 SUCCESS/1 macOS SKIPPED; successful run-decision and workflow condition justify skip | No remote TRACE run for this path selection; retained local TRACE checks supply that gate |
| Full local delegated gates | fmt, clippy, warnings-denied rustdoc, vendor provenance, TRACE quote/runs and their self-tests, code-docs/decision/merge-check self-tests, pinned toolkit manual lint all recorded PASS | Manual lint does not validate every advice string |
| Reviewer probes | Real tiny nextest 20-test fixture, in-memory required TRACE transition, copied-source ignore probe, and proposed I-1 replacement checked in both states | No product suite repeated, no new API implemented, no product mutation |

Reviewer scratch: `/scratch/w14s2-plan-r1-s2-2weg5kf6`. It contains the tiny fixture and its own target, real `discovery.json`, `runtime.log`, `run-record.json`, copied preservation files, augmented TRACE, transition failure, proposed transition method and probe summary. These are explicitly reviewer checker evidence, never product behavioral receipts. All reviewer commands have completed; no reviewer job, compiler, node or background process remains.

**Whole-plan sequencing and ownership check.**

| Step | Required prerequisites/result | Review |
| --- | --- | --- |
| 1 accept plan | Integrated spec, full applicable checks, 0C/0I, preserved independent reports | Current evidence is sufficient to review; I-1–I-3 prevent acceptance |
| 2 public RED | Types plus temporary non-success scaffold; 18 TRACE + policy + CLI = 20 real failures; append seven Rules without changing Quotes | Correct intended placement/count; I-1 blocks transition, I-2 weakens failure provenance |
| 3 normalization | Stable maps, complete snapshots, partial dependencies; structural extraction after actual cost check | Matches accepted boundary; do not move actual admission earlier |
| 4 exact helpers/private RED | Three private seams fail genuinely before helpers become GREEN; same-tree proof includes intermediate threshold states | Correct; proof is owed against implemented call sites, not inherited from admitted cards |
| 5 complete tests | All 23 selected exactly once/nonignored/PASS; all legs; runtime clients; CI on Linux/Windows | Correct new-test requirement; preservation needs I-3 |
| 6 discriminate/regress | Eight compiled substitutions with passing controls; full existing/Core gates; remote evidence | Semantic mutant cause remains reviewer-owned; pooled failure issue is I-2 |
| 7 independent build review | Freeze implementation, whole diff, report-before-fold, affected rechecks/final-head CI | Correct; this plan review is not build acceptance |
| 8 land/handoff | Exact accepted merge, ancestry, locked/debug reinstall, four debts closed with evidence; GUI spec later | Stage-2 scope only; later GUI actual-binding/consent/final-result duties remain open |

The historical 19-public count has been correctly replaced by 20: 18 TRACE rows plus the policy/defaults companion plus the CLI companion. Adding three private companions gives final 23. The three private rows are not extra TRACE obligations and are not required to exist at public RED. `PUBLIC`, `ALL`, plan order and current receipt agree. No new holder CLI command or product policy is authorized.

**Complete behavioral case table.**

Each row's Rule cell and focused-spec §10 are binding; the short plan observation is not a replacement. “RED” means the supported positive case must first fail for missing analyzer behavior on the temporary scaffold; it does not prove later legs ran. All cases must subsequently execute at GREEN, with independent expected values before shared-helper parity. Unless explicitly stated, use public synthetic signet Q: tip ID900, height1250000, median time1800000000, lead30, room/horizon None, accept_tip=false, explicit None slots, no own rows, unnamed/non-FIXED. These are planned obligations, not tests currently implemented.

| Test / rule | Complete cases and decided observations | Required discriminator / authority |
| --- | --- | --- |
| catalogue | All ten presets: owner/heir paths {0}/1 and {1}/1; 2of3/heir {0,1,2}/2 and {3}/1; 3of5/2heirs {0..4}/3, {5}/1, {6}/1; gift {0}/1,{1}/1; gift-solo {0}/1; both script forms. Epoch0, one refuge, S+16, catalogue delta52560. Identical Custom receives no implicit delta and required absolute-lock axis is InvalidAxis. | Hand-pinned sets/quorums, no minted output; §10 catalogue |
| mapping | F0 first occurrence 1→0,0→1; F1/F2 add 2→2; local vectors [0,1],[0,2],[1,0,2]; three refuges/six paths/layout19. Stable IDs shared; order/content changes alter basis/association; numeric alias must not mint another seat ID. Zero IDs in separate namespaces and declaration-vector permutation preserve maps. | Nonidentity and alias control defeats identity/append allocator; mapping Rule + leg |
| people_groups | Alice creator A, Bob cosigner B plus executor, Carol cosigner C = three people/four roles/three groups. Reused group across seats/refuges counts1; distinct B IDs count2; root+cold B/D+hot counts4, unused Independent adds1. Explicit empty valid lists count0, Unentered does not; missing provenance need not erase declaration count. | ID-based count, not role/letter/kit/entropy count; people Rule + leg |
| partial | Independently Unentered context/tip/policy/template/rows/group/origin/holdings. Counts and script facts survive unrelated unknowns; missing holdings withholds all holder conclusions. Non-first contexts unavailable with declaration counts retained. Mixed invalid/missing/unsupported uses Invalid > Incomplete > Unavailable while retaining ordered, deduplicated original issues. | No default zero/Never/empty; §4 dependency table + partial leg |
| invalid | Duplicate IDs/names, unknown references, mapping gaps/collisions/extras; malformed custom/rows op/width; shape9, seat33, unit17, slot33, total257; invalid policy/axis/name/own rows; helper holding; missing/duplicate creator or creator second role. Empty refuges incomplete; invalid entries never pruned. Duplicate root/letter IDs invalid before selected indices. Repeated source ID with identical text allowed, changed text InvalidTemplate/InvalidRows; repeated group ID DuplicateId; duplicate roles/unknown person InvalidPeople; unused dependent groups invalid, unused Independent retained. | Valid control before each refusal; invalid Rule + leg; exact issue category/location from contract |
| holds_not_alone | Sole 2of3, creator directly holds one seat: Holds, With(first sufficient other person), not Alone. Ties use first-role person order. | Distinguishes creator label from quorum satisfaction |
| gift_never | GiftSolo; creator explicitly empty, recipient holds independent seat: creator NoHeldSeatOrRegrowPath and signs_nothing, recipient Alone. Two refuges produce two distinct negative records. Missing creator holdings is Incomplete. | No empty-as-missing or vacuous creator conclusion |
| regrow | Seatless creator root B yields Regrow(path1,R:B); two roots on 2of2 return both associations. Root B/D on sole 2of3 B/D/F: Alone but no complete-path Regrow. Later-path fixture has independent A first and rooted B second: Regrow(path2), not early negative. | First qualifying whole nonempty path, not first path or quorum subset |
| root_hot | Root R grows seated B/D, B parent of hot H: root-only creator closure B/D excludes unheld H. Direct B or H grants H; hot-only grants no B. Missing provenance incomplete; SeatGrown/Grandchild/OwnRoot unavailable; unused root/root-grown unseated parent invalid. | Stage-2 closure, not generic transitivity |
| pending_indices | Undetermined supported relationships allow conditional topology; legal index changes basis; Earlier differs from Current+Undetermined. Invalid root window/hot index/words/letter collision and deterministic duplicate refuse. Distinct same-root/same-letter IDs invalid for both pending, one pending, unequal274124/274125 or mixed origins; locate second child. Shared one group at two seats valid. | Root identity independent of chosen index; known declaration count may survive invalid graph |
| timing | Gift Q epoch0 locks1260000/1312560; height1260000 selects1 and1312560/1365120. Custom after1250100 + delta52560 + lead0 gives +100 blocks, band T+57000..T+63000; at lock height reached=true and no Opens Band. Wait144 blocks displays77760 seconds, encoded time unit becomes512 seconds. Strongest height/time/block/time waits retain order; Opens chooses larger converted wait. No axis selects0; u32-max lead widened; separate delta duration/None; tip acceptance does not override impossible data. | Independent arithmetic and raw-vs-display assertions; timing leg |
| no_epoch | Custom after499999999, delta52560, tip height499999999, lead30: known NoQualifyingEpoch, paths Unavailable(NoQualifyingEpoch). Missing/invalid tip and invalid row/member/range are different states. | Never Selected(0) or known empty paths |
| limits | Supported8of16 has12870 signing subsets, one collapsed path, exact quorum8. 8of(15 keys+older) has two collapsed paths with minima8/7. Near-limit3432/6435 and4096/4160 cases are internal, not admission claims. | Real public overflow remains exact; internal cap distinguished |
| invariants | Complete public route establishes fresh unique IDs, immutable slot0 and total mappings. External callers cannot supply arbitrary Card/Walk/Path/CreateRequest or omit network. Private failures owned below. | Renew route-specific proof, external compile-fail clients |
| collaborators | Small exhaustive independent oracle pins minimum number and lexicographic ties, disjoint-path Never, all-union impossibility, signs_nothing. Exhaustion only marks affected cells unavailable; exact answer at budget allowed. | Public control plus private budget, no borrowed STOP-A bound |
| needs | Two held groups on 2of3 give quorum2/Alone and stored-order witness; mixed direct/root and multiple-role union. Ascending deletion gives inclusion-minimal witness, path-major/person-minor output. D/B witness IDs project to actual [B,D]; distinct B IDs project to [B] without group merge. Parent-held hot contributes child ID/letter, including 2of2 with another held seat. Noncreator held RootChild stays in held_groups; only creator root attribution goes to from_roots, in root order. | Independent plan and lossy actual projections; needs leg |
| actual_parity | Fully supplied synthetic signet create succeeds before comparing draft facts; compare all kit copies, raw/typed/CLI output and independent expectations. No-key actual create remains refused/empty. Preserve no-epoch actual convention, both late tiers, callback order/post-callback failure and key-only root qualifications. Include reversed D/B, same-letter groups and parent-held hot projections. | Never compare only two shared implementations; preserve admission/callback boundaries |
| comparison_basis | Exact immutable basis clone; network, origin/index, roles/holdings, order, content, policy, metadata and tip changes reflected. Changing caller strings later cannot mutate returned basis. Snapshot ID alone cannot certify content. Pending details do not impersonate prior values. | Key/consent services remain later GUI; comparison leg |
| policy (companion) | Room None16 vs explicit0; horizon None10, explicit11/63 accepted with an axis,10/64/all-axisless rejected, mixed axes allowed. Lead0/30/u32::MAX widened. None slots1; Classic16+L; Rows implicit0, CRLF/comments/blank lines preserve source/one-based diagnostics; invalid op/width/member/range separate. Prefix slot bases, total256 vs257. Own rows sorted/unique/nonzero/in-bounds with valid nonempty controls. Anchors1/499999999 and500000000/2147483647 plus neighbors, required/redundant/no-delta/unused-delta cases. Catalogue block default survives seconds delta; Custom no inheritance. Names1/40 Unicode scalars valid,0/41/control/edge ASCII space invalid; exact case; FIXED metadata only. | Explicit plan cases implement §3–4; do not make policy companion a new TRACE row |
| plan_analysis_cli_parity | Same synthetic admitted bindings across draft/public facts and actual raw/typed/CLI; independent expected facts; current failures and streams retained. Must exercise draft behavior so public RED is genuine, not an artificial broken CLI control. | Existing CLI parity helpers + new companion; no new holder CLI |
| invariant_faults (private) | Reused IDs, missing map, precise counting failure and collapsed exhaustion injected through real internal pipeline; affected facts unavailable, unrelated facts retained; no literal prewritten PlanFact hook. | LATER-RED before seam implementation; InternalInvariant vs CollapsedPathLimit |
| counting_boundaries (private) |3432 vs6435 lock sets;64×64=4096 vs64×65=4160; threshold prefix states and precise no-witness/error/exhaustion distinction; current public wrapper behavior preserved. | LATER-RED; internal proof tests clearly labelled |
| collaborator_budget (private) | Deterministic exact-boundary answer, one-before-answer exhaustion, impossible union without search, unrelated cells retained; constant65536 and actual unbounded adapter pinned. Caller-local cfg(test) hook. | LATER-RED; mutation of exhaustion to Never must fail |

**Create-input and public-request table.**

There is no proposed `mr create --preview` or holder command to execute. The entry point is a typed API with mandatory explicit network. I read actual create clap/source rather than inventing a no-key create invocation. Existing create still needs admitted keys/roles/policy and retains its application refusals; the new draft API does not waive those requirements. No build/help rerun or wallet setup is needed to validate unchanged CLI spelling in this plan.

| Input / prerequisite | Accepted/default state | Missing, invalid or unavailable state / comparison rule |
| --- | --- | --- |
| Function / worker | `&PlanRequest`, explicit `api::Network`, worker at least `par::STACK_BYTES` | No network default, Io, secret-bearing request, arbitrary tree or admitted card |
| Request identity | PlanId(u64), including0; exact request cloned | Separate identity namespaces; no minted identity inference |
| context | FirstCard | Unentered incomplete; Addendum/Successor/Upgrade unavailable; independent counts retained |
| tip | ID,height,median_time; current Refuse-mode tip validation and explicit accept_tip | Unentered incomplete; impossible/refused tip InvalidTip; notes retain codec order |
| policy | Explicit struct, room/horizon optional, lead/accept_tip supplied | Unentered is not an implicit policy |
| room | None16/CreateDefault; Some(0)0/Explicit | Total layout bound still applies |
| horizon | None10/CreateDefault; Some11..63 with at least one axis | Some10/64 or explicit horizon with no axis InvalidPolicy; mixed shapes allowed |
| lead | u32 including0; widen to i64 ×144 and ×86400 | No truncation; no external clock default |
| refuges | Ordered1..8; one output entry per supplied entry | Zero incomplete; >8 invalid; duplicates index-qualified, never pruned |
| name/fixed | Explicit None name or1..40 Unicode scalars; exact case; bool metadata | Unentered incomplete; controls/edge ASCII spaces/duplicates invalid; FIXED cannot change script/card bytes |
| template | Ten enum presets or immutable placeholder Custom(id,text) | No supplied keys/tree; invalid grammar/typing/sanity/bare-sh rejected |
| source identity/content | Same ID and identical content may repeat | Conflicting text InvalidTemplate/InvalidRows at source; content remains in basis |
| slots | Explicit None, Classic or resolved Rows snapshot | Unentered incomplete; caller resolves files; no path/IO input |
| rows | Rows1 onward with implicit0; canonical operations and source lines | Width/op/count/member/writer structural errors invalid; comments/CRLF not lost |
| axis | Declared options; catalogue omitted blocks52560/CatalogueDefault; Custom None/Explicit | Zero delta or required after-kind without delta invalid; epochs admits unused delta, does not select epoch |
| anchors | Required iff corresponding delta and no same-kind after; height1..499999999/time500000000..2147483647 | Missing required/redundant/without-delta/out-of-range invalid |
| own_wallet | Explicit sorted/unique valid nonzero rows | Duplicate/0/out-of-bounds invalid; no consent implied |
| seat declarations | Stable ID and typed binding for exactly effective seats | Duplicate IDs, gaps/collisions/extra/missing refs InvalidMapping or identity category; group unknown does not prevent pure numbering |
| normalization/layout | Stored-sorted mappings, explicit local maps, base0, prefix slot_base, slots1..32, total=sum+room≤256 | Earlier unknown shape withholds dependent later layout/mappings; caller cannot override derived totals |
| people | Unique IDs and valid unique names; one or more roles per person | Duplicate IDs/names invalid; absent list incomplete; valid empty declaration count0 |
| roles | Request order; one creator with no second role; multiple other roles allowed | Repeated person-role, unknown person, missing/duplicate creator, prohibited holdings invalid |
| holdings | Explicit group-ID vectors; creator/executor may be empty; heir/gift/cosigner nonempty; helper none | Unentered distinct from empty; duplicates/unknown groups/direct Root holding invalid; partial list withholds holder conclusions |
| Independent group | Stable ID, letterA..P; unused explicit group retained | None letter invalid; equal letters do not merge IDs |
| Root | No seat letter; implicitly creator-owned; at least one non-hot grown seat | Root cannot fill seat or be an unused reserve |
| RootChild | Root reference, B..P,24 words, Current/Earlier, Undetermined or legal index | One root/letter identifies at most one child ID regardless of index/origin; every child fills non-hot seat; mask/T6 constraints retained |
| HotChild | Independent or seated RootChild parent;12/24 words; index0..15 or pending; letter may explicitly be None | One active hot child/seat; no hot-parent/cycle; known letter distinct; unused dependent child invalid; unseated parent must be Independent |
| deferred relationship | Explicit SeatGrown/Grandchild/OwnRoot | UnsupportedDependency, never implicit Independent or new-stage implementation |
| counts | Count valid declarations independently of graph/timing | Never omit unavailable paths from total; no entropy/kit equality |
| issues | Nonempty vectors; original location/code; field/list/discovery order, deduplicated | Invalid > Incomplete > Unavailable; no invented issues for unentered fields |
| normalized outputs | Conditional facts plus exact input/basis and explicit maps | No set ID/digest/address/keyed descriptor/kit/plate/admission result |
| actual comparison | Frozen ID-to-shape/key/group mapping; all kit copies; separate lossy letter projection | Public API does not accept actual keys or validate consent; later GUI owns fresh-tip reanalysis and final gate |

**Printed tool-command and advice table.**

The plan prints tool invocations, mode names and exact-name selection, not new recovery advice. Rows below enumerate their executable contracts, including the delegated validation commands. Successful archived execution is reused; expensive commands were not repeated merely for this table.

| Command or instruction | Required input/environment | Expected observation / literal-use review |
| --- | --- | --- |
| `bash scripts/gate-w14s2-plan.sh plan` | Product Git root; pinned local Rust1.85; cargo-nextest/Python/rg; fresh log destination; required shells/tools; local Core/toolkit inputs | Static/spec/stub clients, real missing-test rejection and full existing gates. Supplied run passed; not runtime analyzer acceptance |
| `bash scripts/gate-w14s2-plan.sh baseline` | Step2 types/tests plus seven augmented Rules; exactly20 public compiled tests | Intended20 genuine assertion failures; current self-test transition fails (I-1), pooled assertion validation inadequate (I-2) |
| `bash scripts/gate-w14s2-plan.sh implementation <receipt.json>` | All23 real tests, runtime API, private RED/mutants/proof receipt; same tool prerequisites | Exactly23 PASS plus required receipts, signatures and full surface. Missing receipt exits2. I-1/I-2/I-3 must be fixed |
| Unknown/missing runner mode | Any | Usage exit2; supplied negative verified |
| `python3 -I scripts/w14s2-plan/inventory.py` | Checked plan/spec/TRACE/schema/existing source | Static23/102/44/127/7; not compiled behavior |
| Inventory `--phase baseline/implementation --filter` | Valid static inputs | Exact anchored leaf-name regex for20/23; regex alone does not establish correct module |
| Inventory `--nextest-json ...` and `--require-legs` | Real JSON from matching nextest listing; phase-appropriate TRACE | Reject missing/duplicate/wrong-module/ignored/unselected new tests; required exact additions; I-3 concerns existing owners |
| Inventory `--expect-absent` | Valid compiled listing, zero new tests | Explicit absence proof only; cannot substitute for runtime acceptance |
| Inventory `--run-log ... --exit-code ...` | Captured matching nextest log; exit100 for baseline or0 for final | Exact identities/statuses/Summary checked; I-2 adds individual diagnostics |
| `python3 -I scripts/w14s2-plan/test_inventory.py` | Both pre/post-RED states must be legal self-test inputs | Current14 tests pass only in original phase; I-1 reproduction demonstrates defect |
| `python3 -I scripts/w14s2-plan/test_evidence.py` | Isolated temporary test records | Eight synthetic auditor tests; no product RED/mutant proof |
| `python3 -I scripts/w14s2-plan/evidence.py <receipt.json>` | Version1 receipt; contained/hash-matched artifacts; full ancestor commits; source hashes |20public RED/3private RED/8mutants/8proof sections structurally checked; per-test assertion ownership missing (I-2) |
| Evidence `--runtime-files` | Current tracked crate/manifests/toolchain files | Emits hash map only; no execution assertion |
| `bash scripts/w14s2-plan/signature.sh stub` | Fresh owned scratch worktree; Rust1.85; copied normative stub | Positive and five intended compile failures, no analyzer invoked |
| Signature `runtime` | Real exported API; tracked runtime edits; no omitted untracked crate files | Own scratch snapshot with tracked runtime diff; runtime contract coverage owed until implementation; no shared mutation target |
| `python3 -I scripts/w14s2-plan/clients.py --mode stub/runtime [--negative ...]` | Normative schema and valid mode; negatives CreateRequest/Card/Walk/Path/network | Source generator, not execution. Positive has exact constructors/destructuring/traits/function pointer. Wrong modes fail |
| `cargo check --locked -p mr-codec --example w14_plan_contract_client` | Generated example in owned scratch; correct module for mode | Positive compiles; type substitutions E0308, omitted network E0061; diagnostics must mention intended function |
| `bash scripts/gate-w14s2-plan-spec.sh` | Historical crates unchanged from5b9a17bb | Appropriate in plan mode; prohibited unchanged in implementation mode |
| `python3 -I scripts/w14s2-plan/check.py --self-test` | Immutable spec/stub/row/debt bindings; manual gate only | Seven static negatives; intentionally not imported by skip-eligible CI because it reads FOLLOWUPS |
| `cargo nextest list --locked --workspace --all-targets --all-features --message-format json -E <exact filter>` | Compilable real tests; isolated targets where source mutated | Retains real JSON and diagnostics separately; missing-test probe is successful compilation followed by rejection |
| `cargo nextest run --locked --workspace --all-targets --all-features --no-fail-fast --status-level all --final-status-level all -E <exact filter>` | Correct20/23 filter and compiled tests | Capture once; do not interpret compile errors, timeouts or missing tests as RED/kills |
| Full nextest, doc, fmt, clippy, rustdoc | `--locked --workspace --all-targets --all-features --no-fail-fast` for runtime; doc tests separately; fmt `--all --check`; clippy `-- -D warnings`; rustdoc `RUSTDOCFLAGS=-D warnings`, `--no-deps --document-private-items` | Existing full gate flags match workflow; debug assertions retained, no release shortcut |
| Vendor/TRACE/code-docs/decision/merge checks | Current scripts and allowlists, tracked inputs | Existing executable guards retained; no blanket new allowlist exemption |
| Pinned toolkit manual lint | Built debug mr, toolkit pin c0a99dfb on master first-parent, required lint environment | Verbs/flag tables covered; unchanged advice execution remains in its existing tests |
| Core `scripts/regtest-spend/run.sh <core-bin-dir>` | Actual Core31.1, explicit required environment |31 real ignored-by-default Core tests run; missing Core is not a passing skip |
| `git diff --check` and final-head CI | Actual candidate and tracked changes | Whitespace is not semantic review; macOS skip follows workflow/decision; Windows remains applicable |
| Merge/reinstall/handoff instruction | Prior0C/0I + exact accepted checks; merge ancestry; locked/debug install/version stamp | Stage2 delivery action for parent after acceptance, not authorization for this reviewer or stages3–5 |

Advice lens result: no new holder-facing lead/hint/remedy/recovery command is emitted by this artifact. Planned W-REGROW is qualified information only, W-LOUD consent remains the later GUI's responsibility, and actual kit advice remains covered by existing executable owners. The18 new TRACE rows are kind A API obligations, not text-only pins claiming to execute printed commands. Seven Rule additions preserve this classification. No new run/quote allowlist loophole is introduced. External protocol changes are not proposed and this review raises no external protocol claim.

**TRACE, coverage, schema and preservation accounting.**

All18 original Rule cells equal accepted focused-spec §10 expectations; all18 Quotes are pinned independently. Exactly seven additions belong to mapping, people_groups, partial, invalid, timing, needs and comparison_basis. Each has nonempty fixture/expected/wrong text and the explicit “step2; positive first, remaining legs may be unreached” state. They add cases already decided by the accepted contract, not new policy. Live TRACE currently retains original Rules; required augmentation belongs to RED. I-1 concerns the self-test's phase assumption, not loss of any original Rule/Quote.

The coverage file accounts for all102 body paragraphs/list items/data rows in order. Section9 entries retain later-GUI ownership; §10 acceptance rows retain their own tests; §11 process duties have numbered step owners. Coverage proves textual accounting, not every assertion. The complete44-item schema ownership table follows; full declarations, fields, variants, derives and constant value were compared with the normative stub and external client generator. Owner names are abbreviated by omitting the common `w14s2_plan_` prefix.

| Public item | Assigned owner(s) |
| --- | --- |
| PlanId | invariants, comparison_basis, invalid |
| PlanInput | partial, comparison_basis |
| PlanFact | partial, invalid, collaborators, invariant_faults |
| PlanContext | partial |
| PlanText | mapping, comparison_basis, invalid |
| PlanTip | timing, no_epoch, partial, invalid |
| PlanRequest | invariants, comparison_basis, partial |
| PlanPolicy | mapping, timing, invalid |
| PlanCatalogue | catalogue |
| PlanTemplate | catalogue, mapping, invalid |
| PlanSlots | mapping, invalid, partial |
| PlanAxis | timing, invalid, catalogue |
| PlanRefuge | mapping, comparison_basis, partial |
| PlanSeat | mapping, people_groups, invalid |
| PlanOrigin | pending_indices, comparison_basis |
| PlanIndex | pending_indices, comparison_basis |
| PlanDependency | root_hot, partial |
| PlanSeedOrigin | root_hot, pending_indices, people_groups |
| PlanGroup | people_groups, pending_indices, invalid |
| PlanPerson | people_groups, invalid |
| PlanRoleKind | people_groups, invalid, holds_not_alone |
| PlanRole | people_groups, invalid, partial |
| PlanValueSource | catalogue, mapping, comparison_basis |
| PlanValue | catalogue, mapping, comparison_basis |
| PlanMapping | mapping, invariants |
| PlanLayout | mapping, invalid, timing |
| PlanNormalizedRefuge | mapping, catalogue, timing, comparison_basis |
| PlanEpoch | timing, no_epoch |
| PlanTiming | timing, no_epoch |
| PlanCondition | timing |
| PlanPath | catalogue, mapping, timing, limits, actual_parity |
| PlanHolder | people_groups, root_hot, actual_parity |
| PlanSeatView | mapping, people_groups, root_hot, actual_parity |
| PlanAloneCell | collaborators, holds_not_alone, gift_never |
| PlanAloneRow | collaborators, gift_never, actual_parity |
| PlanRootLetters | regrow, needs, pending_indices |
| PlanNeeds | needs, actual_parity |
| PlanCreator | holds_not_alone, regrow, gift_never, actual_parity |
| PlanRefugeAnalysis | partial, actual_parity |
| PlanCounts | people_groups, catalogue, partial |
| PlanIssue | partial, invalid, invariant_faults |
| PlanIssueCode | partial, invalid, root_hot, limits, invariant_faults, collaborator_budget |
| PLAN_COLLABORATOR_STEPS | collaborator_budget |
| PlanAnalysis | comparison_basis, partial, invariants |

The policy companion expands behavioral coverage without changing the normative schema; schema owners such as mapping/timing/invalid are overlapping obligations, not exclusive implementation partitions.

| Preservation file | Owners | Meaning and limit |
| --- | ---: | --- |
| codec tests/api.rs |11| Ten typed API cases plus FIXED typed parity; callbacks, refusals, streams and actual facts |
| codec tests/jf_items.rs |4| Exact overflow/counting and nontransitive seed grouping; I-3 reproduction targets one |
| codec tests/w14s2_codec.rs |3| Height band, gift kit notes and roles |
| CLI tests/api_parity.rs |4| FIXED, owner/heir, hot-child and no-key parity |
| CLI tests/fi4_shapes.rs |3| Normalization/sorting, unchanged one-shape bytes, same-seed guard/quorum |
| CLI tests/w14s2_cli.rs |86| Holder/root/hot/refuge/timing/role/FIXED outputs and executable advice |
| CLI tests/w14s2_fixed_advice.rs |13| FIXED ordinary/destination/refusal/metadata behavior |
| CLI tests/fj1_hot.rs |3| Parent-kept and seatless hot recipe behavior |
| Total |127| All currently active/PASS; future compiled preservation check still required |

No product or snapshot file changed in this candidate. Body hashes do not cover attributes, module registration, helper/import behavior or external snapshot contents. Whole-diff review must continue inspecting those semantic dependencies; I-3 supplies only the feasible complementary execution check. Matching aggregate totals cannot prove preservation.

**Proof and compiled-mutant acceptance table.**

| Proof section | Required evidence at implementation | Review disposition |
| --- | --- | --- |
| Fresh unique IDs | Actual parsing/unit_walk paths, IDs below template limit, repeated-ID fault | Owed; source extraction must establish it for this route |
| Immutable slot-zero tree | Same immutable evaluated tree used for every fallback | Owed; no arbitrary caller tree |
| Total mappings | Complete local→stored→stable-ID joins, no identity fallback | Owed; nonidentity public case + missing-map fault |
| Collapsed enumeration first | Successful member_paths via member_key_sets before interpreting signing overflow | Owed; distinct4096 caps |
| Injective composition | Independent child ID universes and supported lock-set unions | Owed; prose heading alone is insufficient |
| Intermediate threshold states | Every prefix/DP state, not only final count | Owed; internal3432/6435 and4096/4160 controls |
| Precise failure results | No-witness vs exhaustion vs malformed tree; dependent unavailable state | Owed; preserve current actual wrapper behavior |
| Separate collaborator budget | Draft65536 per cell, exact boundary, actual unbounded | Owed; no STOP-A argument for people subsets |

| Compiled mutation | Required named discriminator | Acceptance qualification |
| --- | --- | --- |
| collaborator-exhaustion-never | collaborator_budget, plus public collaborator control | Assertion must observe unavailable vs Never |
| quorum-all-seats | limits | Exact8 and8/7 expectations, not agreement between shared callers |
| collapsed-known-empty | invariant_faults | Unavailable state, not empty path vector |
| missing-map-identity | mapping / invariant_faults | Nonidentity stable IDs and missing-map propagation |
| no-epoch-zero | no_epoch | Known NoQualifyingEpoch and unavailable dependent paths |
| root-child-index-only | pending_indices | Pending/unequal/mixed-origin duplicates plus shared-ID valid control |
| regrow-first-nonempty | regrow | Later qualifying path2, with sole-threshold negative |
| needs-parent-or-letter-order | needs / actual_parity | Child identity and separately pinned ID/letter projections |

Eight ordered mutation records, matching passing controls, source substitution patches, ancestor checkpoints and current runtime hashes are required. The archive checker cannot prove patch application, command authorship, semantic kill cause or the mathematical proof. In particular restricting patch paths to `src/*.rs` does not itself distinguish production expressions from inline private tests; parent and independent build review must inspect the patch and decisive source assertions. This is an explicitly retained semantic-review duty, not a claim that arbitrary source-path patches constitute proof. I-2 addresses the mechanically avoidable failure-block association gap.

**Deferred items and stopping boundary.**

The existing `w14-plan-spec-r1-trace-totals` Minor remains deferred: the cumulative cells are unchanged and do not affect bounded18-row accounting. No deferred text touched by this plan needs promotion to C/I. Historical FIXED evidence wording and broad W-14 authorization text are not silently rewritten. No new Minor/Nit is proposed. All four `w14-plan-build-N` records and `w14-stage2-presitting-analysis-api` remain open/owed; actual analyzer behavior, route proof, runtime clients, compiled product mutations and later GUI consent/final-result execution are not delivered by this plan or these probes.

Required response scope: fix I-1–I-3, preserve this report verbatim before the response, rerun affected lightweight checker/transition tests and applicable changed-input gates, and obtain independent whole-artifact re-review. Do not repeat the unchanged expensive runtime suite merely for counts. Do not start implementation before the plan is accepted. This reviewer performs no further Stage2 work after this uncommitted report and no stages3–5 work.
