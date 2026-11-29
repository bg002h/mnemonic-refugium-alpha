# W-14 stage 2 public-plan analysis build plan

Reviewed: two independent whole-artifact R2 reviews of0325c664 each returned
0C/0I/0M/0N, preserved verbatim in ece24c3c/328772b6. The revised local gate
and exact candidate CI passed. Final af4109e5 CI/mergechecker passed; PR129
merged11b851a6, with ancestry/equal tree verified.
Acceptance record: `agent-reports/w14-stage2-plan-acceptance/receipt.json`.
Implements
`SPEC_w14_stage2_plan_analysis.md`, accepted by two whole-artifact R2 reviews
of8bd52aed (both0C/0I/0M/0N), reports32636c84/0d75e992. Accepted metadatae12e956e;
PR128 merged633a616029f2c8daefe86342bc90ad5ee436257e after exact-head CI/merge
checks. This plan branches from that merge. Runtime baseline remains5b9a17bb. The original
M15 implementation plan, frozen design and API§3.7 keep their existing meaning.
TRACE rows: the Rule cell and its plan legs are binding. This plan adds no
product decision, CLI flag, printed advice, card-format change or GUI behavior.

## Steps and checkpoints

1. **Accept the plan.** Recheck integrated specification/master ancestry and
   four owned build debts. Complete the checked coverage and test inventories,
   gate selftests and real missing-test discovery probe. Run full applicable
   CI, then two independent whole-artifact reviews. Persist reports before
   responses. Start implementation only after0C/0I and required checks; cut one
   build worktree from the accepted plan. Do not rebase accepted history.
2. **Public RED baseline.** Add the normative types in `api/plan.rs`, the public
   function and the smallest clearly temporary non-success scaffold needed to
   compile callers. It echoes basis/network but fabricates no known computed
   fact. Add18TRACE tests to `tests/w14s2_plan.rs`, register the module once,
   add the policy companion below to the same codec module,
   and add the CLI companion to `mr-cli/tests/api_parity.rs`. Each test first
   asserts its complete supported positive setup, then its required variations.
   Discover/run exactly20 public tests; expected20 behavioral failures, not
   compile/setup errors. Record every actual cause; a discrepancy is diagnosed,
   never forced by breaking a valid control. For every selected RED test, retain
   its own captured failure block and an exact decisive assertion excerpt keyed
   by full binary and module-qualified name. The gate associates an assertion
   panic with each individual FAIL; one test cannot certify another's setup
   panic. Parent review additionally verifies supported setup, intended missing
   behavior and source location: an assertion in setup is not behavioral RED. A first failure does not establish
   later legs. Push this explicit RED checkpoint before implementing results.
3. **Normalize public inputs.** Implement immutable snapshots, declaration
   counts, issue locations/ordering/precedence, first-card normalization,
   rows/axes/layout/tip and per-fact dependencies. Share catalogue expansion,
   numbering/canonicalization and row-text parsing with actual create. Extract
   neutral writer structure after the existing actual cost check; preserve its
   call order. No filesystem, clock, create call or admitted object enters the
   analyzer. Establish complete mappings and fresh immutable slot-0 trees.
4. **Share exact computations.** Add reason-bearing counting results and neutral
   path/quorum/timing/closure/collaboration/witness/creator helpers. At each
   private seam add its companion test with a compilable non-success scaffold,
   capture the genuine assertion failure, then implement it. Actual adapters
   retain their existing no-epoch convention, unbounded collaboration, admission
   and formatting; draft adapters retain explicit errors/limits. Keep existing
   public counting-wrapper behavior while exposing precise internal outcomes.
   Record the new-route proof against implemented call sites, including every
   threshold prefix state. Do not claim the old admitted proof covers it.
