r2: 0C/0I/0M/0N

Independent whole-artifact W14S2FIX specification re-review, round 2, 2026-10-31. Both policy/holder and test/gate lenses are covered. **The corrected specification has no remaining C/I finding.** Round-1 S1 C-1 and I-1 are resolved at the specification boundary. The inherited runtime Critical remains open and build-owned; this verdict does not accept the unchanged runtime or authorize merging RED PR125.

Reviewed exact candidate `233103f910db51bf195bc4faa936a7e7e9833c5e`, branch `spec/w14-stage2-fixed-advice`, Git root `/scratch/code/shibboleth/mr-w14s2-fixed-advice`, against base `8bd88d90920cfcdea3447b6b8b6866dd3525c0b0`. The worktree was clean on entry and immediately before writing this report. This reviewer did not author the candidate or response. The sole persistent review output is this uncommitted report.

The assigned brief is `/scratch/code/shibboleth/refugium-coordinator/coordinator/briefs/w14-stage2-fixed-spec-r2.md`. Instruction loading included ancestor/workspace guidance, target CLAUDE.md (no target AGENTS.md or additional report-directory guidance), coordinator RULES, standing architect brief and applicable handoff, and the Refugium architecture guide/workflow/source-map routes and delivery receipt. The current user authorization governs reviewer routing.

Reviewed the complete focused specification, all normative amendments since base and their migration/deadline/recovery dependencies, all fourteen acceptance rows and corresponding TRACE obligations, owned FOLLOWUPS, scripts and CI changes, both complete round-1 reports, response report/hash receipt, known-RED receipt and continuation records. Checked D1/D6/MD6, frozen design §6.6 and stage-cut authority, architect disposition `044904fa`, and landing authority `389b1ab2`. Inspected actual create/checklist/typed capture, deadline helper and both consumers, holder classification, recipe/destination construction, generated procedure page, legacy recovery journeys and fixture helpers. This is whole-artifact review of the correction and its dependencies, not a new audit of the entire historical product specification or other W-14 stages.

**Round-1 disposition and provenance**

| Finding | Disposition at this candidate | Evidence and reason |
| --- | --- | --- |
| S1 C-1 [inherited], incomplete removal of unconditional rollover instructions | Resolved as a specification finding; runtime repair remains open | Main spec §7a now begins with kit-confirmed ETERNAL scope for the migration duty, deadline schedule, destination selection, slot fallback and relict-address prohibition (`SPEC_refugium_mr1.md:33302`). The individual duty leads and old-set migration paragraph are qualified too. Focused §5a and main spec `:32107` own the non-ended `deadline_current_line` replacement for both address and non-spending member. The strengthened address-refusal row requires independent wording/lock assertions, actual current-command execution and separate intentional same-member consent. Current computation/output and the ended branch remain explicitly unchanged. |
| S1 I-1 [original draft], broken retired-page selector and unspecified precedence | Resolved | Main §5f `:25047`, focused §§5/5a, the owner/unknown clauses and choice line agree. The page recognizes the ordinary owner/co-signer clause without the heir alternative, and the live-card recovery rule takes precedence over ordinary return-funds advice. The added sentence is explicitly conditional on an ordinary owner/co-signer spend. It therefore does not send a known heir or the unknown-holder heir-page reader to the live card. Owner, recipient and unknown acceptance rows now traverse the real page/member journey and require independent destination/selector assertions. |
| S1 M-1, stale create grammar | Remains nonblocking and recorded | `w14-stage2-fixed-spec-r1-minors` defers the main-spec wording upkeep while requiring the already-owed manual to explain accepted behavior accurately. The detailed normative rule decides ordinary payments/recovery and both metadata-aware output locations. No newly demonstrated C/I consequence warrants promotion. |
| S2 M1, RED versus preservation-control accounting | Remains nonblocking and plan-owned | The same FOLLOWUP requires all fourteen registrations, actual correction failures, successful preservation controls and separate counts before the plan's RED/control gate. Missing binaries, setup errors or unrelated failures cannot stand in for RED. This does not weaken any acceptance obligation. |

New findings attributable to the response [fold]: **0C/0I/0M/0N**. No prior specification C/I remains open. The response receipt identifies the controller as author; it does not establish an author model/effort, so none is inferred. Existing Minors above are retained dispositions, not two new findings in this round.

