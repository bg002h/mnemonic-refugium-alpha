r1: 0C/0I/0M/0N

Independent whole-diff implementation review, Slice 1: data and execution correctness.

Reviewed the complete runtime change from `ac87bc01b2104fdefeadb4f39423acd58b007032` through `e13ad9974c1190ab54b01831ab8d89cbd55a1d53` in `/scratch/code/shibboleth/mr-w14s2-typed-results`, branch `build/w14-stage2-typed-results`. The worktree was clean on entry and HEAD remained the assigned candidate before persistence. The dispatch's e13 target supersedes the brief's b169 target. `git diff b1699d2114390944bd3dda98adc60aff483247b6 HEAD -- crates/mr-codec/src` is empty; the intervening changes strengthen tests and preserve evidence.

No candidate runtime defect or newly blocking inherited defect was found. Counts above are new findings; they do not close or recount the inherited debt discussed below. Candidate-origin and review-fold-origin new finding counts are both zero. This is the runtime slice's conclusion, not a substitute for Slice 2's independent assertion/contract audit or final integration checks.

Read the named brief, workspace and ancestor instructions, target CLAUDE.md, live coordinator RULES/status/continuity, Refugium architecture guide/workflow/relevant source-map sections and delivery receipt, API specification §3.7 and normative stub, typed-results plan, all ten W14S2API Rule cells, implementation evidence, bounded analysis-limit report, and applicable deferred findings. The target has no root AGENTS.md. The dated architecture snapshot was used for ownership and instruction routing, not as this review's runtime baseline.

**Evidence and limits**

The review-entry receipt is `coordinator/evidence/w14-stage2-typed-e13ad997/README.md` in `/scratch/code/shibboleth/refugium-coordinator`, preserved by coordinator commit `f5e0399a`. I independently hashed all 34 files named by its `gate.json` against the retained directory `/scratch/code/shibboleth/w14-stage2-typed-evidence/implementation-e13ad997`: 34 matched, zero mismatches. The manifest names the assigned full candidate and exit code 0.

Read the retained gate summary and relevant log results: 4,461 runtime tests passed, 34 skipped; three doctests passed; all 31 selected Core 31.1 tests passed, none skipped. The summary records successful format, clippy, rustdoc, vendor, TRACE, CI-decision and pinned-manual checks; the receipt additionally records signature and compiled-inventory success. These are reused executions, not tests run by this reviewer. `full/nextest.log` SHA-256 is `fe88858d615a42dbd69a7d47fb40244ae32e2eff94505a8705615f616e7c4efa`; `full/doctest.log` is `0fc1a88b4e797ac8fb7b617a5bce8c9a9daef4b97072c901a310fed7633f7a79`; `full/regtest.log` is `99fd2aaa5df5531fd4b5707a83ef0615c75d1ef80045881f07827b44c4529400`.

The retained `ci.json` names e13ad997 and records SUCCESS for run decision, TRACE, vendor, Linux, Windows, clippy, format, docs, Core regtest and manual lint. macOS is SKIPPED, not passed. This is the recorded review-entry snapshot, not a fresh remote query or a guarantee about a future integration head.

Seven b169 mutation kills are retained in `design/agent-reports/w14-stage2-typed-mutations/`. Their exhaustive discrimination audit belongs to Slice 2. For the runtime distinction between an executor holder and a letterless executor, I also inspected the coordinator's e13 `executor-mutation/executor-holder-flag.diff`, status and assertion failure: the mutation changes only the SeatView executor payload to `letters: false`, compiles, and fails one selected test with exit 100 at `api.rs:778`, “an executor holder must list seed material”. Its ten-row control passed. Both retained log hashes match `status.json`.

Fresh operations here were read-only source/base comparisons, evidence hashing and log inspection. No cargo build, full-suite repeat, new runtime probe, scratch worktree, Core process, wallet operation or descendant agent was started. Tests were consulted to resolve runtime cases and existing command-execution evidence; I did not claim an independent exhaustive coverage audit.

**Runtime and execution audit**

All ten changed runtime files were reviewed: `api.rs`, `api/typed.rs`, `app/io.rs`, `app/create.rs`, its `chainrun.rs`, `kitrun.rs`, `policy.rs` and `shapes.rs`, plus `kits.rs` and `kits/refuges.rs`.

`api.rs:154–182,233–240` captures and forwards each new callback and finishes through the same `finish` function as the existing API. Success clears the returned failure kind; an error retains the recorded kind and previously captured collections. It does not reconstruct a result from stdout or stderr. The four Io methods have default no-op bodies, so existing adapters remain compatible. Existing immediate Io output and deferred report output remain distinct.