5. **Complete and integrate tests.** All23 inventoried tests must compile, be
   non-ignored, match exactly once and pass. Complete every case/plan leg and
   independent expected value, including R1 root identity, later-path Regrow and
   needs projections. Add runtime signature/negative clients and CI compiled
   inventory on Linux/Windows using the existing job-local Python setup.
   Capture each platform's existing full nextest run once with CARGO_TERM_COLOR=never
   and --status-level all --final-status-level all, preserving its exit
   code (including through any tee pipeline); feed that log and an unfiltered
   real listing to --preserved-run-log/--preserved-exit-code and
   --preserved-nextest-json. Keep the separate exact20/23 selection checks.
   Do not rerun the full suite merely to account for preserved names. No CI
   step may import the manual checker that reads exempt FOLLOWUPS. Preserve
   existing expectations and classify any incidental source/test change before
   editing it; never blanket-rebless snapshots.
6. **Prove discrimination and regressions.** Run the owned compiled mutants in
   isolated worktrees/targets with passing controls and assertion-level failure
   evidence. Run the full existing Rust/doc/lint/vendor/TRACE/manual/Core31.1
   gates once and retain logs. Obtain all remote platform CI results. A mutation
   compile failure is not a kill; a missing/ignored/duplicate test is a failure.
   Record exact inventory/counts, input hashes and proof prerequisites.
7. **Independent build review.** Freeze implemented inputs and obtain two
   complementary whole-diff reviews, including cases/advice, input provenance,
   partial states, actual admission/callback preservation and false-PASS risks.
   Read/verify/persist full reports before separate responses. C/I need correction
   and re-review; new Minors/Nits get later owners. Refresh affected checks after
   a fold; final-head CI/merge checker and0C/0I precede integration.
8. **Land and hand off.** Merge the exact accepted head; prove ancestry before
   deleting only merged remote heads, preserving local worktrees. Reinstall mr
   from the exact build merge using locked/debug Rust1.85 and verify its stamped
   version. Close the four build debts and public-plan prerequisite with GREEN,
   review and merge evidence. Keep later GUI consent/final-result obligations
   open. Update `/resume-refugium` records, recheck wallet source/pin and start
   its separate specification; only that phase updates its consumer pin.

One parent implementer owns all steps. Signed/pushed checkpoints include RED
and incomplete work with explicit next actions. New source work stays off shared
mutation caches and `/tmp`. No release/tag, real-wallet/device or system change.

## Exact test inventory and baseline

Codec public tests live in consolidated `mr-codec::codec_tests`, module
`w14s2_plan`. The CLI companion lives in `mr-cli::cli_tests`, module `api_parity`.
Three private companions live in `mr-codec`'s library test binary, module
`plan_analysis::tests`; they are not extra TRACE obligations. The future internal
implementation module is `crates/mr-codec/src/plan_analysis.rs` (with optional
submodules); `api::plan` holds the public types/entry adapter. Internal test seams
remain `cfg(test)` and cannot be supplied by external API callers.

