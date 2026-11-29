# R0 r6 — fold I plan, lens B (buildability and test integrity)

- Artifact: `design/IMPLEMENTATION_PLAN_mr_fold_I.md` at `b76262da`
- Scope: the round-5 fold only (`git diff d1c72d0d b76262da`): RB5-I1, RB5-I2, RB5-I3, RA5-M2, RA5-M4
- Reviewer: independent, read-only (no builds); every claim below was checked by grep/sed at HEAD

## Machine-checked, and holds (not findings)

- **A6** re-run: FI-1 30, FI-2 23, FI-3 40, FI-4 23, FI-5 7, FI-6 41, FI-7 27, FI-8 17, FI-9 4, FI-10 18, total 230; [ptr] 38; guards 9; re-quoted/unchanged 30. This matches §12 and the controller's figures. The new sub-bullets ("  - ") are not counted as rows.
- **A10** re-run, output identical to the plan's A10 result (L1488):
  `corpus_m4.rs {'<top>': [73], 'vectors': [209, 224, 226, 231]}`, `corpus_m5.rs {'rows_prefix': [205], 'vectors': [242]}`, `m4_common {'flags': [216], 'bits': [240, 287]}`, `m4_header.rs` (the 10 re-quoted rows), `m4_props.rs {'m4_hdr_prop_roundtrip': [395]}`, `m7_common {'CLEARED_FLAGS': [42], 'varint': [127], 'scan_header': [138], 'set_id_header': [294]}`, `m7_identity.rs {'m7_id_oracle_sweep': [968]}`; `m4_*` 38, without an `mr1` 37.
- **The hand-laid old-layout sweep is complete** apart from RB5-M3 (filed, §10).
  - Every `B::start`/`B::default` in the tree is in `corpus_m4.rs` (L71, L209–342) or `corpus_m5.rs` (L205, L242). `corpus_m5.rs:21` imports `B`. Every other `corpus_m5` raw vector (`one_op`, `op10`, …) goes through `rows_prefix`.
  - `corpus_m6/m7/m8/m9/m10a/m10b` lay no header bits: their `.push(` calls are Vec pushes, and `m8`'s are chunk headers.
  - In the tests, every `Bits::new()` in `m4_header.rs` outside the re-quoted rows is either a field fragment handed to the `Raw` oracle (L945, L1101–1137, L1895, L1986, L2112) or version-only (L1319).
  - `m8_common::header_bits` is the chunk header.
  - The one raw flag write outside the oracles is `m4_props.rs:68` (`b.push(flags & !(1 << 6), 12)`), which is RB5-M3.
- **Cites in the fold verified.**
  - `corpus_m4.rs`: `B::start` L69–77, and `raw(` count 26.
  - `corpus_m5.rs:21`.
  - mr-codec `handout.rs`: `DEADLINE_SPEND` L202, `deadline_current_line` L214, `current_command` L1394 (fn L1385), `call.head` L1129 and L1203, callers `address.rs:188`, `member.rs:192` and `handout.rs:268`, `:1457`.
  - mr-cli `export.rs`: L1218–1222 (the spend tag), L2654 and L2774. mr-codec `export.rs`: `SPEND_LINE_HOW` L366, `spend_header_for` L400/401.
  - `member.rs`: L50 (`default_value_t = Form::Descriptor`), L337, L338, L343 and L446–449.
  - `policy.rs:212`.
- **The runnable-command definition (L287–292) classifies A11's 34 sites as intended**, with one exception, RB6-M2.
  - Prose stays prose: `SPEND_LINE_HOW`'s "`mr member --for-spend` prints …", `member.rs:707` "(`mr member --as descriptor` …)", `plates.rs:966–968`, `handout.rs:265` "`mr current` offers…" and `handout.rs:1434` "`mr current …`". Each has a non-card next token or none.
  - The runnable spans are counted: the recipe's two `call.head` spans, `policy.rs:212`'s `` `mr current MR1_CARD …` `` and `current_command`'s span.
- **Kit sheets hold no runnable `member|address|current|units` command at HEAD.** `kits.rs`'s only `CARD_PLACEHOLDER` commands are `mr verify` (L1726, L2311–2314), so "0" is the right count.
- **The recipe count of 2 is right.** On every `member --for-spend` run, `spend_recipe` (`handout.rs:1097`, called unconditionally at `member.rs:548`) prints `call.head` in exactly two lines: L1129 ("save the JSON …") and L1203 (step (4)). No other runnable line reaches that run, because `DEADLINE_SPEND` is skipped under `for_spend` (`handout.rs:144–145`).
- **RB5-I2's rows now agree.** L749 restricts the prefix to human-readable lines (D9 (b)) and names `member --as descriptor` with bare `receive:`/`change:`. L752 checks those lines bare, and D9 (b) (L319–331) exempts them. `member`'s `member (…)` heading is on stdout (snapshot `m11_golden__member_oh_descriptor`), so "heading carries the id" is reachable.

