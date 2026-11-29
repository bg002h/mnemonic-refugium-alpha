**⚠ Important: fold STOPPED before any edit. Questions for the architect; no fold commit made.**

# Fold: W-14 s3 plan STOPs Q1, Q2 (folder report)

Worktree `/scratch/cache/w14s3-plan`, branch `plan/w14-stage3`, HEAD `5d01e4bf` (architect report commit). Ruling read: `design/agent-reports/architect-w14s3-plan-stops.md` (Q1 (b), Q2 (b)). Lessons read: `handoffs/lessons-2026-11-07.md`.

## Status

No file was edited. The ruling has anchors that are missing or ambiguous, and at least one edit conflicts with the plan gate's own rules. Per the brief, I stopped rather than choose. Each question below needs an answer before the fold can run.

## Gate

Run on the unchanged tree (baseline, not post-fold):
- `bash scripts/plan-w14s3-gate.sh plan`: exit 0. Output `/scratch/cache/w14s3-plan-gate/plan-baseline.txt` (14 lines, `PASS followups-p0` among them).
- `python3 -I scripts/test_plan_w14s3_check.py` (the check's self-test): exit 0, `self-test: all plants caught`. Output `/scratch/cache/w14s3-plan-gate/selftest.txt`.

## Anchors verified (read-only, unique, match the report)

- Spec `design/SPEC_w14_stage3_root.md` L208: G11 bullet, ends `...no co-signer's seat is grown in this run"`. Append target for Q1 is clear.
- Spec L354: `(STOP 11).` in 4.3 step 6. Q1 insert after `(STOP 11)`: clear.
- Spec L326: `then master's refusals:`, once. Q2 4.2 item 3: clear.
- Spec L160-162: "No fingerprint, default walk" bullet, ends L162 before `- **AT27`. Q2 3.2 insert point: clear.
- Spec §12: items 1-11 end at L1012-1013; §13 follows. Items 12 and 13 insert point: clear.
- Spec 8.1 table rows L448-470; `w14s3_create_g5_g6_root_form` at L464.
- Plan L158: `w14s3_create_g5_g6_root_form` row (RED column currently `G5 not overridable; G11 exit 1; flag missing from help`).
- Plan G3 rows L147-154.
- Plan "Open questions (STOP)" L218-226.
- Coverage `design/PLAN_w14s3-coverage.tsv` L201 (`FU w14s3-spec-r1-m3`) and L204 (`FU w14s3-spec-r1-m6`), both currently `parked:STOP Q1/Q2 of PLAN_w14s3 (answer before the build)`.
- FOLLOWUPS `w14s3-spec-r1-m3` at L7035 and `-m6` at L7056; both Status `deferred-minor`.

## Questions (one per item; the first is the blocker)

1. **Status vocabulary conflicts with the gate (blocker).** The ruling sets FOLLOWUPS `w14s3-spec-r1-m3` and `-m6` to Status `resolved`, and coverage L201/L204 to "resolved". The check script rejects both:
   - `scripts/plan-w14s3-check.py` L207: a FU target must match `^(applied:(P1|G\d|B)|parked:.+)$`. `resolved` fails.
   - L340: a parked FOLLOWUPS entry must have Status `deferred-minor`. Status `resolved` fails.
   - L331-334: an `applied:` target needs `deferred-minor` before its step and `closed` at or after it (`owed-to-build` for OWED ids).
   Which target and which Status should these two entries take at the plan stage?

2. **Plan "Open questions (STOP)" L218-226 has no replacement text.** Q1 still reads "Recommendation: (a) ... this plan builds (a) unless told otherwise", and Q2 likewise for (b) as recommendation. The ruling's essential-files list names PLAN 218-226, but the ruling gives no text for it. What text replaces these two entries?

3. **Plan L158 RED column says "G11 exit 1".** The ruling says G11 without `--root` exits 2 (the parse error). The ruling's plan edit is "add" only, so "G11 exit 1" would stay. Replace it with "G11 exit 2" as well, or keep the text and add only the new clause?

4. **Spec 8.1 new row `w14s3_child_nothing_to_walk` has no position.** The ruling says "new row" without an insertion point. The `w14s3_child_*` rows are L452-459. Insert after which row?

5. **Plan G3 row table: the new `w14s3_child_nothing_to_walk` row has no position.** Same question: after which row of L147-154?

6. **Spec 8.1 `w14s3_create_g5_g6_root_form` (L464) "add:" has no separator.** The row ends `...with 3.3's help text. |`. Append the new sentence after the period with one space, before ` |`? Confirm that reading.

7. **FOLLOWUPS owed-to-build line for `45-mr.md`.** The brief asks for it "with the exact text", and the ruling does not give an entry: no slug, owning phase, source, owed text or RED row. Give the full entry text. The gate may also check it (`owed-to-build` in FOLLOWUPS, `owed` in the coverage tsv).

8. **Coverage Q row for the nothing-to-walk text.** Proposed (confirm): kind `Q`, text `mr: nothing to check: every seat of this card is letter A or the hot seat, and no root grows either: bring another card of this Refugium, or run without a card and give `--letters``, section `3.2`, test `w14s3_child_nothing_to_walk`. The text is the report's quoted string with its `mr: ` prefix, as existing Q rows (e.g. L45) carry it.

## Not applied (outside the brief's named files)

The ruling's code bullets are not spec, plan, coverage or FOLLOWUPS edits, so I did not touch code:
- `crates/mr-cli/src/create.rs`: `#[arg(long, requires = "root", help = ...)]` on the new flag (Q1).
- `crates/mr-cli/src/child.rs`: the nothing-to-walk refusal (Q2).
The manual line in `mnemonic-toolkit` `docs/manual/src/40-cli-reference/45-mr.md` is not in this worktree. Only its FOLLOWUPS line (question 7) is in scope.

## Counts

0 Critical, 2 Important (question 1 blocks the gate; the missing text in questions 2 and 7), 0 Minor, 0 Nit. 8 questions, 0 edits applied, 0 fold commits.
