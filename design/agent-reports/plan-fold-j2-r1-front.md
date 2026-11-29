r1-front: 0C/1I/5M/4N

# J2 build plan review r1, slice `front`

Reviewer: Opus (high). Plan `design/PLAN_build_fold-j2.md` at `787b3b60`; probe worktree `scratch-j2-r1-front` (d7447993 + edits Q, D, R, E, C, F, A, N, K, P, pages regenerated, built), removed at the end.

## Progress
- Done: everything in the slice: §1-§4, Step 0-1, §6-§7, §8.1 (D1-D9), §8.8 (E1-E5), the non-plan diff (SPEC, TRACE, FOLLOWUPS, WORDING_REVIEW), the deferred-minor re-grade, the probes.

## Answer
Almost. The front matter, step 0/1 and the fixtures are faithful and runnable; Q1's bullet and Q2's erratum are carried out as decided (code, spec, TRACE, FOLLOWUPS, WORDING_REVIEW agree). One Important: in AT21's new 8-shapes case, option (1)'s printed command is refused (I1).

## Findings

### I1 [pre-existing, reached by the fold-open's *Eight shapes* erratum]: in AT21's 8-shapes case, option (1) ("recommended for one person, funds stay where they are") is refused as printed

- **Where:** SPEC §5e *AT21* option (1) (SPEC:22356-22359) with the new *Eight shapes* bullet (SPEC:22433-22445, plan §3.4 edit Q1); TRACE `fj2_at21_eight_shapes` (edit Q3) pins "AT21 as `fj2_at21_text`", i.e. option (1) whole.
- **Failure (measured, probe worktree at GREEN P):** RB8A exits 1 with AT21; its option (1) command, filled exactly as `fj2_at21_option1_runs` fills RBA's (`--shapes RBA.shapes`, `--keys @0=FX5.B0r0 @3=G3r0`, `--word1 @3=G1`, RBA's roles), exits 1: "mr: no room for this addendum: this set's chain has 8 shapes, the most one chain holds. … You do not need a new wallet: a room successor …" (AT18). On an 8-shape chain (or chain + added > 8) no addendum can be made, so the recommended branch's printed command fails as printed and its claim "funds stay where they are" is false (every way forward is a room successor, a sweep). Fails closed (AT18 then names a successor), but a printed command fails as printed: Important by the likelihood test. The Eight shapes bullet rewrites only option (2)'s <file> clause; no row runs option (1) in this case.
- **Fix text (a plan-owned erratum, or a J2-PLAN-OPEN question for the owner):** append to the *Eight shapes* bullet: "Option (1) is not printed (no addendum can add a shape to this chain): the line reads "a root makes seeds at its first card only, so root <n> cannot back a new seat here, and this set's chain has no room for another shape. A new root for the whole set: " followed by option (2)'s text from "a room successor (a full move)" on, unchanged." Add to `fj2_at21_eight_shapes`: "stderr holds no "Either (1)" and no "funds stay where they are"; (run what you print, the old option (1)) RBA without `--root -` on RB8: exit 1, AT18's 8-shapes sentence". If the owner prefers to keep option (1), its words must at least drop "funds stay where they are" and say the run prints AT18's room successor.
- **Sibling (same root cause, not reached by the erratum):** a root set whose chain has no slots left (room 0, or room spent) gets AT21 too, and option (1) there meets AT18's slots sentence the same way. Fold it into the same fix if the owner takes one ("When AT18 would refuse the addendum (*No room*, either form), option (1) is not printed …").

### Minors and Nits
- **M1** [author] §6 (L9057-9060): the stop-and-ask file is "`status/mr-fold-j2-build.md` of the coordinator worktree (`/scratch/code/shibboleth/refugium-coordinator`; its format: `status/README.md` there)". The real directory is `coordinator/status/` (README and `mr-fold-j1-build.md` are there). A literal reading creates a new top-level `status/`. It fails safe, since the implementer also asks Brian. Fix: "`coordinator/status/mr-fold-j2-build.md` of …".
- **M2** [author] Step references that point nowhere: "step 1.7" (§4.2 L866, §6 item 4 L9070, and L12378 in AN's range) and "step 1.6" (§3.1 D5 L208, §3.3 L531). Step 1 has only 1.1-1.5: the count script is 1.4, and the "no J2 row passes at RED" list is 1.5.
- **M3** [author] Step 1.4's FJ2 paragraph says "It retires no row". But step F (F41) deletes the test of TRACE row `fj1_later_card_root_and_seat_map_usage` (TRACE:6300). That row stays an unmarked FJ1 row with no test, and nothing checks row-to-test existence. TRACE marks such rows RETIRED (e.g. TRACE:7599). Fix: mark it "RETIRED by the J2 build (replaced by `fj2_flag_root_with_later_card`, `fj2_seat_map_*`)" in a step-1 E edit, and make the paragraph say "retires one row".
- **M4** [fold-open] Q2's line always prints `"<NAME>_BAG_MK1_PLATE_2"`. In a one-plate bag (RS: Bob's bag, E3 "left out"), the user must drop it. If they paste it literally, `verify` refuses it as a printed placeholder: it fails closed and names it. This is T20's `KEY_2` convention. It needs two conditions: a one-plate bag, and pasting the literal.
- **M5** [fold-open] FOLLOWUPS: each re-owned deferred minor keeps its old owner on its own line (": the J2 plan" / ": the J2 build"). Only the entry-level "J2 plan disposition" line and plan §3.3 say where each one went, so a grep reconciliation at the build's close reads them as overdue (CLAUDE.md "Record the owning phase in each follow-up entry"). Also, r1 M9's line (FOLLOWUPS:3688) says ": the J2 plan", but §3.3 lists it under "the J2 build".
- **N1** [author] D1's module doc "(plan …, step 1, edit D2)" and §4.1 "`crate::fj2_common` (edit D2)" should both say edit D1.
- **N2** [fold-open] The FOLLOWUPS build line `(10) r1-open @<h>` (FOLLOWUPS:3618) still says the build "stops to ask for the fixture". Q3 = A answered that question (RHB/RHBR). §2 is correct; the line was not updated.
- **N3** [author] Step 1.5 prints `git commit -F target/gate/red-msg.txt` before it describes that file. Say "write it first".
- **N4** [author] WORDING_REVIEW J2-W63 says the text comes "after clap's "invalid value …"". That form is `mr`'s parser rewrite (`common.rs`, "(not echoed)"), not clap's.

