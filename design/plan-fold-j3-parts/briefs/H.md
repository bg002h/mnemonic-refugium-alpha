# Section H: AT48, the older-epoch line and "E and S"

Read `briefs/common.md`, then `briefs/wave2-common.md`; both bind. You
write GREEN step **H** (plan step 8; order M, L, V, O, G, S, H, K, P)
and your rows' RED blocks. Worktree:
`/scratch/code/shibboleth/mr-j3-sec-H`. RED range:
**R900-R999, E900-E999**. Files: `H-red.md`, `H-green.md`,
`H-planowned.md`, `H-progress.md`, `H-summary.md` in
`/scratch/code/shibboleth/mr-j3-parts/`. Your code:
`crates/mr-cli/src/lost_or_stolen/sweep.rs` (the stubs `at48` and
`older_epoch`) and your section of `lost_text.rs`.

## Items

Build impact (5) of spec "Fold J, slice J3", its AT48 half: AT48 (Q2
option C′: printed whether or not <R> is empty; its first form for an
opening now to old deposits; its "With <letters>" clause never naming
a gone seat, <letters> in card seats (Q1); its gloss's KIT_PLATES, with
`--keys` left out when THEIR_SEEDS fill every seat; r3 I-4: its command
with `--for-spend --compromised`, and the "E and S" line's destination
clause), the older-epoch line (r1 I-5; J3-OPEN-R1 Q4 option A: printed
right after the first line it could change; r2 I-2, I-3: the whole `mr
member` command, for any valid member e ≠ e_s, "sooner or later";
J3-OPEN-R3 Q1 option B: `--for-spend --compromised` when the shape of
the line it follows is a compromised shape, plain `--for-spend` after
an AT43 line of a shape that is not), and the "E and S" line after the
first line that printed the `mr member` command. Spec §5f *AT48*, its
paragraphs after the bullets, and *Paths*' older-epoch sentence.
`older_epoch(run, out, card, shape)` is called by G after an AT43 line
and by your own AT48 lines; it prints the line once (tracking
`out.older_epoch_printed`) and then "E and S" once (`out.e_and_s_printed`,
`out.member_command_printed`).

## Your rows (row table)

Homed at H: `fj3_at48_text`, `fj3_at48_member_runs`, `fj3_at48_shortfall`,
`fj3_at48_no_path`, `fj3_at48_r_empty`, `fj3_at48_not_gone`,
`fj3_at48_member_no_plates`, `fj3_held_hot_seat`, `fj3_held_binds_by_seed`,
`fj3_od_at48_reads_e_s`, `fj3_od_at43_reads_e_s`,
`fj3_od_at43_compromised_older_epoch`, `fj3_om_at43_not_compromised_older_epoch`,
`fj3_od_e_s_past_slot_end`, `fj3_compute_renumbered_shape` (Q1's row;
its codec leg calls `lost::openings` as L names it). All in
`fj3_at47.rs`. Every `mr member` command a row runs is the printed one,
split by `shell_words`, E, S, THEIR_SEEDS, KIT_PLATES and
KIT_SEAT_CHECKS filled as the row says (plates: `Made::plate(i)`).

Add rows where lesson (a), (b) or (c) finds no row, at least: AT48's
first form on a time lock ("<d> days"); the "With" clause's exclusions
each apart (a seat in `T_c`; a gone seat; a seat in <U>); several
alternatives joined by " or "; `--shape <k>` absent on a one-shape card
and present on a two-shape one; <chain cards> with two other cards in
order; the older-epoch line printed once over two qualifying lines.

## Deferred minors assigned to you

`mr-fold-j3-spec-r1-deferred-minors` M-2, M-8's AT48 part, M-11;
`mr-fold-j3-spec-r2-deferred-minors` M-4 (TRACE
`fj3_at48_member_no_plates`' first case: an E block if the row is
false); `mr-fold-j3-spec-r3-deferred-minors` M-1, M-2, M-5's
`fj3_at48_r_empty` half; `mr-fold-j3-spec-r4-deferred-minors` N-1 (an
E block for the two older OD rows' plate wording if you measure it
false), M-4.
