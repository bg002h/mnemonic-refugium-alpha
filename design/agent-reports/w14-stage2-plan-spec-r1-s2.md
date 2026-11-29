r1: 0C/3I/1M/0N

Independent whole-artifact specification review, 2026-10-31. Primary lens: **Holder/timing semantics, comparisons and evidence**. Verdict: **not accepted**. I-1 is the parent's known CI blocker, independently reproduced here; I-2 and I-3 are additional specification findings. Parent remains sole author/implementer. No ruling needs replacement.

**Inspected revisions and scope.** Product `/scratch/code/shibboleth/mr-w14s2-plan-analysis-spec`, branch `spec/w14-stage2-plan-analysis`, clean on entry, exact candidate `e1fce03164568df3954df55164d8d2c5d42395db`, draft MR PR128. Runtime baseline `5b9a17bb42f2037449ef0e4026f1dddfebf86aca`. Independently confirmed no candidate changes to production crates, manifests/lock, vendor or workflows. Main/API specifications outside the additive sections are byte-identical to baseline. Wallet is `f081c7bea12c9328c118575b8fe0ecdfcf054997`; its lock still resolves mr-codec `eddde265af1b68d3d1e3b463c0ce004537af01d1`.

Read the whole focused specification, all 411 lines of the normative plan stub, the signature/include and stub-check addition, API §3.8/main §11.2 additions, all 18 TRACE rows and four debts, the gate, checker, complete oracle and fixtures, handoff/progress, and evidence receipts/logs. Read applicable guidance, the live coordinator rules/review template and Refugium architecture route. Verified the six-answer/nine-obligation architect report against `4375b697`, the domain report against `6f618c7d`, and both reconnaissance reports against `77b4ad56`/`7a757b12`. Read frozen design §10; the original `97019092` body remains an exact prefix, with the stage-map appendix added afterward. Completed FIXED metadata at `d996cccf` is not acceptance of this API.

Methods: source tracing, bounded Git/content/hash checks, independent set/order reasoning, and a read-only execution of the tracked code-docs guard with its temporary file confined to reviewer scratch under `/scratch` and removed afterward. No new analyzer exists to execute. I did not call the stub, rerun the production suite/shared spec gate, or repeat the parent's proposed-fix selftests. No other agents, commits, pushes, source/spec/ledger edits, wallet material, Core or devices were used. Only this report is retained from this review.

All findings below are **[pre-existing in the round-1 candidate]**, introduced by the current specification work rather than a preceding reviewer-response fold. Previous-round fold accounting: not applicable; zero findings attributed to such a fold.

**I-1 — Tracked candidate fails the mandatory documentation-dependency guard; the preflight PASS does not cover this tracked state.**

Anchors: `scripts/w14s2-plan/check.py:18`, `:29`, `:57`, `:70`; `scripts/gate-w14s2-plan-spec.sh:12`; `ci/code-docs-check.sh:29`, `:87`; `design/HANDOFF_w14.md:18`; the preflight receipt and `design/w14-progress.json` current validation record.

The checker actually reads `design/FOLLOWUPS.md`, which remains skip-eligible documentation, without an exemption. On unchanged `e1fce031`, my guard execution exits 1 and reports exactly the three references at checker lines 18/57/70. The parent's CI log records the same failure in PR128 run `41205510683`, job `124549661655`, lines 276–280 of `/scratch/code/shibboleth/w14-stage2-plan-analysis-evidence/ci-e1fce031/run-decision.log`. The checkout identifies the merge of this exact candidate into the stated runtime baseline. This is a blocking Important, not an expected absent-runtime test.

The earlier successful log reports 435 scanned files and was produced before the new checker was tracked. The guard obtains its scan universe from `git ls-files`; matching file-content hashes alone therefore cannot validate its old PASS for the committed candidate. The printed spec gate now stops at line 12 before its Rust checks. Preserve the earlier log, but qualify its coverage and replace the current blanket guard-PASS status after correction.

Minimum fix: apply the parent's proposed, narrowly anchored exemption in `ci/code-docs-exempt.txt`:

