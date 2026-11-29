# Fold r1: FIX_xr_nofp_one_letter (mr-9), judgement fold

Branch `fix/xr-nofp-one-letter`, fold commit `dae45d02` (base 21aaeeb1; master unmoved at 14312c71).
Inputs: coordinator `agent-reports/review-fix-xr-nofp-one-letter-r1.md` (0C/2I/4M/3N) and
`briefs/xr-fix-mr-9-fold-r1.md`. Edited: the FIX document and its gate only. Applied and run in
scratch worktrees under /scratch/cache/fold-xr-nofp-r1/ (w: FIX base + blocks; wm: mr#172 head
499b6fff merged with origin/master 14312c71, FOLLOWUPS conflict taken as ours).

## Rulings

1. I-1 applied. Block A-code: `unshown`/`real` after `let shared_letter`, both lever arms. A-spec:
   the review's old/new hunk at L28369, the same clause inside the existing parenthesis at L28373
   and L29688. Row 21 `fj3_nofp_letter_capacity_lever_withheld` (exit 1, holds "shrink the slot
   table (fewer rows or the `classic` preset)", lacks "`--no-fingerprints`"; then with `--seeds` the
   refusal names the flag again): FAIL on the base for "capacity refusal names the flag".
2. I-2 applied. `SeatNoFingerprintKnownLetterShared(u8)` with the review's text, its `every_error`
   fixture, the `create_letters` check, the A-spec item (the review's sentence, ending `;` as a
   list item). Row 22 `fj3_nofp_letter_no_fp_plate_no_flag_lever`: FAIL on the base for
   `no line "mr: seat 3: no master fingerprint known`. Tests that change: none. The whole suite on
   the applied tree fails only row 23; `m13b_upgrade_vec_unknown_fp` and
   `m10a_seat_unknown_fp_refused` (the two quoting the old sentence) have no second seat of the
   letter and pass unchanged. Toolkit manual: `45-mr.md` at f42e686d has no hit for "no master
   fingerprint known", "pass `--no-fingerprints`" or "chunked capacity": no manual item (stated in
   section 8).
