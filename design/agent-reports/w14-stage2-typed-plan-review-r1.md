**⚠ PLAN/GATE review: 0 Critical / 1 Important / 1 Minor / 0 Nit. The plan gate remains open for I-1.**

Input: `36b0b9d34ac2f058a5c4f805a040c6e126a88425`, branch `build/w14-stage2-typed-results`, Git root `/scratch/code/shibboleth/mr-w14s2-typed-results`. Runtime base: `ac87bc01b2104fdefeadb4f39423acd58b007032`. The worktree was clean on entry and stayed at the input revision. This is an independent first-round review, not review of my own authorship. No findings are attributed to a previous review's fix. Current task authorization governs the review.

Read the workspace AGENTS, `/scratch/code/CLAUDE.md`, target CLAUDE and `coordinator/RULES.md`, architecture/workflow routes and delivery guidance, and the current W-14 handoff/status. The target has no root AGENTS.md. Reviewed the entire 133-line typed-results plan, both inventory scripts, shell gate, and the complete six-line CI change against API §3.7, its normative stub, and all ten W14S2API Rule cells. Also inspected the reused gate's selected steps, existing fixture helpers, test registration, baseline discovery, and saved gate evidence. Semantic specification/runtime compatibility belongs to the complementary reviewer; this report does not certify it.

**I-1 — The typed refusal matrix cannot detect losing all but the first W-LOUD refuge.** Locations: `design/PLAN_build_w14-stage2-typed-results.md:59`, `:89`, `:91`; `design/TRACE_mr_v0_1.md:7809`, `:7811`. The contract in `scripts/api-stub/lib_stub.rs:1635` requires all refused refuges, ascending: the printed lead names the lowest and the bracket names the rest. Both planned typed tests exercise only QMS's `CreatorCannotSpend { refuges: vec![1] }`. None of the other eight typed rows requires a multi-refuge W-LOUD refusal. The existing CLI test covers QMS3's bracket, but never sees the new typed vector.

A typed-only implementation that computes the correct refusal and text, then keeps only `refuges[..1]`, satisfies every explicitly required creator-refusal assertion. The planned generic “wrong failure kind” mutation need not catch this: the variant and its first member remain correct. This is a missing acceptance case for structured data the GUI relies on, not a complaint that implementation tests have not yet been written.

Concrete reproduction and evidence:

- Run `python3 -B -I /scratch/code/shibboleth/w14-stage2-typed-evidence/review-plan-r1/probe_inventory.py`. Its bounded counterexample shows truncation preserves the declared `[1]` expectations but changes `[1, 2]`. This is a coverage argument, not a production mutation result.
- Run `python3 -B -I /scratch/code/shibboleth/w14-stage2-typed-evidence/review-plan-r1/probe_qms3.py`. It reconstructs QMS3 from the existing public fixtures, selects signet, and uses the already-built baseline binary without compiling. The saved argv and shape file are in the same directory. The command exits 1, emits no kit block, and refuses refuge 1 with `(refuges 2 too)`. Thus the missing case is reachable. The executable reports `1068ce19-dirty`; it is the prebuilt executable beside the supplied discovery artifacts, not a fresh build of the review head. Its SHA-256 is `7e69f37435651b0e63feb0253d78149c4406e5adc1b377eedc50366f2e0c68e4`. Git shows no changes from runtime base to input in `crates/`, manifests/lock, toolchain, or manual pin. The first probe assertion expected a different bracket spelling; that harness error and corrected run are retained separately. It is not a product failure.

Exact fix: extend the existing `w14s2_typed_failure_kind` Rule cell and plan coverage entry, keeping ten functions, with signet QMS3 without the override. Require `Some(CreatorCannotSpend { refuges: vec![1, 2] })`, exit 1, empty kits, exactly one forwarded failure callback with that complete vector, and unchanged existing-API result, deferred stderr and immediate stderr. Include its accepted override control with `failure_kind == None`. At implementation GREEN, add a typed-only truncation mutation that preserves the CLI/error text and variant; require this new assertion to fail after successful compilation, while the unmutated control passes. Preserve the actual mutation diff, revision, selected test count and assertion failure. This closes the gap without changing a product rule or inventing another public test name.

The acceptance audit below distinguishes required future assertions from checks already executable at this input. No W14S2API runtime test currently exists.

