# W14 stage 2 public-plan reconnaissance: semantics

2026-10-31. Preparatory source analysis, not a specification, gate review, or implementation acceptance. Parent retains schema, fixture-contract and implementation authorship.

## Inputs and checks

Product worktree `/scratch/code/shibboleth/mr-w14s2-plan-analysis-spec`, branch `spec/w14-stage2-plan-analysis`, clean on entry. Fixed revisions:

- **R (runtime):** `5b9a17bb42f2037449ef0e4026f1dddfebf86aca`.
- **M (metadatahead):** `d996cccff8da0dc5b2b08c5def4fbb8d0a46519f`.
- **C (architect):** coordinator `4375b69771af3a0536babe112ee8c92f91fa2182`, `coordinator/agent-reports/architect-w14-stage2-presitting-facts.md`, all six answers/nine obligations; also read the startup brief.
- **W (consumer):** wallet `f081c7bea12c9328c118575b8fe0ecdfcf054997`, `Cargo.lock:2810`, mr-codec `eddde265af1b68d3d1e3b463c0ce004537af01d1`.

Read applicable guidance, architecture routes and delivery receipts. Verified R is an ancestor of M; no `crates/`, manifest or lock differences. Seventeen inspected implementation/test/contract files matched R, M and worktree bytes. Wallet HEAD/branch/status and pinned lock were checked locally; no fetch performed. Below, source paths abbreviate `crates/mr-codec/src/` at R; normative design paths are at M.

## Observed semantic boundaries

| Concern | Exact anchors | Fact and draft prerequisite |
|---|---|---|
| People and roles | `kits.rs:192` `RoleDecl`, `:204` `lists`; `kits/refuges.rs:114` `persons`; `design/SPEC_refugium_mr1.md:16092` | Actual people aggregate by name, first-role order; seat rows remain per role. Creator has exactly one role; duplicate person/token is invalid. Draft identity must use explicit person IDs, not inferred name equality. |
| Seed identity and held seats | `kits.rs:1389` `seat_seed`; `kits/refuges.rs:130–187` `root_letters`, `root_made`, `seats_of`, `held_by` | Actual letter/fingerprint selectors are admitted reporting conventions. Draft seed-group IDs need explicit seat/role bindings and provenance. Equal letters/fingerprints neither merge groups nor prove independence. Hot follows its parent's seed reference; holding parent or hot grants hot, holding hot alone does not grant parent. |
| Closure | Same helpers; spec `:16117`, `:16318`, `:35314` | S(person) unions held seats across roles; creator additionally gets current/earlier-card root-made seats, excluding unheld hot. Root relationships are conditional declarations in a plan. Missing provenance is incomplete. No seat-grown descendants, grandchildren, own-root extensions, no-seat roots, pin-epoch or refugium-of. |
| Three separate questions | `kits/refuges.rs:597` `alone_rows`, `:663` `fewest_others`, `:980` `creator_verdict` | Holds: any held seat overlaps refuge seats. Alone: S(person) satisfies the selected path's quorum. Regrow: absent Holds, the **first nonempty path whose entire key union** is contained in S(creator), possibly across several roots. A satisfying threshold subset alone is insufficient for Regrow. |
| Needs and collaboration | `kits/refuges.rs:631` `needs_rows`, `:706` `reason_parts` | Needs reports minimum signatures, not people or independent seeds. Other-person witnesses minimize person count, then role-order positions. Reason witness removes seats ascending while satisfaction remains; this is inclusion-minimal, not a separate minimum-cardinality optimization. |
| Numbering | `kits.rs:741–781` `View::{local,card,seats}`; `app/create.rs:1695–1779` | Queries use shape-local seats; outputs use card seats. Validate total, in-range mappings and shared-seat associations before querying. Do not inherit `View::card`'s missing-map identity fallback for malformed draft associations. |

One refuge is one shape; paths are alternatives within it. Actual output semantics are spec `:16231–16360`; API §3.7 (`design/SPEC_mr_codec_api.md:393–535`) remains admitted-result capture. Planned counts describe declared seed groups, not verified independent secrets. Display names, future identities and root-command text must not substitute for draft provenance.

`revocable_gift` (`kits/refuges.rs:482`) also uses full path-seat containment: an “any time” path within S(creator), plus a path containing a gift-listed seat. Retain this predicate separately from quorum satisfaction. `fewest_others` enumerates person combinations without its own work cap; STOP-A does not bound that search. Any new budget must report unavailable when exhausted.

## STOP-A: established old proof, conditional new proof