## Mandatory checks
**1. Create-input table** (commands the slice prints):
| Command | Inputs vs the real CLI | Result |
|---|---|---|
| Step 0 greps, the citation re-check, `plan-edits --step E --check`, the §2 check | run on the PR head | 12; 1 1; 0 4 1 1; `mk 0.13.0`; fifteen `1`; "all 12 … apply"; `19 True` |
| Step 0 worktree/toolchain | `clippy 0.1.85 (4d91de4e48 2025-02-17)` matches | ok |
| Step 1.1-1.5 | replayed by the gate; apply counts D 9 / R 37 / E 12 match | ok (I re-applied every step: same counts) |
| TRACE Q3 row RB8 / RB8A (`create --addendum-to … --root - --root-letters B`), option (2)'s run | flags exist at F; `--root-first-card` requires `--root` | runs (gate); **option (1)'s command fails: I1** |
| TRACE Q12 row RHB / RHBR | `--hot @0 --first-hot-child B`, `--seeds` + `--hot-child B:24`, `--root-letters` with `--supersedes` | runs (gate) |
| Heir line (§5e, §7 erratum) `mr verify MR1_CARD --network --set-id --seeds "X" --keys "P1" "P2" [--card …]` | all flags exist; `--keys` is multi-value; `PLATE_n` is a recognised `_` placeholder | runs (rows E2-E5, fi8 rows at C/K/N); see M4 |
| Fixtures D1 vs TRACE **Fixtures** (RN, RA, RS, RRm, RSA, RS2, RS2A, RSp, RNR, RB, RBA/c/n, RBR, RB8, RJ, RJS, RJS2, RH, RHK, N0, AN0, HN0, AHN0, N8, AN8) | compared argument by argument; RBR's `--height H --time T` is `tip_args` in place | all match |

**2. Case tables.**
- *Eight shapes* (SPEC:22433): chain 8 + 1 added (RB8A, pinned); chain 7 + 2 added (decided by "number more than 8", no row); with *Letters short* (no <file> clause: AT17 replaces it, decided); *Without `--root-letters`* (no command, decided); *No seat for a new root* (option (2) not printed, decided); several added seats, a co-signer seat, no added seat (decided by the bullet's last sentence); H-R (independent, decided); **option (1) in this case: printed but refused (I1)**.
- *Heir line erratum*: n plates (one quoted value each, decided); one plate (drop PLATE_2, E3; M4); first card (fold I's line, §7) and later card (§5e), with <chain cards> only on a later card: code C5 matches both. The other spec texts that still read `<that bag's mk1 plates>` (SPEC:19821, 20210) are descriptive procedure-page references, not the printed line: correct as they are.

**3. Advice lens.** AT21's line in the 8-shapes case, followed literally: (1) is refused (I1); (2) runs (gate). The heir line, followed literally: passes for n ≥ 2, and for one plate when PLATE_2 is dropped (M4). §6's stop-and-ask path, followed literally: wrong directory (M1).

**4. Run what you print.**
- RB8A's option (1), probed at GREEN P: exit 1, AT18 (I1).
- Regtest at GREEN P with Q2's code: `scripts/regtest-spend/run.sh <Core v31.1.0>` gives `31 tests run: 31 passed, 0 skipped`. The answers' fold had not re-run this.
- The front slice's TRACE edits (E1-E5, Q3, Q12) are pinned by rows homed K/N, and they ran green in the gate. Rows that pin text only: none in this slice.
- Mutating the heir line (C5): the four `fj2_heir_check_*` rows pin it as an exact literal, so a revert fails them. I did not run that mutation; it follows from the literals.

**5. Deferred minors in touched text** (open lines whose FOLLOWUPS text or spec text this PR changed):
- FOLLOWUPS lines changed: r1 M13 (closed: correct, Q2 built); r2 M9 (Q3, row built and green); r3 M2 (Q8 B); r3 M3 (Q9 A). The FOLLOWUPS texts match §3.2.
- Spec text changed near: r1 M9 (the heir check's place; still Minor); r1 M8, r2 M4, r2 N1, r4 M3 (AT21 forms; still Minor or Nit; r4 M3's option (1) is the command I1 shows refused in the 8-shapes case, but r4 M3's own point, the `--seat-map` carry, stays Minor); r4 M1, N1 (item 9; the bullet keeps the clause "unchanged": still Minor/Nit).
- None re-grades to C or I beyond I1.

**6. External protocol facts:** none new in this slice. BIP 388's one-key-per-placeholder rule, behind RB8's refusal, is measured, not assumed.

## Design concern (ungraded)
- AT21 always offers an addendum first. Whether a root set that cannot take an addendum (8 shapes, or no room) should be told so first is the owner's call.

Outside the slice: no Critical found.