<!-- gate-rows-begin -->
| Test | Owner | Count | Baseline | Decisive observation |
| --- | --- | --- | --- | --- |
| w14s2_plan_catalogue | codec-public | 1 | RED | Six independently pinned paths/quorums; catalogue delta versus raw Custom refusal. |
| w14s2_plan_mapping | codec-public | 1 | RED | F0/F1/F2 typed/stored/local maps, shared identity and six paths; changed order and alias cases. |
| w14s2_plan_people_groups | codec-public | 1 | RED | Three people/four roles; reused/distinct groups, root/cold/hot and unused Independent counts. |
| w14s2_plan_partial | codec-public | 1 | RED | Complete control, each Unentered field, mixed blocking categories, unrelated facts retained. |
| w14s2_plan_invalid | codec-public | 1 | RED | Complete control and every declared contradiction/size/name/axis/role boundary in spec§10. |
| w14s2_plan_holds_not_alone | codec-public | 1 | RED | One held seat gives Holds and first sufficient collaborator, never Alone. |
| w14s2_plan_regrow | codec-public | 1 | RED | First qualifying whole path, multiple roots, sole-threshold negative and later-path control. |
| w14s2_plan_root_hot | codec-public | 1 | RED | Direct-parent/hot closure versus root-only regrowth; no parent from hot; deferred dependency states. |
| w14s2_plan_pending_indices | codec-public | 1 | RED | Conditional topology, source origins, root identity variants and shared-group positive. |
| w14s2_plan_timing | codec-public | 1 | RED | Independent epoch/lock/band/wait numbers; reached condition retained, Opens projection distinct. |
| w14s2_plan_no_epoch | codec-public | 1 | RED | Known NoQualifyingEpoch with unavailable paths; missing/invalid tip and row failures differ. |
| w14s2_plan_limits | codec-public | 1 | RED | Representable8of16 quorum8 and keys-plus-wait minima8/7 past signing-set cap. |
| w14s2_plan_invariants | codec-public | 1 | RED | Complete valid public route and total mappings; public request cannot supply arbitrary analyzed trees. |
| w14s2_plan_collaborators | codec-public | 1 | RED | Independent exhaustive small-set minimum/ties, disjointness and impossible-union negatives. |
| w14s2_plan_needs | codec-public | 1 | RED | Inclusion-minimal witness, ordered group IDs, root attribution and exact lossy letter projections. |
| w14s2_plan_actual_parity | codec-public | 1 | RED | Independent public facts plus actual typed comparison, all kit copies and unchanged failure/callback boundaries. |
| w14s2_plan_comparison_basis | codec-public | 1 | RED | Exact snapshot clone plus normalized changes; no old consent/identity implied by key arrival. |
| w14s2_plan_policy | codec-public | 1 | RED | Explicit/default room, horizon, lead, axes, slots/rows, own rows and metadata; exact valid boundaries plus refusals. |
| plan_analysis_cli_parity | cli-public | 1 | RED | Actual raw/typed/CLI output preserved with the same synthetic bindings; independent expected facts. |
| w14s2_plan_invariant_faults | codec-private | 1 | LATER-RED | Reused IDs, missing mapping, counting failure and collapsed exhaustion are unavailable, never defaults. Shared neutral hot-witness identity/projection, explicitly outside public admission. |
| w14s2_plan_counting_boundaries | codec-private | 1 | LATER-RED | Internal3432/6435 and4096/4160 bounds, intermediate states and no-witness/error distinctions. |
| w14s2_plan_collaborator_budget | codec-private | 1 | LATER-RED | Exact answer at budget, exhaustion before answer, impossible union without search; unrelated cells retained. |
<!-- gate-rows-end -->

Baseline selects the first20 tests only; final acceptance selects all23. Private
companions receive their own RED receipts before each helper's implementation.
No ignored test or generated fake discovery file can substitute for real nextest
listing. The inventory checker rejects wrong binary/module, duplicate/missing
names, ignored tests, unselected matches and truncated discovery.

All spec§10 cases and TRACE Rule cells are required, not only the short inventory
observations. The checked coverage file maps every focused-spec body paragraph,
list item and data row in order to named tests or a numbered process step/later
GUI owner. Public schema fields/variants also have a checked ownership map.
The plan gate rejects missing/stale/duplicate/reordered coverage, unknown owners
and an acceptance row assigned away from its own test. A previously decided
extra case is a plan leg of its owning TRACE row, appended to the Rule cell when
its test is written; a new product choice is an architect STOP, never a plan leg.

## Explicit plan cases

`w14s2-plan-legs.json` pins each of the18 TRACE quotes and original Rule cells
against focused-spec section10, plus seven explicit **plan leg:** entries.
Each entry gives fixture, decisive expected result, RED state and wrong
implementation. Execute each named row with the gate's exact-name nextest
selection (codec_tests/w14s2_plan); append the generated `plan leg:` text to
that row's Rule cell in its step2 RED commit, preserving Quote. The checker
allows the original or exactly augmented Rule while authoring; baseline and
implementation modes require every augmentation. It does not judge test bodies.

