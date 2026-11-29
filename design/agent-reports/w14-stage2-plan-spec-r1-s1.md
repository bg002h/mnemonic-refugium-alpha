r1: 0C/3I/1M/0N

**Verdict: changes required.** Independent whole-artifact specification review of draft MR PR128. Primary lens: Rust/schema usability, immutable snapshots/defaults/identity and partial-fact propagation; first-card normalization/layout; structural versus admission boundaries; unique-ID/counting/DP prerequisites and exact fallback semantics. Two Important findings are specification defects; the third is the parent-supplied, independently inspected CI failure. No implementation acceptance is claimed.

**Inspected inputs and method.**

- Product root `/scratch/code/shibboleth/mr-w14s2-plan-analysis-spec`, branch `spec/w14-stage2-plan-analysis`, exact candidate `e1fce03164568df3954df55164d8d2c5d42395db`. Clean on entry and immediately before writing this report. Runtime baseline `5b9a17bb42f2037449ef0e4026f1dddfebf86aca`; no candidate changes to production crates, Cargo inputs, vendor or workflows.
- Coordinator ruling `4375b69771af3a0536babe112ee8c92f91fa2182`, all six answers/nine obligations; domain ruling `6f618c7d80ca863a5e3989a8689169015c7b1f44`, all three answers. Compared both preserved reports with their current files: identical. Read frozen design §10 and its `97019092` authority, applicable ancestor/product guidance, live coordinator rules, assigned brief/review template and Refugium architecture workflow/source routes/delivery receipt.
- Wallet independently checked at `f081c7bea12c9328c118575b8fe0ecdfcf054997`, clean `main`; its lock still resolves mr-codec `eddde265af1b68d3d1e3b463c0ce004537af01d1`. No fetch or pin update.
- Read all 504 lines of the focused specification, all 411 lines of the plan stub, the signature/include/checker additions, API/main-spec insertions, all 18 TRACE rows/four debts, complete gate/checker/oracle/fixture files, handoff/progress and new evidence receipts. Independently compared main/API text outside the additions with the runtime baseline: byte-preserved. Inspected relevant runtime normalization, row/evaluator/guard, root/hot, holder/creator and counting code directly.
- Verified all eight input hashes and all six decompressed-log hashes in the plan-spec preflight receipt. Inspected the retained five-test PASS, negative-test evidence and initial failure classification. These are historical preflight results, not a fresh candidate-wide PASS; I-1 explains the tracking-dependent gap. The separate signature receipt and inherited FIXED completion remain evidence for their stated scopes only.

Methods were source/contract analysis, bounded local reads, Git comparisons and in-memory hashing. No new Rust build, analyzer call, production-suite rerun, shared-gate rerun, Core/device/wallet operation or external service operation. No new executable public-plan implementation exists to test. The examples below are specification counterexamples, not claimed observations from a running analyzer. Only this uncommitted report was written; no source/ledger edits, commits, pushes or agents.

**I-1 — Known parent input: the tracked candidate fails its mandatory code/docs guard.**

Locations: `scripts/w14s2-plan/check.py:18,57,70`; `scripts/gate-w14s2-plan-spec.sh:9–15`; `ci/code-docs-check.sh:87–103`; `.github/workflows/ci.yml:108–110`; `design/HANDOFF_w14.md:16–18` and `design/w14-progress.json`'s current validation claims. Introduced in this candidate; discovered by the parent during review, counted once here.

Parent supplied run `41205510683`, job `124549661655`, and `/scratch/code/shibboleth/w14-stage2-plan-analysis-evidence/ci-e1fce031/run-decision.log`. I inspected the relevant log and source. Log line 101 identifies merge-test revision `3b58f16fd1b090e34149b001f5993e78fb6ebbd4`, merging this exact candidate into `5b9a17bb`. Lines 276–280 report all three FOLLOWUPS references and exit 1. This is a real required-check failure, not an expected unimplemented-API test failure.

The guard builds its scan from `git ls-files`. The earlier local PASS scanned 435 files before the new checker was tracked, so it never established the promised final tracked-tree condition. Hashing the checker contents alone cannot establish that scan membership. The committed spec gate will encounter this failure at line 12 before reaching compilation.

