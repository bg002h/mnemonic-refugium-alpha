# Whole-diff review r1: build readings of fold I (spec PR 76), blind

Scope: `git diff --cached` in `/scratch/code/shibboleth/mr-ab-review-1`
(base `4c3c412c`, 11 files, +433/-84), against
`design/PLAN_build_fold-i-readings.md` steps 0-3 and the spec
`design/SPEC_refugium_mr1.md`. This is the first round, so no finding comes
from an earlier fix commit.

**Verdict: 0 Critical / 0 Important.** The diff correctly and completely
implements items (4), (6), (8), (9) and (11) and the bookkeeping B1-B11.

## Machine checks run by this review

- **The diff is the plan's edits applied, byte for byte.** I exported the
  base files with `git archive HEAD` to a scratch directory and ran
  `scripts/plan-edits.py` with `--step R`, then `--step G`, then
  `--step B --subst RED=34deef72 --subst GREEN=c77836ba --subst ARM=ARM`.
  The hashes are the ones the diff's FOLLOWUPS and TRACE use. The edits
  applied 15/15, 6/6 and 11/11. All 11 staged files (`git show :<f>`)
  were identical to the result. So every finding below is a finding
  against the plan as written. There is no transcription drift.
- **TRACE counts, by script.**
  - FI-4 has 28 live rows (A 8, P 8, O 10, W 2) and 1 retired row.
  - FIR has 7 rows (P 1, O 6).
  - Every Counts row sums to its Rows.
  - The column sums equal the Total row: 3034 = D 112 + P 1245 + W 134 +
    O 630 + F 226 + V 225 + A 462.
  - These match the section prose, the Counts rows and the B10 paragraph.
- **The built texts against the spec, byte for byte.**
  - `t6_no_role_seat`, including its only-letter sentence and the
    `root_refusal_tail()` pointer, matches §5c L14105-14107.
  - The seats-line forms ("seat"/"seats", `and_list`, the "shape <k>: "
    prefix only when K ≥ 2) match §7 L21770-21785.
  - The root-plate hot-path note matches L22999-23003.
  - The `--room` refusal at `create.rs:1748` matches §3 *Verbs*
    L10311-10315, so item (11)'s "as built" holds.

## Spec conformance, checked by reading

- **(6) T6's no-role form.** It runs inside `mask_checks`, after T11m and
  T6's co-signer form and before the chain. That is before
  `build_kits`/`check_roles` raises `SeatUnlisted` (`kits.rs:2204`), as
  the spec's order of the run requires.
  - `mask_checks` is T6's only call site, so "wherever T6 fires" is
    covered.
  - Because `--role` is required (`create.rs:1913`), an empty role list
    cannot make the new loop refuse every run.
  - After T11m every mask letter sits on a non-hot seat, so the seat
    lookup always finds a seat.
  - The test's three cases kill these mutants: first seat instead of
    last (case 3), a wrong `only` (case 2), and the whole text or tail
    (all three cases).
- **(8) The seats lines.**
  - "Made" is "not the hot seat and the letter is in the mask", the spec's
    definition of a root child.
  - The K = 1 mapping is `0..n0` over every seat (`create.rs:3892-3895`).
  - The K ≥ 2 shapes are in `k` order (`create.rs:1816`), so the
    enumerate index is the shape number.
  - The block is prepended to `report_lines`, so it prints immediately
    before the first `root_on_no_signer` line, on stdout.
  - The five rows use exactly the spec's fixtures and lines.
- **(9) The hot-path note.** The condition is the spec's literal one: the
  kit lists the parent, holds no `Ms1Plate::Seed` of it, and the parent is
  in `root_made`. In practice that is the creator's kit alone:
  `HotParentHeir` refuses an heir that lists the parent, and T6 refuses a
  co-signer that lists a root-made letter. The errata's claim is accurate.
- **(4) and (11).** The tests and TRACE rows follow the Build impact
  wording. The retired row follows TRACE's retirement rule (TRACE
  L235-237): no line, and not counted. Both FI-4 rows' quotes and Kinds
  are as the plan says.

## Advice lens

I followed each new text literally:

- **T6's no-role refusal and its tail.** The run stops with exit 1 and no
  card. The tail says to keep the paper, destroy nothing and wipe no one
  else's signer. It cannot lead to a wrong card, a wrong seat binding or
  an unrunnable command. See M1 for the procedure it points to.
- **The seats lines.** These are informational, in card seats.
- **The root-plate note.** It names "root 1's plate", which the creator's
  kit does hold.

## Critical

None.

## Important

None.

## Minor

- **M1 (spec-level, recorded only):** T6's no-role refusal points to the
  procedure "When create refuses a root". That procedure's table has no
  row for the no-role form (`crates/mr-codec/src/root_procedures.in:306`,
  spec L18722). It has rows only for "is co-signer …'s" and the T11m
  forms.
  - Effect: a literal reader finds no row matching "is in no role".
  - Why it is not a defect: the nearest row ("The mask refusal …
    mask lists L": steps 3, then 5, 6) gives the right steps, so there is
    no wrong outcome.
  - Fix: an `owed-to-spec` FOLLOWUPS line adding the row "The mask
    refusal, no role ("is in no role, and root N's mask lists L") | 3,
    then 5, 6". The plan author already raised this to Brian. The diff
    files no line for it.
- **M2:** No row exercises the seats lines on a card with a hot seat.
  Removing `Some(i) != hot_seat` at `crates/mr-cli/src/create/rootrun.rs:594`
  fails no test. All five spec-prescribed fixtures (J1, J3b) are cold-only.
  Fix later: add a J4 `--root` row asserting "root 1 makes seats @0 and
  @1" (a follow-up, not this PR).

## Nit

- **N1:** FOLLOWUPS `mr-address-weaker-shape-warning-undefined` "Where"
  (`design/FOLLOWUPS.md:2223`) still says the test is `#[ignore]`d. It is
  stale once this diff lands.
- **N2:** Three FIR rows have Line cells one line early (line numbers are
  not machine-checked):
  - `design/TRACE_mr_v0_1.md:6021` should be L21780-21781.
  - `:6024` should be L21779-21780.
  - `:6025` should be L21778-21779.
- **N3:** The re-wrap of `mask_checks`' doc comment
  (`crates/mr-cli/src/create/rootrun.rs:243-247`) leaves a short orphan
  line, "/// `map` is `--seat-map` (the hot seat's".

0 / 0 / 2 / 3
