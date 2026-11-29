# Section C: every printed `mr child --check` names `--letters` (§7 T8, the rehearsal line, the "has no key" tail, the four §5c procedures)

Read `common.md` (same folder) first; <X> = C.

**New CLI rows** (`w14s1_cli.rs`, section C block):
`w14s1_t8_line_names_letters`, `w14s1_t8_letters_rule`,
`w14s1_root_rehearsal_line_names_letters`, `w14s1_has_no_key_root_tail_letters`,
`w14s1_proc_first_sitting_step_3`, `w14s1_proc_first_sitting_step_7`,
`w14s1_proc_refuses_root_step_2_2`, `w14s1_proc_restoring_two_root_plates`,
`w14s1_proc_restoring_own_letters_only`, `w14s1_proc_restoring_later_cards`,
`w14s1_proc_rehearsing_root_step_1`.
Owed runs (FOLLOWUPS `w14s1-runs-owed` items (1) to (11)); item (2)'s run
is the plan's: J4's T8 command, its root's plate on stdin. R3's stdin is
`w14s1_common::r3_stdin()` (review r4 S1 M1, decided). Review r4 S1 M3
(row `w14s1_t8_letters_rule`: J4's hot seat letter is never a mask
letter, so "other than the hot seat" has no failing input): keep the row
as written and say so in your report (no input exists: the hot child's
letter is fresh of every seat, and a mask letter is a seat's).

**Existing tests to rewrite** to pin the stage-1 texts:
`fi6_create_root::fi_create_root_has_no_key_tail`,
`fi7_kits::{fi_kits_creator_notes_t8_destroy_history_off_wipe_lines,
fi_kits_later_card_line, fi_kits_named_lines_identical_with_and_without_passphrase,
fi_kits_root_rehearsal_line}`, `fi8_checklist::{fi_checklist_t8_line,
fi_checklist_remake_after_t20_failure_same_strings,
fi_checklist_t8_root_plate_as_ms1_and_words}` (the last two pass on the
final code as they are: rewrite each so it pins the `--letters` text and
fails on the base's text). Do not edit the helper `fi7_kits::index_of`
(step W edits it). `fi_kits_later_card_line` pins §5e's later-card line
(one root: `--root-letters B,D --grown none`, …).

**Stranded quotes** (rule 8): `fi_checklist_t8_line`,
`fi_checklist_t8_root_plate_as_ms1_and_words`, `fi_kits_root_rehearsal_line`.
**Allowlisted "runs nothing printed" rows** (rule 5):
`fi_checklist_t8_line`, `fi_create_root_has_no_key_tail`,
`fi_kits_creator_notes_t8_destroy_history_off_wipe_lines`,
`fi_kits_named_lines_identical_with_and_without_passphrase`,
`fi_kits_root_rehearsal_line`.
Deferred minor review r2 N4 ("The first sitting"'s worked example prints a
bare `mr child --network mainnet`): propose a disposition.

The four §5c procedure texts are RPI's (`crates/mr-codec/src/root_procedures.in`,
copied from §5c by step C); `fh_1_help_prints_the_procedure_word_for_word`
and `fi_help_prints_the_thirteen_procedures_word_for_word` read the spec and
are not edited.