The plan-owned `w14s2_plan_policy` companion covers focused-spec section3's
input table and section4's derived layout, sentences without their own TRACE
quote. It is not a new TRACE row. Use Q and a complete supported catalogue
control first (RED on the step2 non-success scaffold). Assert room None=16
with CreateDefault versus Some(0)=0 Explicit; horizon None=10 CreateDefault,
explicit11/63 accepted with an axis, explicit10/64 or all-axisless rejected,
and mixed axis/axisless accepted. Lead0/30/u32::MAX are widened before multiplying
by144/86400. Slots None has1slot; Classic has16+L; Rows add implicit0, normalize
CRLF and preserve source/one-based error line despite comments/blank lines.
Use the existing actual row parser grammar with a concrete valid fixture, then
mutate operation, width and member/range independently. Assert canonical row
operations, per-shape prefix slot bases and total=sum+room, including256 valid
versus257 invalid where other bounds are met. Own-wallet rows are sorted/unique,
exclude0 and obey current bounds; a nonempty valid control precedes each refusal.
Pin anchors at height1/499999999 and time500000000/2147483647, their adjacent
invalid values, required/missing/redundant and no-delta cases; unused delta
requires epochs. Catalogue block default52560 survives a seconds delta;
identical Custom does not inherit it. Preserve names with1/40 Unicode scalars
and case, reject0/41/control/edge ASCII space, and keep FIXED metadata out of
script semantics. Plausible wrong implementations are defaulting explicit zero,
requiring every shape to have an axis, byte-counting names, dropping source
lines, treating rows as including slot0 or copying the catalogue delta to Custom.
Exact types/categories come from the accepted specification; no new refusals
or admission policy are introduced here. Record all subcases' outcomes at GREEN;
a first RED failure does not claim the remaining legs executed.

## Test seams and preservation

Use public synthetic signet data and the spec's Q defaults; no seed material is
an analyzer input. Actual parity may use published fixture seeds/keys through
existing ScriptedIo/recording helpers in codec api.rs and CLI api_parity.rs.
Assert actual fixture admission before comparing facts. Role/name/group/seat
joins are explicit; equal letters or lossy actual needs output cannot establish
identity. Hand-written path sets, threshold arithmetic, dates and set-oracle
expectations precede parity checks so two shared-helper callers cannot share a
false PASS. New worker calls use at least par::STACK_BYTES.

Private fault/budget hooks are caller-local values under cfg(test), never global
mutable state or production switches. Their tests exercise the real internal
pipeline; injected failures propagate through actual PlanFact dependency logic.
A hook that merely returns a prewritten expected PlanFact proves nothing. The
collaborator budget test checks the exact boundary with a deterministic counter;
it also pins the production constant65536 and unbounded actual-adapter choice.
Internal counting fixtures stay explicitly separate from public admissibility.
The private w14s2_plan_invariant_faults companion also owns the neutral witness
projection leg, with genuine private RED before implementation. This input is
unreachable through supported public hot plans: parent group401/letterB grants
hot seat0 bound to child group402/letterH; seat1 has independent group403/letterD;
retained seats [0,1], no root attribution. The real shared production projection
retains planned groups [402,403] and projects actual letters [D,H], never parent
group401 or letterB. It runs below the Needs emission predicate and constructs
no admitted KitCard. This internal fixture proves projection, not admission of
a hot/quorum2 plan; preserve the 20 public/3 private/23 final test inventory.

Runtime signature clients cover the function pointer and all public constructors.
Separate compile-fail clients pass CreateRequest, Card, Walk or Path in place of
PlanRequest (each intended E0308) and omit Network (E0061). The gate builds these
in its own scratch worktree/target from the tracked implementation, captures
compiler diagnostics, and checks the intended error, not just a nonzero status.
No nested cargo build runs inside a runtime test. The old signature stub remains
signature-only; production declarations must preserve its contract.

The existing-test inventory names preservation owners: typed API10, FIXED typed
parity, CLI owner/heir/hot/no-keys/FIXED parity, normalization sorting, jf13 exact
fallback/seed-group checks, stage2 holder/root/hot and snapshot/recipe coverage.
Expected actions are preserve, not rewrite. Entire production suite and Core
regtests still run; this shortlist does not replace them. In plan and implementation
modes, require all127 preservation owners exactly once in real compiled discovery,
in their recorded binary/module, nonignored and selected for the full regression
run, and exactly one PASS each in that run's pre-Summary outcomes. Baseline mode
requires compiled presence/nonignored selection without claiming a new full-suite
run. Match identities, not aggregate counts; reuse the captured full-suite log.
Body hashes and execution complement review of helpers/imports/fixtures/snapshots. New internal precise
counting outcomes must retain old public wrapper behavior and current actual
fallback/ordering where specified. No new code-docs or TRACE allowlist loophole.

