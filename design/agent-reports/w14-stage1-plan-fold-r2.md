plan fold r2: closed 1/1; 8 M/N deferred

# W-14 stage 1 plan, fold r2 (mr PR #113): review r2 S1 I-1

Fold author and architect (Opus). Inputs: review r2 (four slices at `8af937ce`, persisted `ba2f198a`;
0C/1I/5M/3N); the binding answer, coordinator `agent-reports/architect-2026-10-28-w14s1-q1.md`
(`69e97781`, "A+"). Fold commit `f550e730` (tree `124a17fa`). Line numbers are at `f550e730`.

## What changed (S1 I-1 closed: W14S1-PLAN-OPEN Q1, errata E59 item 7)

- **Spec**: §5c *Walk 2b* L14692-14697; §5e AT28 L22850-22868; §11.1 item 7 L33815-33820; Build
  impact (6) L34070-34073. **Errata** E59 item 7 L14754-14769. **TRACE** L7235-7236 (the two
  W14S1 AT28 rows). **WORDING_REVIEW** L2144 (47 wordings), L2194 (W14S1-W47).
- **FOLLOWUPS**: L5286 build-impact (6); L5366 spec-r1 M7 built; L5560 plan-r1 ungraded line
  answered; L5564-5576 new `w14-stage1-plan-r2-deferred-minors` (S1 M-1 = S4 M1 once, S1 N-1, S2 M1,
  S2 N1, S3 M1, S4 M2, S4 N1; owner in the answer's words).
- **Plan**: §2 row (6) L142; §3.2 L345-394 (marker L392); §3.3 L403-413, row r1 M7 L422; §3.4 L468
  and Q1 bullet L478-491; §4.3 L652 (root_off_card home L); §4.5 23 line numbers; step 0 L976 (`1`),
  L1024 (base runs line); the 7 after-step-1 runs lines; step 5 L2347, L2351 (85 rows), L2371 (72
  edits; 4278/23; later 23), L2387; P52 L3218; new P72 L3714; step 6 L3740 (23 rows); B1 L4075, B2
  (19) closes at GL, B3 L4189; T33 L4840; E19 L13595, E20 L13617, E39 L13850; §8.2 R37, R43, R47,
  R50, R52, R54, R56, R68, R151 (`k_at28_one_root` L9811).

## Where the measured value overrode the answer

1. **Parts not edited.** The answer names `open.md` and `assemble_plan.py`. The parts no longer give
   the plan (116 diff lines at `ba2f198a`: fold r1 edited the plan directly). No step runs them.
2. **E39** holds both W14S1 AT28 rows in FIND and WITH (2 copies each, not named in the answer).
   Without the update, E39 failed (`occurs 0 times`).
3. **B2** has no "(6)" text; only B1 has it (old and new). §2's row (6) holds the same phrase.
4. **`s_at28`**: 2 of the 11 tests build AT28 with it (`w14s1_at47_line10_root_letters`,
   `fj3_at47_part1b_without_root`; both bare `B,D`). It now returns `k_at28_one_root(&cmds)`.
5. **Not all 11 are home P.** The answer's own leg ("R3's later-card line holds 'this set has 2
   roots'") needs step L's later-card line. The first replay of this fold printed `step-FAIL` at P,
   for that row and for my own per_root check. Log: `/scratch/cache/w14s1-fold2-replay-try1.log`.
   `w14s1_at28_root_off_card_not_named` moves to home L (P 86→85 rows, L 22→23, P 4278/23, later
   23, B2 (19) closes at GREEN L). RED/W/H/C/L summaries are unchanged.
6. **§4.5**: 23 `chain_text.rs` entries at or after AT28 move +9 (6 const lines, 1 doc line, `one_root`,
   `clause`). The answer's counts (784 137/196/396/464; 793 137/211/405/493; 72 edits to 14 files;
   the 11 failing tests) all measured as given.

## Decisions (each: what, why)

1. Edit the plan, not the parts: the build reads the plan.
2. Update E39's four copies: otherwise step 1.5 stops.
3. Add the clause words to §2 row (6) and step 5's Items as well as to B1, so the plan's summary of
   item (6) is not left stale.
4. Route `s_at28` through `k_at28_one_root`: one change, and the answer's rule holds for every
   one-value AT28.