## Finding → resolved?

| Finding | Resolved? | Why |
|---|---|---|
| RB5-I1 (`corpus_m4.rs` builder and raw vectors) | **yes** | Scoped in "Old-layout oracles" (L564–574), §3a and Files (L460). It is ordered before `corpus_m5.rs`, and A10's result is updated. The sweep above finds no other hand-laid header except RB5-M3, which is filed. Residue: RB6-M1 (the "refused for the reason its name gives" claim has no check) and RB6-N1 (the line range and builder count). |
| RB5-I2 (L711/L714 contradiction) | **yes** | See above. No remaining contradiction among FI-4's shape rows on line form. |
| RB5-I3 (row L715: no criterion, no count) | **partly** | The definition, the exact per-source counts, the shape match and the re-runs are all added. But the `create` count (2) and both deadline clauses cannot occur on J4's card, which has no epoch axis and no absolute lock (RB6-I1). Also, one listed printer is invisible to the definition (RB6-M2). |
| RA5-M2 (export spend-line header) | **yes** | The rule is in D9 (a) (L313–319) and Files (L737). The row `fi_shapes_export_spend_header_names_the_shape` can fail both ways (K = 2 form, K = 1 byte-unchanged). L1218 is the only spend-line tag. The other `[card …]` tags, `export.rs:1282` (skipped-target heads) and `:2871` (member-block labels), are not spend lines. |
| RA5-M4 (`DEADLINE_SPEND`) | **partly** | The rule is right. But its row `fi_shapes_deadline_spend_names_the_shape` needs a deadline refusal on J4 and on J1, and neither card can produce one (RB6-I1). |

## Counts of NEW findings

| Critical | Important | Minor | Nit |
|---|---|---|---|
| 0 | 1 | 2 | 2 |

---

## Important

### RB6-I1 — J4 (and J1) have no epoch axis and no absolute lock, so the new rows' `create` `mr current` count and every deadline-refusal clause are unreachable

**Plan:**
- L754: "`create`'s report: 2 `mr current` lines (`policy.rs:212`), one with `--shape 0`, one with `--shape 1`".
- L757: "`address --shape 1` and `member --shape 1` at an epoch whose deadline refuses the hand-out: 1 `mr current` line each".
- L760: "the `mr current` line from `address --shape 1`, run, prints shape 1's epoch for slot 0".
- L762: `fi_shapes_deadline_spend_names_the_shape`: "On J4's card, `address --shape 1` refused for its deadline …; on J1's card the text is byte-unchanged".
- D9 (a) L297: `policy.rs:212`, "one per shape on K ≥ 2".
- J4's constructor, L1172: "J1's template plus `@2` in a second shape … `--hot-child B:24 --hot @2 --first-hot-child B --seat-map B,D,hot`". J1's, L1165: `wsh(or_d(pk(@0),and_v(v:pkh(@1),older(52560))))` with no `--delta-*` flag. The journeys source agrees (`fold-I-B6-journeys.md` L13–31, L82–86).

**Evidence:**
- `create/policy.rs:204`: `if ev.axis().has_axis() { … p.lines.push(… "choose your receiving epoch with `mr current {}` …") }`. `has_axis` is `delta_height.is_some() || delta_time.is_some()` (`eval.rs:240–242`).
- The existing row `jf3_nit_epochless_card_prints_no_epoch_lines` (`jf3_items.rs:2703–2725`) asserts that the J1 template (`OLDER`) **does not** print "choose your receiving epoch with". So J4's `create` report holds 0 such lines, not 2.
- The deadline guardrail looks only at absolute locks. `deadline_verdict` (`guard.rs:2201ff`) collects `l.kind.is_absolute()` locks, and `deadline_current_line` (`handout.rs:214`) returns `None` unless a `"deadline"` guardrail refused (L225–235). J1's template has only `older()`, and without an axis there are no epoch locks, so no tip makes `address`/`member` on J4 or J1 refuse for the deadline.
- Without a refusal there is no `deadline_current_line`, no `DEADLINE_SPEND` (`handout.rs:145`) and no `mr current` line to re-run.