## Compiled mutation obligations

| Wrong implementation | Required discriminator |
| --- | --- |
| Exhausted collaborator search returns Never | Private budget boundary plus public collaborator control. |
| Overflow quorum uses number of seats | Limits row's exact8of16 and8/7 assertions. |
| Collapsed failure returns known empty paths | Private invariant faults and public status dependency controls. |
| Missing mapping silently uses identity | Nonidentity mapping and missing-map fault, with stable seat IDs asserted. |
| No qualifying epoch becomes Selected(0) | No-epoch row's exact known timing and unavailable dependent paths. |
| Root-child uniqueness checks only chosen index | Pending, unequal legal and mixed-origin duplicate cases. |
| Regrow stops at first nonempty path | Later qualifying path2 control and sole-threshold negative. |
| Needs witness uses parent or raw actual-letter order | Neutral hot-child projection in w14s2_plan_invariant_faults; admitted reversed D/B and distinct B-group projections in the existing public/parity rows. |

Each mutation is an actual compiled source change on an isolated clone of the
candidate; record exact source substitution, passing control, selected test,
expected decisive assertion and observed failure. Missing mutation anchor,
compile error, timeout or unrelated fixture refusal is not a successful kill.
Restore/verify the candidate after each mutation and preserve receipts. These
are acceptance tools, not product features. A per-source mutation map is written
against actual implementation, not guessed function bodies in this slim plan.

## Gates and evidence

The committed runner is `bash scripts/gate-w14s2-plan.sh` with explicit
`plan`, `baseline` and `implementation` modes. It must fail closed on unknown
mode and retain per-command logs. Plan mode runs static inventories/coverage,
the existing specification gate and deliberate discovery rejection; it does not
claim a runtime baseline. Baseline requires the20 real compiled public tests and
records their genuine behavioral outcomes. Implementation requires all23,
private RED receipts, runtime signature clients, mutation evidence and the full
applicable validation surface. Implementation mode requires a receipt path as its second argument.
`scripts/w14s2-plan/evidence.py` documents its version1 schema and requires
20public RED outcomes, each of the3private RED outcomes, eight compiled source
mutations with matching passing controls, and eight named proof sections.
Receipts include full source commits, per-file input hashes, real nextest
listing/log artifacts and exact decisive assertion excerpts. Missing, stale,
ignored, wrongly selected, compile-failed or hash-mismatched evidence fails.
The checker validates records mechanically; independent review establishes
whether the asserted failures discriminate the intended bugs and the proof is
valid. Synthetic unit receipts never substitute for real build evidence. The shared outcome
checker associates each FAIL with its captured stderr and requires an assertion
panic there. A global assertion marker cannot establish other tests' RED results.
Every FAIL run receipt has an assertions map keyed by "suite full_name", exactly
covering selected names with an exact assertion-panic excerpt from each own block.
A mutation names its intended discriminator and its decisive excerpt must belong
to that test's stderr. Parent and independent review still judge behavioral cause,
not merely assertion syntax. Worker-thread assertions followed by join panics are
valid; missing, duplicate or unassignable captured blocks fail. Final-Summary
repetitions and assertions outside a test's captured stderr cannot supply evidence.

The historical spec gate rejects production changes from5b9a17bb, so implementation
mode must not call it unchanged. Instead validate its relevant immutable spec/
stub/row bindings separately and run real API tests. Use pinned Rust1.85, locked
operations and debug assertions. Full validation includes nextest, doctests,
fmt, clippy, rustdoc with warnings denied, vendor freshness, TRACE quote/runs and
selftests, code-docs/run-decision/merge-check selftests, current pinned toolkit
manual lint and Core31.1. Remote CI covers Windows and the workflow-governed
macOS condition. A skip needs the same workflow's successful run decision.

Static gates do not judge assertion quality, fixture completeness, proof validity,
mutation causes or GUI consent. Named evidence and independent review own those
checks. Once a full gate passes, do not rerun it for counts; rerun only affected
checks after changes/failures and require final-head CI. Existing manual pin
c0a99dfb remains unless a real CLI/text change requires a separately reviewed
manual companion; such a change is outside this plan's intended behavior.
