r1: 0C/0I/0M/0N

Independent whole-diff implementation review, slice 2: contract and test discrimination. Reviewed the complete change from `ac87bc01b2104fdefeadb4f39423acd58b007032` through `e13ad9974c1190ab54b01831ab8d89cbd55a1d53`, on `build/w14-stage2-typed-results` in `/scratch/code/shibboleth/mr-w14s2-typed-results`. The earlier b169 target is superseded. This is a finding count for this review, not a count of the inherited backlog. No new candidate C/I/M/N was found; inherited dispositions appear below. No implementation correction is requested by this slice.

The implementation was authored by the current implementation session at xhigh. This reviewer did not author it, delegate work, or use descendants. Runtime algorithm and execution-order acceptance belongs to the complementary slice; I inspected the changed runtime interfaces and formatting paths to assess the contract and tests. This report does not substitute for that slice or authorize integration.

Read the assigned coordinator brief, workspace AGENTS, ancestor `/scratch/code/CLAUDE.md`, target `CLAUDE.md`, coordinator rules/current typed-results status, architecture instruction routes and relevant source-map material, API specification §3.7, normative stub, accepted typed-results plan, all ten W14S2API Rule cells, implementation/mutation evidence, and relevant prior reviews/FOLLOWUPS. The target has no root AGENTS.md. The worktree was clean at e13 on entry. While this review was finishing, the controller advanced HEAD to `db3081600bda4d2e5788d5b3fa376177f09062a2`; I verified that its entire delta from e13 is the other slice's report. Product, tests, contract and gate inputs therefore remain the reviewed e13 inputs.

**Evidence and provenance.** Review entry is satisfied by coordinator commit `f5e0399a` and `coordinator/evidence/w14-stage2-typed-e13ad997/README.md`. I independently read the retained records and recomputed every one of the 34 SHA-256 entries in its `gate.json` against `/scratch/code/shibboleth/w14-stage2-typed-evidence/implementation-e13ad997`. All matched. I also recomputed all control-log, mutant-log and mutant-diff hashes in the seven-case committed mutation manifest and the additional executor-holder manifest: all 18 matched. These checks inspected existing evidence; they did not rerun a suite.

| Evidence | Verified result and scope |
|---|---|
| e13 `exact.log`, `compiled.json`, `compiled.log` | Ten exact W14S2API tests passed. All ten names occur once in `mr-codec::codec_tests`, under `api::`, unignored and selected. The 4,485 skipped tests in the exact run are the filter complement, not the full-suite result. |
| e13 `full/nextest.log` | 4,461 passed, 34 skipped. I separately reconciled all 89 legacy W14S2 TRACE names with compiled discovery and their PASS lines in this log: 89/89 present and passed. |
| e13 `full/doctest.log`, `full/regtest.log`, `full.log` | Three doctests passed; all 31 selected Core 31.1 tests passed with zero skipped. The summary distinguishes these from the ordinary suite's skipped tests. |
| Other entries in `gate.json` | Signature stub, inventory/self-tests, fmt, clippy, rustdoc, vendor, TRACE/self-tests, CI-decision self-tests, code/docs and pinned manual checks passed. This is the supplied completed gate, independently checked against its retained logs. |
| Receipt `ci.json`, `merge-check.log` | The snapshot explicitly names e13. Ten check conclusions are SUCCESS; macOS is SKIPPED, with run decision SUCCESS. This is review-entry CI evidence, not a fresh merge-time check. |
| `b1699d2114390944bd3dda98adc60aff483247b6..e13ad997` | No runtime source or dependency change. The test delta adds executor-holder discrimination and additional invalid-name legs; the remaining changes preserve evidence/handoff state. The seven b169 mutations remain applicable to the unchanged runtime. |

The original missing-symbol RED is compilation evidence only. The later capture-only RED and the compiled mutation failures are different evidence classes. I did not count missing symbols, inventory rejection, a compilation failure, or an empty selection as a killed runtime mutant.

**Public surface and field comparisons.** A read-only declaration comparison, ignoring comments and whitespace, found all 14 declarations in `api/typed.rs` and `TypedOutcome` identical to the normative stub in their derives, field/variant names and types. I separately inspected the `create_typed` signature and the four default `Io` method signatures/forwarding. The existing request's `accept_late_unlock` and false default are represented in the stub. There is no new request admission path, dependency, wire format or CLI flag.

