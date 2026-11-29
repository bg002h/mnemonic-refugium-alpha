# Section P report: `create --root-letters` per root, `--grown none`

Branch `sec/w14s1-p` on `af5fc21b`; worktree `/scratch/code/shibboleth/mr-w14s1-sec-p`.
Commits: `7b86ea21` (tests), `7b8f9314` (TRACE and lint lists), then this report.

## (a) Rows

Mutations: each applied alone, the row(s) run alone by exact name, FAIL seen,
reverted (`git checkout -- <file>`); script `/scratch/cache/w14s1-sec-p-gate/mut.py`,
output `mut.txt` there (23 mutations, 23 killed). Paths are under `crates/`.

| row | file | new/rewritten/deleted | mutation killed | runs lint |
|---|---|---|---|---|
| w14s1_flag_root_letters_values | w14s1_cli.rs | new | mr-cli/src/create.rs:110: `requires = "later_card", ` -> (removed) | not listed |
| w14s1_root_letters_value_refused | w14s1_cli.rs | new | mr-codec/src/chain_text.rs:2192: `(1..=15).contains(&v)` -> `(1..=16).contains(&v)` | not listed |
| w14s1_root_letters_none_refused | w14s1_cli.rs | new | chain_text.rs:2184: `if list.trim().eq_ignore_ascii_case("none")` -> `if list.eq_ignore_ascii_case("none")` | not listed |
| w14s1_root_letters_bare_and_per_root_refused | w14s1_cli.rs | new | chain_text.rs:2318: `if bare > 1 \|\| (bare == 1 && values.len() > 1) {` -> `if bare > 1 {` | not listed |
| w14s1_root_letters_root_twice_refused | w14s1_cli.rs | new | chain_text.rs:2332: `twice.first()` -> `twice.first().filter(\|_\| false)` | not listed |
| w14s1_root_letters_letter_in_two_roots_refused | w14s1_cli.rs | new | chain_text.rs:2345: `if let [n, m, ..] = holders[..]` -> `if let [n, m] = holders[..]` | not listed |
| w14s1_root_letters_skipped_root_refused | w14s1_cli.rs | new | chain_text.rs:2350: `(1..top).find(` -> `(2..top).find(` | not listed |
| w14s1_root_letters_refusal_order | w14s1_cli.rs | new | mr-codec/src/app/create/rootrun.rs:132: `if first && !a.root_first_card {` -> `if first && !a.root_first_card && a.root_letters.is_empty() {` | listed "not printed" (added) |
| w14s1_root_letters_union | w14s1_cli.rs | new | chain_text.rs:2264: `m.values().flatten()` -> `m.values().take(1).flatten()` | not listed |
| w14s1_at87c_text | w14s1_cli.rs | new | chain_text.rs:1993: `Copy the values again` -> `Copy the letters again` | runs nothing printed (P; owed line replaced) |
| w14s1_flag_root_letters_help | w14s1_cli.rs | new | chain_text.rs:2161: `prints each root's move check` -> `prints the root's move check` | not listed |
| w14s1_root_letters_needed_text | w14s1_cli.rs | new | chain_text.rs:2166: `your old roots made` -> `your old root made` | runs nothing printed (P; owed line replaced) |
| w14s1_flag_grown_none_create | w14s1_cli.rs | new | chain_text.rs:2369: `text.trim().eq_ignore_ascii_case` -> `text.eq_ignore_ascii_case` | "not printed" |
| w14s1_grown_value_refused | w14s1_cli.rs | new | chain_text.rs:2378: ``"give `none`, as`` -> `"give none, as` | not listed |
| w14s1_grown_twice_refused | w14s1_cli.rs | new | rootrun.rs:176: `if a.grown.len() > 1 {` -> `if a.grown.len() > 2 {` | listed "not printed" (added) |
| w14s1_root_letters_n_fifteen_taken | w14s1_cli.rs | added | chain_text.rs:2192: `(1..=15).contains(&v)` -> `(1..=14).contains(&v)` | not listed |
| w14s1_grown_twice_after_root_letters_needed | w14s1_cli.rs | added | rootrun.rs:167: `&& a.root_letters.is_empty() {` -> `&& a.root_letters.is_empty() && a.grown.len() < 2 {` | not listed |
| fj2_flag_root_letters_values | fj2_root.rs | rewritten | create.rs:110: `value_name = "[N:]L,…"` -> `value_name = "L,…"` | runs nothing printed (kept) |
| fj2_root_letters_no_seat | fj2_root.rs | rewritten | chain_text.rs:1993 (as w14s1_at87c_text) | runs (line dropped) |
| fj2_root_letters_printed_back | fj2_root.rs | rewritten | chain_text.rs:2009: `` again with its `--root-letters` values as printed`` -> `again with its values as printed` | runs nothing printed (kept) |
| fj2_root_letters_every_kit_line | fj2_root.rs | rewritten | chain_text.rs:2009 (as above) | runs nothing printed (kept) |
| fj2_flag_root_letters_help | fj2_root.rs | rewritten | chain_text.rs:2161 (as w14s1_flag_root_letters_help) | not listed |
| fj2_flag_root_letters_required_with_new_root | fj2_root.rs | rewritten | chain_text.rs:2166 (as w14s1_root_letters_needed_text) | not listed |
| fj2_flag_root_with_later_card | fj2_root.rs | rewritten | chain_text.rs:1884: `` with the `--root-letters` values of the line`` -> `` with the `--root-letters` letters of the line`` | runs nothing printed (kept) |
| fj2_at21_without_root_letters | fj2_root.rs | rewritten | chain_text.rs:1884 (as above) | runs nothing printed (kept) |
| fj2_at21_option1_runs | fj2_root.rs | rewritten | chain_text.rs:2056: `--letters {} {tail}` -> `--letters {}  {tail}` (two spaces) | runs |
| fj2_at22_privacy_replacement_runs | fj2_root.rs | rewritten | chain_text.rs:2056 (as above) | runs (line dropped) |
| fj2_newroot_carry_over_runs | fj2_root.rs | rewritten | mr-codec/src/error.rs:682: `--network {net} --letters {letters} MR1_CARD` -> `--network {net} MR1_CARD` | runs |
| m12_fold_usage_error_closed_list | m12_fold_e45.rs | rewritten (2 entries) | rootrun.rs:174: `Err(text) => return Err(Failure::usage(text)),` -> `Err(text) => return Err(Failure::fail(text)),` | runs nothing printed (kept) |

## (b) STOPs

None. Every program text these rows pin equals the spec's (§5e *Root-made seats*,
*`--grown none`*, AT21, AT23, AT26b, AT28, T8, AT87c, the helps).

## (c) TRACE row-text changes

- `fj2_at21_without_root_letters`: Quote to "run this command again with the
  `--root-letters` values of the line" (stranded); Rule's option (2) literal to the
  current spec; leg added: the advice followed (RBAn with RB's later-card values,
  exit 1, `fj2_at21_text`'s AT21), which the test now runs.
- `fj2_flag_root_letters_help`: Quote to "The letters your set's roots made, on a
  later card of a set made with `--root`" (stranded); Rule names the value name
  `<[N:]L,…>`.
- `fj2_root_letters_every_kit_line`: Quote to "names a letter that is not in its
  root's value here" (stranded, two pieces); AT26b literal in Rule to the current text.
- `fj2_root_letters_printed_back`: AT26b literal to the current text.
- `fj2_root_letters_no_seat`: AT87c literal to the current text; RSA's AT28 leg
  reads "root 1's one command, `--letters B`", plus the run of that command (stdin
  FX1, exit 0), which the test now does.
- `fj2_at21_option1_runs`, `fj2_at22_privacy_replacement_runs`: AT28 described in
  its per-root form (`--letters B`); the latter's run now takes the command from
  the printed line (it took it from the test's own text before).
- `fj2_newroot_carry_over_runs`: the T8 command has `--letters E`.
- `w14s1_root_letters_union`: "with `2:E,F,J`" -> "with its `2:` value replaced by
  `2:E,F,J`, its `1:` value kept (review r3 M2)" (brief's decision).
- `w14s1_root_letters_none_refused`: "in place of a value" made explicit (`1:none`
  for R3A's `1:` value, `2:None` for its `2:` value).
- No other cell changed. `scripts/trace-runs-rows.txt`: `w14s1_root_letters_refusal_order`
  and `w14s1_grown_twice_refused` listed "not printed" (the advisory check flagged
  them because their tests pin AT23, whose text names the stem `mr create
  --addendum-to`; neither row is about a printed command).

Readings used: <p> is the argv position with `mr` counted as 0 (`args[i]` of
`run_create` is at `i + 2`); the parser's line is checked as clap's "error: " +
the spec text; the owed runs (12) and (13) put only the `--root-letters` values of
RN's later-card line (not its `--grown none`) into RA's / RNR's command, as AT87c
and the needed text say "the `--root-letters` values".

## (d) Added rows

| §5e *Root-made seats* | L22345 | "1 … 15 in decimal digits with no sign, no space and no leading zero" | RA's command with `15:B,D` alone: the parser takes it; exit 2, "mr: `--root-letters`: root 1 has no value: give one value per root, 1 … 15" (rule 4) | P | W14S1 | w14s1_root_letters_n_fifteen_taken | |

| §5e *--grown none* | L22514 | "after the --root-letters refusals above" | RNR's command without `--root-letters` and with `--grown none --grown none`: exit 2, stderr exactly the required-`--root-letters` text (`w14s1_root_letters_needed_text`'s), not the repeat's | P | W14S1 | w14s1_grown_twice_after_root_letters_needed | |

(Not yet in TRACE: the brief puts them here; the lead adds them.)

## (e) Deferred minors

- r1 M1 (AT87c "or leave <L> out" with per-root values): stays Minor. Leaving L
  out is editing its root's value; if that empties the value the parser refuses
  (exit 2, names the reason): fails closed, no printed command fails, and it needs
  a retired-seat letter that is the only letter of its root's value.
- r1 M2 (swapped root plate exits 2): stays Minor; no row of section P reaches it
  (`mr child`), and it fails closed.
- r1 M8 (pointers name only the newest card's line): stays Minor. Section P's
  texts (AT87c, the needed text, `--grown`'s) name it; the later-card line prints
  every root's value on every later card (step L), so the newest card's line holds
  them all; followed, `w14s1_at87c_text` and `w14s1_root_letters_needed_text`
  exit 0.
- r2 M1 (replace semantics of "with X"): built here: every row uses
  `w14s1_common::with_root_letters`; the two cells that read otherwise are fixed (c).
- r3 M2 (union's `2:E,F,J` leg): built here with `w14s1_root_letters_union`
  (exit 1, AT87c for J), the reading written into its Rule cell.
- r4 S3 N2 (a lone `1:B,D` prints back two ways): stays Nit; `w14s1_flag_root_letters_values`
  shows `1:B,D` makes RA's card; the print-back forms are G31/AT26b's rows.

## (f) Allowlisted "runs nothing printed" rows

- `fj2_at22_privacy_replacement_runs`: dropped (runs AT28 taken from the printed line).
- `fj2_root_letters_no_seat`: dropped (runs RSA's AT28, `at28_command`).
- `fj2_at21_without_root_letters`: kept: option (2) is partial advice (run again
  with values); the test follows it, which the lint cannot judge (known limit).
- `fj2_flag_root_letters_values`: kept: a flag row pinning AT21's text; AT21's
  commands run in `fj2_at21_option1_runs` and `fj2_at21_option2_runs`.
- `fj2_flag_root_with_later_card`: kept: refusal-text row; option (1)'s command
  runs in `fj2_at21_option1_runs`, option (2) is partial advice.
- `fj2_root_letters_every_kit_line`, `fj2_root_letters_printed_back`: kept: AT26b
  is partial advice ("run `create` again with its values").
- `m12_fold_usage_error_closed_list`: kept: a source audit, no printed command.
- `w14s1_at87c_text`, `w14s1_root_letters_needed_text` (owed (12), (13), class P):
  owed line replaced by `runs nothing printed`; both tests follow the advice (exit 0).

## (g) Commands and results

- `cargo nextest run --locked -p mr-cli -E 'test(/w14s1_cli::w14s1_/) | test(/fj2_root::/) | test(/m12_fold_usage_error_closed_list$/)' --no-fail-fast`:
  `55 tests run: 55 passed` (17 section-P rows, 37 fj2_root, 1 m12; no other
  section's rows exist yet in w14s1_cli.rs).
- `python3 scripts/trace-runs-check.py`: `632 misses: 0 new, 632 allowlisted; 0 stale allowlist entries; 26 rows listed "not printed"; 0 stale rows entries; … 0 not listed; 0 unparsed` (exit 0).
- `python3 scripts/trace-quote-check.py`: `210 pieces: 0 new, 210 allowlisted; 0 stale allowlist entries; 0 unparsed`.
- `cargo fmt --check`: clean.
- `cargo clippy --locked -p mr-cli --all-targets -- -D warnings`: clean. The
  workspace-wide `cargo clippy --locked --all-targets -- -D warnings` fails only in
  `crates/mr-codec/tests/fi2_root.rs` (37 errors: `bip85::chain`, `ChainMiss`,
  `ROOT_CHAIN_BASE` gone with walk 2b), as on the base `af5fc21b`: another
  section's file, untouched here.
