# Section S report: AT47 (part 1b per value, line 10, the root line)

Branch `sec/w14s1-s` on `af5fc21b`. Commits: `524eb11a` sec S: tests,
`dfc8f7de` sec S: TRACE and lint lists, then this report.

## (a) Rows

Mutations are one line each, applied, the row run alone (FAIL seen), reverted
(`git checkout -- <file>`); script `/scratch/cache/w14s1-sec-s-gate/mut.py`.
Mutation keys:
- **C** `crates/mr-codec/src/lost_text.rs:775: prints each root's move check -> prints the root's move check`
- **D** `crates/mr-codec/src/chain_text.rs:2497: the command's last `--root-letters` value -> the command's first `--root-letters` value`
- **E** `crates/mr-codec/src/lost_text.rs:606: of this set's newest card, as printed -> of this set's cards, as printed`
- **F** `crates/mr-codec/src/chain_text.rs:2077: take out each root plate below in turn -> take out each root plate in turn`
- **B** `crates/mr-codec/src/chain_text.rs:2288: "{n}:{}", -> "{}",`
- **A** `crates/mr-codec/src/chain_text.rs:2285: .iter() -> .iter().rev()`

| row | file | new/rewritten/deleted | mutation killed | runs lint |
|---|---|---|---|---|
| fj3_at47_text_carry_over | fj3_at47.rs | rewritten | C | allowlisted, kept (f) |
| fj3_at47_hk_text | fj3_at47.rs | rewritten | C | allowlisted, kept (f) |
| fj3_at47_hn_text | fj3_at47.rs | rewritten | C | allowlisted, kept (f) |
| fj3_at47_hs_text | fj3_at47.rs | rewritten | C | allowlisted, kept (f) |
| fj3_at47_fate_triggers | fj3_at47.rs | rewritten | C | allowlisted, kept (f) |
| fj3_at47_r_sources | fj3_at47.rs | rewritten | C | allowlisted, kept (f) |
| fj3_at47_chain_flags | fj3_at47.rs | rewritten | C | run |
| fj3_at47_room_successor | fj3_at47.rs | rewritten | C | run |
| fj3_recipe_hot_command | fj3_at47.rs | rewritten | C | run |
| fj3_at47_part1b_without_root | fj3_at47.rs | rewritten | F | run |
| fj3_at47_root_line | fj3_at47.rs | rewritten | D | allowlisted, kept (f) |
| fj3_at47_root_line_conditions | fj3_at47.rs | rewritten | D | allowlisted, kept (f) |
| fj3_at47_root_line_hot_parent | fj3_at47.rs | rewritten | D | run |
| fj3_at48_not_gone | fj3_at47.rs | rewritten | E | listed "not printed" (c) |
| fj3_od_at43_reads_e_s | fj3_at47.rs | rewritten | E | allowlisted, kept (f) |
| fj3_od_at43_compromised_older_epoch | fj3_at47.rs | rewritten | E | allowlisted, kept (f) |
| w14s1_part1b_per_value | w14s1_cli.rs | new | B | run (owed line dropped) |
| w14s1_at47_line10_root_letters | w14s1_cli.rs | new | C (and F) | run (owed line dropped) |
| w14s1_at47_root_line_last_value | w14s1_cli.rs | new | D | run (owed line dropped) |
| w14s1_part1b_value_order | w14s1_cli.rs | added (d) | A | not in TRACE yet (d) |

What changed in `fj3_at47.rs`: line 10 is now spec §5f AT47 line 10
(`crate::w14s1_cli::S_AT47_LINE10`, used as `S_LINE10_LIT`); the root line
reads "added after the command's last `--root-letters` value"; the gone
seat's <why> tail reads "run this again adding the `--root-letters` values
of the line \"later cards …\" in the kit notes of this set's newest card, as
printed"; `fj3_at47_part1b_without_root`'s AT28 is the per-root form
(`crate::w14s1_cli::s_at28`, built from spec §5e AT28). The AT47 block
helpers `s_after_next`/`s_block_is` of `fj3_common` know only the fold J
line 10 (`s_is_at47_line` matches its old opening), so the file uses local
copies `s_w14_after_next`/`s_w14_block_is` that also accept the new line 10.
`fj3_common::S_HINT_LIT` is now unused (not edited: common rule 2). Section
S's helpers in `w14s1_cli.rs`: `S_AT47_LINE10`, `s_at28`,
`s_later_card_root_letters`, `s_after_command`, `s_fresh_letters`.

Note on D for `w14s1_at47_root_line_last_value`: the mutation is caught by
the text pin; the run cannot tell first from last value (clap takes the
flags in any order), so the run checks only that the flags placed as the
text says run.

## (b) STOPs

None. Every stage-1 text in scope matches the spec as printed by the code.

Not a STOP, for the lead: `cargo clippy --locked --all-targets` over the
workspace fails at `af5fc21b` itself, in `mr-codec`'s `codec_tests`
(`bip85::chain`, `chain_probe`, `ChainMiss`, `ROOT_CHAIN_BASE`,
`ROOT_WINDOW`, `Error::RootChainExhausted` gone with walk 2b): another
section's codec rows. I ran clippy with `-p mr-cli`.

## (c) TRACE row-text changes

- `fj3_at47_text_carry_over` Rule: line 10's quoted opening is now spec
  line 10 whole (it changed from "add `--root-letters` …").
- `fj3_at47_root_line`, `fj3_at47_root_line_hot_parent` Rule: the root
  line's "added after `--root-letters B,D`" now "added after the command's
  last `--root-letters` value" (errata E59 item 4); the hot-parent row's run
  clause ("added after `--root-letters B,D`") still holds and is kept.
