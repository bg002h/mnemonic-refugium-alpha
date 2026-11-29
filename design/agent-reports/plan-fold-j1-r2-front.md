r2-front: 0C/2I/2M/4N

# J1 build plan review r2, slice `front`

Reviewer: Opus, independent. Plan `design/PLAN_build_fold-j1.md` at
`0cd8c953` (branch `plan/fold-j1`). Slice: lines 1-1205 (§1-§4, Q1-Q17,
the row table, Step 0), 9233-9390 (§6, §7), 16049-16084 (§8.5). This
slice also owns every count and count site, the PR's TRACE and FOLLOWUPS
diff (`53113fef..0cd8c953`), and the full deferred-minors re-grade
(check 5).

Origin tags: [author] a3897a77/e35a06a9; [fold-Q1-15] eba86fb9;
[fold-Q16-17] ef86f8ab; [r1-fold] 587108a9 (and aea9c1f7, its FOLLOWUPS
commit); [r1-stops-fold] 6369afdb; [pre-existing] master 53113fef. Every
fold was authored on Opus at high effort.

**Fold accounting.** Of this report's 0C/2I/2M/4N:
- From the previous round's fix commits: I-2 (587108a9), M-1 (587108a9),
  M-2 (aea9c1f7 and 6369afdb), N-1 (587108a9), N-2 (6369afdb). That is
  1 I, 2 M and 2 N.
- I-1 is pre-existing spec text. It became gradable because 587108a9
  fixed one of its deferred minor's four texts (AT84) and recorded the
  whole minor as fixed.
- N-3 and N-4 are [author].

## What I ran

All runs were in the scratch worktree `/scratch/code/shibboleth/scratch-j1-r2-front`, off `0cd8c953`, which I have since removed.

- **Step 0.** The spec grep printed `3`, the FOLLOWUPS grep `1` and the ANSWERED count `17`. Every Q1-Q17 marker has its ANSWERED line. `clippy 0.1.85 (4d91de4e48 2025-02-17)` and `mk 0.13.0` match. `origin/master` is still `53113fef`, and the toolkit's `origin/master` is still `68a4de1e`. Neither `build/fold-j1` nor `../mr-fold-j1-build` exists yet.
- **§2 check:** `37 True`.
- **§4.2 filter per step:** W 17/17, C 3/20, A 20/40, S 40/80, H 23/103, V 31/134, X 42/176, K 8/184, P 10/194.
- **Step 1.1-1.6 in order.** The output was:
  - L: `applied 1`.
  - The Header script: the exact 17-path list, `total 20`.
  - D 31, R 44, E 8, U 1.
  - The identity script: `(6 cards)`, and `--check` matches.
  - The 1.6 script: old Total `3054`, new `3248`, with the paragraph as written. The FJ1 grep printed `194`.
- **TRACE after step 1:**
  - 194 FJ1 rows, with no duplicates.
  - Kinds: O 73, P 66, A 25, F 12, D 11, W 5, V 2. This equals 1.6's `add`.
  - The 194 names in §4.3 are exactly TRACE's FJ1 rows (set compare, both differences empty).
  - Against the base's 187 rows, the seven new rows are Q1's, X2R O-4's, R52, R53, R56, R57 and R58. That matches the paragraph's "192 … five of them added by the J1 plan … the X2R O-4 row and Q1's".
  - `trace-quote-check`: `0 new, 194 allowlisted; 0 stale`.
- **Row fns after step 1:**
  - The plan writes 31: `fj1_wire` 16, `fj1_chain` 3, `fj1_proc` 9, and `fj1_guard` 3 (two rows plus the ignored capture test).
  - The six implementer files hold 164 rows (read 54, succ 39, add 34, hot 23, kits 9, gate 5).
  - So 1.7's count is `195`, and step 11's `N0 + 194` and `S0 + 1` hold.
  - `all.rs` lists every new file.