The earlier `design/agent-reports/w14-stage2-typed-analysis-limit-recon.md` proves the admitted slot-0 route, not arbitrary public trees. Independently inspected its prerequisites at R. `paths.rs`, `eval.rs`, `walk.rs`, `tree.rs` are unchanged from its `ac87bc01` baseline.

`kits/refuges.rs:281` `refuges` first obtains `member_key_sets(epoch,0)?`; `:311` `to_card` retains that evaluator/path for `Quorum::Over`. `paths.rs:1099` calls collapsed `member_paths` **before** catching only uncollapsed `member_leaf_paths` exhaustion. Both work caps are 4096 (`:40`, `:1089`). Excess signing combinations can therefore have exact Groups/Tree answers; collapsed lock-path exhaustion propagates.

Creation and decode use `unit_walk` (`app/create.rs:1757,1779`; `card.rs:1491`), which starts fresh IDs (`walk.rs:256`; `tree.rs:170–209`, `Ids::fresh/from_md1`). Evaluator slot 0 clones that root (`eval.rs:625`); row rewrites apply to later slots. `paths.rs:867–937` preserves the same checks/tree through caching.

The counting recurrence (`paths.rs:1261–1376`, `signs_alt/signs_cross/signs/min_signers_within`) filters the unrestricted walker (`:297–458`, `check_count/cross/Walker::{paths,thresh}`). Each retained lock-ID set is supported by the unrestricted recurrence. Alternatives cannot enlarge cardinality; conjunction products are bounded by the earlier product check. Thresholds require the stronger argument: previous-child and current-child lock-ID universes are disjoint, so union is injective on their Cartesian product. A counting product above 4096 therefore forces more than 4096 distinct unrestricted insertions, including intermediate prefix/count states. Checking only final paths would miss this premise.

For the proposed internally normalized route, establish all of these before using that implication:

1. Public template/snapshot inputs only; no supplied `Walk`, `ENode`, `Path` or evaluator. Internal parser keys remain structural scaffolding and never reach output/create.
2. Fresh unique IDs, supported tags, repeated-placeholder rules and checked mappings; immutable slot-0 tree, all template IDs below `template_id_limit`.
3. Validated structural/row/axis facts, selected qualifying epoch and successful collapsed enumeration. Parsing alone certifies shape, not typing/sanity (`template.rs:12–16`). `Evaluator::new` alone does not replace writer checks; inspect `rows.rs:445` `writer_table`, `guard.rs:469` `row_check`, `:643` `writer_policy`.
4. Counting uses the exact retained path/tree/local mapping, unchanged caps and recurrence, including caches. All-path-keys queries retain a satisfaction witness and must return an exact minimum.

This is a proposed proof obligation, **not proof that a new API already establishes it**. Existing `gs_skeleton_fallback_on_duplicate_ids` (`paths.rs:2560`) demonstrates that `from_walk` accepts malformed ID provenance; cache fallback is not validation.

## States and timing that must survive

| Observation | Required distinction |
|---|---|
| `try_first_receivable_epoch`, `eval.rs:968` | `Err(TipLeadOverflow)`, `Ok(None)` and `Ok(Some(0))` differ. Missing tip is incomplete; no qualifying epoch remains explicit. Neither convenience `.ok().flatten()` (`:1010`) nor admitted `refuges`' `.unwrap_or(0)` defines draft behavior. |
| `member_paths_checks`, `paths.rs:919` | Preserve slot, axis, epoch, refused-row and invalid-member causes; `TooManyPaths` means analysis unavailable, not no paths. A known empty collection is valid only after successful computation. |
| `min_signers_within`, `paths.rs:1364` | `Err` arises from tree lookup. `Ok(None)` conflates failed counting (limit/unsupported tag) with absent exact lock-set witness. Only established provenance/pre-enumeration can disambiguate it by proof. Otherwise retain an internal reason-bearing result before projecting public states. |
| `SpendPath::{satisfied_by,fewest}`, `kits/refuges.rs:59,77` | Do not copy swallowed errors or all-key-count fallback into the new route. Unavailable must not become Never, zero, empty paths, or a definitive minimum. Dependent alone/needs/creator facts inherit unavailability; known assignments can remain visible. |

`opening_parts` (`kits/refuges.rs:226`) retains latest unreached height/time locks and per-deposit wait, omitting reached absolute locks. `tip.rs:337–363` uses 570/630-second height-band edges; relative block waits use 540 seconds, time waits their stored value ×512. `guard.rs:2817` `delta_duration` uses its own rounding. These are observed codec conventions, not new external protocol claims. Carry raw conditions, tip identity, provisional epoch, FIXED/ETERNAL and horizon alongside presentation; reaching a date does not eliminate a relative wait.