`crates/mr-codec/tests/api.rs:380` compares typed and existing API code, full stdout, deferred stderr, immediate `Io` stderr, successful result/card values, and failure code/message/keep. It also compares forwarded callback events and payloads between those calls. These are two calls on the candidate implementation: this establishes API equivalence, not a differential execution against the old binary. The unchanged legacy CLI tests, recorded full gate and source comparison supply separate regression evidence. The pre-existing API fixtures/helpers/tests from `const REC0` onward are byte-identical to the base; no legacy expectation was changed to make the new behavior pass.

| Mapped data | Discriminating comparison at e13 |
|---|---|
| `TypedOutcome::outcome`, `failure_kind` | Complete existing-API result/output comparison above; explicit success/refusal kinds in every matrix case, exact payloads in refusal rows. |
| `kits`, `KitView::{name,role}` | Entire ordered header vector equals the returned kit vector (`api.rs:425`). Successful matrix cases require nonempty kits and a minted card. QMSF independently requires exactly two kits and their roles. Executor `letters` is checked explicitly, since both values print the same header word. |
| `KitView::{lines,notes}` | Exact stdout slices between header, notes heading and notes end, including indentation/order. The heading is excluded. No trim is used for these comparisons. |
| `KitView::{ms1_plates,mk1_plates,root_plates,card_mode}` | Engraved label instructions supply sorted ms1 letters with repetitions; body lines supply mk1 seats, root numbers and bag/executor/open modes. Explicit variants and repeated-letter/child-plate legs supplement these comparisons. |
| `KitView::plate_lines`, `other_plate_lines` | Full ordered named-ownership subset and its complement, through the keep-old-extra-plates line; per-role labels are used for repeated names. Comparisons include vector lengths and preserve duplicate lines. |
| `closing_checklist` | Full nonempty stdout item vector, including the literal `  - ` prefix; callback equality is also checked. |
| `KitView::refuges` | Number of structured refuges equals all parsed refuge headers; every kit's complete refuge vector equals the first kit's. QMSF independently pins two shapes. |
| `RefugeView::{shape,display_id,name,fixed,epoch,revocable_gift}` | Exact refuge header, named table headings, fixed line, epoch heading and G17 presence (`api.rs:599`). Shape indexes are independently checked against order; QMSF pins names/fixed flags and epoch zero. |
| `PathView::{number,seats,quorum,who,opens}` | Full ordered printed path vector, including every seat and holder, quorum and every opening component. Numbering and the quorum relations for Alone/Together/RequiredWith are asserted. All five Who variants and all Opens variants have admitted cases. |
| `SeatView::{seat,holder,seed,seed_fingerprint,paths}` | Complete ordered table-row vector, not a partial search. SeedForm payloads and qualifiers reconstruct the seed column. Hot requires no qualifier. Executor holder rows additionally require `letters=true` and a corresponding declared kit role (`api.rs:772`). |
| `AloneRow::{person,cells}` and AloneCell payloads | Complete ordered table rows; nonempty cell vectors have one cell per path. Exact X/QOH/helper vectors and TS person-level aggregation add independent expected values. |
| `NeedsLine::{path,keys,person,held,from_roots}` | Complete ordered needs-line vector, with every held letter and root/letter group; TS pins the entire expected record, and RG2 exercises root-derived reasons. |
| `RefugeView::creator`, CreatorVerdict payloads | Warning lookup by refuge plus exact regrow path/root-letter command data; equal in every kit. Dedicated assertions pin Holds, Never, RG1 and RG2. No-warning/Holds is not the sole oracle for all cases. |

The text oracle is test-side grammar, not a call to the production view builder or formatter. Production deliberately shares some facts/formatting between data and output, so text equality alone cannot prove those shared computations correct. Independent expected vectors/date values, unchanged older expectations, mutation assertions, and the runtime slice are necessary complements. I found no claim that the inventory or string oracle alone proves spending authority.

The outer matrix checks `cases.len() == 21`, expected exit code and failure kind before its success/refusal branch. Successful cases pass the complete header/vector oracles. Refusals require empty kits, other plate lines and checklist. Thus deleting a kit/holder cannot disappear into an empty loop. The local QOH loop in the alone-spend row is also backed by explicit successful QOH assertions in the band row and matrix; I did not treat an isolated loop as proof of successful admission.

