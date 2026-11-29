# Fold completion: W1 phase-0 plan r1

Agent: Claude Sonnet 5.5 (claude-sonnet-5-5), implementer. Worktree /scratch/cache/wt-mr-refugium-os. Builds on Haiku's uncommitted edits (kept).

## Per item (all resolved against the final tree)
- I-1: plan row `ms_child_pass_both_letters_own` (ii) text (Haiku, A's text). Resolved.
- I-2: Status line and the :96-98 text (Haiku); §10 bullets: ` Ruled (<letter>): ...stops.md Q<n>.` appended to STOP-1..5 (Q1 a, Q2 b, Q3 a, Q4 a, Q5 a); the STOP-2 and STOP-5 sentences deleted. `grep -c Ruled` = 5. Departure: R's parentheticals added before the final period (Q2 "(plus §5's value rules)", Q4 "(one PR, build branch cut from `design/refugium-os`, merged never rebased)"). Resolved.
- I-3: gate lint call gains `cwd=man`; miss message prints the lines containing `FAIL` (or a "(no FAIL line; MR_BIN unset?)" note). Resolved; the TOOLKIT_DIR run passes the lint.
- I-4: third case inserted in the plan §3 prose entry of `ms_child_pass_two_seats_one_differs` (plan line ~216), after the second case, before "If no `create` run...". The §3 table row (line 167) is not changed (its cells are short). Not-runnable note omitted. Resolved.
- I-5: Haiku (A's texts). Resolved.
- I-6: C1 text now `pub mod sitting;` in `lib.rs`, `pub mod text;` and `pub mod handback;` in `sitting/mod.rs` (wrap joined at the real line break). Resolved.
- I-7: the passphrase clause replaced; the Outside-the-loop text appended after the loop sentence, one space separator, with "Not runnable before C4." Resolved.
- I-8: Haiku. Resolved.
- I-9: Haiku (plan and gate). Resolved.
- I-10: spec §19 (Haiku); plan §5 C7 line: `w14s1_cli.rs` L1407 `k_rehearsal` ... -> ST-C-07; inserted after the fj1_guard.rs item as its own line (the separator was undecided; a line break). TSV line 168 quote changed to "(`g_successor_rehearsal_head`, which `fj3_kits.rs` uses)". Resolved.
- I-11: Haiku (A's text). Resolved.

FOLLOWUPS: 14 lines `w1p0-plan-r1-m1`..`m12`, `n1`, `n2` after `w1-spec-r3s-n2`, Step 3 form.

## Gate
- spec gate: RESULT: PASS (0 misses)
- plan gate: RESULT: PASS (0 misses; 185 coverage rows; 32 spec rows; 40 plan rows; 5 filters; mode plan)
- plan gate with TOOLKIT_DIR=/scratch/code/shibboleth/mnemonic-toolkit: same RESULT PASS, 0 misses (no other misses appeared; mode stays plan, the lint step ran and passed).

STOPs: none.

Counts: Critical 0, Important 0, Minor 0