The execution sequence remains substantive: mint recording at `app/create.rs:3528`; kit construction and selected gift/creator failures at 3937–3960; unverified-seat checks and fallible report preparation at 3964–4042; complete kit capture at 4044–4061; then the epoch-axis report. A missing-key refusal is earlier still and produces no typed preview. The later fallible root report and secret-plate calls remain at 4473, 4493 and 4849. Other-plate capture remains after the public plate block at 4507; checklist capture follows its printed item lines at 4845. No existing refusal, warning, prompt, or secret write was moved across these boundaries.

The extra `refuge_views` calculation is not a new admission route. `build_kits` has already checked roles and successfully calculated creator/refuge data; `refuge_tables` has already traversed the same immutable KitCard/evaluators. The new `NoCreator` and regrowth-internal checks therefore repeat prerequisites already established before capture. The W-LOUD metadata calculation similarly repeats a calculation that succeeded while constructing `kits.creator_refusal`; its complete refuge list is generated from facts, not the error's prose.

Role and seed semantics remain separate where required. `RoleDecl::typed_role` preserves the executor letters flag. `kit_views` selects by both name and role; `check_roles` already rejects duplicate identical name/token pairs. The seat table emits one row per holding role, while path holder names and alone-spend rows aggregate by person in first-role order. `seed_form` uses `KitCard::seat_seed`'s qualifier, including `Some(00000000)`; hot seats retain their parent/length/index form without a qualifier. Root indices distinguish this run's derived seeds from earlier-card roots. `ms1_plates` maps `Ms1Plate::letter()`, sorts characters and retains repetitions, so an actual hot-child plate contributes its own engraved letter.

`kits/refuges.rs:281–323,333–405,597–770,979–1104` retains first-receivable-epoch selection, slot 0, stored-seat mapping, signing sets/groups/tree predicates, minimal companion selection and the existing minimal needs witness. Required-with and threshold forms retain their underlying seat/quorum conditions. The creator verdict deliberately tests all seats of a path, not just a satisfying threshold subset, and chooses the lowest qualifying path. The per-root letters remain sorted and deduplicated as in the base. Holds still means the creator directly holds some refuge seat; it is not a claim that those seats alone meet its quorum.

Opening parts retain height, time and relative-wait order. A band is emitted only above the tip; its date calculations and the both-edges-after-9999 rendering match the original `band_phrase`. Relative block/second waits retain the same conversion and maximum. The new u32 band payload is used on admitted, range-checked member heights; this is not an expansion to arbitrary hand-constructed evaluator inputs.

The bounded STOP-A argument remains applicable: the route still enters through `member_key_sets(epoch, 0)?`, which first requires successful collapsed `member_paths`. Create continues to obtain its walks through `unit_walk`, with fresh node identities; slot 0 retains the template tree. `paths.rs`, `eval.rs`, `walk.rs`, `tree.rs` and `guard.rs` are byte-unchanged from the runtime base. No new arbitrary-plan evaluator route bypasses admission, uniqueness or prior enumeration. The counting fallback is not being promoted to an unconditional guarantee for other callers.

**Case table**

These are the source-level cases assessed, with the candidate's corresponding existing runtime evidence. References to named test cases mean inspected tests plus the retained successful gate, not fresh execution.

