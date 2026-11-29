W-14 stage 2 spec fold r3: architect w14s2-r3's G1-G21 folded byte-exact; P3 gives n = 1; 0 STOPs

# W-14 stage 2 spec (mr PR #119), fold r3 record

Fold commit `2cafc4da` on `spec/w14-stage2` (base `f87ecc6d`), Opus xhigh, brief coordinator
`briefs/w14-stage2-spec-fold-r3.md`. It is scoped by rule (L): the two class-H Importants (S2 M-4
re-graded, and S1's routed `--seeds ""` item) plus MD-2. Inputs: the architect's ruling (coordinator
`agent-reports/architect-2026-10-29-w14s2-r3.md`, persisted ca8c068d; binding), its "Also" (incl. P3)
and its "Fold r3 list"; review r3 `design/agent-reports/w14-stage2-spec-r3-s{1,2,3}.md`. Line numbers
are at `2cafc4da`.

## Method
- A scratch script (`fold_r3.py`) took the list from "## Fold r3 list" to the end of the report, and
  each `~~~` block verbatim. It parsed 21 items: 18 replacements, two new TRACE rows (G19, G20) and one
  WORDING_REVIEW line (G21).
- It checked every anchor before writing. All 21 occurred exactly once at `f87ecc6d`, each at its L hint,
  and each was checked again at its turn. G19 and G20 went in after the row whose test-name cell is the
  named row; G21 after the line beginning `- **W14S2-W62**`.
- Order: G1-G21, then P3 (below), then the TRACE Line cells. The cells were re-filled by fold r2's
  filler (`fill_lines_r2.py`), which changes nothing at `f87ecc6d`. After the fold it filled 74, missed 0
  and changed 28: 26 existing rows' line shifts, G19 L16879 -> L16881 and G20 L28126 -> L28132.
- Step 4: G11 creates `w14-stage2-spec-r3-must-decides` (FOLLOWUPS L5924) and `…-r3-deferred-minors`
  (L5932, S2 M-1, S2 M-2 and S1 M-3 decided), so no other entry was written; its 13 quoted titles: 13
  of 13 found in their reports. MD-1 (the T14 leg's `--shape 2`) is the plan PR's, not applied.

## Per item (spec = `design/SPEC_refugium_mr1.md`; each new text occurs exactly once)
- spec: G1 §5c *Extra plates* L16879; G3 §7 *Template presets* L28131; G2 the closing checklist L28917.
  In §11.2: G18 the preamble L35232; G5 the r3 tag L35286; G13-G17 the list L35315-35339; G4 Build
  impact (15) L35491.
- errata: G6 E61's review-r3 paragraph, L15077. TRACE: G19 `w14s2_extra_plate_check_one_seed_runs`
  L7616; G20 `w14s2_preset_delta_line_shapes_block` L7660.
- runs lists: G7 `trace-runs-rows.txt` L887-888 (G19 "printed", G20 "not printed"); G8 allowlist L646.
  FOLLOWUPS: G9 L5810; G10 L5817; G11 the two entries. WORDING_REVIEW: G12 L2220 (63); G21 L2286.

## P3 (probe r3)
- Two clones of `dd7cf5c7` under `/scratch/cache/w14s2-fold-r3/`, the probe and an unpatched control
  (fold r1's precedent of one clone per run). Each had its own target dir there.
- The probe got the architect's two patches, literally, with no type or signature change:
  - (i) `kits.rs` leaves out ` --seeds "…"` when `others` is empty; `guard.rs` leaves out
    ` --seeds "EVERY_SEED_BUT_{l}"` when `extra_plate_seeds.len() == 1`;
  - (ii) `create.rs` adds `&& !spec0.is_some_and(|x| x.delta_blocks.is_some())` to the Δ-line condition.
- `cargo nextest run --locked --workspace --no-fail-fast`, once on each, to a file. Control: 4,336 run,
  4,336 passed, 34 skipped, 0 failed. Probe: 4,336 run, 4,335 passed, 1 failed.
- Beyond the control: `jf4_items::jf4_r1_m3_extra_plate_placeholder_is_quoted_one_value_each`, the
  `Unengraved` test (`extra_plate_seeds: vec!['A']`), as the architect expected. It now prints `run
  `mr verify MR1_CARD --network testnet --keys "EXTRA_PLATE_1" "EXTRA_PLATE_2"` before storing them …`.
- It joins the list as a new `jf4_items` line (L35314, tag r3), between `jf3_items` and `jf5_items`.
  G18's `<n>` is 1. Clones, patches, logs and targets: removed (`rm -r --`), none committed.

## Gate output (fold commit's tree; the same as in its message)
- `trace-quote-check.py`: exit 0. 4,328 rows with a Quote column, 3,705 quoting spec text (base
  4,326/3,703); 200 pieces, 0 new, 200 allowlisted; 0 stale. `test_trace_quote_check.py`: exit 0 (22).
- `trace-runs-check.py`: exit 0. 812 printed-command rows (base 811), 17 tests not found (base 16); 630
  misses, 0 new, 0 stale (base 629); 42 rows "not printed" (base 41); 846 flagged, 0 not listed.
  `test_trace_runs_check.py`: exit 0 (65). Each delta is G7/G8's.
- The list by script (`tclist.py`): 182 entries, 182 distinct, in 53 files, no duplicates, files and
  names in order (181/52 after G13-G17; 175/49 at base). Tags: b 95, c2 24, d 23, k 42, p 7, r3 1, t2 28.
- `api-stub-check.sh`: exit 0. Stub, API spec and `crates/` are unchanged from `f87ecc6d`.
- `cargo nextest run --locked` (`/scratch/cache/w14-stage2-spec-target`, once, captured): 4,336 run,
  4,336 passed, 34 skipped, 0 failures. *Red by design* stays "none".
- Transcription check (`check_fold_r3.py`, one command, on the working tree and on `2cafc4da`): PASS,
  21 rows. `git diff f87ecc6d --stat`: 7 files, none outside the items, every named file touched. TRACE's
  other 26 changed lines differ only in the Line cell.

## Readings (routine; no product effect)
- G18's "181 distinct, in 52 files" now reads "182 distinct, in 53 files". The "Also" says to write the
  list's counts by script into G18, and MD-2 says "plus probe r3's entries". G11's MD-2 text keeps its
  "181 … with these six, plus probe r3's entries", which is still true.
- The new entry's tag is "(r3)", the tag G5 defines. P3 ran without Core or `--run-ignored`, as written
  (34 skipped in each run). The commit title is the brief's.

## STOPs
None. Every anchor occurred exactly once at its hint, and nothing beyond the list was chosen.

## Not covered
- No reviewer has re-read the folded texts. The architect's measured values (N3, N4, G19/G20's outputs)
  were transcribed, not re-run.
- The two patch conditions might pick out different cards. The probe's conditions are the creator's
  other seeds and `extra_plate_seeds`; G1's spec text says "a card whose only seed is L". If those differ
  (say a two-seed card whose creator lists one seed), the build's failing set could differ from P3's. The
  scoped review's run-what-you-print on G19 is where to check this.
