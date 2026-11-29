r2-OG-S: 0C/0I/2M/1N

# J3 build plan review r2, slice OG-S (Steps 5-7, §8.5-§8.7)

Plan `design/PLAN_build_fold-j3.md` at `a5c1b21a` (lines 5742-9437, 17532-21043).
Reviewer: Opus, read-only. No worktree was made (no mutation needed); the
r1 fold replay's step L API (`crates/mr-codec/src/lost.rs` at `2dc2f49c`)
was read to confirm what O2, G3 and S3 call.

## Progress
- Done: Step 5 (O) prose O-1/O-2, O1, O2, Decisions O-D1..O-D12, rows R400/R401.
- Done: Step 6 (G) prose G-1..G-3, G1, G2, G3, Decisions G-D1..G-D10, G-Q1;
  §8.6 rerun rows sampled in full (rerun_adding_held, root_letters_clause,
  hot_counted_as_gone_line, root_letters_rerun, remedies_run).
- Done: Step 7 (S) prose S1-S3 steps 1-11, S1, S2, S3, Decisions S-D1..S-D10,
  S-Q1; §8.7 rows text_carry_over, runs_carry_over, hn_text, hn_runs,
  root_line_runs, part1b_without_root, check3_form, letters_short_new_parent,
  letters_short_hot_child.
