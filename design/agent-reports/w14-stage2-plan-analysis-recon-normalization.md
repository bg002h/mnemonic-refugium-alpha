# W14 stage 2 public-plan reconnaissance: normalization and request inputs

Read-only reconnaissance, 2026-10-31. Parent retains specification, fixture-contract and implementation authorship. This is neither a new API contract nor a gate review.

**Exact inputs and method.** Product Git root `/scratch/code/shibboleth/mr-w14s2-plan-analysis-spec`, branch `spec/w14-stage2-plan-analysis`, clean on entry; metadata HEAD `d996cccff8da0dc5b2b08c5def4fbb8d0a46519f` (M); merged runtime `5b9a17bb42f2037449ef0e4026f1dddfebf86aca` (R). Git verified R is M's ancestor, with no differences in `crates/`, the API stub, main/API specifications or frozen design; those paths also matched the working tree. Wallet `/scratch/code/shibboleth/refugium-wallet`, clean `main` at `f081c7bea12c9328c118575b8fe0ecdfcf054997` (W), manifest/lock pin `eddde265af1b68d3d1e3b463c0ce004537af01d1` (P). No fetch performed here; the brief records its fresh fetch.

Read ancestor/root guidance, live coordinator RULES, startup brief, architecture routes/receipts, all six answers/nine obligations at coordinator `4375b69771af3a0536babe112ee8c92f91fa2182` (A), frozen design §10, API §3.7 and relevant normative stage-2 semantics. The other reconnaissance report was not read. Only this uncommitted report was written.

Below, codec paths are relative to `crates/mr-codec/src/` at R; design references use M. Wallet paths explicitly use W. Line numbers supplement symbols.

**Observed inputs and normalization.**

| Source anchor | Checked fact / implication |
| --- | --- |
| `app/create.rs:84`, `TEMPLATE_PRESETS`; `:1343`, `preset_named` | Ten choices: owner-heir, 2of3-heir, 3of5-2heirs, gift, gift-solo, each with a `-tr` variant. Seat counts respectively 2, 4, 7, 2, 1. These expand to public template text. |
| `app/create.rs:1362`, `template_text`; `app/create/shapes.rs:112`, `parse`/`block` | Exactly one template/preset; slot table explicitly required. Shapes contain template, slots, epochs, deltas, anchors, own-wallet slots, optional name and FIXED. Single-template create has no name/FIXED field. |
| `app/create.rs:1630`, `run_numbered`, especially 1693–1779 | Shape 0 establishes typed→stored numbering. Later shapes translate known typed seats through that map, retain otherwise-unmapped numeric seats, canonicalize, parse, then build local→card vectors. The map is extended over card-seat indices through the largest used seat; this is not a generic append-by-encounter allocator. |
| `app/create/shapes.rs:275`, `renumber`; `:297`, `canonical_order` | Later-shape sortedmulti keys sort by card-seat number; tap branches put the subtree with the lower card seat first. Local numbering follows the resulting first occurrence. Unit order follows the canonical tap-leaf order. |
| `app/create.rs:408`, `seat_map`; `:139`, `Numbering`; `:364`, `rounds` | Seat-map letters are in **stored** order; key/round/hot bindings use typed numbering on first-card create. A–P plus the designated hot position are supported; letters are not independent seed identities. |

`ShapeSpec`/`Slots` are effectively private through `pub(crate) mod shapes`; `MoreShape`, `Numbering::new`, `template_text`, `slots_of`, `table_rows_of`, `axis_presence` and `kind_used` are private extraction candidates. Share their semantic work, retaining CLI formatting/admission order in its adapter. Do not expose `MoreShape` wholesale: it contains a keyed `Template`.

`shapes::read` and `table_rows_of` read files independently. A shapes-text snapshot alone leaves nested `slots FILE` unresolved. Snapshot all resolved public text/rows once, including source-line association and resolution context. Neither a retained pathname nor rereading it establishes identical retry inputs. The existing rows-text parser trims lines, skips blank/comment lines, normalizes CRLF, records line numbers and checks width; extract this parser independently of filesystem reads.

**Rows, bounds and timing.**