| Case | Runtime decision and result assessed |
| --- | --- |
| X | One kit per role; AnyOf quorum; direct creator Holds; path holders, per-person companions and seat paths retain ordering. |
| X-helper | Helper retains its kit but has empty alone cells for “signs nothing”; no fabricated holder or signing authority. |
| X-boss | Existing invalid-role refusal remains unclassified; no minted/kits/plate/checklist callback. |
| QOH | Sealed heir mode; distinct unlocked and height-locked paths; path 2 band is block 1,260,000, 2031-12-30 through 2032-07-16. |
| QOH-gift-all | Existing `HeirSpendsToday { gift: true, name }` selects GiftSpendsToday for bob; no kit capture. Ordinary heir errors do not acquire a gift kind. |
| QOHG | Gift role and revocable-gift flag use the existing all-seats condition; timing stays on the path. |
| QT | TimeLock date remains 2030-03-17; no height-band substitution. |
| QMS | W-LOUD returns CreatorCannotSpend `[1]`, exit 1 and empty typed collections. |
| QMSF | Accepted override returns no failure kind; refuge 1's Never verdict is present in every kit, although its warning text belongs to the creator. |
| QMS-long | The 41-character first name selects ShapesLine `{ line: 1, block: 0 }` at the parser branch. |
| TS | bob's heir and gift kits remain distinct; held seats aggregate for one person's spending/needs row. |
| TS-open | Both same-name heir-kind roles receive the existing open mode; role-qualified plate labels preserve separate ownership. |
| RN | This-run root provenance retains root number/index; root plate ownership and relative opening facts remain distinct. |
| RA | Addendum provenance uses Root with `index: None`; Together form, inherited records, new-kit body and chain-key lines use the existing later-card context. |
| RG1 | Creator holds no refuge seat but regrows path 1 from root 1 letters B; root plate list remains `[1]`. |
| RG2 | Refuge 2 Regrow retains path 1 and ordered root groups `[(1, H), (2, F)]`; needs reasons retain their per-root grouping. |
| QGFH | Executor with letters differs from executor without letters; the gift kit's executor card mode names frank. Holder rows retain the executor payload. |
| HC | Hot seat provenance names its parent/length/index. The original fixture's parent plate is not mistaken for a child plate. |
| XQ | RequiredWith retains required seat `[0]` and `of: 2`, separately from total quorum. |
| XG | Grouped, nonuniform signing form remains AtLeast with its actual minimum. |
| qualified | Two distinct B seed references retain their printed fingerprints, including zero; qualifier is display data, not seed verification. |
| HC with `alice=creator:B,hot` | Two actual ms1 plates; child's engraved letter differs from B and is retained instead of replacing it with the parent. |
| Renumbered / repeated-plate / hidden-note cases | Stored seat IDs remain structured IDs; stdout strings preserve `(typed @j)`, spaces and repeats; hidden notes contribute only the exact public placeholder. |
| Missing keys | Existing exit-1 missing-key refusal and earlier template output; no minted, kits, other or checklist callbacks; no failure kind. No draft-analysis result is implied. |
| QMS3 | Refusal carries all affected refuges `[1, 2]` in ascending order and one failure callback; the accepted override has no failure kind. |
| Late unlock boundaries | At the fixture tip, 2,035,417 is below the soft threshold; 2,035,418 selects LateUnlock without consent. 7,294,904 is admitted with consent; 7,294,905 selects Past2140 with or without consent. |
| Multiple shapes / earlier guards | Shape 0 soft refusal precedes shape 1 hard refusal; consenting to the soft tier permits reaching shape 1. Small-delta refusal has no late kind, while the same shape's hard tier retains its earlier priority. |
| Shape name/fixed errors | Original one-based line and zero-based block survive CRLF, comments, blanks, later blocks, duplicate keys and duplicate names. Unknown keys and unrelated shape errors remain untyped. Chain prelude forwards the same Io to its original parser sites. |
| Successful callback order | Exactly minted → complete kits → other plate lines → closing checklist; no additional output from capture. |
| Failure after capture | Capture/finish retains prior data, as the synthetic unit verifies. No admitted request reaching a later failure was established by that unit or by this review. |

The related W14S2API Rule cells were checked against this runtime interpretation. Assertions, complete matrix discrimination and static-inventory guarantees remain Slice 2's ownership.

**Formatting, advice and command inputs**

The moved kit-body formatter was also compared mechanically with the base: after replacing the old `r.line` sink by `out.push`, removing the new vector initialization and normalizing whitespace, the extracted bodies match. This bounded comparison includes later-card additions, md1 text, sealed-bag label/sheet and executor-mode card placement; it does not purport to prove every output in the program.

`kitrun.rs:398–510` uses the contract's explicit textual ownership rule only to partition already-public plate instructions. It does not infer roles, seed authority or spending facts from prose. The complement includes unowned plate lines and hot-path handover lines, preserving order and duplicates. Warning and root/child secret strings remain outside that stdout block. Public note formatting keeps the heading out of the notes vector and routes hidden lines through the existing secret channel.

| Emission affected by the extraction | Inputs needed by the printed instruction and preservation check |
| --- | --- |
| W-REGROW `mr child --network … --letters … MR1_CARD` | Actual minted card strings, the indicated root plate at the prompt and its passphrase. One command per root, ascending; each receives only that root's path letters. Same grouping/CSV as the base. Existing one-root, two-root and addendum tests execute extracted commands, including wrong-root/passphrase refusal legs. |
| Kit/bag re-mint and verification instructions | Existing card/keys, template or shapes/slot inputs, network, consents, and the kit's specified seed/plate material. `kit_body` copies the same bag sheet and numbering transformations; `kit_views` adds no abbreviated command or new placeholder. Re-mint construction is unchanged. |
| `mk encode` plate lines | Actual xpub, origin fingerprint or privacy flag, origin path and all relevant shape stubs. Both early public capture and later printing call the same unchanged `mk_encode_lines` with the same arguments, including later-card chain keys and labels. |
| Later-card new-kit instructions | Existing chain copies, specified historical seat/round plates and extra seeds. The original `new_kit_*` and filled/copy-or-mint generators remain the source; no chain input or numbering transformation is dropped. |
| Extra-plate `mr verify` instructions | Actual card/chain, relevant plate/key inputs and exactly the seed inputs selected by the existing one-seed/addendum logic. Their producer is unchanged; the plate partition only selects destination fields. Existing single-seed and addendum tests execute these instructions. |
| Closing checklist | Same ordered input-dependent item vector, same numbering substitution and exact `  - ` prefix. Capturing it adds no advice and is not command execution. Root secret-plate generation remains later. |