**All 21 matrix cases.** These are the cases actually constructed and dispatched in `w14s2_typed_matches_print` (`api.rs:1201`), not just names in TRACE. There are 17 admitted and four refused cases. New requests use published/synthetic material and Signet.

| Case | Expected result and distinguishing data |
|---|---|
| X | Success; Creator/Cosigner/Heir, Own seeds, AnyOf, minimal With companions, Holds. |
| X-helper | Success; fourth helper kit and a `signs nothing` row with empty cells. |
| X-boss | Exit 1, no typed kind or kit collections; invalid role. |
| QOH | Success; sealed heir, two alone paths, Never cells and exact height band. |
| QOH-gift-all | Exit 1; `GiftSpendsToday { name: "bob" }`, no kits. |
| QOHG | Success; delayed gift and `revocable_gift=true`. |
| QT | Success; `TimeLock("2030-03-17")`. |
| QMS | Exit 1; `CreatorCannotSpend { refuges: [1] }`, no kits. |
| QMSF | Success with override; named Family/Bob's gift refuges, fixed second refuge, admitted Never, no failure kind. |
| QMS-long | Exit 1; 41-character first name gives `ShapesLine { line: 1, block: 0 }`. |
| TS | Success; distinct heir and gift kits for bob, person-level union and held-seed needs line. |
| TS-open | Success; bob's two role kits are Open. |
| RN | Success; current root provenance `index: Some(_)`, relative opening, repeated holder rows. |
| RA | Success; actual RN-based addendum, new own seat, earlier-root provenance `index: None`, Together. |
| RG1 | Success; nonempty creator root plates and exact `Regrow { path: 1, letters_per_root: [(1,"B")] }`. |
| RG2 | Success; three refuges, root-derived needs and refuge 2's exact `[(1,"H"),(2,"F")]` regrow payload. |
| QGFH | Success; erin Executor(true), frank Executor(false), dana's `Executor("frank")` card mode. Holder boolean is independently constrained. |
| HC | Success; actual hot derivation and Hot seat form with parent B/length 24. This original fixture holds the parent plate; it is not miscounted as the child-plate discriminator. |
| XQ | Success; `RequiredWith { required: [0], of: 2 }`. |
| XG | Success; AtLeast form for grouped signing conditions. |
| qualified | Success; two B references with qualifiers `00000000` and `5d388376`, retained in distinct seat rows and counted as two references. Zero is display metadata, not verification evidence. |

**Ten TRACE obligations and added edge legs.** All ten rows are Kind A, Phase W14S2API, with one exact compiled function each. The six original obligations remain present; the four clarifying rows extend them.

| Row suffix (`w14s2_typed_`) | Additional evidence beyond the matrix |
|---|---|
| `kitview_refuges` (`api.rs:942`) | Exact two-kit/two-refuge QMSF checks, complete SeatView vectors and path-holder vectors, exact quorum and Who assertions. |
| `alone_spend` (`:1011`) | Complete X/helper and QOH Alone/With/Never vectors; TS exact needs record with H/I and bob aggregated once. |
| `creator_verdict` (`:1101`) | Holds/Never and both exact regrowth payloads in every returned kit. |
| `failure_kind` (`:1149`) | QMS `[1]` and QMS3 `[1,2]`, exit 1, no kits, exactly one forwarded complete failure. Both override controls succeed without a typed/forwarded failure. |
| `band` (`:1182`) | Empty unlocked path; exact block 1,260,000 and dates 2031-12-30/2032-07-16 for path 2. |
| `matches_print` (`:1201`) | All 21 cases above and every mapped field, including same-letter qualifiers and executor booleans. |
| `callback_order` (`:1517`) | Admitted event sequence exactly minted/kits/other/closing; each forwarded collection equals the final returned collection. Missing-key request retains exit-1 ordinary refusal and API output parity with no events, empty collections and no kind. W-LOUD has no kit/plate/checklist hooks; invalid role has no events. |
| `late_unlock` (`:1569`) | Six single-shape boundary/override cases, six two-shape cases, and two guard-precedence cases. Soft threshold 2,035,418; hard threshold 7,294,905. Tests both preceding blocks, permits only soft override, selects actual shape 1, and keeps shape-0 soft refusal ahead of a later hard refusal. Small-delta precedes soft refusal but follows same-shape hard refusal. Every case compares the complete forwarded failure vector, including no callback on accepted/unrelated errors. |
| `shapes_errors` (`:1695`) | Ten classified inputs: length, leading/trailing space, TAB, duplicate across blocks, duplicate name within block, invalid fixed value, duplicate fixed, CRLF/comments/blanks, and later block line 7/block 1. Each checks exact kind and exactly one forwarding call. Unknown block key is an untyped control. |
| `stdout_fields` (`:1742`) | Two separately owned bob kits; same-letter two-plate repetition; public secret-note placeholder with hidden word confined to the expected channel; real stored-path keys for a renumbered template and exact typed-seat strings; additional `alice=creator:B,hot` request holding two actual plates with a child letter different from B. |