The inherited `w14-fixed-refuge-migration-advice` Critical is not hidden in a later optional task: FOLLOWUPS keeps it `open`, `v0.1-blocker`, owned by this immediate correction's plan/build/manual integration before the GUI specification. Specification acceptance alone cannot close it.

**Complete policy case table — current metadata and creation**

F denotes current-run FIXED metadata, U an unmarked shape; U is not evidence of a historical ETERNAL decision. Axis presence is evaluated per shape.

| Case | Required result and review assessment |
| --- | --- |
| One F with an axis | One shape-specific FIXED item; no ordinary-rollover item. Correctly decided. |
| Several F shapes with axes, including shared seats | One FIXED item per shape, ascending; no policy merging by shared keys. Correctly decided. |
| One or several U shapes with axes; no F anywhere | One unprefixed ETERNAL-conditional item, including kit confirmation. Absence of metadata cannot erase the qualification. |
| F0 + U1, both with axes | FIXED-0 item followed by ordinary item prefixed `refuge 1: `. |
| F0 + U1 + U2, all with axes | FIXED-0 item followed by `refuges 1, 2: ` ordinary item. Only eligible U shapes enter the list. |
| Epoch-less F0 + axis-bearing U1 | Keep F0's existing note, give it no new item, and explicitly number U1's ordinary item. Any F on the card triggers that attribution. |
| Epoch-less U0 + axis-bearing F1 | Only F1's new FIXED item. No borrowed axis or migration duty for U0. |
| Epoch-less F0 + axis-bearing F1 | Keep both existing FIXED notes; only F1 gets a new advice item. |
| Epoch-less U0 + axis-bearing U1 | One conditional ordinary item; the epoch-less shape has no older epoch to roll over. |
| Entirely epoch-less, F/U combinations | No new advice-block items; retain existing FIXED notes. Epoch-less member gets no new choice line or migration item. |
| Later card has no earlier FIXED metadata | No inferred FIXED item; any ordinary item remains conditional on the kit's actual choice. |
| Later card has available current shape metadata | Use that current metadata and shape's axis; do not infer from earlier names, IDs or fingerprints. |
| Upgrade with no earlier metadata | Same conditional treatment, preserving witnessed seating and admission. No new FIXED flag or serialization. |
| Same input with F toggled | Card strings, set ID, digest and current query remain identical; notes/checklist distinguish the choice. |
| CLI / API / typed capture | Exact complete items, ordering and `  - ` prefix agree, with independent expected strings before parity. Existing notes, `RefugeView::fixed` and callback boundaries remain intact. |

The source has the necessary information at the existing checklist site: `app/create.rs:3692` retains per-shape metadata and `:4806` is the old axis-only push. No public request/result or wire change is necessary. Unchanged shared capture can carry the corrected list faithfully.

**Complete policy case table — holders, destinations and guardrails**