**Problem:**
- Against a correct FI-4 implementation, four clauses of `fi_shapes_every_printed_mr_command_carries_its_shape` cannot be met as written: the `create` count, the two deadline counts and the `mr current` re-run. Neither half of `fi_shapes_deadline_spend_names_the_shape` can be driven.
- The FI-4 RED rows therefore cannot go GREEN without unreviewed edits at GREEN, so the phase is not executable as written.
- Also, the pre-existing clause in L749 ("every `mr …` command line in `create`'s report and in each kit sheet contains ` --shape 0` or ` --shape 1`") is vacuous on J4: 0 lines from `create` and 0 from the kits. It passes on any implementation.

**Fix:** Run these clauses and rows on a K = 2 card that has an epoch axis and an absolute deadline. For example, J4 plus `--delta-blocks 52560 --anchor-height <H>` (`axis_presence`, `create.rs:810ff`, requires the anchor for an `after()`-less template), named as its own constructor in §6, with a tip that puts a chosen epoch inside the lead. Do the same for the K = 1 counterpart (J1 with the same axis). For L749's `create` clause, assert the count of 2 from L754, or point to it.

---

## Minor

### RB6-M1 — "each still refused for the reason its name gives" (L573–574) has no check

**Plan:** L571–574 says the 26 raw vectors are "re-laid in the new field order, each still refused for the reason its name gives". GREEN (L590) regenerates with `mr vectors --out` and confirms that `--check` passes.

**Evidence:**
- `vector_json` derives each raw vector's recorded refusal from its own bits.
- `--check` then compares that regenerated JSON with itself.
- `m4_hdr_corpus_refusal_kinds` (`m4_header.rs:1693–1721`) checks only that each `Error` kind is covered by some vector.

**Problem:** A re-laid vector that is refused for a different reason (for example `m4_hdr_vec_successor_flag_refused` decoding as `HeaderTruncated`) passes every gate, as long as another vector keeps that kind covered. The plan's guarantee for these 26 vectors is never asserted.

**Fix:** In FI-1 GREEN, the commit lists each raw `m4_*` vector's `decode.refusal` before and after, and any change of kind is a FAIL. Alternatively, add a codec row that pins name → `Error` kind for the 26.

### RB6-M2 — `export.rs:2654` is the per-seating `stem:` line, not a per-shape spend line, and the runnable-command definition cannot see it

**Plan:** D9 (a) L295–296 lists "`export.rs:2654` and `:2774` (the spend lines, one per member, seating and shape)". The definition at L287–292 requires the line to begin with `mr member ` after indentation or `(n) `, or a backticked span to begin that way.

**Evidence:**
- `export.rs:2645` `fn stem` is called only at `export.rs:2513–2516`, inside `seatings()`. It is printed as `r.line(format!("  stem: {}", stem(…)))`, once per seating, and only when the seatings are labelled (L2503).
- `stem` takes no member or shape.
- The printed line begins `  stem: mr member MR1_CARD …`, unbackticked, so under L287–292 it is not a runnable command.

**Problem:**
- (a) tells the implementer to put `--shape <k>` on a line that has no shape.
- The row's export clause ("one spend line per `spend line of` header") never looks at this line.
- On a K ≥ 2 card with several seatings, a stem pasted for a shape-1 member gives shape 0's member: the RA4-I2 class, but untested.

**Fix:** Either print the stem per shape with ` --shape <k>` and widen the definition to the `stem: ` prefix, with a count in the row, or move `:2654` to "Not printers" with the stated reason (a seating template, with a `--shape SHAPE` placeholder).

---

## Nit

### RB6-N1 — The `corpus_m4.rs` line range and builder count

- **Plan:** L400, L571–572 and L1333 say "26 `raw(` vectors (L209–345, built by 27 `B::start`/`B::default` builders)".
- **Evidence:**
  - L209–342 hold the 26 **builders**: 25 `B::start` and the `truncated` `B::default` at L342.
  - The 27th grep hit is `B::start`'s own `B::default()` at L71.
  - The `raw(` calls themselves are at L405–609.
- **Fix:** "26 raw vectors (builders L209–345, one each; `raw(` entries L405–609)".

### RB6-N2 — Small inaccuracies in the RA5-M4 and RB5-I3 text

- **L760, "the recipe's `mr member … --for-spend` (EPOCH and SLOT filled)".** The recipe head (`member.rs:503`) carries the run's concrete `--epoch {e} --slot {s}`, so EPOCH and SLOT apply to export's line. The recipe spans also carry `--as descriptor … > import.json` (`handout.rs:1127`) and `--as policy` (L1203), so the test must drop the redirect before running the span.
- **The `DEADLINE_SPEND` push site.** The string is pushed at mr-codec `handout.rs:145`, inside a function that has no shape today. FI-4 Files (L737) cite only `:202`, but the shape has to be threaded through `:145`'s caller chain as well.
