r3-front: 0C/2I/3M/3N

# J1 build plan review r3 (LAST, hybrid), slice `front`

Plan lines 1-1127 and 9423-9580 at `c261e5a5`. Read-only; no scratch worktree made.

## (a) Fold review: the r2 hunks in this slice

The only fold that touches this slice is r2's a3914662 (Opus high), with four plan hunks. The S2 fold (9a6b7ff3) and the S2b fold (8197f416) touch no line here.

- **§2 closing rule, lines 100-104** (s11-13 I-1). Correct. Case table:
  - an item with rows only closes at the latest §4.3 home of those rows;
  - an item that names `FOLD_J_PAGES` or a page closes at P;
  - (17) closes at the toolkit PR;
  - an item with no row closes at the last step it names.
  - Machine check: every item's row homes were compared with its closing letter. 41 of 42 agree on rows alone. The 42nd is (20), whose rows home at K, so it closes at P only because P builds its page part, as the rule intends.
  - Row families: (2) `fj1_chain_*` gives X, (4) gives V, (5) X, (6) V, (7) X, (8) X, (10) X, (11) X, (12) H, (13) K. None of these items names a part built later than its rows.
- **Rows (20) and X2R O-4, lines 127 and 150.** Both now close at P. Correct: the page copy is built at P (see N-1).
- **§3.3 row, line 607.** The two R4 texts match the spec byte for byte, at SPEC:20564-20567 and :20625-20628. They also match `chain_text::no_path_convention` and `carry_over_flag` (PLAN:14276-14291). But the row's claim that r2 M-9 is handled is incomplete: see I-1.
- **§3.3 row, line 608** (the NOFP note, R5). The K.4 citation is correct: `kc.fingerprints = fps_on;` is at PLAN:6899.

## (b) Run what you print (whole slice)

| Printed item | Run | Result |
|---|---|---|
| §1 toolchain `export PATH=…`, then `cargo clippy --version` | yes | `clippy 0.1.85 (4d91de4e48 2025-02-17)` ✓ |
| §1 `mk` at `/scratch/cache/ci-tools/bin/mk` | yes | `mk 0.13.0` ✓ |
| §2 item check | yes | `37 True` ✓ |
| §3.2: step 0 counts 17 answered questions | grep | 17 question markers, 17 ANSWERED ✓ |
| §4.2 filter script, every letter | yes | W 17, C 3, A 20, S 40, H 23, V 31, X 42, K 8, P 10; cumulative 194 (= §7) ✓ |
| §4.1 `-E 'test(/(^|::)fj1_/)'` | grep | no test named `fj1_*` at base; the filter reaches only J1 rows ✓ |
| §3.2 Q1 row command | flags | `--card` is added by step V; `--seeds`, `--keys` and `--network` exist ✓ |
| §3.1 D1's and §3.5's measured commands | flags | omit `--network testnet` (N-2); the TRACE row legs carry it |
| §5 preamble and §6 stop-and-ask | text | nothing to run; §6 item 7 agrees with step 0's count |
| §7 counts | compared | current for rows; stale for edit counts (M-3) |

Rows that pin only text: none in this slice. The slice prints no row; its rows sit in s4-6 and edits-r.

## Important

### I-1 [r2-fold a3914662, Opus high; the text is pre-r2] r2 M-9's fourth `--room` text, `NO_REPLACE`, still fails as printed, while §3.3 and FOLLOWUPS record r2 M-9 as handled

- **Where:**
  - PLAN:607, the §3.3 row;
  - FOLLOWUPS `mr-fold-j1-spec-r2-deferred-minors` M-9 (annotated by a3914662);
  - SPEC:20600-20603;
  - `chain_text::NO_REPLACE` (PLAN:14310);
  - TRACE:6316, `fj1_succ_no_replace_refused`.
- **What is wrong:** r2 M-9 lists four texts: "Q6's remedy, the carry-over flags remedy, AT84 and AT74's".
  - The fold fixed the carry-over remedy and AT84, and kept AT74 as Minor.
  - It says nothing about the first text, Q6's no-replace refusal, which still reads "… or `--room` and `--shapes <file>` for a room successor (a full move)".
  - Owner ruling R4 reads "the `--room` texts are fixed like AT84", so this text falls under it and was missed.
- **Failure, followed literally:**
  1. A holder types `mr create --supersedes "<N>" --no-other-addenda …` with no `--replace` and gets `NO_REPLACE`, exit 2.
  2. They add `--room --shapes N.shapes` as the text says.
  3. Measured on this worktree's `target/debug/mr`: "error: a value is required for '--room <n>' but none was supplied", exit 2.
  - This is the class that r1 front I-3 and r2 front I-1 graded Important.
  - Likelihood test: condition (2) fails, because a printed remedy fails as printed. Reaching it takes one plausible condition: a carry-over successor typed without `--replace`.
  - The TRACE row runs a hand-written R command ("each remedy run (S's command; R's command)"), not the printed text.