The capture-retention unit in `src/api.rs:284` calls real Capture methods and `finish_typed` with a synthetic later Failure; it proves stored callbacks survive failure and the authoritative result remains failed. It does **not** establish an admitted create request that reaches a later failure. Similarly, the callback integration row proves event order/completeness, while placement immediately before the epoch-axis block is established by source inspection at `app/create.rs:4061`, not by observing deferred Report writes from inside Io. These are disclosed limits, not additional runtime claims. Earlier template output and later fallible root calls remain part of the agreed boundary.

**Mutation discrimination.** I read each saved diff and complete failure log. Each control passed all ten rows. Each mutant compiled and selected exactly one test, then exited 100 with one assertion failure. The later outer-thread `unwrap` panic is propagation of the assertion, not its cause.

| Mutant | Selected test suffix | Actual discriminating failure |
|---|---|---|
| Missing `record_kits` call | `callback_order` | `an admitted fixture must actually exercise kits` at b169 `api.rs:403`. |
| Wrong gift failure variant | `matches_print` | QOH-gift-all: LateUnlock(0) versus GiftSpendsToday(bob), b169 `:1397`. |
| Drop final captured kit | `kitview_refuges` | Kit count 1 versus 2, b169 `:936`. |
| Drop first holder row | `kitview_refuges` | One SeatView versus the complete alice/bob vector, b169 `:951`. |
| Increment quorum | `kitview_refuges` | 2 versus 1, b169 `:984`. |
| Truncate only captured CreatorCannotSpend payload | `failure_kind` | `Some(...[1])` versus `Some(...[1,2])`, b169 `:1154`; variant, forwarded original datum and CLI/error text are preserved by the mutation. |
| Replace actual hot-child plate letter with parent | `stdout_fields` | `['B','B']` versus `['B','M']` at label-projection comparison `:515`. |
| Force executor-holder `letters=false` | `matches_print` | QGFH reaches `an executor holder must list seed material`, e13 `:778`. |

The first seven diffs/logs/control/runner/state are committed under `design/agent-reports/w14-stage2-typed-mutations/`; their manifest base is full b169. The eighth diff/log/control/state are in the coordinator receipt's `executor-mutation/`, base full e13. The logs and diffs support the claimed kills; no false PASS or unrelated compilation/runtime failure substitutes for an assertion. No claim is made that these eight mutations exhaust possible defects.

**Inventory, signature and gate coverage.** `scripts/w14s2-api-inventory.py` requires ten unique plan rows with count one, exact matching TRACE names/kind/phase, and one nonignored selected test in the required binary/module. Its 13 adversarial self-tests include missing, duplicate, wrong binary/module, ignored, unselected, empty discovery, plan/TRACE mismatch and dropping a row from both documents. The Linux CI hook follows the full nextest run and validates actual unfiltered compiled discovery. The local gate validates discovery with the same exact filter used for the ten-test run. I inspected the implementation and actual e13 JSON, not only the self-test count.

The wrapper runs spec checks and, in implementation mode, exact API rows plus inherited full-gate steps 1, 2, 4-9 and 13-15. The omitted old phase's plan-time inventory/probe steps are explicitly excluded; this is not a skipped runtime suite. Windows and conditional macOS rely on CI. The signature script compiles a separate stub and cannot alone prove production surface parity; the independent declaration/source comparison above addresses that limitation. It does not compile the historical CLI stub. Static TRACE checking does not establish that a test asserts its Rule cell, and historical allowlisted gaps are not converted into newly covered command runs.

