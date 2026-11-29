# J1 build plan: the Q16/Q17 fold (and AT81)

Fold author's report. Branch `plan/fold-j1`, base `25f54ba2`, fold commit
`ef86f8ab`. Inputs: `plan-fold-j1-q16-q17-compare.md` (the merge script),
`plan-fold-j1-q16-q17-architect-opus.md`, `-fable.md`,
`plan-fold-j1-open-fold.md`, and the owner's rulings of 2026-10-15.

**Outcome.** Q16 and Q17 are answered. The plan has 17 ANSWERED markers
of 17 questions, so step 0 no longer stops. AT81 is filed as a spec
must-decide. Counts are unchanged except step H's edits (8 → 9). The gate
is green.

## What changed

| Item | Resolution | Where |
|---|---|---|
| Q16(a) | A1. Opus's blocks (2) and (3). A new S-3 item 8 gives `create`'s whole horizon block for a successor: no `--horizon` means the predecessor's horizon. | plan §3.6, A-4 item 10, S-3 items 4 and 8 |
| Q16(b) | **B3**, by the owner's ruling, not the compare report's B1. A successor (room or carry-over) carries its horizon whatever its shapes' epoch axis. `--horizon` on a room successor whose shapes have no axis is accepted, with today's 11 … 31 range checks. The spec's §3 *Horizon*, decode order and §5d *A room successor's card-wide fields* now say so. The §5d sentence also states that a set with no epoch axis anywhere has e_hi 0 and its scan is epoch 0, as today. Edit A13: `check_header_flags` refuses only when `h.link.is_none()`. Item 8: today's no-axis arm is guarded by `&& chain.is_none()`. The B1 text `successor_horizon_no_axis` and its leg were not taken. | spec §3, decode order, §5d; A13; S-3 item 8 |
| Q16 row | R38's WITH is Opus's A1 legs plus the ruling's legs: (1) RT, NT's room successor on N's blocks with no `--horizon`: exit 0, horizon 20, one "horizon:" line "… 0 … 0 (", and `mr decode` exit 0; (2) the same with `--horizon 25`: 25; (3) RT's carry-over: 20, decodes; (4) N's command with `--horizon 20`: exit 1 with today's text. Step S's row cell gives the exact Rust for every run. | R38; step S rows table |
| Q17 | C. Opus's blocks (1) to (7) verbatim, date filled: H11 in check (d) of `hotrun::plan_from_record`, `kept_child_record_unconfirmed` in R42 after `kept_child_unconfirmed`, the R53 leg and its cell, the H2b sentence, the §3.2 Q8 line and the FOLLOWUPS Q8 line. Nothing was taken from Fable's Q17 section. | §3.2, §3.6, step H, R42, R53, FOLLOWUPS |
| Texts list | Step H's list gains `kept_child_unconfirmed` (missing since Q8) and `kept_child_record_unconfirmed`. Its stated block size was "395 lines", which was stale (361 at `25f54ba2`, by script); it now reads 372, measured. | step H |
| AT81 | New entry `mr-fold-j1-at81-no-fingerprints-predecessor`, in the form of the existing must-decides (title "… spec must-decide: …", Status `open`, Tier `v0.1-blocker`; FOLLOWUPS has no `must-decide` status value). Owning phase: the next spec round. It cites the compare report (row 15, the likelihood test, O2) and the measurements (P1; Fable's measurements 1 and 3). J1 builds AT81 as written. | FOLLOWUPS |

**Choices beyond the script (routine; flagged for the reviewer).**
- **Leg (3).** "Carry-over successor of such a card" was read as the
  carry-over of RT, the axis-less room successor. This is the case whose
  decode depends on B3. Opus's carry-over of NT, an A1 leg, is kept as
  well, so both readings are pinned. RT's carry-over command follows
  `fj1_succ_rounds_computed`'s successor-of-S pattern: `--card NT`, kept
  seats at round 1, and @2 (H) at round 2, as spec *Changed seats and
  rounds* computes it.
- **No Q16 line in `mr-fold-j1-plan-decided-gaps`.** Both halves are
  written into the spec by this PR, as Q3's were, so they are not gaps.
- **AT81's line under the gaps entry** (the compare script's first
  bullet) is not added. The ruling asks for one must-decide entry, and
  AT81 is not a decided gap.
