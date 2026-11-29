# W-14 stage 2 typed-results SPEC review r2

**Result: 0 Critical / 0 Important / 0 new Minor / 0 new Nit.** Both semantic
r1 Importants are closed. No new finding originates in fold `2b2c2f5c`
(fold-origin counts: **0 C / 0 I / 0 M / 0 N**). Previously deferred findings
are regraded below without counting them again. The specification has no
remaining C/I blocker in this review; runtime implementation and acceptance
remain owed.

Exact input: `2b2c2f5c33ea16fb07961f9128808f2e59548bf9`, branch
`build/w14-stage2-typed-results`, worktree
`/scratch/code/shibboleth/mr-w14s2-typed-results`. Clean on entry. Runtime base:
`ac87bc01b2104fdefeadb4f39423acd58b007032`. Date: 2026-10-30.

This is the independent semantic re-review of the whole contract, not only a
check of the two edited paragraphs. Reused the instruction loading, source
analysis, bounded probes and case evidence from r1. Reviewed API §3.7, the
normative wrapper/types/capture/callbacks and request fields, all six original
and four added W14S2API rows, the fold diff, the relevant follow-ups and recorded
fold gate. Inspected the QMS3 obligation added in response to the complementary
review, without duplicating plan/gate operational validation.

The r1 semantic report is byte-identical to the copy preserved in `29acbb59`.
The architect report is byte-identical to `1068ce19`; its decisions remain
binding. Both `git diff --quiet ac87bc01 2b2c2f5c -- crates` and the equivalent
comparison from `36b0b9d3` returned 0. Neither the source premises nor the
bounded STOP-A proof changed. No C-class contradiction with the architect's
answers was found.

## Closure and fold assessment

**Semantic r1 I-1 — closed.** `SeatView::seed_fingerprint` at
`scripts/api-stub/lib_stub.rs:1548–1551` now carries the optional printed
qualifier as `Option<bitcoin::bip32::Fingerprint>`, explicitly retaining
`00000000`. API §3.7's seat mapping at line 496 reconstructs the seed column
from the form and qualifier; line 523 counts distinct qualified references,
not just letters, and explicitly avoids claiming proof of independent secret
material. `w14s2_typed_matches_print` and `w14s2_typed_stdout_fields`
(`design/TRACE_mr_v0_1.md:7811,7815`) require the published signet request,
both different qualifiers and the two-reference count.

This matches the actual source: `kits.rs:1349–1385` produces the optional
qualifier, including the zero value in the admitted r1 case;
`kits/refuges.rs:377–400` prints it. Those source paths are relative to
`crates/mr-codec/src/`. An ordinary unqualified reference still has `None`,
not `Some(00000000)`. A hot seat still names its parent without a qualifier.
The type can preserve all four fingerprint bytes, including leading zeros;
it does not change the seed form, holder, seat or path memberships. The
existing `ms1_plates` letter projection is deliberately unchanged, as the
architect required. The added field therefore closes the metadata loss
without selecting new admission or spending rules, introducing a secret
string, or requiring an output change.

The updated counting rule is explicitly a count of reported seed references.
It deduplicates repeated table rows by the letter/qualifier pair, preserves the
existing hot-parent reading and makes no new verified-seed claim. There is no
need to modify warnings or suppress the zero-fingerprint case to satisfy it.

**Semantic r1 I-2 — closed as a contract-boundary correction.** API
§3.7:509–518 now explicitly excludes template-only/pre-sitting evaluation and
states the missing-key result. FOLLOWUPS `w14-stage2-gui-spec` at line 6061
assigns the source of pre-sitting spending/creator-consent facts to the GUI
specification. `w14s2_typed_callback_order` at TRACE 7812 adds the no-key
owner-heir control, with the existing exit-1 refusal and preamble, empty
collections, `None` failure kind and no minted/kits/plate/checklist hooks.

The early return remains `app/create.rs:963–988`, reached from the existing
seat-key call at 2049–2060, before mint capture at 3526, kit construction at
3935 and the callback boundary before 4026. The fold does not move that
boundary, fabricate inputs, or bypass a refusal. Closure does **not** mean a
preview API now exists or that the pre-sitting GUI requirement is implemented.
That requirement is explicitly open with its named owner. No additional GUI
design is proposed by this review.

**Complementary plan r1 I-1 — its contract obligation is addressed.** TRACE
7810's preceding row, `w14s2_typed_failure_kind` at 7809, now requires QMS3's
complete `CreatorCannotSpend { refuges: vec![1, 2] }`, one forwarded callback
with the same complete vector, exit 1, empty kits, existing-API result and
both stderr-channel comparisons, plus an accepted override control. It also
requires an unmutated passing control and a compiling typed-only truncation
to `[1]` that fails the complete-vector assertion. The corresponding plan
entries at lines 70–73 and 100 retain that obligation.

