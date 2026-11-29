Verdict: NOT GREEN. 0 Critical, 1 Important, 3 Minor, 4 Nit. The one Important finding needs only a tracker fold. Once it is folded, the verdict is GREEN.

# Whole-diff review: mr M5 (rows and slot-table presets)

- **Scope:** `git diff a109a82..m5-rows` in `/home/claude/wt/mr-m5`. That is three commits: `7f332d4` (RED), `b1896f1` (GREEN) and `fd012a1` (docs). 54 files, +5649/-102.
- **Inputs:**
  - the plan: §0, §3 M5, plus M6, M9 and M13a for what is deferred, §4, §5 and §6;
  - TRACE: the 26 `m5_` rows;
  - FOLLOWUPS;
  - errata E13-E19;
  - the spec at `a3897e5`: §3's header and "Canonical bytes" (L1341-L1600), §4's D list (L1978-L2040), §5 (L2278-L2390), §5a (L2392-L2727), §5b (L2728-L2780) and §9 Q11.
- **Method:**
  - I read `rows.rs`, `corpus_m5.rs`, and the `eval.rs`, `header.rs`, `layout.rs` and `error.rs` diffs in full. I skimmed `m5_rows.rs` and `m5_props.rs`.
  - I read md-codec's `varint.rs` at the vendored rev, and proptest 1.11.0's `failure_persistence/file.rs` in `vendor/`.
  - I checked the vector bits with my own parser. It is written in Python from the spec text and shares no code with the crate.
  - I ran two scratch-copy mutation probes and one persistence probe.

## Gates (each run once in the worktree; output saved to a file and grepped)

| Gate | Result |
|---|---|
| `cargo test --locked --workspace --all-targets --all-features` | EXIT 0. **219 passed**, 0 failed, 2 ignored (both from earlier phases) |
| `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` | EXIT 0 |
| `cargo fmt --check` | EXIT 0 |
| `RUSTDOCFLAGS='-D warnings' cargo doc --locked --no-deps` | EXIT 0 |
| `ci/repro/vendor-freshness.sh` | OK (md-codec 433 files and miniscript 98 files grounded) |
| M5 TRACE rows by exact name | There are 26 distinct `\| M5 \| m5_…` names (including the escaped-pipe row `m5_row_arg_range_refused`). Each is defined exactly once in `m5_rows.rs` or `m5_props.rs`, and each shows `test <name> ... ok` in the log. There are 32 `m5_` tests in total: the 26, plus `corpus_refusal_kinds`, `corpus_committed`, `header_preset_ids` and the 3 props |
| Corpus | The diff adds 39 `m5_row_vec_*.json` files: 34 header vectors and 5 writer vectors. The `manifest.json` diff has additions only. The diff touches no M1-M4 vector file and no M1-M4 test file. The drift gates cover M5 in three places: `m5_row_corpus_committed`, M3's `m3_frozen_list_corpus_gate` (which compares the whole manifest, M5 entries included), and `corpus_drift_gate` in m1_cli (whole tree) |
| Windows / CRLF | `m5_row_corpus_committed` strips `\r\n`, and it is the only M5 test that reads a file. `.gitattributes` pins the vectors to `eol=lf` |
| Cleanup | I deleted `target/`, my scratch copy and my logs. `git status` shows the worktree clean |

## Verification items

**1. Hand-checked vectors, bit for bit.** My parser follows the spec:
- version (3 bits) and the 12 flags;
- LP4-ext varints, written from md-codec's definition, with a length-minimality check;
- U (5 bits) and S − 1 (5 bits);
- then either the 2-bit preset id, or S − 1 rows. Each row is a U-bit mask, then, for each changed unit, a 4-bit opcode followed by its argument. Waits are plain varints; the signed arguments are unzigzagged.