| W14S2API row (all have count 1) | Required cases and assertions | Review disposition |
|---|---|---|
| `w14s2_typed_kitview_refuges` | QMSF; every kit and every shape; exact seat holder/name/role/seed/seat/path rows and path data | Explicit obligation retained; compare complete collections, not a sampled first kit |
| `w14s2_typed_alone_spend` | X, QOH, TS, X plus helper; Alone/With/Never/empty cells; needs lines; person aggregation across roles | Explicit coverage retained; root needs additionally exercised by the parity row |
| `w14s2_typed_creator_verdict` | X Holds; RG1 path 1/root 1 B; RG2 refuge 2 path 1/root 1 H/root 2 F; admitted QMSF Never, in every kit | Exact expected payloads retained |
| `w14s2_typed_failure_kind` | QMS, exit 1, `[1]`, empty kits, unchanged error output | **I-1:** add refused QMS3 `[1, 2]` and the truncation discriminator |
| `w14s2_typed_band` | QOH path 2 block 1,260,000, dates 2031-12-30/2032-07-16; path 1 empty | Exact boundary datum retained |
| `w14s2_typed_matches_print` | All 20 cases below; existing/typed outcome parity and every field against its printed source, including list lengths, order and repeats | All original cases explicitly incorporated; I-1 concerns an additional absent refusal case |
| `w14s2_typed_callback_order` | Admitted minted → complete kits → other plates → checklist, once each and forwarded; early W-LOUD/invalid-role have no kit/plate/checklist hooks; immediate stderr parity; later failure does not retract | Obligations retained. Actual test must establish its failure occurs after the relevant callback; an early refusal cannot prove retention |
| `w14s2_typed_late_unlock` | Signet QL soft/hard boundaries, override only soft, zero-based actual shape, multi-shape first-refusal ordering, unrelated earlier refusal untyped, result/text parity | Boundaries are inherited from QL: 2,035,417/2,035,418 and 7,294,904/7,294,905; verify the new metadata, not only the legacy messages |
| `w14s2_typed_shapes_errors` | Invalid/duplicate name and fixed, actual line/block, comments/blanks/CRLF/later block, other parser errors untyped, empty kits and parity | Explicit positive and negative classification coverage retained |
| `w14s2_typed_stdout_fields` | Contents/notes/owned and unowned plate lines/checklist byte equality, spaces and numbering, hidden-note placeholder, distinct same-name roles, child's own ms1 letter, repeated letters | Explicit obligations retained; runtime evidence must demonstrate a repeated-letter case actually contains distinct plates |

The full `matches_print` matrix is **20 request variants: 16 admitted, 4 refused**. The plan's reference to the entire Rule cell is substantive; the one test-function count does not reduce this matrix to one run.

| Case | Required distinguishing data / refusal |
|---|---|
| X | Creator/Heir/Cosigner, Own, AnyOf, unlocked path, Holds; alone table |
| X + dave helper | Helper, empty alone cells (“signs nothing”) |
| X with carol boss:I | Refused invalid role; failure kind remains None |
| QOH | Sealed, Who::Alone, Band, alone/never cells |
| QOH with bob gift:A,H | Refused GiftSpendsToday with name bob; empty kits |
| QOHG | Gift and revocable_gift |
| QT | TimeLock("2030-03-17") |
| QMS | Refused CreatorCannotSpend `[1]`; empty kits |
| QMSF | Multiple named/fixed refuges; admitted Never in every kit |
| QMS block 0 name of 41 x characters | Refused ShapesLine `{ line: 1, block: 0 }`; empty kits |
| TS | Two kits for bob, person-level spending union, held-seed needs data |
| TS + bob open | Open card mode while preserving role-specific kit ownership |
| RN | Root with index Some, AfterEachDeposit; shared holders |
| RA | Root with index None on an earlier card; Together |
| RG1 | Regrow with one root; nonempty root_plates |
| RG2 | Regrow with two roots; NeedsLine::from_roots |
| QGFH + dana executor:frank | Executor with letters and without letters; Executor("frank") card mode |
| HC | Hot provenance and hot child's engraved ms1 letter |
| XQ | RequiredWith `{ required: [0], of: 2 }` |
| XG | AtLeast |

For every admitted case the parity obligation includes complete kit contents, plate ownership, notes, refuge records, closing checklist and unowned plate lines. For all 20 cases it includes the existing API's outcome; the refusal-kind expectations are the three named variants above and None for the other cases. Enum presence, a successful call, or typed data rendered by the same new formatter is not a substitute for these assertions. Expected spending data must not merely call the new production view builder again.

RED/GREEN sequencing is sound in principle: the initial RED is explicitly a missing-symbol compilation failure, recorded once. It is not misrepresented as runtime assertion evidence. Once compilation works, the plan independently requires missing-callback, wrong-kind, omitted-kit/holder and wrong-spending-datum mutations, isolated from the production target. Those should respectively fail callback/count/content assertions, classification/payload assertions, complete-collection assertions, and independently expected spending assertions. Compilation failures, unrelated panics or an empty selection do not demonstrate discrimination. I-1 adds the concrete payload mutation missing from those broad categories. Runtime execution and mutation proof remain implementation obligations, not conditions already satisfied by the spec gate.

**Executable results.** Evidence directory: `/scratch/code/shibboleth/w14-stage2-typed-evidence/review-plan-r1/`. The scripts and individual logs are retained there. No expensive stub or full product suite was rerun.