**Advice/input lens and command execution.** The candidate extracts shared report formatting and W-REGROW data without intentionally introducing new command words. No legacy CLI test, snapshot/vector, normative mr specification, CLI flag or manual pin changed. The pinned manual remains `a1813bfe` as reported by the gate. Manual lint checks verbs/flags, not all advice semantics.

| Affected emission family | Required inputs and separate execution evidence |
|---|---|
| W-REGROW `mr child --network ... --letters ... MR1_CARD` | Actual current card strings, each root's own selected letters, correct root plate and passphrase on stdin. `w14s2_wregrow_one_root_runs`, `w14s2_wregrow_two_roots_runs`, `w14s2_wregrow_addendum` and the mixed-order row extract printed commands, substitute card strings and execute them. One-/two-root success and wrong passphrase/plate refusals remain exercised. Their relevant PASS records are retained in the e13 full log. |
| Kit plate instructions and later-kit lines | Actual seat xpub/path, stubs, current kit label, and later-card context are still passed to the same formatter. Typed tests compare the full printed lines and distinct per-role ownership; inherited gift/root/later plate-check and mk-encoding tests provide separate command/plate evidence. A matching returned string is not itself an engraving execution. |
| Closing checklist `mr verify` forms | Open-kit form supplies card, network, the holder's seed, kit plates and seat checks; sealed/executor form supplies the holder's seed and generated seat-key lines. `w14s2_closing_checklist_runs` executes both forms. One-seed and addendum extra-plate tests execute their separately filled printed commands. |
| Re-mint/override advice | Existing create inputs, keys, roles, tip and only required consent flags remain necessary. The API tests use actual admitted inputs and compare outcomes; `w14s2_late_unlock_remint` and existing CLI rows retain command execution. Missing keys continue to refuse and provide no draft view. |

The three new `not printed` entries in `scripts/trace-runs-rows.txt` describe API field/callback comparisons, like the existing `w14s2_typed_matches_print` classification. They do not remove command execution from the inherited CLI rows or add a runs allowlist exemption. I checked the extraction/execution helpers and relevant retained PASS entries. No new command was run by this reviewer, and no universal advice-execution claim is inferred from these data-comparison rows.

**Explicit inherited reconciliation.** The following are dispositions for the controller's completion/status accounting, not edits to FOLLOWUPS or authorization to correct unrelated Minor/Nit text. None is a new candidate finding and none has become C/I in this slice.