```text
# Not run by CI or its tests: the manual W-14 public-plan specification checker.
# Revisit this exemption before a skip-eligible job invokes its gate.
^scripts/w14s2-plan/check\.py$
```

I inspected both the proposed patch and the staged diff in `/scratch/code/shibboleth/mr-w14s2-plan-ci-probe`. Repository searches and workflow/caller inspection find only `scripts/gate-w14s2-plan-spec.sh:9` invoking this checker; no CI/test invocation of that gate was found. This satisfies the exemption's stated rule. Do not hide the filename or exempt the whole directory. If a skip-eligible job later invokes it, protect the dependency and reconcile the skip policy instead.

The parent's evidence at coordinator commit `31111944`, `coordinator/evidence/w14-stage2-plan-spec-ci-e1fce031/`, records a staged-patch guard PASS, 41 guard selftests and 52 run-decision selftests with zero failures, and shared-CI hashes passing. I inspected the receipt, patch and result logs; I did not duplicate those tests. This validates the proposed remedy, **not the unchanged review candidate**. After persistence/fold, rerun the tracked guard after staging and obtain the required final-candidate checks; update the handoff/progress evidence accordingly.

**I-2 — Root-child identity lacks the root-and-letter uniqueness rule while indices are pending.**

Anchors: `design/SPEC_w14_stage2_plan_analysis.md:207–230`, `:249–261`, `:453`; `scripts/api-stub/plan.rs:150–154`; binding domain report `design/agent-reports/architect-w14-public-plan-domain.md:23`, `:29`, `:35–41`.

Concrete public case: one root ID R; two distinct RootChild group IDs B1 and B2, both naming R, letter B, Current origin and Undetermined index; two non-hot seats in one 2-of-2 path, bound respectively to B1 and B2; creator holds none, Bob holds B1 and Carol holds B2 in permitted non-cosigner roles. Every group is seated, the root is used, and no two root masks overlap. No supplied index tuple is duplicated because neither index has been selected. The explicit ID-based holding rule would give Bob one seat and Carol one seat, hence With rather than Alone.

That is not a possible stage-2 root relationship. `crates/mr-codec/src/bip85.rs:159–165,217–249` selects **one first matching child for a root, network and letter**. `app/create/rootrun.rs:445–458` grows exactly one child per mask letter, and `:75–76` looks it up by letter. Two occurrences of that relationship are the same intended phrase group even before its numeric index is known. Disjoint masks constrain different roots; they do not reject duplicate B children within one R. Conversely, accepting different supplied indices for that same R/B does not make two valid Walk-2b children.

The general instruction to reject contradictions is insufficient beside the specific index-tuple rule and the instruction not to infer equality from pending indices. The implementation needs an explicit public validation rule; it must neither silently merge distinct IDs nor return the impossible holder graph as known. This is a missing specification case, not a request to verify secret-derived indices online or to reopen the domain ruling.

Minimum fix text for §5:

> Within one request/network, a RootChild is unique by (root group ID, planned letter). Two distinct group IDs with that pair are InvalidRoot, whether their indices are undetermined, equal or different, and regardless of Current/Earlier labels. Reuse the same child group ID wherever that relationship fills several seats. This does not merge independent groups merely because their letters match, and does not verify a supplied index against a root.

Add this case to `w14s2_plan_pending_indices`/`w14s2_plan_invalid`: graph-dependent holder/creator/needs facts are Invalid with an issue locating the second child's declaration; independently valid declaration counts retain §4's rules. Add the positive control with one B group reused at both seats: its holder obtains both seats and is Alone. Test both pending indices and two different in-window declared indices. The existing duplicate-deterministic-index test alone will not catch this omission.

**I-3 — Needs comparison does not define the projection from seat-ordered group IDs to the actual sorted, deduplicated letters.**

Anchors: `design/SPEC_w14_stage2_plan_analysis.md:287–293`, `:403–405`, `:459–461`; `scripts/api-stub/plan.rs:318–325`; `crates/mr-codec/src/kits/refuges.rs:706–740`; `crates/mr-codec/src/api/typed.rs:229–239`.

