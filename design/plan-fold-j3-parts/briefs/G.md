# Section G: destroyed items, carriers and gone seats

Read `briefs/common.md`, then `briefs/wave2-common.md`; both bind. You
write GREEN step **G** (plan step 6; order M, L, V, O, G, S, H, K, P)
and your rows' RED blocks. Worktree:
`/scratch/code/shibboleth/mr-j3-sec-G`. RED range: R500-R599,
E500-E599. Files: `G-red.md`, `G-green.md`, `G-planowned.md`,
`G-progress.md`, `G-summary.md` in `/scratch/code/shibboleth/mr-j3-parts/`.
Your code: `crates/mr-cli/src/lost_or_stolen/gone.rs` (the stubs
`at43`, `at44`, `at46`, `at50`) and your section of `lost_text.rs`.

## Items

Build impact (4) of spec "Fold J, slice J3", these parts: AT43 with its
per-shape forms (read at members (e_s, s): r1 I-5, r2 I-3), its sweep
lines, its successor line (r1 I-3: only for a non-empty <list>), the
counted-as-gone lines (Q4 option D; r1 I-6: <why>'s `--root-letters`
clause on a run without `--root-letters`; r1 I-1: the gone hot seat's
line), the "no seat is left …" line, AT44 and the destroyed item lines
(r1 I-2: the hot line's two forms), AT46's destroyed line, AT50 (Q4's
forms and <source>; r1 M5 "unless you hold its own ms1 plate"). Spec
§5f *The triage, in this order* item 5, item 9's destroyed line, item
12's AT50; *Carriers*.

**The older-epoch line after an AT43 line** (J3-OPEN-R1 Q4 option A;
J3-OPEN-R3 Q1 option B): after the first AT43 line that a valid member
(e, s), e ≠ e_s, could change ("would read otherwise or not print"),
call `sweep::older_epoch(run, out, card, shape)` (H's; it prints the
line once and "E and S" once, `--compromised` by the shape). Deciding
"could change" is yours: compute the line at each other valid member
with L's opening function for one member (L's API).

## Your rows (row table)

Homed at G: `fj3_destroyed_never`, `fj3_destroyed_plate_only`,
`fj3_destroyed_root`, `fj3_destroyed_signer_only`,
`fj3_destroyed_rerun_adding_held`, `fj3_destroyed_root_letters_clause`,
`fj3_destroyed_held_is_carrier`, `fj3_carriers_held_signer`,
`fj3_at50_source_root_plate`, `fj3_destroyed_item_lines`,
`fj3_destroyed_hot_parent_compromised`, `fj3_held_hot_seat_not_parent`,
`fj3_carriers_held_hot_seat`, `fj3_hot_counted_as_gone_line`,
`fj3_destroyed_root_letters_rerun`. Homed at S (AT47 follows):
`fj3_destroyed_at43`, `fj3_destroyed_root_signer_gone`,
`fj3_addendum_alone_gone_seat`. All in `fj3_los.rs`. Rows of other
sections that need your lines: O's `fj3_out_at49_at50_at51` (AT50),
V's `fj3_flag_destroyed_one_value` (AT44), H's `fj3_od_at43_*`,
`fj3_om_at43_*`, `fj3_od_e_s_past_slot_end`, `fj3_at48_not_gone`.

Add rows where lesson (a), (b) or (c) finds no row, at least: each AT43
form (frozen at time, the both form, the relative-time "<d> days"
form) where no row has it; the counted-as-gone line's <rerun> both
ways and its <why> both ways, each against its trigger; the hot seat's
gone rule's three conditions each failing alone (parent with a
carrier, `hot` not destroyed, `@<h>` held); AT50's "each seed's line
prints once, at the lowest seat it fills" with a seed filling two
seats; AT44's <what> with two destroyed items; AT46's "seats none".

## Deferred minors assigned to you

`mr-fold-j3-spec-r2-deferred-minors` M-1, M-5's G part (AT44's "run
again without `--destroyed`": run what you print);
`mr-fold-j3-spec-r1-deferred-minors` M-10 (with L);
`mr-fold-j3-spec-r4-deferred-minors` M-2 (the older-epoch line's plain
`--for-spend` on a `--destroyed` run; stays Minor unless you find
otherwise).