| Case | Required route and review assessment |
| --- | --- |
| Live FIXED revocable gift, ordinary giver/owner spend from e0 | Ordinary payment may go to its payee; change retained in the refuge stays at source epoch/slot/policy. No instruction to sweep its other outputs forward. |
| FIXED birthday deposit/spend at e1 | Keep e1, not e0 and not whichever later epoch current returns. Concrete choice text uses source e/s. |
| Live ETERNAL, ordinary owner or open-path co-signer | Kit-confirmed rollover follows current and existing ETERNAL slot/receive guards. Shared signing keys do not establish ETERNAL. |
| Live recipient-only gift or revocable gift with only recipient seed | Preserve actual opening facts and inherited classification. A known-heir run retains its external-wallet/no-change destination and receives no new ordinary choice line. No automatic graduation action is added. |
| Public plates only | Unknown-holder clause puts the heir alternative first, then the ordinary FIXED/ETERNAL choice. A public plate establishes neither holder role nor stored policy. |
| Unknown due to no receivable epoch or hot-child set-aside classification | Retain the existing unknown route and conditional heir guidance; no new signer authority or admission promise. |
| Unknown kit choice | Confirm before selecting a rollover destination; an ordinary external payment or required recovery is not prohibited. |
| Retired source, ordinary owner/co-signer | Use the admitted live-card destination under §5f; never return to the retired source. The source e/s choice line cannot override recovery precedence. |
| Retired source, known heir | Own external wallet, no change, never a card of the set. The ordinary retirement sentence does not apply to this branch. |
| Retired source, unknown-holder heir-page reader | Follow the unknown clause's heir alternative to an external wallet. The page's ordinary branch expressly requires absence of that alternative. |
| Retired source/live card with different shape numbering | Follow actual chain/replacement mapping and required successor/kit-distribution checks, not equal shape numbers or inferred surviving FIXED metadata. Explicitly required by §5a and owner row. |
| Compromised source, any holder | Existing safe external/new-card destination rule takes precedence; no ordinary migration or new choice line. Preserve signing paths and lock fields. FIXED never requires leaving funds exposed. |
| FIXED source at deadline, no consent | Refuse; both address and non-spending member print the qualified conditional remedy. The failure and remedy are separate test observations. |
| Intentional same-member deadline consent | Admit that requested member if other guards permit; do not automatically retry or alter e/shape/slot. A successful address remains subject to its actual policy. |
| Distinct invalid/open/lock-up/other refusal | Keep the refusal visible. FIXED does not inherit the ETERNAL slot fallback or authorize changing policy to force success. |
| Ended-slot deadline-helper branch | Preserved under the explicit scope. An unavailable current answer is not a successful alternative destination. Existing admission remains active. |
| Direct card-only current query | Existing answer and output remain unchanged. The corrected caller advice conditions its use on ETERNAL; the query is not evidence of the kit's choice. |
| Absolute locks on receive and change | Keeping the source epoch/shape/slot preserves the script's absolute recipient lock on both chains. |
| Relative or mixed locks | Preserve policy, while a newly created output has its own relative age; no promise to preserve an existing UTXO's elapsed wait. |