- **Fix (exact text; plan-owned spec edit, owner ruling as R4):**
  - SPEC:20601-20603 and `NO_REPLACE` should read: "`--supersedes` without `--room` replaces seats: give `--replace @<i>` for each seat to replace, or `--room 16 --shapes <file>` for a room successor (a full move; <file> every shape you keep, in card seats)".
  - TRACE:6316 "contains" text the same, and its second remedy should read: "run as printed: S's command without `--replace`, plus `--room 16 --shapes` N's shapes file and its keys at round 1's paths (R's command): exit 0".
  - The quote column's prefix is unchanged, so no allowlist entry is needed.
  - Add "and `NO_REPLACE`" to the §3.3 row at PLAN:607 and to the r2 M-9 annotation.
  - Under the LAST-round rule this becomes a stop-and-ask item before step S. If the owner keeps the text, file must-decide `mr-fold-j1-room-remedies-valueless` and have the TRACE row name its adapted run.

### I-2 [pre-r2 author text; re-grade of deferred minor s7-8 M-2, filed in 084a68e4] X5.4's retired branch: a literal build panics at GREEN X

- **Where:** PLAN:6437 (step X, X5.4). `fills` is defined at PLAN:6385 and indexes `c.seat_letters[i]`.
- **Failure:**
  - The live branch lists `i < m_c` before `fills(c, i, g)`. The retired branch lists `ch.is_retired(c)`, then `fills(c, i, g)`, then the shape test, with no bound.
  - Row `fj1_at12_replaced_one_line_per_retired_card` (N is retired with m 3; seat @3 comes from A) reaches i = 3 on c = N. Evaluating the conditions in the listed order indexes past the end and panics (exit 101) at the step gate.
  - This happens on every build, with no unusual condition, so the likelihood test fails. The order of the checks is left to the implementer, which makes it an implementer-must-decide gap. r2 graded it Minor; it is Important.
- **Fix:** PLAN:6437 should read "`ch.is_retired(c)`, `i < m_c`, `fills(c, i, g)` and some shape of `c` using `i`, tested in that order (`fills` indexes `seat_letters[i]`)". Being the last round, this is a stop-and-ask item for GREEN X unless it is folded with a Critical.

## Minor
- M-1 [r2-fold] `carry_over_flag`'s "in its place" covers only the first flag it names; a carry-over typed with several such flags (e.g. `--slots f --epochs 2`, copied from the first card's command) meets clap's `--shapes` conflict on the next one. Fails closed, every step named; the R4 wording is owner-approved; if it is reopened: "drop it and every other shape or field flag, or …".
- M-2 [r2-fold] The R4 texts leave out AT84's "keys at the new round's paths". A literal follow with the old keys meets ROOM_LINE plus AT76, and on a card without the path convention ROOM_LINE's "drop `--room` and `--shapes`" leads back to `no_path_convention`. Fails closed; AT76 gives the exact paths.
- M-3 [r2-fold omission] §7 records no r2, S2, S2b or pre-r3 gate. Its latest counts (R 43, H 8) differ from the gate's (R 44, H 9), and its not-covered list lacks the S2/S2b legs.

## Nit
- N-1 [r2-fold] X2R O-4's "Built in" column (line 150) still says "R (TRACE)" though it closes at P because K and P build it; (20) got "A, K, P".
- N-2 [pre-r2] §3.1 D1 (line 184) and §3.5 (lines 704-707) show measured commands without `--network testnet` (the default is main).
- N-3 [r2-fold] Line 608, "not a deferred minor", sits in §3.3's deferred-minor table.

## Deferred minors re-graded (check 5)
- spec-r1 M-9 (annotation correct); spec-r2 M-9 becomes I-1; plan-r1 s4-6 M-6 and s7-8 M-7 are correctly closed (settled R3, R6). The owning-phase edits on five entries are consistent.
- `mr-fold-j1-card-given-twice` (new) stays deferred-minor.
- 084a68e4's 39 lines: s7-8 M-2 becomes I-2. The rest stay Minor or Nit:
  - s4-6 M-4 = edits-r M-1: the plan never says to pass `<HN base>` to `create_output`, and a duplicate flag is clap's exit 2 in a test;
  - s11-13 M-1: §1 binds every cargo command to the PATH;
  - s11-13 M-2 fails closed;
  - s7-8 M-3: a missing advisory line, with two conditions;
  - every other line fails closed or does not compile and is trivial to fix.

## Fold accounting
- I-1 and M-1 to M-3 and N-1 and N-3 come from a3914662 or its minors commit 084a68e4 (Opus high).
- I-2 and N-2 are pre-r2 text.
- The S2 and S2b folds produced 0 findings in this slice.

Outside-slice Criticals: none.

Design concern (ungraded): ROOM_LINE's "drop `--room`" is wrong advice on a card without the path convention.

0 C / 2 I / 3 M / 3 N
