# W-14 stage 2 typed-results SPEC review r1

**Result: 0 Critical / 2 Important / 0 new Minor / 0 new Nit.** The two
Importants below block specification acceptance. Existing deferred findings are
regraded separately, without counting them again as new findings.

Independent review, 2026-10-30. I did not author the specification. Exact input:
`36b0b9d34ac2f058a5c4f805a040c6e126a88425`, branch
`build/w14-stage2-typed-results`, worktree
`/scratch/code/shibboleth/mr-w14s2-typed-results`. Runtime base:
`ac87bc01b2104fdefeadb4f39423acd58b007032`. The worktree was clean on entry;
`git diff --quiet ac87bc01 36b0b9d3 -- crates` returned 0. The parent subsequently
persisted the separate plan review in `4e908a81`; this review remains against
the fixed input above, not a fold or runtime implementation.

Read workspace/ancestor instructions, target CLAUDE.md, coordinator/RULES.md,
the local architecture routes and delivery receipts, API §3.7 and normative
stub, all ten W14S2API rows, relevant earlier reviews/FOLLOWUPS, the architect
report, STOP-A reconnaissance and the runtime seams cited below. The architect
report is byte-identical to its copy in `1068ce19`. Its decisions are binding;
neither finding asks to change its callback boundary, refusal order or plate
letter decision. No C-class contradiction with those decisions was found.

Input SHA-256 values independently checked:

| File | SHA-256 |
| --- | --- |
| `design/SPEC_mr_codec_api.md` | `920de6e96e7fddbd6bfb69d4447ecd0f9aceb74cdbe8a7c983186eb935e960d8` |
| `scripts/api-stub/lib_stub.rs` | `9192c82a43b7a9a90845db11d84bccc8f3488f529b4a6c9e2557f7011ea6c4ef` |
| `design/TRACE_mr_v0_1.md` | `dd1d2b201164c0afe1f13f0fe7f8f336397f5342cb77332b7d746a6761182b50` |
| `design/agent-reports/architect-w14-stage2-typed-contract.md` | `2e5b32ac789e3bada88c818b63496e2dfcdd9c2493917f1b6f427b79a9dc7320` |
| `design/agent-reports/w14-stage2-typed-analysis-limit-recon.md` | `5e3cf41996fc8214be887138aaa06cb3bc991f59a53913444cee8a0474eac261` |

## I-1 — The typed seed column cannot retain its printed fingerprint qualifier

**Contract locations:** API §3.7, lines 496 and 514; stub `SeatView` and
`SeedForm`, lines 1539–1575. `SeedForm::Own(char)` has only the letter. Neither
it nor `SeatView` can hold the fingerprint qualifier that distinguishes two
printed seed identities sharing that letter. The coverage table also counts
distinct letters as distinct seeds.

**Actual source:** `kits/refuges.rs:377–400` deliberately obtains
`card.seat_seed(i)` and prints its complete `SeedRef`, including `#fingerprint`.
`kits.rs:1349–1385` produces that qualifier when non-hot seats share a letter
with different known fingerprints. `kits.rs:150–175` defines its representation.
The @i rows then print it at `kits/refuges.rs:450–469`.

This is reachable through `create`, not merely an arbitrary hand-built
`KitCard` or the separate `upgrade` verb. Ordinary different nonzero
fingerprints sharing a letter are refused by `seating.rs:5798–5804`, but
`00000000` deliberately bypasses that comparison at lines 5760–5766.
`app/create.rs:2863–2889,3615–3620` passes the resulting fingerprints into the
kit facts. The existing unknown-fingerprint warning does not discard the
qualifier from the table.

Concrete public-data reproduction, from this worktree; no seed words, file
creation or dependencies are required:

```python
import pathlib, re, subprocess
s = pathlib.Path('crates/mr-codec/tests/api.rs').read_text()
k = [re.search(r'const REC' + str(i) + r': &str = "([^"]+)"', s).group(1)
     for i in range(2)]
k[0] = k[0].replace('9a6a2580', '00000000')
a = ['/scratch/cache/w14-stage2-typed-target/debug/mr', 'create',
     'wsh(multi(2,@0,@1))', '--network', 'signet',
     '--height', '324700', '--time', '1790985704',
     '--no-other-cards-on-these-paths', '--preset', 'none',
     '--seat-map', 'B,B', '--keys', k[0], '--keys', k[1],
     '--accept-typed-letter', '@0', '--accept-typed-letter', '@1',
     '--same-seed', '--role', 'alice=creator:B#00000000',
     '--role', 'bob=cosigner:B#5d388376']
r = subprocess.run(a, text=True, capture_output=True, timeout=30)
print(r.returncode)
for line in r.stdout.splitlines():
    if '| B#' in line:
        print(line)
```

