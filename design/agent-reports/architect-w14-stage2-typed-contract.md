architect w14-stage2-typed-contract: 3 answered; 0 prior rulings changed

Independent contract decisions, 2026-10-30. Fixed draft: `a1f158cf`;
worktree `mr-w14s2-typed-results`, branch `build/w14-stage2-typed-results`,
HEAD `3edd0d4b`, clean on entry. Runtime source matches `ac87bc01`.
References below use that worktree's line numbers; source paths are relative
to `crates/mr-codec/src/` unless a repository-relative path is given.
Read the assigned/standing briefs, ancestor/worktree guidance, coordinator
rules and resume handoffs, API §3.7/stub, actual draft diff, FOLLOWUPS entry,
six typed TRACE rows, named prior decisions and affected source.
This is source inspection, not fresh runtime testing or product acceptance.
The recorded Rust 1.85.0 stub check/clippy/doc PASS concerns signatures only.
I checked the supplied full log's ending and SHA-256 against
`design/agent-reports/w14-stage2-typed-stub-validation.txt`: they match.

## 1. Callback timing: confirm the draft boundary

Call `record_kits` once with complete views immediately before the epoch-axis
block, after the existing role checks and fallible preparation at that point.
Earlier refusals, including unacknowledged W-LOUD, make no call and yield empty
`kits`. Preserve the existing report and callback sequence otherwise.

Why: `app/create.rs:1800` prints the template before role parsing at 1848–1857.
Kit construction is at 3935; W-LOUD returns at 3942. The fallible preparation
at 3946–4024 precedes the epoch block at 4026. Kit/plate output remains at
4445–4469; the checklist remains at 4801–4804. This resolves review r1 S3 M1
(subsequently regraded Important in FOLLOWUPS), without suppressing earlier
template output or exposing kits on refusal. The preamble is already permitted
by the draft. A populated `kits` collection is not a success certificate.

Exact text: retain API §3.7 lines 417–430 and the stub's `record_kits` comment
at 922–926. Replace the stub's `TypedOutcome::kits` comment at 1347–1348 with:
> One per kit, in the order `create` prints them; captured at `Io::record_kits`'s
> boundary before the epoch-axis block. Empty when the run fails before that
> boundary, including unacknowledged W-LOUD. Contents do not imply success;
> inspect `outcome.result`.

Append after §3.7's sentence ending "move the existing printed output.":
> Preparing these views reuses the existing kit/refuge facts and stdout
> formatting. It adds no admission check and does not advance, defer or reorder
> an existing refusal, warning, secret-channel write or printed line. A later
> failure does not retract a callback already made. The other-plate-lines and
> closing-checklist callbacks remain at their respective printing sites.

The boundary does not assert that every subsequent expression is infallible:
for example root reporting/secret plates still use `?` at 4443, 4460 and 4808.
Moving those checks ahead merely to prepare typed stdout would violate parity.
**Fold needed:** adopt the draft and the above contract/comment clarifications;
record the timing must-decide as answered, keeping API build debt open.

## 2. Late-unlock kinds: confirm both variants and the request field

Keep `LateUnlock { shape: usize }` and `Past2140 { shape: usize }`, with the
zero-based failing shape, including 0 on a one-shape card. Keep the draft's
`CreateRequest::accept_late_unlock: bool` and its false default; the production
request already has them (`app/request.rs:136,262`). No new wallet rule follows.

Why: `app/create/policy.rs:116–123` selects the hard refusal before that shape's
other guards; 195–200 selects the overrideable refusal last, only without the
flag. `guard.rs:1888–1964` uses the earliest estimated opening, starting at
2046-01-01 and 2141-01-01, and existing refusal texts. `app/create.rs:2476–2512`
runs shape 0 then each later shape, propagating the first failure. Its `printed`
helper at 1695 suppresses a single shape's display label, not its identity.
The existing `Failure::fail` remains exit 1 (`app/common.rs:23–29`). This is
the representation owed by architect build-stop-1 Q4 and FOLLOWUPS, not a
revision to that ruling. Do not pre-scan all shapes to give a later hard refusal
precedence over an earlier shape's refusal.