- `fj3_at48_not_gone`, `fj3_od_at43_reads_e_s` Rule: the gone seat's <why>
  tail at the stage-1 text (spec §5f AT43). `fj3_od_at43_compromised_older_epoch`
  refers to `fj3_od_at43_reads_e_s`'s line and needed no edit.
- `fj3_at47_part1b_without_root` Rule: "stdout holds AT28" now names the
  per-root command it holds ("with root 1's plate, `mr child --check
  --network testnet --letters D …`").
- `w14s1_part1b_per_value` Rule: R3's printed command is run (review r4
  S1 M2), and what is filled is named; the one-root leg names its fill.
- `w14s1_at47_line10_root_letters` Rule: where the values come from (the
  backtick pair of RN's later-card line, kit alice) and the fill, named.
- `w14s1_at47_root_line_last_value` Rule: the fill named in full (review
  r2 N2), and an R3 leg added where "last" is not "only" (two values; the
  flags go after `2:E,F`).
- `scripts/trace-runs-rows.txt`: `["fj3_at48_not_gone", "not printed"]`.
  The new <why> text ("… as printed") trips the advisory check's run note;
  the row is about AT48's not-gone clause, not a command. The <why> rerun
  advice is the P row `w14s1_gone_seat_why_root_letters` (another section).

No quote cells changed: none of section S's rows is in
`scripts/trace-quote-allowlist.txt`.

## (d) Added row

Lesson 7: part 1b's stated order and normalisation ("`<n>:` values in
ascending <n>, each as given …, its letters in capitals, each once,
ascending") had no row with a disagreeing input. Test written and passing;
the TRACE row is not inserted (left to the lead with the counts):

| §5e *The new-root form of the successor command* | L22613 | "the `<n>:` values in ascending <n>, each as given (a lone `1:` value keeps its `1:`), its letters in capitals, each once, ascending, comma-separated" | `mr lost-or-stolen <R3> root --held @0 --root-letters 2:f,e --root-letters 1:h,G,d,C,b,B` and the tip: exit 0, AT47's command holds " --network testnet --root-letters 1:B,C,D,G,H --root-letters 2:E,F --replace " | O | W14S1 | w14s1_part1b_value_order | |

## (e) Deferred minors naming section S's rows or texts

- r1 M4 (`w14s1_at47_line10_root_letters` pinned as text only): built here,
  the row runs the command with the later-card values (exit 0, AT28).
- r1 M8 (stage-1 pointers name only the newest card's later-card line):
  stays Minor. Line 10 and the <why> tail are pinned as the spec prints them,
  and the line 10 run shows the newest card's values run as printed.
- r2 N2 (`w14s1_at47_root_line_last_value` "filled as `fj3_at47_root_line`
  fills it"): built here, the Rule names the fill.
- r4 S1 M2 (row 53: R3's two-value command never run): built here,
  `w14s1_part1b_per_value` runs R3's command, exit 0.
- r4 S3 N2 (a lone `1:B,D` on a one-root set prints back two ways): stays
  Minor. Part 1b prints `1:B,D` as given (pinned), and that command runs.

## (f) Allowlisted "runs nothing printed" rows

All kept; none dropped:
- `fj3_at47_text_carry_over`, `fj3_at47_hk_text`, `fj3_at47_hn_text`,
  `fj3_at47_hs_text`, `fj3_at47_root_line`: text rows. Their commands run
  in the companion rows `fj3_at47_runs_carry_over`, `fj3_at47_hk_runs`,
  `fj3_at47_hn_runs`, `fj3_at47_hs_runs` and `fj3_at47_root_line_runs`
  (unchanged, passing), and now in `w14s1_at47_root_line_last_value`.
- `fj3_at47_fate_triggers`, `fj3_at47_r_sources`,
  `fj3_at47_root_line_conditions`: about which seats and flags AT47's
  command holds, not a whole command to run; the forms they pin run in the
  `*_runs` rows.
- `fj3_od_at43_reads_e_s`, `fj3_od_at43_compromised_older_epoch`: their
  tests already run the printed `mr member` command (exit 0), but the lint's
  definition 2 does not judge them a run (known limit), so dropping the line
  would be a new miss.

## (g) Commands and results

- Section rows: `cargo nextest run --locked -p mr-cli --no-fail-fast -E
  'test(/fj3_at47::/) | test(/w14s1_cli::w14s1_(part1b_per_value|part1b_value_order|at47_line10_root_letters|at47_root_line_last_value)$/)'`
  → `51 tests run: 51 passed, 3026 skipped` (every test of fj3_at47.rs and
  the four new rows; before the rewrite, 10 of the file's then-47 failed).
- `python3 scripts/trace-runs-check.py` → `762 printed-command rows …; 631
  misses: 0 new, 631 allowlisted; 0 stale allowlist entries; 25 rows listed
  "not printed"; 0 stale rows entries; … 0 not listed; 0 unparsed`.
- `python3 scripts/trace-quote-check.py` → `… (214 pieces: 0 new, 214
  allowlisted); 0 stale allowlist entries; 0 unparsed`.
- `python3 scripts/test_trace_runs_check.py`, `test_trace_quote_check.py`
  → `OK`.
- `cargo fmt --check` → clean. `cargo clippy --locked -p mr-cli
  --all-targets -- -D warnings` → exit 0 (workspace-wide: see (b)).
- Mutations: `/scratch/cache/w14s1-sec-s-gate/mut.txt`, each row FAIL
  under its mutation, as in (a).