Observed exit 0 and these distinct rows, repeated inside each kit's notes:

```text
    alice | creator | B#00000000 (own) | @0 | 1
    bob | cosigner | B#5d388376 (own) | @1 | 1
```

The current type projects both seed cells to `Own('B')`. Seats and holders
remain distinguishable, but the promised seed datum is incomplete and the
specified letter-based seed count is one. Retaining the qualifier only in
`notes` would require the GUI to parse prose to recover a datum the contract
assigns to typed data. This is an Important representation/coverage defect,
not a claim that the existing CLI calculates spending authority incorrectly.
The zero fingerprint is a printed disambiguator here, not verified identity.

**Exact fix text:** retain all existing enum variants and the architect's
`ms1_plates` rule. Add to the normative stub's `SeatView`, after `seed`:

```rust
/// The fingerprint qualifier of the printed seed reference, when present.
/// Taken from KitCard::seat_seed(seat).fingerprint; retain 00000000 when
/// printed. This is a display qualifier, not evidence that a seed was verified.
pub seed_fingerprint: Option<bitcoin::bip32::Fingerprint>,
```

Replace the API types-table seed-column description with:

> `seed` and `seed_fingerprint` together retain the @i table's seed column.
> For `Own` and `Root`, the letter is qualified by `#fingerprint` exactly when
> `KitCard::seat_seed` supplies that qualifier. `Hot` keeps its existing
> parent/length/index form and has no qualifier. Populate these values from
> the existing seat facts, without parsing a printed line.

Replace the coverage table's distinct-letter expression with:

> Count distinct `(letter, seed_fingerprint)` seed references from the seat
> rows; `Own` and `Root` supply their letter and qualifier, while `Hot` supplies
> its parent's letter with no qualifier, as `KitCard::seat_seed` does. The hot
> child is not counted as a separate seed. This count describes the reported
> seed references, not independent proof of distinct secret material.

Append to `w14s2_typed_matches_print` and `w14s2_typed_stdout_fields`:

> Include the signet two-seat public-key request from review I-1, with one
> fingerprint changed to `00000000`, both letters B and the two qualified
> roles. It succeeds; retain the two printed seed qualifiers in distinct
> `SeatView` rows and count two qualified seed references. The typed outcome
> equals the existing API outcome. Do not change admission, warnings, the
> `ms1_plates` letter projection or CLI output to make this comparison pass.

The bounded probe used an existing cached binary; its provenance limit is
recorded below. The fixed-source admission and rendering path independently
establish the missing representational capacity.

## I-2 — The screen-coverage claim silently implies unavailable pre-sitting evaluation

**Contract locations:** API §3.7 lines 506–518 claim coverage of design-note
§7.2, including screen 5's @i/alone/needs tables and creator consent.
`design/DESIGN_w14_refugium_roles_seeds.md:2349–2351` puts those data and
refusals **before any sitting**, with key export at the following screen.
The contract does not explicitly defer that availability requirement.

**Actual source:** a normal first-card request without keys reaches
`app/create.rs:963–988` through `seat_keys` at lines 2049–2060 and refuses
with exit 1. This is before mint capture at 3526, `build_kits` at 3935,
W-LOUD at 3938–3942 and the architect's `record_kits` boundary at 4025.
`create_typed`'s specified wrapper cannot turn this into typed refuge data:
its collections remain empty and its failure kind is `None`.

The user's cross-boundary pointer is confirmed, without reviewing the GUI:
at wallet commit `f081c7bea12c9328c118575b8fe0ecdfcf054997`,
`crates/refugium-view/src/create/run.rs:139–142` calls
`inputs.request(tip, false)`; lines 60–89 intentionally leave the keys empty.
It is currently a path-input call, not evidence of a typed preview facility.

Concrete reproduction (equivalent argv executed through Python subprocess):