| Existing entry/item | Disposition at e13 and owner |
|---|---|
| `refuge-name-bidi-format-chars`; related historical r1 S2 M8 | Remains a deferred Minor display-policy issue. `name_refusal` still uses the frozen `char::is_control` predicate; typed `name` faithfully retains the accepted string and no sanitization guarantee is added. The typed-results representation introduces no new admission or identity defect. Carry the remaining display decision to the **stage-2 GUI specification**, before its rendering rules are finalized. This API review does not close the display concern or broaden name rejection. |
| `w14-stage2-spec-r2-deferred-minors`, S3 M-1: codec test placement/CLI fixtures | The implementation obstacle is resolved: `tests/api.rs` is already registered, local request helpers supply every required published fixture, all 21 cases compile/run, and the accepted typed plan explicitly permits fixture parameters/helpers here. Outcome parity uses `api::create` and Report output, with CLI execution covered separately; it is not presented as a subprocess comparison inside codec tests. Historical placement/no-copy wording is not a remaining implementation blocker and needs no source relocation. Controller can mark the operational obligation satisfied; any historical prose cleanup remains documentation maintenance. |
| Same entry, S3 N-2: Phase W14S2 | Closed by the distinct W14S2API phase and ten-row inventory; all 89 legacy W14S2 rows remain separately accounted for. |
| Same entry, S3 N-1: “both” callbacks | Previously closed and still closed: current §3.7 names four methods and TerminalIo retains their defaults. S3 M-2/corpus naming and N-3/preset prose are unrelated unchanged historical bookkeeping, not typed-results work. |
| `w14-stage2-spec-r3-deferred-minors`, S3 M-1: repeated name/fixed scope | Closed at contract and implementation level: both duplicate branches record ShapesLine; exact line/block and forwarding assertions include duplicate name and fixed entries. |
| Same entry, S3 N-1: incomplete illustrative `other_plate_lines` parenthesis | Remains deferred Nit for **API documentation maintenance**. The normative complement definition and actual `plate_lines`/ownership complement include the hot-path handover line; `kitrun.rs:492` retains it. The old illustrative stub list still omits that example. No runtime omission or new narrowing was found; do not silently edit the historical prose in this phase. |
| Same entry, S3 N-2: FOLLOWUPS type list omits RoleKind/CardModeView | Remains deferred Nit for **FOLLOWUPS/documentation maintenance**. Both public types exist, match the normative stub and are exercised. The incomplete historical summary does not remove them from the contract. Completion accounting may record this disposition without rewriting that unrelated summary. |
| Historical r1 S3 M1, escalated timing must-decide in `w14-stage2-typed-results` | Architect decision is implemented at the required boundary; complete payload/order and early-refusal tests pass. The limited synthetic retention test is accurately described above. This closes the assigned timing obligation, subject to the complementary runtime review. |
| Historical r1 S3 M2: notes/numbering/hidden text and hot plate identity | Closed by explicit contract plus exact string, hidden-placeholder, renumbered-key and actual child-plate tests. The rejected parent-for-child mutation establishes the child distinction. No extra hot-child field is needed under the accepted contract. |
| Historical r1 S3 M3: arbitrary `height_band` at/below tip | Remains deferred Minor for **GUI/date-helper contract work**. Actual refuge opening extraction still filters reached heights before calling it; no arbitrary-height preview guarantee was added. No escalation follows from this representation change. |
| Historical r1 S3 N3/N4 and older count/help/probe bookkeeping | CLI-stub compilation wording and stale status text remain historical documentation Nits; current gate limitations are explicit. No current acceptance count relies on old prose counts. Controller owns status reconciliation; this review does not correct unrelated historical text. |
| Historical r1 S1 M12 and r1 S2 M9 secret-handling observations | Remain follow-ups under the standing non-gating secret-handling ruling. New stdout placeholder assertions pass. No private wallet material was used, and no secret-erasure guarantee is claimed. |
| `w14-typed-gate-resume` | Remains deferred Minor, **post-stage-2 validation tooling**. Fixed log names/resumability are an efficiency/evidence-management limitation; the actual retained e13 logs and hashes are complete. No tooling fold is requested. |

Other touched older test gaps were regraded without silently closing their broader claims: relative-TIME and combined opening components, G17's all-seats negative discriminator, the only-letterless-executor checklist case, broader control-character/name cases, and legacy inventory/TRACE bookkeeping remain inherited coverage Minors where their specific legs are still absent. New TAB/space/duplicate cases and exact typed field comparisons improve coverage but are not evidence that every old mutant is now killed. Source extraction preserves the relevant existing predicates; no concrete new wrong output or failing printed command was found. The typed API inventory closes omission risk for its ten rows, not every older test in the repository.

`w14-fixed-refuge-migration-advice` remains **ungraded here**, pending its separately owned architect disposition. This PR preserves its existing advice and does not resolve the FIXED/no-migration tension; data parity cannot establish that advice's correctness. The separate pre-sitting analysis API remains an open prerequisite before the GUI spec; missing-key create is not that API. The unrelated verify-only-filled Critical remains assigned to the next mr batch. None is silently closed, reclassified, or charged as a new defect in this candidate.

The likelihood ruling was applied as written: no wrong result or failing printed command was downgraded for rarity. Remaining documentation/coverage/display follow-ups above have no demonstrated new failing holder command or wrong computed fact; they are not severity reductions of a reproduced candidate correctness defect. Secret leakage remains non-gating by the explicit ruling.

The STOP-A source argument is reused only for the existing admitted-card, unique-node-ID, slot-0 path: `refuge_views` still enters through `refuges`/`member_key_sets(epoch, 0)`. Neither this review nor these tests extends it to hand-constructed trees, duplicate IDs or a future public-plan analyzer. The algorithmic proof remains the runtime slice's concern.

Only read-only source/evidence inspection and small in-memory metadata/hash/declaration checks were performed in this review. No full suite, build, node, runtime mutation, isolated worktree or target directory was started; no real wallet secrets or key contents were read. I wrote only this report in the main target, uncommitted. No source/test/spec edits, commits or pushes were made by this reviewer. No reviewer-owned probe or background job remains running. Preserve this report verbatim before any separate fold or completion bookkeeping.
