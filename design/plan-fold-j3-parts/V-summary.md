V: step V (plan step 4) written and replayed on 2abac883: RED 41 rows fail (4053 run, 4012 passed, 41 failed); GREEN step-ok (4049 passed, 4 failed = the later-homed rows).
Files: /scratch/code/shibboleth/mr-j3-parts/V-red.md (R300-R302, E300), V-green.md (V1-V11, 9 files, 6 new), V-planowned.md (part_v: 13 TRACE rows, header N-3, fixtures M-7, FOLLOWUPS N-4 + 3 disposition lines).
⚠ No deferred minor re-grades to C/I. ⚠ Lead's skeleton defect: lost_text.rs line 4 `<X>` fails rustdoc -D warnings at 2abac883 (unclosed HTML tag); rustdoc exit 0 once `<X>` is in backticks (measured).
Rows written: 28 TRACE rows (24 homed V; fj3_refuse_both_forms O, fj3_flag_destroyed_one_value G, fj3_addendum_needs_base S, fj3_retired_hot_warning S).
Rows added (all fj3_los.rs, home V, author V; lead adds to rows.md and the FJ3 count, Kinds F3 P7 O1 W2): fj3_flag_time_required, fj3_flag_held_destroyed_need_value, fj3_flag_card_one_value, fj3_refuse_step2_order, fj3_refuse_steps_order, fj3_refuse_step7_order, fj3_retired_seat_warning, fj3_retired_hot_no_line, fj3_refuse_remedies_run, fj3_out_at37_ascending_once, fj3_item_letter_either_case, fj3_refuse_at87_every_card, fj3_refuse_at33_addendum.
E300: TRACE fj3_refuse_not_linked named X; measured §5d names N (first card linked to no other).
Gate (replay V2): build/fmt/clippy/doctest 0; nextest 100, Summary 4053 run: 4049 passed, 4 failed, 35 skipped; trace-quote 0 new/0 stale; sec-check V: none/none/later 4/28 of 28 ran/step-ok.
Mutations: 37 run, 36 killed; M27c (item lists not deduped) visible only at O (fj3_refuse_both_forms).
Candidate question: V-Q1 mk1@<i> past the card's seats: A (built, spec vocabulary, Minor) or B refuse.
Decisions V-D1..D13: verb right after `child`; --card = ChainArgs (r1 M-13); --held grammar strict; step 7 item-major (r1 M-3); held seat <item> `@<i>` (r2 M-7); no retired warning for a seat card 0 lacks (r3 M-4); one usage site, closed-list entry ("lost_or_stolen.rs","mr1").
Frame for wave 2: Run/Out/triage::lines/stubs exactly as brief; Run, Out, older_epoch under #[allow(dead_code)]; private helpers (hot_entry, positional_hot, live_letter, child_text…) usable via super::.
Other areas: sec-check.py prints step-ok with "0 ran" when the test build fails (read the ran count). Build impact (11) manual entry needs the verb's flags with clap's value names (not this step).
