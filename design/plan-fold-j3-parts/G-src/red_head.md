# Section G: RED blocks (step 1)

Rows of section G, all in `crates/mr-cli/tests/fj3_los.rs` (row table:
author G), appended in two blocks: R501 the rows homed at G (TRACE's 15
and the 11 rows this section adds, each also in `G-planowned.md`), R502
the three rows homed at S (`fj3_destroyed_at43`,
`fj3_destroyed_root_signer_gone`, `fj3_addendum_alone_gone_seat`: AT47
follows their AT43 lines), written whole from TRACE. R500 appends the
section's helpers and fixture GT to `fj3_common` (`g_in_order`,
`g_count`, `g_no_line_starting`, `g_line`, `g_spans`, `g_words_of`,
`g_replace`, `G_GT_BLOCKS`, `g_gt`, `G_GW_BLOCKS`, `g_gw`), each with a
`///` line naming its rows. No E block: every TRACE row of this section measured as written
(*Machine checks* in `G-green.md`).

New rows (homed G; their TRACE text in `G-planowned.md`):
`fj3_destroyed_at43_time_forms`, `fj3_destroyed_gone_why_forms`,
`fj3_hot_gone_three_conditions`, `fj3_at50_forms_order`,
`fj3_destroyed_at44_at46_forms`, `fj3_at46_both_kinds_order`,
`fj3_destroyed_lines_order`, `fj3_destroyed_at43_several_cards`,
`fj3_destroyed_remedies_run`, `fj3_destroyed_at43_path_words`,
`fj3_destroyed_successor_line_empty`. The lead adds each to `rows.md` (file
`fj3_los.rs`, home G, author G).

Every expected text is a literal from its TRACE row (or, for a new row,
from `G-planowned.md`'s row), `<x>` filled from the fixtures (digests
and set ids from a `Made`, the hot child's letter from `hot_letters`);
no row calls `mr_codec::lost_text` or `mr_codec::lost`. A row that runs a
printed command takes it from the run's own output (`g_spans` of the
printed line, split by `shell_words`). At RED every row fails: `mr
lost-or-stolen` is clap's "unrecognized subcommand" (exit 2), and every
row asserts exit 0 before any text (`g_in_order`, `g_line`) or pins a
printed line (measured: *Machine checks* in `G-green.md`).

