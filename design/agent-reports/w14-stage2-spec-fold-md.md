# W-14 stage 2 spec: must-decide fold (architect w14s2-spec-md F1-F11)

Fold commit 18e4d9ad on `spec/w14-stage2` (PR #119), base 9e2c8303. Source: coordinator
`agent-reports/architect-2026-10-28-w14s2-spec-md.md` (persisted 8d1ac599, binding), Fold list F1-F11,
applied in order and verbatim by one script, every anchor asserted to occur exactly once in its named file,
row or entry. Nothing else changes; no Minor or Nit is fixed. Line numbers below are after the fold.

## Per item

- **F1** spec §5c *A refuge the creator holds no seat of*, W-REGROW, L16110: "exit 1, on a wrong plate or
  passphrase" -> "printing no words, on a wrong plate or passphrase" (the report's line, verbatim; it runs to
  80 columns, as given).
- **F2** TRACE `w14s2_wregrow_one_root` (L7607) and `w14s2_wregrow_two_roots` (L7609), Rule cells: the same.
- **F3** TRACE `w14s2_wregrow_two_roots_runs` (L7610): "Leg gated W14S2-MD1: …" to the cell's end replaced by
  the measured wrong-plate legs; Gate cell emptied.
- **F4** WORDING_REVIEW W14S2-W18 (L2241): the same replacement as F2.
- **F5** spec §5c *One person, several roles*, L16066: the remedy line became the report's three lines.
- **F6** TRACE `w14s2_role_creator_other_token` (L7597): quoted line replaced; QSG's `--role alice=executor`
  leg appended.
- **F7** WORDING_REVIEW W14S2-W12 (L2235): the text after "> " is F5's folded text; the "(§5c …)" cite kept.
- **F8** spec §11.2 *Left to later stages*, L34921-34926: the parenthesis extended; the paragraph's lines from
  the changed one to its end greedily rewrapped at its width (72), lines above it untouched (2 -> 6 lines).
- **F9** FOLLOWUPS: `w14-stage3-at22-at29-new-tokens` (L5842) appended right after
  `w14-stage2-spec-must-decides` (the file's last entry), copied from the report's lines.
- **F10** FOLLOWUPS `w14-stage1-build-r1-deferred-minors`, Owning phase (L5610).
- **F11** FOLLOWUPS `w14-stage2-spec-must-decides`: Decided line inserted before Status (L5839); Status (L5840).
- **Preamble** TRACE Line cells of the stage-2 section re-filled by the author's `fill_lines.py`
  (`/scratch/code/shibboleth/w14s2-scratch/fill_lines.py`; it changed nothing at 9e2c8303): 49 rows
  move, each +2 (after F5) or +6 (after F8).

Readings (routine, no product effect): F3's and F6's texts end without the report's sentence-final period,
since no Rule cell in the section ends with one. F11's Status is the quoted text, verbatim: "- **Status:**
`resolved` once the fold lands.". F2, F10 and F11 anchors are scoped to the rows and entries the report
names (F10's line also occurs once in `w14-stage2-pre1013-rows-1-2-4`, which is untouched).

## Rulings vs spec

- MD1 changes one clause of the earlier architect's (2) text (F1). This is PR #119's text, absent at
  merge-base dd7cf5c7: no frozen spec text affected, no erratum.
- MD3 (F5) and MD2 (F8) are also PR text, absent at dd7cf5c7: no frozen spec text affected.
- MD14 (F10) and F9 and F11 change FOLLOWUPS only: no spec text affected.
- MD5 and MD12 are readings of rulings, not changes (FYI for Brian). MD4, MD6-MD11 and MD13: as written.

## Gate output (on 18e4d9ad's tree)

```
trace-quote-check.py     exit 0  4316 rows; 199 pieces: 0 new, 199 allowlisted; 0 stale; 0 unparsed
                                 (allowlist unchanged: the fold strands no quote)
test_trace_quote_check   exit 0  Ran 22 tests, OK
trace-runs-check.py      exit 0  806 printed rows; 624 misses: 0 new; 0 stale; 0 not listed; 0 unparsed
api-stub-check.sh        exit 0  "cargo check, clippy -D warnings and doc -D warnings (1.85.0) passed"
                                 (run at 9e2c8303: the fold touches no crates/ or scripts/ file)
counts.py                exit 0  output identical to base
rootletters.py           exit 0  output identical to base
sites.py                 exit 1  pre-existing: exit 1 at 9e2c8303 too (230 uncovered); now 235 of the
                                 same 281 hits per category; 5 move to uncovered only because the frozen
                                 note's row line cells do not follow the +2/+6 shift
transcription check      exit 0  16 per-item rows ok (each new text, extracted from the report, once;
                                 each old anchor 0); scope: only the 4 files; spec hunks = F5, F1, F8;
                                 WORDING_REVIEW hunks = W12, W18; FOLLOWUPS = base + F10 + F11 + F9
                                 exactly; TRACE content only in the F2/F3/F6 rows, the rest Line cells
```
The full per-item table is in 18e4d9ad's message; the HEAD re-run of the check matched it exactly.

## STOPs

None: every anchor occurred exactly once where the report placed it, and no fold contradicted spec text the
report did not name. Checked: AT22 (spec L23293-23324) and AT29 (L23379-23393) read only `creator`/`heir`
and `heir:`, and T6 (L15222-15227) refuses a root-made executor seat, both as F8 states. QSG (TRACE L7525)
has `alice=creator`, as F6 requires. No other copy of either changed text exists in the spec, TRACE or
WORDING_REVIEW.

**Brief deviation:** the brief expects `sites.py` to exit 0. It cannot exit 0 on this branch at base or head
(author report: frozen note line numbers). This fold leaves it as it was.

## What the checks do not cover

- Nothing is built or run against `mr`. F3's and F6's measured or expected outputs are the architect's;
  the executor leg needs the stage-2 build.
- The transcription check compares text only. Whether the new wording is right is the review's job.
- TRACE Line cells outside the stage-2 section are not re-filled, as before (`trace-quote-check.py`
  ignores line numbers).
- The checker script (`transcribe_check.py`) lives in the session scratchpad and is not committed.
