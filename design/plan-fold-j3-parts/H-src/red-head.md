#### Section H's RED blocks (R900 to R919): AT48, the older-epoch line and "E and S"

R900 appends section H's helpers to `crates/mr-cli/tests/fj3_common/mod.rs`
(each `h_`-prefixed, each with a `///` line naming its rows); R901 to R919
append one row each to `crates/mr-cli/tests/fj3_at47.rs`: the 15 TRACE rows
the row table gives section H (R901 to R915), then four new rows (R916 to
R919: `fj3_at48_time_and_both_forms`, `fj3_at48_chain_cards_order`,
`fj3_at48_older_epoch_once`, `fj3_at48_r_empty_destroyed_rerun`; their
TRACE rows are in `H-planowned.md`). All 19 are homed at step H. No E
block: section H measured no row of its own false (*Deferred minors* in
`H-green.md`: r2 M-4 and r4 N-1 were measured and their rows stand).

Every row fails at RED: each asserts exit 0 on a `mr lost-or-stolen` run
(at RED clap's "unrecognized subcommand", exit 2) before any other leg,
except `fj3_held_hot_seat`'s last leg (exit 2 with the `--held` value
refusal's text, which clap's text is not). Every expected text is a literal
from the row's TRACE text with `<x>` filled from the fixtures (digests,
strings, display ids and plates from `Made`); every printed command is run
from the run's own output (`h_fill`: the one backtick pair, split by
`shell_words`, E, S, H, T, THEIR_SEEDS and KIT_PLATES filled as the row
says, KIT_SEAT_CHECKS left out).

Lines other steps print, pinned here as TRACE quotes them: AT38 (step O) in
`fj3_od_at48_reads_e_s`, `fj3_od_at43_compromised_older_epoch`,
`fj3_om_at43_not_compromised_older_epoch` and
`fj3_compute_renumbered_shape`; AT41 and AT46 (step O) in
`fj3_at48_r_empty`; AT43's lines (step G) in the three `fj3_od_at43_*` /
`fj3_om_*` rows, `fj3_od_e_s_past_slot_end`, `fj3_at48_not_gone` and
`fj3_at48_r_empty_destroyed_rerun`; AT47's `next:` and `seat @0: ` (step S)
in `fj3_at48_text` and `fj3_od_at43_reads_e_s`.

