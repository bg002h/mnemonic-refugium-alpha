**⚠ 1 Critical and 5 graded Important stand (s14 C-1; s14 I-1, I-2, s11 I-1, I-2), plus 1 Important found while authoring (the RHBR fixture is itself C-1's case); 2 wording STOPs (P-1, P-2).**

# author-xr-create-shapes-fix: FIX document for mr-6 (xhigh review pass 2)

Brief: coordinator `briefs/xr-fix-mr-6-author.md` (common brief `briefs/xr-fix-mr-common.md`).
Decision source: coordinator `agent-reports/xr-grade-mr-2.md` §0, §1 mr-6 (L67-79), §3, §4, §5 Q1, §7.
Base: `git fetch` then `git rev-parse origin/master` printed e5f1e816c69ce3460037918294f4d2d55fb901ab
(the brief's e5f1e8161a1c). Toolkit origin/master 3982c148842dc6be3a48be9f6be1e7d6bc432865.
Worktree /scratch/cache/wt-mr-fix-create-shapes, branch `fix/xr-create-shapes`; scratch gate tree
/scratch/cache/wt-xr-create-shapes-gate (own target/); logs /scratch/cache/xr-create-shapes-logs.

## Notes (appended as I go)
- Sibling branches: `fix/xr-current-chain` (#170, built) changes `app/create.rs`,
  `create/policy.rs`, TRACE (a section before "## Counts per phase") and the end of
  `scripts/trace-runs-rows.txt`; `fix/xr-codec-refusals` is a FIX document only (its blocks touch
  `app/create.rs`, `kits.rs`, TRACE, trace-runs-rows). This FIX anchors its TRACE section on the
  "## Counts per phase" heading alone and appends to trace-runs-rows.txt, so both apply after
  those merge; the gate checks its code blocks apply on base + both heads.
- The grade's "§5d step 3's list (L22623-22627)" for C-1's spec sentence: at e5f1e816 step 3 is the
  linking checks over the cards (AT12, AT7, AT6), run by `chainrun::prelude` before the letters
  (steps 8-9). The refusal as taken runs in `run_numbered`, after the prelude: at step 10. The
  FIX writes the §5d sentence into step 10 so the spec's order is the code's (a correction of a
  line reference, not a product choice).
- Draft RED (scratch tree at e5f1e816, rows applied, no code): `9 tests run: 0 passed, 9 failed`
  (`/scratch/cache/xr-create-shapes-logs/red-draft1.log`). Each for its reason: C-1 and Q1 exit 0
  where 1 is asserted; I-1 `left: "template wsh(or_d(pk(@1 (typed @0)),…"`; I-2 missing the
  `slots classic` warning; s11 I-1 (root and AT30) the refusal offers `--no-fingerprints` and the
  rerun meets T2 / AT30; T20, non-root and parentage lines filled as printed: exit 1 "seed 1: …
  48 words".
- So both same-class SEEDS_YOU_HOLD lines (`guard.rs:3215-3224` non-root first line, `hotrun.rs:1348`
  parentage gloss) turn RED when run as printed (filled with the seeds' words, one space between,
  as no separator is named): they join as item 7.
- s11 I-1's AT30 row (owed by grade §4): A on N with seat @3's key a privacy-preserving mk1 plate
  (the plate `create` prints for seat @3, `--origin-fingerprint` dropped): at base exit 1 "seat 3:
  no master fingerprint known: … or pass `--no-fingerprints`", and the rerun with the flag
  meets AT30 ("the card this one follows carries fingerprints: …"). RED shown.
- Draft GREEN (code applied): `9 tests run: 9 passed` (`green-draft1.log`).
- Heads: code and tests patches `git apply --check` clean on e5f1e816 + merge of
  `origin/fix/xr-current-chain` (80549b8d; its merge into master conflicts only in
  `scripts/trace-runs-rows.txt`) + every block of `fix/xr-codec-refusals`' FIX (09934698) but
  its C-trace and Z-followups blocks (which do not apply after #170's TRACE/FOLLOWUPS appends; theirs
  to re-anchor, not this FIX's).
- Item 2 (Q1, first card) is cuttable: items 1, 3-7 code blocks apply without item 2's.
- **Finding (whole suite under the fix): the suite's own fixture RHBR hits C-1.** `fj2_common::rhbr_args`
  (row `fj2_t21_hot_seat_only_kept`, TRACE L6635) is a room successor whose one `--shapes` block
  is `wsh(or_d(pk(@1),and_v(v:pk(@0),older(52560))))`, typed out of first-occurrence order; at the
  base it exits 0 with shape 0 bound as `or_d(pk(seat 0),and_v(v:pk(seat 1),…))`, the typed seats
  swapped (the C-1 defect, unnoticed because the row checks only the dropped seat and two absent
  lines). Under item 1 it exits 1 with the C-1 refusal. Section 6 re-expects the fixture as
  `wsh(or_d(pk(@0),and_v(v:pk(@1),older(52560))))`, the block in order that mints the card the
  base minted (the same template in the stored numbering), and edits the TRACE row's RHBR.shapes text to match. A test-fixture
  choice that keeps the row's card; no product point.
- The RHBR fixture's re-expect keeps its `--keys @1=C1r1` and every other argument; under the fix
  `fj2_t21::fj2_t21_hot_seat_only_kept` passes (suite run below).
- **Tests that change (section 6).** First whole suite under the fix (`suite1.log`): 22 failed,
  of which `version_stamp::audit_a_version_line_matches_this_checkout` was the scratch tree's
  build stamp (`target/` copied, `build.rs` not rerun; passes after `cargo clean -p mr-cli`, which
  the gate's suite stage now runs first; papercut row added). With RX1-RX4 applied, a second
  suite failed on `fj3_kits::fj3_kit_outputs_gain_only_j3_lines` alone: `fj3_base/kits.json`
  holds the SHA-256 of each of RX2's twelve snapshot files. A probe run (the guard's assert
  swapped for a print, then restored) printed each file's new hash (`fj3-probe.log`); RX5
  re-expects those twelve hashes (each old hash once in the file, each new one absent before).
  Section 6 lists 27 tests; each failed in a logged run without its re-expect.
- **Gate, final (`gate-full.log`):** text PASS (54 text deltas, 2 tests blocks, 7 code blocks,
  9 RED rows); red PASS (R1-R9 each "1 test run: 0 passed, 1 failed", every expected line held);
  green PASS (R1-R9 each "1 passed"; trace-quote-check "0 new"; trace-runs-check "0 new"); suite
  PASS ("4567 tests run: 4567 passed, 34 skipped"; 27 of 27 listed passed; fmt; clippy
  `-D warnings`); self-test PASS (the broken expected line turned R1 FAIL); heads PASS against
  `origin/fix/xr-current-chain` 80549b8d and `origin/fix/xr-codec-refusals` 270de712 (the codec
  branch moved from 09934698 since my first check; its A/B/C code blocks still apply, and so do
  this FIX's).
- Files the build shares with the sibling branches: `app/create.rs` (items 1, 2, 4, 5) with both;
  `create/policy.rs` (item 4) with #170; TRACE and `scripts/trace-runs-rows.txt` with both
  (anchored on "## Counts per phase" and appended, so they apply after either lands).
- Catalog: no mr FIX gate script has a row in the coordinator's `scripts/catalog/*.tsv` (none
  for `xr-current-chain-fix-gate.sh` either); if `scripts/xr-create-shapes-fix-gate.sh` needs
  one, that is the coordinator's commit.
- Push: the branch had no upstream (`git branch --unset-upstream` said so); pushed with the
  explicit `HEAD:refs/heads/fix/xr-create-shapes` form.

## Findings and STOPs

- The xhigh findings this FIX takes stand as graded: s14 C-1 (Critical), s14 I-1, I-2, s11 I-1,
  I-2 (Important); each RED row fails on the base for its stated reason.
- Important (new, found by the suite): the existing fixture RHBR (`fj2_common/mod.rs:1569`, TRACE
  L6635) is itself a case of s14 C-1 at base: its room successor was minted with the typed seats
  swapped. The FIX re-expects it (RX4); no product point.
- STOP P-1: item 2's (Q1, first card) refusal and manual sentence M3 are this author's words;
  the coordinator confirms or rules others.
- STOP P-2: item 7 (a)'s gloss head "SEEDS_YOU_HOLD the seeds you hold, …" on the line without
  `--root` is this author's words; confirm or rule.
- Also for confirmation (section 12): S1/S3 framing, S4's naming, S7's citations, M2; no errata
  entry taken.

Counts: Critical 1, Important 5 (+1 found while authoring), Minor 0, Nit 0; STOPs 2 (P-1, P-2).
