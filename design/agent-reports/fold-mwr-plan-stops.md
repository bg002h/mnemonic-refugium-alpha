# Fold report: mr wait-range plan STOP-P1..P4 fix texts

Model: Claude Haiku 5.5 (claude-haiku-5-5). Brief: `coordinator/briefs/fold-mwr-plan-stops.md`.
Fix texts: `/scratch/cache/arch-mwr-plan/fixtexts.txt` (31 fixes; rulings in
`design/agent-reports/architect-mr-wait-range-plan-stops.md`, FYI for Brian).
Fold commit: e2382caf6 (on top of 3189a36c4), pushed to `plan/mr-wait-range`.

## Method

The 31 blocks were applied by a script that parses the fixtexts file and matches each `@@ old`
(or, for an empty old, the anchor line) exactly once in the base file. Every anchor matched once,
every old matched once, no two fixes overlapped. Text was copied from the file, not retyped. An empty
`@@ old` (fixes 4, 16, 31) inserted its new line after the anchor line and kept the anchor line.

## Fixes (file:line in the folded file; the line is the first line of the new text)

| Fix | File | Line | Kind | Ruling |
|---|---|---|---|---|
| 1 | design/SPEC_refugium_mr1.md | 38054 | replace | STOP-P4 (`debug_assert!` text) |
| 2 | design/SPEC_refugium_mr1.md | 38233 | replace | STOP-P3 (corpus guard) |
| 3 | design/SPEC_refugium_mr1.md | 38287 | replace | STOP-P1 (far-lock fourth case) |
| 4 | design/SPEC_refugium_mr1.md | 38153 | insert (anchor kept at 38152) | STOP-P1 (example line) |
| 5 | design/SPEC_refugium_mr1.md | 38325 | replace | STOP-P2 (Build impact 6 `<unit>`) |
| 6 | design/SPEC_refugium_mr1.md | 38331 | replace | STOP-P2 (manual parenthesis) |
| 7 | design/SPEC_ERRATA_mr_v0_1.md | 15812 | replace | E88 justification |
| 8 | design/FOLLOWUPS.md | 8988 | replace | `mwr-r1-m1` resolved |
| 9 | design/FOLLOWUPS.md | 8996 | replace | `mwr-r1-m2` resolved |
| 10 | design/FOLLOWUPS.md | 9068 | replace | `mwr-r2-m2` resolved |
| 11 | design/PLAN_mr_wait_range.md | 9 | replace | plan Status line |
| 12 | design/PLAN_mr_wait_range.md | 27 | replace | coverage note on the e88 row |
| 13 | design/PLAN_mr_wait_range.md | 63 | replace | S2 |
| 14 | design/PLAN_mr_wait_range.md | 74 | replace | S3 |
| 15 | design/PLAN_mr_wait_range.md | 123 | replace | TRACE rows paragraph |
| 16 | design/PLAN_mr_wait_range.md | 132 | insert (anchor kept at 131) | STOP-P4 (plan row `e88_blocks_wait_text_below_one_asserts`) |
| 17 | design/PLAN_mr_wait_range.md | 136 | replace | far-lock example in the table |
| 18 | design/PLAN_mr_wait_range.md | 172 | replace | section 4 "None." paragraph |
| 19 | design/PLAN_mr_wait_range.md | 264 | replace | DISP mwr-r1-m1 and mwr-r1-m2 |
| 20 | design/PLAN_mr_wait_range.md | 274 | replace | DISP mwr-r2-m2 |
| 21 | design/PLAN_mr_wait_range.md | 281 | replace | sitting count 228 and 5,035 |
| 22 | design/PLAN_mr_wait_range.md | 284 | replace | FILTER mr-codec e88 finished 5 |
| 23 | design/PLAN_mr_wait_range.md | 290 | replace | FILTER mr-codec all() finished 1328 |
| 24 | design/PLAN_mr_wait_range.md | 306 | replace | section 10 STOP-P1..P4, all ruled |
| 25 | design/PLAN_mr_wait_range.md | 101 | replace | corpus guard over `STAGE2.iter().chain(E88.iter())` |
| 26 | design/PLAN_mr_wait_range-coverage.tsv | 10 | replace | item 1 `debug_assert!` row |
| 27 | design/PLAN_mr_wait_range-coverage.tsv | 98 | replace | corpus base hash row (STAGE2 guard) |
| 28 | design/PLAN_mr_wait_range-coverage.tsv | 110 | replace | far-lock row, fourth case |
| 29 | design/PLAN_mr_wait_range-coverage.tsv | 119 | replace | ITEM 6 header (`<unit>`) |
| 30 | design/PLAN_mr_wait_range-coverage.tsv | 120 | replace | `45-mr.md@e43333df:L2226-2229` row |
| 31 | design/PLAN_mr_wait_range-coverage.tsv | 68 | insert (anchor kept at 67) | example line `65,535 blocks (409 to 501 days)` |

Fixes 7 and 17 are mid-line replacements; their line numbers are the line where the new text sits.

## Checks

- Gate `bash scripts/plan-mr-wait-range-gate.sh` (to a file, grepped): exit 0.
  `plan-mr-wait-range-gate: 156 map quotes, 11 rows, 16 sites, 89 tests, 0 miss(es)`
- Red 1 `bash scripts/spec-gate-mr-wait-range.sh /scratch/cache/arch-mwr-plan/plant`: exit 0.
  `PASS runs: only the three captured-base tests fail`, last line `gate: PASS` (expect met).
- Red 2 (cargo nextest `--locked -p mr-codec`, four-test filter, in the plant): exit 0.
  `Summary [   0.045s] 4 tests run: 4 passed, 1325 skipped` (expect `4 tests run: 4 passed` met).
- `scripts/fold-check.sh /scratch/cache/wt-mr-wait-range-plan 3189a36c4 /scratch/cache/arch-mwr-plan/fixtexts.txt`:
  `fold-check: PASS (31 fixes, 5 files changed, 3 commands)`, exit 0.

The red lines were run after the fold, not fail-first, as the brief says.

## STOPs

None. Every old text and anchor matched exactly once; all three empty-old blocks were pure insertions.

counts: fixes 31, files 5, STOPs 0, Critical 0, Important 0, Minor 0, Nit 0
