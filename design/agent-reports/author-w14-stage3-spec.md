# Author report: W-14 stage 3 spec

Branch `spec/w14-stage3` from `e329ab29`; spec commit `96c4b44b`.
Artifacts: `design/SPEC_w14_stage3_root.md`, `scripts/w14s3-spec-gate.sh`,
errata E70-E77 in `design/SPEC_ERRATA_mr_v0_1.md`, one pointer line at the
end of `SPEC_refugium_mr1.md` §11, FOLLOWUPS `w14s3-build-impact` (items
1-25, `owed-to-build`) and `w14s3-spec-1..3` (`deferred-minor`).

## What each section decides

- §1 scope: the architect's Q1 "stays in stage 3" list (S1-S6, S8) plus
  the "Added" item (S7: G1 root form, G5/G6 `root <n>` forms). §1a lists
  every deferred item and where it goes (own-root form; CUT items never
  built; G14 "later" restored with the own-root form). Carried M1 closed
  by the exit rule (wrong plate exits 1); M3 and M2 deferred.
- §2 terms: "names", root-made seat (15 children), expected seat (per
  root, exclusions a-c), walked letters, matched letter.
- §3 every holder-visible text: `mr root` (help, `none` warning, `none`
  with a letter, G14 ×2); `mr child` (first line ×3, G10a, heading
  addition, no-card usage refusal, not-grown line, no-fingerprint line,
  AT27, hint lines ×2, drafted help); `create --root` (G10a, six mask
  warnings, no-seat refusal, G1, G5 + why/override + override warning,
  G11, G6, G10b, AT26, has-no-key tail condition); index line (3 forms,
  entries); procedure texts.
- §4 order and exit codes per command; the 4.2 per-letter table.
- §5 the spec sentences changed (cited, quoted). §6 5a interfaces.
  §7 delivery. §8.1 21 new test rows; §8.2 the changed tests by name.
- §9 23 gate rows (19 run today, 4 build-owed); §10 printed commands; §11 25 Build impact items with
  exact manual old→new texts (45-mr.md@21241e0a); §12 STOPs; §13 not
  covered.

## Gate output (mr built at e329ab29; signet test seeds from fixed flips)

- default: cites 77 checked, 56 quoted, 0 bad; printed commands 6 listed,
  0 bad; 19 rows run, 4 NOT RUN (build-owed: none_nocard_usage,
  none_nocard_every_letter, create_g1, child_hint_lines), 0 not as
  expected; rc 0.
- `--built` on master (RED, shown once): 19 rows run, 38 checks not as
  expected, the 4 build-owed rows' fixtures missing (ROOT5, R1C); rc 1.
  Log `/scratch/cache/w14s3-gate-scratch/red-built.log`.
- `--self-test`: 2 of 2 plants caught.
- `ci/code-docs-check.sh` ok; trace-quote-check, trace-runs-check and
  their self-tests rc 0.

## Errata

- E70 `--letters none`, T4m removed: an empty plan is legal under C3.
- E71 T4 → G10a; G10b: letter A is a convention, not a key property.
- E72 the plate names letters; "one way" sentence; C6 aid: the old sentences claimed the plate decides.
- E73 G14 "from it" for "later": no printed promise of a command that does not exist; restored with the own-root form.
- E74 `mr child`: AT20 deleted, walk, exit rule, AT27: grown letters must be restorable; a wrong plate fails by key.
- E75 `create --root`: warnings, expected set, G1/G5/G6: the card governs; a root that grows nothing is still an error.
- E76 AT26 and the index line: the notes record grown letters.
- E77 procedure pages: they print what E70-E76 change.

## STOPs (spec §12; rows resting on them marked PROVISIONAL)

1. "Together" expected set (MD11 (a)) on a first card: rec. include it.
2. `--letters` given, unnamed walked letter matched/unfingerprinted/mixed: rec. silent, silent, failure line + exit 1.
3. T23's condition: rec. over all walked seats.
4. A `--letters` letter only on the hot seat: rec. as on no seat (T17/AT27, exit 1).
5. AT26 "; it makes no other card": rec. keep while own-root is deferred.
6. Line orders (a)-(f): rec. as listed (incl. T11m warning still prints before the no-seat refusal).
7. G10b vs master's letter-A line: rec. root runs, in addition.
8. Entry for a named letter grown on the first card: rec. "named on the plate".
9. A when-create-refuses row for G5: rec. add the drafted row.
10. Seat named by two plates matching neither: rec. expected of the lower-numbered root.
11. `--accept-grown-cosigner` and G11 in stage 3: rec. add them (G5 as written).

## Not covered

Rust rows (§8.1) and later-card behaviour (no fixture; Fold J held); the
GUI; G5/G6/G10a/G10b in the gate; the final manual wording beyond §11's
texts; STOP-open behaviour beyond each recommendation; procedure pages
beyond the three rows run.

Counts: 0 Critical, 0 Important, 3 Minor, 0 Nit; 11 STOPs.