The relative-age qualification agrees with the primary [BIP 68 specification](https://github.com/bitcoin/bips/blob/master/bip-0068.mediawiki#specification), opened during this review. It defines the relative constraint using the spent output's age; preserving a descriptor's epoch does not preserve an old output's age in new change. No fresh consensus or transaction-finality experiment is claimed.

The retirement refinement preserves the inherited recovery contract rather than inventing one. The existing page distinguishes known heir, unknown heir-page reader and an open owner/co-signer quorum. `member.rs:684` maps those classifications to `SweepTo`; `handout.rs:1191` already receives the source evaluator/e/s, so the choice-line placement is feasible without a new public signature. `fj3_pages.rs:248` onward contains actual page/member chain journeys, including the ordinary quorum, known heir, unknown and retired-addendum cases. The new acceptance requirements strengthen those journeys beyond replacing an expected substring.

**Required-input table for changed or directed operations**

All fresh probes used published synthetic signet data. Placeholders require deliberate substitution; they are not shell commands to execute unfilled.

| Operation | Complete input obligations / review result |
| --- | --- |
| Shapes-based create | Explicit signet, height/time, shapes file with per-block template/slot/delta policy, compatible seat keys and seeds, roles, sibling/history declaration and applicable numbered 12-word consents. Shapes supplies its own axes/slots. Successful public Q variants measured below. |
| Epoch-less create | A genuinely axis-free template, e.g. the admitted relative-lock variant; a zero height delta with an absolute axis is invalid. Existing FIXED notes are independent of axis presence. |
| Recipient-only gift create | Correct stored seat-zero record and seed; seatless creator plus recipient role and explicit creator-cannot-spend consent. Successfully admitted and classified below. |
| Later-card create | Predecessor and full chain, no-other-addenda/retired-card declarations as applicable, legitimate next-round records or retained/replaced-seat inputs, roles and consents. A room successor's records must match its new origin paths. Carry-over and room forms have different shapes-input rules. Existing `fj1_common::{n_args,s_args,create_output}` and chain tests supply working construction patterns; new signet fixtures must select the actual form and mapping. |
| Upgrade | Positional md1, signet/tip, slots selection (`--preset none`, or an actual `--slots` file), explicit delta when needed, seat keys/seeds, roles/history and a seating witness for an unkeyed md1. Fresh upgrade with receive-index-zero address witness succeeded; that witness proves derivation, not funding. |
| Spending member | Card strings, explicit source epoch/slot, height/time, network, selected shape and appropriate seed/mk1 evidence; `--for-spend` skips receive-time guards, not the parser's required tip inputs. |
| Owner / heir / unknown member | Q owner seed plus recipient plate; Q recipient seed plus owner plate; or both public plates without seeds. Preserve chunk separators. All three branches freshly reached. |
| Retired-page member/export | Fill the page's card/network/e/s/shape/tip and held-seed/kit-plate inputs; give every required other chain card separately with `--card`. Source and live shapes are mapped by chain evidence. Existing chain journeys were source-reviewed, not freshly executed as a new corrected signet journey. |
| Destination address | Card, explicit epoch/slot/**index**, tip/network, shape and full key evidence; `--change` for the change chain, explicit same-member deadline consent where needed. For a live successor retain chain/admission and `--kits-updated` digest requirements. |
| Deadline-directed current | Extract the existing backticked command, preserve its argv and fill actual placeholder **L** with the chosen lead. Fresh address and member remedies were each run with `L = 30d`; both selected e1. No seeds or FIXED flag are needed. |
| Compromised member and MR recipe reruns | Preserve `--for-spend --compromised`, source flags and public key evidence; fill every `GIVEN_SEED_n`, including a comma-joined seed list. Fresh printed descriptor and policy reruns both succeeded. |
| Core commands | Isolated node/watch-wallet state, real test UTXO/destination/fee placeholders and path lock fields are additional requirements. Existing execution coverage remains required. No node, PSBT, signature, broadcast or real funds operation occurred here. |
| Typed/CLI parity | Codec tests need their stack/Io fixtures plus an explicit CLI runner tied to the candidate; API/API equality alone is insufficient. The plan must connect the codec-owned named row to the CLI leg without silently using an installed binary. |

**Fourteen-row acceptance and gate lens**

Every row retains its identity and phase; there are O5/W6/P1/A2, with thirteen CLI rows and the typed-parity row in codec `tests/api.rs`. Multiple cases do not inflate the compiled test count.

| Row suffix (`w14s2_fixed_`) | Independent observation / discrimination required and feasibility |
| --- | --- |
| all_fixed | Exact per-shape items/order and absence of ordinary rollover; single and two-distinct-shape inputs admitted. Restoring the unconditional push must fail. |
| eternal | Complete independently expected ETERNAL/kit-qualified text, once and unprefixed for eligible unmarked cards. Shared shapes machinery supports the multi-shape case. |
| mixed | Eligible shape numbering, ordering and shared-seat independence; two/three-shape and epoch-less-FIXED combinations admitted. Do not merely assert any-FIXED/any-axis booleans. |
| epochless | No new advice for axis-free members/cards; mixed card still gets its eligible shape's item. Pure unchanged controls can already pass. |
| gift_destination_runs | Use actual corrected choice to select the admitted e0 destination; independent receive/change locks 1260000 versus e1 1312560 and distinct addresses. Fresh operations establish the oracle. |
| birthday_destination_runs | Source e1 and source slot, with independently distinct e0/e1/e2 locks. Both zero substitution and current substitution must be observable failures; use a tip where current differs from e1 for that leg. |
| recipient_gift_runs | Separate isolated gift and revocable-gift recipient cases, real openings and inherited external/no-change destination. Retain retired known-heir page journey; do not manufacture RED for working preservation controls. |
| owner_destination_runs | Exact choice-line placement/count/source values and qualified owner clause; executed same-source address, retained ETERNAL option, and real retired owner/live-destination journey with mapping. Removing either FIXED restriction or substituting current must fail independently. |
| unknown_destination_runs | Exact heir-first unknown clause and concrete source e/s; execute ordinary admitted choices, and preserve retired unknown heir-page reader's external route. No key/display identity may infer policy. |
| compromised_runs | Existing external destination, no ordinary/choice line, unchanged paths/locks; actual complete printed recovery rerun. Fresh baseline controls pass. |
| address_refusal | Both helper consumers, exact full conditional advice, independent deadline refusal and explicit same-source consent, distinct refusal, retained printed current execution. Unconditional-helper mutant must fail even when current/identity parity passes. |
| typed_parity | Independent complete expected items precede CLI/API/typed/callback equality; preserve positions/counts and existing metadata. Feasible with existing capture and CLI fixtures, with explicit runner arrangement owed by plan. |
| card_current_unchanged | Byte identity and identical current outcomes paired with differing checklist/notes. Fresh identity/current controls pass; equality alone cannot accept advice. |
| later_metadata | Missing earlier metadata on later create and upgrade, plus available current metadata. Fresh witnessed upgrade admitted; later-card form/chain/record feasibility source-checked. Do not reuse round-zero records for a room successor. |

The new text owns both deadline consumers, not just the address exit code. It owns actual retirement selection/precedence, not just generated-page equality. The unconditional-create and deadline mutants, owner/unknown restriction removal, zero/current source substitutions, and old-retired-selector/missing-precedence assertions have observable independent targets. No test is allowed to “kill” a mutant through compilation/setup failure or empty selection. Exact compiled discovery and execution remain the slim plan/build's responsibility; no `fn w14s2_fixed_*` definitions exist yet.

Seven new printed-row missing-test exceptions are explicitly owned. Only the first five partial-advice rows may exchange their missing-test exception for the narrowly permitted static-recognition exception after real operation/assertion review. Compromised and address-refusal rows must execute complete printed commands and drop their exceptions. Seven unchanged legacy quote exceptions are named and owed: `m11_member_migrate_on_spend_text`, the four `jf15_member_forspend_*` names listed in focused §8, `m14_regtest_migration_per_member`, and `m11_member_print_migration_deadline`. Re-quoting touched printed rows also owes execution and removal of their existing run exceptions; no new legacy run exception is authorized. This debt accounting does not claim the seven missing tests ran.

The checker compares normalized logical text, frozen preamble and named row/kind/phase inventory; it does not establish product policy or independent assertions. The run checker expressly admits that any recognized printed command can satisfy a row, even the wrong one. Literal command/advice review therefore remains necessary. CI filters include the focused/main spec, TRACE, checker and checker dependencies; the new steps run in TRACE CI. CI does not invoke the local wrapper as a single step. These are accurately bounded claims, not a false runtime PASS.

**Fresh measurements and their limits**

Used `/scratch/cache/w14-stage2-typed-target/debug/mr`, freshly reporting `mr 0.1.0-dev (7d83143a)`. Git comparison from that revision to the reviewed candidate is empty under crates, manifests, lock, toolchain, `.cargo` and vendor. No rebuild or shared-cache mutation was performed. Public baseline commands/data came from coordinator `evidence/w14-fixed-advice-baseline/`; controller remedy evidence was read as well. Outputs were captured in memory; new shapes variants used memory-backed file descriptors.

| Check or probe | Fresh result |
| --- | --- |
| Specification checker self-tests | 8 passed. |
| Specification alignment | Seven exact texts, unchanged frozen history, fourteen spec/TRACE rows; PASS. |
| Quote checker self-tests / live check | 22 passed; 4,392 quoted-table rows, 196 allowlisted pieces in 194 rows, zero new/stale/unparsed misses. |
| Runs checker self-tests / live check | 65 passed; 843 printed rows, 208 recognized executions, 627 run-nothing misses, 8 missing tests repository-wide; 635 allowlisted misses, zero new/stale/unparsed entries. Seven of the eight missing tests belong to this correction. |
| Code/docs guard and whole candidate whitespace | PASS; guard scanned 429 files and 1,262 docs files. |
| Fixed/unmarked/multiple/mixed create | Successful single FIXED, single unmarked, two FIXED, F+U and F+U+U public signet inputs. Runtime still prints old generic migration; this is input feasibility, not correction acceptance. |
| Epoch-less create | Successful FIXED/unmarked relative-lock cards and epoch-less FIXED plus axis-bearing FIXED/unmarked cards. Pure epoch-less cards printed no migration item. |
| FIXED metadata identity/current | Fixed/unmarked card strings, set ID and digest equal; current exit/stdout/stderr equal, both exit 0. |
| Holder classification | Owner-only seed/other plate, recipient-only seed/other plate and plates-only all exit 0 and select their distinct inherited destination clauses. |
| Gift/birthday policy oracle | At e0/e1/e2, both descriptors contain respectively `after(1260000)`, `after(1312560)`, `after(1365120)`. All six receive/change index-zero address operations exit 0 and produce distinct addresses. Arithmetic independently follows `eval.rs:1334`: base lock plus epoch times delta. |
| Deadline consumers | Address and non-spending member at e0 each exit 1 without consent; their extracted current command with L=30d exits 0 and answers e1. Explicit `--accept-deadline` on the unchanged source request admits e0, exit 0. |
| Distinct refusal | Slot 1 on the one-slot gift exits 1 and names the invalid slot. No automatic substitution or concealment. This is an invalid-slot case, not a claim to have freshly exercised a valid open-slot refusal. |
| Recipient-only gift | Seatless-creator/recipient-A create exits 0; e0/e1 spending members exit 0 with their independent lock pairs and known-heir external destination. |
| Compromised recovery | Member and both extracted printed MR descriptor/policy reruns exit 0. No generic migration item; inherited compromised destination retained. |
| Upgrade | Unkeyed published md1 plus receive-index-zero witness, `--preset none` and delta 52560 exits 0; no inferred FIXED notes. |

Exploratory setup errors are not hidden or counted as product RED: an absolute-axis fixture with delta zero correctly refused; replacing its absolute lock with `older(52560)` and omitting delta gave the admitted epoch-less fixture. `--slots none` correctly failed because that argument is a filename; `--preset none` completed the upgrade. A room-successor probe correctly rejected round-zero records where round-one paths 32/33 were required. I did not claim that failed setup as a successful retired-card journey. The complete new retired signet fixtures, independent live-destination/replacement assertions, typed CLI leg and compiled mutants remain owed; their source-level feasibility and required inputs were reviewed here.

All eight response receipt hashes match the response commit `cc4f957c`. At `233103f9`, the seven normative/TRACE/checker/debt inputs still match; the focused spec's hash differs because §10 was appended to record CI and landing. Inspection confirms that the later commit changes only landing/CI/tracking records, not normative/runtime/gate inputs. Both round-1 report files remain byte-identical to their separate persist commits `0dd60f65` and `4d3b49e7`.

The parent supplied a scratch procedure-generation preview during review. I independently compared its parsed page bodies with tracked `fold_j_pages.in`: 13 pages on each side, no added title, exactly one changed body, **An heir finds a chain in the kit**. Its diff is the reviewed selector/precedence change. `scripts/fold-i-clean-procedures.py --fold-j` owns this generated file; the later plan should regenerate it and retain the behavior assertions. No preview was copied into the product worktree.

**CI, landing and ungraded handoff notes**

Read focused §10 and `agent-reports/w14-stage2-fixed-spec-ci-red.json`. The retained CI receipt is for `cc4f957c`, not a fresh CI execution by this reviewer: Linux 4,458/4,461 passed, Windows 4,439/4,442 passed, each with 34 skipped and the same three failures:

- `fi10_pointer::fi_help_prints_the_thirteen_procedures_word_for_word`
- `fj3_pages::fj3_proc_list_and_help`
- `fj3_pages::fj3_proc_page_heir_chain`

These tests read the changed normative page against the unchanged generated runtime page. The remaining recorded jobs passed; macOS skipped with a successful run decision. No full runtime suite or remote CI was rerun for counts. The static gate's fresh PASS is not an all-green runtime claim.

The established W-14 hold-and-build rule applies: hold accepted PR125 and its reviewed plan, branch build from them, keep all three failing assertions enabled, and land through one fully green build merge after independent whole-diff acceptance. Merge the reviewed toolkit manual first, then update MR's manual pin. Preserve reviewed ancestry; merge a moving master into the build branch and revalidate affected inputs. This review does not waive any of those requirements or close the inherited Critical.

For the slim plan, explicitly retain the fourteen-name discovery/count check, separate genuine RED and working controls, candidate-bound CLI parity, complete printed-command inputs, signet chain fixtures and actual destination mapping. The old Core construction and public signatures are preservation boundaries. The parent is inventorying direct legacy text/snapshot references; that preparation is not a substitute for the plan's exact tests-that-change list or this independent review.

Re-graded the touched deferred advice items: the historical generic fallback beyond E_0 remains nonblocking because the actual invalid-slot refusal and §7a new-set route remain; the older destroyed-seat/compromised-card recovery notes supply no newly demonstrated wrong destination from this response. Neither is silently converted into a new correction requirement. S1/S2's two recorded Minors remain at their explicit owners. The old create “choose your receiving epoch with current” surface remains an integration note for accurate manual/GUI interpretation of intended FIXED dates, as already recorded in r1; this correction changes ordinary rollover advice and preserves the query contract.

No new C/I exact-fix request is needed. No product code/spec/test edits, commits, pushes, real-wallet reads, node operations or source mutations were made. No task-owned job remains running. Persist this report verbatim before any separate response or integration action.