Exact text: retain §3.7's failure paragraph and draft enum declarations.
Append to that paragraph:
> Shape traversal and guard order are unchanged: the first refusal actually
> selected determines the kind. Record `Past2140` only at the hard-refusal
> branch, and `LateUnlock` only when the final late-unlock verdict refuses.
> Failure while obtaining that verdict is not itself a late-unlock refusal.
> Record the kind once before the selected error propagates; retain subsequent
> message/numbering mapping unchanged. The flag suppresses only `LateUnlock`.

Replace each new variant's summary comment in the normative stub with:
> `LateUnlock`: The selected refusal for a path whose earliest estimated
> opening is on or after 2046-01-01; `--accept-late-unlock` can override it.
> `Past2140`: The selected refusal for a path whose earliest estimated
> opening is on or after 2141-01-01; no flag overrides it.

Keep their existing shape-field comments. An earlier unrelated failure has no
late-unlock kind; successful runs have no failure kind.
**Fold needed:** adopt the draft additions and these ordering/meaning sentences.

## 3. Strings and plates: confirm stdout bytes; use the child's own letter

Keep leading spaces and existing numbering substitutions, including `  - `.
`notes` excludes its heading and uses the stdout secret-note placeholder.
Secret stderr plate strings are excluded from both stdout plate collections.
Why: `app/create/kitrun.rs:273–365` produces the kit body, mapped bag text,
four-space notes and placeholder; 367–380 separates secret output, stdout
prints and warnings. `mk_encode_lines` at 418–503 produces further stdout
plate instructions. `app/create.rs:4801–4804` adds the checklist prefix.

Exact text: retain the draft's stdout clarification paragraph. Add there and
to the stub's `api::typed` module documentation:
> `KitView::lines`, `notes`, `plate_lines`, `TypedOutcome::closing_checklist`
> and `other_plate_lines` preserve the corresponding stdout line text and
> order, without the stream's terminating newline or whitespace trimming.
> Apply exactly the numbering substitutions used by that line's existing
> printer, including `(typed @j)` where printed. In `notes`, a hidden note is
> `    (a letter line naming a seed's word 1: printed on stderr)`.

Replace the stub's `KitView::ms1_plates` comment at 1411 with:
> One engraved letter per plate in `Kit::ms1`, ascending, retaining equal
> letters for distinct plates. Use `Ms1Plate::letter()` converted to its letter
> character: a `HotChild` contributes its child's own letter, not its parent's.
> `lines` retains the full printed plate descriptions.

Split §3.7's combined plate-fields table row: `ms1_plates` maps to "the engraved
letters in the kit's stdout ms1 plate-label instructions, ascending, one per
held plate, retaining repeats"; `mk1_plates`, `root_plates` retain "card seats;
root numbers, ascending". No additional hot-child field is needed.

Why: `kits.rs:1504–1516,1536–1558` explicitly separates `child_letter`,
`letter()` and the parent-based `name()`; construction retains both at
2156–2165. Crucially, stdout already exposes the child's own letter at
2246–2251: "kit <label>, ms1 plate of <description>: engrave letter <L> as a
plain label next to this ms1 plate". The kit's contents line alone cannot
supply it, but the later plate-label instruction can; stderr is unnecessary.

In TRACE `w14s2_typed_matches_print` (line 7811), append this exact qualification
to its printed-output comparison clause:
> For `ms1_plates`, read the engraved letters from that kit's stdout ms1
> plate-label instructions, sort ascending and retain repeats; for HC use
> the hot child's engraved letter, never the parent letter in its description.
> Compare `lines` separately with the complete printed contents lines.

**Fold needed:** the exact spec/stub/TRACE clarifications above; no CLI change.

STOP-A remains bounded to the existing fact-producing route: `refuges` calls
`member_key_sets(epoch, 0)?` before retaining its path/evaluator for `Signs::Tree`
(`kits/refuges.rs:254–293,65–84`). Reuse that admitted, unique-node-ID, slot-0
pipeline. Bypassing enumeration or admitting hand-constructed trees would
invalidate the prerequisites in the `6b5ed66b` recon and require renewed
architectural review. None of these decisions requires such a path.
Unresolved questions in this batch: none. Implementation, plan and independent
acceptance review remain with the parent; no API implementation is claimed here.