It agrees with the crate on all 16 vectors I fed it:
- `owner_heir_rows`, `every_opcode`, `sizes`, `preset_none` and `preset_classic_3of5` decode to identical fields and rows. There are no trailing bits before the symbol padding.
- `rows_equal_classic_refused` decodes (the refusal is `resolve`'s, as intended).
- `arg_{scale_zero,scale_16,wait_zero,wait_65536,shift_zero,deadline_65536}` decode to exactly the out-of-range operation that the crate refuses.
- `arg_nonminimal`, `opcode_10`, `opcode_15`, `truncated` and `rows_form_s1` are refused by my parser for the same reason.

I also worked the sizes rows by hand. For example, `scale:+2 keep keep scale:-2` is `1001` `0001` `0011 100` `0001` `0010 11`, which is 25 bits, and `set-wait:144` is `0010` `1000 10010000`.

**2. Zigzag, ranges, varints, no panics.**
- `zigzag` and `unzigzag` are correct for every i64. Rust's `<<` on i64 does not overflow-panic on value bits, and the writer zigzags only after `check_op_argument` has passed.
- The per-opcode ranges match §4 D exactly:
  - scale: 1 ≤ |k| ≤ 15;
  - the waits: 1 … 65,535;
  - shift: 1 ≤ |j| ≤ 65,535;
  - to-deadline and add-deadline: |j| ≤ 65,535, with 0 allowed.
- `read_varint_minimal` compares the consumed length with `varint_len(v)`. This is a bijection: it forces L = bit-length in the short form, and in the extension form it forces L_high ≥ 1 with the top bit set.
- The decode paths of `rows.rs` contain no `unwrap`, `expect`, slice indexing or unchecked arithmetic. `code as u8` takes a 4-bit read, and `usize::from(slots) - 1` is guarded by the S = 1 refusal.
- `Header::encode` guards S ∈ 1..=32 before its `h.slots - 1`.
- The `expect`s and `bytes[i/8]` in `corpus_m5.rs` run only during generation.

**3. Canonical uniqueness.**
- The row layout is a prefix code. The mask decides which opcodes follow, and each opcode decides whether an argument follows. A set mask bit never means keep. Varints are minimal and arguments are range-checked on read.
- `m5_row_prop_decode_never_panics` also asserts that every accepted header re-encodes to exactly its bits.
- At the table level:
  - the rows form with S = 1 is refused (header);
  - a preset whose S disagrees with its own S is refused (`resolve`);
  - rows equal to `classic`'s expansion are refused (`resolve`);
  - `none` has no other rows-form spelling.

  So two distinct accepted bitstrings never resolve to the same table.

**4. The `check_op` split preserves M3 behaviour.**
- The old match order was: Keep, constant, script-less, `off`-on-root, ranges, targets, deadline function. The new order is: `check_op_structure` (Keep, constant, script-less, ranges, `off`-on-root, targets), then the deadline function. The only step that moved is the range check, which now runs before `off`-on-root. `off` takes no argument, so no input changes outcome.
- The reason strings are verbatim.
- No M3 test or vector changed, and all pass.
- The `abs()` fix is correct: `unsigned_abs() <= 65_535` and `unsigned_abs() > 15` are equivalent to the old tests on every value except `i64::MIN`, where the old code panicked in debug. No `.abs()` remains in `src/`.

**5. Structural rules against the spec.**
- A missing target: scale, set-wait and to-deadline need an `older()`; shift and to-wait need an `after()`; open needs a lock; add-wait is refused with an `older()`; add-deadline is refused with an `after()` of either kind.
- `off` on `RootLocks` or `RootWholeScript` is refused.
- Add-wait and add-deadline are refused on `RootLocks` and on `u.sorted` units.
- Constant and script-less units take keep only.
- To-wait is refused on a unit that has both `after()` kinds.

All of this matches §5a and §4 D. The corpus shows the `sortedmulti_a` leaf refusing `add-deadline-height:+1 keep` and add-wait while accepting `off`, exactly as the §5a vector list asks.

**6. `none` and `classic`.** `none` has S = 1 and no rows. `classic`:
- rows 1-14 are `scale(-s)` on every unit with an `older()`, keep elsewhere;
- row 15 is `open` on every lock-holding unit;
- row 16 + k is `open` on the k-th lock-holding unit;
- S = 16 + L, and duplicate and all-keep rows are kept.

The `preset_classic_3of5` vector's resolved rows match §5b line for line: 14 scale rows on unit 1, then `keep open open`, `keep open keep`, `keep keep open`, with S = 18. L ≤ U ≤ 16, so S ≤ 32 always holds.

**7. Corpus.**
- Every M5 error kind that the wire or the writer can produce has a vector: `UnusedOpcode`, `RowArgument`, `RowsFormSingleSlot`, `RowsEqualPreset`, `PresetSlotMismatch`, `OpRefused`, `AllKeepRow`, `ClassicNoLock`, `NoSpendingPath`, `NonMinimalVarint` and `HeaderTruncated`. `m5_row_corpus_refusal_kinds` asserts this.
- `RowCount` and `RowWidth` cannot be produced from the wire; `RowWidth` needs M6's U mismatch.
- The spec pins no wording for these refusals. `ClassicNoLock` points to `none` and to add-wait/add-deadline rows, as §5b asks.

**8. Mutation probes (scratch copy, reverted).**
- **(a)** I deleted the `RowsEqualPreset` check in `resolve` and the `check_op_argument` call in `read_row`. `m5_row_equal_preset_refused` failed (at `m5_rows.rs:231`). `m5_row_arg_range_refused` failed. The property test `m5_row_prop_decode_never_panics` failed. So did the corpus tests.
- **(b)** I deleted `Op::Off if is_root` in `check_op_structure`. `m5_row_off_root_refused`, both corpus tests and M3's `m3_eval_op_off` failed.
- **Property floors:** the unmutated run gave:
  - decode fuzz: 850 of 3,000 accepted, against a 10% floor (300);
  - tables resolved: 315, against a floor of 100;
  - tables written: 64, against a floor of 20;
  - 18 refusal kinds seen.

  That is about 3× headroom. The seeds are fixed.

**9. Proptest persistence: the FOLLOWUPS claim is false (see m1).** The M4 fold's claim is the true one.

## Findings

### Important

**I1. `mr-no-path-row-recovery` points at the wrong milestone. As written, M6 will turn a P rule into a whole-card decode refusal.**
`design/FOLLOWUPS.md:138-155`; `eval.rs:650` (`Evaluator::from_walk` → `NoSpendingPath`).

The spec's position:
- A row with no spending path is P (§5a L2487, and the row-check list at L2590ff).
- It is explicitly **not** a decode rule (L2601-L2603): "a recovery verb that meets a member failing them … derives every other member, and names the one it skipped".

E18's reading (writer refuses, `resolve` accepts) is right, and so is its diagnosis that `from_walk` refuses the whole table. This is an M3 evaluator bug: it treats a per-slot P failure as a table-level refusal.

The deferral names M9 and M11. But the new `mr-m6-rows-resolve` entry, in this same diff, tells M6's decode checklist to "build `Evaluator::from_walk` from the resolved rows". Plan M6 also needs the evaluator for epoch-0 validity.

**Failure scenario.** M6 lands as instructed. A card carries one row whose removals empty every path. That can only happen with a card from another release or from the Go port; `create` never writes one. Given that card, `decode`, and every recovery verb built on the checklist, refuses the whole card, so the heir derives **no** member, including slot 0 and the funded slots. The spec requires the other members to be derived. The probability is low in v0.1, but when it happens the heir cannot recover funds.

**Fix (either one closes I1).**
- **(a) Fix it now.** It is small and local:
  - `from_walk` records a per-slot `Result<Shape, Error>` instead of `?`-ing;
  - `member(e, s)` returns `NoSpendingPath { slot }` for that slot only;
  - `writer_table` asserts that every slot built.
- **(b) Retarget the tracker.** Change `mr-no-path-row-recovery`'s "Where/What" to say M6 must fix it before its checklist calls `from_walk`. Add an M6 RED test: a card with one no-path row decodes, and slot 0 derives. Add the same caveat to `mr-m6-rows-resolve`.

I recommend (a), because M5 already split `check_op`, and this belongs to the same boundary between P and D.

### Minor

**m1. `mr-proptest-persistence-integration-tests` is factually wrong; M3's and M4's property tests do persist failures.**
`design/FOLLOWUPS.md:165-172`; `crates/mr-codec/tests/m5_props.rs:128-130` ("so it would persist nothing").

In proptest 1.11.0, when `SourceParallel` finds no `lib.rs` or `main.rs`, it prints the warning the implementer saw and then **falls back to `WithSource("proptest-regressions")`** (`vendor/proptest/src/test_runner/failure_persistence/file.rs`, the `if !found` arm). That writes `tests/<name>.proptest-regressions` beside the test.

I verified this empirically:
- I forced a failure in `m4_props.rs`. `tests/m4_props.proptest-regressions` was created, with the shrunk case `(3, [0, 1, 0, 1, 0, 0, 0, 0])`.
- The committed `tests/m3_props.proptest-regressions`, with two entries from M3 RED, is itself proof that M3 persisted.

So the M4 fold's claim is true. M5's `Direct` path is the same file the fallback writes, so it is harmless but not needed.

**Fix:** close the entry as not-a-bug, citing the fallback, and correct the `m5_props.rs` doc comment. Keeping `Direct` to silence the warning is fine.

**m2. E17 is right, but the spec sentence it reads needs a fold. "Suggested fold: none needed" undersells that.**
§5a L2415-L2416 reads: "takes **only keep** (D, §4), and such a template (U = 1) admits only S = 1 (an all-keep row is refused, below)".

The D marker attaches to "only keep". "Below" points to the P rule at L2603, and §4's D list has no all-keep rule. So decode accepts S > 1 all-keep rows on a script-less template, and `rows::resolve` does too. I agree with E17 (and with E18: the spec does **not** make decode refuse all-keep or no-path rows).

Still, "admits only S = 1" reads like a decode rule, and the Go port could reasonably implement it as D.

**Fix:** change E17's suggested fold to "such a template admits only S = 1 at `create` (P): its one row would be all keep, which `create` refuses (below)".

**m3. The FOLLOWUPS work for M6 does not pin the refusal order across header, `resolve` and evaluator.** It says so ("needs a pinned vector"), but no TRACE row or plan line carries it.

Two cases show why it matters:
- A header with preset `none`, S = 5 and the own-wallet flag set parses 4 mark bits and can fail on own-wallet rules before `resolve` reports `PresetSlotMismatch`.
- A card with both a U mismatch and a bad row gives `RowWidth` or `OpRefused` if M6 calls `resolve` before its U check.

**Fix:** add an M6 TRACE or plan line: U check, then `resolve`, then the evaluator, with one vector per boundary. Alternatively, see n2.

### Nit

- **n1.** `corpus_m5.rs:506`: the vector `m5_row_vec_addwait_partial_root_refused` exercises **add-deadline-height**, not add-wait. The TRACE row covers both, so this is harmless. Rename it to `…_add_lock_partial_root_refused`, or add an add-wait twin. (Add-wait on `ROOT_LOCKS`'s root would hit the partial-root rule first, since `adds()` runs before the `older()` test.)
- **n2.** `header.rs:782`: `none`'s own S (= 1) can be decided from the header alone. Refusing preset `none` with S ≠ 1 there would give an earlier and cleaner refusal, and would remove part of the ordering question in m3. E16 chose "one place" on purpose, which is defensible.
- **n3.** The missing-target sub-rules have one vector each for open-without-lock, scale-without-`older()` and add-deadline-on-`after()`. There are none for set-wait or to-deadline without an `older()`, shift or to-wait without an `after()`, or add-wait on an `older()`. They share the `OpRefused` kind, so the gate is met, but the Go port would check each reason string. Five cheap vectors would pin them.
- **n4.** Rows print zero arguments unsigned (`to-deadline:0`, `scale:0`), while nonzero signed arguments carry a sign (`+1`). This is cosmetic, but it is part of the vector text the Go port must reproduce, so it should be documented as intended.

## The errata

| Entry | Judgement |
|---|---|
| E13 (`none` 0, `classic` 1) | Sound. The spec lists them in that order; the ids are constants, Q11-tagged, and const-asserted distinct and within 2 bits |
| E14 (mask order, per-unit opcode then argument) | Sound, and the most literal reading of "a U-bit mask …, then, for each changed unit, a 4-bit opcode and its argument". MSB-first, unit 0 first, matches every other field. It is a Q11 parser change if reversed (D6), and FOLLOWUPS says so |
| E15 (ranges and minimality checked as the row is read) | Sound. §3's canonical-bytes rule reaches every varint, and ranges need no template |
| E16 (S = 1 refused in the header; preset-S check in `resolve`) | Sound. `classic`'s S needs L, which needs the template. See n2 for `none` |
| E17 (all-keep, `classic` with L = 0: writer only) | Correct reading (see m2): the spec does not make decode refuse them. The suggested fold should clarify the L2415 sentence |
| E18 (no-path row: writer only) | Correct. The spec says outright that these are not decode rules. The follow-up is mis-targeted (I1) |
| E19 (13-32 bits holds for arguments below 64) | Correct arithmetic. I re-derived all five sizes rows, and the 36-bit and 60-bit figures for 144 and 65,535 |

## The FOLLOWUPS blockers

- **`mr-m6-rows-resolve`:** correct and needed. Add the I1 caveat and the m3 ordering line.
- **`mr-no-path-row-recovery`:** an M3 bug. Fix it now or by M6, not M9 or M11 (I1).
- **`mr-writer-table-partial-policy`:** accurate. `writer_table` really applies only all-keep, `ClassicNoLock` and evaluator refusals, and the entry correctly points M13a's classic row through it.
- **`mr-proptest-persistence-integration-tests`:** wrong (m1). Close it.