In the retained e13 full-suite log, each of `w14s2_wregrow_one_root_runs`, `w14s2_wregrow_two_roots_runs`, `w14s2_wregrow_addendum`, `w14s2_wloud_wregrow_mixed_order`, `w14s2_extra_plate_check_one_seed_runs`, `w14s2_extra_plate_check_addendum_keeps_seeds_runs`, and `w14s2_alone_spend_over_cap` has one PASS entry. I inspected the relevant W-REGROW command extraction/execution legs. Returned-string equality alone is not credited as execution of an instruction. No new printed command was found that needed a fresh isolated runtime probe.

`git diff --exit-code` from base to candidate is clean for the entire `crates/mr-cli` tree, Cargo manifests/lock at the workspace root, `ci/toolkit-manual.rev`, and the admission/counting prerequisite files identified above. The shared application formatter changes were separately inspected, so this observation is not used to infer CLI parity solely from unchanged CLI files.

**Touched deferred findings and inherited boundaries**

| Existing item | Regrade/disposition in this runtime slice |
| --- | --- |
| `w14-stage2-typed-results` timing decision; earlier notes/plate-form ambiguity | The accepted boundary and string rules are implemented at the sites above. No remaining runtime Important found. Completion bookkeeping belongs to the controller after both reviews. |
| Duplicate name/fixed classification | Implemented at the actual parser error branches; no broad classification of unrelated errors. Earlier ambiguity is not reopened. |
| Seed-reference qualifier and missing-key coverage rulings | Both respected. No zero-fingerprint suppression and no hidden preview route. The separate public-plan analysis API remains a later prerequisite. |
| Earlier `height_band` at/below-tip Minor | Remains inherited, with API/documentation ownership. This formatter still calls it only above the tip and does not promise arbitrary-height preview semantics. |
| Earlier slot-0 wording and all-seats-versus-quorum Minors | Remain inherited spec/UX debt. The extraction preserves slot 0 and the frozen G17/W-REGROW/W-LOUD all-seats rules; it does not silently reinterpret them as threshold satisfaction. |
| Relative-time/mixed-lock, companion/table and letterless-executor coverage Minors | No runtime mistake found in the touched calculations/formatters. Existing coverage-strength issues are not declared closed by source inspection; Slice 2 owns their test regrade. Future test-maintenance ownership remains recorded in FOLLOWUPS. |
| Same-name kit wording / illustrative other-plate-list Nits | Runtime labels and ownership remain role-aware; actual complement includes the handover line. Existing illustrative wording issues do not lose data. Documentation ownership remains deferred. |
| FOLLOWUPS type-list Nit | RoleKind and CardModeView are implemented regardless of their omission from an old inventory sentence. Remains documentation bookkeeping, not a missing public type. |
| `refuge-name-bidi-format-chars` | Remains inherited deferred display-policy work for typed-results/GUI specification ownership. The parser's admission predicate is unchanged; this API preserves the accepted string rather than introducing a new rendering/sanitization guarantee. |
| `w14-typed-gate-resume` | Remains the separately owned post-stage-2 validation-tooling Minor. No false runtime result was inferred from this efficiency limitation. |
| `w14-fixed-refuge-migration-advice` | **Inherited and ungraded pending architect disposition.** `kits/refuges.rs:843–849` still prints the same FIXED/no-migration note, while `app/create.rs:4803–4807` still appends the same `handout::MIGRATE_ON_SPEND` item on the same axis predicate. New checklist capture at 4839–4845 copies those existing lines without adding a condition, command, or GUI consumer. The formatter does not make the conflict newly reachable. This report neither calls the inherited advice safe nor assigns it a nonblocking grade. Final scheduling/boundary reconciliation is the controller's separate record, per the in-review direction. |

The unrelated verify-only-filled Critical remains outside this delivery, owned by the next mr batch. No secret-handling issue is relabeled as a correctness blocker. No finding needed the likelihood rule's two-unusual-conditions downgrade: no new concrete defect was found. Future changes to the inherited migration advice must be judged on their reachable behavior rather than dismissed for rarity.

Only this report was written in the main target, uncommitted. No source, tests, specification, follow-up file, branch or remote was changed. No review-owned probe or other job remains running.
