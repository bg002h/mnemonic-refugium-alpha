W-14 stage 2 spec fold r2: architect w14s2-r2's Fold list (36 items) folded byte-exact; 0 STOPs

# W-14 stage 2 spec (mr PR #119), fold r2 record

Fold commit `67638bbb` on `spec/w14-stage2` (base `b5c7295c`), Opus xhigh, brief coordinator
`briefs/w14-stage2-spec-fold-r2.md`. Inputs: the architect's ruling (coordinator
`agent-reports/architect-2026-10-29-w14s2-r2.md`, persisted 85fec59c; binding), its "Also" and its
"Fold list (in order)"; review r2 `design/agent-reports/w14-stage2-spec-r2-s{1,2,3}.md` (persisted
`b5c7295c`). Line numbers below are at `67638bbb`.

## Method
- A scratch script (`fold_r2.py`) parsed the Fold list from the persisted report, from "## Fold list" to
  "## Rule (L)", and took each `~~~` block verbatim. It parsed 36 items: 32 replacements, two new TRACE
  rows (T13, T14), two WORDING_REVIEW lines (W2) and the stub patch (S1).
- It checked every anchor before writing anything. Each of the 35 anchors occurred exactly once
  (byte-exact) at `b5c7295c`, each at its L hint, and S1 passed `git apply --check`. It then applied the
  items in the list's order, re-checking at each item that its anchor occurred once, and applied S1
  with `git apply`.
- T13 and T14 went in after the row whose test-name cell is the named row. W2 went in after the line
  beginning `- **W14S2-W60**`.
- The TRACE stage-2 Line cells were re-filled by fold r1's filler (scratch `fill_lines_r2.py`, the same
  logic with a change count). At `b5c7295c` it changed nothing (70 filled, 0 changed). After the fold it
  filled 72, missed 0 and changed 66. Each change is a spec line shift of +1 (F2), +16 (F2+F3) or +19
  (F1-F3). T13's cell went from L28630 to L28646 and T14's from L16264 to L16269, each the line that
  holds its quote.
- Step 3 of the brief: U5 creates `w14-stage2-spec-r2-deferred-minors` (FOLLOWUPS L5898), so no other
  entry was written. Its 16 quoted titles (S1 M-1 to M-6 and N-1; S2 M-1 to M-3, N-1 and N-2; S3 M-1, M-2,
  N-2 and N-3) were each checked against their report: 16 of 16 found (pieces split at "…").

## Per item (spec = `design/SPEC_refugium_mr1.md`; each new text occurs exactly once)
- spec: F1 §7 `create`, the cheap hot wallet note, L28645. F2 §5c gift bullet, L16063. F3 §5c *The
  refuges in the kit notes*, the three <who> forms, L16264. F4 §11.2 Build impact 1, L35379. F5 §11.2
  Build impact 6, L35415.
- errata: F6, E61's review-r2 paragraph, L15066.
- TRACE: T1 L7610; T2 L7612; T3 and T4 L7613; T5 L7646; T6 L7652; T7 L7678; T8-T11 L7681; T12 (XQ, XG)
  L7565. New rows: T13 `w14s2_gift_hot_child_note` L7615; T14 `w14s2_refuges_block_who_forms` L7651.
- FOLLOWUPS: U1 L5796; U2 L5801; U3 and U4 L5823; U5 L5894.
- WORDING_REVIEW: W1 L2220 (62 wordings); W2, W61 and W62 at L2284-2285.
- API spec §3.7: A1 L401, A2 L415, A3 L424, A4 L439, A5 L442, A6 L446, A7 L451, A8 L468.
- stub `scripts/api-stub/lib_stub.rs`, S1's 11 hunks: L932, 1196, 1245, 1260, 1330, 1349, 1414, 1452,
  1467, 1474 and 1595.

## Gate output (fold commit's tree; the same as in its message)
- `trace-quote-check.py`: exit 0. "4326 rows with a Quote column: 3703 quote spec text, 623 cite none;
  198 rows with a quote the spec does not hold (200 pieces: 0 new, 200 allowlisted); 0 stale allowlist
  entries; 0 unparsed". At the base it was 4324/3701, so the two new rows are the only change.
  `test_trace_quote_check.py`: exit 0 (22 tests).
- `trace-runs-check.py`: exit 0. 629 misses, 0 new, 0 stale; 41 rows "not printed"; "844 rows flagged
  (142 by their quote, 247 by a run note, 442 by a hint, 514 by their test), 0 not listed". That line is
  the same as at the base. `test_trace_runs_check.py`: exit 0 (65 tests).
  `trace-runs-rows.txt`, `trace-runs-allowlist.txt` and `trace-quote-allowlist.txt` are unchanged.
- `api-stub-check.sh`: exit 0 ("cargo check, clippy -D warnings and doc -D warnings (1.85.0) passed").
- `design/w14-tools/counts.py` and `rootletters.py`: exit 0.
- `cargo nextest run --locked` (`CARGO_TARGET_DIR=/scratch/cache/w14-stage2-spec-target`, run once,
  captured): 4,336 run, 4,336 passed, 34 skipped, 0 failures. No spec-reading test is red, so §11.2
  *Red by design* stays "none".
- Transcription check (scratch `check_fold_r2.py`, one command, run on the working tree before the
  commit and again on `67638bbb`): exit 0, 46 rows. Each of the 32 replacements, W2 and the 11 S1 hunks
  occurs exactly once. T13 and T14 each occur once with their Line cell matched as `L<digits>`.
  `git diff b5c7295c..HEAD` touches 7 files: none outside the items, and every named file is touched.

## Readings (routine; no product effect)
- Line cells were re-filled in TRACE's stage-2 section only, as fold r1 did. Rows elsewhere keep their
  line numbers, which no check reads (CLAUDE.md: "TRACE's line numbers are not checked").
- The commit title is the brief's, word for word. The fold also touches the errata, WORDING_REVIEW and
  the API spec, each through an item the list names.
- Rule (L)'s memory file and the r3 brief belong to the coordinator (the architect's "Also" and (L)), so
  neither was written here.

## STOPs
None. Every anchor occurred exactly once at its hint, and nothing beyond the list was chosen.

## Not covered
- No reviewer has re-read the folded texts. The checks prove placement and verbatim transcription, not
  meaning. The architect's measured values (XQ, XG, the M1-M4 outputs) were transcribed, not re-run.
- Per the architect, r3 can take as gate-proven: trace-quote, trace-runs and the api-stub check. Its
  budget goes to design and to whether each new row can fail.
