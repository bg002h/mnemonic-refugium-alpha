hot-needs correction r1: 0C/1I/0M/0N

2026-10-31. Independent scoped review of candidate
`dd46834e41e1aafe481107e444066cbad838ea7f`, branch
`build/w14-stage2-plan-analysis`, worktree
`/scratch/code/shibboleth/mr-w14s2-plan-analysis-build`.
Compared `9cb6092b..dd46834e`; read the separately preserved architect report,
whole affected spec/plan sections, public cases, bindings and relevant actual
source. Applicable ancestor/root guidance, architecture workflow/source map,
live coordinator rules/handoff and review brief were read explicitly.

The hot-seat normative correction faithfully resolves the architect's inherited
fixture contradiction. It changes no admission or prior product ruling. One
separate inherited required-case gap prevents accepting the claim that public
case authoring is complete. This is not a final analyzer implementation review.

## I-1 — the no-epoch row-range case only tests row width [pre-existing]

Location: `crates/mr-codec/tests/w14s2_plan.rs:1426–1434` at the candidate;
focused spec §10 `w14s2_plan_no_epoch`, and plan §Explicit plan cases/§Test seams.
The same defective fixture exists before this correction at `d93217f1`.

The required case says a row member/range failure must not become no-epoch
success. Its template is `wsh(and_v(v:pk(@0),after(499999999)))`, with delta52560.
That walk has exactly one unit. The supplied row `keep shift:1` has two
operations and fails `RowWidth { slot: 1, got: 2, want: 1 }` before reaching
member/range validation. A bad implementation that mistakes a valid-width
member error for NoQualifyingEpoch is therefore not discriminated by this leg.
This is a required-case omission, not an analyzer failure observed against the
temporary non-success scaffold. The new policy `set-wait:0` check does not
repair this specific no-epoch distinction.

Independent Rust1.85 probe against the ordinary baseline library established:

| Row | Existing writer result |
| --- | --- |
| `keep shift:1` | RowWidth, got2/want1 |
| `shift:-1` | Valid Rows table, slot_count2 |
| `shift:1` | Epoch0Invalid for slot1: after(500052559) exceeds height range |

Exact fix: in `w14s2_plan_no_epoch`, after resetting `req.tip` to Q, first set
source801's rows to `shift:-1` and assert its normalized fact is known with
slot_count2 and canonical rows `["shift:-1"]`. Then replace only those row
contents with `shift:1` and retain the InvalidRows assertion; additionally pin
source801/line1 on the reported issue. Keep the separate width-invalid case in
`w14s2_plan_policy`. No specification, public signature or inventory change is
needed. Preserve this report before the fix, rerun the affected preflight and
capture the corrected twenty-test RED inputs before relying on the completed
authoring checkpoint. Do not reuse the old source hash as the new baseline.

## Correction and case audit

| Affected rule/case | Review result |
| --- | --- |
| Structurally valid split root/hot | Cold B/D path and hot H path stay separate. Creator root closure yields Regrow(path1,R:B,D), Alone/Never; direct B also grants H; hot-only does not grant B. Revised expectations agree with the accepted closure rule. |
| Root multisig, multikey branch, enclosing key conjunction, hidden threshold | Entered contradictions require InvalidHot at groups.origin/index2/refuge1000. Tests retain known independent paths and declaration counts and cover pending letter/index. |
| Hot in two refuges | Both graph-dependent creator facts are invalid; three independent script paths remain counted. Existing actual create forbids this workaround. |
| Hot Needs | Valid alternatives have quorum1 and empty Needs; hot on a 2-of-2 threshold is invalid for holder facts. No admitted hot/quorum2 witness remains claimed. |
| Neutral projection seam | Plan pins retained seats[0,1], child402/H and other403/D, planned[402,403], projected[D,H], excluding parent401/B. Real shared helper, genuine later private RED and compiled parent-substitution discrimination remain explicitly owed. The fixture oracle is correctly labelled neutral-projection-only. |
| Reversed and same-letter ordinary Needs | Planned group order/multiplicity stays distinct from sorted/deduplicated actual letters. Both actual synthetic fixtures admit with two kits. The zero qualifier is explicitly unknown; the test does not claim verified independent secrets. |
| Mixed direct/root, noncreator root-child, role/root order | Existing and added assertions retain only creator root attribution, path-major/person-minor order, ascending witness deletion, and declaration-order roots. |
| Actual hot parity | Published synthetic Signet inputs admit, choose child M/index0 and seat letters M/P, retain parent-based actual SeedForm and child-based planned identity, and produce empty Needs in both kits. |
| Added size boundaries | Positive8refuges/32seats/16units/32slots precede adjacent refusals. The 33-seat input also has explicit out-of-range typed32, so its InvalidMapping is independently diagnosable despite template rejection. |
| Source, axis and metadata additions | Exact source-content reuse/conflict, case-sensitive names, required/redundant/no-delta anchors, zero/unused deltas and catalogue-default versus Custom cases agree with the specified rules. |
| Comparison basis | Exact clone and explicit network, context, roles/holdings, index/origin, rows contents, typed/ID mappings and policy/metadata variations remain conditional inputs. Later GUI consent and binding comparison are not claimed delivered. |
| No-epoch member/range distinction | I-1 above; the intended range case is not exercised by the current width-invalid row. |

