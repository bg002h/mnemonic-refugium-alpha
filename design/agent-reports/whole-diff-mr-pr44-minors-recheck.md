# Recheck of the Minors/Nits fold `c198cce` (review r1: M-1..M-3, N-1..N-6)

Read-only review (no cargo run; a build was in progress). Judged against `design/SPEC_refugium_mr1.md` §4 "Four build readings…" (L4167-4310), §5a (L6915-6925), §7 `export` (L15100-15275), and the r1 report `whole-diff-mr-pr44-r1.md`.

## Verdict per finding

- M-1: correct. Comment-only at `crates/mr-cli/src/export.rs:1323-1327`, no behaviour change; PR44-Q10 recorded in the TRACE log.
- M-2: correct and complete (see the checks below). Counts table verified arithmetically.
- M-3: correct. The doc on `is_size_error` (`crates/mr-codec/src/eval.rs:1589-1596`) is accurate (see below).
- N-1: correct, with one Minor (untested arm).
- N-2: correct.
- N-3: left, with reasoning that holds (a prefix would change a spec printed text); acceptable.
- N-4: correct, with one Nit (untested branch).
- N-5: correct, with one Nit (untested).
- N-6: correct.

## Checks done

- **N-1** (`crates/mr-codec/src/describe.rs:231-234`). New mark text "its P2WSH script would be over 3,600 bytes, which is not standard". Spec §5a L6920 and §7 L15168/L15182 print "is over 3,600 bytes, which is not standard" only for the member refusal, `Error::RowScriptSize`'s Display (`error.rs:2850`) and `guard.rs:828`; these still read "is over" and are untouched. The mark has no spec text: grep of the spec finds no "would be over", "would mix a height" or "would have no spending" (the other two marks use the same modal "would" form), so the new text matches the sibling arms. The spec's mark rule (L4166, "mark each unit where … would be refused") is satisfied. No test pins the arm (grep: no test of `row_check_mark` or the new text), so a revert to the old `to_string()` head would pass.
- **N-4** (`export.rs:2173-2179`). The dropped clause "; the scan would take <time> per window" appears nowhere in the spec or the TRACE quotes (only the golden snapshot `m12_golden__export_kfact_refused.snap` and `m12_export_seating.rs:114`, both on runs with `members > 0`, so unchanged). No spec-quoted text changed. The branch (`members == 0` and over the bound) has no test.
- **N-2** (`export.rs:1450-1454`). Now the same `remedy_copy_on_stderr(stdout_is_terminal())` gate as the refusal path (L1465 area) and the normal path. On a terminal the lines print once (stdout); with stdout redirected, stderr gets the copy. Tests run with pipes, so existing assertions are unchanged. Correct.
- **N-5** (`export.rs:1296-1308`). Dedup by `(es[0], ss[0])` through a `seen` vec in a `filter` closure matches `skipped_targets` (L1048-1054). The side-effecting filter is fine (sequential iterator). `skipped_kind` is computed before and over all pairs, so unchanged. Untested.
- **M-2 tests** (`crates/mr-cli/tests/pr44_build.rs:464-583`).
  - Row names equal the fn names (`pr44_export_skipped_target_beside_account_target`, `pr44_export_per_seating_missing_head`); each appears once in the TRACE, as `O`/`M12`.
  - Account test: `--next 0:1/1` (the skipped row-check member) beside `--next 0:held:84:0` (an account entry target). It asserts exit 0, no "nothing to scan", the call is printed, every scanned `desc` starts with `wpkh(` (so the skipped wsh member is in no call), and a `  receive: wsh(` target line prints. This does pin the early-return guard (`descs` holding the account): moving the account derivation below it would print "nothing to scan" and fail. It asserts the rule.
  - Per-seating test: asserts 6 "missing" heads, each followed by a seat in {0,1,2} with the exact spec prefix, seatings 7-8 with the "its descriptors, for a recovery…" head followed by `  receive: wsh(` and `  change: wsh(`, and no "no seating fills it". It asserts the §7 rule (per-seating heads). It hard-codes "6 of 8 seatings miss a seat, seatings 7 and 8 fill it" (the seating order is an assumption); this was not run here, and the caller's build must confirm it passes.
- **TRACE counts table** (`design/TRACE_mr_v0_1.md`, ~L4222-4250). Recomputed with awk over the table: every phase row's columns sum to its Rows, including M12 = 184 (0+29+11+69+17+21+37); the Rows column sums to 1,952; the columns sum to 99, 469, 101, 474, 202, 205, 402 = 1,952. Prose at ~L4258-4262 and the log's "1,950 to 1,952" agree. The two new TRACE rows cite L15129 (holds "A skipped target's lines never") and L15175 (see Nit 1).
- **M-3 doc**. Root `Cargo.toml:64-67` patches `miniscript` to `rev = "ff4732e5f7…"` and `vendor/miniscript` is version 13.0.0 from that git rev, so "vendored rust-miniscript `vendor/miniscript` at rev `ff4732e`" is right. `vendor/miniscript/src/miniscript/context.rs` has `#[derive(Clone, PartialEq, Eq, Debug)] pub enum ScriptContextError` with `MaxWitnessScriptSizeExceeded { max, got }`. `ci/repro/vendor-freshness.sh` exists. The guard row `pr44_size_is_its_own_cause` exists. The claim "raised at parse time by `check_global_validity`" matches r1's verification. The doc is accurate.

## Findings

### Critical
None.

### Important
None.

### Minor

1. `crates/mr-codec/src/describe.rs:231-234`: the new `RowScriptSize` mark arm has no test. A revert (or a Display change in `error.rs:2850`) would silently bring back the "slot <s>, epoch <e>: " head in a mark, or the old "not well-typed" wording. Fix: add one unit/integration row that drives `mark_op`/`units` to a size refusal (or calls `row_check_mark` in a `#[cfg(test)]`), asserting the exact mark. (A direct test is cheap: the function is private, so a `describe.rs` unit test fits; the fold's own TRACE says the text is "not a spec text", which argues for a unit pin, not for none.)

### Nit

1. `design/TRACE_mr_v0_1.md` (new row `pr44_export_per_seating_missing_head`, ~L4869): the Quote cell is `""  receive:"`, with a doubled opening quote. The spec text at L15175-15176 is `"  receive:` / `<descriptor>"`. Reword the cell (for example `"  receive: <descriptor>"` with the line cite L15175) so the quote matches the spec.
2. `crates/mr-cli/src/export.rs:2173-2179` (N-4) and `:1296-1308` (N-5): neither folded branch has a test (targets-only run over the K! bound gives no "would take" clause; a doubled `--next` lists the cause once). Both are small and low risk; optional.
3. `crates/mr-cli/tests/pr44_build.rs:~535-570`: the per-seating test pins which seating numbers miss a seat (1-6 miss, 7-8 fill). If seating order changes this fails for a reason that is not the rule. It could instead assert "every seating with no head-with-lines has a missing head" by count (6 missing, 2 filled) and match heads by seating tag only. Optional.

## Verdict

0 C / 0 I / 1 M / 3 N