```sh
/scratch/cache/w14-stage2-typed-target/debug/mr create \
  --network signet --height 324700 --time 1790985704 \
  --no-other-cards-on-these-paths --template-preset owner-heir \
  --preset classic --seat-map B,P \
  --role owner=creator:B --role heir=heir:P
```

Observed exit 1, zero kit headers, and the existing refusal beginning
`mr: create needs a key for every seat: --keys @j=KEY …` and naming the two
required origin paths. No supplied secret is involved. At the fixed source,
the same early return prevents the proposed typed callback regardless of
whether a renderer could display the template preamble.

The old API spec's MD-5 (`1588–1592`) chooses reuse of `create` instead of a
separate `create_plan` call; it does not bypass this refusal. The later GUI
spec being responsible for its own sentences also does not settle how it
obtains missing facts. The two requirements must not be reconciled by moving
`record_kits`, supplying fabricated keys, bypassing admission, or interpreting
an empty view as “nobody can spend.”

**Exact fix text:** replace the coverage table's introductory paragraph with:

> This table maps GUI data to fields produced by a fully supplied create run
> that reaches `Io::record_kits`; it is not a pre-sitting or template-only
> evaluation contract. A request that fails for missing keys returns its
> existing outcome, empty typed collections and no typed failure kind. It
> does not provide the refuge tables or creator verdicts needed before the
> sitting. How screens 2, 4 and 5 obtain their pre-sitting facts is an open
> input to the stage 2 GUI specification and must be resolved before that
> specification or plan claims those screens are covered. This limitation
> does not change the agreed callback boundary or authorize a new analysis
> route.

Append to the existing `w14-stage2-gui-spec` follow-up's What paragraph:

> Resolve the source of pre-sitting refuge/path/spending and creator-consent
> data. `create_typed` only provides those views after the existing create
> checks; the no-key path provides none. Do not assume the typed-results
> screen mapping implements a preview API.

Append to `w14s2_typed_callback_order`:

> The signet owner-heir request with no keys retains the existing exit-1
> missing-key refusal and template output; it calls none of the minted,
> kits, other-plate-lines or closing-checklist hooks, returns empty typed
> collections and `failure_kind == None`, and matches `api::create` including
> immediate stderr.

This fix makes the boundary explicit and routes the unresolved product need
to its owner. It does not claim that this review has designed that later API
or fulfilled the GUI's pre-sitting requirement.

## Whole-contract case table

These are source/contract conclusions, not claims that future typed runtime
tests passed. Source paths below are relative to `crates/mr-codec/src/`.

