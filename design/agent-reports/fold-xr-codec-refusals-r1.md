# Fold of review r1 and the architect's C-1 ruling into FIX_xr_codec_refusals (mr `fix/xr-codec-refusals`)

Inputs: coordinator `agent-reports/review-fix-xr-codec-refusals-r1.md` (1C/2I/3M/4N) and
`agent-reports/architect-xr-codec-refusals-c1.md`. Files changed by the fold:
`design/FIX_xr_codec_refusals.md` and `scripts/xr-codec-refusals-fix-gate.sh`. No production code is
committed. Line numbers below are in the folded document. Logs: `/scratch/cache/xr-codec-refusals-fold-logs/`
(merge, merge-gate, gate1/ and gate-*.log, scratch-suite.log, scratch-clippy.log, state-*.log).

## Step 0: base
`merge-master.sh` merged origin/master e5f1e816c69ce3460037918294f4d2d55fb901ab (merge commit 081856c1,
no conflicts; master's step changed tests, TRACE, FOLLOWUPS and trace-runs-rows only, no source or spec
line moved). My own `timeout 590` killed the script's embedded gate (exit 124) after the merge commit,
so I reran the repo gate on 081856c1 by hand:
`PASS toolchain 1.85.0 / fmt / clippy / nextest 4558 tests run, 4558 passed (12 slow), 34 skipped / doc / vendor / trace`,
`SKIP mutation` (as the script does for a merge that changes no branch code). Document: base line L16 and
header L10, L22 (N-2), L32 (how to build it).

## Findings
- C-1 (architect's texts win). B-spec clause: the architect's parenthesis, word for word, in the block
  (hunk rewrapped; "whose hot entry names" is left on a short line to keep the rest of the paragraph
  unwrapped) and in section 2.2 (L423-430; (b) stands). B-code: `lost.rs` hunks are
  `arch-lost-over-fix.diff`'s result (no `seed_key` hunk; `fills_when`, `fills`, private `holds`;
  `runner` and `held` call `holds`; gone filter `&& !runner[c].contains(j)`); create.rs hunks
  unchanged; section 2.3 prose L468-. B-tests: `fj3_zero_fp.rs` is `fj3_zero_fp.final.rs` (9 rows; its
  `println!` lines kept as run); prose L591-. B-trace: four new rows (`..._other_seed_not_held`,
  `..._other_seed_keep_path`, `..._same_seed_rerun`, `..._other_seed_held_none`), each quoting a part of
  the new clause. RED section L1416-1500: rows 15-18 added, the second table (L1467-)
  gives the first-FIX state and the three plants. Coverage map L1551-. Section 2.1's "case table": see STOP 1.
- I-2. A-code: the `used` check as the review gives it (block A-code is byte-for-byte the review's
  a-code-plus-used.diff in its `+`/`-` lines; prose L95-). Two rows: `m10a_kit_fp_spelling_wrong_fp_held_entry_refused`
  and `fj1_kits_fp_spelling_addendum_wrong_fp_refused` (A-tests; two A-trace rows quoting the wrong-fingerprint
  clause; RED rows 8 and 9). Narrowed P5 clause: A-spec hunk, section 1.2 (L55-), section 8 item 1 (L1598).
  Section 1.1 (L55) also says the wrong-fingerprint refusal holds beside a hot parent, bundle or `held`
  entry; 1.4 (L168) and 1.5 counts follow.