I searched workflow, CI, crate and script callers. The only executable caller of `scripts/w14s2-plan/check.py` is line 9 of the standalone spec gate. No CI workflow/test/build step invokes that gate or the checker, including through the currently named wrapper scripts. The proposed narrow exemption is therefore supported at this candidate.

Minimum fix: add only `^scripts/w14s2-plan/check\.py$` to `ci/code-docs-exempt.txt`, with the justification that it is invoked only by the standalone public-plan specification gate and no skip-eligible CI/test step runs it. Do not hide its real FOLLOWUPS read or broadly exempt the directory. Stage the new files, then run the guard on that tracked state and renew the applicable final-head checks/receipt. Qualify the earlier PASS in the current handoff/progress evidence. Preserve the original logs. Reconsider the exemption if a later workflow starts invoking the checker. Full CI and acceptance remain pending; I did not duplicate the parent's run.

**I-2 — Root-child identity omits the same-root/same-letter case when indices are pending or unequal.**

Locations: `design/SPEC_w14_stage2_plan_analysis.md:207–230,242–258,453`; `scripts/api-stub/plan.rs:145–169`. Introduced specification gap, not a request to change the frozen root algorithm.

The explicit duplicate-child rule keys identity by `(parent/root, word length, index)`. It does not settle two distinct RootChild IDs for the same root and letter when both indices are Undetermined, or when two different in-window indices are supplied. Disjoint masks rule out two different roots claiming B; the prohibition on an independent group claiming a root-made letter does not cover two RootChild groups of the same root. The pending-index row also lacks this case.

Concrete public signet declaration: root R; distinct groups B1 and B2, both `RootChild { root: R, origin: Current, index: Undetermined }`, both letter B; seat 0 uses B1 and seat 1 uses B2 in a future-locked 2-of-2 template; creator explicitly holds none, and two heirs respectively hold B1/B2. Both child groups fill non-hot seats, both have a role, there is one root mask, and there is no same supplied-index tuple. Repeat with indices 274124 and 274125, both in the signet window. Following only the enumerated checks can produce two separately held conditional phrase groups and holder facts, although this cannot represent stage-2 root growth.

Source proof: `crates/mr-codec/src/bip85.rs:159–165` defines `grown(root, coin, letter)` as the **first** matching index for that letter, independently restarted from the same base. `app/create/rootrun.rs:448–459` produces one child per mask letter; `:75–76` selects that child by letter. For a fixed root/network, B identifies one root-grown phrase, regardless of whether the search index has been selected. Declared Current/Earlier origin cannot make a second such phrase. This is public deterministic consistency, not secret verification or entropy independence.

Minimum insertion after the duplicate-child rule:

> Within this request's network, each pair (root ID, child letter) identifies at most one RootChild group ID. Reusing that child across seats uses the same group ID. Distinct IDs claiming the same pair are InvalidRoot regardless of Current/Earlier origin, Undetermined indices, or equal/unequal supplied indices; never merge them silently. Supplied-index consistency checks still apply across different letters.

Extend `w14s2_plan_pending_indices`/`w14s2_plan_invalid` with both-pending, one-pending, unequal-legal-index and mixed-origin duplicates, plus a positive shared-group/two-seat control. Dependent graph/holder facts must be Invalid; the independently valid declaration count may remain known, as §2 already permits. No new root mechanism or architect ruling replacement is needed.

**I-3 — The focused Regrow rule selects the first nonempty path before qualification.**

Locations: `design/SPEC_w14_stage2_plan_analysis.md:295–301,451`; corresponding main-spec public-plan sentence at `design/SPEC_refugium_mr1.md:35818`. Introduced wording conflict with a user-visible classification consequence.

The focused document says Regrow means every seat of “the first nonempty path” is in the creator's closed set. The main-spec addition, binding domain ruling and actual code instead select the **first qualifying nonempty path**. Those predicates differ when an earlier path is not regrowable. `crates/mr-codec/src/kits/refuges.rs:991–996` searches with both nonempty and subset predicates together.

