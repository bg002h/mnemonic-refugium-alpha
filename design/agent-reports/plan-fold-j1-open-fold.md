# J1 build plan: the J1-PLAN-OPEN fold (Q1 to Q15)

Fold author's report. Branch `plan/fold-j1`, base `670373bc`, fold commit
`eba86fb9`. Inputs: `plan-fold-j1-architect-compare.md` (the merge script),
`plan-fold-j1-architect-opus.md`, `plan-fold-j1-architect-fable.md`,
`plan-fold-j1-horizon-recon.md`, `plan-fold-j1-delta-recon.md`,
`plan-fold-j1-author.md`, and the owner's rulings of 2026-10-15.

**Outcome.** Q1 to Q15 are answered in the plan (15 ANSWERED markers). Two
new questions are open, Q16 and Q17 (§3.6, below): step 0 now expects 17
answered markers, so the build stops at step 0 until Brian answers them.
FJ1 rows 189 → **193**; TRACE Total 3,054 → **3,247**. The gate is green:
every edit block applies in order, everything builds, fmt and codec clippy
are clean, no non-J1 test changes outcome, and the quote check gives 0 new
and 0 stale.

## What changed, per question

| Q | Resolution | Where |
|---|---|---|
| Q1 | A. Fable's four parts: the marker, the §3.2 gate sentence (step 0's count, letter `U`), `$Q1` = `U`, and the FOLLOWUPS disposition. The Status line avoids step 0's grep (count stays 1). | plan §3.2, step 1.3; FOLLOWUPS `mr-fold-j1-addendum-hot-parent-seat` |
| Q2 | A. Marker, and Fable's L32-33 sentence. | plan header, §3.2 |
| Q3 | A, fixture **NT** (Fable's NE renamed). Ruling 3: the horizon is set-wide, so an addendum carries its parent's horizon even when its shapes have no epoch axis, and is exempt from the no-axis refusal. First cards keep the refusal; chain check 7 is unchanged. The plan gets an answer paragraph, edit **A13** (`check_header_flags` skips addenda), A-4 item **10** (on an addendum `create` takes its `horizon` from the parent, so its guardrails use it), fixture **R10**, and rows **R37** (A on NT with A's block unchanged; a `mr decode` leg) and **R38**. Opus's must-decide `mr-fold-j1-addendum-horizon-epoch-axis` is not filed. | spec §3 *Horizon*, the decode order, §5d (two bullets); plan §3.2, step A, §8.3 |
| Q4 | A, extended. Opus's K.5 goes in before the old K.5, which becomes **K.6** ("write K.4 and K.5"). The texts `remint_later_keys` and `remint_letter_seats` are appended to R44. **Change from the script:** Opus's (d) leg goes into **E111**'s WITH text, not a new R block, because E111 replaces the whole `fj1_kit_room_line_at53_at54` row after step R, so an R edit there would break E111's FIND. | plan step K, R44, E111 |
| Q5 | B, exit 1. Opus's A-4 item 2 text; `chain_text::addendum_key_unused` (R41); leg **R54**; the row cell. `m12_fold_usage_error_closed_list` is unchanged. | plan step A |
| Q6 | B. Fable's AT80 bullet, with the compare report's list (every letter A to P). Also Fable's `free_list` doc, the `at80_seatless` doc, row **R52**, the §4.3 and step H table lines, the r1 M-2 notes, and FOLLOWUPS M-2. | plan step H; FOLLOWUPS r1 |
| Q7 | C. **H0** goes right before H1, with "the hot seat excluded"; also the `p_seat` doc, H's r1 M-16 note and FOLLOWUPS M-16. | plan step H; FOLLOWUPS r1 |
| Q8 | A (ruling 2). Opus's premise paragraph, with the "about 1 time in 16" correction. The refusal's remedy is fixed in J1: **H2b** with edits **H7** (`Error::HotOnKeptUnconfirmed`), **H8** (`kept` bound in the `hot_on_plan` loop), **H9** (the arm `Standing::Unconfirmed if kept`) and **H10** (the variant's fixture in `m9_guard_separators_error_display`). The new text is `chain_text::kept_child_unconfirmed`, in R42. Its remedy is the H-K run, `--replace @<h>`, with Q14's `--sibling` sentence; rows `fj1_hot_at85_*` already run `--replace` with `--room`. Fixture **HSP** (R11, Fable's) and row **R53** run the printed command, `fj1_hot_room_keeps_unconfirmed_child_then_runs`. Opus's HS leg is **R55**. Opus's deferred-minor entry is not filed (the ruling fixes the hint in J1); the decision is recorded in `mr-fold-j1-plan-decided-gaps`. | plan §3.2, step H, R11, R42, R53, R55 |
| Q9 | A. Fable's R39/R40 and Opus's plan cells (`kit_values`). | §8.3, steps V, X |
| Q10 | A. Fable's R45 and Opus's step-X cell. | §8.3, step X |
| Q11 | A. The C8 comment, and the new FOLLOWUPS entry `mr-fold-j1-plan-decided-gaps`, its lines edited to the merged picks. Also step C's "(Stop Q11)" → "(Q11 = A)". | step C, FOLLOWUPS |
| Q12 | As stated. Plan L2159's "(Stop Q12)" is replaced, and a gap line added. | step C, FOLLOWUPS |
| Q13 | A. Fable's R46 block with Opus's text, which keeps "exactly". | §8.3 |
| Q14 | A, with AT84. The spec gets Fable's two AT85 FINDs and Opus's AT84 FIND. `at84`, `at85_own` and `at85_below` take `p: char` (R42), and H4 calls them with `P`. **Change from the script:** the compare report wrote `letter_char(P)`, but H4 already defines `P = letter_char(i.entry.parent)`, a `char`, so `letter_char(P)` would not compile. Also R47 to R50 (Fable), **R51** (Opus's AT84 TRACE half), the §3.3 row, the §3.4 answer, H's r2 M-7 note, and FOLLOWUPS r2 M-7 with its Status. | spec AT84, AT85; plan §3.3, §3.4, step H; FOLLOWUPS r2 |
| Q15 | New (ruling 4): one set-wide e_hi for a set with addenda. Spec: §7 *Recovery* (replaces "In this version a set has one card"), §6 *Members beyond the heir's default scan*, and §3 *Shapes*' `export` sentence. Plan §3.5 records the design and the measured values. Codec edits **A14 to A18**: an `Evaluator` field `set_peers` with `with_set_peers` and `set_peers()` (the reorder memo is reset); `guard::e_hi` = the largest of the shape's own e_hi and its peers', capped at the shape's own last valid epoch; `chain::set_key`, `set_shapes`, `set_evaluator`. A-4 item **11** gives `create --addendum-to` its peers; **V8** wires `member`, `address`, `current` and `export` through `chain::set_evaluator`. Rows **R56** `fj1_set_e_hi_export` and **R57** `fj1_set_e_hi_owner_guardrails` (home X) cover the three named cases: NT (Δ 52,560) with AQ (Δ 26,280); N with AE (with an epoch axis); NT with the plain A. | spec §3, §6, §7; plan §3.5, steps A, V, §4.1, §4.3, §8.3 |

Mechanical fixes the merge needed:
- **Whole-row FINDs.** `scripts/plan-edits.py` matches whole lines (each
  block line ends in a newline). So the architects' mid-row TRACE FINDs
  (Fable's R39, R40, R45, R47 to R50; Opus's AT84 and Q13 fragments)
  occurred 0 times when applied. R37 to R40 and R45 to R51 now FIND the
  whole row as step R's earlier edits leave it, and the
  replacement is computed by script. R49 and R50 touch the same row in turn.
- **rustfmt layout.** The new Rust in R10 and R11 and A-4 item 11's
  snippet are now in rustfmt's layout (measured).
- **Q16 dropped.** I first drafted an open question on whether `create
  --addendum-to` should re-sweep the parent, then dropped it. Spec §6
  already tests an epoch past a card's sweep cap when it is handed out
  ("so no epoch is handed out untested"), so a raised set-wide e_hi needs
  no re-sweep. Plan §3.5 says so.

## Counts (each by command)

- `grep -cE '^#### Edit R[0-9]+'` on the plan: **43**. Step 1.3 expects
  "applied 43 edit(s) of step R" (was 24). Step A expects 18 (was 12), step
  H 8 (was 4).
- FJ1 rows after step 1.3, by step 1.6's grep:
  **193**, with kinds D 11, P 65, W 5, O 73, F 12, V 2, A 25 (Python
  `Counter`). So `add = [11, 65, 5, 73, 12, 2, 25]`.
- Step 1.6's script on the fold's TRACE: `| **Total** | | **3247** | 123 |
  1313 | 141 | 718 | 238 | 227 | 487 | — | 14 |` (it asserts the
  columns sum).
- Section rows: 191, plus the X2R O-4 row and Q1's. §4.1 now reads "192
  rows after step 1's edits, plus Q1's row".
- §4.2's homes (the filter's regex over §4.3): W 17, C 3, A 20, S 40, H
  22, V 31, X 42, K 8, P 10 = 193. §4.3 and TRACE name the same 193 rows
  (set difference empty both ways; no duplicates).
- Sites updated: §4.1, step 1.3, the step 1.6 script's `add`, row and
  paragraph, the 1.6 expected line, the 1.7 count (194 = 193 + capture),
  the RED message, the §5 gate table (N0 + 193; `193 tests run`), the J1
  rows line, and §7's TRACE bullet. Q2's historical "188 TRACE rows" (L344)
  is left as written.

## Gate output (scratch worktrees under `/scratch/code/shibboleth/`, removed)

```
== step 0 greps (fold worktree)
3                                  # the hot device's for the hot (expects 3)
1                                  # resolved (branch plan/fold-j1 (expects 1)
15                                 # ANSWERED; step 0 now expects 17: Q16, Q17 open by design
questions 1 to 17 17 ; answered 15 ; open: [16, 17]
§2 check: 37 True
step-0 citation greps: 31 all 1: True
plan-edits: all 1 edit(s) of step L apply (--check: nothing written)
== step 1
plan-edits: applied 1 edit(s) of step L to 1 file(s)
total 20
plan-edits: applied 31 edit(s) of step D to 16 file(s)
plan-edits: applied 43 edit(s) of step R to 11 file(s)
plan-edits: applied 8 edit(s) of step E to 5 file(s)
plan-edits: applied 1 edit(s) of step U to 1 file(s)
fold-j1-identity: wrote crates/mr-codec/tests/vectors/fold_j1_identity.json (6 cards)
new: | **Total** |  | **3247** | 123 | 1313 | 141 | 718 | 238 | 227 | 487 | — | 14 |
193
== GREEN steps
plan-edits: applied 31 edit(s) of step W to 6 file(s)
plan-edits: applied 10 edit(s) of step C to 2 file(s)
plan-edits: applied 18 edit(s) of step A to 8 file(s)
plan-edits: applied 1 edit(s) of step S to 1 file(s)
plan-edits: applied 8 edit(s) of step H to 5 file(s)
plan-edits: applied 16 edit(s) of step V to 10 file(s)
plan-edits: applied 4 edit(s) of step K to 1 file(s)
plan-edits: applied 15 edit(s) of step P to 11 file(s)
pages exit 0
plan-edits: applied 43 edit(s) of step B to 1 file(s)      # placeholder hashes
plan-edits: applied 2 edit(s) of step M to 1 file(s)
4048 rows with a Quote column: 3427 quote spec text, 621 cite none; 192 rows with a quote the spec does not hold (194 pieces: 0 new, 194 allowlisted); 0 stale allowlist entries; 0 unparsed
== build with the fold's prose snippets inserted (A-4 items 10, 11; V8 x4, `cards`/`all` stood in)
build exit 0
0                                  # error lines
0                                  # warnings in fold-touched codec files
rustfmt codec+fixtures exit 0
cargo fmt --check exit 0
clippy mr-codec exit 0             # cargo clippy --locked -p mr-codec --lib -- -D warnings
== non-J1 suite (cargo nextest run --locked --no-fail-fast -E 'not test(/fj1_/)')
     Summary [  78.291s] 3736 tests run: 3725 passed, 11 failed, 64 skipped
differs from the unfolded plan's apply: none     # same 11 failures (golden re-pins, prose steps)
== codec probe on that build
own n0 23 23 n1 0 q0 46 45         # NT shape 0 at tip / tip-180d; NT shape 1; AQ-shaped shape
set n0 46 45 n1 0                  # with set peers
verdict 45 Pass None
verdict 46 Refuse Some("epoch 46 is beyond the heir's default scan: e_hi = 45 at the tip less 180 days (horizon 20 years)")
current own Some("23") set Some("34")   # --lead 30y
hsp strings 1 fps [None, None, None]
== branch gate (fold worktree)
4042 rows with a Quote column: 3421 quote spec text, 621 cite none; 197 rows with a quote the spec does not hold (199 pieces: 0 new, 199 allowlisted); 0 stale allowlist entries; 0 unparsed
OK                                 # test_trace_quote_check.py
OK                                 # test_plan_edits.py
```

The first gate run found one defect of the fold, fixed before the commit.
H7's new `Error` variant had no fixture in `m9_guard_separators_error_display`,
which the run comparison showed as the one fold-only failure. Edit H10 adds
the fixture.

Before the fold I measured the Q15 values at `670373bc` on first cards with
the same axes (a temporary probe test, since deleted). Per-shape
`guard::e_hi` at the tip and at the tip less 180 days: NT shape 0 23 and
23, AQ-shape 46 and 45, AE-shape 12 and 12. `mr address NT --epoch 24`
refuses with "e_hi = 23 …". `--beyond-horizon` at epochs 24, 45, 46 and 47
exits 0. `export NT` prints "epochs 0 … 23 (the default scan: e_hi at this
tip and horizon)". `current NT --lead 30y` prints epoch 23 and "lead 20.6
years: the most the heir's default scan covers"; with `--beyond-horizon` it
answers epoch 34.

Plan build-gate script: none exists beyond `scripts/plan-edits.py` and its
test, `scripts/test_plan_edits.py`, both run above.

**What the gate does not cover.**
- The prose bodies of steps A, S, H, V, X and K (K.5 and H0 included).
- The six implementer-written row files.
- Every new or changed row's run. `--addendum-to` and `--supersedes` are
  unbuilt, so the Q3, Q4, Q5, Q8, Q9, Q10 and Q15 addendum and successor
  legs, R52, R53, R56 and R57 have not run. Their expected values come from
  first cards with the same axes and from the architects' probes.
- Whether the HSP remedy run's new child is E/24/1 (by analogy with
  `fj1_hot_at85_then_runs`'s B/24/1).
- CI's macOS and regtest jobs.

## STOP: needs the owner

Both are open `J1-PLAN-OPEN` questions in plan §3.6 (markers without
ANSWERED). Step 0 expects 17 answered markers, so the build waits.

**Q16. A successor's horizon** (found while folding Q3).
- **The gap.** `create` reads its guardrail horizon from `--horizon` only.
  A successor's header takes the predecessor's horizon (S-2 item 4).
- **Effect (a).** A carry-over successor, or a room successor without
  `--horizon`, runs its guardrails, scan lines and sweeps at 10 years,
  while its card states the predecessor's horizon.
- **Effect (b).** A room successor without `--horizon` whose new shapes
  have no epoch axis still writes the predecessor's horizon. Its own
  self-decode then refuses it (`HorizonNoEpochAxis`, after encoding): exit
  1, a decode text, no remedy. Ruling 3 exempts addenda only.
- **Options for (a):** A1, the horizon is the header's (as A-4 item 10 does
  for an addendum); A2, leave it.
- **Options for (b):** B1, a clean refusal before encoding that names the
  remedy (give a shape an epoch axis); B2, such a successor writes no
  horizon; B3, exempt successors too (a §3 change).
- **Recommendation: A1 and B1.** A1 is the spec's literal reading
  ("the card's horizon field"). B1 fails closed with a remedy that runs.
- **Left unedited:** step S (S-2 items 4 and 5) and `create`'s horizon
  block for successors.

**Q17. The `--hot-record` form of Q8's refusal** (found while folding Q8).
- **The gap.** In `hot_on_plan`, the `Parent::Record` arm with `card_holds`
  `None` still prints "… pass its `--sibling-keys` and the child's
  `--hot-key` …". That remedy does not run on the `--supersedes` card.
- **Why H2b's text does not fit.** Its "`--replace @<h>` for a new child"
  does not run with a `--hot-record` that names the kept child.
- **Options:** A, leave it; B, reuse H2b's text; C, a record-form text that
  also says "give seed <P> with `--seeds` in place of `--hot-record`", with
  a row that runs it.
- **Recommendation: C.**
- **Left unedited:** that arm (H2b says so).

## Observations outside the fold (not changed)

- **Step X's run block** (plan "Step 8's run") expects "applied 0 edit(s)
  of step X". Today's `plan-edits.py --step X` prints "no edit of step X"
  and exits 2, because step X has no edit blocks. The implementer will
  meet a mismatch there. This predates the fold.
- **The answers add no numbered Build impact item**, following Q14's
  precedent, so §2's `37 True` is unchanged. A reviewer may prefer (38)
  and (39) for Q3 and Q15.
- **Process incident.** While re-running the gate I ran a bare `git stash`
  once in the scratch gate worktree, which pushed that worktree's scratch
  changes onto the shared stash stack. It was the only entry (`046a5477`,
  "WIP on (no branch): 670373bc"). I checked its stat (the gate's 56
  applied files) and dropped it by that SHA. The stash stack is empty
  again, and no other session's entry was touched.