`guard.rs:1924` `late_paths` examines **all slots**, not only displayed slot 0; `past_2140_refusal` precedes overridable `late_unlock_verdict`. Preserve both actual admission tiers. Horizon/chain bounds need their existing evaluator context, not a display-derived epoch cap.

## Smallest neutral computation seam

Recommend internal computation over checked per-shape evaluators, total seat mappings, resolved held/root/hot relations, and explicit timing context. Share path/quorum queries, mapped membership, conditional closure, alone/collaborator/minimum/reason witnesses and creator predicates. Keep epoch selection separate so admitted fallback-to-zero and draft no-epoch handling remain distinct. Adapt admitted `KitCard` and normalized draft data into this seam; never construct a pretend card. Reuse leaf value types only where meaning is identical, wrapped in draft status/provenance.

Keep kit formatting/commands, identities, admission checks and callbacks with their existing owners. Preserve `app/create.rs:963` missing-key refusal, `:3528` minted capture, `:3950` W-LOUD refusal and `:4061` kit capture order. Extraction must not move failure-producing work earlier in create. API analysis does not deliver GUI consent or final-outcome gates.

## Bounded fixture and mutant proposals

Expectations below are independent set/arithmetic deductions, not executed fixtures. Exact requests remain parent work. All public fixtures use synthetic signet plans, no secret inputs.

| Fixture family | Independently expected facts; mutation to catch |
|---|---|
| Shape/path/mapping | One shape with two alternatives: one refuge/two paths. Split into two shapes sharing one seat: two refuges, shared seat preserved. Local `[0,1]` mapped to card `[2,0]`: held card `{2}` becomes local `{0}`. Catch identity mapping and path/refuge conflation. |
| Identity/roles | Two explicit seed groups displaying A remain two planned groups; reuse one explicit group across two seats remains one. One person with two permitted roles, each holding one distinct seat, yields two role rows but one alone row; missing relationship differs from declared independent. Catch letter/name/fingerprint deduplication and role-local closure. |
| Holds/collaboration | 2-of-3, creator holds seat 0, B holds 1, C holds 2: creator Holds, not Alone; With B wins the tied one-person witness. Holding 0 and 1 gives Alone plus needs-2. Catch Holds→Alone and counting people as keys. |
| Regrow | Seatless creator, qualifying path seats covered across roots 1/2: first qualifying path, roots ordered 1/2. For a sole 2-of-3 path with only two seats root-made: Alone succeeds but the existing all-seats creator test remains Never. Independent gift gives Never; missing root provenance gives incomplete, never Never. Catch quorum substitution for full-path coverage. |
| Hot | Root-made cold parent alone does not close over unheld hot. Explicit parent holding or hot holding does include hot; hot-only holding excludes parent. Catch root/hot conflation. |
| Dates/epochs | At tip `(H,T)`, lock H+100 has edges T+57,000/T+63,000; 144-block wait remains 77,760 seconds per deposit when absolute lock is reached. Δ52,560 → 347…383 days. Test Some(0), no qualifying epoch, overflow, missing tip, malformed row and both late-unlock tiers separately. Catch None→0 and wait→date. |
| Exact fallback | `tests/jf_items.rs:217,247,275`: 8-of-16 has 12,870 signing sets but one path/Groups, minimum 8. Threshold of 15 keys plus older child: two lock paths/Over, minima 8 without wait and 7 with it; seven held keys satisfy only the latter. Catch Over→unknown/Never/all-keys minimum. |
| Limit/provenance | Unique-lock threshold DP: 7-of-14 has max prefix-state size 3,432; 7-of-15 reaches 6,435. Nested disjoint lock supports: 64×64=4,096 versus 64×65=4,160. Use internal recurrence tests until public-template admissibility is established. Exercise duplicate IDs and cap/unsupported-error injection separately; catch bypassed prerequisite, merged IDs, final-state-only checks and unknown→Never. |

Arithmetic was checked with Python integer combinations/products; source fixtures were read, not run. For injected failures assert affected fact status and preserved independent assignments, not merely nonzero exit. Renewed proof tests must distinguish successful empty counting maps from counting failure.

Genuine unresolved product conflicts found: **none**. Exact schema, normalization validation and executable new-route proof remain parent obligations. No other slice's report was read. No runtime probes, builds, suite reruns, external effects, source/spec/plan/test/ledger edits, commits or pushes; only this uncommitted report was written.