The actual source supports the hot boundary: `hot.rs:90–152` checks the one
branch occurrence, allowed leaves and enclosing conjunctions; `walk.rs:225–252`
does not discover hidden threshold branches; `paths.rs:387–423` preserves
alternative versus conjunction composition. `app/create.rs:1984–1999` rejects
two-shape hot use. `kits/refuges.rs:631–660` emits Needs only at quorum>=2;
`:698–738` supplies the lower witness/attribution operation to extract later.
The correction contains no production source changes and does not fabricate an
admitted Card/KitCard to reach a projection assertion.

## Evidence and limits

- Independently checked all21 receipt input hashes against committed dd46834e
  and all37 archived artifact hashes: no mismatches. All20 per-test excerpts
  belong to their own failures and name the temporary unavailable-only analyzer.
  Their supported first assertions are behavioral RED; later legs remain
  unexecuted. The archived gate records runtime100 and outcomes0, not GREEN.
- Recompiled/replayed the retained hot-parity, ordinary-Needs projection,
  replacement Needs-path and size-boundary probes with Rust1.85.0: four compile0,
  four run0. Actual calls use the required worker stack. These link the ordinary
  baseline rlib SHA256
  `4cfa1f85f618fca7d7c45e391d2c4723752e0c4f47dac91899dc01d8c7a54125`;
  they are not a fresh workspace rebuild or analyzer result validation.
- Independently ran inventory20 and evidence11 selftests: PASS. Checked all18
  TRACE quotes and all existing plan-leg values remain unchanged; only the
  three affected base rules move. New coverage paragraphs and PlanNeeds schema
  ownership include the private companion; the eight mutation IDs remain.
- Parent's corrected specification gate is appropriately scoped to design/
  scripts over11b851a6, with six primitive probes and deliberate negative checks.
  Its receipt does not certify the unfinished analyzer or later GUI.
- No new holder-facing command/advice is introduced. The affected create-input
  fixtures supply template/preset, explicit Signet tip, real synthetic bindings,
  roles and hot inputs; successful actual admission was replayed. No CLI flag
  or manual change is required by this correction.
- Regraded the relevant `w14-plan-spec-r1-trace-totals` deferred Minor: its total
  cells are untouched and it remains deferred. No new Minor/Nit; all four
  implementation debts remain open.

Reviewer evidence is retained under `target/hot-needs-correction-review/`:
`hash-audit.txt`, `probe-replay.json`, four probe logs, two selftest logs and
`no-epoch-row-probe.rs`/`.log`. The new probe initially used the wrong Rust
field spelling; compile-r2 fixed that harness error before the measured run.
That compile error is not a product finding or behavioral RED observation.

Attribution: fold0C/0I/0M/0N; pre-existing0C/1I/0M/0N. The parent authored the
fold under the brief's inherited routing; an effort setting was not independently
verified. Subsequent public documentation and uncommitted helper extraction
are outside this stable candidate. Private RED, implemented analyzer results,
full regressions, runtime signature clients, route proof, eight compiled mutants,
remote CI and two final whole-diff reviews remain later build obligations.