- **D1's one-card measurement** (my probe test in `fj1_kits.rs`, on HN from `fj1_common::hn()`), which reproduced:
  - `mr verify <HN> --network testnet --seeds "<B words>" "<D words>" --keys <B0r0> <D1r0> <X0rec>` exits 0 with "seat @2: confirmed by record 3".
  - With seed B's record at m/270028'/1'/2' in place of `<X0rec>`, it exits 1 with "mr: seat @2: seed 1 derives its key, but its master fingerprint is 8d8cd58a, not the 4dd82b15 declared for it: …".
- **Count sites, by grep:**
  - Plan: §4.1 (193 plus Q1's = 194), 1.3 (`44`), 1.6 (`194`, 3054 → 3248), 1.7 (`195`), the RED message (194), step 11 (`N0 + 194`, `10 194`, `194 tests run`), and §7 (W 17 … P 10, 194, 3,248). All agree.
  - Every step's "applied N edit(s)" line matches its edit headings: L1 D31 R44 E8 U1 W31 C10 A18 S1 H9 V16 K4 P15 B43 M2 T13. Step X has none.
  - FOLLOWUPS: "84 lines, 88 items" and "four filed once" agree (21+8+10+15+10+9+11).
  - Stale count sites: N-2 (FOLLOWUPS) and the deferred s7-8 M-10 (step 8's "Rows homed here: 39"; X has 42).

## Important

### I-1 [pre-existing spec text; its deferred minor was marked fixed by r1-fold 587108a9 though only one of its four texts was fixed] Two more `--room` remedies fail as printed, as AT84's did

- **Location:**
  - SPEC:20564-20566, `chain_text::no_path_convention` (PLAN:14049-14053): "card <d> has no path convention: its successor is a full move, every seat at a new round; give `--room` (16 keeps the default room)".
  - SPEC:20624-20626, `chain_text::carry_over_flag` (PLAN:14058-14064): "`<flag>`: a carry-over successor takes its shapes and fields from the cards it absorbs; give `--room` and `--shapes` for a room successor (a full move)".
  - The plan's §3.3 row "r1 M-9, r2 M-9" (PLAN:606) says the minor is "fixed in this PR's spec text".
  - FOLLOWUPS `mr-fold-j1-spec-r2-deferred-minors` M-9 lists four texts: "Q6's remedy, the carry-over flags remedy, AT84 and AT74's". Its sibling, r1 M-9, names the "give `--room` (16 keeps the default room)" text as well as AT84's.
  - The r1 fold fixed AT84 only. Both FOLLOWUPS lines are unchanged, and both are still `deferred-minor`.
- **Failure:** this is the same chain that made plan review r1 front I-3 Important, and the owner fixed I-3 for AT84 (ruling R3). Followed literally:
  1. `--room` with no value is clap's "a value is required for '--room <n>'", exit 2 (`room: Option<u16>`, create.rs:79-80).
  2. `--room 16` without `--shapes` gets `ROOM_WITHOUT_SHAPES`, exit 2.
  3. For `carry_over_flag`, adding `--shapes` while keeping the `--slots`/`--epochs`/`--preset` flag the text names is a clap conflict, since `--shapes` `conflicts_with_all` them (create.rs:75).
  4. TRACE `fj1_succ_no_path_convention_then_runs` runs a hand-adapted command ("run as it says with `--room 16 --shapes` U's template …"), not the printed text.
- **Likelihood test:** the run fails closed at each hop. But condition (2) fails: printed remedies fail as printed. Condition (3) fails too:
  - The no-convention text needs one condition, a successor of a card without the path convention (any `upgrade`-made BIP-48 kit, a journey card), made as a carry-over.
  - The flags text needs one choice, a shape flag on a carry-over.
  
  That is the grade I-3 got.
- **Fix (exact text; plan-owned spec edit as for AT84, owner ruling needed):**
  - SPEC:20565-20566 and `no_path_convention`: "give `--room 16 --shapes <file>` (<file> every shape you keep, in card seats; 16 keeps the default room)".
  - SPEC:20625-20626 and `carry_over_flag`: "drop it, or give `--room 16 --shapes <file>` in its place for a room successor (a full move; <file> every shape you keep, in card seats)".
  - Then make `fj1_succ_no_path_convention_then_runs` read "run as printed (<file> U's template …)" and give `fj1_succ_carry_over_shape_flags_usage` a leg that runs the remedy.
  - Correct §3.3's row to "AT84 fixed by this PR; the no-convention and carry-over-flags texts fixed by …".
  - Annotate r1 M-9 and r2 M-9 in FOLLOWUPS.
  - If the owner keeps the frozen text, file a spec must-decide `mr-fold-j1-room-remedies-valueless` (the AT81/AT53 precedent). In that case, change §3.3's row to "AT84's half fixed; the no-convention and carry-over-flags halves filed as must-decide", and make the TRACE row name its adapted run.

### I-2 [r1-fold 587108a9] R51 says "each remedy run as printed" while step H's cell adapts two of the three remedies

This re-grades deferred s4-6 M-6.

- **Location:**
  - Edit R51's WITH (PLAN:13613): "…; each remedy run as printed (the third with <file> HN's shapes file and the kept seats' keys at round 1's paths): exit 0". 587108a9 wrote "as printed" there.
  - Step H's cell (PLAN:5017), legs (a) and (c).
  - §3.3 row (PLAN:606): "step H's leg (c) run it as printed".
- **Failure:**
  - **Leg (a).** The row's first command gives `@2=<X0rec>`. AT84's first remedy is "add `--replace @2` for a new child …". Run as printed, `@2=<X0rec>` stays, and the new child's derived key refuses it with today's "… drop its `--keys`" (create.rs:2682), exit 1. The cell drops `@2=<X0rec>` ("author choice").
  - **Leg (c).** R51 says "the kept seats' keys at round 1's paths". On a room successor every seat is kept (S-3 item 3), @2 included, so @2 takes X0's record at m/270028'/1'/34'. The cell instead drops `@2=`.
  - So the row text and the cell disagree on two legs. §4.1 says a row that "cannot be written as its text says" is a stop-and-ask, so the build stops at GREEN H. On leg (a), the remedy AT84 prints also fails as printed. By the I-3 precedent that is Important: the run fails closed, but condition (2) fails, and condition (3) fails because the row's own base command gives `@2=`.
- **Fix (pick one, then align the cell):**
  1. **Recommended, a plan-owned spec edit, as AT84's third remedy got.** AT84's first remedy reads "add `--replace @<h>` for a new child, with no `--keys` value at @<h> (always, when the hot device was lost or stolen), giving every card …". The same change goes in `chain_text::at84` and R51's quoted text. Then R51 reads "each remedy run as printed (the first without `@2=`, the third with <file> HN's shapes file, every seat's key at round 1's path, @2's being X0's record at m/270028'/1'/34')", and the cell's leg (c) gives `@2=` X0's record at round 1's path in place of dropping it. Alternatively, R51 names (c)'s `@2=` as dropped, if `create` refuses that record (stop and ask the probe).
  2. **Text only.** R51 reads "each remedy run (the first as printed exits 1 with today's "… drop its `--keys`" refusal, and with `@2=` dropped exits 0; the third with <file> HN's shapes file, the cold seats' keys at round 1's paths and no `@2=`): exit 0". The cell's (a) gains the as-printed exit-1 run. This leaves a remedy that fails as printed, so it needs the owner's word.

## Minor

- **M-1 [r1-fold 587108a9].** FOLLOWUPS has no closure note for several minors that §3.3 records as closed:
  - r1 M-9 and r2 M-9, whose AT84 half 587108a9 fixed, as r2 M-7 got its note.
  - r1 M-5, r1 M-6, r2 M-1 and r6 M-1, still unmarked (front r1 M-3's second half, deferred).
  
  Record only, with no wrong output. Fix: a B or M edit adds "AT84's text fixed by the J1 plan PR (owner ruling 2026-10-15)" and the four "closed by" notes.
- **M-2 [r1-fold aea9c1f7, r1-stops-fold 6369afdb].** `mr-fold-j1-plan-r1-deferred-minors` and `mr-fold-j1-plan-r1-stops-deferred-minors` give "the fold J J1 build (its implementer reads them with the plan; a line the build makes moot is closed by its GREEN commit)" as their owning phase. But no step of the plan tells the implementer to read them, and step 11's B edits close none. Under the per-phase burndown rule, both are overdue the moment the build closes. Fix: owning phase "the next J1 plan round, or J2's spec PR", or a step 11 reconciliation edit.

## Nits

- **N-1 [r1-fold].** §3.2 Q6's option paragraph (PLAN:453) still says "No row reaches it". R52 and R58 now do.
- **N-2 [r1-stops-fold, count site].** The closed FOLLOWUPS line s11-13 N-2 says the rows' Expected cell reads `193 tests run: 193 passed`. The cell now reads 194.
- **N-3 [author].** §6 item 4's list of the existing tests a GREEN step may change omits P11 (`m13a_create_guard.rs`, GREEN P) and R24 (`m13a_create_core.rs`).
- **N-4 [author].** §1's "New files" omits `tests/fj1_codec/hand.rs`, `tests/fj1_base/` and `scripts/fold-j1-repin-check.py`. Step 1.1 creates all three.

## Create-input table (commands this slice prints or points to)

| Command | Flags vs the real tool | Result |
|---|---|---|
| Step 0 worktree add, greps, `mk --version`, `plan-edits --step L --check` | run; branch and path free; base unmoved | OK |
| Step 0 baseline `cargo nextest run --locked` (`MR_REQUIRE_TOOLS=1`) | machine-checked by the gate | not re-run |
| 1.1-1.6 commands | run | as Expected |
| 1.3 `--step "$Q1"` | `$Q1` unset in the block (s1-3 N-1, deferred) | Nit, unchanged |
| §2 item check, §4.2 filter | run | `37 True`; counts match |
| D1 `mr verify <HN> … --keys <B0r0> <D1r0> <X0rec>` (and B's record) | run | exit 0 / exit 1, texts as quoted |
| Q1 row (U1) `mr verify <AH> --card <HN> --network testnet --seeds … --keys <plate> <values>` | `--card` new (V); the rest exist | OK; not runnable before X |
| Q5 remedy, `addendum_key_unused` "drop `@{i}=`" | front r1 M-6 (deferred) | Minor, unchanged |
| Q8 remedy, `--replace @<h>` added to a `--room` run | `replace` requires only `supersedes`; no usage check | OK |
| Q17 remedy (drop the four record flags, add seed <P>) | the three `requires = "hot_record"` | OK |
| AT84 remedy (a) | keeps `@2=` → "drop its `--keys`" | **fails as printed (I-2)** |
| AT84 remedy (c) `--room 16 --shapes <file>` | both take values | OK (I-2 covers its keys clause) |
| `no_path_convention`'s "give `--room`" and `carry_over_flag`'s "give `--room` and `--shapes`" | value missing; `--shapes` conflicts with the named flag | **fail as printed (I-1)** |

## Case tables

- **Q6 = C and STOP 3 (AT17 "the hot seat's new child"; §3.2 vs step H items 4, 4b and 5, R52, R58):**
  - Seatless parent, all 16 named, no `--hot-child`: AT17 alone, list A … P (R52 leg 1).
  - The same with a source given: the same line (R52 leg 2).
  - Parent at a seat, last fresh letter the run's own: AT17, list of the 15 card letters (R58).
  - Seatless parent, `--hot-child` naming a used letter, the run taking the last letter: item 4 prints AT15 with an empty list. This is the known STOP 2 gap, owned by s4-6.
  - Every other cell is decided.
- **Q8/Q17 (a kept child the predecessor cannot confirm):**
  - Seed route: H2b's text, and its remedy runs (R53).
  - Record route: H11's text before check (d) asks `--hot-key`, and its remedy runs (R53).
  - The card has a key at its hot seat: confirmed by record, as today.
  - The card has fingerprints: confirmed (R55).
  - All cells are decided.
- **Q15, Q16, Q1, Q5:** as in r1. No r1 fold changed them.

## Run what you print

- **D1:** ran (above).
- **Q1's row:** runs hand-written `verify` commands at X. It cannot run before `--addendum-to`.
- **Rows this slice points to that run a printed remedy:**
  - R51 runs two adapted remedies (I-2).
  - `fj1_succ_no_path_convention_then_runs` runs an adapted one (I-1).
  - R53, R52 and R58 run their printed text as written.
- **Text-only pins:** none in this slice.

## Deferred minors re-graded (check 5)

**Touched by the r1 folds:**

| Minor | Touched text | Grade now |
|---|---|---|
| spec r1 M-9 / r2 M-9 (`--room` without its value in four remedies) | AT84 rewritten (587108a9) | **Important for the two untouched remedies (I-1)**; AT74's "(`--supersedes … --room`)" stays Minor (an ellipsis shape, not a command) |
| plan r1 s4-6 M-6 (AT84 remedy (a) keeps `@2=`) | R51 now "as printed" (587108a9) | **Important (I-2)** |
| spec r1 M-2; decided-gaps Q6 line | rewritten twice (Q6 = C, STOP 3) | Minor, decided; text consistent with item 4b |
| plan r1 front M-2 (§7's 11 failures unnamed) | §7 rewritten (6369afdb) | Minor |
| front M-3 (§3.3 omissions, FOLLOWUPS unmarked) | §3.3 rows added | Minor (see M-1) |
| front M-9 (1.6 not idempotent) | 1.6 counts changed | Minor (Expected's `3054` catches a re-run) |
| front N-1, N-3, N-7 | §4.1 count, RED message, Q6 line | Nit |
| s1-3 M-1 (no `MR_REQUIRE_TOOLS=1` in steps 2 and 3) | rustdoc lines inserted next to it | Minor (the §5 preamble exports it) |
| s4-6 M-1 (step 8 must know a new seat's letter) | A-2 item 7 rewritten (6369afdb) | Minor |
| s4-6 M-2 (`card::round_of` is `pub(crate)`, called from mr-cli) | S-2 nearby | Minor (a compile error stops the build) |
| s4-6 M-5 ("stop and ask if A's helper takes no base") | extended by R58's cell (6369afdb: "step A's helper … with HN as its base") | Minor (fails closed in process; both chains' commands are given in full) |
| s4-6 N-2 (R22's "N0") | R22 gained STOP 2 legs, still "N0" | Nit (the cell says read N0 as NP) |
| s4-6 N-4, s9-10 M-1/M-4/N-2, s11-13 M-3…M-7, edits-r M-2/M-3/N-4 | regions edited, the defect unchanged (re-read) | as filed (step 12's `make audit` also catches s11-13 M-3) |
| STOPs M-1, M-2 | new | Minor (both fail closed) |
| design-r6 S-2 (AT16's list counts the run's own letters as free) | *When no letter is fresh* edited (6369afdb) | Nit: the plan's `free` and the new spec clause decide it; mark it decided |

**Unchanged text (re-read):** the remaining 84-line items stay as filed. The latent-Important candidates I re-read in full (front M-5, M-6, M-7, M-8; s7-8 M-8; edits-r M-4) are each still fail-closed with no printed command failing.

## Design notes (ungraded)

- Under STOP 3's O2 case (R58), AT17 says "no letter is free" while listing 15 letters. The 16th is the run's own new seed, which the text never says.
- r1's note on `fp_mistyped_text` is still unfiled. A parent's record at a hot seat gets "re-mint the card and plates with fingerprint 8d8cd58a" (reproduced above). Followed, `create` refuses the re-mint ("drop its `--keys`"), so no wrong card results.

0 / 2 / 2 / 4