| Check | Observed result and limit |
|---|---|
| `python3 -B -I scripts/test_w14s2_api_inventory.py` | PASS, all 13 self-tests |
| `python3 -B -I scripts/w14s2-api-inventory.py` | PASS, ten unique plan/TRACE rows, count one each |
| Checker against the supplied `baseline-tests.json` | Expected exit 1: first typed row has zero compiled tests. Not a runtime RED and not a plan defect |
| Independent real-schema probes | PASS: synthetic required names added to a copy of the actual JSON are accepted; 100 adversarial variants rejected, ten mutations for each of ten names |
| Adversarial dimensions | Missing, wrong module, duplicate module, wrong binary, duplicate binary, ignored, missing ignored status, unselected, missing selection status, null metadata |
| Phase inventory from actual discovery | W14S2: 89/89 unique, selected, nonignored (86 CLI + 3 codec); W14S2API: 0/10, as expected before RED |
| Discovery totals | 4,484 tests; 4,450 selected/nonignored; 34 ignored/mismatched. These are discovery counts, not test passes |
| Shell syntax and committed diff whitespace | PASS (`bash -n` on both gates; `git diff ac87bc01..36b0b9d3 --check`) |
| Saved spec-gate provenance | All 16 recorded SHA-256 values match: seven input files and nine retained logs. Reused check/clippy/rustdoc and static success as recorded, without claiming fresh execution |
| Bounded QMS3 signet probe | Corrected harness PASS; underlying CLI exit 1 with both refused refuges, confirming I-1's reachable case |

The baseline JSON SHA-256 is `faed453c1c08161702d6ba78b57f17b9e78c30eb9a13b55e6a2b057c6bdf9048`. The checker consumes actual nextest `rust-suites`/`testcases`/`ignored`/`filter-match` fields correctly. Required leaves are counted across suites before enforcing the exact `mr-codec::codec_tests` binary and `api::` module, so a duplicate or misplaced required test is rejected. Its anchored selection expression and matching list/run flags are appropriate. The independent probes found no false PASS in these promised inventory properties. Synthetic-name acceptance proves parser behavior only; it establishes neither test registration in Rust nor useful assertions.

Phase accounting is consistent: W14S2 retains 89 rows, and W14S2API separately contains ten A rows. The six previously specified API obligations were not part of the old 89-row total; adding all ten to the previous total is therefore correct. The checker enforces the new phase membership, equal plan/TRACE inventories and cardinality. Legacy 89-row presence was independently checked here; the new checker does not itself enforce retention of those 89 in future revisions.

The CI change is limited to the Linux test job after its full nextest run: checker self-tests, real JSON discovery with the same workspace/targets/features, then required-test validation. Missing/ignored/unselected/misplaced required tests therefore cannot silently reduce that job's success to a shorter suite. Linux and Windows runtime jobs, conditional macOS, doctests, Core regtest and toolkit-manual jobs remain in place. The run-decision policy remains authoritative for skips. This is source inspection of the hook, not a new remote CI result; Linux-only inventory does not claim platform-specific registration checks on Windows/macOS.

The local implementation wrapper selects old gate steps 1, 2, 4–9 and 13–15: pinned Rust 1.85.0 tool checks, full nextest, doctests, fmt, clippy, rustdoc, vendor provenance, TRACE checks, CI guard self-tests, toolkit pin/lint, and real Core regtest. It excludes obsolete plan probes and uses the new ten-row inventory instead. Core execution retains `MR_REQUIRE_BITCOIND=1` and `--run-ignored all`; the manual step retains the first-parent pin check by default and fails a skipped mr lint. The inherited `TOOLKIT_LINT_REV` override intentionally bypasses that ancestry check, so a diagnostic override run must not be reported as verification of the pinned chapter. Final CI still checks the pin. No dependency, toolchain, card-wire or manual-pin change is scheduled; retaining the manual pin is conditional on the unchanged-CLI contract surviving implementation review.

Secret/network boundaries are appropriate for this review: only published synthetic fixtures were read or executed; the new executable probe uses signet and no node. Historical regtest/testnet fixtures remain historical fixture definitions, not evidence of live-wallet testing. Notes must preserve the stdout placeholder without copying secret-channel content; root/child secret plate strings are not stdout plate lines. No erasure proof is implied. Any newly found secrecy-only defect remains a deferred follow-up under the standing severity rule.

**M-1 — Deferred gate resumability improvement.** `scripts/gate-w14s2-api.sh:19` truncates fixed log names, and `:30`–`:48` reruns all preceding work on every invocation; the old gate's resumable `GATE_STEPS` interface is forcibly replaced by the full selected list. For example, repairing only a missing Core prerequisite after the full suite passed causes the wrapper to run the stub, exact rows and full suite again and overwrite prior evidence. Individual old-gate steps can be invoked manually, so this is a tooling efficiency issue, not a false-green finding. Suggested owner: post-stage-2 validation tooling; status `deferred-minor`. Add documented resume/aggregation support with revision and input identities, retain successful logs, and invalidate evidence when relevant inputs change. Do not fold this Minor into the current correction. The coordinator/handoff and signed checkpoint requirements already provide durable task-level continuation.

Only this review report was added inside the product worktree; scratch scripts, fixture files and logs are under the assigned evidence directory. No product files were modified, no worktrees created, and no commit or push was made. The parent should persist this report verbatim before folding I-1; the deferred Minor can be recorded in FOLLOWUPS by its owner.