`template.rs:261` (`parse_template`) rejects checksums, repeated placeholders, unsupported use sites, hash fragments and misplaced markers; `MAX_KEYS=32` also bounds typed numbers to 0–31. Its synthetic-key mechanism certifies representable shape, not typing/sanity. Preserve the bare-sh restriction (`app/create.rs`, `run_numbered` calling `eval::bare_sh_refused`). `walk.rs:256` (`unit_walk`) allocates fresh node IDs and caps units at 16. Callers must not provide Walk/Path trees.

Shapes cap at eight (`shapes.rs:30`). Names are optional; supplied names contain 1–40 Unicode scalar values, no controls or leading/trailing ASCII space, and are distinct within the file (`name_refusal:80`). `fixed` takes no value and changes metadata/advice, not epoch selection or admission. Normative anchors: `design/SPEC_refugium_mr1.md:27815` and `:33785`.

`rows.rs:246` (`Preset`) gives `none` one implicit slot; `classic` has 16+L slots, L the lock-bearing unit count. Explicit rows describe slots 1 onward in normalized unit order. `canonical_table:410` checks operations/width, caps total slots at 32 and canonicalizes preset-equivalent rows. `writer_table:445` adds no-path/all-keep/duplicate-row and member typing, sanity and timelock checks. `Evaluator::from_walk` (`eval.rs:546`) is deliberately recovery-tolerant and alone cannot certify draft validity. Work-limit refusals must remain distinguishable from malformed input.

`run_numbered:2225–2448` resolves axes, rows, horizon and evaluators. A catalogue choice supplies default Δheight=52,560; identical raw text does not. Horizon omission means ten years; explicit first-card horizon is 11–63 and requires some axis. Lead defaults to 30 days. `guard.rs:99`, `Lead::from_days`, converts this to 4,320 blocks and 2,592,000 seconds. Each shape retains its own axis, epochs choice and rows; card-wide room/slot bases also affect evaluator bounds and must not disappear during extraction.

`axis_presence:612` requires an anchor exactly when a supplied delta lacks a template after-lock of that kind; forbids redundant anchors and anchors without deltas. Anchor height range is 1–499,999,999; time range 500,000,000–2,147,483,647. Zero deltas fail evaluator construction. Unused deltas need explicit `epochs` (`kind_used:586`). Small-delta and other policy overrides remain actual admission choices.

Use an explicit identified network/tip snapshot and validate its numeric domain; `CreateRequest` uses optional u32 height/time, while `eval::Tip` exposes i64. `tip.rs:112`, `check_tip`, also checks impossible chain values. `guard::writer_policy:643` combines structural checks with tip-dependent first-receivable checks; separate these concerns for partial drafts. `eval.rs:968`, `try_first_receivable_epoch`, preserves error / no epoch / epoch 0. The admitted kit's epoch-0 fallback (`kits/refuges.rs:284`) is expressly not the draft rule (A answer 2). Missing tip need not erase known assignments, but dependent timing/spending facts cannot become definitive.

**Minimal seams recommended for parent specification, not proposed Rust signatures.**

| Value boundary | Information to preserve |
| --- | --- |
| Public immutable request | Ordered stable refuge IDs with catalogue provenance or resolved text; explicit row choice/content; axis/epochs/own-wallet/FIXED/name choices; network, tip identity, lead, horizon and applicable card-layout context. Preserve unresolved fields as unresolved. |
| Assignment graph | Stable person and seed-plan IDs, ordered role assignments, seat→group/letter associations, supported declared root membership and held-hot dependencies with provenance. Explicitly independent/none differs from absent evidence. |
| Normalized mapping | Stable refuge ID↔shape position, typed↔stored seats, each shape's local→card vector, normalized unit/row association, resolved defaults and snapshot identity. These support later actual-key remapping and comparison. |
| Partial facts | Known-under-plan, incomplete, invalid and analysis-unavailable at the affected fact/refuge. Missing assignment/provenance is incomplete; malformed supplied structure invalid; unsupported dependencies/exhausted analysis unavailable. None may masquerade as empty known paths, zero quorum or Never. |

Share public immutable leaves such as network/axis/row/role meanings where appropriate; do not accept secret-bearing `CreateRequest`, admitted Card/KitCard, arbitrary trees, secret words/passphrases/ms1 or invented key evidence. A future public-template parser must not expose synthetic keys/fingerprints/descriptors/identities.