| Contract/cases | Evidence and conclusion |
| --- | --- |
| Typed wrapper and forwarding | Stub 1194–1339 and existing `api.rs:89–169`: capture can forward each callback and retain its values while preserving the existing finish/result/report semantics. Immediate Io stderr remains separate from `Outcome::stderr()` (`api.rs:67–85`). |
| Kit timing; early and later failures | `app/create.rs:1800,1848,3526,3935–4026,4443,4460,4808`: preamble precedes role validation; mint capture precedes kits; early refusal has no kits; later fallible operations must stay in place. Captured kits are not a success certificate. I-2 covers the no-key boundary. |
| Body, notes, plate lines and checklist | `app/create/kitrun.rs:257–385,418–503`; `app/create.rs:4445–4469,4801–4804`: complete public formatting can be prepared separately without advancing secret operations. Keep two/four-space indentation, mapped seats and checklist `  - `; omit only the stream newline. |
| Secret-channel separation | `kitrun.rs:240–248,357–367`; `rootrun.rs:873–905,965–973`: hidden word-1 notes use the exact stdout placeholder; root/child plate strings stay outside public plate collections. Preparing views must not invoke the later secret writers. No new secret-string leak found in the specified projections. |
| Roles, modes and ownership | `kits.rs:112–138,240–245,2212–2228`; stub 1381–1449: all six roles, both executor forms, Sealed/Open/Executor, and separate kits of a multi-role name are representable. Determine executor letters from the role declaration, not residual plate count. Match plate ownership using each kit's role-qualified label and existing generator provenance. |
| Plate projections, hot child and repeats | `kits.rs:1504–1558,2246–2251`: use the child's own engraved letter, sort letters and retain repeats; full descriptions remain in `lines`. `mk1_plates` are stored card seats; root numbers are preserved. I-1 does not change these architect-approved projections. |
| Refuge identity | `kits/refuges.rs:254–275,678–719` and `app/create.rs:3644–3696`: shape order, display id, optional name, FIXED and first-receivable epoch (0 fallback) have source facts. Views concern slot 0, not every member wallet. |
| Path seats, holders and Who | `kits/refuges.rs:184–203,282–359`: local seats map to card seats; holders are distinct person names in role order. Alone/Together/AnyOf/RequiredWith/AtLeast reflect the existing signing-set reading, not just key counts. |
| Opens | `kits/refuges.rs:219–249`: latest unreached height, latest unreached time and maximum relative wait in that order; reached absolute locks disappear; no parts means any time. Band/TimeLock/AfterEachDeposit cover this existing printed form. |
| Seat rows and seed forms | `kits/refuges.rs:377–400,431–471`: one row per seat/holding role, or a no-holder row; path memberships ordered. Own/Root(Some)/Root(None)/Hot preserve provenance except for I-1's missing fingerprint qualifier. Do not deduplicate the rows by seat or person. |
| Alone and needs | `kits/refuges.rs:110–181,475–638`: union roles by person, add regrowable root seats only as existing code does, preserve hot-parent authority, distinguish empty cells from Never, and choose the fewest other people with existing role-order tie breaking. `held` and per-root letters come from the existing reason computation. |
| Creator verdict | `kits/refuges.rs:781–864`: Holds means the creator holds a seat, not necessarily that the creator alone satisfies a path. Regrow uses the first qualifying path and root-grouped letters. Never follows the admitted W-LOUD case. The verdict is common to every kit even though its text is not. |
| Failure selection | `kits.rs:2823–2832`, `app/create.rs:3938–3942`, `shapes.rs:164–220`, `policy.rs:116–200`: capture semantic selection, never parse its text. Gift metadata is only the gift variant; ShapesLine includes duplicate name/fixed, excludes unrelated grammar failures. |
| Late-unlock variants and request | `policy.rs:116–123,195–200`, `app/create.rs:2476–2512`, `guard.rs:1888–1964`: preserve shape traversal and first selected refusal; distinguish verdict acquisition failure from refusal. Both kinds carry actual zero-based shape; the flag suppresses only the soft tier. Stub field/default 438/521 matches production request 136/262. |

STOP-A remains source-resolved only within the recorded admitted-card route:
`refuges` calls `member_key_sets(epoch, 0)`; `paths.rs:1099–1105` first requires
collapsed `member_paths`, then handles the separate leaf-set enumeration cap.
The later counting walk and its `None`/error sites are at
`paths.rs:1261–1374`. The reconnaissance's unique-ID, immutable slot-0 and
prior-enumeration prerequisites are essential. Reusing those facts is
implementable; a new arbitrary-tree or pre-sitting route would need its own
analysis. No generalized claim of exact analysis for arbitrary public trees
is made here.

## All ten W14S2API rows

| Row | Contract review |
| --- | --- |
| `w14s2_typed_kitview_refuges` | Field comparison follows the correct source tables; extend the seed representation as I-1 requires. |
| `w14s2_typed_alone_spend` | Empty cells, Alone/With/Never and needs lines correspond to distinct source branches; preserve role-order ties and the per-person union. |
| `w14s2_typed_creator_verdict` | Per-refuge verdict in every kit is explicit, including the two-root letter grouping. No need to infer it from a non-creator kit's silence. |
| `w14s2_typed_failure_kind` | QMS covers one refusal and empty kits. The separate reviewer owns the newly reported multiple-refuge payload/callback/control obligation; it is not duplicated here. |
| `w14s2_typed_band` | Unreached-height band versus empty any-time path follows `when_text`; no wider every-height guarantee follows. |
| `w14s2_typed_matches_print` | Named fixtures cover the listed enum variants and accepted/refused outcomes. That is not completeness: I-1's reachable qualified seed case is absent. Preserve the stdout hot-child-label oracle separately from contents descriptions. |
| `w14s2_typed_callback_order` | Architect's early capture is consistent with the existing minted/kits/plate/checklist sequence. Add I-2's missing-key control; later failures cannot retract earlier hooks. |
| `w14s2_typed_late_unlock` | Correctly requires actual shape and first-refusal order, accepted soft control, hard refusal and unrelated-failure control. Source supports adding metadata at the selected branches. |
| `w14s2_typed_shapes_errors` | Covers the previously undecided duplicates and original line/block coordinates. CRLF normalization preserves the physical line enumeration. |
| `w14s2_typed_stdout_fields` | Whitespace, secret placeholder, multi-role labels and repeated hot/seed letters are explicit. Add I-1's qualifier check; public string equality alone cannot prove typed metadata completeness. |

