# R0 r2 — phase RC plan (re-anchor `e69c7f1` → `90ce628`)

Reviewer: independent R0 (plan correctness). Date: 2026-09-29.
Worktree `/home/claude/wt/mr-rc`, branch `rc-reanchor`. The fold is `3dab044`; my r1 report is committed at `a4b4764`.
Diff read: `git diff 349c2fa 3dab044 -- design/`. It is checked against spec `90ce628` and the code at `3dab044`.

**Verdict: GREEN. 0 Critical, 0 Important, 0 Minor, 2 Nit.**

## TRACE mechanics (re-run by script against `90ce628`)

- **Rows.** 1,328 table rows and 1,323 active. Names are unique, and 0 quotes miss their cited line.
- **Parsing.** Every row now parses. The row `m3_walk_vec_remove_andor_z_in_or_d_x` has its pipe escaped. Phases and kinds are all well formed (M3 97, V 182).
- **Marks.**
  - 7 **RC (behaviour changes)**: `m9_guard_deadline`, `m9_guard_readings_ranges_bounds`, `m9_guard_vec_open_block_cancel`, `m9_guard_readings_thousands_separators`, `m10a_kitnote_hot_empty_list_form`, `m10a_kitnote_hot_upgrade_00_today` and `m10a_kitnote_cheap_wallet_not_restorable`.
  - 12 *RC confirm*.
- **Names.** 2 new + 7 changed + 12 confirm = 21. Stage A has 2 + 4 + 2 = 8, and stage B has 3 + 10 = 13. This matches the plan, FOLLOWUPS and the §16 table.

## The r1 folds

- **I-1: folded.**
  - `m9_guard_deadline` is changed. At tip 1,260,000 with a 30-day lead, `after(1260000)` now asserts "closer than --min-lead to the tip". That is correct: with `v < now` false, `0 < 4,320` holds in `deadline_verdict`.
  - `after(1259999)` keeps "already past".
- **I-2: folded.**
  - The five cases are specified on the three rows, with feasible inputs. The spec expects several hot-only paths to be possible ("where there are several", §5c L4652), and a first receivable epoch of 0 in `upgrade` is reachable.
  - The rows are now changed rather than confirm, which is acceptable.
  - The RED/GREEN handling of cases that pass at RED is stated.
  - The TRACE note on `m10a_kitnote_hot_empty_list_form` no longer claims a test that does not exist.
- **m-1: folded.** The pipe is escaped, and the Rule is restated as "admitted, sane", which agrees with E36 (1) and `tests/m3_walk.rs:702–731`.
- **m-2: folded.** The confirm notes and stage B state the 4,320-block lead and the `delta_height`, and why they are inert. The templates carry only a time `after()`, so there is no height anchor, and `try_first_receivable_epoch` skips a kind without one. The M13 note makes the CLI vectors use `Lead::from_days(0)`.
- **n-1, n-2, n-3: folded.** They are listed as comment-only changes in stage A.

No new Critical, Important or Minor problem was introduced by the fold.

## Nit

- **n-1.** Plan stage A n-2 cites `tests/corpus_m10a.rs` L705. The file is `crates/mr-codec/src/corpus_m10a.rs`.
- **n-2.** Case (5) says "in a non-`hot` kit". The clause appears only where `kits.rs` prints the "or list the hot child" suggestion. It is omitted in a helper's kit (`r.role == Role::Helper`) and in an heir kit whose rerun fires, or whose role would hold every seat with `hot`. Name a co-signer kit, or any non-helper kit that prints the suggestion, so the case cannot silently pick a kit without the clause.

GREEN: RC may be dispatched once spec PR 7 is merged at `90ce628`, or its diff is re-checked, as the plan's inputs require.