Concrete ordinary case: a 2-of-3 path has stored seats 0/1/2 bound to distinct independent groups D/B/F, respectively. Alice directly holds D and B; another person holds F. The inclusion-minimal witness is seats 0 and 1. The new normative rule returns `held_groups=[group_D,group_B]` in retained-seat order. Actual `reason_parts` puts their letters into a `BTreeSet<char>` and returns `NeedsLine.held=['B','D']`. Thus straightforward group-to-letter translation followed by the required ordered comparison fails on unchanged valid semantics. With two distinct independent B groups in the retained witness, planned output contains two IDs while actual output contains only one B.

§9 supplies explicit projections for other differing representations, including raw reached locks and the phrase/reference-count distinction, but its Needs row only says to translate names/root numbers and “compare all ordered facts and witness attribution.” It never decides this necessary ordering/multiplicity conversion. An implementer must invent it, or the GUI's final-result gate can reject a successful unchanged create as a divergence. Existing rows do not pin either counterexample. This is an ordinary supported input, not a rare double-condition refusal.

Minimum fix: keep both API representations and actual reporting unchanged; add an explicit projection to §9:

> For comparison with NeedsLine.held, map each planned non-root witness group to its chosen seat-seed letter, deduplicate equal letters and sort ascending, matching actual reason_parts. Planned group order and multiplicity remain available in PlanNeeds; the actual letter list does not prove group identity or group count. Compare those through the frozen group-to-seat/actual-binding inventory. Map root IDs to actual root numbers and compare their ascending letter lists separately.

Clarify alongside §6 that a retained hot-seat witness contributes the hot child's group/letter, including when its seat access came from directly holding the parent; actual `reason_parts` reads the seat's letter. Preserve current creator root attribution. A pending hot letter is not invented for final comparison; resolve it and reanalyze at the already-required actual-binding boundary.

Pin `[D,B] -> [B,D]`, two distinct B groups -> `[B]`, and the parent-held hot witness in `w14s2_plan_needs`/`w14s2_plan_actual_parity`. These are deterministic projections from returned/frozen data and require no new keys, identities, consent rule or runtime policy.

**M-1 — TRACE cumulative totals omit the new phase. Deferred; do not fold for this review.**

`design/TRACE_mr_v0_1.md:7940–7941` adds the 18-row W14S2PLAN phase, all kind A, while retaining Total 3767 and A 514. A read-only Python sum of the phase table gives **3785** and **532**. The baseline table sums correctly to the old totals. Owner: TRACE bookkeeping maintenance. The bounded 18-row gate itself reports its own inventory correctly; this finding does not invalidate those row counts.

**Case and advice coverage.** The table records the decided contract, not executed new-API behavior. Anchors below refer to the focused specification unless another file is named. All 18 row families were inspected.