Concrete case at Q: `wsh(or_i(pk(@0),and_v(v:pk(@1),after(1260000))))`, explicit height delta 52560, no extra slots; independent A at stored seat 0, root R's B at seat 1. An ordinary cosigner holds A, an heir holds B, and the creator holds neither directly. Paths are ordered `{0}`, `{1}`; creator closure is `{1}`. The binding result is `Regrow { path: 2, roots: [R:B] }`. Testing the first nonempty path alone instead yields the negative W-LOUD classification. All current Regrow fixture examples can pass that incorrect implementation: they use a sole path or test no full-path coverage.

Minimum replacement:

> Otherwise search paths in returned order for the first path whose seat set is nonempty and wholly contained in the creator's closed set. Return Regrow with that path's number and root/letter associations. Return NoHeldSeatOrRegrowPath only if no such path exists.

Add the explicit path-1-unqualified/path-2-qualified case to `w14s2_plan_regrow`, requiring path 2 and R:B; retain the sole 2-of-3 negative case to reject substituting quorum satisfaction. This repairs transcription of the settled predicate, not its design.

**M-1 — Defer an explicit needs-witness projection recipe to the GUI comparison specification.**

Locations: focused spec `:287–293,403–405`; stub `PlanNeeds` at `scripts/api-stub/plan.rs:318–326`; actual `api/typed.rs:229–239` and `kits/refuges.rs:720–735`.

Planned `held_groups` uses distinct group IDs in retained-seat order. Actual `NeedsLine.held` is a sorted, deduplicated vector of letters. For a 2-of-2 witness with stored-seat groups C then B, the representations are `[C_id,B_id]` and `['B','C']`. Two distinct independent B groups produce two planned IDs but only one actual letter. The comparison table explicitly translates person/root identities, but does not spell out this additional lossy projection.

The planned output itself is correct and exact binding comparison/reanalysis is already required. The comparator belongs to the later GUI phase, so this is a deferred clarification, not a reason to alter the admitted API or the present schema. Owner: stage-2 GUI specification before its plan. Specify projection from the bound planned witness into the actual sorted/deduplicated letter representation, with group identity checked separately through exact bindings; never infer group identity by reversing that letter vector. Pin reversed-letter and shared-letter examples. Do not patch this Minor in the current review fold.

**Case and advice coverage.**

| Case family | Contract/source assessment |
| --- | --- |
| First-card / missing context / addendum-successor-upgrade | Explicit Known / Incomplete / UnsupportedContext; valid declaration counts survive unsupported context. No admitted card/chain input enters the signature. |
| Immutable snapshots and IDs | Borrowed request, exact basis clone, explicit network, separate ID namespaces and text content comparisons are representable. Unentered differs from explicit empty/None/Independent/Undetermined. Source reuse is content-checked; IDs and vector positions are not consent. |
| Ten catalogue choices and raw Custom | All ten enum/preset orders and independent path/quorum fixtures inspected. Catalogue supplies delta 52560 even with seconds supplied; identical raw after-text needs its explicit delta. No raw-text default or admission claim inferred. |
| Multiple shapes / shared and nonidentity seats | Compared the F0/F1/F2 expectations with `app/create.rs:1693–1779` and normalization helpers. The first-card map is not a generic append allocator. Missing-map identity fallback is prohibited; later structural facts cannot drop an earlier missing shape. Mapping preflight is correctly labelled as hand-normalized strings, not the new normalizer. |
| Layout/defaults/bounds | Base zero, prefix slot bases, total plus room ≤256, 1–32 slots, ≤8 shapes, ≤32 seats and ≤16 units are decided. Explicit room zero survives. Horizon omission means 10; explicit 10 is invalid; 11–63 requires some axis, allowing mixed axis/axisless shapes. Compared with current create. |
| Rows/axes/own-wallet/tip | Neutral writer checks are distinguished from admission costing. Missing/zero deltas, redundant/missing anchors, unused deltas without epochs, own-row bounds and impossible tip values retain refusal semantics. Missing data does not fabricate a default. Lead arithmetic widens before multiplication. |
| Partial/error propagation | Invalid precedes Incomplete precedes Unavailable, retaining independently discovered issues. Counts, script paths and holder facts have different prerequisites; absent holdings do not erase script-only paths. Known empty results and per-cell collaborator exhaustion are representable. |
| Groups/root/hot/roles | Stable group identity, unused independent count, root/no-seat cuts, single hot boundary, pending index/origin distinction and nontransitive root-to-hot closure preserved. Same-root/same-letter duplicate identity needs I-2. No secret or actual-relationship proof inferred. |
| Holds/Alone/Regrow/needs | Holds is not Alone; full-path Regrow differs from threshold satisfaction. Ordered collaborator ties, inclusion-minimal seat deletion and attribution match current computations. I-3 covers selecting a later qualifying path; M-1 covers the later needs projection. |
| Timing | Selected(0), NoQualifyingEpoch, invalid input and missing tip are distinct. Reached locks remain in raw conditions; seconds waits retain decoded units. Existing date/wait projections and both actual late-unlock tiers remain separate from draft admission authority. |
| Comparison/final admission | Actual bindings and fresh tip cause reanalysis; all kits must agree; false-override actual create precedes a complete-set-checked identical-input retry. Early callbacks on failure cannot authorize minted state. GUI generations, consent and final-action gates remain future obligations. |