## Deferred findings regraded

| Existing finding | Disposition at the fixed input |
| --- | --- |
| FOLLOWUPS `w14-stage2-typed-results`, earlier r1 S3 M1 regraded Important | Timing decision closed by `1068ce19` and the fold. Implementation remains owed. I-2 concerns the separate coverage promise, not reopening that timing choice. |
| Stage-2 spec r1 S3 M2: notes/plate form | Closed as a contract ambiguity: spaces, heading exclusion, placeholder, numbering, hot-child letter and repeat retention are explicit. Runtime secrecy/parity is not yet proved. |
| Stage-2 spec r1 S3 M3: `height_band` at/below tip | Remains Minor. `tip.rs:349–361` applies the signed formula, which reverses edges below the tip; `when_text` calls it only above the tip. GUI use of “any other height” still needs that domain qualification. No escalation from this fold. |
| Stage-2 spec r2 S3 M-1: TRACE's codec-test placement versus CLI fixtures/comparison | Remains the filed Minor: TRACE 7802 still says codec `tests/api.rs`. Fixture plumbing and executable placement are the separate plan reviewer's scope; no duplicate operational validation here. |
| Stage-2 spec r2 S3 N-2: shared W14S2 phase tag | Closed: the ten rows now use W14S2API. This observation is not an inventory-gate implementation review. |
| Stage-2 spec r3 S3 M-1: duplicate name/fixed classification | Closed by §3.7:461–462 and `w14s2_typed_shapes_errors`; source branch locations preserve file line/block. |
| Stage-2 spec r3 S3 N-1: `other_plate_lines` parenthetical list | Remains Nit. The normative complement rule includes the hot-path handover line at `kitrun.rs:375–381`, although the illustrative list omits it. |
| Stage-2 spec r3 S3 N-2: FOLLOWUPS omits RoleKind/CardModeView | Remains Nit. The stub still defines both; the FOLLOWUPS list is not exhaustive despite its appearance. |

No existing touched deferred finding was escalated. Untouched product-wording
debt, the frozen older plan, GUI implementation, and unrelated stages were not
reopened. This report does not edit FOLLOWUPS; the parent retains folding and
bookkeeping ownership.

## Advice, input contract and validation limits

The new API adds no holder command or remedy. Its string fields carry existing
advice, so the contract must retain entire lines, qualifiers, role labels,
numbering substitutions and per-root letter groupings. It must not synthesize
new advice from a lossy seed projection. `--accept-late-unlock` remains a
boolean defaulting false, not an unconditional bypass. `--shapes` still takes
a file path; it does not inject name/fixed into the card. Requests continue to
obey §3.6's parsed-field/combination requirements, explicit network and the
API's caller-stack requirement. Root/seed prompts and warnings remain at
their original sites. No real wallet material was read.

Inspected `design/agent-reports/w14-stage2-typed-spec-gate.txt`: it records
signature check, clippy, rustdoc, ten-row static inventory, TRACE/static checks
and their self-tests passing, and baseline discovery rejecting the missing
typed tests. The three contract-file hashes match that record. These checks
do not establish runtime behavior, assertion correctness or test completeness.
I did not rerun them or independently audit the plan/gate implementation.

The two small CLI probes above reused the binary located by the recorded
baseline discovery metadata, `/scratch/cache/w14-stage2-typed-target/debug/mr`.
Its version is `mr 0.1.0-dev (1068ce19-dirty)` and its SHA-256 is
`7e69f37435651b0e63feb0253d78149c4406e5adc1b377eedc50366f2e0c68e4`.
That label is not exact-head attestation; the observations are supplementary
to the fixed-source proofs, not runtime acceptance of `36b0b9d3`. The initial
shared-letter invocation incorrectly used `--template` and exited 2; the
reported successful invocation uses the existing positional template argument.
No typed API exists at this input, so none was run. No build, full suite,
dependency installation, Core/node call or secret-erasure experiment was run.

Only this report was written. No specification, source, plan or other report
was edited; no commit or push was made. Findings and observations are preserved
here before the concise handoff to the parent.