- I-1. mr#168 has merged: C-trace and Z-followups regenerated against master's file ends (the
  trace-runs-rows line last; the rw-pin entry last in FOLLOWUPS, text unchanged except the N-4 rev). The
  conditional paragraph of section 9 is the plain instruction (L1677); "How to build it" (L32) says the same.
  Z-followups also carries the `xr-s3-m1-lost-fills-fp-row` edit (Status becomes
  `` `resolved -- shipped by this PR` ``; Owed gains ' Row `fj3_zero_fp_lost_two_seeds_one_letter`
  (FIX_xr_codec_refusals B).').
- M-1. FOLLOWUPS entry `hot-parent-own-fp-remedy-text` (deferred-minor, "ownerless (Minor batch)"), the
  review's text.
- M-2. Note in section 2.1 (L413-): the review's facts and the architect's confirmation (the worse-case
  guess in the reach direction); no printed text changes.
- M-3. C-trace: row `pr35_tlv_handout_vec_fully_keyed_signet_handed_out`'s sentence is the review's
  text (hunk with a -/+ pair); described in section 3.5 (L1377).
- N-1. Section 8 item 2 (L1604): the row is in `mr upgrade`'s flag table (`## mr upgrade`, L4421).
- N-2. Header (L22): item C names the card seat where it named the local `@j`, on a card whose shape 0
  has a mapping.
- N-3. The STOP "P5" is renamed "Q1" in section 10 (L1709) and the coverage map; the reviewer's plant
  P5 keeps its name in section 2.4. The Q1 bullet records the review's ruling (resolved, folded).
- N-4. The rw rev cited is `940fe33` in section 1.1 and in the pin entry (also "grep of origin/main").
- Architect M-A. FOLLOWUPS entry `lost-held-none-gone-line-states-fact` (deferred-minor, "ownerless
  (Minor batch)"), the architect's text.

## Gate (all on the new base, each captured once)
Final head (see the return message) carries these lines; stage logs gate1/, gate-apply1.log, gate-rge1.log:
- `apply`: all 12 blocks apply alone and in order; trace-quote-check ok (0 new); trace-runs-check ok;
  `cargo fmt --all --check` ok; `GATE: PASS (apply)`.
- `red green each`: `extracted 12 blocks, 25 RED rows (15 FAIL on the base, 10 PASS)`; 25 red rows
  as the table says, 25 green rows PASS, each-A/B/C rows PASS; `GATE: PASS (red green each)`.
- Self-test `XR_GATE_BREAK=1 ... red`: row 5 `FAIL (want PASS)`, `GATE: FAIL`, as it must (the green
  stage of the self-test was not run).
- Whole suite, every block applied (scratch tree = base + 12 blocks): `4583 tests run: 4583 passed
  (2 slow), 34 skipped` (4558 + 25 new rows). `cargo clippy --locked --workspace --all-targets
  --all-features -- -D warnings` clean; `cargo fmt --all --check` clean.
- No test was killed by a timeout in these runs (the only timeouts were my own `timeout` wrappers on the
  first scratch compile and on the merge script, both rerun without one).

## RED rows: state and failing line (logs state-*.log)
- On the base (rows from the gate's `red` stage; 15 FAIL, 10 PASS). New: row 8 FAIL
  `["alice=creator:A,B,H", "bob=heir:H#deadbeef"] accepted`; row 9 FAIL `no "role alice lists seed
  B#deadbeef, which no seat of this card uses" in:` (base: "no kit holds seed B"); row 18 FAIL
  `no "then make a successor replacing seats @0 and @3\n" in:`; rows 15, 16, 17 PASS.
- First FIX state (A-code `lists` only; state-firstA.log): rows 8 (accepted) and 9 (`left: Some(0)`) RED, row 5 PASS.
- First FIX state (B-code `lost.rs` as at 09934698; state-firstB.log): rows 15, 16, 17 RED,
  `"every shape spends as before" found in:`; the other six `fj3_zero_fp` rows PASS.
- Architect's three plants on the final `lost.rs` (state-plant-*.log): gone filter without
  `&& !runner[c].contains(j)`: rows 15, 16, 17 RED, `no "then make a successor replacing seats @3\n" in:`;
  `held` calling `fills`: rows 15, 16, 17 RED, `"every shape spends as before" found in:`; `runner`
  calling `fills`: the same. Each 6 passed, 3 failed of 9.
- Every row GREEN with every block (gate `green`; and the 18 relevant rows run in the scratch tree).

## Departures and choices
- The review says rows 8 and 9 are "RED on the FIX as written"; the base is also RED for both (the base
  accepts the `held` card, and refuses the addendum with "no kit holds seed B", not the
  wrong-fingerprint text). The table says so (FAIL on the base), not PASS.
- The gate: `XR_GATE_BREAK`'s target text now occurs twice in A-tests (rows 5 and 8); the self-test breaks
  the first (row 5) and asserts two occurrences. Its header gained a non-coverage line for the rows only
  RED on an earlier state or under a plant (the gate has no plant list, so the plants are not added).
- New TRACE rows use type `A` (as the sibling `fj3_zero_fp_lost_*` rows) for the four `lost-or-stolen`
  rows and `P` for the two refusal rows; their quoted pieces and the L numbers are checked by
  `trace-quote-check.py` (0 new).
- N-3's new name "Q1" is my choice (the order to rename gives none); see STOP 3.

## STOPs
1. Section 2.1 has no "case table" (it is prose; the table the review calls "rows 8-12" is section 4's RED
   table). The brief's "section 2.1's case table gains the held-direction and opposite-case rows" has no
   spot, so I left 2.1 as it was apart from the M-2 note; the four rows are in 2.4, section 4, section 5
   and B-trace. If a holder-sees paragraph for the `--held` direction (architect :42-62) is wanted in 2.1,
   its place and wording are the coordinator's.
2. Manual item 3 (section 8): the review's advice lens says "with C-1 folded, item 3 needs the `--held`
   clause too", but gives no text and the brief does not list it. Left unchanged
   ("a declared `00000000` is no fingerprint here"). Wording needed.
3. Q1 (the renamed STOP) is a name I picked; say if another is wanted.

C / I / M / N: 0 / 0 / 2 / 0