Create-input/run-what-you-print inventory: the only new runnable workflow is `bash scripts/gate-w14s2-plan-spec.sh` (focused spec line 495). It needs this Git checkout, the named scripts and pinned Rust 1.85, not create flags, keys, cards or a live tip. Its tracked-tree execution is currently blocked by I-1. There are no new operator create/recovery commands to complete or run, and no new printed-command TRACE row. The stub function is intentionally uncallable; its preflight takes its function pointer and constructs types without invoking `todo!()`. Compile-fail calls check the intended type/arity errors. Existing recovery advice/CLI behavior is unchanged.

**Analysis proof and false-PASS observations.**

The §8 argument is implementable as a route-specific invariant, not circular reliance on admitted-card acceptance. `paths.rs:1099–1120` enumerates collapsed paths first; `:428–458` bounds each threshold prefix/count state. With unique immutable IDs, a preceding-child lock-ID set and a new child's lock-ID set occupy disjoint universes, so their union is injective. Counting states (`:1261–1356`) filter the unrestricted support; successful collapsed enumeration can therefore bound those intermediate products as required. The implementation still owes enforcement on its actual normalization route, cache provenance, and distinct unsatisfied/error/exhausted outcomes instead of the current `min_signers_within` conflation at `:1364–1376`.

The separate 65536-candidate collaborator limit is necessary and explicitly specified, including an answer at the last permitted candidate and all-people-union impossibility. Nothing in STOP-A bounds person subsets. The 3432/6435 and 4096/4160 arithmetic fixtures are accurately labelled internal proof inputs; the 8-of-16 and keys-plus-wait cases exercise existing representable fallbacks. No new-route proof, graph behavior or consent coverage follows from those five preflight tests.

The static checker checks wiring and spelling, not complete behavioral coverage or every field's semantics. It would not detect I-2 or I-3. The deliberately wrong quorum and compile failures do establish bounded negative checks; parity alone still cannot certify shared algorithms. Existing build debts correctly retain the required independent behavioral/mutant tests. The parent CI input exposes the additional scan-membership false-PASS risk despite matching input-file hashes.

Deferred-item regrade: original FIXED grammar and historical-audit wording are not substantively edited here and remain with their recorded owners. The new name contract preserves the established Unicode/control-character rule without promising sanitization; the inherited bidi display item remains GUI-owned. No deferred Minor is promoted by the touched completion metadata. All three Important findings above belong to the current candidate; there is no previous review-fold attribution in this first round. At final status the other slice's report had appeared; it was not opened or modified. Candidate HEAD and the index remained unchanged. Parent remains sole author/implementer and must preserve this report verbatim before disposition.