5. Drop my extra per_root check of RN's later-card line, so the row stays home P as the answer says.
   Move root_off_card to L instead, because the answer requires its later-card leg.
6. The clause's leg takes the values from R3's printed later-card line (`k_flags`), not from `r3a`'s
   constants: the row says "R3A's command with that line's values". Run what you print.
7. Shift §4.5's line numbers, because §4.5 says they are the final tree's.
8. Rewrap two spec lines the answer's script left at 52 and ~100 columns (whitespace only).
9. Re-grade: fold r2's text holds r1 S4 M-5 and M-6 (B1), r1 S1 N3 (WORDING_REVIEW stage-1 section)
   and spec r1 M2 and M8 (the AT28 text). None is now C or I: the first three changed only by the
   clause's words, and the answer re-graded M2 and M8 as Minor.

## Checks besides the replay

- Dev tree at the old replay's GREEN L `d72d8a5f`, P52+P72 and old tests: 4301 run, 11 failed
  (exactly the answer's 11). With the new tests: 4301 passed; fmt, clippy, rustdoc exit 0. The
  plan's D-L edit blocks applied to `81f866a3` give that tree's sources and tests byte for byte.
- Mutants on `create.rs` (mine): `len() == 0` fails the 11 (`fj2_t21_two_roots` passes);
  `len() >= 1` fails `fj2_t21_two_roots`, `fj2_t21_unused_root_plate`, `w14s1_at28_per_root`,
  `w14s1_at28_root_off_card_not_named`.
- `planowned.py` on `96fcc847` still yields `497d8f43`'s 5 files. `stage1rebase.py` pins only base
  SHA-256s. `fold_j_pages.in` from the new spec is `9c5b2bd5…` (P's pin). No pinned value moved.
- Plan head: `test_plan_edits.py` OK; D 13, E 56, B 7 `--check` apply; both TRACE test suites OK.
  `trace-quote-check`: 0 new, 214 allowlisted, 0 stale, 0 unparsed. `trace-runs-check`: 0 new, 634
  allowlisted, 0 stale, 0 unparsed. Both exit 0. The five `decide` checks exit 0.

## Gate: replay steps 0-8, fresh detached worktree of tree `124a17fa`

Log `/scratch/cache/w14s1-fold2-replay.log` (target `/scratch/cache/w14s1-plan-fold2-replay-target`).
- **Step 0:** `inputs-present`; `1` (answered); `base-ok`; `11 True`; 12 × `1`; D 13 and E 56 apply;
  `base exit 100`; `4229 tests run: 4217 passed, 12 failed, 34 skipped` (the 12 of §1); runs `784
  rows flagged (137 by their quote, 196 by a run note, 396 by a hint, 464 by their test)`.
- **RED:** `4301 tests run: 4125 passed, 176 failed, 34 skipped`; table 178, failing 176.
- **GREEN:** W `step-ok` (4158/143), H `step-ok` (4173/128), C `step-ok` (4194/107). P: `applied 72
  edit(s) of step P to 14 file(s)`, pages `9c5b2bd5…`, 4278/23, `step-ok`. L `step-ok`: `4301 tests
  run: 4301 passed, 34 skipped`.
- **Step 7:** every exit 0 (api-stub 101 as expected); `74 74 12`; `4301 tests run: 4301 passed`;
  `74 tests run: 74 passed`; `12 tests run: 12 passed`; regtest `31 tests run: 31 passed`;
  run-decision 52/0, code-docs-test 41/0, `code-docs check: ok (411 files scanned, 1147 docs
  files)`, pr-merge-check 23/0. TRACE: `0 new, 189 allowlisted`; `0 new, 601 allowlisted`, 0 stale,
  0 unparsed (793: 137/211/405/493). Closing check `0`.
- **Step 8:** T `--check` 38 apply; applied 38; `flags-checked`; `pages: 26 checked, 0 differ`;
  `manual-mr exit 0`, `[lint] OK`; audit (62 transcripts) OK; flag-lint-test `15 passed, 0
  failed`; pdf, html exit 0.
- **`replay: 27 blocks run, 0 failed`; `replay rc=0`.** Five `step-ok`, no `step-FAIL`.