Role syntax and plan consistency can share `kits.rs:298` (`parse_role`) and pure portions of `check_roles:2530`: exactly one creator, creator has no second role, other people may have distinct roles, duplicate person-role entries refused. Person ownership uses the union of roles, while role checks remain per role (`design/SPEC_refugium_mr1.md:16092,16231`). Actual key/path/network/stub/duplicate-key checks, verified letter/seed relationships, root derivation and chain/sibling checks stay actual admission (`seat_keys:911`, `template::Keys::Given`, create root/seed paths). No independence/parentage follows from equal letters, fingerprints or names. Preserve the no-seat-root, pin-epoch and refugium-of cuts; no stages 3/5 closure expansion.

**Actual wallet adapter gap.** At W, `crates/refugium-view/src/create/run.rs:21,49,64,139,184` defines CreateApi, Inputs, request, run_path_call and run_mint. Inputs carries one template preset, one slot preset, role strings, stored seat-map text, heir-card modes, key strings and four consents. The path call supplies no keys; Mint refreshes the tip. `create/mod.rs:1392`, `inputs`, builds these values from rows. At P, `TEMPLATE_PRESETS` has six entries; W's `offered_presets:757` exposes three Guided or six Advanced choices. Current W does not carry the new ordered refuge/mapping/seed-provenance/timing model. This identifies required adapter information, not a GUI implementation or a reason to reduce stage-2 coverage to the older pin.

**Independent fixture facts for parent use.** These are source-derived expectations, not executed Rust fixtures or admission claims.

| Public fixture | Independently decidable expectation |
| --- | --- |
| F0: `wsh(or_d(pk(@1),and_v(v:pkh(@0),after(1260000))))`; F1: `wsh(sortedmulti(1,@2,@1))`; F2: `tr(@0,{pk(@2),and_v(v:pk(@1),older(52560))})`, in that order | Typed→stored {1→0,0→1,2→2}; local→card F0=[0,1], F1=[0,2], F2=[1,0,2]. F2's first leaf/unit holds card seat 0 and the wait. Shared card seat 0 remains one seat across all three refuges. Comparator precedent: `crates/mr-cli/tests/fi4_shapes.rs:1091`, `fi_shapes_create_sorts_keys_branches_and_units` (read, not run). |
| Above, stored letters A,B,C with explicitly distinct planned groups; Alice creator:A, Bob cosigner:B plus executor without letters, Carol cosigner:C | Typed @1 associates with A, @0 with B, @2 with C. Three planned groups and three people, four role assignments; Bob's second role adds neither a person nor a seed. Equal replacement letters must not merge independently identified plan groups. |
| Signet, time 1,800,000,000; gift catalogue, slots none, lead 30 days; heights 1,250,000 then 1,260,000 | Provisional epoch selector gives 0 then 1; recipient/executor locks 1,260,000/1,312,560 then 1,312,560/1,365,120. Python independently checked this arithmetic; no policy-success claim. FIXED changes neither result. |
| Raw gift text without delta versus catalogue; raw wait-only template; reached lock | No implicit raw-text delta. Relative waits remain per deposit. At height 1,260,000 with lead zero, catalogue epoch 0's recipient height lock is reached. |
| Height-only selector: raw `wsh(and_v(v:pk(@0),after(499999999)))`, Δheight=52,560, no extra rows; signet tip height 499,999,999/time 1,800,000,000, lead 30 days | Last valid epoch is 0; target exceeds the last height lock, so the selector returns None. This isolates the selector expectation, not complete policy success. |
| Snapshot changed; malformed row; missing tip | Changed content changes the comparison basis; malformed row is invalid; missing timing is unavailable/incomplete, never fabricated epoch 0. |

**Conflicts and limits.** No genuine unresolved product conflict identified. Exact schema, supported Advanced domain, public size/resource limits beyond existing bounds, renewed analysis-limit proof, complete fixtures and later GUI comparison/consent gates remain parent-owned work under A's nine obligations. Source reading and Git equality checks plus scalar arithmetic only: no mr probe, installed-binary verification, compilation, tests, Core/device/wallet operation or external protocol claim. No commits, pushes, source/spec/plan/test/ledger changes or other report reads. Final status showed another agent's untracked report; it was not opened or changed. Tracked files and index remained unchanged.