The expected vector follows existing facts: `kits/refuges.rs:869–887`
collects all non-regrow refuge IDs in order before choosing the lead and
bracket for the text. QMS3 adds a second gift-only shape in
`crates/mr-cli/tests/w14s2_cli.rs:3729–3755`; the existing refusal assertion at
4078–4086 and accepted control at 4145–4164 corroborate the selected refuges.
The signet adaptation and parent reproduction are recorded in the fold gate.
This adds discrimination for a previously under-specified payload, not a
product-rule change. The actual test, callback and mutation result still need
implementation; I do not certify future assertion correctness from the row.

## Whole-contract case table

Source references in this table are relative to `crates/mr-codec/src/` unless
otherwise stated. All ten TRACE obligations were reviewed; the table records
their semantic coverage and the surrounding unchanged seams.

| Contract / TRACE obligation | Re-review conclusion and evidence |
| --- | --- |
| `create_typed`, `TypedOutcome`, Capture and all four new Io methods | Stub 922–944,1194–1269,1327–1366 retains forwarding plus capture and the original finish/result path. Immediate stderr remains distinct from deferred `Outcome::stderr()`. Captured kits are not a success certificate. No fold change to callback order or result semantics. |
| `w14s2_typed_kitview_refuges` | Shape, display ID, name, FIXED, epoch, path and seat rows remain representable. Stored card seats and per-holder rows follow `kits/refuges.rs:254–275,431–471,678–719`. The qualifier addition completes the seed column without deduplicating separate holders. |
| `w14s2_typed_alone_spend` | `kits/refuges.rs:110–181,475–638` remains the source of per-person role unions, root regrowth, hot-parent holdings, fewest-other-person selection and needs reasons. Empty cells, Never and With remain different cases. The fingerprint field is not a replacement for the existing authority calculation. |
| `w14s2_typed_creator_verdict` | Holds, one/two-root Regrow and admitted Never remain per-refuge facts shared by every kit. `kits/refuges.rs:781–864` selects the first qualifying path and root-letter grouping. Holds still means holding a seat, not necessarily spending alone. |
| `w14s2_typed_failure_kind` | QMS and QMS3 now distinguish `[1]` from `[1,2]`, including forwarding and accepted control. Capture must occur at the existing selected refusal, before propagation; it must not parse or shorten the error text to derive metadata. |
| `w14s2_typed_band` | Band versus empty any-time path follows `kits/refuges.rs:219–249`. All Opens cases still describe the existing printed maxima/order, not an inventory of every underlying lock. Reached absolute locks remain omitted. |
| `w14s2_typed_matches_print` | The original role/mode/root/hot/Who/Opens/alone/needs/verdict/refusal fixture matrix remains intact, with the qualified-seed request added. Compare typed metadata and complete public strings separately; a string-only comparison cannot replace the new qualifier assertions. |
| `w14s2_typed_callback_order` | `app/create.rs:3526,3935–4026,4443–4469,4801–4808` still supports minted, complete kits, other plates and checklist in the agreed order. Early invalid-role/W-LOUD/no-key refusals cannot supply kit views. Later failures do not retract previous callbacks or justify moving existing secret writes/checks forward. |
| `w14s2_typed_late_unlock` | `app/create/policy.rs:116–123,195–200` and `app/create.rs:2476–2512` preserve first-selected refusal and actual zero-based shape. Past2140 remains hard; only LateUnlock is overrideable. An error obtaining a verdict is not that verdict's refusal. |
| `w14s2_typed_shapes_errors` | Invalid/duplicate name/fixed entries carry the original line/block at `app/create/shapes.rs:164–220`; unrelated file/grammar failures remain untyped. The fold adds no parser pass or reordered refusal. |
| `w14s2_typed_stdout_fields` | `app/create/kitrun.rs:257–385,418–503` and `app/create.rs:4801–4804` remain authoritative for spaces, numbering, contents boundaries and checklist prefixes. The new qualifier case complements those unchanged byte-level obligations. |
| Roles, card modes and plate ownership | All six roles, both executor forms, three heir/gift card modes and multiple kits of one person remain distinct. Kit labels retain role qualification where needed. `Ms1Plate::letter()` at `kits.rs:1536–1542` gives the hot child's own engraved letter; repeats are retained and full descriptions remain in `lines`. |
| Secret notes and secret plate strings | `kitrun.rs:240–248,357–367` supplies the exact public placeholder; `rootrun.rs:873–905,965–973` stays on the secret channel at its current sites. Adding a public fingerprint qualifier requires no secret copying. No new secrecy defect found in the contract. |
| CreateRequest and input requirements | Stub 433–438,520–521 retains both boolean consent fields with false defaults; production request 136/262 confirms late-unlock parity. `shapes` remains a path. Existing parsed-input/combination, explicit-network and caller-stack requirements continue to apply. No new flag or input source is introduced. |