- Done: r1 fold in this slice (OG I-1: G-D7 filter, fixture HB, row
  `fj3_at50_hot_seat_below_parent`; S I-1: `need` counts the new hot child,
  `at47_short_what`'s third part, row `fj3_at47_letters_short_hot_child`;
  L I-2's AT40-through-`root` leg in `fj3_verdict_at40_forms`): correct and
  complete. `hot_child = hot_replaced` in AT17's <what> is exact, since the
  hot child is the last letter the step assigns, so `pool.len() < need`
  with `@<h>` in <R> always leaves it without one.

## Checks performed (summary)

**Text fidelity.** Every literal in O1, G1, S1 and S2 was compared word for
word against §5f items 4-12, *AT47* (lines 1-10, 2a, the root line, the
no-command forms) and the consent and file clauses. All match. The plan's
own forms are declared under *New wordings*: G-D3's "1 of {B, C}", "B and
1 of {C, F}" and "no key", and O-D4/G-D5's thousands separators.

**Case tables (each cell decided in the plan; quoted decision in brackets).**
- Verdict: no plain item gives no line. A wait-0 opening gives AT38 first,
  then `at38_also`, then `at38_opens`, all in sweep order. An opening with
  wait > 0 only gives `at39_until` for the sweep order's first. No opening
  gives `at39`. Privacy-only items give `at39` [O-D6]. <spend> is the
  old-deposit form iff `Form::Relative`.
- AT40: trigger (i) is the live base's hot with `hot_parent_compromised`
  and the seat in `live_compromised`. Trigger (ii) is plain `hot`. Both
  give one line [O-D3]. The `root` trigger goes through
  `hot_parent_compromised`.
- AT41: every plain item privacy gives the privacy form. `live_compromised`
  empty gives the empty-<list> form. Otherwise AT41 [O-D2, O-D10].
- AT42 `hot`: same-child iff the parent has a carrier and is not
  compromised (positional card's analysis) [O-D11].
- AT46 plain: four clause cases; the fourth is unreachable [O-D5].
- AT43: no gone seat on any card gives `NO_SEAT_GONE` alone [G-D1, settled
  r2 M-1]. Otherwise the shape lines, the older-epoch call, the sweep
  lines, the successor line (only when the list is non-empty), the
  counted-as-gone lines and the hot line.
- AT44 `hot`: <R> test on the live hot seat [G-D8].
- AT46 destroyed: no plate left with a carrier left, hot seat excluded
  [G-D6].
- AT50: not named, then gone or in `T_0`, then the seed forms at the
  lowest non-hot seat [G-D7, G-D10, G-Q1].
- AT47: <R> empty gives nothing. Then, in order: AT7, check 3, the
  addendum form, AT17 [S-D3]. The fate covers H-S, H-K, H-N and H-R with
  a seatless parent [S-D2, S-D8]. Letters, the A skip and condition (iii)
  are as §5f. Chain flags skip copies [S-D4]. Rounds follow [S-D5]. The
  letter set includes `--sibling` cards [S-D6, Q7].

I checked each against the spec text and found no undecided cell.

**Create-input / run what you print.** Each printed command in the slice is
listed with the row that runs it:

| Printed command or instruction | Run by |
|---|---|
| AT42 signer / AT50 source: `mr procedure restoring-from-the-root-plate` | `fj3_out_at42_item_kinds`, `fj3_destroyed_remedies_run` (exit 0, page prints) |
| privacy form: `mr procedure a-card-copy-or-an-mk1-plate-copy-is-lost-or-stolen` | step P's `fj3_proc_page_copy` by slug (r1 OG M-3: name not tied, still Minor) |
| root line: `mr procedure the-root-plate-is-stolen` | step P's `fj3_proc_page_root_stolen` |
| AT42 root: `--destroyed root` | `fj3_out_at42_root_rerun` (appended: exit 2 naming the fix; in place: exit 0) |
| counted-as-gone <rerun> (`adding` / `in place of --held none`) | `fj3_destroyed_rerun_adding_held`, `fj3_carriers_held_signer`, `fj3_hot_counted_as_gone_line` |
| <why>'s `--root-letters` clause | `fj3_destroyed_root_letters_rerun` |
| AT44 "run again without `--destroyed`" | `fj3_destroyed_remedies_run` |
| AT47 line 8, carry-over / H-K (with and without `--retire-child`) / H-S / H-N / room / part 1b / chain flags | `fj3_at47_runs_carry_over`, `_hk_runs`, `_hk_runs_retire_child`, `fj3_recipe_hot_command`, `_hs_runs`, `_hn_runs`, `_room_successor`, `_part1b_without_root`, `_chain_flags` |
| AT47 line 9, both forms, with hot clause | `fj3_at47_root_line_runs`, `fj3_at47_root_line_hot_parent` |
| AT47 line 2a, `--sibling` rerun | `fj3_at47_sibling_letter` |
| AT47 line 10 (add `--root-letters`) | text only (M-2) |
| AT47 check-3 form's `mr procedure a-new-set-when-letters-run-out` | text only in `fj3_at47_check3_form` (N-1) |
| H-R (line 7 / part 5 on a room successor) | unreachable by fixture; M8 survives, declared |

The clap inputs of each run command are proved by those rows' exit-0 runs,
which the coordinator's replay ran green.

**Advice lens** (seed theft and lost device):
- AT38 and AT40's "sweep first" is followed by the sweep order and AT48's
  command.
- AT41's "make a successor replacing seats <list>" is followed by AT47
  over <R> ⊇ <list>.
- AT42's `hot` same-child form prints only when the parent has a carrier
  and is not compromised. Otherwise it sends the reader to AT47's new hot
  child, which then prints (<R> holds `@<h>` in each such case: a
  compromised parent makes the hot seat compromised; a parent with no
  carrier puts `@<h>` in `at43_seats`).
- AT44's hot lines read the same <R>.
- The counted-as-gone and root-letters reruns all run.

No path gives a wrong card, a wrong seat binding or a command that fails as
printed.

**Protocol facts.** BIP-68 relative time: `older(4194979)` is
0x400000 + 675, 675 · 512 s = 4 days. G's 60,750 units are 360 days. Both
are correct.

**Deferred minors re-graded (text in this slice):**
- r1 `mr-fold-j3-plan-r1-OG-deferred-minors` M-1, M-2, M-3, N-1, N-2 and
  `…-r1-S-deferred-minors` M-1, N-1: all unchanged and still M/N.
- The step sections' spec minors (r1 M-5, M-8, M-10, M-14, N-5; r2 M-1,
  M-5, N-1; r3 M-4; r4 M-2; asides A2): none is now C or I.

## Findings

### Critical
None.

### Important
None.

### Minor
- **M-1 [author]** (plan 6016, 6915-6921; row `fj3_out_at45_two_cards`
  19235-19279). M-O41 (AT45's <L> from the positional card, not
  `live_letter`) survives, but a cheap leg kills it.
  - The leg: HN positional (retired) with `--card <HN1>` (live),
    `signer@0 --held @1`. It must print
    "COMPROMISED SEAT @2 (letter {x1}) …", where x1 is HN1's child letter;
    the mutation prints x0. This is lesson (a): one row per input the rule
    reads.
  - Why Minor: the code is given verbatim and is correct.
  - M-O37 is reachable only with a successor of fixture HB, where the hot
    seat is below its parent, so the hot child's letter wins the
    lowest-seat tie. It stays *Not covered*.
- **M-2 [author]** (S2 8791; rows that pin `S_HINT_LIT`). AT47's line 10
  tells the reader to add `--root-letters <letters>` "after
  `--no-other-addenda` or the last `--card`". Every row pins this as text
  only; no row runs the command with the flag added there.
  - The same command shape (part 1b) runs in `fj3_at47_part1b_without_root`,
    and clap does not care about flag order, so nothing fails as printed.
  - Optional leg: fill `fj3_at47_runs_carry_over`'s command with
    `--root-letters` inserted after `--no-other-addenda`.

### Nit
- **N-1 [author]** (row `fj3_at47_check3_form`, 20352). The check-3 form's
  `mr procedure a-new-set-when-letters-run-out` is pinned as text only.
  The page is J2's and runs elsewhere.

## Outside this slice (Critical only)
None.

## Design concern (ungraded)
- AT42's `hot` successor form and AT44's `HOT_GONE_SUCCESSOR` say "(below)".
  When AT47 then prints its AT7, check-3, addendum or AT17 form instead of
  a hot line, "(below)" points at a line that does not print. This is spec
  wording (§5f items 5 and 8) for the wording pass.