| Cases / rows | Decided output or refusal; review result |
| --- | --- |
| Catalogue and mapping | Ten presets; raw identical Custom has no catalogue delta; F0/F1/F2 maps retain typed/stored/local identities and six paths (§§3–4, catalogue/mapping rows). Original create normalization was inspected at `app/create.rs:1731–1775`. The oracle honestly uses hand-spelled later canonical strings, not the future normalizer. |
| Context/counts | FirstCard computes; other contexts are Unavailable(UnsupportedContext); Unentered is incomplete; zero refuges yields known declaration zero but incomplete layout/required analysis. Counts never imply admitted inventory (§§1–4). |
| Defaults/bounds | Room None=16 versus explicit 0; horizon None=10 versus explicit 11–63 with an axis; catalogue block delta default versus Custom None; explicit lead, checked widening, anchors, rows, own-wallet, names/FIXED and 8/32/16/32/256 limits are specified (§§3–4). |
| Partial/invalid | Invalid precedes Incomplete precedes Unavailable, retaining all discovered blocking issues; missing holdings conservatively withhold holder conclusions while independent paths/counts survive. Duplicate IDs/names, creator/role violations and missing mappings are not repaired (§§2–5). Root-child collision needs I-2. |
| People/groups | Union roles by person; distinct group IDs do not merge by ordinary letter; reuse counts once; root plus two children plus hot counts four; unused Independent adds one; unused Root/RootChild/HotChild invalid. Counts can survive incomplete provenance (§5). |
| Holds, gift and Regrow | Holds is any directly held seat; 2-of-3 with one held seat is With; seatless independent gift is conditional negative; Regrow needs the first qualifying entire path. Two root seats of a sole 2-of-3 can give Alone without Regrow (§6). These match existing predicates. |
| Root/hot/pending | Parent or hot holding grants hot; hot alone grants no parent; creator root regrowth excludes unheld hot. Pending index supports topology; Earlier is separate; unsupported later-stage edges unavailable; pending hot letter is not fabricated (§5). I-2 identifies the remaining identity case. |
| Ordering/collaborators/needs | First-role person order, path order and stored-seat order are explicit; minimum collaborators use cardinality then lexicographic order; 65536th exact answer allowed, exhaustion unavailable, impossible union proves Never. Needs deletion is inclusion-minimal, not minimum-cardinality (§6). I-3 supplies the missing final projection. |
| Timing/no epoch | Tip/network validation, lead0 reached locks, separate absolute/relative conditions, block bands and decoded seconds, catalogue epoch0→1, and NoQualifyingEpoch versus Selected(0) are explicit (§7). Source `eval.rs:968–1005` and `kits/refuges.rs:226–254` agree with the stated primitives. Later actual late-unlock checks remain mandatory. |
| Limits/invariants | Successful collapsed enumeration precedes overflow fallback; Groups/Tree is distinct from collapsed exhaustion; unique IDs, immutable tree, mappings, intermediate threshold states and reason-bearing failures are owed (§8). `paths.rs:1099–1104,1261–1374` confirms why the existing admitted proof cannot simply be borrowed. |
| Comparison/actual parity | Exact basis clone, normalized inputs, stable mappings, frozen files/keys, fresh tip, unconditional invalidation on key arrival, false-flag create first, complete W-LOUD set before identical retry, and final-success gating are specified (§9). GUI owns execution. I-3 is the projection gap; no need to add an API comparator accepting CreateRequest. |

Create-input/run-what-you-print inventory: the only newly prescribed runnable workflow is `bash scripts/gate-w14s2-plan-spec.sh` (§11). It needs a Git checkout, Python, rg, pinned Rust1.85, and its isolated worktree/target; it has no wallet, network-node or CLI create inputs. Its current tracked guard fails as I-1 records. No new operator recovery/create command is printed, so fabricating a no-key create invocation or calling the unimplemented stub would not validate this artifact. The new TRACE rows are behavioral API debts, not text-only claims that recovery commands already ran.

Advice lens: planned W-REGROW has no executable recovery command or checkbox; W-LOUD remains conditional and per stable refuge. False-flag actual creation, complete refusal-set matching, identical frozen retry and final-success checks prevent stale ticks/early callbacks from authorizing use. Source preserves ordinary missing-key refusal (`app/create.rs:963–988`), minted capture (`:3528`), complete W-LOUD refusal (`:3950–3960`) and later kit capture (`:4061`). No production code changed to move these boundaries. The wallet still refreshes tip through its job before actual creation; the later GUI phase must replace its older no-key path seam deliberately.

**Evidence limits and false-PASS observations.** All recorded analysis-input and uncompressed-log hashes checked match. The five-test discovery list is exact; the changed catalogue quorum really reaches an assertion failure (0 passed/1 failed), and the two negative clients fail with the intended E0308/E0061 errors. The initial F0 DeltaMissing failure is correctly retained as author preflight correction, not runtime RED. Static negatives validate wiring; they do not establish graph closure, root identity, every partial-state cell, the new counting proof, actual parity or GUI consent. Missing new runtime tests are explicitly owed, not additional spec findings. Tests implementing I-2/I-3 need independent expected results so shared mistaken computation cannot pass by parity alone.

Touched deferred-item accounting: the FIXED completion metadata updates the resolved S2 execution status in `w14-stage2-fixed-spec-r1-minors`; the underlying S1 grammar and historical evidence-wording Nit are not edited. No regrade to C/I is supported. They remain deferred. No minor patch or additional ledger write was made.

The final report is uncommitted at the prescribed path. The candidate remains unchanged and unaccepted pending the parent's verified dispositions and response fold.
