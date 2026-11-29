# Section S: `mr lost-or-stolen`'s AT47 (part 1b per value, line 10, the root line) (fj3_at47.rs)

Read `common.md` (same folder) first; <X> = S.

**New CLI rows** (`w14s1_cli.rs`, section S block): `w14s1_part1b_per_value`,
`w14s1_at47_line10_root_letters`, `w14s1_at47_root_line_last_value`.
Owed runs: FOLLOWUPS `w14s1-runs-owed` items (21), (26), (27).
Decided for you: `w14s1_part1b_per_value` runs both printed commands
(review r4 S1 M2): R3's two-value AT47 command (`mr lost-or-stolen <R3>
root --held @0 --root-letters 1:B,C,D,G,H --root-letters 2:E,F` and the
tip), filled as `fj3_at47_part1b_without_root` fills its own, and the
one-root `1:B,D` variant; both exit 0. If R3's cannot be filled and run,
STOP that leg and report why. Review r2 N2 ("filled as
`fj3_at47_root_line` fills it"): name exactly what is filled, in the
row's Rule text.

**Existing tests to rewrite**: every test of `crates/mr-cli/tests/fj3_at47.rs`
that fails on the final code: `fj3_at47_chain_flags`, `fj3_at47_fate_triggers`,
`fj3_at47_hk_text`, `fj3_at47_hn_text`, `fj3_at47_hs_text`,
`fj3_at47_part1b_without_root`, `fj3_at47_room_successor`, `fj3_at47_root_line`,
`fj3_at47_root_line_conditions`, `fj3_at47_root_line_hot_parent`,
`fj3_at47_r_sources`, `fj3_at47_text_carry_over`, `fj3_at48_not_gone`,
`fj3_od_at43_compromised_older_epoch`, `fj3_od_at43_reads_e_s`,
`fj3_recipe_hot_command`.
Allowlisted rows: `fj3_at47_fate_triggers`, `fj3_at47_hk_text`,
`fj3_at47_hn_text`, `fj3_at47_hs_text`, `fj3_at47_r_sources`,
`fj3_at47_root_line`, `fj3_at47_root_line_conditions`,
`fj3_at47_text_carry_over`, `fj3_od_at43_compromised_older_epoch`,
`fj3_od_at43_reads_e_s`.