- **Small text updates.** §3.6's heading and intro now say "answered".
  Step S's "Stop questions" line names §3.6 (Q16; answered).

## Counts (by command)

- `J1-PLAN-OPEN Q[0-9]* ANSWERED`: **17**, questions 1 to 17, none open.
- `^#### Edit H[0-9]`: **9**. Step H's run expects "applied 9 edit(s)"
  (the only site).
- `^#### Edit R[0-9]`: 43, unchanged. A: 18, S: 1, unchanged.
- FJ1 rows: 193. Total: 3247 (step 1.6's output). Both unchanged: the
  legs are added to existing rows.

## Gate (scratch worktree `/scratch/code/shibboleth/mr-q16q17-gate`, removed)

```
step 0: 3 / 1 / 17; questions 1 to 17, 17 answered, open []; §2 37 True;
  31 citation greps all 1; L --check applies
apply: L 1, header total 20, D 31, R 43, E 8, U 1, identity (6 cards),
  1.6 Total 3247 and 193; W 31, C 10, A 18, S 1, H 9, V 16, K 4, P 15,
  X none, pages exit 0, B 43, M 2
trace-quote-check after D,R,E,U,B,M: 4048 rows, 0 new, 194 allowlisted, 0 stale, 0 unparsed
trace-quote-check (branch): 4042 rows, 0 new, 199 allowlisted, 0 stale, 0 unparsed
test_trace_quote_check.py OK; test_plan_edits.py OK
build (toolchain 1.85.0, S-3 item 8 and A-4 item 11 inserted): exit 0, 0 errors;
  warnings only the skeleton's expected ones (chainrun.rs, create.rs:1799
  `let mut chain`, common.rs, decode.rs, unwritten fj1 test files); none in
  card.rs, chain_text.rs, hotrun.rs
cargo fmt --check exit 0 (the inserted snippets included)
clippy 0.1.85 -p mr-codec --lib -D warnings: exit 0
non-J1 nextest: 3736 run, 3725 passed, 11 failed, the same 11 as the unfolded
  plan's apply (golden re-pins, prose steps); none new
probe (temporary tests, fj1_common, deleted with the worktree):
  N + --horizon 20 | 25: exit 1, "mr: `--horizon`: this card has no epoch axis, so no e_hi to move (§3)"
  with the create arm and A13's refusal lifted: exit 0, header Some(20)/Some(25),
  one line "horizon: 20 years: the heir's default scan covers epochs 0 … 0 (2 descriptors, about 61 s)"
  (25 alike); mr decode exit 0, "horizon: 20 years"
```

A standalone `rustfmt --edition 2021` on three files reported import
order diffs. They come from the edition, not from the fold: `cargo fmt
--check`, the repo's own gate, exits 0. The 1.85 toolchain was put first
on `PATH`, because the system cargo 1.98 ignores `rust-toolchain.toml`.

**What the gate does not cover.**
- None of the new legs ran (R38's successor legs, R53's Q17 leg).
  `--supersedes` and `--replace` are unbuilt. Their expected values come
  from first cards (the probe above, and compare report P3 for 23 and
  29). Whether RT's carry-over command passes every step-S check (`--card
  NT`, the keys at round 1, H at round 2) was read from the spec and from
  `fj1_succ_rounds_computed`, not run.
- H11's compile was checked with every block in place. Whether R53's
  record run reaches H11 unrefused was not run (Opus's "medium").
- V8's four snippets were not re-inserted; the fold does not touch them.
  The other prose bodies (steps A, S, H, V, X, K) are not covered.
- CI's macOS and regtest jobs.

## STOP — needs owner

None. Every point is decided by a ruling or by a routine call flagged
above.