STOP-A remains bounded to admitted, unique-node-ID, slot-0 trees that first
pass `member_key_sets`/collapsed `member_paths`. The proof and source seams
in `w14-stage2-typed-analysis-limit-recon.md`, `kits/refuges.rs:254–293` and
`paths.rs:1099–1105,1261–1374` are unchanged. The fold adds no alternate
evaluation path and explicitly prevents reading its GUI coverage table as
one. It therefore does not invalidate the source-resolved reachability
argument or turn an analysis-limit result into new spending authority.

## Deferred findings regraded

| Existing item | Disposition after the fold |
| --- | --- |
| Earlier timing Important, FOLLOWUPS `w14-stage2-typed-results` | Remains closed as a decision by the architect's report; callback implementation remains owed. I-2's explicit scope limit does not reopen it. |
| Spec r1 S3 M2, notes/plate field forms | Remains closed as a contract ambiguity: whitespace, placeholder, heading exclusion, numbering and engraved hot-child letter are explicit. Runtime parity is still future work. |
| Spec r1 S3 M3, `height_band` at/below tip | Remains Minor. The source formula and guarded actual use are unchanged (`tip.rs:349–361`; `kits/refuges.rs:223`). Explicitly limiting preview coverage does not add a guarantee for arbitrary heights. |
| Spec r2 S3 M-1, codec test location versus CLI fixtures/comparison | No escalation: remains the recorded Minor in TRACE's placement text. Fixture plumbing/operational validation is the complementary review's scope, not re-audited here. |
| Spec r2 S3 N-2, phase tag | Remains closed: these obligations are W14S2API, separate from the implemented W14S2 rows. |
| Spec r3 S3 M-1, duplicate name/fixed classification | Remains closed by §3.7 and the shape-error row. |
| Spec r3 S3 N-1, illustrative other-plate list omits the hot-path handover line | Remains Nit. The complement definition still includes `kitrun.rs:375–381`; the fold does not narrow it. |
| Spec r3 S3 N-2, FOLLOWUPS type list omits RoleKind/CardModeView | Remains Nit; the normative stub still includes both. The new GUI-follow-up paragraph does not change type coverage. |
| `refuge-name-bidi-format-chars` | No escalation: existing deferred display-policy issue. The fold neither changes accepted names nor promises Unicode display sanitization. |
| Plan r1 M-1, gate resumability | Recorded under `w14-typed-gate-resume` for post-stage-2 tooling. No operational re-review or severity change in this semantic slice. |

No touched deferred finding became Critical or Important. The pre-sitting
follow-up remains open intentionally; closing the inaccurate API coverage
claim does not close the product requirement assigned there.

## Evidence, advice and limits

The three current contract files match the fixed Git input and the hashes in
`design/agent-reports/w14-stage2-typed-r1-fold-gate.txt`:

At final verification, HEAD had advanced to `f3140f76bc2e2f899c0eedb166363176a4119be1`
solely to add the separate plan r2 report. The contract files remained byte-identical
to `2b2c2f5c`, and the runtime source delta remained empty. This review's input
is still the fixed revision stated above.

| File | SHA-256 |
| --- | --- |
| `design/SPEC_mr_codec_api.md` | `448d4b3eeedf2c7203c26ae7cbbe58c540e4f91c0651862128ce5b29cc1d5f1a` |
| `scripts/api-stub/lib_stub.rs` | `e22924d598cc773f7817bb9c87f8c37bbde3202e94499bbb4e8c6145919fad33` |
| `design/TRACE_mr_v0_1.md` | `ec93fec56b36dfa428da11b5fd31431fb5d7df9e6f7dfd505a995257f8ac6fb3` |

The recorded spec gate passed all nine steps, including 13 checker tests,
signature check/clippy/rustdoc and static TRACE/inventory checks. I inspected
that record and checked the contract hashes; I did not rerun the gate or
revalidate its operational implementation. These are signature/static results,
not runtime behavior, test-completeness or assertion-correctness evidence.
The parent's recorded signet reruns corroborate r1's source analysis; their
cached `1068ce19-dirty` binary is still not an exact-head runtime attestation.

No new runtime probe was needed: both fixes are representational/scope changes,
the runtime source is unchanged, and the existing reproductions remain
applicable. No build, full suite, dependency installation, node operation or
secret material was used in this round. The future typed implementation and
the compiling QMS3 truncation mutation have not been executed or accepted.

Advice/input review: the fold creates no new holder/recovery command. It keeps
existing public advice bytes and role/seat ownership, records qualifiers as
display metadata, and requires refusal parity instead of weakening input
checks. Its no-preview paragraph sends an unresolved requirement to an
explicit owner without prescribing a speculative GUI design.

Only this r2 report was written, preserved before the concise result. No
specification, source, plan, follow-up or other report was edited; no commit
or push was made. No additional semantic fold is requested by this review.
