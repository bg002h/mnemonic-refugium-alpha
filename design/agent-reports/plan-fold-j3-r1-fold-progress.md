# J3 plan review r1 fold: progress (resume file)

Brief: `refugium-coordinator/coordinator/briefs/plan-fold-j3-r1-fold.md`.
Branch `plan/fold-j3` (start head `bac1a446`), base master `1ae6382c`.

## Approach
As the answers' fold (`plan-fold-j3-open-fold.md`): edit the parts in
`/scratch/code/shibboleth/mr-j3-parts/` (backup `mr-j3-parts.pre-r1-fold`),
fold scripts in `mr-j3-parts/r1-fold/`, re-assemble with `assemble.py`,
replay in `/scratch/code/shibboleth/mr-j3-r1fold-replay`. Code and rows are
measured first in the dev worktree `/scratch/code/shibboleth/mr-j3-r1-dev`
(1ae6382c + this branch's design files, the current plan replayed to step 10).

## Status
- [x] Commit 1: FOLLOWUPS deferral of r1's 40 Minors and Nits (8 entries,
  `r1-fold/defer_minors.py`).
- [x] dev replay to step 10 (`/scratch/code/shibboleth/mr-j3-r1-dev`, 4200/4200), then every
  Important's code and rows measured there: `4202 tests run: 4202 passed, 34 skipped`; fmt,
  clippy, rustdoc 0 (`r1-fold/dev.diff`); 17 mutations, each killed (`r1-fold/mut-results.txt`).
- [x] front I-1, S I-1, OG I-1, M I-1, M I-2, L I-1, L I-2, tail I-1: ported into the parts
  (`r1-fold/port_text.py`, `port_blocks.py` with the four new items placed by hand: R503,
  R627, R500's `g_hb`, R105's `m_add0_rows`, L's `own_base_of`, M43; `port_prose.py`,
  `port_bookkeeping.py`); plan-owned edits `r1-fold/planowned_r1.py` (quote check
  `4140 … 0 new … 0 stale`). Quick apply of every step's edits on 1ae6382c: src identical to
  the dev tree; 4201/4202 (the kit guard needs step 1.3's capture, which the quick run skips).
- [x] replay 1 (`r1-fold/replay1.log`): every step `step-ok` but S: `fj3_at47_chain_flags` (homed S)
  carried L I-2 leg 4's AT48 check, which step H prints. Decided: the AT48 half moves to
  `fj3_at48_chain_cards_order` (homed H; `r1-fold/fix_leg4.py`); the copy mutation fails both.
  Steps 8-12 otherwise green (B 24, `14 188`, rows 188/188, regtest 31/31, T 19, pages 26/0,
  audit 0, flag-lint 12/0, pdf 0).
- [x] replay 2 (fixed plan, fresh worktree `/scratch/code/shibboleth/mr-j3-r1fold-replay`, KEPT for r2):
  every step `step-ok`; final gate green (nextest 4202/4202, J3 rows 188/188, `14 188`, regtest 31/31,
  quote check 0 new / 0 stale, T 19 edits, pages 26/0, audit 0, flag-lint 12/0, pdf 0). Counts refreshed
  (`r1-fold/refresh_counts.py`), §7 (`r1-fold/port_s7.py`); `blocks_equal.py`: 275 edit / 48 sh blocks equal.
- [x] commit 2 `9ef0b5c6`; commit 3 (report); dev worktree removed, replay 2 kept. DONE.

## Decisions made
- front I-1: the md1 leg pins the measured refusal "a card argument is an md1 string (not
  echoed), not an mr1 string; a card is its mr1 strings" (the report's text is clap's for other values).
- S I-1: H-N with no letter names both items; `fj3_at47_letters_short_new_parent` re-pinned.
- M I-1: Build impact (14)'s list names the slot table and row echo (erratum).
- L I-1: Q1's `--card` sentence follows; `fj3_retired_hot_no_line`'s AH leg removed (M20
  still killed by three rows); `fj3_refuse_at33_addendum`'s quote follows.
(all also in plan §3.1 D19)

## Next command
Commit 2 (the fold), then write `design/agent-reports/plan-fold-j3-r1-fold.md` (commit 3).
