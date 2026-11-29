**⚠ Fold STOPPED: 7 items not applied (6 STOPs and 1 gate miss); no commit, no push.**

# Fold of W1 phase-0 plan review r1 (transcription)

Agent: Claude Haiku 5.5 (claude-haiku-5-5), agent type `folder`. Brief: `briefs/fold-w1-phase0-plan-r1.md`.
Worktree: `/scratch/cache/wt-mr-refugium-os`, branch `design/refugium-os`, head 74f4c5990 (unchanged; nothing committed).
Sources: R = `design/agent-reports/review-w1-phase0-plan-r1.md`; A = `design/agent-reports/architect-w1-phase0-plan-r1-choices.md`.

## Per item

Step 1 (architect's texts, A):

- **I-1** (plan (ii) row text, `ms_child_pass_both_letters_own`): applied via architect's `apply_plan.py` (1 of 9 entries). File `design/PLAN_w1_phase0.md`.
- **I-5** (plan: three entries of `apply_plan.py`: the "Nothing but `mod.rs`…" line, the "22 rows" line, the `w1p0_stop7_texts.rs` line): applied via `apply_plan.py`. File `design/PLAN_w1_phase0.md` lines 54, 61, 289.
- **I-9** (plan: five entries of `apply_plan.py`: the "Owned by the build" paragraph and the four `Closes`/`Part-of` lines): applied via `apply_plan.py`. File `design/PLAN_w1_phase0.md` lines 68, 75, 81, 103, 307. Gate side applied via `handoffs/w1p0-plan-r1-fold/gate.diff` (`patch`, no fuzz, no reject) to `scripts/plan-w1-phase0-gate.sh` (the diff's changes sit at old-file lines 31, 58, 176-177, 179, 181-184, 186, 188, 207).
- **I-11** (A :101-115): applied in full. Spec: ST-FILE-08 line 219 replaced; new ST-FILE-10 row after line 1073 (the ST-FILE-09 row); ST-RR-02 line 1183 `ST-FILE-09` to `ST-FILE-10`. Plan: `ms_rr_handback_strict` row line 135 (two replacements, incl. the "block ST-FILE-08" line 185 text). Coverage TSV: new line 150. Convention: the old text "`block ST-FILE-08; `network mainnet` `" was counted with the space before the closing delimiter excluded (count 1; with it, 0).

Step 2 (reviewer's fix texts, R):

- **I-2**: APPLIED for the Status line (plan line 8) and the :96-98 replacement (plan lines 97-98; the old text spans a real line break and matched once). **STOP** for the §10 bullet appends: R gives a template ` Ruled (<letter>): … Q<n>.` with a per-bullet mapping that includes parenthetical notes ("plus §5's value rules", "one PR, build branch cut from …, merged never rebased") that are not given as exact appended text, and the STOP-2 and STOP-5 deletions are given without their leading space. Not applied.
- **I-3**: **STOP, not applied.** The "old" text of the gate call contains an elision `…` (`os.path.join(man, "tests", "lint.sh"), …, f"MR_BIN={mr_bin}"`), which is not text in `scripts/plan-w1-phase0-gate.sh`. The second clause ("the miss message prints `(lint.stdout + lint.stderr)` lines matching `FAIL`…") is a description, not an exact text.
- **I-4**: **STOP, not applied.** The Fix says "plan row `ms_child_pass_two_seats_one_differs`, append a third case" with no exact place (the name occurs three times: plan lines 168 and 212 in §3's rows, line 446 in §10). The row ends in a table cell and "append" gives no place or separator.
- **I-6**: **STOP, not applied.** The old text `every body `unimplemented!()`; `mod sitting;` in `lib.rs)` occurs 0 times in the plan. Plan line 50 ends "every" and line 51 begins "body"; plan line 51 reads "`lib.rs`)" (the backtick sits after `.rs`), not "`lib.rs)`".
- **I-7**: **STOP, not applied.** The replaced text, the "a `--seeds` seed at a listed letter … fingerprint;" clause, occurs 0 times as one line: plan lines 195-196 break it at "once with a" / "  `--passphrase`". The append anchor "The test loops over the scenarios and names the failing scenario in its message." occurs once in the plan, but the join with the appended text is not given.
- **I-8**: APPLIED. Plan leg 4 (line 235): old text (two lines, with the real line break and three leading spaces before "ST-RR-06") occurs once; replaced with the R "new" text.
- **I-10**: spec §19 APPLIED (spec line 1581; old text occurs once). Plan §5 C7 bullet: **STOP, not applied.** The insert is "after X insert Y", but R's text does not give the separator between X and Y (R's Y opens with a padding space in its quotation, so the join is not stated). Also see the gate miss below: the spec §19 change makes TSV line 168 stale, and R does not give a TSV text for it.

Step 3 (FOLLOWUPS, 14 lines, M-1..M-12 and N-1..N-2): **NOT RUN** (fold stopped at Step 2).

## Gate output (the tree as it stands; not the final gate)

From `$SCRATCHPAD/gates-fold-r1.txt` (`/tmp/claude-1000/-scratch-code-shibboleth-refugium-coordinator-coordinator/2f2eaa17-0886-4330-b568-462208863924/scratchpad/gates-fold-r1.txt`):

- `bash scripts/spec-gate-mr-sitting.sh`: `RESULT: PASS (0 misses)`
- `bash scripts/plan-w1-phase0-gate.sh`: `RESULT: FAIL (1 misses; 185 coverage rows; 32 spec rows; 40 plan rows; 5 filters; mode plan)`, with `MISS: TSV line 168: quote not in the spec: '`crates/mr-cli/tests/fj1_guard.rs` L206 (`g_successor_rehearsal_head`,'`. Caused by the applied spec §19 change (I-10) with no matching TSV change; R gives no TSV text for it.

The brief's final gate was not run as a GREEN gate, since the fold is not complete.

## STOPs for the parent

1. I-2 §10 bullet appends and deletions: exact appended text per bullet (template and mapping only).
2. I-3: gate call text contains an elision `…`; the miss-message change is descriptive only.
3. I-4: no exact place for the appended third case.
4. I-6: old text does not match the plan (wrap and backtick placement).
5. I-7: old text does not match the plan (line wrap); append separator not given.
6. I-10 plan §5 C7: separator for the insert not given; plus TSV line 168 quote stale after the spec §19 change (no TSV text in R).
7. Gate miss: plan gate FAIL, TSV line 168 (above).

Step 1 files are modified and uncommitted; Step 2 items I-2 (Status, :96-98), I-8 and I-10 spec are applied and uncommitted. Nothing is committed or pushed.

Counts: Critical 0, Important 7 (6 STOPs and 1 gate miss), Minor 0
