r2-fold: 0C/0I/2M/1N

# J2 build plan r2: review of the r1 fold (f1ff3e50..53f4dffc)

Reviewer: independent adversarial (Opus, high); did not write the fold.
Scope: the fold only (owner, 2026-10-16). Probe tree
`/scratch/code/shibboleth/scratch-j2-r2` = `53f4dffc` + D, R, E, capture,
C, F, A, N, K, P applied by `plan-edits.py` (all counts as printed:
D 9, R 37, E 12, C 15, F 43, A 2, N 18, K 13, P 20); `fj2_at21_*` 12/12
pass at P. The tree is removed.

## Progress
Done: r1 Importants, fold diff, create-input table, case table, mutation
probes, advice lens, re-grade.

## Verdict per r1 Important

| r1 I | Status | Evidence |
|---|---|---|
| front I1 (option (1) refused as printed when AT18 would refuse) | **resolved** | Spec Q1: *Eight shapes* drops option (1); new *No room* bullet covers both forms and the corner, which takes ruling (a) with AT18's words "no room for this addendum"; Q19 updates step 7. Code C (`At21In.no_room`, `open`), A1 (`s7.at21(&root_made, no_room)`), A2 (`return self.at18(first, root_made)` in the *No seat* branch). Rows: `fj2_at21_eight_shapes` (new legs), `fj2_at21_no_room_slots`, `fj2_at21_no_room_no_seat`. Probes below: every cell prints its decided text, and no cell prints option (1) when AT18 would refuse. |
| CF I1 (step 3 checker `step-FAIL` on a correct F) | **resolved** | The regex is now `` `(f[a-z0-9_]+)` `` and every failure keeps its last `::` part. I diffed all six GREEN gate blocks by script: they are identical apart from the letter, and K adds only its exact-name run. |
| AN I1 (step 5 has no checker, doctest or quote check) | **resolved** | Step 5 prints the full block with `S=N`, and its Expected line names `doctest exit 0`, `trace-quote exit 0` and `step-ok`. |
| KP I1 (step 7 leaves the checker and commit to the implementer) | **resolved** | Step 7 prints the full block with `S=P`, the Expected line `4010 tests run: 4010 passed, 35 skipped`, and an explicit `git add -A crates scripts design` / status check / `git commit` block, the same shape as C to K. |
| tail I1 (manual keeps fold I's old heir plate check) | **resolved** | T18's old text is byte-for-byte the block at toolkit `fc420d11` (45-mr.md:5691-5693, the only `BAG_MK1_PLATES` there). Its new text equals `error::heir_plate_check_chain(name, net, set_id, &[])` after C5, with the manual's `<set id>` for `{set_id}`. `mr verify --help` at P has `--network`, `--set-id`, `--seeds`, a multi-value `--keys` and `--card`. Step 9 Expected, `manual-msg.txt` and the PR body's **After** all name it. |

## Create-input table (commands the fold adds or changes)

| Command | Flags vs the real CLI at the step that adds it | Result |
|---|---|---|
| AT21 *No room*, room form (RB8A, RB0A) | Same command as option (2): `--supersedes … --root-letters --room 16 --root - --root-first-card --seat-map …`; F's T25/T16 met; `--room` conflicts only with `--addendum-to` | Filled run exits 0 (rows, from A) |
| AT21 *No room*, *Without `--root-letters`* (RBAn on RB8) | Prints no command, only "run this command again with `--root-letters`" | Probe B: the opener and the Without text, exactly; rerunning with `--root-letters B` is `fj2_at21_eight_shapes` |
| AT18 in place of AT21, 8-shapes (RS2A8c) | Line 4: `--supersedes … --no-other-addenda --network testnet --root-letters B,D --room 16 --keys @2=KEY --word1 @2=WORD1 --shapes <file> …`, with no `--root`, so no root check fires | The row runs it: exit 1 with the `--hot-cold-seed` refusal, then exit 0 with the flag |
| AT18 in place of AT21, slots form (probe A: RN `--room 0`, RS2, RS2A with gina a co-signer and `--root -`) | Same line 4, slots `<file>` clause | stderr byte-equal to the run without `--root -` (`EQUAL true`) |
| The rows' old option (1) legs (RBA without `--root -` on RB8 and RB0) | `drop_flag` matches `--root` exactly; `--root-letters` alone is allowed on a later card | exit 1, AT18's sentence (rows) |
| T18's manual line `mr verify MR1_CARD --network <net> --set-id <set id> --seeds "…_PLATE" --keys "…_PLATE_1" "…_PLATE_2"` | Every flag exists at P; `--keys` takes several values | Matches the codec's string |
| GREEN run blocks C to P, step 7 commit block | Uniform by script diff; `grep -v` exits 1 when nothing is unexpected, so `unexpected: 1` | The fold's gate ran them verbatim (settled) |

## Case table: AT21 / AT18 precedence (code A2 + C, spec *No room*)

Here "NoSeat" means the run was given `--root-letters`, <seats> is empty
and no added seat is one the root fills. AT17 (*No fresh letter at all*)
comes before every cell (see N1).

| Room state | `--root-letters`, option (2) prints | `--root-letters`, NoSeat | no `--root-letters` |
|---|---|---|---|
| 8 shapes in the chain | "…, and this set's chain has no room for this addendum. A new root for the whole set: a room successor (a full move) …", with the 8-shapes `<file>` clause (RB8A, pinned) | AT18 whole, 8-shapes form (RS2A8c, pinned) | The opener, then the Without form (probe B) |
| shapes + added > 8 | Same as 8 shapes (`eight_shapes = chain_shapes + specs.len() > 8`) | Same as 8 shapes | Same as 8 shapes |
| no slots (`need > room`) | The opener, then the room form with the usual `<file>` clause (RB0A, pinned) | AT18 whole, slots form (probe A; **unpinned**, M1) | The opener, then the Without form |
| room | Full AT21, options (1) and (2) (unchanged) | Option (1), then ". A new root would make no seed here: …" (unchanged) | Option (1), then the Without form (unchanged) |

*Letters short* with no room is the opener + `lead(seats)` + AT17. *Hot
seat not in <seats>* is the opener + AT18's hot line + the room form. I
checked both by reading the code. The `open` refactor is
byte-equivalent for the room cases (the 12 unchanged `fj2_at21_*` rows
pass).

## Mutation (each one reverted after its run; filter `fj2_at21_|fj2_at18_|fj1_add_`, 47 tests)

| Mutation | Fails |
|---|---|
| C: `if x.no_room` → `if false` (opener never used) | `eight_shapes`, `no_room_slots` |
| A2: corner `return self.at18` removed (and C's `debug_assert` removed) | `no_room_no_seat` |
| A2: corner removed, `debug_assert` kept | `no_room_no_seat` (it panics) |
| A2: `no_room: no_room.is_some()` → `false` | `eight_shapes`, `no_room_slots` |
| A1: the slots form not passed to `at21` (`no_room.filter(EightShapes)`) | `no_room_slots` |
| A2: corner taken only for `EightShapes` | **none: survives (M1)** |
| A2: AT18 returned whenever `no_room` (corner test skipped) | `eight_shapes`, `no_room_slots` |

## Advice lens / run what you print

- AT21 *No room* (room form): followed literally, the successor runs
  (rows). It names no addendum, so nothing is refused as printed: front
  I1 is closed.
- AT18 in place of AT21: line 4 runs once the consent flag is added
  (row), and the slots form matches the bare run (probe A). The AT18
  text tells the user to drop nothing: line 4 is a whole new command.
- The *No room* Without form in the corner: M2.

## Findings

- **M1** [fold 4c3c9b55] The corner rule's slots form ("*No room*,
  either form" with *No seat for a new root*) has no row: the A2
  mutation that takes the corner only for `EightShapes` passes all 47
  tests. The code is right (probe A: AT18's slots form, byte-equal to
  the bare run). If it regressed, a debug build panics on C's
  `debug_assert`, and a release build prints option (1), which AT18
  then refuses. Cheap fix: a leg in `fj2_at21_no_room_no_seat`. Use RN
  made with `--room 0`, then RS2 on it, then RS2A with
  `gina=cosigner:G` and `--root -`. Expect exit 1, with stderr equal to
  the same run without `--root -`, which begins "mr: no room for this
  addendum: its shapes need 1 slots and this set has 0 left.".
- **M2** [fold 4c3c9b55] The *No room* Without form ends "and it prints
  that successor's command". In the corner set (probe C: RS2A8c without
  `--root-letters`), the rerun prints AT18, a room successor with no new
  root. This fails closed, and AT18's command runs. It needs four
  conditions: no `--root-letters`, every root-made seat retired, only
  co-signer or unlisted added seats, and no room. The pre-fold form had
  the same gap (the rerun gave option (1) alone).
- **N1** [fold 4c3c9b55] Spec §5e *AT21* has two "in place of AT21"
  rules, *No fresh letter at all* (AT17) and *No room* (AT18), and does
  not say which wins when both hold. Step 7 (Q19) lists AT17 first, and
  `Step7::at21` checks AT17 first. Both fail closed.

Re-grade of deferred minors in text the fold touched: CF M1 is closed by
the uniform blocks. AN M1 (step 5's stale `aec6b2a7` author count, still
in the rewritten paragraph) and CF N3 (step 3's author counts) stay
Minor and Nit: the checker, not those counts, decides the step. None of
the others' text changed. None is now C or I.

Fold accounting: 3 findings (0 C / 0 I / 2 M / 1 N), all from the fold
(`4c3c9b55`, front I1). The fold was authored by Opus at high effort. The
four other folded Importants (`421a75f0`, `81dd3981`, `1493b13d`) raised
none.