3. M-2 applied. Row 23 `fj3_nofp_letter_remedy_card_lost_shape_one`, marked BUILT in the RED
   table with the reason (not a base-FAIL row: needs mr#172's `lost-or-stolen` fold). To run it only
   in `built`, the gate's row regex takes `BUILT`, `red`/`green` skip such rows, `built` runs them,
   and the extraction line prints the BUILT count. Verified on wm: passes there; on w (no fold) it
   fails with "every shape spends as before".
4. M-4 applied (rustdoc sentence on `LetterNotComparedNoFingerprints`, in the A-code block).
5. M-1, M-3 applied as two `deferred-minor` entries in Z-followups; M-3's Owed says the wording is
   the architect's.
6. N-1, N-3 applied (N-3 in section 2 and in the FOLLOWUPS entry). N-2: a build-notes paragraph in the
   FIX names A-trace and Z-followups as the blocks to re-anchor on mr#172's head.
7. Counts remade by command: 23 RED rows (13 FAIL, 9 PASS, 1 BUILT), TRACE 23 rows, section 1.5,
   1.6, 7, 9 text, coverage map (3 lines added), RED table rows 21-23.

## Gate and runs (logs in /scratch/cache/fold-xr-nofp-r1/)

- `gate.log`: "extracted 5 blocks, 23 RED rows (13 FAIL on the base, 9 PASS, 1 BUILT)"; all five
  blocks apply alone and in order; trace-quote-check, trace-runs-check, fmt ok; red rows 1-22 as
  stated; green rows 1-22 PASS; "GATE: PASS (apply red green)".
- `gate-break.log` (XR_GATE_BREAK=1, `red`): "FAIL red row 8 ... GATE: FAIL".
- Applied tree (w): `cargo fmt --all --check` 0; `cargo clippy --locked --workspace --all-targets -- -D warnings` 0;
  `cargo nextest run --locked --workspace -j 8 --no-fail-fast` (suite.log): "4607 tests run: 4606
  passed, 1 failed, 34 skipped"; the failure is row 23 (expected without the fold).
- wm (merged): fj3_nofp_letter_* and fj3_zero_fp_*: "39 tests run: 39 passed, 4640 skipped" (merged-rows.log).
- Not run: the gate's `built` stage (no build branch); the whole suite and clippy on wm; the
  mutation gate. The gate ran on the WIP commit of the same tree; the commit then added only
  the pasted result lines and one wording fix to section 6 (blocks byte-identical, checked).

## Choices the texts left (a name or a placement; please confirm or rename)

- Row 23's test name `fj3_nofp_letter_remedy_card_lost_shape_one` and the `BUILT` marker plus the
  gate change that carries it: the brief names the command, not the name or the mechanism.
- The slugs `xr-nofp-one-letter-three-seat-pair-order` (M-1) and `xr-nofp-one-letter-zero-reason-wording`
  (M-3), and Tier `v0.1-nice-to-have` (the repo's own form for deferred-minor).
- I-1's "same clause" at L28373 and L29688: placed inside the existing "(§5c)" parenthesis as
  "(§5c; nor is the flag named, ... FIX_xr_nofp_one_letter)", the clause verbatim.
- N-3 in FOLLOWUPS: "or" moved so it reads "an addendum, a carry-over or a room successor with
  `--no-fingerprints`".

## STOP / open

- A fourth site states the same lever exception and was not named by the review: SPEC L33840 (this
  tree, "... `--no-fingerprints` ... when the card is adding a Fingerprints TLV (for `upgrade`, one the
  md1 lacked), unless two of the wallet's seeds share a letter (§5c) (§7, r47 I-1, ..."). Left
  unchanged (the ruling lists only L28368-73 and L29687-88); the coordinator decides whether it takes the clause.
- Line numbers in the review's spec ruling (L28368, L28373, L29687-88) are base numbers and match
  the diff hunks (`-28369`, `-28373`, `-29688`).

C / I / M / N: 0 / 0 / 0 / 0 (a fold: no findings of its own; 1 open question above)

## r1b

Spec site left open by r1 folded: block A-spec hunk at base L33806 (section 9). Commit 8f4eb0e0d54fcdd95097b3313d155dfc5185a3e2.

Gate (apply red green), log /scratch/cache/fold-xr-nofp-r1b/gate.log: 5 blocks apply alone and in order, trace-quote-check, trace-runs-check, fmt ok; red 22 of 22 as stated; green 22 of 22 PASS; GATE: PASS.

~~~text
$ grep -n "unless two of the wallet's seeds" design/SPEC_refugium_mr1.md   # on the applied tree
1781:> Fingerprints TLV the md1 lacked, unless two of the wallet's seeds
1808:> exception reads "unless two of the wallet's seeds share a letter"
28410:  unless two of the wallet's seeds share a letter (§5c; nor is the flag named, in `create` or `upgrade`,
29724:  Fingerprints TLV the md1 lacked, unless two of the wallet's seeds
33843:    lacked), unless two of the wallet's seeds share a letter (§5c; nor is the flag named, in `create` or
~~~

Five hits: L28410, L29724 (clause on the next line) and L33843 carry the clause; L1781 and L1808 are quoted records without it.

## r1c (scoped re-review folded)

Head of the fold commit: c2a8d956a1e2c86e94d60e6e95fb9110db9c6996 (on 65806ede). Folded: M-1 (control row
`fj3_nofp_letter_capacity_lever_kept_distinct_letters`, RED row 24, PASS on the base and fixed; TRACE row; coverage-map
row), M-2 (second option: coverage-map line says `create` only; FOLLOWUPS `xr-nofp-one-letter-upgrade-lever-row`,
`deferred-minor`), M-3 (the gate's printed skip line; `red` fails unless exactly one BUILT row), N-1 (the Runs
transcript is the gate's own lines, marked abridged). Counts re-made: 24 rows = 13 FAIL + 10 PASS + 1 BUILT.

Gate, `bash scripts/xr-nofp-one-letter-fix-gate.sh` (log /scratch/cache/fold-xr-nofp-r1c/gate.log):

~~~text
extracted 5 blocks, 24 RED rows (13 FAIL on the base, 10 PASS, 1 BUILT)
skip red row 23 (BUILT: run by the built stage only)
ok   red row 24 A fj3_nofp_letter_capacity_lever_kept_distinct_letters: PASS (want PASS)
skip green row 23 (BUILT: run by the built stage only)
ok   green row 24 A fj3_nofp_letter_capacity_lever_kept_distinct_letters: PASS (want PASS)
GATE: PASS (apply red green)
~~~

`XR_GATE_BREAK=1 ... red`: `FAIL red row  8 A fj3_nofp_letter_real_fps_differ_unchanged: FAIL (want PASS) -- failed`, `GATE: FAIL`.

Plant (scratch, A-code and A-tests applied, `letters.letters[i] == letters.letters[j] &&` dropped from `unshown`, reverted):
row 24 fails: 7:        FAIL [   1.615s] (1/1) mr-cli::cli_tests fj3_nofp_letter::fj3_nofp_letter_capacity_lever_kept_distinct_letters; panic: no "`--no-fingerprints`" in the refusal (log plant.log).

Not re-run: the 39-test scratch merge with mr#172's head (marked so in section 4) and the whole suite (4607) of section 6.
